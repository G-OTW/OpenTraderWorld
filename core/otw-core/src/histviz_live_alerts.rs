//! Chart alerts on a live feed: the `app` and `background_live` modes.
//!
//! The `background` mode polls closed bars (`histviz_alerts`). These two ride the live hub
//! instead, so a crossing is seen on the tick rather than at the next poll:
//!
//! - **`background_live`** holds its feed for as long as the alert is armed, browser or not.
//! - **`app`** holds it only while the app is open somewhere: a signed-in tab holds the live
//!   socket (`live_ws`) for as long as it is open, and once the last one has been gone for
//!   [`PRESENCE_TTL`] the feed is released like a chart pane that was closed.
//!
//! One task per alert, each holding its own hub subscription. The hub ref-counts them, so ten
//! alerts and a chart pane on BTCUSDT 1m still share one socket and one upstream stream. A
//! reconciler owns the tasks: it starts what is wanted, stops what is not, and restarts an
//! alert whose settings changed. A task that failed (a refused key, a plan without streaming)
//! is retried after [`RETRY_AFTER`], or at once when the user edits the alert.
//!
//! **A `background_live` alert that cannot watch says so.** The feed it rides may be down (the
//! hub keeps reconnecting) or the alert may fail outright; with nobody looking at a chart,
//! either one is an alert that silently cannot fire. A feed not live for [`BLIND_AFTER`] is
//! notified on the alert's own channels, and again when it is back; a failure is notified once
//! per distinct error. An `app` alert only runs with the app open, so it sends none of these.
//!
//! What a live alert judges depends on its frequency: `bar_close` waits for the bar to close
//! (the feed says so, no polling), every other frequency judges the price as it moves, which
//! is the point of choosing live. A price against a fixed level judges the last trade whatever
//! its field; `high` and `low` only differ from it on a closed bar. Any other pair is
//! re-evaluated on the closed bars plus the forming one, at most once a second. A script side
//! keeps a live session (Pine's realtime model) on a thread of its own: the window runs once
//! when the watch starts, then a tick reruns only the forming bar from the last confirmed
//! state, and a closed bar commits it.
//!
//! A script's alert condition (`fires`) follows Pine's alert frequencies on the forming bar:
//! once per bar (an `alertcondition`, or `alert.freq_once_per_bar`), at the bar's close only
//! (`alert.freq_once_per_bar_close`), or on every reading (`alert.freq_all`), all of them
//! within the alert's own frequency.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Result};
use sqlx::PgPool;
use time::OffsetDateTime;
use tokio::sync::{broadcast::error::RecvError, Notify};
use tokio::task::JoinHandle;
use uuid::Uuid;

use otw_store::connectors as conn_store;
use otw_store::histdata::Bar;
use otw_store::histviz::{self as store, Alert};
use otw_store::market_sessions::Session;

use crate::backtest::script::LiveScript;
use crate::backtest::Operand;
use crate::histviz_alerts::{self as alerts, AlertCx, Probe, ScriptSpec};
use crate::live::{
    self,
    hub::{LiveHub, LiveMsg, LiveTarget, Subscription},
    LiveEvent, SourcePref,
};

/// How long an `app` alert keeps its feed after the last tab closed its live socket: a reload,
/// or a socket dropped and reconnecting with backoff, is not the app being closed.
const PRESENCE_TTL: i64 = 150;
/// Reconciler period, on top of the pokes a create/update/delete sends.
const RECONCILE: Duration = Duration::from_secs(15);
/// Wait before the first pass, so a restart does not race the migrations and the connectors.
const WARMUP: Duration = Duration::from_secs(20);
/// A failed alert is tried again after this, unless the user edits it first.
const RETRY_AFTER: Duration = Duration::from_secs(300);
/// What the alert last saw is written at most this often: a tick feed must not become a
/// database write per trade.
const CHECKPOINT: Duration = Duration::from_secs(30);
/// A series pair is re-evaluated on the forming bar at most this often.
const INDICATOR_THROTTLE: Duration = Duration::from_secs(1);
/// How long the feed may be down before the alert says it cannot watch.
const BLIND_AFTER: Duration = Duration::from_secs(120);
/// A task running this long has recovered: the next failure is news again, even the same one.
const STEADY: Duration = Duration::from_secs(600);
/// A script session holding this many bars is opened again on the window, so a feed running
/// for weeks keeps about one window of state rather than every bar since it started.
const SCRIPT_BARS_KEPT: usize = 2 * alerts::SCRIPT_BARS as usize;

/// Handle kept in `AppState`: the page's presence and the reconciler's wake-up.
#[derive(Clone)]
pub struct LiveAlerts(Arc<Inner>);

struct Inner {
    /// Live sockets open right now, one per signed-in tab.
    tabs: AtomicUsize,
    /// Unix seconds the last socket closed.
    left_at: AtomicI64,
    poke: Notify,
}

/// A tab holding its live socket. Dropped with the socket.
pub struct Tab(LiveAlerts);

