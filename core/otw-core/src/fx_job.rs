//! Daily FX catch-up job for the Trading Journal.
//!
//! On start it backfills a window of recent history (so existing trades convert), then
//! ticks every few hours to pull each new business day's close up to yesterday.
//! Weekends/holidays have no ECB publication; those are skipped (the breakdown carries
//! forward the prior rate). Each tick also:
//!   - retries **pending** pairs whose currency the API serves (e.g. a trade logged before
//!     the backfill window, or a past fetch failure) — Frankfurter serves any historical
//!     date back to ECB coverage, so most of these resolve without manual entry;
//!   - resolves pending pairs the API will never serve (USDT, USDC, any currency off the
//!     majors list) from a stored histdata series, when a market for them exists;
//!   - retries **incomplete** dates (a partial upstream answer stored fewer than the full
//!     quote set) so a half-covered date doesn't strand its currencies forever.
//! A pair no market can price stays pending for the user to fill in manually; each is
//! attempted at most once per process run to avoid hammering the sources.
//!
//! Idempotent: dates already fully covered are skipped, so re-running is cheap.

use std::collections::HashSet;
use std::time::Duration;

use sqlx::PgPool;
use time::{Date, Month, OffsetDateTime, Weekday};

use crate::fx;
use crate::fx_histdata;
use otw_store::journal_fx;

/// How many days back to backfill on first run (calendar days; weekends are skipped).
const BACKFILL_DAYS: i64 = 120;
/// A date within this many days of today is recent enough to accept the "latest" backup.
const BACKUP_WINDOW_DAYS: i64 = 3;
/// How often to wake and catch up.
pub(crate) const TICK: Duration = Duration::from_secs(6 * 60 * 60);
/// Max pending / incomplete dates retried per tick (politeness to the upstream APIs).
const RETRY_BATCH: i64 = 25;

/// Earliest date the primary source can serve (ECB reference rates start 1999-01-04).
/// Anything older can only be resolved manually.
fn source_floor() -> Date {
    Date::from_calendar_date(1999, Month::January, 4).expect("valid constant date")
}

/// Spawn the FX catch-up loop. Returns immediately; runs until the process exits.
pub fn spawn(pool: PgPool) {
    tokio::spawn(async move {
        // Small initial delay so startup/migrations settle and we don't race the first
        // request burst.
        tokio::time::sleep(Duration::from_secs(5)).await;
        // Dates already attempted this run (pending/incomplete retries) — a date that
        // still failed or stayed partial is not re-fetched until the next process start.
        let mut attempted: HashSet<Date> = HashSet::new();
        // Same idea for the histdata pass, which is keyed per currency: EUR resolving from
        // a series says nothing about whether USDT can.
        let mut derived: HashSet<(Date, String)> = HashSet::new();
        let mut tick = tokio::time::interval(TICK);
        loop {
            tick.tick().await;
            // Paused from the Automator's Jobs tab: skip the pass, keep the loop.
            if !otw_store::jobs::system_enabled(&pool, crate::jobs::FX).await {
                continue;
            }
            crate::jobs::recorded(&pool, crate::jobs::FX, "schedule", async {
                pass(&pool, &mut attempted, &mut derived).await
            })
            .await
            .ok();
        }
    });
}

/// One pass on demand (the Jobs tab's "run now"): nothing attempted yet, so every pending
/// pair and incomplete date is tried again.
pub(crate) async fn run_once(pool: &PgPool) -> anyhow::Result<crate::jobs::Outcome> {
    pass(pool, &mut HashSet::new(), &mut HashSet::new()).await
}

