//! HTTP API for the Historical Data module.
//!
//! Provider connectors themselves live in the data broker (`connectors_api`); this module
//! spends them: queueing downloads, serving stored bars, and the ad-hoc preview the chart
//! uses to look at an instrument before deciding to store it.
//!
//! - `POST /api/histdata/downloads`            queue a download job (connector_id or provider)
//! - `GET  /api/histdata/jobs`                 recent jobs (download-page progress)
//! - `DELETE /api/histdata/jobs/{id}`          cancel one job (running = stops within a second)
//! - `POST /api/histdata/jobs/{id}/retry`      queue a failed, cancelled or partial job again
//! - `DELETE /api/histdata/jobs/batch/{id}`    cancel what is left of a batch
//! - `GET  /api/histdata/datasets`             catalog (management page)
//! - `POST /api/histdata/resolve`              stored coverage + connectors able to serve a window
//! - `POST /api/histdata/datasets/{id}/append` gap-fill a dataset (max(ts)→now)
//! - `GET  /api/histdata/datasets/{id}/bars`   OHLCV JSON for the visualization module
//! - `GET  /api/histdata/datasets/{id}/export` CSV download
//! - `GET  /api/histdata/datasets/{id}/check`  integrity check: missing candles, fill cost
//! - `POST /api/histdata/datasets/{id}/check/fill` queue downloads for the holes it found
//! - `DELETE /api/histdata/datasets/{id}`
//! - `POST /api/histdata/preview`              fetch bars live, store nothing
//! - `POST /api/histdata/preview/save`         store what the preview showed (consolidating)
//! - `GET  /api/histdata/symbols`              instrument lookup across granted connectors
//! - `POST /api/histviz/series`                one chart slice: stored bars + gap-filled fetch
//! - `GET  /api/histviz/stream`                SSE live bars for an instrument (writes nothing)

use std::convert::Infallible;
use std::pin::Pin;

use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{
        sse::{Event, Sse},
        IntoResponse, Response,
    },
    routing::{delete, get, post},
    Json, Router,
};
use futures::{Stream, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use tokio_stream::wrappers::BroadcastStream;
use uuid::Uuid;

use crate::align;
use crate::histdata;
use crate::histdata_check::{self, Kind};
use crate::live::{self, hub::LiveTarget};
use crate::sse::{Frame, Frames};
use crate::{ApiError, AppState};
use otw_store::connectors as conn_store;
use otw_store::histdata as store;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/histdata/downloads", post(start_download))
        .route("/api/histdata/preview", post(preview))
        .route("/api/histdata/preview/save", post(save_preview))
        .route("/api/histdata/symbols", get(symbols))
        .route("/api/histviz/series", post(series))
        .route("/api/histviz/series/batch", post(series_batch))
        .route("/api/histdata/jobs", get(jobs))
        .route("/api/histdata/jobs/batch/{id}", delete(cancel_batch))
        .route("/api/histdata/jobs/{id}", delete(cancel_job))
        .route("/api/histdata/jobs/{id}/retry", post(retry_job))
        .route("/api/histdata/datasets", get(datasets))
        .route("/api/histdata/resolve", post(resolve))
        .route("/api/histdata/datasets/{id}/append", post(append))
        .route("/api/histdata/datasets/{id}/bars", get(bars))
        .route("/api/histdata/datasets/{id}/export", get(export))
        .route("/api/histdata/datasets/{id}/check", get(check_dataset))
        .route("/api/histdata/datasets/{id}/check/fill", post(fill_checked_holes))
        .route("/api/histdata/datasets/{id}", delete(remove_dataset))
        .route("/api/histdata/datasets/{id}/refresh", axum::routing::patch(set_refresh))
        .route(
            "/api/histviz/chart-settings",
            get(get_chart_settings).put(set_chart_settings),
        )
        // Live market data: the SSE stream of forming/closed bars for one instrument.
        // Addressed by coordinates, so watching a symbol never creates anything.
        .route("/api/histviz/stream", get(stream_bars))
        // The workspace form: one connection for every pane on screen.
        .route("/api/histviz/streams", get(stream_workspace))
        .route("/api/robots/streams", get(stream_robot_workspace))
        .route("/api/scanner/streams", get(stream_scanner_board))
}

// ── Live market data ────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub(crate) struct StreamQuery {
    provider: String,
    asset_type: String,
    ticker: String,
    timeframe: String,
    /// Which connector of that provider to spend. Absent = the oldest one the chart is
    /// granted.
    connector: Option<Uuid>,
    /// The newest bar the viewer already has (RFC3339). What sits between it and the first
    /// live event is sent as catch-up before the stream starts. Absent = no catch-up.
    since: Option<String>,
    /// Also stream the venue's best bid and ask (`quote` events), when it publishes one.
    /// Off by default: on a busy pair it is the heaviest channel the socket carries.
    #[serde(default)]
    quotes: bool,
}

/// Fastest a viewer is sent quotes: the latest one each period, never a backlog. The eye reads
/// a line moving four times a second as live; a book ticker can fire hundreds of times.
const QUOTE_EVERY: std::time::Duration = std::time::Duration::from_millis(250);

/// Most bars a catch-up will fetch. Past this the viewer is not slightly behind, it is
/// looking at an old window, and reloading the series is both cheaper and more correct than
/// walking it forward one live bar at a time.
const CATCH_UP_MAX: i64 = 300;

/// GET /api/histviz/stream?provider=&asset_type=&ticker=&timeframe=&connector= — Server-Sent
/// Events for an *instrument*, stored or not.
///
/// Three event kinds: `status` (the feed's condition, always sent first), `snapshot` (the
/// forming bar, if any) and `bar` per update — `closed` tells the client whether to replace
/// the last candle or append a new one. The feed is ref-counted: it starts on the first viewer
/// and tears down shortly after the last leaves.
///
/// `connector` names **which** of the user's connectors for this provider to spend. It is
/// optional and falls back to the oldest one the chart is granted, but never to one it is
/// not: two keys of the same provider are two entitlements and two connection seats.
///
/// Watching writes nothing. If these coordinates already have a dataset, the same feed also
/// records its closed bars into it — saving an instrument is what turns recording on.
async fn stream_bars(
    State(state): State<AppState>,
    Query(q): Query<StreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    Ok(crate::sse::respond(bars_frames(&state, q).await?))
}

/// The events of [`stream_bars`], for its own route and the multiplexed socket (`live_ws`).
/// The demo slot is taken here and held by the returned stream.
pub(crate) async fn bars_frames(state: &AppState, q: StreamQuery) -> Result<Frames, ApiError> {
    let slot = live_slot()?;
    let stream = instrument_stream(state, q, None, "histviz").await?;
    Ok(Box::pin(Slotted { inner: stream, _slot: slot }))
}

/// A slot in the demo's live-stream budget, taken for the life of the response.
///
/// Outside demo mode this is free and unlimited; in the sandbox it is what keeps a scripted
/// client from parking hundreds of never-ending requests on a two-core host (see
/// `demo::live_slot`).
fn live_slot() -> Result<crate::demo::LiveSlot, ApiError> {
    crate::demo::live_slot().ok_or_else(|| {
        ApiError::too_many("the demo is streaming as many charts as it can right now — try again in a moment")
    })
}

/// A live stream that releases its [`crate::demo::LiveSlot`] when the client goes away.
/// `EventStream` is a pinned box, so the wrapper is `Unpin` and the projection is a move.
struct Slotted {
    inner: EventStream,
    _slot: crate::demo::LiveSlot,
}

impl Stream for Slotted {
    type Item = Frame;

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.get_mut().inner.as_mut().poll_next(cx).map(|ev| ev.map(|Ok(f)| f))
    }
}

/// GET /api/histviz/streams?instruments=[…] , the same feed for a whole workspace.
///
/// **One connection, N instruments.** A four-pane workspace used to be four SSE requests,
/// which HTTP/1.1 caps at six per host before anything else on the page gets a turn, and four
/// separate subscriptions to the hub. The instruments ride as one URL-encoded JSON array (the
/// browser's `EventSource` only speaks GET), and every event carries `i`, the instrument's
/// index in that array, so the client routes it to the right pane.
///
/// A pane that cannot stream does not fail the request: it gets a `stopped` status event of
/// its own naming the reason, and the other panes stream on.
async fn stream_workspace(
    State(state): State<AppState>,
    Query(q): Query<WorkspaceStreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    Ok(crate::sse::respond(workspace_frames(&state, q).await?))
}

/// The events of [`stream_workspace`], for its own route and the multiplexed socket.
pub(crate) async fn workspace_frames(state: &AppState, q: WorkspaceStreamQuery) -> Result<Frames, ApiError> {
    stream_workspace_for(state, q, "histviz", WORKSPACE_MAX).await
}

/// A robot's page shares the stream transport, and spends the grants of Robots (a connector
/// granted only to Backtest, where robots read before Robots was a data module, still serves).
async fn stream_robot_workspace(
    State(state): State<AppState>,
    Query(q): Query<WorkspaceStreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    Ok(crate::sse::respond(robot_workspace_frames(&state, q).await?))
}

/// The events of [`stream_robot_workspace`], for its own route and the multiplexed socket.
pub(crate) async fn robot_workspace_frames(state: &AppState, q: WorkspaceStreamQuery) -> Result<Frames, ApiError> {
    stream_workspace_for(state, q, crate::robots::DATA_MODULE, WORKSPACE_MAX).await
}

/// The scanner board's live mode: the visible items of a board on one connection, on the
/// scanner's own grants. The hub ref-counts each instrument, so an item a chart pane also
/// shows is still one feed.
async fn stream_scanner_board(
    State(state): State<AppState>,
    Query(q): Query<WorkspaceStreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    Ok(crate::sse::respond(scanner_board_frames(&state, q).await?))
}

/// The events of [`stream_scanner_board`], for its own route and the multiplexed socket.
pub(crate) async fn scanner_board_frames(state: &AppState, q: WorkspaceStreamQuery) -> Result<Frames, ApiError> {
    stream_workspace_for(state, q, "scanner", SCANNER_LIVE_MAX).await
}

async fn stream_workspace_for(
    state: &AppState,
    q: WorkspaceStreamQuery,
    module: &'static str,
    max: usize,
) -> Result<Frames, ApiError> {
    // One slot per connection, not per pane: the workspace form exists precisely so a
    // twelve-pane screen is one socket.
    let slot = live_slot()?;
    let items: Vec<StreamQuery> = serde_json::from_str(&q.instruments)
        .map_err(|e| ApiError::bad_request(&format!("instruments must be a JSON array: {e}")))?;
    if items.is_empty() {
        return Err(ApiError::bad_request("instruments is required"));
    }
    if items.len() > max {
        return Err(ApiError::bad_request(&format!("this stream carries at most {max} instruments")));
    }
    let mut streams: Vec<EventStream> = Vec::with_capacity(items.len());
    for (i, item) in items.into_iter().enumerate() {
        streams.push(match instrument_stream(state, item, Some(i), module).await {
            Ok(s) => s,
            Err(e) => Box::pin(futures::stream::iter(std::iter::once(Ok(tagged_event(
                "status",
                Some(i),
                json!({ "state": "stopped", "code": "unsupported", "message": e.message() }),
            ))))),
        });
    }
    let merged: EventStream = Box::pin(futures::stream::select_all(streams));
    Ok(Box::pin(Slotted { inner: merged, _slot: slot }))
}

/// Instruments one workspace stream may carry. The grid tops out at 3x4, and a pane holds one
/// instrument, so this is the shape of the screen rather than an arbitrary ceiling.
const WORKSPACE_MAX: usize = 12;
/// Live items one scanner board may hold; above it the board stays on bar close and says so.
const SCANNER_LIVE_MAX: usize = 100;

#[derive(Deserialize)]
pub(crate) struct WorkspaceStreamQuery {
    /// URL-encoded JSON array of the same object the single-instrument route takes as query
    /// parameters. JSON rather than repeated keys because a ticker carries `:`, `/` and `@`
    /// (`SAN:EUR`, `BTC/USD`, `7203@TSEJ:JPY`), and a hand-rolled separator would eventually
    /// meet one of them.
    instruments: String,
}

/// A boxed live stream, so the workspace route can merge instruments whose streams were built
/// on different paths (a live subscription, or a single status event saying why not).
type EventStream = Pin<Box<dyn Stream<Item = Result<Frame, Infallible>> + Send>>;

/// One instrument's live stream: the condition, the bars that closed while we were
/// connecting, the bar forming now, then the feed. `tag` is the pane index for a workspace
/// stream, absent for the single-instrument route (whose payloads stay byte-identical).
async fn instrument_stream(
    state: &AppState,
    q: StreamQuery,
    tag: Option<usize>,
    module: &str,
) -> Result<EventStream, ApiError> {
    let ticker = q.ticker.trim();
    if ticker.is_empty() {
        return Err(ApiError::bad_request("ticker is required"));
    }
    histdata::validate_request(&q.provider, &q.asset_type, &q.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    // Live reach is narrower than download reach, and the refusal says which of the two
    // (the asset type or the timeframe) is the one that does not stream.
    if let Some(why) = live::stream_refusal(&q.provider, &q.asset_type, &q.timeframe) {
        return Err(ApiError::bad_request(&why));
    }
    let connector = pick_stream_connector(state, &q, module).await?;
    // A polled feed says how often it asks, so the pane can say why the candle steps.
    let poll = live::poll_secs_for(&q.provider, &histdata::kinds::config_map(&connector.config));
    let dataset_id = store::find_dataset(&state.pool, &q.provider, &q.asset_type, ticker, &q.timeframe)
        .await?
        .map(|d| d.id);
    let target = LiveTarget {
        dataset_id,
        connector_id: connector.id,
        connector: connector.name,
        provider: q.provider,
        asset_type: q.asset_type,
        ticker: ticker.to_string(),
        timeframe: q.timeframe,
        // A chart pane matches the venue's own candles.
        source: live::SourcePref::Candles,
    };
    // The quote is its own subscription on the same socket: one per instrument whatever the
    // timeframes on screen, recording nothing, and a refusal of it never touches the bars.
    let quote_source = q
        .quotes
        .then(|| live::quote_source(&target.provider, &target.asset_type, &target.ticker))
        .flatten();
    let quote_target = quote_source.map(|_| LiveTarget {
        dataset_id: None,
        timeframe: live::QUOTE_TF.to_string(),
        ..target.clone()
    });
    // What closed between the viewer's newest bar and now. The series call and this
    // subscription are two round trips with a WS connect in between, and the minute-bar
    // providers only speak once a minute on top of that, so by the time the first live event
    // arrives the chart is routinely one or more candles behind — and appending the new one
    // next to the old made the hole look like a jump in time rather than a missing bar.
    let caught_up = catch_up(state, &target, q.since.as_deref()).await;

    // Read before the move: the line count below is about this account, and the target is
    // what names it.
    let (provider, connector_id, connector_name) =
        (target.provider.clone(), target.connector_id, target.connector.clone());
    // What the socket publishes for this instrument, carried on every status event: the dot
    // says connected, the grain says what is forming behind it.
    let grain = live::source_grain_label(
        &target.provider,
        &target.asset_type,
        &target.ticker,
        &target.timeframe,
    );

    let live::hub::Subscription { rx, snapshot, status, guard, .. } = state
        .live
        .subscribe(target)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let quotes: Option<EventStream> = match (q.quotes, quote_target) {
        (false, _) => None,
        // Asked for, and the venue streams none: said once, so the client can say why there
        // are no lines rather than wait for them.
        (true, None) => Some(Box::pin(futures::stream::once(async move {
            Ok(tagged_event("quote_status", tag, json!({ "state": "none" })))
        }))),
        (true, Some(t)) => match state.live.subscribe(t) {
            Ok(sub) => Some(quote_stream(sub, tag, quote_source.unwrap_or_default())),
            Err(e) => Some(Box::pin(futures::stream::once(async move {
                Ok(tagged_event(
                    "quote_status",
                    tag,
                    json!({ "state": "stopped", "code": "unsupported", "message": e.to_string() }),
                ))
            }))),
        },
    };

    // Interactive Brokers is the only provider whose live feed is rationed per *account*
    // rather than per connection: every instrument on screen holds one of the account's
    // market-data lines. IB never publishes the ceiling and simply starts refusing once it
    // is reached, so the count travels to the client, which can say so before the pane that
    // crosses it comes back empty.
    let lines = (provider == "ibkr").then(|| {
        tagged_event(
            "lines",
            tag,
            json!({
                "connector": connector_name,
                "used": state.live.lines_held(connector_id),
                "cap": live::ibkr::LINE_CAP,
            }),
        )
    });

    // Keep the ref-count guard alive for the stream's whole life by moving it into the map
    // closure — dropping the stream drops the guard, releasing the feed.
    // Order matters: the condition, then the bars that closed while we were connecting
    // (oldest first), then the bar forming right now.
    let opening = futures::stream::iter(
        std::iter::once(Ok(status_event(tag, &status, grain.as_deref(), poll)))
            .chain(lines.into_iter().map(Ok))
            .chain(
                caught_up
                    .into_iter()
                    .map(move |b| Ok(sse_event("bar", tag, &live::hub::bar_to_event(&b)))),
            )
            .chain(
                snapshot
                    .into_iter()
                    .map(move |e| Ok(sse_event("snapshot", tag, &e))),
            ),
    );
    let updates = BroadcastStream::new(rx).filter_map(move |m| {
        let grain = grain.clone();
        async move {
            match m {
                Ok(live::hub::LiveMsg::Bar(e)) => Some(Ok(sse_event("bar", tag, &e))),
                Ok(live::hub::LiveMsg::Status(s)) => {
                    Some(Ok(status_event(tag, &s, grain.as_deref(), poll)))
                }
                // A bar subscription carries no quote. A lagging viewer's dropped messages
                // are skipped; it resyncs from the snapshot.
                Ok(live::hub::LiveMsg::Quote(_)) | Err(_) => None,
            }
        }
    });
    let bars = opening.chain(updates).map(move |ev| {
        let _keep = &guard;
        ev
    });
    let Some(quotes) = quotes else { return Ok(Box::pin(bars)) };
    // The bars decide when the stream ends: their channel closing is what tells the viewer to
    // reconnect (a subscription restarted to start or stop recording), and a quote channel
    // still open must not keep a dead pane connected.
    let merged = futures::stream::select(
        bars.map(Some).chain(futures::stream::once(async { None })),
        quotes.map(Some),
    )
    .take_while(|ev| futures::future::ready(ev.is_some()))
    .filter_map(futures::future::ready);
    Ok(Box::pin(merged))
}

/// One instrument's quote subscription as SSE: the latest quote right away, then at most one
/// per [`QUOTE_EVERY`], always the newest (a value held back is sent when the period ends, so
/// the last move is never lost). Its status rides as `quote_status`, with `source` saying
/// where the quote comes from.
fn quote_stream(sub: live::hub::Subscription, tag: Option<usize>, source: &'static str) -> EventStream {
    use tokio::sync::broadcast::error::RecvError;
    use tokio::time::Instant;
    let live::hub::Subscription { rx, quote, status, guard, .. } = sub;
    let quote_event = move |q: &live::LiveQuote| tagged_event("quote", tag, q.to_wire());
    let status_of = move |s: &live::hub::LiveStatus| {
        tagged_event(
            "quote_status",
            tag,
            json!({ "state": s.state, "code": s.code, "message": s.message, "source": source }),
        )
    };
    let opening = futures::stream::iter(
        std::iter::once(Ok(status_of(&status))).chain(quote.iter().map(|q| Ok(quote_event(q)))).collect::<Vec<_>>(),
    );
    // (receiver, quote held back, when the last one went out, guard)
    // As if the last one went out a period ago, so the first quote is not held back.
    let start = (rx, None::<live::LiveQuote>, Instant::now().checked_sub(QUOTE_EVERY).unwrap_or_else(Instant::now), guard);
    let updates = futures::stream::unfold(start, move |(mut rx, mut held, mut sent, guard)| async move {
        loop {
            let due = sent + QUOTE_EVERY;
            let msg = match held {
                Some(_) => tokio::select! {
                    m = rx.recv() => Some(m),
                    _ = tokio::time::sleep_until(due) => None,
                },
                None => Some(rx.recv().await),
            };
            match msg {
                None => {
                    let q = held.take()?;
                    sent = Instant::now();
                    return Some((Ok(quote_event(&q)), (rx, held, sent, guard)));
                }
                Some(Ok(live::hub::LiveMsg::Quote(q))) => {
                    if Instant::now() >= due {
                        held = None;
                        sent = Instant::now();
                        return Some((Ok(quote_event(&q)), (rx, held, sent, guard)));
                    }
                    held = Some(q);
                }
                Some(Ok(live::hub::LiveMsg::Status(s))) => {
                    return Some((Ok(status_of(&s)), (rx, held, sent, guard)));
                }
                // Quotes superseded while this viewer was slow: the next one is the news.
                Some(Ok(live::hub::LiveMsg::Bar(_))) | Some(Err(RecvError::Lagged(_))) => {}
                Some(Err(RecvError::Closed)) => return None,
            }
        }
    });
    Box::pin(opening.chain(updates))
}

/// The connector this live feed spends: the one asked for, or the oldest the calling module
/// (histviz, scanner or robots) is granted for that provider. A robot falls back to the
/// legacy Backtest grant.
///
/// A named connector is checked three ways (it exists, it belongs to this provider, and the
/// calling module is granted it) because the id arrives from the client and the grant is the whole
/// point of the broker. A provider with no granted connector is an error the user can act on
/// ("grant one"), never a silent fallback onto a key they parked for another module.
async fn pick_stream_connector(
    state: &AppState,
    q: &StreamQuery,
    module: &str,
) -> Result<conn_store::ConnectorRow, ApiError> {
    let viewer = if module == crate::robots::DATA_MODULE { "Trading Bots" } else { "the chart" };
    // A robot from before Robots was a data module read through Backtest's grant: still served.
    let robots = module == crate::robots::DATA_MODULE;
    if let Some(id) = q.connector {
        let c = conn_store::get(&state.pool, id)
            .await?
            .ok_or_else(|| ApiError::not_found("connector not found"))?;
        if c.provider != q.provider {
            return Err(ApiError::bad_request(&format!(
                "connector {} is a {} connector, not {}",
                c.name, c.provider, q.provider
            )));
        }
        if !(c.allows(module) || robots && crate::robots::streams_for_robots(&c)) {
            return Err(ApiError::bad_request(&format!(
                "connector {} is not granted to {viewer}",
                c.name
            )));
        }
        return Ok(c);
    }
    let found = match conn_store::default_for_module(&state.pool, &q.provider, module).await? {
        None if robots => conn_store::default_for_module(&state.pool, &q.provider, crate::robots::LEGACY_DATA_MODULE).await?,
        other => other,
    };
    found
        .ok_or_else(|| {
            ApiError::bad_request(&format!(
                "no {} connector is granted to {viewer} — add one, or grant an existing one \
                 to {viewer} in the data broker",
                q.provider
            ))
        })
}

/// The closed bars between what the viewer has and what the live feed will start sending.
///
/// Cheapest source first: the catalog covers it for free when the instrument is stored, and
/// only the tail the store cannot reach costs a provider request. Best-effort throughout —
/// a catch-up that fails must not stop the stream from opening, it only leaves the hole this
/// is trying to close, which is where we were before.
async fn catch_up(
    state: &AppState,
    target: &LiveTarget,
    since: Option<&str>,
) -> Vec<otw_store::histdata::Bar> {
    let Some(since) = since.and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok()) else {
        return Vec::new();
    };
    let Ok(tf) = histdata::timeframe_secs(&target.timeframe) else {
        return Vec::new();
    };
    let step = time::Duration::seconds(tf);
    let now = OffsetDateTime::now_utc();
    let Some((from, to)) = catch_up_window(since, step, now) else {
        return Vec::new();
    };

    let mut rows: Vec<otw_store::histdata::Bar> = Vec::new();
    if let Some(id) = target.dataset_id {
        rows = store::read_bars(&state.pool, id, Some(from), Some(to), CATCH_UP_MAX)
            .await
            .unwrap_or_default();
    }
    // Whatever the store could not answer, asked of the provider once. `newest` is the last
    // bar we hold, so a covered seam spends nothing — and the test is for a *closed* bar
    // being missing (two steps), not merely a period having started, or every subscribe
    // would buy one request for a bar that is still forming and gets filtered out below.
    let newest = rows.last().map(|b| b.ts).unwrap_or(since);
    if to - newest >= step * 2 {
        if let Ok(connector) = histdata::connector_for(&target.provider) {
            let secrets = conn_store::load_creds(&state.pool, &state.cipher, target.connector_id)
                .await
                .unwrap_or_default();
            match connector
                .fetch_chunk(
                    &state.http,
                    &secrets,
                    &target.ticker,
                    &target.asset_type,
                    &target.timeframe,
                    ask_from(newest + step, to, step),
                    to,
                )
                .await
            {
                Ok(chunk) => rows.extend(chunk.bars),
                Err(e) => tracing::warn!("live catch-up {}: {e:#}", target.ticker),
            }
        }
    }
    rows.retain(|b| b.ts >= from && b.ts + step <= to);
    rows.sort_by_key(|b| b.ts);
    rows.dedup_by_key(|b| b.ts);
    rows
}