impl Drop for Tab {
    fn drop(&mut self) {
        // Stamped before the count falls, so a count of zero never meets a stale stamp.
        self.0 .0.left_at.store(OffsetDateTime::now_utc().unix_timestamp(), Ordering::SeqCst);
        self.0 .0.tabs.fetch_sub(1, Ordering::SeqCst);
    }
}

impl LiveAlerts {
    /// A tab opened its live socket: the app is open. The first one wakes the reconciler, so
    /// `app` alerts start at once rather than at the next period.
    pub fn tab_opened(&self) -> Tab {
        if self.0.tabs.fetch_add(1, Ordering::SeqCst) == 0 {
            self.poke();
        }
        Tab(self.clone())
    }

    /// Alerts changed: reconcile now rather than at the next period.
    pub fn poke(&self) {
        self.0.poke.notify_one();
    }

    fn present(&self) -> bool {
        if self.0.tabs.load(Ordering::SeqCst) > 0 {
            return true;
        }
        let now = OffsetDateTime::now_utc().unix_timestamp();
        now - self.0.left_at.load(Ordering::SeqCst) < PRESENCE_TTL
    }
}

struct Running {
    /// Ends with the failure, if it failed.
    handle: JoinHandle<Option<Failure>>,
    /// The settings it was started with; a different `updated_at` means restart.
    updated_at: OffsetDateTime,
    started: Instant,
}

/// Why a watch ended: the sentence shown, and what makes it the same failure as the last one.
struct Failure {
    msg: String,
    key: String,
}

impl Failure {
    fn of(e: &anyhow::Error) -> Failure {
        let msg = alerts::short(&format!("{e:#}"));
        let key = if e.is::<TooFewBars>() { "too few bars".into() } else { msg.clone() };
        Failure { msg, key }
    }
}

/// Too little history to judge. Its sentence counts the bars, and one more bar at the next try
/// is not news.
#[derive(Debug)]
struct TooFewBars(String);

impl std::fmt::Display for TooFewBars {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TooFewBars {}

/// The failure ([`Failure::key`]) each alert was last notified of, with the settings it failed
/// under.
type Told = HashMap<Uuid, (OffsetDateTime, String)>;

pub fn spawn(pool: PgPool, hub: LiveHub, cx: AlertCx) -> LiveAlerts {
    let ctl = LiveAlerts(Arc::new(Inner {
        tabs: AtomicUsize::new(0),
        left_at: AtomicI64::new(0),
        poke: Notify::new(),
    }));
    let this = ctl.clone();
    let cx = Arc::new(cx);
    tokio::spawn(async move {
        tokio::time::sleep(WARMUP).await;
        let mut running: HashMap<Uuid, Running> = HashMap::new();
        let mut failed: HashMap<Uuid, (OffsetDateTime, Instant)> = HashMap::new();
        let mut told: Told = HashMap::new();
        loop {
            if let Err(e) = reconcile(&pool, &hub, &cx, &this, &mut running, &mut failed, &mut told).await {
                tracing::error!("live chart alerts: reconcile failed: {e:#}");
            }
            tokio::select! {
                _ = this.0.poke.notified() => {}
                _ = tokio::time::sleep(RECONCILE) => {}
            }
        }
    });
    ctl
}

async fn reconcile(
    pool: &PgPool,
    hub: &LiveHub,
    cx: &Arc<AlertCx>,
    ctl: &LiveAlerts,
    running: &mut HashMap<Uuid, Running>,
    failed: &mut HashMap<Uuid, (OffsetDateTime, Instant)>,
    told: &mut Told,
) -> Result<()> {
    let present = ctl.present();
    let wanted: HashMap<Uuid, Alert> = store::live_alerts(pool)
        .await?
        .into_iter()
        .filter(|a| a.mode == "background_live" || present)
        .map(|a| (a.id, a))
        .collect();

    // Reap the tasks that ended on their own: a one-shot that fired, or a failure.
    let done: Vec<Uuid> =
        running.iter().filter(|(_, r)| r.handle.is_finished()).map(|(id, _)| *id).collect();
    for id in done {
        let r = running.remove(&id).expect("listed above");
        let failure = r.handle.await.unwrap_or_else(|_| Some(Failure::of(&anyhow!("the alert task panicked"))));
        if let Some(Failure { msg, key }) = failure {
            failed.insert(id, (r.updated_at, Instant::now()));
            let known = matches!(told.get(&id), Some((at, k)) if *at == r.updated_at && *k == key);
            if let (false, Some(a)) = (known, wanted.get(&id)) {
                let details = format!(
                    "This alert cannot watch {} {}: {msg}. It is tried again every {} min, or at once when you edit it.",
                    a.ticker,
                    a.timeframe,
                    RETRY_AFTER.as_secs() / 60
                );
                if reports_feed(a) {
                    if let Err(e) = alerts::notify(pool, cx, a, format!("Chart alert stopped: {}", alerts::title_of(a)), details).await {
                        tracing::warn!("live chart alert {id}: notification failed: {e:#}");
                    }
                }
                told.insert(id, (r.updated_at, key));
            }
        }
    }
    // An edit, a deletion or a long healthy run makes the next failure news again.
    told.retain(|id, (at, _)| {
        wanted.get(id).is_some_and(|a| a.updated_at == *at) && running.get(id).is_none_or(|r| r.started.elapsed() < STEADY)
    });

    // Stop what is no longer wanted, or wanted with other settings.
    running.retain(|id, r| {
        let keep = wanted.get(id).is_some_and(|a| a.updated_at == r.updated_at);
        if !keep {
            r.handle.abort();
        }
        keep
    });
    // An edit clears a failure; so does time.
    failed.retain(|id, (updated_at, at)| {
        wanted.get(id).is_some_and(|a| a.updated_at == *updated_at) && at.elapsed() < RETRY_AFTER
    });

    for (id, a) in wanted {
        if running.contains_key(&id) || failed.contains_key(&id) {
            continue;
        }
        let updated_at = a.updated_at;
        let (pool, hub, cx) = (pool.clone(), hub.clone(), cx.clone());
        let handle = tokio::spawn(async move { watch(&pool, &hub, &cx, a).await });
        running.insert(id, Running { handle, updated_at, started: Instant::now() });
    }
    Ok(())
}

/// Whether this alert notifies its own feed trouble: only one watching with nobody in the app.
fn reports_feed(a: &Alert) -> bool {
    a.mode == "background_live"
}

/// Run one alert until it is stopped, fires its only shot, or fails. Returns the failure.
async fn watch(pool: &PgPool, hub: &LiveHub, cx: &AlertCx, a: Alert) -> Option<Failure> {
    match run(pool, hub, cx, &a).await {
        Ok(()) => None,
        Err(e) => {
            let failure = Failure::of(&e);
            tracing::warn!("live chart alert {} ({}): {}", a.id, a.ticker, failure.msg);
            let _ = store::mark_error(pool, a.id, &failure.msg).await;
            Some(failure)
        }
    }
}

/// The feed an alert rides, while it is not live: since when, why, and whether the user was
/// told.
#[derive(Default)]
struct Blind {
    since: Option<Instant>,
    reason: String,
    told: bool,
}

impl Blind {
    fn down(&mut self, reason: Option<String>) {
        self.since.get_or_insert_with(Instant::now);
        if let Some(r) = reason {
            self.reason = r;
        }
    }

