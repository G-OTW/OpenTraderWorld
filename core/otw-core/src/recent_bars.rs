//! The newest N bars of an instrument, for the watchers (chart alerts, trade on alert, scanner).
//!
//! A window is a count of bars, never a span of clock time: a stock has no bar at night, at
//! weekends or on holidays, so a span counted in bar lengths comes back short, and an average
//! over it is missing or, for an EMA, wrong.
//!
//! The stored series answers when it reaches the present and is long enough. Otherwise the
//! provider is asked page by page, newest first, until the count is met. Three rules:
//!
//! - **No hole is joined.** Older bars are used only once everything between them and the
//!   present was asked for.
//! - **Short is said.** [`Recent::unread`] tells a series cut by a failure or the request
//!   budget from an instrument whose whole history is that short.
//! - **Watching is not downloading.** Nothing is stored. What was fetched stays in memory, so
//!   the next bar costs one small request.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use reqwest::Client;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use otw_store::connectors as conn_store;
use otw_store::crypto::SecretCipher;
use otw_store::histdata::{self as hist_store, Bar};

/// Requests one read may spend. A longer series resumes from the cache at the next read.
const MAX_REQUESTS: usize = 10;
const DAY: i64 = 86_400;
/// A stretch without a bar this long is the start of a market's history, not a closure.
const SILENT_DAYS: i64 = 14;
/// The same for a market that never closes, in bars (one page when a page is shorter).
const SILENT_BARS: i64 = 200;
/// Fetched bars are read again from scratch after this, so a split or a correction gets in.
const CACHE_TTL: Duration = Duration::from_secs(12 * 3600);
/// Bars kept per instrument, and over all of them.
const CACHE_BARS: usize = 1_600;
const CACHE_TOTAL: usize = 250_000;

/// One instrument at one timeframe.
pub(crate) struct Source<'a> {
    pub provider: &'a str,
    pub asset_type: &'a str,
    pub ticker: &'a str,
    pub timeframe: &'a str,
}

/// The newest bars read, oldest first. The last one may still be forming.
pub(crate) struct Recent {
    pub bars: Vec<Bar>,
    /// Why older bars that may exist were not read; `None` when the count was met or the
    /// whole history is here.
    pub unread: Option<String>,
}

/// Bars already at hand, without a hole. `start`: nothing older exists.
#[derive(Clone, Default)]
struct Known {
    bars: Vec<Bar>,
    start: bool,
}

/// How a provider and a market are paged.
#[derive(Clone, Copy)]
struct Pager {
    tf: i64,
    /// Bars one request returns at most.
    page: i64,
    /// Trades around the clock, so a span of time is a count of bars.
    always_open: bool,
    /// Calendar time per trading time, and days added for a closure.
    stretch: f64,
    closure_days: i64,
    pause: Duration,
}

impl Pager {
    fn new(asset_type: &str, tf: i64, page: i64, pause: Duration) -> Pager {
        let (always_open, stretch, closure_days) = match asset_type {
            "crypto" => (true, 1.0, 0),
            _ if tf >= DAY => (false, 1.6, 5),
            "fx" | "future" => (false, 1.6, 4),
            // 6.5 hours of trading a day, five days a week.
            _ => (false, 5.5, 4),
        };
        Pager { tf, page: page.max(1), always_open, stretch, closure_days, pause }
    }

    /// Seconds a request spans to bring `want` bars, one page at most.
    fn span(&self, want: i64) -> i64 {
        let secs = (self.tf * (want + 2)) as f64 * self.stretch;
        (secs as i64 + self.closure_days * DAY).clamp(self.tf, self.tf * self.page)
    }

    /// Seconds without a bar that mean the history starts after them.
    fn silence(&self) -> i64 {
        if self.always_open {
            self.tf * self.page.min(SILENT_BARS)
        } else {
            (SILENT_DAYS * DAY).max(3 * self.tf)
        }
    }
}

/// The stored series already covers the last closed bar.
fn reaches(bars: &[Bar], tf: i64, now: OffsetDateTime) -> bool {
    bars.last().is_some_and(|b| (now - b.ts).whole_seconds() < tf * 2)
}