/// The `[from, to]` a catch-up should ask about, or `None` when there is nothing to catch up.
///
/// `since` is the newest bar the viewer holds and may still be forming, so the window opens
/// at the next period. It is worth asking only once a *whole* period has passed since then:
/// a bar is closed when its own end is behind `now`, which is stated in periods rather than
/// by bucketing `now` so it holds for a provider whose bars are not epoch-aligned. Sending a
/// forming bar as a closed one would make the chart finalize a candle that is still moving —
/// the snapshot that follows is what owns that bar.
/// The fewest bars a provider request asks for.
///
/// A top-up after the last stored bar is a candle or two, and a window that short is a poor
/// request whoever serves it: Interactive Brokers refuses it outright (error 321, the
/// duration is invalid for the bar size) and a paging provider can answer a one-bar window
/// with nothing at all. Both leave the same hole at the right edge of the chart.
const MIN_ASK_BARS: i32 = 30;

/// Where to start asking for `(from, to)`: the window itself, widened backwards when it is
/// too short to be worth a request.
///
/// Widening is free. The extra bars are ones the store already holds, they come back to an
/// upsert or to a caller that filters and dedups against the window it actually asked for,
/// and it is one request either way.
fn ask_from(
    from: OffsetDateTime,
    to: OffsetDateTime,
    step: time::Duration,
) -> OffsetDateTime {
    (to - step * MIN_ASK_BARS).min(from)
}

fn catch_up_window(
    since: OffsetDateTime,
    step: time::Duration,
    now: OffsetDateTime,
) -> Option<(OffsetDateTime, OffsetDateTime)> {
    let from = since + step;
    // Nothing has closed since the viewer's last bar.
    if from + step > now {
        return None;
    }
    // Too far behind to walk forward one bar at a time: this is a stale window, not a seam,
    // and reloading the series is both cheaper and more correct.
    if (now - from).whole_seconds() / step.whole_seconds().max(1) > CATCH_UP_MAX {
        return None;
    }
    Some((from, now))
}

fn sse_event(kind: &'static str, tag: Option<usize>, e: &live::LiveEvent) -> Frame {
    tagged_event(kind, tag, e.to_wire())
}

/// The feed's condition, as its own event kind. A `stopped` status is the end of the line —
/// the supervisor will not retry — so the client shows it and stops waiting for bars.
/// `grain` is what the socket publishes underneath (see [`live::source_grain_label`]), and
/// `poll_secs` how often a polled feed asks (absent on every other feed).
fn status_event(tag: Option<usize>, s: &live::hub::LiveStatus, grain: Option<&str>, poll: Option<u64>) -> Frame {
    let mut payload = json!({ "state": s.state, "code": s.code, "message": s.message, "grain": grain });
    if let Some(secs) = poll {
        payload["poll_secs"] = json!(secs);
    }
    tagged_event("status", tag, payload)
}

/// One live event, carrying the pane index when the stream serves a whole workspace. The
/// single-instrument route passes `None` and its payloads stay exactly what they were.
fn tagged_event(kind: &'static str, tag: Option<usize>, mut payload: Value) -> Frame {
    if let (Some(i), Some(obj)) = (tag, payload.as_object_mut()) {
        obj.insert("i".into(), json!(i));
    }
    Frame::json(kind, &payload)
}

// ── Visualization chart settings (single global JSON blob) ──────────────────────

const CHART_SETTINGS_KEY: &str = "histviz.chart_settings";

/// Saved chart settings, or `null` if never customized (client applies its defaults).
async fn get_chart_settings(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let raw = otw_store::settings::get(&state.pool, CHART_SETTINGS_KEY)
        .await
        .map_err(ApiError::from)?;
    let out = match raw {
        Some(s) if !s.trim().is_empty() => serde_json::from_str::<Value>(&s).unwrap_or(Value::Null),
        _ => Value::Null,
    };
    Ok(Json(out))
}

/// Replace the saved chart settings with the posted JSON object.
async fn set_chart_settings(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    let serialized = serde_json::to_string(&body)
        .map_err(|e| ApiError::bad_request(&format!("invalid settings: {e}")))?;
    otw_store::settings::set(&state.pool, CHART_SETTINGS_KEY, &serialized)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(body))
}

/// A library indicator was deleted: take its studies off the saved chart templates.
pub(crate) async fn forget_indicator_in_templates(pool: &sqlx::PgPool, id: Uuid) -> anyhow::Result<()> {
    let Some(raw) = otw_store::settings::get(pool, CHART_SETTINGS_KEY).await? else { return Ok(()) };
    let Ok(mut settings) = serde_json::from_str::<Value>(&raw) else { return Ok(()) };
    let id = id.to_string();
    let mut hit = false;
    if let Some(list) = settings.get_mut("chartTemplates").and_then(Value::as_array_mut) {
        for tpl in list {
            if let Some(studies) = tpl.get_mut("instances") {
                hit |= otw_store::histviz::drop_indicator_studies(studies, &id);
            }
        }
    }
    if hit {
        otw_store::settings::set(pool, CHART_SETTINGS_KEY, &serde_json::to_string(&settings)?).await?;
    }
    Ok(())
}

// ── Downloads ──────────────────────────────────────────────────────────────────

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct DownloadBody {
    /// The connector to download through (preferred). When absent, `provider` must be
    /// set and the provider's default connector is used (MCP / legacy clients).
    connector_id: Option<Uuid>,
    /// Provider id, e.g. "binance" — see /api/connectors/providers.
    provider: Option<String>,
    /// One of the provider's asset_types, e.g. "crypto" — see /api/connectors/providers.
    asset_type: String,
    /// Symbol in the provider's format, e.g. "BTCUSDT" for binance.
    ticker: String,
    /// One of the provider's timeframes, e.g. "1h".
    timeframe: String,
    /// RFC3339 inclusive start, e.g. "2024-07-19T00:00:00Z".
    from: String,
    /// RFC3339 exclusive end.
    to: String,
    /// Extra symbols to queue alongside `ticker` (batch download).
    #[serde(default)]
    tickers: Vec<String>,
    /// Extra timeframes to queue alongside `timeframe` (batch download).
    #[serde(default)]
    timeframes: Vec<String>,
    /// Queue nothing: answer with the `estimate` block only. Lets the form show what a
    /// batch will cost in provider requests before the user commits to it.
    #[serde(default)]
    estimate_only: bool,
}

/// Ceiling on one batch, so a paste of a few hundred symbols can't flood the queue.
const MAX_BATCH_JOBS: usize = 100;

/// `first` plus `rest`, trimmed, empties dropped, order kept, duplicates removed.
fn merge_list(first: &str, rest: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in std::iter::once(first).chain(rest.iter().map(|s| s.as_str())) {
        let v = v.trim();
        if !v.is_empty() && !out.iter().any(|k| k == v) {
            out.push(v.to_string());
        }
    }
    out
}

fn parse_rfc3339(s: &str, field: &str) -> Result<OffsetDateTime, ApiError> {
    OffsetDateTime::parse(s.trim(), &Rfc3339)
        .map_err(|_| ApiError::bad_request(&format!("invalid {field} (need RFC3339)")))
}

async fn start_download(
    State(state): State<AppState>,
    Json(b): Json<DownloadBody>,
) -> Result<Json<Value>, ApiError> {
    // One request can queue several instruments: every ticker × every timeframe, all on the
    // same connector and the same window. A single pair behaves exactly as before.
    let tickers = merge_list(&b.ticker, &b.tickers);
    if tickers.is_empty() {
        return Err(ApiError::bad_request("ticker is required"));
    }
    let timeframes = merge_list(&b.timeframe, &b.timeframes);
    if timeframes.is_empty() {
        return Err(ApiError::bad_request("timeframe is required"));
    }
    if tickers.len() * timeframes.len() > MAX_BATCH_JOBS {
        return Err(ApiError::bad_request(&format!(
            "too many downloads at once ({} tickers × {} timeframes, max {MAX_BATCH_JOBS})",
            tickers.len(),
            timeframes.len()
        )));
    }
    // Resolve the connector: explicit id wins; a bare provider (MCP / legacy clients)
    // maps to that provider's default connector when one exists.
    let (connector_id, provider) = match (b.connector_id, b.provider.as_deref()) {
        (Some(id), _) => {
            let c = conn_store::get(&state.pool, id)
                .await?
                .ok_or_else(|| ApiError::not_found("connector not found"))?;
            (Some(id), c.provider)
        }
        (None, Some(p)) => {
            let c = conn_store::default_for(&state.pool, p).await?;
            (c.map(|c| c.id), p.to_string())
        }
        (None, None) => {
            return Err(ApiError::bad_request("connector_id or provider is required"));
        }
    };
    // Enforce the capability matrix server-side (the UI greys these out, but never trust it).
    // One unsupported timeframe in a batch is reported and skipped, not fatal; if none is
    // supported the request fails as a single download always did.
    let mut errors: Vec<Value> = Vec::new();
    let mut usable: Vec<&str> = Vec::new();
    for tf in &timeframes {
        match histdata::validate_request(&provider, &b.asset_type, tf) {
            Ok(_) => usable.push(tf.as_str()),
            Err(e) => errors.push(json!({ "timeframe": tf, "error": e.to_string() })),
        }
    }
    if usable.is_empty() {
        let mut msg = errors
            .first()
            .and_then(|e| e["error"].as_str().map(str::to_string))
            .unwrap_or_else(|| "unsupported timeframe".into());
        // The connector does not serve this kind of instrument: name the ones that do, so the
        // next call is not another guess (audit AGENT_MACD_RUN2 #7).
        let wrong_asset = histdata::connector_for(&provider)
            .is_ok_and(|k| !k.capability().asset_types.contains(&b.asset_type.as_str()));
        if wrong_asset {
            msg.push_str(&ready_connectors_note(&state, &b.asset_type, &timeframes[0]).await?);
        }
        return Err(ApiError::bad_request(&msg));
    }
    let from = parse_rfc3339(&b.from, "from")?;
    let to = parse_rfc3339(&b.to, "to")?;
    if from >= to {
        return Err(ApiError::bad_request("'from' must be before 'to'"));
    }

    // What this will cost the provider, before anything is written. The same block rides
    // back with a real queueing, so the page can say why a batch is about to wait.
    let estimate = estimate_cost(&state, connector_id, &provider, &tickers, &usable, from, to).await;
    if b.estimate_only {
        return Ok(Json(json!({ "estimate": estimate, "errors": errors })));
    }

    // A batch is one submission: its jobs share a `batch_id` so the page can summarize them
    // and cancel what is left in one click. A lone download keeps no batch.
    let batch_id = (tickers.len() * usable.len() > 1).then(Uuid::new_v4);
    let mut queued: Vec<Value> = Vec::new();
    for ticker in &tickers {
        for timeframe in &usable {
            let dataset_id =
                store::upsert_dataset(&state.pool, &provider, &b.asset_type, ticker, timeframe)
                    .await?;
            let job_id = store::enqueue_job(
                &state.pool,
                &store::NewJob {
                    dataset_id,
                    connector_id,
                    provider: &provider,
                    asset_type: &b.asset_type,
                    ticker,
                    timeframe,
                    range_from: from,
                    range_to: to,
                    kind: "download",
                    batch_id,
                },
            )
            .await?;
            queued.push(json!({
                "ticker": ticker,
                "timeframe": timeframe,
                "job_id": job_id,
                "dataset_id": dataset_id,
            }));
        }
    }
    // `job_id`/`dataset_id` stay at the top level (first pair queued) so single-download
    // callers, MCP agents included, read the same shape they always have.
    Ok(Json(json!({
        "job_id": queued[0]["job_id"],
        "dataset_id": queued[0]["dataset_id"],
        "batch_id": batch_id,
        "jobs": queued,
        "errors": errors,
        "estimate": estimate,
    })))
}

/// How many provider requests a (batch) download needs, against the connector's declared
/// quota. Chunk count per pair mirrors the worker's own paging: one request per
/// `max_bars_per_req` bars of the window. Everything here is advisory — the quota is
/// observe-only at queue time, the worker is what actually waits for it.
async fn estimate_cost(
    state: &AppState,
    connector_id: Option<Uuid>,
    provider: &str,
    tickers: &[String],
    timeframes: &[&str],
    from: OffsetDateTime,
    to: OffsetDateTime,
) -> Value {
    let cap = match histdata::connector_for(provider) {
        Ok(c) => c.capability(),
        Err(_) => return Value::Null,
    };
    let span = (to - from).whole_seconds().max(0);
    let mut requests: i64 = 0;
    for tf in timeframes {
        let Ok(secs) = histdata::timeframe_secs(tf) else { continue };
        requests += tickers.len() as i64 * pages_for(span, secs, cap.max_bars_per_req);
    }
    // Wall-clock floor: the worker paces requests to stay under the published limit.
    let seconds = requests * cap.min_interval_ms as i64 / 1000;
    let (used, max, period, resets_at) = quota_now(state, connector_id).await;
    json!({
        "jobs": tickers.len() * timeframes.len(),
        "requests": requests,
        "seconds": seconds,
        "quota_used": used,
        "quota_max": max,
        "quota_period": period,
        "quota_resets_at": resets_at,
        // True when the batch cannot fit in what is left of the window: the worker will
        // download what it can, then park until the quota rolls over.
        "over_quota": max.is_some_and(|m| used + requests > m),
    })
}

/// The connector's declared quota as it stands: (used, max, period, resets_at). Zero and no
/// cap when the connector declares none.
async fn quota_now(state: &AppState, connector_id: Option<Uuid>) -> (i64, Option<i64>, String, String) {
    let quota = match connector_id {
        Some(id) => otw_store::api_quota::get(&state.pool, &crate::connectors_api::quota_scope(id))
            .await
            .ok()
            .flatten(),
        None => None,
    };
    match quota {
        Some(q) => (q.used, q.max_requests, q.period, q.resets_at.format(&Rfc3339).unwrap_or_default()),
        None => (0, None, String::new(), String::new()),
    }
}

async fn jobs(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let jobs = store::list_jobs(&state.pool, 50).await?;
    Ok(Json(json!({ "jobs": jobs })))
}

/// Stop one job. Queued or parked, it ends immediately; running, it is asked to stop and
/// the worker drops the chunk in flight within a second, keeping the bars already written.
async fn cancel_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let status = store::cancel_job(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("job is already finished"))?;
    Ok(Json(json!({ "id": id, "status": status })))
}

/// Queue a failed, cancelled or partial job again, from where it stopped. A download whose
/// dataset went with its cancel gets it back and starts over.
async fn retry_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let job = store::get_job(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("job not found"))?;
    if !matches!(job.status.as_str(), "error" | "cancelled" | "partial") {
        return Err(ApiError::bad_request("only a failed, cancelled or partial job can be started again"));
    }
    let dataset = match job.dataset_id {
        Some(_) => None,
        None if job.kind == "download" => {
            Some(store::upsert_dataset(&state.pool, &job.provider, &job.asset_type, &job.ticker, &job.timeframe).await?)
        }
        None => return Err(ApiError::bad_request("this job's dataset no longer exists: download the window again")),
    };
    let job = store::retry_job(&state.pool, id, dataset)
        .await?
        .ok_or_else(|| ApiError::bad_request("only a failed, cancelled or partial job can be started again"))?;
    Ok(Json(json!({ "id": id, "status": job.status })))
}

/// Stop every job of a batch that has not finished yet.
async fn cancel_batch(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let cancelled = store::cancel_batch(&state.pool, id).await?;
    // Nothing live left to cancel is fine; a batch that never existed is not.
    if cancelled == 0 && !store::batch_exists(&state.pool, id).await? {
        return Err(ApiError::not_found("batch not found"));
    }
    Ok(Json(json!({ "batch_id": id, "cancelled": cancelled })))
}

// ── Preview (look now, store later) ──────────────────────────────────────────────
//
// The chart can open any instrument a connector serves, not only what was downloaded:
// the preview fetches bars through the connector and returns them without writing a
// single row. Saving is a separate, explicit click — it queues an ordinary download job
// over the same window, so the bars land in the normal catalog and consolidate with
// whatever was already stored (`write_bars` upserts on (dataset, ts)).