    /// The feed is live again. True when the user was told it was not.
    fn up(&mut self) -> bool {
        std::mem::take(self).told
    }

    /// How long until the user should be told, while that is still to come.
    fn wait(&self) -> Option<Duration> {
        let since = self.since.filter(|_| !self.told)?;
        Some(BLIND_AFTER.saturating_sub(since.elapsed()))
    }
}

async fn run(pool: &PgPool, hub: &LiveHub, cx: &AlertCx, a: &Alert) -> Result<()> {
    if let Some(why) = live::stream_refusal(&a.provider, &a.asset_type, &a.timeframe) {
        bail!(why);
    }
    let tf = crate::histdata::timeframe_secs(&a.timeframe).map_err(|e| anyhow!("{e}"))?;
    let connector_id = alerts::resolve_connector(pool, a).await?;
    let connector = conn_store::get(pool, connector_id)
        .await?
        .ok_or_else(|| anyhow!("the connector this alert reads through was deleted"))?;
    let probe = Probe::load(pool, a).await?;
    let series = probe.series_read();
    let mut points = hub.subscribe_points();
    let session = alerts::session_of(pool, a).await?;

    // The closed bars the series need before the first live event can be judged: their
    // lookback, or the previous close a bar-close crossing is measured against.
    let keep = probe.bars_wanted() as usize;
    let at_close = judged_at_close(a, &probe);
    let closed = if !probe.is_level() || at_close {
        let recent = alerts::load_bars(pool, cx, a, keep as i64).await?;
        let closed = alerts::closed_bars(&recent.bars, tf, OffsetDateTime::now_utc());
        if let Some(why) = probe.shortage(&a.ticker, &closed, recent.unread.as_deref()) {
            return Err(TooFewBars(why).into());
        }
        closed
    } else {
        Vec::new()
    };

    let Subscription { mut rx, snapshot, status, guard: _guard, .. } = hub.subscribe(LiveTarget {
        // Watching is not recording, exactly like the chart the alert was drawn on.
        dataset_id: None,
        connector_id,
        connector: connector.name,
        provider: a.provider.clone(),
        asset_type: a.asset_type.clone(),
        ticker: a.ticker.clone(),
        timeframe: a.timeframe.clone(),
        // Every print, not the candle push, where the venue streams them. A closed-bar alert
        // (`Watch::at_close`) keeps the venue's candles: its closed flag decides the close.
        source: if at_close {
            SourcePref::Candles
        } else {
            SourcePref::Ticks
        },
    })?;
    if status.state == "stopped" {
        bail!(status.message.unwrap_or_else(|| "the live feed stopped".into()));
    }

    let scripts = match probe.script_spec() {
        Some(spec) => Some(ScriptFeed::start(spec, a.id).await?),
        None => None,
    };
    let mut w = Watch {
        pool,
        cx,
        a,
        probe,
        scripts,
        session: session.as_ref(),
        keep,
        prev: None,
        closed,
        last_fired: a.last_fired_at,
        last_eval: None,
        last_mark: Instant::now(),
        at_close,
        fired_bar: None,
        said: None,
    };
    // A script runs its window now, so the first tick costs one bar.
    if w.at_close() || w.scripts.is_some() {
        let v = w.series_value(None).await?;
        if w.at_close() {
            w.prev = v;
        }
    }
    store::mark_checked(pool, a.id, None, None).await?;
    if let Some(e) = snapshot {
        if w.on_bar(&e).await? {
            return Ok(());
        }
    }
    let mut blind = Blind::default();
    if status.state != "live" {
        blind.down(status.message);
    }
    loop {
        // Never told it was down, an `app` alert has no "back" to send either.
        let wait = blind.wait().filter(|_| reports_feed(a));
        let msg = tokio::select! {
            m = rx.recv() => m,
            // A new value of a series the indicator reads: the next reading must see it.
            p = points.recv(), if !series.is_empty() => {
                if p.map_or(true, |p| series.contains(&p.series_id)) {
                    w.probe.rebind_series(pool).await?;
                }
                continue;
            }
            _ = tokio::time::sleep(wait.unwrap_or(BLIND_AFTER)), if wait.is_some() => {
                blind.told = true;
                let details = format!(
                    "The {} live feed for {} has been down for {} min, so this alert cannot fire until it is back. It keeps reconnecting on its own. Last error: {}",
                    a.provider,
                    a.ticker,
                    BLIND_AFTER.as_secs() / 60,
                    if blind.reason.is_empty() { "none given" } else { blind.reason.as_str() },
                );
                alerts::notify(pool, cx, a, format!("Chart alert not watching: {}", alerts::title_of(a)), details).await?;
                continue;
            }
        };
        match msg {
            Ok(LiveMsg::Bar(e)) => {
                if w.on_bar(&e).await? {
                    return Ok(());
                }
            }
            Ok(LiveMsg::Status(s)) if s.state == "stopped" => {
                bail!(s.message.unwrap_or_else(|| "the live feed stopped".into()));
            }
            Ok(LiveMsg::Status(s)) if s.state == "live" => {
                if blind.up() {
                    let details = format!("The {} live feed for {} is back: this alert is watching again.", a.provider, a.ticker);
                    alerts::notify(pool, cx, a, format!("Chart alert watching again: {}", alerts::title_of(a)), details).await?;
                }
            }
            Ok(LiveMsg::Status(s)) => blind.down(s.message),
            // Bar subscriptions carry no quote.
            Ok(LiveMsg::Quote(_)) => {}
            // A burst the task could not keep up with: the next event carries the price.
            Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => bail!("the live feed closed"),
        }
    }
}

/// One alert's state while it watches a feed.
struct Watch<'a> {
    pool: &'a PgPool,
    cx: &'a AlertCx,
    a: &'a Alert,
    probe: Probe,
    /// The script sessions, when a side reads a script.
    scripts: Option<ScriptFeed>,
    session: Option<&'a Session>,
    /// Closed bars kept for the series.
    keep: usize,
    /// Both series at the last reading, which the next one is compared against. `None` until
    /// the first reading, so an alert armed above the price does not fire on its first tick.
    prev: Option<(f64, f64)>,
    closed: Vec<Bar>,
    last_fired: Option<OffsetDateTime>,
    last_eval: Option<Instant>,
    last_mark: Instant,
    /// Judged on closed bars only ([`judged_at_close`]).
    at_close: bool,
    /// The bar a `fires` alert last fired on, so it fires once per bar.
    fired_bar: Option<OffsetDateTime>,
    /// The message the script's `alert()` gave at the last reading.
    said: Option<String>,
}