/// Catch up, then retry what is still missing. A step that fails does not stop the next
/// one; the pass reports every failure together.
async fn pass(
    pool: &PgPool,
    attempted: &mut HashSet<Date>,
    derived: &mut HashSet<(Date, String)>,
) -> anyhow::Result<crate::jobs::Outcome> {
    let mut errors = Vec::new();
    if let Err(e) = catch_up(pool).await {
        tracing::error!("fx catch-up failed: {e:#}");
        errors.push(format!("catch-up: {e:#}"));
    }
    if let Err(e) = retry_pending(pool, attempted).await {
        tracing::error!("fx pending retry failed: {e:#}");
        errors.push(format!("pending retry: {e:#}"));
    }
    if let Err(e) = retry_histdata(pool, derived).await {
        tracing::error!("fx histdata resolve failed: {e:#}");
        errors.push(format!("histdata resolve: {e:#}"));
    }
    if let Err(e) = retry_incomplete(pool, attempted).await {
        tracing::error!("fx incomplete retry failed: {e:#}");
        errors.push(format!("incomplete retry: {e:#}"));
    }
    if errors.is_empty() {
        Ok(crate::jobs::Outcome::ok("rates up to date"))
    } else {
        Err(anyhow::anyhow!(errors.join("; ")))
    }
}

fn is_business_day(d: Date) -> bool {
    !matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday)
}

/// The last business day on or before `d` (rates for a weekend date are the prior close).
fn business_day_on_or_before(mut d: Date) -> Date {
    while !is_business_day(d) {
        d = d.previous_day().unwrap_or(d);
    }
    d
}