/// Up to `want` of the newest bars. `connect` picks the connector, called only when the
/// stored series cannot answer alone. `Err` when the present could not be read.
pub(crate) async fn load<C, CFut>(
    pool: &PgPool,
    cipher: &SecretCipher,
    http: &Client,
    src: &Source<'_>,
    want: i64,
    now: OffsetDateTime,
    connect: C,
) -> Result<Recent>
where
    C: FnOnce() -> CFut,
    CFut: Future<Output = Result<Uuid>>,
{
    let tf = crate::histdata::timeframe_secs(src.timeframe)?;
    let dataset = hist_store::find_dataset(pool, src.provider, src.asset_type, src.ticker, src.timeframe).await?;
    let stored = Known {
        bars: match &dataset {
            Some(d) => hist_store::read_bars(pool, d.id, None, Some(now), want + 2).await?,
            None => Vec::new(),
        },
        // An imported or pushed series has no provider behind it to ask for more.
        start: crate::histdata_api::stored_is_all(src.provider),
    };
    let fresh = reaches(&stored.bars, tf, now);
    if fresh && (stored.start || stored.bars.len() as i64 >= want) {
        return Ok(Recent { bars: stored.bars, unread: None });
    }
    let opened = async {
        let id = connect().await?;
        let secrets = conn_store::load_creds(pool, cipher, id).await?;
        Ok::<_, anyhow::Error>((id, secrets, crate::histdata::connector_for(src.provider)?))
    };
    let (id, secrets, rest) = match opened.await {
        Ok(v) => v,
        // The stored bars reach the present: they answer, short.
        Err(e) if fresh => return Ok(Recent { bars: stored.bars, unread: Some(format!("{e:#}")) }),
        Err(e) => return Err(e),
    };
    let cap = rest.capability();
    let pager = Pager::new(src.asset_type, tf, cap.max_bars_per_req as i64, Duration::from_millis(cap.min_interval_ms));
    let key: Key = (id, src.asset_type.into(), src.ticker.into(), src.timeframe.into());
    let known = merge(stored, cached(&key));
    let (rest, secrets) = (&rest, &secrets);
    let (got, unread) = gather(known, want, now, pager, |from, to| async move {
        Ok(rest.fetch_chunk(http, secrets, src.ticker, src.asset_type, src.timeframe, from, to).await?.bars)
    })
    .await
    .with_context(|| format!("reading {} {}", src.ticker, src.timeframe))?;
    remember(key, &got, tf, now);
    let mut bars = got.bars;
    let extra = bars.len().saturating_sub(want as usize + 2);
    bars.drain(..extra);
    Ok(Recent { bars, unread })
}

/// Stored and cached bars as one series when they overlap, else the one reaching further.
fn merge(stored: Known, cache: Option<Known>) -> Known {
    let Some(cache) = cache.filter(|c| !c.bars.is_empty()) else { return stored };
    let (Some(s0), Some(s1)) = (stored.bars.first(), stored.bars.last()) else { return cache };
    let (c0, c1) = (&cache.bars[0], &cache.bars[cache.bars.len() - 1]);
    if s0.ts > c1.ts || c0.ts > s1.ts {
        return if s1.ts > c1.ts { stored } else { cache };
    }
    let start = stored.start || (cache.start && c0.ts <= s0.ts);
    Known { bars: joined(cache.bars, stored.bars), start }
}

/// Both lists by time; `over` wins on a bar both have.
fn joined(under: Vec<Bar>, over: Vec<Bar>) -> Vec<Bar> {
    let all: BTreeMap<OffsetDateTime, Bar> = under.into_iter().chain(over).map(|b| (b.ts, b)).collect();
    all.into_values().collect()
}

/// Extend `known` to `now` and back until it holds `want` bars, newest page first. Answers
/// the series and why it is short, when older bars may exist.
async fn gather<F, Fut>(known: Known, want: i64, now: OffsetDateTime, p: Pager, mut fetch: F) -> Result<(Known, Option<String>)>
where
    F: FnMut(OffsetDateTime, OffsetDateTime) -> Fut,
    Fut: Future<Output = Result<Vec<Bar>>>,
{
    let mut out = Known::default();
    // Everything from here to the present was asked for.
    let mut cursor = now;
    // Known bars the requests have not reached yet.
    let mut below = (!known.bars.is_empty()).then_some(known);
    if let Some(k) = below.take_if(|k| reaches(&k.bars, p.tf, now)) {
        cursor = k.bars[0].ts;
        out = k;
    }
    let (mut silent, mut widen, mut requests) = (0i64, 1i64, 0usize);
    while (out.bars.len() as i64) < want && !(out.start && below.is_none()) {
        if requests == MAX_REQUESTS {
            return Ok((out, Some(format!("stopped after {MAX_REQUESTS} requests, the next read goes on from there"))));
        }
        if requests > 0 {
            tokio::time::sleep(p.pause).await;
        }
        // A market that never closes answers a page whole, so only the first read is small.
        let span = if p.always_open && requests > 0 { p.tf * p.page } else { p.span(want) * widen };
        let floor = below.as_ref().and_then(|k| k.bars.last()).map(|b| b.ts);
        let mut from = cursor - time::Duration::seconds(span);
        if let Some(f) = floor {
            from = from.max(f);
        }
        requests += 1;
        let page = match fetch(from, cursor).await {
            Ok(bars) => bars,
            Err(e) if out.bars.is_empty() => return Err(e),
            Err(e) => return Ok((out, Some(format!("{e:#}")))),
        };
        let page: Vec<Bar> = page.into_iter().filter(|b| b.ts >= from && b.ts < cursor).collect();
        // Wider than a page and full: cut at either end, so ask for less.
        if widen > 1 && page.len() as i64 >= p.page {
            widen /= 2;
            continue;
        }
        let covered = (cursor - from).whole_seconds();
        let empty = page.is_empty();
        out.bars = joined(out.bars, page);
        cursor = from;
        if floor == Some(from) {
            let k = below.take().unwrap_or_default();
            cursor = k.bars.first().map_or(from, |b| b.ts);
            out = Known { bars: joined(k.bars, out.bars), start: k.start };
            (silent, widen) = (0, 1);
        } else if empty {
            silent += covered;
            if !p.always_open {
                widen *= 2;
            }
            out.start = below.is_none() && silent >= p.silence();
        } else {
            (silent, widen) = (0, 1);
        }
    }
    Ok((out, None))
}