/// Judged on closed bars only: asked for, a close state, or a script `alert()` set to fire
/// once per bar at its close.
fn judged_at_close(a: &Alert, probe: &Probe) -> bool {
    a.frequency == "bar_close" || alerts::at_close(&a.op) || (alerts::fires(&a.op) && probe.alert_at_close())
}

/// Whether a reading fires, before the alert's frequency. Two series fire on a crossing since
/// the previous reading. A script's condition (`fires`) fires while it holds, as in Pine: once
/// per bar, so a forming bar flipping true, false, true fires once, unless the script asked
/// for every call (`every_call`).
fn hit(
    op: &str,
    prev: Option<(f64, f64)>,
    cur: (f64, f64),
    every_call: bool,
    fired_bar: Option<OffsetDateTime>,
    bar_ts: OffsetDateTime,
) -> bool {
    if alerts::fires(op) {
        return alerts::holds(cur.0) && (every_call || fired_bar != Some(bar_ts));
    }
    prev.is_some_and(|(pl, pr)| alerts::crossed(op, pl - pr, cur.0 - cur.1, 0.0))
}

impl Watch<'_> {
    /// Both series on the closed bars, plus the forming one when given.
    async fn series_value(&mut self, forming: Option<Bar>) -> Result<Option<(f64, f64)>> {
        let ticker = &self.a.ticker;
        let Some(feed) = &self.scripts else {
            return Ok(match forming {
                None => self.probe.last_watched(ticker, &self.closed).await,
                Some(f) => {
                    let mut bars = self.closed.clone();
                    bars.push(f);
                    self.probe.last_watched(ticker, &bars).await
                }
            });
        };
        let (got, said) = feed.eval(self.closed.clone(), forming.clone()).await?;
        self.said = said;
        // A side that is not a script reads the same bars the usual way.
        let mut bars = Vec::new();
        if feed.scripted.contains(&false) {
            bars = self.closed.clone();
            bars.extend(forming);
        }
        let side = |k: usize, op: &Operand| if feed.scripted[k] { got[k] } else { self.probe.side_last(op, ticker, &bars) };
        Ok(side(0, &self.probe.lhs).zip(side(1, &self.probe.rhs)))
    }

    fn at_close(&self) -> bool {
        self.at_close
    }

    /// Judge one event. True = the alert is done (a one-shot that fired).
    async fn on_bar(&mut self, e: &LiveEvent) -> Result<bool> {
        let fires = alerts::fires(&self.a.op);
        let mut fresh = false;
        if e.closed {
            let bar = e.as_bar();
            match self.closed.last() {
                Some(last) if last.ts == bar.ts => *self.closed.last_mut().expect("some") = bar,
                Some(last) if last.ts > bar.ts => {}
                _ => {
                    self.closed.push(bar);
                    fresh = true;
                }
            }
            let excess = self.closed.len().saturating_sub(self.keep.max(2));
            self.closed.drain(..excess);
        }

        let cur = if self.at_close() {
            // A close state holds on every bar past the level, so a bar already judged (the
            // snapshot, a revised close) must not fire it a second time. Nor a condition.
            if !e.closed || ((alerts::at_close(&self.a.op) || fires) && !fresh) {
                return Ok(false);
            }
            self.series_value(None).await?
        } else if !self.probe.is_level() {
            if !e.closed && self.last_eval.is_some_and(|t| t.elapsed() < INDICATOR_THROTTLE) {
                return Ok(false);
            }
            // A condition holding on a bar closed before the watch (the snapshot, a revised
            // close) is the past, not news.
            if fires && e.closed && !fresh {
                return Ok(false);
            }
            self.last_eval = Some(Instant::now());
            self.series_value((!e.closed).then(|| e.as_bar())).await?
        } else {
            // A plain level: the last trade, against the fixed value.
            self.probe.last_watched(&self.a.ticker, &[e.as_bar()]).await.map(|(_, level)| (e.close, level))
        };
        let Some(cur) = cur.filter(|(l, r)| l.is_finite() && r.is_finite()) else {
            return Ok(false);
        };

        let now = OffsetDateTime::now_utc();
        // Past its expiry the alert is done; the background loop disables the row.
        if self.a.expires_at.is_some_and(|t| t <= now) {
            return Ok(true);
        }
        let hit = hit(&self.a.op, self.prev, cur, self.probe.alert_every_call(), self.fired_bar, e.bar_ts);
        self.prev = Some(cur);
        if hit && alerts::allows(self.a, self.last_fired, self.session, now)? {
            // A trade on alert is priced from the instrument's last price, seen now.
            let trigger = crate::alert_trade::Trigger { price: e.close, at: now };
            let said = self.said.clone();
            alerts::fire(self.pool, self.cx, self.a, &self.probe, cur, e.bar_ts, !e.closed, Some(trigger), said).await?;
            self.last_fired = Some(now);
            self.fired_bar = Some(e.bar_ts);
            self.last_mark = Instant::now();
            return Ok(self.a.frequency == "once");
        }
        if self.last_mark.elapsed() >= CHECKPOINT {
            self.last_mark = Instant::now();
            store::mark_checked(self.pool, self.a.id, e.closed.then_some(e.bar_ts), Some(cur.0))
                .await?;
        }
        Ok(false)
    }
}