/// Trailing bars a preview pulls when the client doesn't say, and the ceiling it may ask.
const PREVIEW_DEFAULT_BARS: i64 = 500;
const PREVIEW_MAX_BARS: i64 = 5_000;
/// Cap on provider round-trips for one preview: a connector that pages 200 bars at a time
/// must not turn one click into an unbounded burst against the user's API plan.
const PREVIEW_MAX_CHUNKS: usize = 12;

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct PreviewBody {
    /// Connector to fetch through (preferred); must be granted to the chart module.
    connector_id: Option<Uuid>,
    /// Provider id, when no connector is named (uses that provider's default connector).
    provider: Option<String>,
    asset_type: String,
    ticker: String,
    timeframe: String,
    /// Trailing bars to fetch (default 500, capped 5000).
    bars: Option<i64>,
}

/// Resolve `connector_id` / `provider` to a (connector, provider) pair, checking that the
/// connector is granted to `module`. Mirrors the download resolution, plus the grant.
async fn resolve_source(
    state: &AppState,
    connector_id: Option<Uuid>,
    provider: Option<&str>,
    module: &str,
) -> Result<(Option<Uuid>, String), ApiError> {
    match (connector_id, provider) {
        (Some(id), _) => {
            let c = conn_store::get(&state.pool, id)
                .await?
                .ok_or_else(|| ApiError::not_found("connector not found"))?;
            if !c.allows(module) {
                return Err(ApiError::bad_request(&format!(
                    "connector '{}' is not granted to {module}",
                    c.name
                )));
            }
            Ok((Some(id), c.provider))
        }
        (None, Some(p)) => {
            let c = conn_store::default_for(&state.pool, p).await?;
            Ok((c.map(|c| c.id), p.to_string()))
        }
        (None, None) => Err(ApiError::bad_request("connector_id or provider is required")),
    }
}