/// Fetch every uncovered business day from our start bound up to yesterday.
async fn catch_up(pool: &PgPool) -> anyhow::Result<()> {
    let yesterday = journal_fx::yesterday_utc();

    // Start the day after our latest stored rate, or BACKFILL_DAYS back on first run.
    let start = match journal_fx::latest_rate_date(pool).await? {
        Some(latest) => latest.next_day().unwrap_or(latest),
        None => yesterday - time::Duration::days(BACKFILL_DAYS),
    };
    if start > yesterday {
        return Ok(()); // already current
    }

    let today = OffsetDateTime::now_utc().date();
    let mut day = start;
    let mut fetched = 0u32;
    while day <= yesterday {
        if is_business_day(day) && !journal_fx::has_full_coverage(pool, day).await? {
            let recent = (today - day).whole_days() <= BACKUP_WINDOW_DAYS;
            match fx::fetch_rates(day, recent).await {
                Ok(Some(f)) => {
                    journal_fx::upsert_rates(pool, day, &f.rates, f.source).await?;
                    fetched += 1;
                }
                Ok(None) => mark_majors_pending(pool, day, "no source returned rates").await?,
                Err(e) => {
                    mark_majors_pending(pool, day, "fetch error").await?;
                    tracing::warn!("fx fetch error for {day}: {e:#}");
                }
            }
            // Be polite to the upstream APIs during a backfill burst.
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        day = match day.next_day() {
            Some(d) => d,
            None => break,
        };
    }
    if fetched > 0 {
        tracing::info!("fx catch-up stored {fetched} day(s) up to {yesterday}");
    }
    Ok(())
}

/// File a pending task for each major the date is actually missing. A currency already
/// stored for that day is not pending, whatever the fetch just did.
async fn mark_majors_pending(pool: &PgPool, day: Date, reason: &str) -> anyhow::Result<()> {
    for quote in journal_fx::missing_quotes_on(pool, day, &journal_fx::FX_QUOTES).await? {
        journal_fx::mark_pending(pool, day, &quote, reason).await?;
    }
    Ok(())
}

/// Try to resolve pending pairs from the online source. A pending date can be a
/// weekend/holiday (a trade's date), so the fetch targets the last business day on or
/// before it — once a rate exists at-or-before the date, the breakdown's carry-forward
/// read works and the pending task can be cleared.
///
/// Only the majors come through here: the source quotes those and nothing else, and asking
/// it for USDT would burn a request to be told no every tick. Everything else is the
/// histdata pass's business.
async fn retry_pending(pool: &PgPool, attempted: &mut HashSet<Date>) -> anyhow::Result<()> {
    let floor = source_floor();
    let today = OffsetDateTime::now_utc().date();
    let mut resolved = 0u32;
    let mut tried = 0i64;
    for p in journal_fx::list_pending(pool).await? {
        if tried >= RETRY_BATCH {
            break;
        }
        if !journal_fx::FX_QUOTES.contains(&p.quote.as_str()) {
            continue; // not a currency this source knows
        }
        let d = p.pending_date;
        // Resolved since the task was created (by an earlier tick, the histdata pass or a
        // manual entry): a rate stored for the day itself or just before it. Not the
        // carry-forward read: once the table holds one older row that read always answers,
        // and a task for a day two years after it was cleared without a fetch.
        if journal_fx::has_rate_near(pool, &p.quote, d).await? {
            journal_fx::clear_pending(pool, d, &p.quote).await?;
            resolved += 1;
            continue;
        }
        let target = business_day_on_or_before(d);
        if target < floor {
            continue; // before the source's coverage — manual entry only
        }
        if !attempted.insert(target) {
            continue; // already tried this run
        }
        tried += 1;
        let recent = (today - target).whole_days() <= BACKUP_WINDOW_DAYS;
        match fx::fetch_rates(target, recent).await {
            Ok(Some(f)) => {
                journal_fx::upsert_rates(pool, target, &f.rates, f.source).await?;
                // The upsert clears the exact-date task; a weekend/holiday task points at
                // a different date than the business day just stored — clear it too.
                if d != target {
                    journal_fx::clear_pending(pool, d, &p.quote).await?;
                }
                resolved += 1;
            }
            Ok(None) => {} // still uncoverable — falls through to histdata, then manual
            Err(e) => tracing::warn!("fx pending retry failed for {target}: {e:#}"),
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    if resolved > 0 {
        tracing::info!("fx pending retry resolved {resolved} pair(s)");
    }
    Ok(())
}

/// Price whatever the online source could not, off a stored histdata series.
///
/// This is what makes a Binance book converge: USDT is never on the majors list and never
/// will be, but `USDCUSDT` is a real market the user may already have downloaded, and the
/// rate is read off its daily close instead of being asked of an API that does not quote
/// it. A currency with no stored market is left alone and stays pending for manual entry —
/// this pass never invents a number, and it never fetches.
async fn retry_histdata(pool: &PgPool, derived: &mut HashSet<(Date, String)>) -> anyhow::Result<()> {
    let mut resolved = 0u32;
    for p in journal_fx::list_pending(pool).await? {
        let d = p.pending_date;
        // The day's own rate, not the carry-forward read: a fetch that failed above would
        // otherwise see an older row here and drop the task without a rate ever stored.
        if journal_fx::has_rate_near(pool, &p.quote, d).await? {
            journal_fx::clear_pending(pool, d, &p.quote).await?;
            resolved += 1;
            continue;
        }
        if !derived.insert((d, p.quote.clone())) {
            continue; // no market for it last time, and nothing downloads between ticks
        }
        match fx_histdata::resolve(pool, &p.quote, d).await {
            // `resolve` stores the rate, and storing it clears this exact task.
            Ok(Some(r)) => {
                tracing::info!("fx {} on {d} derived from {} (histdata)", p.quote, r.ticker);
                resolved += 1;
            }
            Ok(None) => {} // no market stored for this currency — manual entry only
            Err(e) => tracing::warn!("fx histdata resolve failed for {} on {d}: {e:#}", p.quote),
        }
    }
    if resolved > 0 {
        tracing::info!("fx histdata pass resolved {resolved} pair(s)");
    }
    Ok(())
}

/// Re-fetch dates stored with fewer than the full quote set, merging in what the source
/// can now supply. A date that stays partial keeps working via per-quote carry-forward.
async fn retry_incomplete(pool: &PgPool, attempted: &mut HashSet<Date>) -> anyhow::Result<()> {
    let floor = source_floor();
    let today = OffsetDateTime::now_utc().date();
    for day in journal_fx::incomplete_dates(pool, RETRY_BATCH).await? {
        if day < floor || !is_business_day(day) || !attempted.insert(day) {
            continue;
        }
        let recent = (today - day).whole_days() <= BACKUP_WINDOW_DAYS;
        match fx::fetch_rates(day, recent).await {
            Ok(Some(f)) => {
                journal_fx::upsert_rates(pool, day, &f.rates, f.source).await?;
            }
            Ok(None) => {}
            Err(e) => tracing::warn!("fx incomplete retry failed for {day}: {e:#}"),
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    Ok(())
}