/// The scripts a live alert reads, kept as sessions ([`LiveScript`]) on a thread of their own:
/// a session holds `Rc`s, so it cannot move between the async workers. The thread ends when
/// the watch drops this.
struct ScriptFeed {
    jobs: std::sync::mpsc::Sender<ScriptJob>,
    /// Which sides read a script; the others are resolved by the probe.
    scripted: [bool; 2],
}

/// Each script side on the newest bar, and the message the watched side's `alert()` gave there.
type ScriptReply = ([Option<f64>; 2], Option<String>);

struct ScriptJob {
    closed: Vec<Bar>,
    forming: Option<Bar>,
    reply: tokio::sync::oneshot::Sender<ScriptReply>,
}

impl ScriptFeed {
    /// Compile the scripts on their thread. `Err` when one cannot run at all.
    async fn start(spec: ScriptSpec, alert: Uuid) -> Result<ScriptFeed> {
        let scripted = [spec.sides[0].is_some(), spec.sides[1].is_some()];
        let (jobs, rx) = std::sync::mpsc::channel::<ScriptJob>();
        let (ready, is_ready) = tokio::sync::oneshot::channel();
        std::thread::Builder::new()
            .name("alert-script".into())
            .stack_size(crate::script::COMPILE_STACK)
            .spawn(move || {
                let mut s = match LiveScripts::new(spec, alert) {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = ready.send(Err(e));
                        return;
                    }
                };
                let _ = ready.send(Ok(()));
                while let Ok(job) = rx.recv() {
                    let values = s.eval(&job.closed, job.forming.as_ref());
                    let _ = job.reply.send((values, s.said()));
                }
            })?;
        is_ready.await.map_err(|_| anyhow!("the script engine failed"))?.map_err(|e| anyhow!(e))?;
        Ok(ScriptFeed { jobs, scripted })
    }

    /// Each script side on the newest bar, `None` for na, with the watched side's `alert()`
    /// message. Queued on a watcher permit like any script run.
    async fn eval(&self, closed: Vec<Bar>, forming: Option<Bar>) -> Result<ScriptReply> {
        let _permit = crate::script::watch_permit().await;
        let (reply, answer) = tokio::sync::oneshot::channel();
        self.jobs.send(ScriptJob { closed, forming, reply }).map_err(|_| anyhow!("the script engine failed"))?;
        answer.await.map_err(|_| anyhow!("the script engine failed"))
    }
}