/// POST /api/histdata/preview — fetch the trailing window straight from the provider and
/// return it. Nothing is written; `stored` reports whether a dataset for these coordinates
/// already exists, so the UI can offer "save" vs "update".
async fn preview(
    State(state): State<AppState>,
    Json(b): Json<PreviewBody>,
) -> Result<Json<Value>, ApiError> {
    let ticker = b.ticker.trim();
    if ticker.is_empty() {
        return Err(ApiError::bad_request("ticker is required"));
    }
    let (connector_id, provider) =
        resolve_source(&state, b.connector_id, b.provider.as_deref(), "histviz").await?;
    let cap = histdata::validate_request(&provider, &b.asset_type, &b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let tf_secs = histdata::timeframe_secs(&b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let want = b.bars.unwrap_or(PREVIEW_DEFAULT_BARS).clamp(1, PREVIEW_MAX_BARS);

    let to = OffsetDateTime::now_utc();
    let from = to - time::Duration::seconds(tf_secs * want);
    let secrets = match connector_id {
        Some(id) => conn_store::load_creds(&state.pool, &state.cipher, id).await?,
        None => Default::default(),
    };
    let connector = histdata::connector_for(&provider)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let step = tf_secs * cap.max_bars_per_req.max(1) as i64;

    let mut rows: Vec<otw_store::histdata::Bar> = Vec::new();
    let mut cursor = from;
    let mut chunks = 0usize;
    while cursor < to && chunks < PREVIEW_MAX_CHUNKS {
        let chunk_to = (cursor + time::Duration::seconds(step)).min(to);
        if let Some(id) = connector_id {
            // Display-only counter; a failed write must not block the fetch.
            let _ = otw_store::api_quota::bump(&state.pool, &crate::connectors_api::quota_scope(id))
                .await;
        }
        let chunk = connector
            .fetch_chunk(
                &state.http,
                &secrets,
                ticker,
                &b.asset_type,
                &b.timeframe,
                cursor,
                chunk_to,
            )
            .await
            .map_err(|e| ApiError::bad_request(&format!("{e:#}")))?;
        rows.extend(chunk.bars);
        cursor = chunk_to;
        chunks += 1;
    }
    // Providers may overlap pages or ignore the window; normalize to a clean series.
    rows.sort_by_key(|b| b.ts);
    rows.dedup_by_key(|b| b.ts);
    if rows.len() as i64 > want {
        rows.drain(..rows.len() - want as usize);
    }
    if rows.is_empty() {
        return Err(ApiError::bad_request(&format!(
            "{provider} returned no bars for {ticker} ({} {})",
            b.asset_type, b.timeframe
        )));
    }

    let stored = store::find_dataset(&state.pool, &provider, &b.asset_type, ticker, &b.timeframe)
        .await?
        .map(|d| json!({ "id": d.id, "bar_count": d.bar_count }));
    let mut out = bars_payload(&rows);
    out["provider"] = json!(provider);
    out["asset_type"] = json!(b.asset_type);
    out["ticker"] = json!(ticker);
    out["timeframe"] = json!(b.timeframe);
    out["stream"] = json!(live::stream_capable_for(&provider, &b.asset_type, &b.timeframe));
    out["stream_timeframes"] = json!(live::stream_timeframes(&provider));
    out["stream_note"] = json!(live::stream_note(&provider));
    out["stored"] = stored.unwrap_or(Value::Null);
    Ok(Json(out))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct SavePreviewBody {
    connector_id: Option<Uuid>,
    provider: Option<String>,
    asset_type: String,
    ticker: String,
    timeframe: String,
    /// Trailing bars to persist — the same window the preview showed. Ignored when an
    /// explicit `from`/`to` pair is given.
    bars: Option<i64>,
    /// Explicit window start (RFC3339) — what the chart has actually loaded.
    from: Option<String>,
    /// Explicit window end (RFC3339). Defaults to now when only `from` is given.
    to: Option<String>,
}

/// POST /api/histdata/preview/save — persist what the chart is showing by queueing the
/// normal download job for that window. Re-downloading server-side (rather than trusting
/// the bars the browser holds) keeps a single write path and consolidates with existing
/// rows through the same upsert every download uses. Either give an explicit `from`/`to`
/// (the loaded window) or a trailing `bars` count.
async fn save_preview(
    State(state): State<AppState>,
    Json(b): Json<SavePreviewBody>,
) -> Result<Json<Value>, ApiError> {
    let ticker = b.ticker.trim();
    if ticker.is_empty() {
        return Err(ApiError::bad_request("ticker is required"));
    }
    let (connector_id, provider) =
        resolve_source(&state, b.connector_id, b.provider.as_deref(), "histviz").await?;
    histdata::validate_request(&provider, &b.asset_type, &b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let tf_secs = histdata::timeframe_secs(&b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let to = match b.to.as_deref() {
        Some(s) => parse_rfc3339(s, "to")?,
        None => OffsetDateTime::now_utc(),
    };
    let from = match b.from.as_deref() {
        Some(s) => parse_rfc3339(s, "from")?,
        None => {
            let want = b.bars.unwrap_or(PREVIEW_DEFAULT_BARS).clamp(1, PREVIEW_MAX_BARS);
            to - time::Duration::seconds(tf_secs * want)
        }
    };
    if from >= to {
        return Err(ApiError::bad_request("'from' must be before 'to'"));
    }

    let dataset_id =
        store::upsert_dataset(&state.pool, &provider, &b.asset_type, ticker, &b.timeframe).await?;
    let job_id = store::enqueue_job(
        &state.pool,
        &store::NewJob {
            dataset_id,
            connector_id,
            provider: &provider,
            asset_type: &b.asset_type,
            ticker,
            timeframe: &b.timeframe,
            range_from: from,
            range_to: to,
            kind: "download",
            batch_id: None,
        },
    )
    .await?;
    Ok(Json(json!({ "dataset_id": dataset_id, "job_id": job_id })))
}

// ── Symbol lookup ────────────────────────────────────────────────────────────────
//
// The chart opens any instrument a connector serves, so the user must be able to *find*
// it: one search box over every connector granted to the chart, or over the subset they
// ticked. Providers without a search endpoint are reported in `notes` rather than
// silently dropped — their symbols are typed by hand.

/// Hits returned per connector, and across all of them.
const SYMBOLS_PER_CONNECTOR: usize = 12;
const SYMBOLS_TOTAL: usize = 60;

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct SymbolsQuery {
    /// Free text: symbol fragment or name.
    q: Option<String>,
    /// Restrict to one asset type, in the histdata vocabulary (`equity`, `fx`, `crypto`,
    /// ...). A type no provider serves is a 400; the journal's `stock`/`forex` too, with
    /// the word to use.
    asset_type: Option<String>,
    /// Comma-separated connector ids (the whitelist). Absent = every granted connector. A
    /// malformed id is a 400; an id not granted is reported in `notes`.
    connectors: Option<String>,
    limit: Option<usize>,
    /// Whose grants the lookup spends: `histviz` (default), `scanner`, `options` or
    /// `histdata` (the download form checks a ticker before it queues the job).
    module: Option<String>,
}

/// GET /api/histdata/symbols — instrument lookup across the connectors the chart may use.
async fn symbols(
    State(state): State<AppState>,
    ip: Option<axum::Extension<crate::demo::ClientIp>>,
    Query(q): Query<SymbolsQuery>,
) -> Result<Json<Value>, ApiError> {
    demo_series_allowed(ip)?;
    let needle = q.q.unwrap_or_default();
    let asset_type = symbol_asset_type(q.asset_type.as_deref().unwrap_or(""))?;
    let per = q.limit.unwrap_or(SYMBOLS_PER_CONNECTOR).clamp(1, 50);

    // A malformed id is refused: dropping it widened the search to every connector.
    let wanted: Vec<Uuid> = match q.connectors.as_deref() {
        None => Vec::new(),
        Some(s) => s
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(|p| {
                Uuid::parse_str(p).map_err(|_| {
                    ApiError::bad_request(&format!("connectors: {p:?} is not a connector id (uuid)"))
                })
            })
            .collect::<Result<_, _>>()?,
    };
    let module = match q.module.as_deref() {
        None | Some("histviz") => "histviz",
        Some("scanner") => "scanner",
        Some("options") => "options",
        Some("histdata") => "histdata",
        Some(other) => return Err(ApiError::bad_request(&format!("symbol lookup is not offered to {other}"))),
    };
    let rows = conn_store::list_for_module(&state.pool, module).await?;

    // Mark hits already in the catalog so the UI can say "you have this one".
    let stored: std::collections::HashSet<(String, String)> =
        store::list_datasets(&state.pool)
            .await?
            .into_iter()
            .map(|d| (d.provider, d.ticker.to_ascii_uppercase()))
            .collect();

    let mut results: Vec<Value> = Vec::new();
    let mut notes: Vec<Value> = Vec::new();
    // A well-formed id that is not granted says so instead of answering nothing.
    for id in wanted.iter().filter(|id| !rows.iter().any(|c| c.id == **id)) {
        notes.push(json!({
            "connector_id": id,
            "code": "not_granted",
            "message": format!("connector {id} is not granted to {module}"),
        }));
    }
    let mut served_by_any = asset_type.is_empty();
    let mut served_types: std::collections::BTreeSet<&str> = Default::default();
    for c in rows {
        if !wanted.is_empty() && !wanted.contains(&c.id) {
            continue;
        }
        let Ok(connector) = histdata::connector_for_row(&c) else {
            continue;
        };
        let cap = connector.capability();
        // A value source serves no instrument (its series live in Fundamentals): it has
        // nothing to answer a chart's symbol search with.
        if histdata::kinds::serves_values(&c.provider) {
            continue;
        }
        served_types.extend(cap.asset_types.iter().copied());
        // Asked for an asset type this provider doesn't serve: skip it, the connector has
        // nothing to say about e.g. options. When no selected connector serves it, one note
        // below says so.
        if !asset_type.is_empty() && !cap.asset_types.contains(&asset_type) {
            continue;
        }
        served_by_any = true;
        if !cap.searchable {
            notes.push(json!({
                "connector_id": c.id,
                "connector": c.name,
                "provider": c.provider,
                "code": "unsupported",
                "message": format!("{} has no symbol search — type the symbol directly", cap.label),
            }));
            continue;
        }
        let secrets = conn_store::load_creds(&state.pool, &state.cipher, c.id).await?;
        if let Some(missing) = missing_secret(cap, &secrets) {
            notes.push(json!({
                "connector_id": c.id,
                "connector": c.name,
                "provider": c.provider,
                "code": "auth",
                "message": format!("{} needs its '{missing}' credential", cap.label),
            }));
            continue;
        }
        match connector
            .search_symbols(&state.http, &secrets, &needle, asset_type, per)
            .await
        {
            Ok(hits) => {
                for h in hits {
                    if results.len() >= SYMBOLS_TOTAL {
                        break;
                    }
                    results.push(json!({
                        "connector_id": c.id,
                        "connector": c.name,
                        "provider": c.provider,
                        "label": cap.label,
                        "symbol": h.symbol,
                        "name": h.name,
                        "asset_type": h.asset_type,
                        "exchange": h.exchange,
                        "timeframes": cap.timeframes,
                        // Live reach is per asset type: a hit carries no timeframe yet, so
                        // the client pairs this with `stream_timeframes` to grey out the
                        // chips that cannot go live.
                        "stream": live::streams_asset(&c.provider, &h.asset_type),
                        "stream_timeframes": live::stream_timeframes(&c.provider),
                        "stream_note": live::stream_note(&c.provider),
                        "stored": stored.contains(&(c.provider.clone(), h.symbol.to_ascii_uppercase())),
                    }));
                }
            }
            Err(e) => notes.push(json!({
                "connector_id": c.id,
                "connector": c.name,
                "provider": c.provider,
                "code": notice_code(&format!("{e:#}")),
                "message": short_reason(&format!("{e:#}")),
            })),
        }
    }
    if !served_by_any {
        let list: Vec<&str> = served_types.into_iter().collect();
        notes.push(json!({
            "code": "asset_type",
            "message": format!(
                "no selected connector serves {asset_type}; they serve: {}",
                if list.is_empty() { "nothing".to_string() } else { list.join(", ") }
            ),
        }));
    }
    Ok(Json(json!({ "results": results, "notes": notes })))
}

/// The `asset_type` of a symbol lookup, in the histdata vocabulary: trimmed, lower-cased,
/// blank for "any". A type no provider serves at all is a 400, and the journal's word for
/// a histdata type (`stock`, `forex`) names the word to use instead of matching nothing.
fn symbol_asset_type(raw: &str) -> Result<&'static str, ApiError> {
    let t = raw.trim().to_ascii_lowercase();
    if t.is_empty() {
        return Ok("");
    }
    let mut known: Vec<&'static str> = histdata::capabilities()
        .into_iter()
        .flat_map(|c| c.asset_types.iter().copied())
        .collect();
    known.sort_unstable();
    known.dedup();
    if let Some(k) = known.iter().copied().find(|k| *k == t) {
        return Ok(k);
    }
    if let Some(h) = crate::journal_market::asset_type_for(&t).filter(|h| *h != t) {
        return Err(ApiError::bad_request(&format!(
            "asset_type {t:?} is the journal's word; histdata says {h:?}"
        )));
    }
    Err(ApiError::bad_request(&format!(
        "unknown asset_type {raw:?}: no provider serves it; valid: {}",
        known.join(", ")
    )))
}

#[cfg(test)]
mod symbols_tests {
    use super::symbol_asset_type;

    #[test]
    fn the_asset_type_is_histdata_vocabulary() {
        assert_eq!(symbol_asset_type("").ok(), Some(""));
        assert_eq!(symbol_asset_type(" Equity ").ok(), Some("equity"));
        let e = symbol_asset_type("stock").err().unwrap();
        assert_eq!(e.message(), r#"asset_type "stock" is the journal's word; histdata says "equity""#);
        let e = symbol_asset_type("forex").err().unwrap();
        assert!(e.message().contains(r#"histdata says "fx""#), "{}", e.message());
        let e = symbol_asset_type("bananas").err().unwrap();
        assert!(e.message().starts_with(r#"unknown asset_type "bananas": no provider serves it; valid: "#), "{}", e.message());
    }
}

/// The first required credential a connector is missing, if any.
fn missing_secret<'a>(
    cap: &'a histdata::Capability,
    secrets: &std::collections::HashMap<String, String>,
) -> Option<&'a str> {
    cap.required_secrets
        .iter()
        .copied()
        .find(|n| secrets.get(*n).map(|v| v.trim().is_empty()).unwrap_or(true))
}

/// Trim a provider error down to what a user can act on: the error chain's own words,
/// without the reqwest URL tail that would otherwise leak an API key into the UI.
fn short_reason(msg: &str) -> String {
    let cut = msg.find(" for url (").unwrap_or(msg.len());
    let s = msg[..cut].trim().trim_end_matches(':').trim();
    if s.len() > 240 {
        format!("{}…", &s[..240])
    } else {
        s.to_string()
    }
}

/// Sort a provider/transport failure into a code the UI can phrase for the user. The
/// message itself is always carried through — this only picks the icon and the tone.
pub(crate) fn notice_code(msg: &str) -> &'static str {
    let m = msg.to_ascii_lowercase();
    if m.contains("429")
        || m.contains("too many requests")
        || m.contains("rate limit")
        || m.contains("ratelimit")
        || m.contains("exceeded")
    {
        "rate_limit"
    } else if m.contains("api key")
        || m.contains("apikey")
        || m.contains("api_key")
        || m.contains("credential")
        || m.contains("unauthorized")
        || m.contains("not_authorized")
        || m.contains("401")
        || m.contains("403")
    {
        "auth"
    } else if m.contains("bad symbol")
        || m.contains("bad pair")
        || m.contains("bad product")
        || m.contains("no data")
        || m.contains("no bars")
        || m.contains("no series")
        || m.contains("404")
    {
        "symbol"
    } else if m.contains("days") || m.contains("history") || m.contains("range") {
        "depth"
    } else {
        "provider"
    }
}

// ── Chart series (stored + provider, gap-filled) ─────────────────────────────────
//
// The chart is not bound to a dataset: it asks for a *window* of an instrument and this
// endpoint answers with whatever it can — bars already in the catalog, plus the missing
// edges fetched through the connector. Nothing is written. One call = one slice; the
// client's "load more" button walks backwards a slice at a time, which is why no fetch
// ever happens without a user gesture.

/// One "load more" click, and the ceiling a client may ask for in a single slice.
const SLICE_BARS: i64 = 1_500;
const SLICE_MAX_BARS: i64 = 5_000;
/// Provider round-trips one slice may spend (a 300-bar pager still fits 1500 bars).
const SLICE_MAX_CHUNKS: usize = 12;

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct SeriesBody {
    /// Connector to read through (preferred); must be granted to the chart module.
    connector_id: Option<Uuid>,
    /// Provider id, when no connector is named (uses that provider's default connector).
    provider: Option<String>,
    asset_type: String,
    ticker: String,
    timeframe: String,
    /// Exclusive upper bound (RFC3339). Absent = now, i.e. the newest slice.
    to: Option<String>,
    /// Bars in this slice (default 1500, max 5000).
    bars: Option<i64>,
    /// Read stored bars only — never call the provider (no quota spent).
    #[serde(default)]
    stored_only: bool,
    /// The chart shows a stored dataset as it is: nothing is written (no bar, no confirmed
    /// gap), a dated future is not joined to its continuous series, and with `stored_only`
    /// the window ends at the newest stored bar and every hole in it is returned unchecked.
    #[serde(default)]
    dataset_view: bool,
}

/// One workspace's worth of instruments. Capped because a batch is one HTTP request but N
/// provider conversations: past this it is a download, not a chart refresh.
const BATCH_MAX: usize = 12;

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct SeriesBatchBody {
    items: Vec<SeriesBody>,
    /// Answer with one shared clock over the batch, so instruments drawn together sit on
    /// the same rows. Off by default: a workspace of unrelated panes has nothing to align.
    #[serde(default)]
    align: bool,
    /// The caller's own bars, when the clock has to be *theirs* rather than the batch's own
    /// union (a comparison overlay is drawn on the price pane's rows, not on a new set).
    clock: Option<ClockRef>,
}

/// A reference clock the caller already holds. The provider is part of it because refusing
/// an intraday cross-provider alignment needs to know whose stamps these are.
#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ClockRef {
    provider: Option<String>,
    ts: Vec<String>,
}

/// Chart reads that may reach a provider, in the public sandbox.
///
/// The series routes are the demo's only outbound market-data path (`/api/histdata` is
/// closed wholesale), and they are cheap enough to call in a loop: without a budget a
/// scripted visitor would walk years of history through the demo's IP until the provider
/// blocks it for everyone. Generous enough that scrolling back through a chart, which is
/// one call per slice, never notices it.
static DEMO_SERIES_QUOTA: crate::demo::WindowQuota =
    crate::demo::WindowQuota::new(600, 120, std::time::Duration::from_secs(600));

fn demo_series_allowed(
    ip: Option<axum::Extension<crate::demo::ClientIp>>,
) -> Result<(), ApiError> {
    if crate::demo::enabled() {
        // Requests that bypassed the gate (in-process MCP dispatch) share one bucket.
        let ip = ip.map(|e| e.0 .0).unwrap_or_else(|| "internal".to_string());
        if !DEMO_SERIES_QUOTA.allow(&ip) {
            return Err(ApiError::too_many(
                "the shared demo market-data budget is used up for now — try again in a few minutes",
            ));
        }
    }
    Ok(())
}

/// POST /api/histviz/series — a window of an instrument, stored bars first, provider only
/// for what is missing.
async fn series(
    State(state): State<AppState>,
    ip: Option<axum::Extension<crate::demo::ClientIp>>,
    Json(b): Json<SeriesBody>,
) -> Result<Json<Value>, ApiError> {
    demo_series_allowed(ip)?;
    Ok(Json(series_window(&state, &b).await?))
}

/// POST /api/histviz/series/batch , one window per instrument in a single round trip.
///
/// What a workspace opens with: four panes used to be four requests plus four connections,
/// and the client had no way to know what the set would cost before firing them. The
/// instruments are read **in order, one at a time**, on purpose: they routinely share a
/// connector, and a connector's quota and its rate limiter are both counted per account, so
/// firing them in parallel only trades a few milliseconds for a burst refusal.
///
/// A failure is per instrument, never for the batch: one pane pointing at a symbol its
/// provider does not know must not blank the other three, so its slot carries `error` and
/// the rest carry their bars.
async fn series_batch(
    State(state): State<AppState>,
    ip: Option<axum::Extension<crate::demo::ClientIp>>,
    Json(b): Json<SeriesBatchBody>,
) -> Result<Json<Value>, ApiError> {
    demo_series_allowed(ip)?;
    if b.items.is_empty() {
        return Err(ApiError::bad_request("items is required"));
    }
    if b.items.len() > BATCH_MAX {
        return Err(ApiError::bad_request(&format!(
            "a batch reads at most {BATCH_MAX} instruments"
        )));
    }
    if let Some(c) = &b.clock {
        if c.ts.len() as i64 > SLICE_MAX_BARS {
            return Err(ApiError::bad_request(&format!(
                "a reference clock holds at most {SLICE_MAX_BARS} bars"
            )));
        }
    }
    let mut out = Vec::with_capacity(b.items.len());
    for item in &b.items {
        out.push(match series_window(&state, item).await {
            Ok(v) => v,
            Err(e) => json!({
                "error": e.message(),
                "asset_type": item.asset_type,
                "ticker": item.ticker,
                "timeframe": item.timeframe,
            }),
        });
    }
    if !b.align {
        return Ok(Json(json!({ "results": out })));
    }
    // Align on the answers, never on what was asked for: an instrument that came back short
    // (or not at all) still has to leave the others on a clock that describes them.
    let served: Vec<AlignItem> = out
        .iter()
        .enumerate()
        .filter(|(_, r)| r.get("error").is_none())
        .map(|(i, r)| AlignItem {
            at: i,
            provider: r["provider"].as_str().unwrap_or_default().to_string(),
            timeframe: r["timeframe"].as_str().unwrap_or_default().to_string(),
            ts: r["ts"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                .unwrap_or_default(),
        })
        .collect();
    let aligned = align_batch(b.clock.as_ref(), &served);
    for (item, map) in served.iter().zip(aligned.maps) {
        if let Some(map) = map {
            out[item.at]["map"] = json!(map);
        }
    }
    Ok(Json(json!({ "results": out, "clock": aligned.clock })))
}

/// One answered instrument, reduced to what alignment needs.
struct AlignItem {
    /// Its slot in the batch's results, so a failed instrument does not shift the rest.
    at: usize,
    provider: String,
    timeframe: String,
    ts: Vec<String>,
}

/// The clock plus, per item, its row → bar index map (absent when it was not aligned).
struct AlignedBatch {
    clock: Value,
    maps: Vec<Option<Vec<Option<usize>>>>,
}

/// Put the batch on one bucket set, through the same [`align::merge`] the quant and backtest
/// sides use.
///
/// Two rules, both borrowed rather than invented:
///
/// - **A row is a period, not a timestamp.** Providers stamp the same daily close
///   differently (Binance at the candle open, 00:00 UTC; Alpaca at the New York session
///   start), so pairing them by raw timestamp slides one series a day against the other.
/// - **Intraday across providers is refused, not approximated**, exactly as
///   `/api/quant/portfolio` refuses it: a session-anchored 4h bar and an epoch-anchored one
///   are 90 minutes apart, and there is no honest bucket that holds both.
///
/// With a `base`, the rows *are* the caller's own bars: an overlay is drawn on the price
/// pane's candles, and giving it a wider clock would move the price series. Without one, the
/// rows are the union of what came back.
fn align_batch(base: Option<&ClockRef>, items: &[AlignItem]) -> AlignedBatch {
    let none = |items: &[AlignItem]| vec![None; items.len()];
    if items.is_empty() {
        return AlignedBatch { clock: Value::Null, maps: none(items) };
    }
    let mut timeframes: Vec<&str> = items.iter().map(|i| i.timeframe.as_str()).collect();
    timeframes.sort_unstable();
    timeframes.dedup();
    if timeframes.len() > 1 {
        return AlignedBatch {
            clock: refused(
                "mixed_timeframe",
                format!(
                    "one clock cannot hold {} at once, they are different periods",
                    timeframes.join(" and ")
                ),
            ),
            maps: none(items),
        };
    }
    let tf = crate::timeframe::Timeframe::parse(timeframes[0]).ok();
    let mut providers: Vec<&str> = items
        .iter()
        .map(|i| i.provider.as_str())
        .chain(base.and_then(|b| b.provider.as_deref()))
        .collect();
    providers.sort_unstable();
    providers.dedup();
    if providers.len() > 1 && tf.as_ref().is_some_and(|t| t.is_intraday()) {
        return AlignedBatch {
            clock: refused(
                "intraday_mixed",
                format!(
                    "{} bars from {} cannot be put on one clock: intraday periods are anchored                      differently per provider, so any pairing would be off by up to a period",
                    timeframes[0],
                    providers.join(", ")
                ),
            ),
            maps: none(items),
        };
    }

    let mut series: Vec<align::Series<'_>> = Vec::with_capacity(items.len() + 1);
    if let Some(b) = base {
        series.push(align::Series { label: "clock", ts: &b.ts });
    }
    for it in items {
        series.push(align::Series { label: &it.provider, ts: &it.ts });
    }
    let merged = align::merge(&series, align::Grain::Infer, align::Join::Union);
    let grain = merged.grain.map(|g| g.label());
    // With a base, only the rows the caller actually has candles for survive: its own bars
    // are the chart, and a row it has no bar on is a row it cannot draw.
    let rows: Vec<usize> = match base {
        Some(_) => (0..merged.rows()).filter(|&r| merged.maps[0][r].is_some()).collect(),
        None => (0..merged.rows()).collect(),
    };
    let offset = usize::from(base.is_some());
    let maps = items
        .iter()
        .enumerate()
        .map(|(k, _)| Some(rows.iter().map(|&r| merged.maps[k + offset][r]).collect()))
        .collect();
    let ts: Vec<&str> = match base {
        Some(b) => rows
            .iter()
            .map(|&r| b.ts[merged.maps[0][r].unwrap_or(0)].as_str())
            .collect(),
        None => rows.iter().map(|&r| merged.clock[r].as_str()).collect(),
    };
    AlignedBatch { clock: json!({ "grain": grain, "rows": ts.len(), "ts": ts }), maps }
}

/// A clock that could not be built, said the way the chart's other notices are.
fn refused(code: &str, message: String) -> Value {
    json!({ "refused": { "code": code, "message": message } })
}

/// The read behind both routes: stored bars for the window, then only the missing edges
/// from the provider.
/// Base bars one consolidated slice may read: a 7m slice of 1 500 bars is 10 500 1m bars.
const CONSOLIDATE_MAX_BASE_BARS: i64 = 20_000;

/// One chart slice. A timeframe the provider does not serve but that a served one divides
/// (2m from 1m, 10m from 5m, 3h from 1h, 2w from 1w) is **consolidated**: the slice is read
/// at that base timeframe (stored bars first, as always) and aggregated here. Nothing is
/// written under the consolidated timeframe; storing it stores its base bars.
async fn series_window(state: &AppState, b: &SeriesBody) -> Result<Value, ApiError> {
    if let Some(base) = consolidation_target(state, b).await? {
        return consolidated_window(state, b, base).await;
    }
    series_window_joined(state, b, SLICE_MAX_BARS).await
}

/// [`series_window_at`], and for a dated future read further back than its roll (its listing
/// when it has not led yet), the bars before it from the product's continuous series, shifted
/// onto the contract's level
/// ([`histdata::continuous`]). The answer says so under `continuous`: which series, from when,
/// by how much. A connector serving no continuous series answers as before.
async fn series_window_joined(state: &AppState, b: &SeriesBody, max_bars: i64) -> Result<Value, ApiError> {
    let mut out = series_window_at(state, b, max_bars).await?;
    if b.asset_type != "future" || b.dataset_view {
        return Ok(out);
    }
    let provider = out["provider"].as_str().unwrap_or_default().to_string();
    let Ok(connector) = histdata::connector_for(&provider) else { return Ok(out) };
    let connector_id = out["connector_id"].as_str().and_then(|s| s.parse::<Uuid>().ok());
    let (Some(from), Some(to)) = (
        out["from"].as_str().and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok()),
        out["to"].as_str().and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok()),
    ) else {
        return Ok(out);
    };
    let secrets = match connector_id {
        Some(id) => conn_store::load_creds(&state.pool, &state.cipher, id).await?,
        None => Default::default(),
    };
    let key = format!("{provider}|{}|{}", connector_id.map(|u| u.to_string()).unwrap_or_default(), b.ticker.trim().to_uppercase());
    let j = match histdata::continuous::junction(connector.as_ref(), &state.http, &secrets, &key, b.ticker.trim(), &b.asset_type).await {
        Ok(Some(j)) => j,
        Ok(None) => return Ok(out),
        Err(e) => {
            // The contract's own bars stay; the reason the older ones are missing is said.
            if out["notice"].is_null() {
                out["notice"] = json!({ "code": "continuous", "message": short_reason(&format!("{e:#}")) });
                out["history_start"] = json!(false);
            }
            return Ok(out);
        }
    };
    let stamp = |t: OffsetDateTime| t.format(&Rfc3339).unwrap_or_default();
    let mut marker = json!({ "ticker": j.continuous, "until": stamp(j.until), "offset": j.offset, "count": 0 });
    if from >= j.until {
        out["continuous"] = marker;
        return Ok(out);
    }
    let mut rows = bars_from_payload(&out);
    rows.retain(|r| r.ts >= j.until);
    let want = b.bars.unwrap_or(SLICE_BARS).clamp(1, max_bars);
    let need = want - rows.len() as i64;
    if need <= 0 {
        out["continuous"] = marker;
        return Ok(out);
    }
    let inner = SeriesBody {
        connector_id: connector_id.or(b.connector_id),
        provider: Some(provider.clone()),
        asset_type: b.asset_type.clone(),
        ticker: j.continuous.clone(),
        timeframe: b.timeframe.clone(),
        to: Some(stamp(to.min(j.until))),
        bars: Some(need),
        stored_only: b.stored_only,
        dataset_view: b.dataset_view,
    };
    let older = series_window_at(state, &inner, max_bars).await?;
    let mut joined = histdata::continuous::shift(bars_from_payload(&older), &j);
    marker["count"] = json!(joined.len());
    joined.extend(rows);
    let payload = bars_payload(&joined);
    for k in ["count", "ts", "o", "h", "l", "c", "v"] {
        out[k] = payload[k].clone();
    }
    out["from"] = older["from"].clone();
    out["history_start"] = older["history_start"].clone();
    if out["notice"].is_null() {
        out["notice"] = older["notice"].clone();
    }
    let served = out["from_provider"].as_u64().unwrap_or(0) + older["from_provider"].as_u64().unwrap_or(0);
    out["from_provider"] = json!(served);
    if let (Some(a), Some(z)) = (out["holes"].as_array().cloned(), older["holes"].as_array()) {
        out["holes"] = json!(a.into_iter().chain(z.iter().cloned()).collect::<Vec<_>>());
    }
    out["continuous"] = marker;
    Ok(out)
}

/// The base timeframe to consolidate `b.timeframe` from, or `None` when the provider serves
/// it as is (or nothing divides it, which the plain read then reports as unsupported).
async fn consolidation_target(
    state: &AppState,
    b: &SeriesBody,
) -> Result<Option<&'static str>, ApiError> {
    let (_, provider) =
        resolve_source(state, b.connector_id, b.provider.as_deref(), "histviz").await?;
    let Ok(connector) = histdata::connector_for(&provider) else { return Ok(None) };
    let cap = connector.capability();
    if !cap.asset_types.contains(&b.asset_type.as_str()) {
        return Ok(None);
    }
    Ok(consolidation_base(cap.timeframes, &b.timeframe))
}

/// The coarsest served timeframe that divides `target` a whole number of times, when
/// `target` itself is not served. Months only divide months (a month has no fixed length).
pub(crate) fn consolidation_base(supported: &[&'static str], target: &str) -> Option<&'static str> {
    if supported.contains(&target) {
        return None;
    }
    let t = crate::timeframe::Timeframe::parse(target).ok()?;
    // One spelling per period: `7m`, never `7min`, so a layout or a cache key cannot split.
    if t.label() != target {
        return None;
    }
    let mut best: Option<(&'static str, i64)> = None;
    for &s in supported {
        let Ok(base) = crate::timeframe::Timeframe::parse(s) else { continue };
        let ratio = match (t.secs(), base.secs()) {
            (Some(ts), Some(bs)) if ts > bs && ts % bs == 0 => ts / bs,
            (None, None) if t.n > base.n && t.n % base.n == 0 => (t.n / base.n) as i64,
            _ => continue,
        };
        if best.is_none_or(|(_, r)| ratio < r) {
            best = Some((s, ratio));
        }
    }
    best.map(|(s, _)| s)
}

async fn consolidated_window(
    state: &AppState,
    b: &SeriesBody,
    base: &'static str,
) -> Result<Value, ApiError> {
    let target = crate::timeframe::Timeframe::parse(&b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let base_tf = crate::timeframe::Timeframe::parse(base)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let ratio = match (target.secs(), base_tf.secs()) {
        (Some(t), Some(s)) => t / s,
        _ => (target.n / base_tf.n.max(1)) as i64,
    }
    .max(1);
    let want = b.bars.unwrap_or(SLICE_BARS).clamp(1, SLICE_MAX_BARS);
    // One bar more than asked: the oldest bucket is usually cut by the window and dropped.
    // An intraday grid starts at each UTC day's first bar, so the read also reaches a day of
    // base bars further back: every day it returns then has its own opening in the read,
    // instead of a grid starting wherever the slice happened to (a short read of today alone
    // drew a different 7m grid on every call).
    let day_extra = match (target.secs(), base_tf.secs()) {
        (Some(t), Some(s)) if t < 86_400 => 86_400 / s,
        _ => 0,
    };
    let base_bars = ((want + 1) * ratio).min(CONSOLIDATE_MAX_BASE_BARS) + day_extra;
    let inner = SeriesBody {
        connector_id: b.connector_id,
        provider: b.provider.clone(),
        asset_type: b.asset_type.clone(),
        ticker: b.ticker.clone(),
        timeframe: base.to_string(),
        to: b.to.clone(),
        bars: Some(base_bars),
        stored_only: b.stored_only,
        dataset_view: b.dataset_view,
    };
    let mut out = series_window_joined(state, &inner, CONSOLIDATE_MAX_BASE_BARS + day_extra).await?;

    let rows = bars_from_payload(&out);
    let history_start = out["history_start"].as_bool().unwrap_or(false);
    let mut bars = consolidate(&rows, target);
    // The oldest bucket is short whenever the window starts inside it; only the very start
    // of the provider's history is allowed to show one.
    if !history_start && bars.len() > 1 {
        bars.remove(0);
    }
    if bars.len() as i64 > want {
        bars.drain(..bars.len() - want as usize);
    }
    let tail = newest_bucket_base(&rows, &bars);
    let payload = bars_payload(&bars);
    for k in ["count", "ts", "o", "h", "l", "c", "v"] {
        out[k] = payload[k].clone();
    }
    out["timeframe"] = json!(b.timeframe);
    out["consolidated_from"] = json!(base);
    out["consolidated_tail"] = bars_payload(&tail);
    // A consolidated period has no feed of its own: the chart streams the base timeframe and
    // folds it, so live reach is the base's.
    let provider = out["provider"].as_str().unwrap_or_default().to_string();
    out["stream"] = json!(live::stream_capable_for(&provider, &b.asset_type, base));
    Ok(out)
}

/// The base bars of the newest consolidated bucket: what the chart's live fold starts from,
/// so the feed's next base bar extends that candle on this same grid instead of restarting it.
fn newest_bucket_base(rows: &[store::Bar], consolidated: &[store::Bar]) -> Vec<store::Bar> {
    match consolidated.last() {
        Some(last) => rows.iter().filter(|r| r.ts >= last.ts).cloned().collect(),
        None => Vec::new(),
    }
}

/// The bars back out of a slice payload (the shape [`bars_payload`] writes).
fn bars_from_payload(v: &Value) -> Vec<store::Bar> {
    let col = |k: &str| -> Vec<f64> {
        v[k].as_array()
            .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
            .unwrap_or_default()
    };
    let (o, h, l, c, vol) = (col("o"), col("h"), col("l"), col("c"), col("v"));
    v["ts"]
        .as_array()
        .map(|a| {
            a.iter()
                .enumerate()
                .filter_map(|(i, t)| {
                    let ts = OffsetDateTime::parse(t.as_str()?, &Rfc3339).ok()?;
                    Some(store::Bar {
                        ts,
                        open: *o.get(i)?,
                        high: *h.get(i)?,
                        low: *l.get(i)?,
                        close: *c.get(i)?,
                        volume: vol.get(i).copied().unwrap_or(0.0),
                        adj_open: None,
                        adj_high: None,
                        adj_low: None,
                        adj_close: None,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Aggregate sorted base bars into `tf` periods: first open, highest high, lowest low, last
/// close, summed volume, stamped at the period's start.
///
/// Periods under a day are anchored on the **session**, not the epoch: each UTC day's grid
/// starts at its first bar, so a 2h chart of a stock opens at 09:30 New York like the market
/// does, and a 24/7 market (first bar at 00:00 UTC) lands on the plain epoch grid. The first
/// day of a window may start mid-session; it borrows the next day's opening time when that
/// one is earlier. Day and longer periods use [`Timeframe::bucket`].
fn consolidate(rows: &[store::Bar], tf: crate::timeframe::Timeframe) -> Vec<store::Bar> {
    const DAY: i64 = 86_400;
    let step = tf.secs().filter(|s| *s < DAY);
    // Seconds after UTC midnight of each day's first bar, keyed by day number.
    let mut opens: Vec<(i64, i64)> = Vec::new();
    if step.is_some() {
        for r in rows {
            let t = r.ts.unix_timestamp();
            let day = t.div_euclid(DAY);
            if opens.last().is_none_or(|(d, _)| *d != day) {
                opens.push((day, t.rem_euclid(DAY)));
            }
        }
        if opens.len() > 1 && opens[1].1 < opens[0].1 {
            opens[0].1 = opens[1].1;
        }
    }
    let start_of = |ts: OffsetDateTime| -> OffsetDateTime {
        let Some(step) = step else { return tf.bucket(ts) };
        let t = ts.unix_timestamp();
        let day = t.div_euclid(DAY);
        let off = opens
            .binary_search_by_key(&day, |(d, _)| *d)
            .map(|i| opens[i].1)
            .unwrap_or(0);
        let anchor = day * DAY + off;
        let start = if t >= anchor {
            anchor + (t - anchor).div_euclid(step) * step
        } else {
            // Before the borrowed opening time: the plain epoch grid.
            t.div_euclid(step) * step
        };
        OffsetDateTime::from_unix_timestamp(start).unwrap_or(ts)
    };
    let mut out: Vec<store::Bar> = Vec::new();
    let mut cur: Option<OffsetDateTime> = None;
    for r in rows {
        let start = start_of(r.ts);
        match out.last_mut() {
            Some(bar) if cur == Some(start) => {
                bar.high = bar.high.max(r.high);
                bar.low = bar.low.min(r.low);
                bar.close = r.close;
                bar.volume += r.volume;
            }
            _ => {
                cur = Some(start);
                out.push(store::Bar {
                    ts: start,
                    open: r.open,
                    high: r.high,
                    low: r.low,
                    close: r.close,
                    volume: r.volume,
                    adj_open: None,
                    adj_high: None,
                    adj_low: None,
                    adj_close: None,
                });
            }
        }
    }
    out
}

async fn series_window_at(
    state: &AppState,
    b: &SeriesBody,
    max_bars: i64,
) -> Result<Value, ApiError> {
    let state = state.clone();
    let ticker = b.ticker.trim();
    if ticker.is_empty() {
        return Err(ApiError::bad_request("ticker is required"));
    }
    if b.connector_id.is_none() && b.provider.as_deref() == Some(histdata::IMPORT_PROVIDER) {
        return imported_window(&state, b, ticker, max_bars, histdata::IMPORT_PROVIDER, None).await;
    }
    let (connector_id, provider) =
        resolve_source(&state, b.connector_id, b.provider.as_deref(), "histviz").await?;
    let cap = histdata::validate_request(&provider, &b.asset_type, &b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    if stored_is_all(&provider) {
        return imported_window(&state, b, ticker, max_bars, &provider, connector_id).await;
    }
    let tf_secs = histdata::timeframe_secs(&b.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let want = b.bars.unwrap_or(SLICE_BARS).clamp(1, max_bars);

    // What the catalog already holds for this window — free, and never re-downloaded.
    let dataset = store::find_dataset(&state.pool, &provider, &b.asset_type, ticker, &b.timeframe)
        .await?;
    let to = match b.to.as_deref() {
        Some(s) => parse_rfc3339(s, "to")?,
        // A stored dataset shown as it is ends at its newest bar, however long ago.
        None if b.stored_only && b.dataset_view => match &dataset {
            Some(d) => match store::latest_bar_ts(&state.pool, d.id).await? {
                Some(t) => t + time::Duration::seconds(tf_secs),
                None => OffsetDateTime::now_utc(),
            },
            None => OffsetDateTime::now_utc(),
        },
        None => OffsetDateTime::now_utc(),
    };
    let mut from = to - time::Duration::seconds(tf_secs * want);
    // Read a couple of bars more than the slice: `read_bars` keeps the *newest* `limit`
    // rows, and a window trimmed exactly to `want` would look like it were missing its
    // oldest bar — turning a covered window into a one-bar provider call.
    //
    // The read reaches past the window in time: a window counted in calendar time over a
    // weekend or a holiday holds fewer bars than asked, and the stored bars before the
    // closed stretch are served with it instead of being left behind it. Bounded like a
    // probe, so a long unknown stretch is still asked of the provider.
    let mut rows: Vec<otw_store::histdata::Bar> = match &dataset {
        Some(d) => store::read_bars(&state.pool, d.id, Some(from - PROBE_MAX_BACK), Some(to), want + 2).await?,
        None => Vec::new(),
    };
    if let Some(oldest) = rows.get(rows.len().saturating_sub(want as usize)) {
        from = from.min(oldest.ts);
    }
    rows.retain(|r| r.ts >= from);
    let stored_here = rows.len();

    // The holes to ask the provider for: the stretch before the oldest stored bar and the
    // stretch after the newest. One bar of slack keeps a boundary bar from being refetched.
    let step = time::Duration::seconds(tf_secs);
    let mut gaps: Vec<(OffsetDateTime, OffsetDateTime)> = Vec::new();
    let mut asked_older = false;
    match (rows.first(), rows.last()) {
        (Some(first), Some(last)) => {
            if first.ts - from >= step {
                gaps.push((from, first.ts));
                asked_older = true;
            }
            if to - last.ts > step {
                gaps.push((last.ts + step, to));
            }
        }
        _ => {
            gaps.push((from, to));
            asked_older = true;
        }
    }

    let mut notice: Option<Value> = None;
    let mut fetched = 0usize; // bars the provider served *inside* the window
    // Bars served that sit *after* the window. That is the shape of a provider ignoring the
    // upper bound; bars sitting before it are the opposite, an honest answer to a stretch
    // that holds no session (see the depth notice below).
    let mut served_newer = 0usize;
    let mut got_older = false;

    if b.stored_only {
        gaps.clear();
        asked_older = false;
    }

    // Holes *inside* the stored stretch: an outage the live recorder sat through, a download
    // that came back short. Read as they are, the chart draws the bars either side as
    // neighbours. Each is asked of the provider once: bars that come back are stored, and an
    // empty answer (a night, a weekend, a quiet minute) is remembered as confirmed, so a
    // reload never pays for the same hole twice. Neighbouring holes share a request
    // (`histdata_check::plan`). Not in the demo, which writes nothing.
    let mut interior: Vec<histdata_check::Window> = Vec::new();
    if let (Some(d), false, false) = (&dataset, b.stored_only, crate::demo::enabled()) {
        let confirmed: std::collections::HashSet<(i64, i64)> = store::gap_rows(&state.pool, d.id)
            .await?
            .into_iter()
            .filter(|g| g.status == "confirmed")
            .map(|g| (g.gap_from.unix_timestamp(), g.gap_to.unix_timestamp()))
            .collect();
        let holes = interior_holes(&rows, tf_secs, &confirmed);
        if !holes.is_empty() {
            let page = tf_secs * cap.max_bars_per_req.max(1) as i64;
            interior = histdata_check::plan(&holes, tf_secs, page, SLICE_MAX_CHUNKS);
        }
    }
    // Interior holes nobody could check this time (the provider failed, or the request budget
    // ran out). Returned to the chart, which marks them and asks again later.
    let mut unchecked: Vec<(i64, i64)> = Vec::new();

    if !gaps.is_empty() || !interior.is_empty() {
        let secrets = match connector_id {
            Some(id) => conn_store::load_creds(&state.pool, &state.cipher, id).await?,
            None => Default::default(),
        };
        // Refuse before spending a request when the reason is already knowable: no key,
        // or a limit the user themselves declared on this connector.
        if let Some(missing) = missing_secret(cap, &secrets) {
            notice = Some(json!({
                "code": "auth",
                "message": format!("{} needs its '{missing}' credential — set it on the connector", cap.label),
            }));
        } else if let Some(q) = quota_exhausted(&state, connector_id).await {
            notice = Some(q);
        } else {
            let connector = histdata::connector_for(&provider)
                .map_err(|e| ApiError::bad_request(&e.to_string()))?;
            let page = time::Duration::seconds(tf_secs * cap.max_bars_per_req.max(1) as i64);
            let mut chunks = 0usize;
'gaps: for (g_from, g_to) in gaps {
                let older = g_from <= from;
                // A gap of one or two bars is widened backwards into a window the provider
                // will actually serve; what comes back over the part we already hold is
                // dropped by the filters below.
                let mut cursor = ask_from(g_from, g_to, step);
                while cursor < g_to {
                    if chunks >= SLICE_MAX_CHUNKS {
                        // Said, not swallowed: the bars past this point were never asked
                        // for, and a short answer with no reason reads as a market that did
                        // not trade there.
                        notice = Some(json!({
                            "code": "partial",
                            "message": format!(
                                "stopped after {SLICE_MAX_CHUNKS} {} requests, the rest of this window was not fetched",
                                cap.label
                            ),
                        }));
                        break 'gaps;
                    }
                    let chunk_to = (cursor + page).min(g_to);
                    if let Some(id) = connector_id {
                        let _ = otw_store::api_quota::bump(
                            &state.pool,
                            &crate::connectors_api::quota_scope(id),
                        )
                        .await;
                    }
                    chunks += 1;
                    match connector
                        .fetch_chunk(
                            &state.http,
                            &secrets,
                            ticker,
                            &b.asset_type,
                            &b.timeframe,
                            cursor,
                            chunk_to,
                        )
                        .await
                    {
                        Ok(chunk) => {
                            served_newer += chunk.bars.iter().filter(|x| x.ts >= to).count();
                            let served_older = chunk.bars.iter().any(|x| x.ts < from);
                            // Only bars inside the asked window count as an answer: some
                            // providers (Kraken) ignore the upper bound and always reply
                            // with the most recent page, which is not the past we asked for.
                            let usable: Vec<_> = chunk
                                .bars
                                .into_iter()
                                .filter(|x| x.ts >= from && x.ts < to)
                                .collect();
                            fetched += usable.len();
                            // Bars from before the window prove the provider holds older
                            // history just as well as bars inside it, and a widened ask is
                            // exactly how they turn up.
                            if older && (!usable.is_empty() || served_older) {
                                got_older = true;
                            }
                            rows.extend(usable);
                        }
                        Err(e) => {
                            // Keep whatever we already have on screen and say why the rest
                            // is missing — an unreachable provider is not an empty chart.
                            let msg = format!("{e:#}");
                            notice = Some(json!({
                                "code": notice_code(&msg),
                                "message": short_reason(&msg),
                            }));
                            break 'gaps;
                        }
                    }
                    cursor = chunk_to;
                }
            }
            let dataset_id = dataset.as_ref().map(|d| d.id);
            let at = |secs: i64| OffsetDateTime::from_unix_timestamp(secs).unwrap_or(from);
            'interior: for w in std::mem::take(&mut interior) {
                if notice.is_some() {
                    unchecked.extend(w.holes);
                    continue;
                }
                let (w_from, w_to) = (at(w.from), at(w.to));
                let mut got: Vec<otw_store::histdata::Bar> = Vec::new();
                // Bars past the window: a provider ignoring the upper bound (Kraken answers
                // with its newest page). Its silence about the window proves nothing.
                let mut beyond = false;
                let mut cursor = w_from;
                while cursor < w_to {
                    if chunks >= SLICE_MAX_CHUNKS {
                        notice = Some(json!({
                            "code": "partial",
                            "message": format!(
                                "stopped after {SLICE_MAX_CHUNKS} {} requests, some holes in the stored bars were not checked",
                                cap.label
                            ),
                        }));
                        unchecked.extend(w.holes);
                        continue 'interior;
                    }
                    let chunk_to = (cursor + page).min(w_to);
                    if let Some(id) = connector_id {
                        let _ = otw_store::api_quota::bump(
                            &state.pool,
                            &crate::connectors_api::quota_scope(id),
                        )
                        .await;
                    }
                    chunks += 1;
                    match connector
                        .fetch_chunk(&state.http, &secrets, ticker, &b.asset_type, &b.timeframe, cursor, chunk_to)
                        .await
                    {
                        Ok(chunk) => {
                            beyond |= chunk.bars.iter().any(|x| x.ts > w_to);
                            got.extend(chunk.bars.into_iter().filter(|x| x.ts >= w_from && x.ts < w_to));
                        }
                        Err(e) => {
                            let msg = format!("{e:#}");
                            notice = Some(json!({
                                "code": notice_code(&msg),
                                "message": short_reason(&msg),
                            }));
                            unchecked.extend(w.holes);
                            continue 'interior;
                        }
                    }
                    cursor = chunk_to;
                }
                // The window was answered whole: what came back is stored, and a hole it left
                // empty is one the provider has nothing for. A dataset shown as it is writes
                // nothing.
                if let (Some(id), false) = (dataset_id, b.dataset_view) {
                    if !got.is_empty() {
                        store::write_bars(&state.pool, id, &got).await?;
                    }
                    for &(a, z) in &w.holes {
                        let filled = got.iter().any(|x| {
                            let t = x.ts.unix_timestamp();
                            t > a && t < z
                        });
                        if filled {
                            continue;
                        }
                        if beyond && got.is_empty() {
                            unchecked.push((a, z));
                        } else {
                            store::confirm_empty_gap(&state.pool, id, at(a), at(z)).await?;
                        }
                    }
                }
                fetched += got.iter().filter(|x| x.ts >= from && x.ts < to).count();
                rows.extend(got);
            }
        }
    }
    // A refusal before any request (no key, quota spent) leaves every interior hole unchecked.
    for w in interior {
        unchecked.extend(w.holes);
    }

    // Providers overlap pages and ignore the window bounds; normalize to one clean series.
    rows.retain(|r| r.ts >= from && r.ts < to);
    rows.sort_by_key(|r| r.ts);
    rows.dedup_by_key(|r| r.ts);
    if rows.len() as i64 > want {
        rows.drain(..rows.len() - want as usize);
    }
    // A stored dataset shown as it is: every hole between its bars is marked, none is checked.
    if b.stored_only && b.dataset_view {
        unchecked = interior_holes(&rows, tf_secs, &std::collections::HashSet::new());
    }

    // A window that holds no session (a weekend, a holiday, the night before an open) is
    // not an empty chart nor the start of the history, whether it opens the chart or pages
    // into the past: the newest `want` bars are the ones before the last bar there is.
    // Found by probing backwards from the window, then read again anchored on it. Intraday
    // only, a daily window is never a closed stretch.
    let mut probed = false;
    if rows.is_empty() && notice.is_none() && !b.stored_only && tf_secs < 86_400 {
        probed = true;
        let page = time::Duration::seconds(tf_secs * cap.max_bars_per_req.max(1) as i64);
        let probe = newest_bar_before(&state, &provider, connector_id, dataset.as_ref(), ticker, b, from, step, page).await?;
        if let Some(last) = probe.at {
            let anchored = SeriesBody {
                connector_id: b.connector_id,
                provider: b.provider.clone(),
                asset_type: b.asset_type.clone(),
                ticker: b.ticker.clone(),
                timeframe: b.timeframe.clone(),
                to: Some((last + step).format(&Rfc3339).map_err(|e| ApiError::internal(&e.to_string()))?),
                bars: b.bars,
                stored_only: b.stored_only,
                dataset_view: b.dataset_view,
            };
            return Box::pin(series_window_at(&state, &anchored, max_bars)).await;
        }
        notice = probe.notice;
    }

    // Nothing older came back for a window we did ask about → this is the start of what
    // the provider will serve; the client stops offering "load more".
    let mut history_start = asked_older && notice.is_none() && !got_older;
    // The older part of the window came back empty, which a closed stretch (a weekend, a
    // holiday) does just as well: the history only starts here when nothing older exists.
    if history_start && !probed && tf_secs < 86_400 {
        let page = time::Duration::seconds(tf_secs * cap.max_bars_per_req.max(1) as i64);
        let probe = newest_bar_before(&state, &provider, connector_id, dataset.as_ref(), ticker, b, from, step, page).await?;
        history_start = probe.at.is_none() && probe.notice.is_none();
    }
    // It answered, but with bars from *after* the window: the provider ignored the upper
    // bound and replied with its most recent page, which is a history-depth refusal in
    // disguise and deserves to be read as one.
    //
    // Bars from *before* the window are the opposite and must stay silent. A stretch that
    // holds no session (a weekend, a holiday, the days either side of one) has nothing to
    // serve, so a provider answering with the last bars it does have is answering
    // correctly. Calling that a depth limit accuses it of a refusal it never made.
    if notice.is_none() && served_newer > 0 && fetched == 0 {
        notice = Some(json!({
            "code": "depth",
            "message": format!(
                "{} served no bars inside this window — its history for {} may not reach that far back",
                cap.label, b.timeframe
            ),
        }));
    }

    let mut out = bars_payload(&rows);
    out["provider"] = json!(provider);
    out["connector_id"] = json!(connector_id);
    out["asset_type"] = json!(b.asset_type);
    out["ticker"] = json!(ticker);
    out["timeframe"] = json!(b.timeframe);
    out["from"] = json!(from.format(&Rfc3339).unwrap_or_default());
    out["to"] = json!(to.format(&Rfc3339).unwrap_or_default());
    out["from_store"] = json!(stored_here);
    out["from_provider"] = json!(fetched);
    out["history_start"] = json!(history_start);
    out["stream"] = json!(live::stream_capable_for(&provider, &b.asset_type, &b.timeframe));
    out["stream_timeframes"] = json!(live::stream_timeframes(&provider));
    out["stream_note"] = json!(live::stream_note(&provider));
    out["stored"] = dataset
        .map(|d| json!({ "id": d.id, "bar_count": d.bar_count }))
        .unwrap_or(Value::Null);
    out["notice"] = notice.unwrap_or(Value::Null);
    let stamp = |secs: i64| {
        OffsetDateTime::from_unix_timestamp(secs)
            .ok()
            .and_then(|t| t.format(&Rfc3339).ok())
    };
    out["holes"] = json!(unchecked
        .iter()
        .filter_map(|&(a, z)| Some(json!({ "before": stamp(a)?, "after": stamp(z)? })))
        .collect::<Vec<_>>());
    Ok(out)
}

/// Provider requests a probe for the last bar may spend, and how far back it looks.
const PROBE_MAX_CHUNKS: usize = 6;
const PROBE_MAX_BACK: time::Duration = time::Duration::days(14);

/// The windows a probe asks for, newest first: one page, then two, four... each ending where
/// the previous began, none reaching further than `PROBE_MAX_BACK` before `before`. A
/// weekend is three pages of a 1000-bar minute pager, a long holiday a few more.
fn probe_windows(before: OffsetDateTime, page: time::Duration) -> Vec<(OffsetDateTime, OffsetDateTime)> {
    let floor = before - PROBE_MAX_BACK;
    let mut out = Vec::new();
    let mut to = before;
    let mut span = page;
    while out.len() < PROBE_MAX_CHUNKS && to > floor {
        let from = (to - span).max(floor);
        out.push((from, to));
        to = from;
        span *= 2;
    }
    out
}

struct Probe {
    at: Option<OffsetDateTime>,
    notice: Option<Value>,
}

/// The newest bar before `before`: asked of the provider over `probe_windows`, else the
/// store's newest bar there. A provider failure is reported, not swallowed, so an empty chart
/// says why.
async fn newest_bar_before(
    state: &AppState,
    provider: &str,
    connector_id: Option<Uuid>,
    dataset: Option<&otw_store::histdata::Dataset>,
    ticker: &str,
    b: &SeriesBody,
    before: OffsetDateTime,
    step: time::Duration,
    page: time::Duration,
) -> Result<Probe, ApiError> {
    let mut notice = None;
    if !crate::demo::enabled() {
        if let Ok(connector) = histdata::connector_for(provider) {
            let secrets = match connector_id {
                Some(id) => conn_store::load_creds(&state.pool, &state.cipher, id).await?,
                None => Default::default(),
            };
            for (p_from, p_to) in probe_windows(before, page) {
                if let Some(id) = connector_id {
                    let _ = otw_store::api_quota::bump(&state.pool, &crate::connectors_api::quota_scope(id)).await;
                }
                match connector
                    .fetch_chunk(&state.http, &secrets, ticker, &b.asset_type, &b.timeframe, p_from, p_to)
                    .await
                {
                    // Only bars before the window count: a provider ignoring the bounds
                    // (Kraken) answers with its newest page, which the window already read.
                    Ok(chunk) => {
                        if let Some(t) = chunk.bars.iter().map(|x| x.ts).filter(|t| *t < before).max() {
                            return Ok(Probe { at: Some(t), notice: None });
                        }
                    }
                    Err(e) => {
                        let msg = format!("{e:#}");
                        notice = Some(json!({ "code": notice_code(&msg), "message": short_reason(&msg) }));
                        break;
                    }
                }
            }
        }
    }
    let stored = match dataset {
        Some(d) => store::read_bars(&state.pool, d.id, None, Some(before - step), 1).await?,
        None => Vec::new(),
    };
    Ok(Probe { at: stored.last().map(|r| r.ts), notice })
}

/// Whether the store is all a provider's chart window can read: an import, or a push source,
/// whose bars are the ones its script posted and which has nothing to download.
pub(crate) fn stored_is_all(provider: &str) -> bool {
    provider == histdata::IMPORT_PROVIDER
        || (histdata::kinds::kind_of(provider) == Some(histdata::kinds::push::KIND) && histdata::kinds::is_instance(provider))
}

/// A window of an imported series, or of a push source's: stored bars only, since there is
/// no provider behind it to fill a gap or extend it (`connector_for` refuses `import`, a push
/// source has nothing to download). Same payload as a provider window, with no holes to ask
/// about; a push source still streams what its script posts. A push source's timeframe with
/// nothing posted yet is an empty window at the start of its history, not an error.
async fn imported_window(
    state: &AppState,
    b: &SeriesBody,
    ticker: &str,
    max_bars: i64,
    provider: &str,
    connector_id: Option<Uuid>,
) -> Result<Value, ApiError> {
    let imported = provider == histdata::IMPORT_PROVIDER;
    histdata::timeframe_secs(&b.timeframe).map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let dataset = store::find_dataset(&state.pool, provider, &b.asset_type, ticker, &b.timeframe).await?;
    if imported && dataset.is_none() {
        return Err(ApiError::not_found(&format!("no imported {ticker} series at {}", b.timeframe)));
    }
    let want = b.bars.unwrap_or(SLICE_BARS).clamp(1, max_bars);
    let to = match b.to.as_deref() {
        Some(s) => parse_rfc3339(s, "to")?,
        None => OffsetDateTime::now_utc(),
    };
    // The newest `want` bars before `to`: an imported file has its own calendar (weekends,
    // holidays), so the window is counted in bars, not stretched over a span of time.
    let mut rows = match &dataset {
        Some(d) => store::read_bars(&state.pool, d.id, None, Some(to), want + 2).await?,
        None => Vec::new(),
    };
    rows.retain(|r| r.ts < to);
    let history_start = rows.len() as i64 <= want;
    if rows.len() as i64 > want {
        rows.drain(..rows.len() - want as usize);
    }
    let from = rows.first().map(|r| r.ts).unwrap_or(to);
    let mut out = bars_payload(&rows);
    out["provider"] = json!(provider);
    out["connector_id"] = json!(connector_id);
    out["asset_type"] = json!(b.asset_type);
    out["ticker"] = json!(ticker);
    out["timeframe"] = json!(b.timeframe);
    out["from"] = json!(from.format(&Rfc3339).unwrap_or_default());
    out["to"] = json!(to.format(&Rfc3339).unwrap_or_default());
    out["from_store"] = json!(rows.len());
    out["from_provider"] = json!(0);
    out["history_start"] = json!(history_start);
    if imported {
        out["stream"] = json!(false);
        out["stream_timeframes"] = json!(Vec::<String>::new());
        out["stream_note"] = Value::Null;
    } else {
        out["stream"] = json!(live::stream_capable_for(provider, &b.asset_type, &b.timeframe));
        out["stream_timeframes"] = json!(live::stream_timeframes(provider));
        out["stream_note"] = json!(live::stream_note(provider));
    }
    out["stored"] = dataset.map(|d| json!({ "id": d.id, "bar_count": d.bar_count })).unwrap_or(Value::Null);
    out["notice"] = Value::Null;
    out["holes"] = json!(Vec::<Value>::new());
    Ok(out)
}

/// Holes inside a run of stored bars, as (bar before, bar after) in Unix seconds, leaving out
/// the ones the provider already answered empty.
fn interior_holes(
    rows: &[otw_store::histdata::Bar],
    step: i64,
    confirmed: &std::collections::HashSet<(i64, i64)>,
) -> Vec<(i64, i64)> {
    rows.windows(2)
        .map(|w| (w[0].ts.unix_timestamp(), w[1].ts.unix_timestamp()))
        .filter(|&(a, z)| z - a > step && !confirmed.contains(&(a, z)))
        .collect()
}

/// A connector whose user-declared request limit is spent, as a ready-made notice.
///
/// Quotas are observe-only everywhere else; here they do gate, because the chart can fire
/// a request per click and the user set that ceiling precisely to bound this.
async fn quota_exhausted(state: &AppState, connector_id: Option<Uuid>) -> Option<Value> {
    let id = connector_id?;
    let q = otw_store::api_quota::get(&state.pool, &crate::connectors_api::quota_scope(id))
        .await
        .ok()??;
    let max = q.max_requests?;
    (q.used >= max).then(|| {
        json!({
            "code": "quota",
            "message": format!(
                "connector request limit reached ({}/{} per {}) — resets {}",
                q.used, max, q.period,
                q.resets_at.format(&Rfc3339).unwrap_or_default()
            ),
        })
    })
}

// ── Datasets (management page) ───────────────────────────────────────────────────

async fn datasets(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let datasets = store::list_datasets(&state.pool).await?;
    // The saved import mapping stays on the server; the page only needs to know one exists.
    let out: Vec<Value> = datasets
        .iter()
        .map(|d| {
            let mut v = serde_json::to_value(d).unwrap_or(Value::Null);
            if let Some(o) = v.as_object_mut() {
                o.insert("has_import_mapping".into(), json!(d.has_import_mapping()));
            }
            v
        })
        .collect();
    Ok(Json(json!({ "datasets": out })))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct RefreshBody {
    /// Seconds between two refreshes; null turns it off.
    every_secs: Option<i32>,
    /// Bars pulled again each time, counted back from now.
    window_bars: Option<i32>,
    /// An imported dataset's file: a URL, or a path under the import folder.
    source_url: Option<String>,
    source_path: Option<String>,
}

/// PATCH /api/histdata/datasets/{id}/refresh: the dataset's scheduled refresh. Turning it on
/// is refused, with the reason, for a dataset nothing can refresh (a push source, an import
/// with no source or no saved mapping, a path outside the import folder).
async fn set_refresh(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<RefreshBody>,
) -> Result<Json<Value>, ApiError> {
    use crate::histdata_refresh as refresh;
    let mut ds = store::get_dataset(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("dataset not found"))?;
    if let Some(every) = b.every_secs {
        if !(refresh::MIN_EVERY_SECS..=refresh::MAX_EVERY_SECS).contains(&every) {
            return Err(ApiError::bad_request(&format!(
                "the refresh runs every {} s at least and every {} days at most",
                refresh::MIN_EVERY_SECS,
                refresh::MAX_EVERY_SECS / 86_400
            )));
        }
    }
    let window = b.window_bars.unwrap_or(refresh::DEFAULT_WINDOW);
    if !(1..=refresh::MAX_WINDOW).contains(&window) {
        return Err(ApiError::bad_request(&format!("the refresh window is 1 to {} bars", refresh::MAX_WINDOW)));
    }
    let clean = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let (url, path) = (clean(b.source_url), clean(b.source_path));
    if (url.is_some() || path.is_some()) && ds.provider != crate::histdata::IMPORT_PROVIDER {
        return Err(ApiError::bad_request("a source URL or folder path is for an imported dataset: this one is fetched through its connector"));
    }
    if let Some(u) = &url {
        let parsed = reqwest::Url::parse(u).map_err(|e| ApiError::bad_request(&format!("the source URL is not a URL: {e}")))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(ApiError::bad_request("the source URL must start with http:// or https://"));
        }
    }
    if let Some(p) = &path {
        refresh::check_relative(p).map_err(|e| ApiError::bad_request(&format!("{e:#}")))?;
    }
    ds.refresh_every_secs = b.every_secs;
    ds.import_source_url = url.clone();
    ds.import_source_path = path.clone();
    if b.every_secs.is_some() {
        refresh::plan(&ds).map_err(|reason| ApiError::bad_request(&reason))?;
        if let Some(p) = &path {
            refresh::resolve_import_path(&refresh::import_root(), p).map_err(|e| ApiError::bad_request(&format!("{e:#}")))?;
        }
    }
    let settings = store::RefreshSettings { every_secs: b.every_secs, window_bars: window, import_source_url: url, import_source_path: path };
    if !store::set_refresh(&state.pool, id, &settings).await? {
        return Err(ApiError::not_found("dataset not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

// ── Resolve (one call: what is stored, who can serve the rest) ────────────────────
//
// "Can I get AAPL 1h over ten years?" used to take four reads: the dataset catalog, the
// connector list, the provider matrix, and the connector list again. This answers it in one,
// read-only: stored datasets and how much of the window each covers, the connectors granted
// to this module that could download it (credentials set, timeframe served, how far back the
// provider reaches), the same ticker stored at other timeframes, and one line saying what to
// do. It never downloads and never picks an instrument: the ticker is matched as given.

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ResolveBody {
    /// Symbol as the provider spells it, e.g. "AAPL" or "BTCUSDT". Stored datasets are
    /// matched on it without regard to case; nothing else is guessed.
    ticker: String,
    /// One of the providers' asset_types, e.g. "equity" or "crypto" (see
    /// /api/connectors/providers). Absent = any; a connector is then judged on the timeframe
    /// alone, so pass it to rule out connectors that do not serve this kind of instrument.
    asset_type: Option<String>,
    /// Exact lowercase timeframe, e.g. "1h" or "1d" (case-sensitive, like downloads).
    timeframe: String,
    /// Window start, inclusive: "2016-01-01" or RFC3339.
    from: String,
    /// Window end, exclusive: "2026-10-30" or RFC3339. An end in the future counts as now.
    to: String,
}

/// A stored span at or above this share of the window needs no download.
const RESOLVE_FULL_PCT: f64 = 99.0;

/// One stored dataset of the asked ticker, measured against the window.
#[derive(serde::Serialize)]
struct StoredHit {
    id: Uuid,
    provider: String,
    asset_type: String,
    timeframe: String,
    /// Share of the window between the first bar and the close of the last one, in percent
    /// (one decimal). Interior holes are not subtracted: `/datasets/{id}/check` counts them.
    coverage_pct: f64,
    #[serde(with = "time::serde::rfc3339::option")]
    range_from: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    range_to: Option<OffsetDateTime>,
    bar_count: i64,
}

/// One connector granted to histdata, judged against the asked timeframe and asset type.
#[derive(serde::Serialize)]
struct ConnectorHit {
    id: Uuid,
    name: String,
    provider: String,
    label: &'static str,
    /// Every required credential is set and the provider serves this timeframe (and asset
    /// type, when one was given).
    ready: bool,
    /// Present (true) on ready connectors only: the ones a download accepts.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pick: bool,
    missing_secrets: Vec<&'static str>,
    /// Why the provider cannot serve the request at all, when it cannot.
    unsupported: Option<String>,
    /// Days of history the provider keeps at this timeframe; null = no declared limit.
    history_limit_days: Option<u32>,
    /// Where the provider's depth cuts the window, when it does: the download would start
    /// here rather than at `from`.
    #[serde(with = "time::serde::rfc3339::option")]
    reach_from: Option<OffsetDateTime>,
    /// Provider requests the download of the reachable window takes; null when unsupported.
    requests: Option<i64>,
    quota: Option<otw_store::api_quota::Quota>,
}

/// A window bound: a plain `YYYY-MM-DD` (midnight UTC) or RFC3339.
fn parse_day_or_rfc3339(s: &str, field: &str) -> Result<OffsetDateTime, ApiError> {
    let s = s.trim();
    let day = time::macros::format_description!("[year]-[month]-[day]");
    if let Ok(d) = time::Date::parse(s, &day) {
        return Ok(d.midnight().assume_utc());
    }
    OffsetDateTime::parse(s, &Rfc3339).map_err(|_| {
        ApiError::bad_request(&format!("invalid {field}: use YYYY-MM-DD or RFC3339"))
    })
}

/// Percent of `[from, to)` that `[start, end)` covers, rounded to one decimal.
pub(crate) fn coverage_pct(
    start: OffsetDateTime,
    end: OffsetDateTime,
    from: OffsetDateTime,
    to: OffsetDateTime,
) -> f64 {
    let window = (to - from).whole_seconds();
    if window <= 0 {
        return 0.0;
    }
    let covered = (end.min(to) - start.max(from)).whole_seconds().max(0);
    (covered as f64 / window as f64 * 1000.0).round() / 10.0
}

/// How much of the window a stored dataset covers: from its first bar to the close of its
/// last one, so a daily series ending yesterday covers a window ending today.
fn dataset_coverage(d: &store::Dataset, from: OffsetDateTime, to: OffsetDateTime) -> f64 {
    let (Some(first), Some(last)) = (d.range_from, d.range_to) else {
        return 0.0;
    };
    let end = crate::timeframe::Timeframe::parse(&d.timeframe)
        .map(|tf| tf.closes_at(last))
        .unwrap_or(last);
    coverage_pct(first, end, from, to)
}

/// Provider requests a `span` of bars takes at one page of `max_bars` per request. A window
/// shorter than a page is still one request.
fn pages_for(span_secs: i64, tf_secs: i64, max_bars: u32) -> i64 {
    let step = (tf_secs * max_bars.max(1) as i64).max(1);
    ((span_secs.max(0) + step - 1) / step).max(1)
}

/// Credentials a connector lacks, and why its provider cannot serve the request (asset type
/// or timeframe), by the same rules a download is held to.
fn readiness(
    cap: &histdata::Capability,
    set: &[String],
    asset_type: Option<&str>,
    timeframe: &str,
) -> (Vec<&'static str>, Option<String>) {
    let missing = cap
        .required_secrets
        .iter()
        .copied()
        .filter(|n| !set.iter().any(|s| s == n))
        .collect();
    let unsupported = match asset_type {
        Some(a) => histdata::validate_request(cap.provider, a, timeframe).err().map(|e| e.to_string()),
        None => (!cap.timeframes.contains(&timeframe))
            .then(|| format!("{} does not support timeframe {timeframe}", cap.label)),
    };
    (missing, unsupported)
}

/// The connectors granted to histdata that are ready for `asset_type` at `timeframe`, by the
/// rules of [`readiness`], as the tail of a downloads 400.
async fn ready_connectors_note(state: &AppState, asset_type: &str, timeframe: &str) -> Result<String, ApiError> {
    let mut ready = Vec::new();
    for c in conn_store::list_for_module(&state.pool, "histdata").await? {
        let Ok(cap) = histdata::connector_for_row(&c).map(|k| k.capability()) else {
            continue;
        };
        let set = conn_store::list_cred_names(&state.pool, c.id).await?;
        let (missing, unsupported) = readiness(cap, &set, Some(asset_type), timeframe);
        if missing.is_empty() && unsupported.is_none() {
            ready.push(format!("{} ({}, connector_id {})", c.name, c.provider, c.id));
        }
    }
    Ok(ready_note(asset_type, timeframe, &ready))
}

fn ready_note(asset_type: &str, timeframe: &str, ready: &[String]) -> String {
    if ready.is_empty() {
        format!("; no connector granted to histdata is ready for {asset_type} {timeframe}")
    } else {
        format!("; ready for {asset_type} {timeframe}: {}", ready.join(", "))
    }
}

/// A resolve `asset_type` in the histdata vocabulary, plus the note when the journal's word
/// was read as the histdata one (`stock` as `equity`, `forex` as `fx`). Anything else no
/// provider serves is a 400.
fn resolve_asset_type(a: &str, served: &[&str]) -> Result<(String, Option<String>), ApiError> {
    if served.contains(&a) {
        return Ok((a.to_string(), None));
    }
    let lower = a.to_ascii_lowercase();
    if served.contains(&lower.as_str()) {
        return Ok((lower, None));
    }
    if let Some(h) = crate::journal_market::asset_type_for(&lower).filter(|h| *h != lower && served.contains(h)) {
        return Ok((h.to_string(), Some(format!("asset_type {a:?} read as {h:?}"))));
    }
    Err(ApiError::bad_request(&format!("unknown asset_type '{a}': use one of {}", served.join(", "))))
}

/// One line on what to do: use what is stored, download through the cheapest ready
/// connector, or set the credential that is missing. A stored dataset at another timeframe is
/// offered as an alternative, never substituted.
fn recommend(
    timeframe: &str,
    asset_type: Option<&str>,
    stored: &[StoredHit],
    alternatives: &[StoredHit],
    connectors: &[ConnectorHit],
) -> String {
    if let Some(s) = stored.first().filter(|s| s.coverage_pct >= RESOLVE_FULL_PCT) {
        return format!(
            "use stored dataset {} ({} {}, {}% of the window): no download needed",
            s.id, s.provider, s.timeframe, s.coverage_pct
        );
    }
    let alt = alternatives
        .iter()
        .find(|a| a.coverage_pct >= RESOLVE_FULL_PCT)
        .map(|a| format!("or run on the stored {} dataset {} ({}% of the window)", a.timeframe, a.id, a.coverage_pct));
    let main = if asset_type.is_none() {
        "asset_type not given and no stored dataset of this ticker names it: resolve again with \
         asset_type before choosing a connector"
            .to_string()
    } else {
        // Ready first; among them, one whose depth does not cut the window, then the fewest
        // requests.
        let best = connectors
            .iter()
            .filter(|c| c.ready)
            .min_by_key(|c| (c.reach_from.is_some(), c.requests.unwrap_or(i64::MAX)));
        match best {
            Some(c) => {
                let mut s = format!(
                    "download {timeframe} from {} (connector_id {}, about {} requests)",
                    c.provider,
                    c.id,
                    c.requests.unwrap_or(1)
                );
                if let (Some(days), Some(reach)) = (c.history_limit_days, c.reach_from) {
                    s.push_str(&format!(
                        ": {} keeps only {days} days of {timeframe}, so it starts at {}",
                        c.label,
                        reach.date()
                    ));
                }
                if let Some(partial) = stored.first().filter(|s| s.coverage_pct > 0.0) {
                    s = format!(
                        "stored dataset {} covers {}% of the window; {s}",
                        partial.id, partial.coverage_pct
                    );
                }
                s
            }
            None => match connectors.iter().find(|c| c.unsupported.is_none() && !c.missing_secrets.is_empty()) {
                Some(c) => format!(
                    "no ready connector serves {timeframe}: connector {} ({}) needs {} set on its connector page",
                    c.id,
                    c.label,
                    c.missing_secrets.join(", ")
                ),
                None => format!(
                    "no connector granted to histdata serves {timeframe} for this asset type: add one on the connectors page"
                ),
            },
        }
    };
    match alt {
        Some(a) => format!("{main}, {a}"),
        None => main,
    }
}

/// Every timeframe at least one provider serves, shortest first.
fn served_timeframes(caps: &[&'static histdata::Capability]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = caps.iter().flat_map(|c| c.timeframes.iter().copied()).collect();
    out.sort_unstable();
    out.dedup();
    out.sort_by_key(|t| crate::timeframe::Timeframe::parse(t).ok().and_then(|t| t.secs()));
    out
}

/// POST /api/histdata/resolve: what is stored for an instrument over a window and which
/// granted connectors could download the rest. Reads only.
async fn resolve(
    State(state): State<AppState>,
    Json(b): Json<ResolveBody>,
) -> Result<Json<Value>, ApiError> {
    let ticker = b.ticker.trim();
    if ticker.is_empty() {
        return Err(ApiError::bad_request("ticker is required"));
    }
    let caps = histdata::capabilities();
    // The same exact, case-sensitive match a download is held to: "1H" is refused here
    // rather than resolved against nothing.
    let timeframes = served_timeframes(&caps);
    let tf = b.timeframe.as_str();
    if !timeframes.contains(&tf) {
        return Err(ApiError::bad_request(&format!(
            "unknown timeframe '{tf}': use one of {} (exact, lowercase)",
            timeframes.join(", ")
        )));
    }
    let mut notes: Vec<String> = Vec::new();
    let asked_asset: Option<String> = match b.asset_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(a) => {
            let mut assets: Vec<&str> = caps.iter().flat_map(|c| c.asset_types.iter().copied()).collect();
            assets.sort_unstable();
            assets.dedup();
            let (canonical, note) = resolve_asset_type(a, &assets)?;
            notes.extend(note);
            Some(canonical)
        }
        None => None,
    };
    let asked_asset = asked_asset.as_deref();
    let from = parse_day_or_rfc3339(&b.from, "from")?;
    let to = parse_day_or_rfc3339(&b.to, "to")?;
    if from >= to {
        return Err(ApiError::bad_request("'from' must be before 'to'"));
    }
    let now = OffsetDateTime::now_utc();
    let to = to.min(now);
    if from >= to {
        return Err(ApiError::bad_request("the window starts in the future"));
    }

    let mut stored: Vec<StoredHit> = Vec::new();
    let mut alternatives: Vec<StoredHit> = Vec::new();
    for d in store::list_datasets(&state.pool).await? {
        if !d.ticker.eq_ignore_ascii_case(ticker) || asked_asset.is_some_and(|a| a != d.asset_type) {
            continue;
        }
        let hit = StoredHit {
            coverage_pct: dataset_coverage(&d, from, to),
            id: d.id,
            provider: d.provider,
            asset_type: d.asset_type,
            timeframe: d.timeframe,
            range_from: d.range_from,
            range_to: d.range_to,
            bar_count: d.bar_count,
        };
        if hit.timeframe == tf {
            stored.push(hit);
        } else {
            alternatives.push(hit);
        }
    }
    let tf_secs = |t: &str| crate::timeframe::Timeframe::parse(t).ok().and_then(|t| t.secs()).unwrap_or(i64::MAX);
    stored.sort_by(|a, b| b.coverage_pct.total_cmp(&a.coverage_pct));
    alternatives.sort_by(|a, b| {
        b.coverage_pct.total_cmp(&a.coverage_pct).then_with(|| tf_secs(&a.timeframe).cmp(&tf_secs(&b.timeframe)))
    });

    // No asset type asked: the stored datasets of this ticker name it when they agree.
    let asset_type: Option<String> = match asked_asset {
        Some(a) => Some(a.to_string()),
        None => {
            let mut seen: Vec<&str> = stored.iter().chain(&alternatives).map(|d| d.asset_type.as_str()).collect();
            seen.sort_unstable();
            seen.dedup();
            (seen.len() == 1).then(|| seen[0].to_string())
        }
    };

    let quotas = otw_store::api_quota::list_prefixed(&state.pool, "histconn:").await?;
    let step = tf_secs(tf);
    let mut connectors: Vec<ConnectorHit> = Vec::new();
    for c in conn_store::list_for_module(&state.pool, "histdata").await? {
        // A provider removed from the build, or one serving fundamentals only, has no bars.
        let Ok(cap) = histdata::connector_for_row(&c).map(|k| k.capability()) else {
            continue;
        };
        if cap.asset_types.is_empty() {
            continue;
        }
        let set = conn_store::list_cred_names(&state.pool, c.id).await?;
        let (missing_secrets, unsupported) = readiness(cap, &set, asset_type.as_deref(), tf);
        let history_limit_days = cap.history_limit_days(tf);
        let reach_from = history_limit_days
            .map(|d| now - time::Duration::days(d as i64))
            .filter(|reach| *reach > from);
        let requests = unsupported.is_none().then(|| {
            let start = reach_from.unwrap_or(from).min(to);
            pages_for((to - start).whole_seconds(), step, cap.max_bars_per_req)
        });
        let quota = quotas.iter().find(|q| q.scope == crate::connectors_api::quota_scope(c.id)).cloned();
        let ready = missing_secrets.is_empty() && unsupported.is_none();
        connectors.push(ConnectorHit {
            ready,
            pick: ready,
            id: c.id,
            name: c.name,
            provider: c.provider,
            label: cap.label,
            missing_secrets,
            unsupported,
            history_limit_days,
            reach_from,
            requests,
            quota,
        });
    }

    let recommendation = recommend(tf, asset_type.as_deref(), &stored, &alternatives, &connectors);
    Ok(Json(json!({
        "ticker": ticker,
        "asset_type": asset_type,
        "timeframe": tf,
        "from": from.format(&Rfc3339).unwrap_or_default(),
        "to": to.format(&Rfc3339).unwrap_or_default(),
        "stored": stored,
        "connectors": connectors,
        "alternatives": alternatives,
        "recommendation": recommendation,
        "notes": notes,
    })))
}

/// Append/gap-fill: queue a download from the dataset's latest bar up to now.
/// Stored bars a stock's top-up asks for again, to compare the provider's prices on them.
const REBASE_OVERLAP_BARS: i64 = 7;

async fn append(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let ds = store::get_dataset(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("dataset not found"))?;
    // Start one timeframe after the last bar (or 30d back if empty), or on the last bar itself
    // when it was written before its period ended: that one is a fragment to read again.
    let step = histdata::timeframe_secs(&ds.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    let from = match ds.range_to {
        Some(t) if histdata::last_bar_unsettled(&ds.provider, &ds.timeframe, t, ds.last_updated) => t,
        Some(t) => t + time::Duration::seconds(step),
        None => OffsetDateTime::now_utc() - time::Duration::days(30),
    };
    let to = OffsetDateTime::now_utc();
    if from >= to {
        return Ok(Json(json!({ "ok": true, "skipped": "already current" })));
    }
    // A stock's top-up re-reads its last few stored bars: a split or a dividend since the last
    // download shows on them, and the store rebases the older history onto the new prices.
    let from = if ds.range_to.is_some() && ["stock", "etf", "fund", "equity"].contains(&ds.asset_type.as_str()) {
        from - time::Duration::seconds(step * REBASE_OVERLAP_BARS)
    } else {
        from
    };
    // Datasets are provider-keyed, not connector-keyed; append through the default one.
    let connector_id = conn_store::default_for(&state.pool, &ds.provider)
        .await?
        .map(|c| c.id);
    let job_id = store::enqueue_job(
        &state.pool,
        &store::NewJob {
            dataset_id: id,
            connector_id,
            provider: &ds.provider,
            asset_type: &ds.asset_type,
            ticker: &ds.ticker,
            timeframe: &ds.timeframe,
            range_from: from,
            range_to: to,
            kind: "append",
            batch_id: None,
        },
    )
    .await?;
    Ok(Json(json!({ "job_id": job_id })))
}

// ── Integrity check ──────────────────────────────────────────────────────────────
//
// Reads every stamp of a dataset, finds where the market traded and no candle is stored
// (`histdata_check`), and says what asking the provider again would cost. Filling is a
// separate click: the holes are remembered against the downloads sent for them
// (`histdata_gaps`), so one the provider has nothing for is confirmed and never asked twice.

/// Holes the check lists one by one; the totals always cover them all.
const CHECK_MAX_LISTED: usize = 1000;
/// Ceiling on the downloads one fill queues (neighbouring holes are bridged past it).
const CHECK_MAX_JOBS: usize = 200;

const KINDS: [(Kind, &str); 3] = [(Kind::Missing, "missing"), (Kind::Holiday, "holiday"), (Kind::Quiet, "quiet")];

struct Checked {
    ds: store::Dataset,
    step: i64,
    bars: usize,
    around_the_clock: bool,
    /// Each hole with where its fill stands: `missing`, `filling` or `confirmed`.
    holes: Vec<(histdata_check::Finding, &'static str)>,
}

impl Checked {
    /// Holes of these kinds nobody has asked for yet, as (bar before, bar after).
    fn open(&self, kinds: &[Kind]) -> Vec<(i64, i64)> {
        self.holes
            .iter()
            .filter(|(f, st)| *st == "missing" && kinds.contains(&f.kind))
            .map(|(f, _)| (f.before, f.after))
            .collect()
    }
}

async fn check_holes(state: &AppState, id: Uuid) -> Result<Checked, ApiError> {
    let ds = store::get_dataset(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("dataset not found"))?;
    let tf = crate::timeframe::Timeframe::parse(&ds.timeframe)
        .map_err(|e| ApiError::bad_request(&e.to_string()))?;
    // A month has no fixed length; thirty days, rounded, still counts one bar per month.
    let step = tf.secs().unwrap_or(30 * 86_400);
    let epochs = store::bar_epochs(&state.pool, id).await?;
    let scan = histdata_check::scan(&epochs, step, ds.asset_type == "crypto");
    let at = |s: i64| OffsetDateTime::from_unix_timestamp(s).map_err(|e| ApiError::internal(&e.to_string()));
    let pairs = scan
        .findings
        .iter()
        .map(|f| Ok((at(f.before)?, at(f.after)?)))
        .collect::<Result<Vec<_>, ApiError>>()?;
    let statuses = crate::data_gaps::statuses(&state.pool, id, &ds.ticker, &pairs).await?;
    let holes = scan.findings.into_iter().zip(statuses.iter().map(|g| g.status)).collect();
    Ok(Checked { ds, step, bars: epochs.len(), around_the_clock: scan.around_the_clock, holes })
}

/// Why this dataset cannot be filled from a provider, or the provider's paging (seconds of
/// history one request returns) and pacing.
fn fill_path(c: &Checked) -> Result<(i64, u64), String> {
    if crate::demo::enabled() {
        return Err("the demo does not download market data".into());
    }
    let cap = histdata::connector_for(&c.ds.provider).map_err(|e| e.to_string())?.capability();
    Ok((c.step * cap.max_bars_per_req.max(1) as i64, cap.min_interval_ms))
}

fn requests_for(c: &Checked, holes: &[(i64, i64)], page: i64) -> (Vec<histdata_check::Window>, i64) {
    let windows = histdata_check::plan(holes, c.step, page, CHECK_MAX_JOBS);
    let requests = windows.iter().map(|w| histdata_check::chunks(w.to - w.from, page)).sum();
    (windows, requests)
}

/// GET /api/histdata/datasets/{id}/check
async fn check_dataset(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let c = check_holes(&state, id).await?;
    let path = fill_path(&c);
    let page = path.as_ref().ok().map(|(p, _)| *p);
    let ts = |s: i64| {
        OffsetDateTime::from_unix_timestamp(s)
            .ok()
            .and_then(|t| t.format(&Rfc3339).ok())
            .unwrap_or_default()
    };

    let mut kinds = serde_json::Map::new();
    for (kind, name) in KINDS {
        let of: Vec<_> = c.holes.iter().filter(|(f, _)| f.kind == kind).collect();
        let open = c.open(&[kind]);
        let open_bars: i64 = of.iter().filter(|(_, st)| *st == "missing").map(|(f, _)| f.bars).sum();
        let requests = page.map(|p| requests_for(&c, &open, p).1);
        kinds.insert(
            name.into(),
            json!({
                "holes": of.len(),
                "bars": of.iter().map(|(f, _)| f.bars).sum::<i64>(),
                "open": open.len(),
                "open_bars": open_bars,
                "requests": requests,
            }),
        );
    }
    let count = |st: &str| c.holes.iter().filter(|(_, s)| *s == st).count();
    // Coverage counts what the market certainly printed: closures and short silences are
    // probably the market's own, not the data's.
    let expected = c.bars as i64
        + c.holes.iter().filter(|(f, _)| f.kind == Kind::Missing).map(|(f, _)| f.bars).sum::<i64>();
    let listed: Vec<Value> = c
        .holes
        .iter()
        .take(CHECK_MAX_LISTED)
        .map(|(f, st)| {
            json!({
                "from": ts(f.before),
                "to": ts(f.after),
                "bars": f.bars,
                "kind": f.kind,
                "status": st,
            })
        })
        .collect();
    let fill = match path {
        Ok((_, min_interval_ms)) => {
            let connector_id = conn_store::default_for(&state.pool, &c.ds.provider).await?.map(|x| x.id);
            let (used, max, period, resets_at) = quota_now(&state, connector_id).await;
            json!({
                "available": true,
                "min_interval_ms": min_interval_ms,
                "quota_used": used,
                "quota_max": max,
                "quota_period": period,
                "quota_resets_at": resets_at,
            })
        }
        Err(reason) => json!({ "available": false, "reason": reason }),
    };
    Ok(Json(json!({
        "dataset": {
            "id": c.ds.id,
            "provider": c.ds.provider,
            "asset_type": c.ds.asset_type,
            "ticker": c.ds.ticker,
            "timeframe": c.ds.timeframe,
            "label": c.ds.label,
            "range_from": c.ds.range_from.and_then(|t| t.format(&Rfc3339).ok()),
            "range_to": c.ds.range_to.and_then(|t| t.format(&Rfc3339).ok()),
        },
        "around_the_clock": c.around_the_clock,
        "step_secs": c.step,
        "bars": c.bars,
        "expected": expected,
        "kinds": kinds,
        "filling": count("filling"),
        "confirmed": count("confirmed"),
        "holes": listed,
        "total_holes": c.holes.len(),
        "fill": fill,
    })))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct CheckFillBody {
    /// Which holes to ask the provider for: any of "missing", "holiday", "quiet".
    kinds: Vec<String>,
}

/// POST /api/histdata/datasets/{id}/check/fill: queue downloads for the open holes of the
/// chosen kinds, neighbouring holes sharing one download when that costs nothing more.
async fn fill_checked_holes(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<CheckFillBody>,
) -> Result<Json<Value>, ApiError> {
    let kinds = b
        .kinds
        .iter()
        .map(|k| Kind::parse(k).ok_or_else(|| ApiError::bad_request(&format!("unknown hole kind {k:?}"))))
        .collect::<Result<Vec<_>, _>>()?;
    if kinds.is_empty() {
        return Err(ApiError::bad_request("choose at least one kind of hole to fill"));
    }
    let c = check_holes(&state, id).await?;
    let (page, _) = fill_path(&c).map_err(|e| {
        if crate::demo::enabled() { ApiError::forbidden(&e) } else { ApiError::bad_request(&e) }
    })?;
    let open = c.open(&kinds);
    if open.is_empty() {
        return Ok(Json(json!({ "jobs": 0, "holes": 0, "requests": 0, "batch_id": null })));
    }
    let (windows, requests) = requests_for(&c, &open, page);
    let connector_id = conn_store::default_for(&state.pool, &c.ds.provider).await?.map(|x| x.id);
    let (batch_id, jobs) = crate::data_gaps::fill_windows(&state.pool, &c.ds, connector_id, &windows).await?;
    Ok(Json(json!({
        "jobs": jobs,
        "holes": open.len(),
        "requests": requests,
        "batch_id": batch_id,
    })))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct BarsQuery {
    /// RFC3339 inclusive lower bound (optional).
    from: Option<String>,
    /// RFC3339 inclusive upper bound (optional).
    to: Option<String>,
    /// Max bars to return; clamped to [1, 50000]. Defaults to 5000.
    limit: Option<i64>,
}

/// OHLCV for the visualization module. Returns the dataset header plus parallel arrays
/// (ts as RFC3339 strings, o/h/l/c/v as numbers) — compact and ECharts-ready.
async fn bars(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<BarsQuery>,
) -> Result<Json<Value>, ApiError> {
    let ds = store::get_dataset(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("dataset not found"))?;
    let from = q.from.as_deref().map(|s| parse_rfc3339(s, "from")).transpose()?;
    let to = q.to.as_deref().map(|s| parse_rfc3339(s, "to")).transpose()?;
    let limit = q.limit.unwrap_or(5000).clamp(1, 50_000);

    let rows = store::read_bars(&state.pool, id, from, to, limit).await?;
    let mut out = bars_payload(&rows);
    out["id"] = json!(ds.id);
    out["provider"] = json!(ds.provider);
    out["asset_type"] = json!(ds.asset_type);
    out["ticker"] = json!(ds.ticker);
    out["timeframe"] = json!(ds.timeframe);
    Ok(Json(out))
}

/// Bars as parallel arrays (ts as RFC3339 strings, o/h/l/c/v as numbers) — compact and
/// ECharts-ready. Shared by the stored-bars read and the ad-hoc preview so the chart
/// consumes one shape either way.
pub(crate) fn bars_payload(rows: &[otw_store::histdata::Bar]) -> Value {
    let mut ts = Vec::with_capacity(rows.len());
    let (mut o, mut h, mut l, mut c, mut v) = (
        Vec::with_capacity(rows.len()),
        Vec::with_capacity(rows.len()),
        Vec::with_capacity(rows.len()),
        Vec::with_capacity(rows.len()),
        Vec::with_capacity(rows.len()),
    );
    for b in rows {
        ts.push(b.ts.format(&Rfc3339).unwrap_or_default());
        o.push(b.open);
        h.push(b.high);
        l.push(b.low);
        c.push(b.close);
        v.push(b.volume);
    }
    json!({ "count": rows.len(), "ts": ts, "o": o, "h": h, "l": l, "c": c, "v": v })
}

#[derive(Deserialize, Default, schemars::JsonSchema)]
pub(crate) struct ExportQuery {
    /// "csv" (default) or "parquet".
    #[serde(default)]
    format: Option<String>,
}

/// GET /api/histdata/datasets/{id}/export — every bar of a dataset as a file.
///
/// CSV is the default because it is what opens anywhere. Parquet is the same bars typed
/// and compressed, and it carries the dataset's identity in its own metadata, so a file
/// exported here re-imports without the instrument being typed back in.
async fn export(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<ExportQuery>,
) -> Result<Response, ApiError> {
    let ds = store::get_dataset(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("dataset not found"))?;
    let rows = store::export_rows(&state.pool, id).await?;

    let (body, mime, ext): (Vec<u8>, &str, &str) = match q.format.as_deref().unwrap_or("csv") {
        "csv" => (crate::histdata_export::csv_bytes(&rows).into_bytes(), "text/csv", "csv"),
        "parquet" => (
            crate::histdata_export::parquet_bytes(&ds, &rows)
                .map_err(|e| ApiError::internal(&format!("{e:#}")))?,
            "application/vnd.apache.parquet",
            "parquet",
        ),
        other => {
            return Err(ApiError::bad_request(&format!(
                "unknown export format {other:?}: use csv or parquet"
            )))
        }
    };

    let filename = crate::histdata_export::filename(&ds, ext);
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, mime.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        body,
    )
        .into_response())
}

async fn remove_dataset(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    if !store::delete_dataset(&state.pool, id).await? {
        return Err(ApiError::not_found("dataset not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_failures_are_sorted_into_codes() {
        assert_eq!(notice_code("HTTP 429 Too Many Requests"), "rate_limit");
        assert_eq!(notice_code("EODHD requires a 'api_key' credential"), "auth");
        assert_eq!(notice_code("massive (NOT_AUTHORIZED): plan does not include"), "auth");
        assert_eq!(notice_code("binance status (bad symbol?)"), "symbol");
        assert_eq!(notice_code("yahoo: 1h data is limited to the last 730 days"), "depth");
        assert_eq!(notice_code("connection reset"), "provider");
    }

    #[test]
    fn a_push_source_window_reads_the_store_only() {
        assert!(stored_is_all(histdata::IMPORT_PROVIDER));
        assert!(stored_is_all("push-0000abcd"));
        assert!(!stored_is_all("push"), "the kind's template serves nothing");
        assert!(!stored_is_all("http-0000abcd"), "an HTTP source downloads its gaps");
        assert!(!stored_is_all("binance"));
    }

    #[test]
    fn reasons_drop_the_url_tail_that_could_carry_a_key() {
        let msg = "eodhd status: HTTP status client error (401 Unauthorized) \
                   for url (https://eodhd.com/api/eod/AAPL?api_token=SECRET)";
        let short = short_reason(msg);
        assert!(!short.contains("SECRET"), "{short}");
        assert!(short.ends_with("(401 Unauthorized)"), "{short}");
    }

    #[test]
    fn a_catch_up_covers_only_bars_that_have_closed() {
        use time::macros::datetime;
        let step = time::Duration::minutes(5);
        let since = datetime!(2026-09-05 10:00:00 UTC);

        // Inside the very next period: nothing has closed, so nothing is asked for and no
        // request is spent. This is the common case — the seam is usually seconds wide.
        assert!(catch_up_window(since, step, datetime!(2026-09-05 10:07:00 UTC)).is_none());
        // Exactly on the boundary the 10:05 bar is only just complete, and it counts.
        let (from, to) = catch_up_window(since, step, datetime!(2026-09-05 10:10:00 UTC)).unwrap();
        assert_eq!(from, datetime!(2026-09-05 10:05:00 UTC));
        assert_eq!(to, datetime!(2026-09-05 10:10:00 UTC));
        // A period and a half on: the window still opens at the bar after the viewer's.
        let (from, _) = catch_up_window(since, step, datetime!(2026-09-05 10:12:30 UTC)).unwrap();
        assert_eq!(from, datetime!(2026-09-05 10:05:00 UTC));
    }

    // ── resolve ──────────────────────────────────────────────────────────────

    #[test]
    fn coverage_is_the_share_of_the_window_a_span_overlaps() {
        use time::macros::datetime;
        let (from, to) = (datetime!(2020-01-01 0:00 UTC), datetime!(2020-01-11 0:00 UTC));
        // Window fully inside the dataset.
        assert_eq!(coverage_pct(datetime!(2019-01-01 0:00 UTC), datetime!(2021-01-01 0:00 UTC), from, to), 100.0);
        // Dataset fully inside the window: 2 of 10 days.
        assert_eq!(coverage_pct(datetime!(2020-01-03 0:00 UTC), datetime!(2020-01-05 0:00 UTC), from, to), 20.0);
        // Partial: the dataset starts halfway through the window.
        assert_eq!(coverage_pct(datetime!(2020-01-06 0:00 UTC), datetime!(2021-01-01 0:00 UTC), from, to), 50.0);
        // Partial at the other end, rounded to one decimal: 1 of 3 days.
        let three = datetime!(2020-01-04 0:00 UTC);
        assert_eq!(coverage_pct(datetime!(2019-01-01 0:00 UTC), datetime!(2020-01-02 0:00 UTC), from, three), 33.3);
        // Outside, before and after.
        assert_eq!(coverage_pct(datetime!(2018-01-01 0:00 UTC), datetime!(2019-01-01 0:00 UTC), from, to), 0.0);
        assert_eq!(coverage_pct(datetime!(2021-01-01 0:00 UTC), datetime!(2022-01-01 0:00 UTC), from, to), 0.0);
        // An empty window covers nothing rather than dividing by zero.
        assert_eq!(coverage_pct(datetime!(2019-01-01 0:00 UTC), datetime!(2021-01-01 0:00 UTC), to, to), 0.0);
    }

    fn dataset(tf: &str, first: Option<OffsetDateTime>, last: Option<OffsetDateTime>) -> store::Dataset {
        store::Dataset {
            id: Uuid::nil(),
            provider: "yahoo".into(),
            asset_type: "equity".into(),
            ticker: "AAPL".into(),
            timeframe: tf.into(),
            range_from: first,
            range_to: last,
            bar_count: 0,
            size_bytes: 0,
            gaps: json!([]),
            status: "ready".into(),
            last_updated: OffsetDateTime::UNIX_EPOCH,
            label: None,
            source: String::new(),
            tags: json!([]),
            refresh_every_secs: None,
            refresh_window_bars: 200,
            last_refresh_at: None,
            last_refresh_error: None,
            import_source_url: None,
            import_source_path: None,
            import_mapping: None,
        }
    }

    #[test]
    fn a_dataset_covers_up_to_the_close_of_its_last_bar() {
        use time::macros::datetime;
        // A daily series whose last bar opens on the window's last day covers all of it.
        let d = dataset("1d", Some(datetime!(2020-01-01 0:00 UTC)), Some(datetime!(2020-01-10 0:00 UTC)));
        assert_eq!(dataset_coverage(&d, datetime!(2020-01-01 0:00 UTC), datetime!(2020-01-11 0:00 UTC)), 100.0);
        // An empty dataset (no bars yet) covers nothing.
        assert_eq!(dataset_coverage(&dataset("1d", None, None), datetime!(2020-01-01 0:00 UTC), datetime!(2020-01-11 0:00 UTC)), 0.0);
    }

    #[test]
    fn a_probe_doubles_its_reach_and_stops_at_two_weeks() {
        let before = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
        let page = time::Duration::hours(1);
        let w = probe_windows(before, page);
        assert_eq!(w.len(), PROBE_MAX_CHUNKS);
        assert_eq!(w[0], (before - page, before));
        assert_eq!(w[1], (before - page * 3, before - page));
        assert_eq!(w[2].1, w[1].0);
        assert!(w.iter().all(|(f, _)| *f >= before - PROBE_MAX_BACK));
        // A wide pager reaches the floor in fewer windows, none empty.
        let wide = probe_windows(before, time::Duration::days(5));
        assert_eq!(wide.len(), 2);
        assert_eq!(wide[1].0, before - PROBE_MAX_BACK);
    }

    #[test]
    fn window_bounds_take_a_plain_day_or_rfc3339() {
        use time::macros::datetime;
        assert_eq!(parse_day_or_rfc3339("2016-01-01", "from").ok().unwrap(), datetime!(2016-01-01 0:00 UTC));
        assert_eq!(parse_day_or_rfc3339("2016-01-01T12:00:00Z", "from").ok().unwrap(), datetime!(2016-01-01 12:00 UTC));
        assert!(parse_day_or_rfc3339("01/01/2016", "from").is_err());
    }

    #[test]
    fn resolve_timeframes_are_exact_and_lowercase() {
        let tfs = served_timeframes(&histdata::capabilities());
        assert!(tfs.contains(&"1h") && tfs.contains(&"1d"));
        assert!(!tfs.contains(&"1H") && !tfs.contains(&"1D"));
        assert_eq!(tfs.first(), Some(&"1m"), "{tfs:?}");
        let mut uniq = tfs.clone();
        uniq.dedup();
        assert_eq!(uniq.len(), tfs.len(), "{tfs:?}");
    }

    /// Audit AGENT_MACD_RUN2 #3: the journal's words are read as histdata's, with a note;
    /// a word no provider serves is still a 400.
    #[test]
    fn resolve_reads_the_journal_asset_words() {
        let served = ["crypto", "equity", "etf", "fx", "future"];
        let (a, note) = resolve_asset_type("stock", &served).ok().unwrap();
        assert_eq!((a.as_str(), note.as_deref()), ("equity", Some(r#"asset_type "stock" read as "equity""#)));
        let (a, note) = resolve_asset_type("forex", &served).ok().unwrap();
        assert_eq!((a.as_str(), note.as_deref()), ("fx", Some(r#"asset_type "forex" read as "fx""#)));
        let (a, note) = resolve_asset_type("equity", &served).ok().unwrap();
        assert_eq!((a.as_str(), note), ("equity", None));
        let e = resolve_asset_type("bananas", &served).err().unwrap();
        assert_eq!(e.message(), "unknown asset_type 'bananas': use one of crypto, equity, etf, fx, future");
    }

    #[test]
    fn the_downloads_refusal_names_the_ready_connectors() {
        assert_eq!(
            ready_note("equity", "1d", &["EODHD (eodhd, connector_id 1)".into()]),
            "; ready for equity 1d: EODHD (eodhd, connector_id 1)"
        );
        assert_eq!(ready_note("equity", "1d", &[]), "; no connector granted to histdata is ready for equity 1d");
    }

    #[test]
    fn a_connector_is_ready_only_with_every_secret_and_the_timeframe() {
        let alpaca = &histdata::caps::ALPACA;
        let both = vec!["api_key".to_string(), "api_secret".to_string()];
        // No credential: both named, not ready.
        let (missing, unsupported) = readiness(alpaca, &[], Some("equity"), "1h");
        assert_eq!(missing, vec!["api_key", "api_secret"]);
        assert!(unsupported.is_none());
        // One of two: still missing the other.
        let (missing, _) = readiness(alpaca, &both[..1], Some("equity"), "1h");
        assert_eq!(missing, vec!["api_secret"]);
        // Every secret and a served timeframe: ready.
        let (missing, unsupported) = readiness(alpaca, &both, Some("equity"), "1h");
        assert!(missing.is_empty() && unsupported.is_none());
        // Every secret but a timeframe Alpaca does not serve: not ready.
        let (_, unsupported) = readiness(alpaca, &both, Some("equity"), "4h");
        assert!(unsupported.is_some_and(|u| u.contains("timeframe 4h")));
        // Or an asset type it does not serve.
        let (_, unsupported) = readiness(alpaca, &both, Some("forex"), "1h");
        assert!(unsupported.is_some_and(|u| u.contains("asset type forex")));
        // No asset type asked: judged on the timeframe alone. Keyless Yahoo needs nothing.
        let (missing, unsupported) = readiness(&histdata::caps::YAHOO, &[], None, "1h");
        assert!(missing.is_empty() && unsupported.is_none());
        let (_, unsupported) = readiness(&histdata::caps::YAHOO, &[], None, "4h");
        assert!(unsupported.is_some());
    }

    fn hit(tf: &str, coverage_pct: f64) -> StoredHit {
        StoredHit {
            id: Uuid::nil(),
            provider: "ibkr".into(),
            asset_type: "equity".into(),
            timeframe: tf.into(),
            coverage_pct,
            range_from: None,
            range_to: None,
            bar_count: 0,
        }
    }

    fn conn(provider: &str, ready: bool, requests: i64, reach: Option<OffsetDateTime>) -> ConnectorHit {
        ConnectorHit {
            id: Uuid::nil(),
            name: provider.into(),
            provider: provider.into(),
            label: "L",
            ready,
            pick: ready,
            missing_secrets: if ready { vec![] } else { vec!["api_key", "api_secret"] },
            unsupported: None,
            history_limit_days: reach.map(|_| 730),
            reach_from: reach,
            requests: Some(requests),
            quota: None,
        }
    }

    /// `pick` is written on ready connectors only.
    #[test]
    fn pick_marks_ready_connectors_only() {
        let ready = serde_json::to_value(conn("eodhd", true, 1, None)).unwrap();
        let not = serde_json::to_value(conn("kraken", false, 1, None)).unwrap();
        assert_eq!(ready["pick"], json!(true));
        assert!(not.get("pick").is_none(), "{not}");
    }

    #[test]
    fn the_recommendation_uses_stored_data_then_the_cheapest_full_reach_connector() {
        use time::macros::datetime;
        let eq = Some("equity");
        // A stored dataset covering the window: nothing to download.
        let r = recommend("1h", eq, &[hit("1h", 100.0)], &[], &[conn("yahoo", true, 1, None)]);
        assert!(r.starts_with("use stored dataset"), "{r}");
        // Yahoo is cheaper but its depth cuts the window: the full-reach connector wins, and
        // the stored daily series is offered as an alternative, not substituted.
        let cut = Some(datetime!(2024-10-30 0:00 UTC));
        let conns = [conn("yahoo", true, 1, cut), conn("ibkr", true, 40, None), conn("alpaca", false, 1, None)];
        let r = recommend("1h", eq, &[], &[hit("1d", 100.0)], &conns);
        assert!(r.starts_with("download 1h from ibkr"), "{r}");
        assert!(r.contains("or run on the stored 1d dataset"), "{r}");
        // Only the cut one ready: it is recommended and the cut is said.
        let r = recommend("1h", eq, &[hit("1h", 12.4)], &[], &conns[..1]);
        assert!(r.contains("download 1h from yahoo") && r.contains("keeps only 730 days"), "{r}");
        assert!(r.starts_with("stored dataset"), "{r}");
        // Nothing ready: the missing credential is named.
        let r = recommend("1h", eq, &[], &[], &conns[2..]);
        assert!(r.contains("needs api_key, api_secret"), "{r}");
        // No connector at all.
        assert!(recommend("1h", eq, &[], &[], &[]).starts_with("no connector granted"));
        // No asset type known: no connector is picked blind.
        assert!(recommend("1h", None, &[], &[], &conns).starts_with("asset_type not given"));
    }

    #[test]
    fn a_window_shorter_than_a_page_is_one_request() {
        assert_eq!(pages_for(10, 3_600, 5_000), 1);
        assert_eq!(pages_for(0, 3_600, 5_000), 1);
        assert_eq!(pages_for(3_600 * 5_001, 3_600, 5_000), 2);
    }

    #[test]
    fn a_top_up_asks_for_a_window_worth_a_request() {
        use time::macros::datetime;
        let step = time::Duration::minutes(5);
        let to = datetime!(2026-09-05 10:10:00 UTC);

        // Two candles missing: the ask reaches back far enough to be a real request, and
        // the caller still keeps the window it asked about.
        let from = datetime!(2026-09-05 10:00:00 UTC);
        assert_eq!(ask_from(from, to, step), to - step * MIN_ASK_BARS);
        // A window already wide enough is left exactly where it is: never widened for its
        // own sake, and never narrowed.
        let wide = to - step * (MIN_ASK_BARS + 10);
        assert_eq!(ask_from(wide, to, step), wide);
    }

    fn item(at: usize, provider: &str, tf: &str, ts: &[&str]) -> AlignItem {
        AlignItem {
            at,
            provider: provider.into(),
            timeframe: tf.into(),
            ts: ts.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    /// The reason the shared clock exists: two providers stamp the same trading day at two
    /// different instants, and a raw timestamp match pairs none of them.
    #[test]
    fn a_daily_row_is_a_day_whoever_stamped_it() {
        let crypto = item(
            0,
            "binance",
            "1d",
            &["2026-09-01T00:00:00Z", "2026-09-02T00:00:00Z", "2026-09-03T00:00:00Z"],
        );
        let equity = item(
            1,
            "alpaca",
            "1d",
            &["2026-09-01T04:00:00Z", "2026-09-02T04:00:00Z", "2026-09-03T04:00:00Z"],
        );
        let out = align_batch(None, &[crypto, equity]);
        assert_eq!(out.clock["rows"], json!(3), "three days, not six");
        assert_eq!(out.clock["grain"], json!("1d"));
        assert_eq!(out.maps[0].as_ref().unwrap(), &vec![Some(0), Some(1), Some(2)]);
        assert_eq!(out.maps[1].as_ref().unwrap(), &vec![Some(0), Some(1), Some(2)]);
    }

    /// A comparison overlay is drawn on the price pane's own candles: the rows are the
    /// caller's, and a day the other instrument did not trade is a hole, not a shifted row.
    #[test]
    fn a_reference_clock_keeps_its_own_rows() {
        let base = ClockRef {
            provider: Some("alpaca".into()),
            ts: vec![
                "2026-09-01T04:00:00Z".into(),
                "2026-09-02T04:00:00Z".into(),
                "2026-09-03T04:00:00Z".into(),
            ],
        };
        // The other instrument skipped the middle day, and starts a day earlier.
        let other = item(
            0,
            "binance",
            "1d",
            &["2026-08-31T00:00:00Z", "2026-09-01T00:00:00Z", "2026-09-03T00:00:00Z"],
        );
        let out = align_batch(Some(&base), &[other]);
        assert_eq!(out.clock["rows"], json!(3), "the base's rows, not the union's four");
        assert_eq!(out.clock["ts"][0], json!("2026-09-01T04:00:00Z"), "the base's own stamps");
        assert_eq!(out.maps[0].as_ref().unwrap(), &vec![Some(1), None, Some(2)]);
    }

    /// Same rule as `/api/quant/portfolio`: an intraday bucket cannot hold two providers'
    /// anchors, so the batch says so instead of pairing bars 90 minutes apart.
    #[test]
    fn intraday_across_providers_is_refused_not_approximated() {
        let a = item(0, "binance", "4h", &["2026-09-01T00:00:00Z"]);
        let b = item(1, "alpaca", "4h", &["2026-09-01T13:30:00Z"]);
        let out = align_batch(None, &[a, b]);
        assert_eq!(out.clock["refused"]["code"], json!("intraday_mixed"));
        assert!(out.maps.iter().all(Option::is_none), "no map is better than a wrong one");

        // One provider at a time is exact matching, which is honest and still useful.
        let a = item(0, "binance", "4h", &["2026-09-01T00:00:00Z", "2026-09-01T04:00:00Z"]);
        let b = item(1, "binance", "4h", &["2026-09-01T04:00:00Z"]);
        let out = align_batch(None, &[a, b]);
        assert_eq!(out.clock["rows"], json!(2));
        assert_eq!(out.maps[1].as_ref().unwrap(), &vec![None, Some(0)]);
    }

    /// Two timeframes are two clocks. Aligning them would put a week of one instrument on
    /// one row of the other and call it a period.
    #[test]
    fn two_timeframes_are_not_one_clock() {
        let a = item(0, "binance", "1d", &["2026-09-01T00:00:00Z"]);
        let b = item(1, "binance", "1w", &["2026-09-01T00:00:00Z"]);
        let out = align_batch(None, &[a, b]);
        assert_eq!(out.clock["refused"]["code"], json!("mixed_timeframe"));
    }

    #[test]
    fn a_stale_window_is_reloaded_rather_than_walked_forward() {
        use time::macros::datetime;
        let step = time::Duration::minutes(5);
        let since = datetime!(2026-09-05 10:00:00 UTC);
        // CATCH_UP_MAX periods still walk forward…
        let edge = since + step * (CATCH_UP_MAX as i32);
        assert!(catch_up_window(since, step, edge).is_some());
        // …one more and the chart is looking at an old window, not a seam.
        assert!(catch_up_window(since, step, edge + step * 2).is_none());
    }

    fn bar(ts: &str, o: f64, h: f64, l: f64, c: f64, v: f64) -> store::Bar {
        store::Bar {
            ts: OffsetDateTime::parse(ts, &Rfc3339).unwrap(),
            open: o,
            high: h,
            low: l,
            close: c,
            volume: v,
            adj_open: None,
            adj_high: None,
            adj_low: None,
            adj_close: None,
        }
    }

    /// The outage the live recorder sat through is a hole to ask about; neighbours are not,
    /// and a hole the provider already answered empty (the futures daily break) is never
    /// asked again.
    #[test]
    fn interior_holes_skip_neighbours_and_confirmed_breaks() {
        let rows = [
            bar("2026-10-21T20:58:00Z", 1.0, 1.0, 1.0, 1.0, 1.0),
            bar("2026-10-21T20:59:00Z", 1.0, 1.0, 1.0, 1.0, 1.0),
            bar("2026-10-21T22:00:00Z", 1.0, 1.0, 1.0, 1.0, 1.0),
            bar("2026-10-22T07:06:00Z", 1.0, 1.0, 1.0, 1.0, 1.0),
            bar("2026-10-22T10:58:00Z", 1.0, 1.0, 1.0, 1.0, 1.0),
            bar("2026-10-22T10:59:00Z", 1.0, 1.0, 1.0, 1.0, 1.0),
        ];
        let s = |t: &str| OffsetDateTime::parse(t, &Rfc3339).unwrap().unix_timestamp();
        let mut confirmed = std::collections::HashSet::new();
        confirmed.insert((s("2026-10-21T20:59:00Z"), s("2026-10-21T22:00:00Z")));
        assert_eq!(
            interior_holes(&rows, 60, &confirmed),
            vec![
                (s("2026-10-21T22:00:00Z"), s("2026-10-22T07:06:00Z")),
                (s("2026-10-22T07:06:00Z"), s("2026-10-22T10:58:00Z")),
            ]
        );
    }

    #[test]
    fn consolidation_picks_the_coarsest_divisor() {
        let served = ["1m", "5m", "15m", "1h", "4h", "1d", "1w"];
        assert_eq!(consolidation_base(&served, "2m"), Some("1m"));
        assert_eq!(consolidation_base(&served, "7m"), Some("1m"));
        assert_eq!(consolidation_base(&served, "10m"), Some("5m"));
        assert_eq!(consolidation_base(&served, "30m"), Some("15m"));
        assert_eq!(consolidation_base(&served, "2h"), Some("1h"));
        assert_eq!(consolidation_base(&served, "8h"), Some("4h"));
        assert_eq!(consolidation_base(&served, "2w"), Some("1w"));
        assert_eq!(consolidation_base(&served, "3d"), Some("1d"));
        // Served as is, a month from fixed periods, or a non-canonical spelling: no.
        assert_eq!(consolidation_base(&served, "1h"), None);
        assert_eq!(consolidation_base(&served, "3M"), None);
        assert_eq!(consolidation_base(&served, "7min"), None);
    }

    /// A stock's 2h bars open with its session (13:30 UTC), not on the epoch grid; the first
    /// day of the window starts mid-session and borrows the next day's opening time.
    #[test]
    fn intraday_consolidation_is_session_anchored() {
        let h = |d: &str, hh: u32, mm: u32, c: f64| bar(&format!("2024-01-{d}T{hh:02}:{mm:02}:00Z"), c, c + 1.0, c - 1.0, c, 10.0);
        let rows = vec![
            h("02", 14, 30, 1.0),
            h("02", 15, 30, 2.0),
            h("02", 16, 30, 3.0),
            h("03", 13, 30, 4.0),
            h("03", 14, 30, 5.0),
            h("03", 15, 30, 6.0),
        ];
        let tf = crate::timeframe::Timeframe::parse("2h").unwrap();
        let out = consolidate(&rows, tf);
        let ts: Vec<String> = out.iter().map(|b| b.ts.format(&Rfc3339).unwrap()).collect();
        assert_eq!(
            ts,
            [
                "2024-01-02T13:30:00Z",
                "2024-01-02T15:30:00Z",
                "2024-01-03T13:30:00Z",
                "2024-01-03T15:30:00Z"
            ]
        );
        assert_eq!((out[2].open, out[2].close, out[2].high, out[2].low), (4.0, 5.0, 6.0, 3.0));
        assert_eq!(out[2].volume, 20.0);
        // The live fold starts from the newest bucket's own base bars, and only those.
        let tail = newest_bucket_base(&rows, &out);
        let ts: Vec<String> = tail.iter().map(|b| b.ts.format(&Rfc3339).unwrap()).collect();
        assert_eq!(ts, ["2024-01-03T15:30:00Z"]);
        assert!(newest_bucket_base(&rows, &[]).is_empty());
    }
}

#[cfg(test)]
mod quote_stream_tests {
    use super::*;
    use tokio::sync::broadcast;

    fn hub() -> live::hub::LiveHub {
        let pool = sqlx::postgres::PgPoolOptions::new().connect_lazy("postgres://otw@127.0.0.1:1/none").unwrap();
        live::hub::LiveHub::new(pool, reqwest::Client::new(), otw_store::crypto::SecretCipher::from_master("t").unwrap())
    }

    fn kind_and_data(ev: &crate::sse::Frame) -> String {
        // Rendered as the SSE route writes it; the kind and payload are what the client reads.
        let ev = crate::sse::Frame { event: ev.event, data: ev.data.clone() };
        format!("{:?}", ev.into_sse())
    }

    /// A book ticker can fire hundreds of times a second: a viewer gets the first at once,
    /// then at most one per period, always the newest, and the last move is never lost.
    #[tokio::test]
    async fn quotes_are_thinned_to_the_newest_and_the_last_is_kept() {
        let (tx, rx) = broadcast::channel(1024);
        let sub = hub().detached_subscription(rx);
        let mut s = quote_stream(sub, Some(3), "native");
        let first = s.next().await.unwrap().unwrap();
        assert!(kind_and_data(&first).contains("quote_status"), "the status opens the stream");
        let at = OffsetDateTime::now_utc();
        for i in 0..40 {
            let q = live::LiveQuote::new(100.0, 100.01 + i as f64 * 0.01, at).unwrap();
            tx.send(live::hub::LiveMsg::Quote(q)).unwrap();
        }
        let mut got = Vec::new();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(700);
        while let Ok(Some(Ok(ev))) = tokio::time::timeout_at(deadline, s.next()).await {
            got.push(kind_and_data(&ev));
        }
        assert!(!got.is_empty() && got.len() <= 4, "thinned: {got:?}");
        assert!(got[0].contains("100.01"), "the first goes out at once: {got:?}");
        assert!(got.last().unwrap().contains("100.4"), "the newest is the last sent: {got:?}");
        assert!(got.iter().all(|e| e.contains("event: quote") && e.contains(r#"\"i\":3"#)), "quote events tagged with the pane: {got:?}");
        // The hub closing the channel ends the stream.
        drop(tx);
        assert!(tokio::time::timeout(std::time::Duration::from_secs(1), s.next()).await.unwrap().is_none());
    }
}