// ── What was fetched, kept for the next bar ──────────────────────────────────

type Key = (Uuid, String, String, String);

struct Kept {
    known: Known,
    since: Instant,
    used: Instant,
}

static CACHE: LazyLock<Mutex<HashMap<Key, Kept>>> = LazyLock::new(Default::default);

fn cached(key: &Key) -> Option<Known> {
    let mut c = CACHE.lock().ok()?;
    let k = c.get_mut(key).filter(|k| k.since.elapsed() < CACHE_TTL)?;
    k.used = Instant::now();
    Some(k.known.clone())
}

/// Keep the closed bars only: a forming one is read again.
fn remember(key: Key, got: &Known, tf: i64, now: OffsetDateTime) {
    let mut bars = crate::histviz_alerts::closed_bars(&got.bars, tf, now);
    let extra = bars.len().saturating_sub(CACHE_BARS);
    bars.drain(..extra);
    let Ok(mut c) = CACHE.lock() else { return };
    c.retain(|_, k| k.since.elapsed() < CACHE_TTL);
    let at = Instant::now();
    let since = c.get(&key).map_or(at, |k| k.since);
    c.insert(key, Kept { known: Known { bars, start: got.start && extra == 0 }, since, used: at });
    let mut total: usize = c.values().map(|k| k.known.bars.len()).sum();
    while total > CACHE_TOTAL {
        let Some(oldest) = c.iter().min_by_key(|(_, k)| k.used).map(|(k, _)| k.clone()) else { break };
        total -= c.remove(&oldest).map_or(0, |k| k.known.bars.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use time::macros::datetime;

    const M5: i64 = 300;

    fn bar(ts: OffsetDateTime, close: f64) -> Bar {
        Bar { ts, open: close, high: close, low: close, close, volume: 1.0, adj_open: None, adj_high: None, adj_low: None, adj_close: None }
    }

    /// Every bar of `[from, to)` at `tf` that `open` keeps.
    fn series(from: OffsetDateTime, to: OffsetDateTime, tf: i64, open: impl Fn(OffsetDateTime) -> bool) -> Vec<Bar> {
        let n = (to - from).whole_seconds() / tf;
        (0..n).map(|i| from + time::Duration::seconds(i * tf)).filter(|t| open(*t)).map(|t| bar(t, 100.0)).collect()
    }

    fn weekday(t: OffsetDateTime) -> bool {
        t.weekday().number_from_monday() <= 5
    }

    fn us_session(t: OffsetDateTime) -> bool {
        let m = t.hour() as i64 * 60 + t.minute() as i64;
        weekday(t) && (13 * 60 + 30..20 * 60).contains(&m)
    }

    fn pager(asset: &str, tf: i64, page: i64) -> Pager {
        Pager::new(asset, tf, page, Duration::ZERO)
    }

    /// Run over a venue holding `all`, answering the oldest `page` bars of each window.
    async fn run(known: Known, want: i64, now: OffsetDateTime, p: Pager, all: &[Bar]) -> (Known, Option<String>, usize) {
        let calls = RefCell::new(0);
        let (got, why) = gather(known, want, now, p, |from, to| {
            *calls.borrow_mut() += 1;
            let page: Vec<Bar> = all.iter().filter(|b| b.ts >= from && b.ts < to).take(p.page as usize).cloned().collect();
            async move { Ok(page) }
        })
        .await
        .unwrap();
        (got, why, calls.into_inner())
    }

    fn newest(bars: &[Bar], n: usize) -> Vec<OffsetDateTime> {
        bars[bars.len() - n..].iter().map(|b| b.ts).collect()
    }

    #[tokio::test]
    async fn an_unstored_stock_gets_its_bars_across_nights_and_weekends() {
        // Monday, half an hour after the open.
        let now = datetime!(2026-10-26 14:00 UTC);
        let all = series(datetime!(2026-09-01 0:00 UTC), now, M5, us_session);
        for (want, page) in [(55, 5000), (205, 5000), (205, 1000), (1500, 1000)] {
            let (got, why, calls) = run(Known::default(), want, now, pager("equity", M5, page), &all).await;
            assert_eq!(why, None, "{want} bars, {page} a page");
            assert!(got.bars.len() as i64 >= want);
            assert_eq!(newest(&got.bars, want as usize), newest(&all, want as usize));
            assert!(calls <= MAX_REQUESTS, "{calls}");
        }
    }

    #[tokio::test]
    async fn a_small_page_still_ends_at_the_present() {
        let now = datetime!(2026-10-26 14:00 UTC);
        let all = series(now - time::Duration::days(30), now, M5, |_| true);
        let (got, why, calls) = run(Known::default(), 400, now, pager("crypto", M5, 300), &all).await;
        assert_eq!((why, calls), (None, 2));
        assert_eq!(newest(&got.bars, 400), newest(&all, 400));
    }

    #[tokio::test]
    async fn an_old_stored_series_is_never_joined_across_a_hole() {
        let now = datetime!(2026-10-26 14:00 UTC);
        let all = series(now - time::Duration::days(30), now, M5, |_| true);
        let known = Known { bars: all[..500].to_vec(), start: false };
        let (got, _, _) = run(known, 100, now, pager("crypto", M5, 1000), &all).await;
        assert!(got.bars.windows(2).all(|w| (w[1].ts - w[0].ts).whole_seconds() == M5));
        assert_eq!(newest(&got.bars, 100), newest(&all, 100));
    }

    #[tokio::test]
    async fn a_series_a_few_bars_late_costs_one_request() {
        let now = datetime!(2026-10-26 14:00 UTC);
        let all = series(now - time::Duration::days(30), now, M5, us_session);
        // Stored up to Friday's close.
        let known = Known { bars: all[..all.len() - 6].to_vec(), start: false };
        let (got, why, calls) = run(known, 205, now, pager("equity", M5, 1000), &all).await;
        assert_eq!((why, calls), (None, 1));
        assert_eq!(newest(&got.bars, 205), newest(&all, 205));
    }

    #[tokio::test]
    async fn a_new_listing_is_short_with_its_whole_history() {
        let now = datetime!(2026-10-26 14:00 UTC);
        for (asset, page, open) in [("equity", 1000, us_session as fn(_) -> _), ("crypto", 300, (|_| true) as fn(_) -> _)] {
            let all = series(now - time::Duration::hours(70), now, M5, open);
            let (got, why, _) = run(Known::default(), 1500, now, pager(asset, M5, page), &all).await;
            assert!(got.start && why.is_none(), "{asset}: {why:?}");
            assert_eq!(got.bars.len(), all.len());
        }
    }

    #[tokio::test]
    async fn an_older_page_that_fails_is_said_and_the_first_one_is_an_error() {
        let now = datetime!(2026-10-26 14:00 UTC);
        let all = series(now - time::Duration::days(30), now, M5, |_| true);
        let n = RefCell::new(0);
        let (got, why) = gather(Known::default(), 400, now, pager("crypto", M5, 300), |from, to| {
            *n.borrow_mut() += 1;
            let first = *n.borrow() == 1;
            let page: Vec<Bar> = all.iter().filter(|b| b.ts >= from && b.ts < to).cloned().collect();
            async move { if first { Ok(page) } else { anyhow::bail!("429") } }
        })
        .await
        .unwrap();
        assert_eq!((got.bars.len(), got.start, why.as_deref()), (300, false, Some("429")));

        let first = gather(Known::default(), 400, now, pager("crypto", M5, 300), |_, _| async { anyhow::bail!("429") }).await;
        assert!(first.is_err());
    }

    #[test]
    fn the_cache_keeps_closed_bars_and_joins_the_stored_ones() {
        let now = datetime!(2026-10-26 14:02 UTC);
        let all = series(datetime!(2026-10-26 10:00 UTC), now + time::Duration::minutes(3), M5, |_| true);
        let key: Key = (Uuid::new_v4(), "crypto".into(), "X".into(), "5m".into());
        remember(key.clone(), &Known { bars: all.clone(), start: true }, M5, now);
        let c = cached(&key).unwrap();
        assert_eq!(c.bars.len(), all.len() - 1, "the 14:00 bar is forming");

        let m = merge(Known { bars: all[20..].to_vec(), start: false }, Some(c.clone()));
        assert!(m.start && m.bars.len() == all.len());
        // No overlap: the one reaching the present, never both.
        let m = merge(Known { bars: all[..5].to_vec(), start: false }, Some(Known { bars: all[10..].to_vec(), start: false }));
        assert_eq!(m.bars.len(), all.len() - 10);
    }
}