/// The thread side of [`ScriptFeed`]: one session per script read.
struct LiveScripts {
    alert: Uuid,
    runs: Vec<ScriptRun>,
    /// Per side, the run and the plot it reads; `None` = not a script.
    sides: [Option<(usize, usize)>; 2],
    /// The failure last logged, so a script failing on every tick logs once.
    told: Option<String>,
}

struct ScriptRun {
    script: LiveScript,
    /// The last bar run as confirmed: where the window resumes.
    last: Option<Bar>,
}

impl LiveScripts {
    fn new(spec: ScriptSpec, alert: Uuid) -> Result<LiveScripts, String> {
        let ids: Vec<&String> = spec.defs.keys().collect();
        let mut runs = Vec::with_capacity(ids.len());
        for def in spec.defs.values() {
            runs.push(ScriptRun { script: LiveScript::new(def, spec.syminfo.clone(), &spec.timeframe)?, last: None });
        }
        let mut sides = [None, None];
        for (k, side) in spec.sides.iter().enumerate() {
            let Some((id, plot)) = side else { continue };
            let r = ids.iter().position(|i| *i == id).ok_or_else(|| format!("script '{id}' is not loaded"))?;
            sides[k] = Some((r, runs[r].script.plot(&spec.defs[id], plot.as_deref())?));
        }
        Ok(LiveScripts { alert, runs, sides, told: None })
    }

    /// Bring every session to `closed` plus `forming` and read each script side on the newest
    /// bar. A script that cannot run reads `None`, logged once per distinct failure.
    fn eval(&mut self, closed: &[Bar], forming: Option<&Bar>) -> [Option<f64>; 2] {
        // A late update of a bar already closed is not a forming bar.
        let forming = forming.filter(|f| closed.last().is_none_or(|c| f.ts > c.ts));
        for r in &mut self.runs {
            if let Err(e) = r.sync(closed, forming) {
                if self.told.as_ref() != Some(&e) {
                    tracing::warn!("live chart alert {}: {e}", self.alert);
                    self.told = Some(e);
                }
            }
        }
        self.sides.map(|s| s.map(|(r, p)| self.runs[r].script.last(p)).filter(|v| v.is_finite()))
    }

    /// The message the watched side's `alert()` gave on the newest bar run.
    fn said(&self) -> Option<String> {
        let (r, p) = self.sides[0]?;
        self.runs[r].script.message(p)
    }
}

impl ScriptRun {
    /// Run the bars closed since the last call and the forming one; the window from scratch the
    /// first time, after a revised or missing bar, a failed step, or once the session is long.
    fn sync(&mut self, closed: &[Bar], forming: Option<&Bar>) -> Result<(), String> {
        let resume = self.last.as_ref().and_then(|last| {
            let i = closed.iter().rposition(|b| b.ts == last.ts)?;
            same_bar(&closed[i], last).then_some(i + 1)
        });
        if let Some(i) = resume.filter(|i| self.script.committed() + closed.len() - i < SCRIPT_BARS_KEPT) {
            if self.script.advance(script_bars(&closed[i..], forming), forming.is_some()).is_ok() {
                self.last = closed.last().cloned();
                return Ok(());
            }
        }
        self.last = None;
        self.script.open(script_bars(closed, forming), forming.is_some())?;
        self.last = closed.last().cloned();
        Ok(())
    }
}

fn same_bar(a: &Bar, b: &Bar) -> bool {
    (a.ts, a.open, a.high, a.low, a.close, a.volume) == (b.ts, b.open, b.high, b.low, b.close, b.volume)
}

/// Engine columns for `closed` then `forming`; `time_close` is filled by the script.
fn script_bars(closed: &[Bar], forming: Option<&Bar>) -> otw_script::input::Bars {
    let all: Vec<&Bar> = closed.iter().chain(forming).collect();
    otw_script::input::Bars {
        time: all.iter().map(|b| (b.ts.unix_timestamp_nanos() / 1_000_000) as i64).collect(),
        time_close: Vec::new(),
        open: all.iter().map(|b| b.open).collect(),
        high: all.iter().map(|b| b.high).collect(),
        low: all.iter().map(|b| b.low).collect(),
        close: all.iter().map(|b| b.close).collect(),
        volume: all.iter().map(|b| b.volume).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    fn side(plot: &str) -> serde_json::Value {
        serde_json::json!({ "kind": "custom_indicator", "id": "s1", "plot": plot })
    }

    /// Hourly bars from 00:00, a wave around 100.
    fn hourly(n: usize) -> Vec<Bar> {
        (0..n)
            .map(|i| {
                let c = 100.0 + (i as f64 * 0.25).sin() * 5.0;
                Bar {
                    ts: datetime!(2026-09-06 00:00 UTC) + time::Duration::hours(i as i64),
                    open: c,
                    high: c + 1.0,
                    low: c - 1.0,
                    close: c,
                    volume: 1.0,
                    adj_open: None,
                    adj_high: None,
                    adj_low: None,
                    adj_close: None,
                }
            })
            .collect()
    }

    /// `b` with its close moved to `close`, the candle widened to hold it.
    fn moved(b: &Bar, close: f64) -> Bar {
        Bar { close, high: b.high.max(close), low: b.low.min(close), ..b.clone() }
    }

    /// Script `s1`, fast SMA(3) against slow SMA(20).
    fn cross() -> Probe {
        alerts::script_probe(side("fast"), side("slow"), 3.0)
    }

    /// Fast SMA(3) against a level.
    fn fast_level() -> Probe {
        alerts::script_probe(side("fast"), serde_json::json!({ "kind": "const", "value": 100.0 }), 3.0)
    }

    /// Both sides as a full run of the window gives them, what the session must match. A fresh
    /// probe each time: a script history caches runs by window, not by bar values.
    fn full(make: fn() -> Probe, closed: &[Bar], forming: Option<&Bar>) -> [Option<f64>; 2] {
        let bars: Vec<Bar> = closed.iter().chain(forming).cloned().collect();
        let (l, r) = make().pair("X", &bars);
        [l.last().copied().flatten(), r.last().copied().flatten()]
    }

    #[test]
    fn a_script_alert_is_judged_on_the_tick_unless_asked_at_close() {
        let mut a = alerts::alert();
        a.mode = "background_live".into();
        a.lhs = side("fast");
        a.rhs = side("slow");
        a.op = "crosses".into();
        let p = alerts::script_probe(a.lhs.clone(), a.rhs.clone(), 3.0);
        assert!(p.reads_script());
        for f in ["once", "every", "cooldown", "session"] {
            a.frequency = f.into();
            assert!(!judged_at_close(&a, &p), "{f}");
        }
        a.frequency = "bar_close".into();
        assert!(judged_at_close(&a, &p));
        a.frequency = "once".into();
        a.op = "close_above".into();
        assert!(judged_at_close(&a, &p));
    }

    #[test]
    fn a_script_session_reads_the_forming_bar_like_a_full_run() {
        let mut live = LiveScripts::new(cross().script_spec().unwrap(), Uuid::nil()).unwrap();
        let bars = hourly(60);

        // Opened on 50 closed bars, the 51st forming.
        let f = moved(&bars[50], 103.0);
        let got = live.eval(&bars[..50], Some(&f));
        assert!(got.iter().all(Option::is_some), "{got:?}");
        assert_eq!(got, full(cross, &bars[..50], Some(&f)));
        assert_eq!(live.runs[0].script.committed(), 50);

        // That bar closes on another price and the next one forms: one bar committed.
        let closed = [&bars[..50], &[moved(&bars[50], 98.0)]].concat();
        let f = moved(&bars[51], 101.0);
        assert_eq!(live.eval(&closed, Some(&f)), full(cross, &closed, Some(&f)));
        assert_eq!(live.runs[0].script.committed(), 51);

        // The close alone, then a closed bar revised by the feed: still the full run's values.
        assert_eq!(live.eval(&closed, None), full(cross, &closed, None));
        let mut revised = closed.clone();
        *revised.last_mut().unwrap() = moved(&closed[50], 99.5);
        assert_eq!(live.eval(&revised, Some(&f)), full(cross, &revised, Some(&f)));
        // A late update of a closed bar is not a forming bar.
        assert_eq!(live.eval(&revised, Some(&moved(&revised[50], 90.0))), full(cross, &revised, None));
    }

    #[test]
    fn one_more_bar_is_the_same_shortage_but_another_error_is_news() {
        let short = |n: u32| Failure::of(&TooFewBars(format!("SMA(200) needs 201 closed bars, X has only {n}")).into());
        assert_eq!(short(147).key, short(148).key);
        assert_ne!(short(147).msg, short(148).msg);
        assert_ne!(Failure::of(&anyhow!("status 401")).key, Failure::of(&anyhow!("status 429")).key);
        assert_ne!(Failure::of(&anyhow!("status 401")).key, short(147).key);
    }

    #[test]
    fn a_new_tick_replaces_the_forming_bar_rather_than_adding_to_it() {
        let mut live = LiveScripts::new(cross().script_spec().unwrap(), Uuid::nil()).unwrap();
        let bars = hourly(40);
        let closed = &bars[..39];
        let (a, b) = (moved(&bars[39], 120.0), moved(&bars[39], 80.0));
        let first = live.eval(closed, Some(&a));
        let second = live.eval(closed, Some(&b));
        assert_ne!(first[0], second[0]);
        assert_eq!(second, full(cross, closed, Some(&b)));
        assert_eq!(live.runs[0].script.committed(), 39);
    }

    #[test]
    fn a_long_session_is_opened_again_on_the_window() {
        let mut live = LiveScripts::new(fast_level().script_spec().unwrap(), Uuid::nil()).unwrap();
        assert_eq!(live.sides[1], None);
        let bars = hourly(SCRIPT_BARS_KEPT + 30);
        let mut window = bars[..alerts::SCRIPT_BARS as usize].to_vec();
        live.eval(&window, None);
        for b in &bars[alerts::SCRIPT_BARS as usize..] {
            window.push(b.clone());
            window.remove(0);
            let got = live.eval(&window, None);
            assert_eq!(got[0], full(fast_level, &window, None)[0]);
            assert!(live.runs[0].script.committed() < SCRIPT_BARS_KEPT);
        }
    }

    #[tokio::test]
    async fn the_script_thread_answers_each_tick() {
        let feed = ScriptFeed::start(cross().script_spec().unwrap(), Uuid::nil()).await.unwrap();
        assert_eq!(feed.scripted, [true, true]);
        let bars = hourly(30);
        for tick in [101.0, 104.0, 97.0] {
            let f = moved(&bars[29], tick);
            assert_eq!(feed.eval(bars[..29].to_vec(), Some(f.clone())).await.unwrap().0, full(cross, &bars[..29], Some(&f)));
        }
    }

    /// `b` with its open and close set, the candle widened to hold them.
    fn candle(b: &Bar, open: f64, close: f64) -> Bar {
        Bar { open, close, high: open.max(close), low: open.min(close), ..b.clone() }
    }

    #[test]
    fn a_condition_flipping_on_the_forming_bar_fires_once_per_bar() {
        let p = alerts::condition_probe(alerts::SIGNALS, "Up");
        let mut live = LiveScripts::new(p.script_spec().unwrap(), Uuid::nil()).unwrap();
        let bars = hourly(30);
        let closed = &bars[..29];
        let forming = &bars[29];
        let mut fired_bar = None;
        let mut fires = Vec::new();
        // Ticks on the forming bar: above its open, below, above again.
        for (k, close) in [101.0, 99.0, 102.0].into_iter().enumerate() {
            let [v, _] = live.eval(closed, Some(&candle(forming, 100.0, close)));
            let v = v.unwrap();
            if hit("fires", None, (v, 0.0), p.alert_every_call(), fired_bar, forming.ts) {
                fires.push(k);
                fired_bar = Some(forming.ts);
            }
        }
        assert_eq!(fires, vec![0]);
        // The next bar is a new bar: it may fire again.
        let next = [closed, &[candle(forming, 100.0, 102.0)]].concat();
        let [v, _] = live.eval(&next, Some(&candle(&hourly(31)[30], 102.0, 103.0)));
        assert!(hit("fires", None, (v.unwrap(), 0.0), false, fired_bar, hourly(31)[30].ts));
        // Asked for every call, each reading that holds fires.
        assert!(hit("fires", None, (1.0, 0.0), true, fired_bar, forming.ts));
        assert!(!hit("fires", Some((0.0, 0.0)), (0.0, 0.0), true, None, forming.ts));
        // Two series still need a crossing since the previous reading.
        assert!(!hit("above", None, (2.0, 1.0), false, None, forming.ts));
        assert!(hit("above", Some((0.5, 1.0)), (2.0, 1.0), false, None, forming.ts));
    }

    #[test]
    fn a_live_alert_call_says_its_message_and_may_wait_for_the_close() {
        let p = alerts::condition_probe(alerts::SIGNALS, "alert #1");
        let mut live = LiveScripts::new(p.script_spec().unwrap(), Uuid::nil()).unwrap();
        let bars = hourly(20);
        let [v, _] = live.eval(&bars[..19], Some(&candle(&bars[19], 100.0, 104.5)));
        assert_eq!(v, Some(1.0));
        assert_eq!(live.said().as_deref(), Some("close 104.5"));
        let [v, _] = live.eval(&bars[..19], Some(&candle(&bars[19], 100.0, 99.0)));
        assert_eq!((v, live.said()), (Some(0.0), None));

        let mut a = alerts::alert();
        a.op = "fires".into();
        a.frequency = "every".into();
        assert!(!judged_at_close(&a, &p));
        assert!(judged_at_close(&a, &alerts::condition_probe(alerts::SIGNALS, "alert #2")));
        assert!(!judged_at_close(&a, &alerts::condition_probe(alerts::SIGNALS, "Up")));
    }
}
