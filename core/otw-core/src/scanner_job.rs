//! Scanner alerts, evaluated server-side on closed bars.
//!
//! The same shape as the chart alerts (`histviz_alerts`): the loop wakes a few seconds after
//! each minute boundary, and an item is read once a bar of its timeframe has closed since
//! the one it last saw. Then every enabled alert on that item ANDs its signals on the newest
//! closed bar.
//!
//! - **Closed bars only.** A forming candle is not evidence.
//! - **One read per item per bar.** An item scanned by three alerts over three hives is read
//!   once, at the widest window any of them needs ([`eval::read_plan`]).
//! - **A hit is (alert, item, bar).** The unique index dedupes across restarts, passes and
//!   run now; the cooldown silences repeats on one item.
//! - **A bar is seen once judged.** The item's last bar moves after its alerts were judged,
//!   so a pass that stops halfway judges it again. Run now never moves it.
//! - **An alert that cannot run says so.** A refused key, a hive over the cap, a deleted
//!   signal or an item without bars is written to `last_error` and notified once per
//!   distinct error on the alert's channels, then once more when it runs again.
//! - **A board is watched too.** Items in a hive a board view shows are read on the same
//!   schedule without an alert, so the board has values; nothing is judged or notified.
//! - **Scripts queue.** A signal reading a script runs it per item on the bars read, under
//!   the permits the chart alerts share ([`crate::script::watched`]), off the async workers.
//! - **Watching is not downloading.** Bars come from the catalog when it is fresh, else from
//!   a few bounded requests through the connector granted to the scanner; nothing is stored
//!   but the board's cache.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use anyhow::{anyhow, Result};
use futures::StreamExt;
use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use otw_store::backtest as bt_store;
use otw_store::connectors as conn_store;
use otw_store::crypto::SecretCipher;
use otw_store::histdata::Bar;
use otw_store::reminders::FiredNotification;
use otw_store::scanner::{self as store, Alert, Item, ItemCache};

use crate::backtest::custom::CustomIndicatorDef;
use crate::backtest::script::ScriptDef;
use crate::histviz_alerts::{closed_bars, short};
use crate::notif_send;
use crate::recent_bars::{self, Source};
use crate::scanner::eval::{self, Compiled, HitLine, Library, Message, Verdict};
use crate::scanner::Ohlcv;

/// Module id for grants, notifications and the data broker.
pub const MODULE: &str = "scanner";
/// Seconds past each minute boundary the loop wakes: a provider needs a moment to publish.
const SETTLE_SECS: i64 = 4;
const WARMUP: Duration = Duration::from_secs(25);
/// An item is never read twice within this, whatever the wake-ups.
const MIN_GAP: i64 = 55;
/// An item without a bar yet, failing, or waiting on a late bar is retried after its bar
/// length, bounded: a weekend of daily bars costs one read a quarter hour, not one a minute.
const MIN_RETRY: i64 = 60;
const MAX_RETRY: i64 = 900;
/// Hits older than this are dropped by the nightly prune.
const HIT_DAYS: i64 = 90;
/// Run now reads this many items at once, and gives up on the rest after the deadline.
const RUN_CONCURRENCY: usize = 6;
const RUN_DEADLINE: Duration = Duration::from_secs(45);

#[derive(Clone)]
pub struct ScanCx {
    pub cipher: SecretCipher,
    pub http: Client,
}

pub fn spawn(pool: PgPool, cx: ScanCx) {
    tokio::spawn(async move {
        tokio::time::sleep(WARMUP).await;
        loop {
            tokio::time::sleep(until_next_wake(OffsetDateTime::now_utc())).await;
            if let Err(e) = pass(&pool, &cx).await {
                tracing::error!("scanner: pass failed: {e:#}");
            }
        }
    });
}

fn until_next_wake(now: OffsetDateTime) -> Duration {
    let ms = (now.unix_timestamp_nanos() / 1_000_000) as i64;
    let this = ms.div_euclid(60_000) * 60_000 + SETTLE_SECS * 1000;
    let at = if this > ms { this } else { this + 60_000 };
    Duration::from_millis((at - ms) as u64)
}

/// One sweep over every enabled alert and every item a board shows.
async fn pass(pool: &PgPool, cx: &ScanCx) -> Result<()> {
    let now = OffsetDateTime::now_utc();
    if now.hour() == 3 && now.minute() == 0 {
        let gone = store::prune_hits(pool, HIT_DAYS).await?;
        if gone > 0 {
            tracing::info!("scanner: pruned {gone} hits older than {HIT_DAYS} days");
        }
    }
    let alerts = store::enabled_alerts(pool).await?;
    let watched = store::board_items(pool).await?;
    if alerts.is_empty() && watched.is_empty() {
        return Ok(());
    }
    let cap = store::hive_cap(pool).await?;
    let signals = compile_all(pool, alerts.iter().flat_map(|a| a.signal_ids.iter().copied())).await?;
    let mut targets = HashMap::new();
    for a in &alerts {
        targets.insert(a.id, target_items(pool, a, cap).await?);
    }
    let mut io = DbIo { pool, cx };
    let report = run(&mut io, PassInput { now, alerts: &alerts, targets, signals: &signals, watched }).await?;
    if report.reads > 0 || report.hits > 0 {
        tracing::debug!("scanner: {} reads, {} hits", report.reads, report.hits);
    }
    Ok(())
}

/// An alert's items, or why it has none to scan.
pub(crate) async fn target_items(pool: &PgPool, a: &Alert, cap: i64) -> Result<Result<Vec<Item>, String>> {
    Ok(match a.target_kind.as_str() {
        "item" => match store::get_item(pool, a.target_id).await? {
            Some(i) => Ok(vec![i]),
            None => Err("The item this alert scans was deleted.".to_string()),
        },
        _ => match store::get_hive(pool, a.target_id).await? {
            None => Err("The hive this alert scans was deleted.".to_string()),
            Some(h) => {
                if let Some(why) = store::cap_refusal(h.item_ids.len() as i64, cap) {
                    Err(format!("{}: {why}", h.name))
                } else if h.item_ids.is_empty() {
                    Err(format!("The hive {} holds no items: add some in the Items tab.", h.name))
                } else {
                    Ok(store::items_by_ids(pool, &h.item_ids).await?)
                }
            }
        },
    })
}

/// Load the signals by id and resolve them against the library. A signal that cannot be
/// judged is kept as its reason, so the alerts that use it can say so.
pub(crate) async fn compile_all(
    pool: &PgPool,
    ids: impl IntoIterator<Item = Uuid>,
) -> Result<HashMap<Uuid, Result<Compiled, String>>> {
    let mut wanted: Vec<Uuid> = ids.into_iter().collect();
    wanted.sort();
    wanted.dedup();
    let rows = store::signals_by_ids(pool, &wanted).await?;
    let specs: Vec<(Uuid, String, Result<eval::Spec, String>)> =
        rows.iter().map(|r| (r.id, r.name.clone(), eval::parse(&r.builder, &r.config))).collect();
    let lib = library_for(pool, specs.iter().filter_map(|(_, _, s)| s.as_ref().ok())).await?;
    let mut out = HashMap::new();
    for (id, name, spec) in specs {
        out.insert(id, spec.and_then(|s| Compiled::new(id, &name, s, &lib)));
    }
    Ok(out)
}

/// The library rows and sessions these specs read.
pub(crate) async fn library_for<'a>(pool: &PgPool, specs: impl Iterator<Item = &'a eval::Spec>) -> Result<Library> {
    let mut lib = Library::default();
    let mut need_sessions = false;
    for s in specs {
        need_sessions |= !s.session_ids().is_empty();
        for id in s.custom_ids() {
            if lib.dag.contains_key(&id) || lib.scripts.contains_key(&id) {
                continue;
            }
            let Ok(uuid) = Uuid::parse_str(&id) else { continue };
            let Some(row) = bt_store::get_indicator(pool, uuid).await? else { continue };
            if row.kind == "script" {
                // A scanner signal runs a script with its default inputs.
                let def = ScriptDef { name: row.name, source: row.source.unwrap_or_default(), inputs: BTreeMap::new() };
                lib.scripts.insert(id, def);
                continue;
            }
            let Some(def) = row.definition else { continue };
            if let Ok(mut def) = serde_json::from_value::<CustomIndicatorDef>(def) {
                if def.validate().is_none() {
                    // An indicator whose series is gone stays out, like a deleted one: its
                    // signal says so, and the other signals of the pass still run.
                    match crate::fundamentals::custom::bind_def(pool, &mut def).await {
                        Ok(()) => {
                            lib.dag.insert(id, def);
                        }
                        Err(e) => tracing::warn!("scanner: indicator {id}: {e:#}"),
                    }
                }
            }
        }
    }
    if need_sessions {
        lib.sessions = otw_store::market_sessions::list(pool).await?;
    }
    Ok(lib)
}

// ── The pass, over an IO the tests can script ────────────────────────────────

/// Everything the pass touches outside itself.
pub(crate) trait ScanIo {
    async fn read(&mut self, item: &Item, want: usize, now: OffsetDateTime) -> Result<Vec<Bar>, String>;
    async fn save_cache(&mut self, item: Uuid, c: &ItemCache) -> Result<()>;
    async fn item_checked(&mut self, item: Uuid) -> Result<()>;
    async fn item_error(&mut self, item: Uuid, msg: &str) -> Result<()>;
    async fn merge_state(&mut self, item: Uuid, state: &Value) -> Result<()>;
    async fn last_hit_bar(&mut self, alert: Uuid, item: Uuid) -> Result<Option<OffsetDateTime>>;
    async fn record_hit(&mut self, alert: Uuid, item: Uuid, bar_ts: OffsetDateTime, values: &Value) -> Result<Option<Uuid>>;
    async fn notify(&mut self, alert: &Alert, m: &Message) -> Result<()>;
    async fn hits_notified(&mut self, ids: &[Uuid]) -> Result<()>;
    async fn alert_ran(&mut self, alert: Uuid, error: &str) -> Result<()>;
    /// The instrument facts a script reads for this item.
    async fn syminfo(&mut self, item: &Item) -> Result<otw_script::input::SymInfo>;
}

pub(crate) struct PassInput<'a> {
    pub now: OffsetDateTime,
    pub alerts: &'a [Alert],
    pub targets: HashMap<Uuid, Result<Vec<Item>, String>>,
    pub signals: &'a HashMap<Uuid, Result<Compiled, String>>,
    /// Items a board shows: read for the cache whether or not an alert scans them.
    pub watched: Vec<Item>,
}

/// Bars a board item is read at: its sparkline plus the margin.
const BOARD_BARS: usize = eval::SPARK_BARS + eval::EXTRA_BARS;

#[derive(Debug, Default)]
pub(crate) struct PassReport {
    pub reads: usize,
    pub hits: usize,
}

/// The signals of an alert, or why one of them cannot be judged.
pub(crate) fn alert_signals<'a>(
    a: &Alert,
    signals: &'a HashMap<Uuid, Result<Compiled, String>>,
) -> Result<Vec<&'a Compiled>, String> {
    a.signal_ids
        .iter()
        .map(|id| match signals.get(id) {
            Some(Ok(c)) => Ok(c),
            Some(Err(why)) => Err(why.clone()),
            None => Err("A signal of this alert was deleted: pick another one.".to_string()),
        })
        .collect()
}

pub(crate) async fn run<I: ScanIo>(io: &mut I, input: PassInput<'_>) -> Result<PassReport> {
    let now = input.now;
    let mut report = PassReport::default();

    // What each alert scans, and with what; an alert that cannot start keeps its reason.
    let mut ready: Vec<(&Alert, Vec<&Compiled>, &Vec<Item>)> = Vec::new();
    let mut fatal: Vec<(&Alert, String)> = Vec::new();
    for a in input.alerts {
        let target = input.targets.get(&a.id);
        match (target, alert_signals(a, input.signals)) {
            (Some(Ok(items)), Ok(sigs)) => ready.push((a, sigs, items)),
            (Some(Err(why)), _) => fatal.push((a, why.clone())),
            (_, Err(why)) => fatal.push((a, why)),
            (None, _) => fatal.push((a, "This alert has no target.".to_string())),
        }
    }

    // One read per item, at the widest window its alerts or the board need.
    let mut items: BTreeMap<Uuid, &Item> = BTreeMap::new();
    let mut wants = Vec::new();
    for it in &input.watched {
        items.insert(it.id, it);
        wants.push((it.id, BOARD_BARS));
    }
    for (_, sigs, list) in &ready {
        for it in list.iter() {
            items.insert(it.id, it);
            if let Ok(tf) = crate::histdata::timeframe_secs(&it.timeframe) {
                wants.push((it.id, eval::bars_wanted(sigs, tf)));
            }
        }
    }
    let plan = eval::read_plan(wants);
    let mut fresh: HashMap<Uuid, Ohlcv> = HashMap::new();
    let mut failed: HashMap<Uuid, String> = HashMap::new();
    let mut caches: BTreeMap<Uuid, ItemCache> = BTreeMap::new();
    for (id, it) in &items {
        let Ok(tf) = crate::histdata::timeframe_secs(&it.timeframe) else {
            failed.insert(*id, format!("unknown timeframe {}", it.timeframe));
            continue;
        };
        let Some(&want) = plan.get(id) else { continue };
        if !item_due(it, tf, now) {
            continue;
        }
        report.reads += 1;
        match io.read(it, want, now).await {
            Err(e) => {
                io.item_error(*id, &e).await?;
                failed.insert(*id, e);
            }
            Ok(bars) => {
                let mut closed = closed_bars(&bars, tf, now);
                if closed.is_empty() {
                    let why = format!(
                        "no closed {} bar came back for {}: check the symbol, or the connector's history",
                        it.timeframe, it.ticker
                    );
                    io.item_error(*id, &why).await?;
                    failed.insert(*id, why);
                    continue;
                }
                if closed.len() > want {
                    closed.drain(..closed.len() - want);
                }
                let newest = closed.last().map(|b| b.ts);
                if newest > it.last_bar_ts {
                    let s = Ohlcv::of(&closed);
                    caches.insert(*id, eval::cache_of(&s, tf));
                    fresh.insert(*id, s);
                } else {
                    io.item_checked(*id).await?;
                }
            }
        }
    }

    // Judge each alert on the items that brought a new closed bar.
    let mut states: HashMap<Uuid, Map<String, Value>> = HashMap::new();
    for (a, sigs, list) in &ready {
        let mut errs: Vec<String> = Vec::new();
        let mut lines: Vec<HitLine> = Vec::new();
        let mut ids: Vec<Uuid> = Vec::new();
        let mut touched = false;
        for it in list.iter() {
            if let Some(e) = failed.get(&it.id) {
                touched = true;
                add_error(&mut errs, it, e);
                continue;
            }
            let Some(s) = fresh.get(&it.id) else { continue };
            touched = true;
            let Ok(tf) = crate::histdata::timeframe_secs(&it.timeframe) else { continue };
            let v = match judged(sigs, s, it, tf, io.syminfo(it)).await {
                Ok(Some(v)) => v,
                Ok(None) => continue,
                Err(e) => {
                    // This item alone: its bar stays unseen and is retried, the rest goes on.
                    let why = short(&format!("{e:#}"));
                    io.item_error(it.id, &why).await?;
                    caches.remove(&it.id);
                    add_error(&mut errs, it, &why);
                    continue;
                }
            };
            let st = states.entry(it.id).or_default();
            for (sid, held) in &v.states {
                st.insert(sid.to_string(), json!(held));
            }
            if !v.held {
                continue;
            }
            if let Claim::New(hid) = claim(io, a, it, v.bar_ts, &v.values).await? {
                ids.push(hid);
                lines.push(hit_line(it, v.bar_ts, &v.values));
            }
        }
        if !touched {
            continue;
        }
        report.hits += ids.len();
        announce(io, a, &ids, &lines).await?;
        settle(io, a, &joined(&errs)).await?;
    }
    // Only now are these bars seen: a pass that stopped above judges them again.
    for (id, c) in &caches {
        io.save_cache(*id, c).await?;
    }
    for (a, why) in fatal {
        settle(io, a, &why).await?;
    }
    for (id, st) in states {
        io.merge_state(id, &Value::Object(st)).await?;
    }
    Ok(report)
}

/// AND the signals on an item's newest closed bar. Signals running a script are judged under
/// a watcher permit, on a history built for the item; `syminfo` is awaited only then.
pub(crate) async fn judged(
    sigs: &[&Compiled],
    s: &Ohlcv,
    it: &Item,
    tf: i64,
    syminfo: impl std::future::Future<Output = Result<otw_script::input::SymInfo>>,
) -> Result<Option<Verdict>> {
    if !eval::reads_script(sigs) {
        return Ok(eval::verdict(sigs, s, tf, None));
    }
    let h = eval::script_history(syminfo.await?, &it.timeframe);
    Ok(crate::script::watched(|| eval::verdict(sigs, s, tf, Some(&h))).await)
}

/// The instrument facts a script reads for an item: the resolved or stored metadata.
pub(crate) async fn syminfo(pool: &PgPool, it: &Item) -> Result<otw_script::input::SymInfo> {
    let meta = crate::instrument_meta_api::resolved_or_stored(pool, &it.provider, &it.asset_type, &it.ticker).await?;
    Ok(crate::script::syminfo_for(&it.provider, &it.asset_type, &it.ticker, meta.as_ref()))
}

/// What became of a bar where every signal held.
enum Claim {
    New(Uuid),
    /// This alert already has a hit on this item's bar.
    Recorded,
    Cooldown,
}

/// Record a hit unless it is already there or the cooldown silences it. The insert decides,
/// so a run-now and a pass landing together make one hit.
async fn claim<I: ScanIo>(io: &mut I, a: &Alert, it: &Item, bar_ts: OffsetDateTime, values: &Value) -> Result<Claim> {
    let last = io.last_hit_bar(a.id, it.id).await?;
    if last == Some(bar_ts) {
        return Ok(Claim::Recorded);
    }
    if !eval::cooldown_allows(last, bar_ts, a.cooldown_secs) {
        return Ok(Claim::Cooldown);
    }
    Ok(io.record_hit(a.id, it.id, bar_ts, values).await?.map_or(Claim::Recorded, Claim::New))
}

fn hit_line(it: &Item, bar_ts: OffsetDateTime, values: &Value) -> HitLine {
    HitLine {
        provider: it.provider.clone(),
        asset_type: it.asset_type.clone(),
        ticker: it.ticker.clone(),
        timeframe: it.timeframe.clone(),
        connector_id: it.connector_id,
        bar_ts,
        values: values.clone(),
    }
}

/// Notify the new hits of one run.
async fn announce<I: ScanIo>(io: &mut I, a: &Alert, ids: &[Uuid], lines: &[HitLine]) -> Result<()> {
    for m in eval::compose(a.id, &a.name, &a.notify, lines) {
        io.notify(a, &m).await?;
    }
    if !ids.is_empty() {
        io.hits_notified(ids).await?;
    }
    Ok(())
}

/// Record how the run ended, and tell the user when that is news.
async fn settle<I: ScanIo>(io: &mut I, a: &Alert, error: &str) -> Result<()> {
    let notice = eval::transition(&a.last_error, error);
    if let Some(m) = eval::notice_message(a.id, &a.name, &notice) {
        io.notify(a, &m).await?;
    }
    io.alert_ran(a.id, error).await
}

/// A line that ends like a sentence, so several read as several.
fn sentence(s: &str) -> String {
    let s = s.trim();
    if s.ends_with(['.', '!', '?']) { s.to_string() } else { format!("{s}.") }
}

/// Add an item's error to a run's, once.
fn add_error(errs: &mut Vec<String>, it: &Item, e: &str) {
    let line = sentence(&format!("{}: {e}", it.ticker));
    if !errs.contains(&line) {
        errs.push(line);
    }
}

/// The item errors of one run as one line the alert list can show.
fn joined(errs: &[String]) -> String {
    if errs.is_empty() {
        return String::new();
    }
    let mut s = errs.iter().take(3).cloned().collect::<Vec<_>>().join(" ");
    if errs.len() > 3 {
        s.push_str(&format!(" And {} more items failed.", errs.len() - 3));
    }
    s
}

/// Whether this item has a bar worth reading now. Once it has a bar, it is due when the
/// next one has closed, and then every retry interval until the provider has it. Before
/// its first bar, or after a failure, it waits its bar length, bounded.
pub(crate) fn item_due(it: &Item, tf: i64, now: OffsetDateTime) -> bool {
    let Some(checked) = it.checked_at else { return true };
    let since = (now - checked).whole_seconds();
    if since < MIN_GAP {
        return false;
    }
    let retry = tf.clamp(MIN_RETRY, MAX_RETRY);
    let waited = since + (60 - MIN_GAP) >= retry;
    match it.last_bar_ts {
        Some(judged) if it.last_error.is_empty() => {
            let expected = judged + time::Duration::seconds(2 * tf);
            now >= expected && (checked < expected || waited)
        }
        _ => waited,
    }
}

// ── The database and the providers ───────────────────────────────────────────

struct DbIo<'a> {
    pool: &'a PgPool,
    cx: &'a ScanCx,
}

impl ScanIo for DbIo<'_> {
    async fn read(&mut self, item: &Item, want: usize, now: OffsetDateTime) -> Result<Vec<Bar>, String> {
        load_bars(self.pool, self.cx, item, want, now).await.map_err(|e| short(&format!("{e:#}")))
    }
    async fn save_cache(&mut self, item: Uuid, c: &ItemCache) -> Result<()> {
        store::save_item_cache(self.pool, item, c).await
    }
    async fn item_checked(&mut self, item: Uuid) -> Result<()> {
        store::mark_item_checked(self.pool, item).await
    }
    async fn item_error(&mut self, item: Uuid, msg: &str) -> Result<()> {
        store::mark_item_error(self.pool, item, msg).await
    }
    async fn merge_state(&mut self, item: Uuid, state: &Value) -> Result<()> {
        store::merge_signal_state(self.pool, item, state).await
    }
    async fn last_hit_bar(&mut self, alert: Uuid, item: Uuid) -> Result<Option<OffsetDateTime>> {
        store::last_hit_bar(self.pool, alert, item).await
    }
    async fn record_hit(&mut self, alert: Uuid, item: Uuid, bar_ts: OffsetDateTime, values: &Value) -> Result<Option<Uuid>> {
        store::insert_hit(self.pool, alert, item, bar_ts, values).await
    }
    async fn notify(&mut self, alert: &Alert, m: &Message) -> Result<()> {
        notify(self.pool, self.cx, alert, m).await
    }
    async fn hits_notified(&mut self, ids: &[Uuid]) -> Result<()> {
        store::mark_hits_notified(self.pool, ids).await
    }
    async fn alert_ran(&mut self, alert: Uuid, error: &str) -> Result<()> {
        store::mark_alert_run(self.pool, alert, error).await
    }
    async fn syminfo(&mut self, item: &Item) -> Result<otw_script::input::SymInfo> {
        syminfo(self.pool, item).await
    }
}

/// The in-app notification, linked to the alert, pushed to the alert's channels.
async fn notify(pool: &PgPool, cx: &ScanCx, a: &Alert, m: &Message) -> Result<()> {
    sqlx::query(
        "INSERT INTO notifications (id, name, kind, linked_id, details, url, link_label) \
         VALUES ($1,$2,'scanner',$3,$4,$5,$6)",
    )
    .bind(Uuid::new_v4())
    .bind(&m.title)
    .bind(a.id)
    .bind(&m.details)
    .bind(&m.url)
    .bind(&m.link_label)
    .execute(pool)
    .await?;
    let channels: Vec<Uuid> = a
        .channels
        .as_array()
        .map(|v| v.iter().filter_map(|x| x.as_str()).filter_map(|s| Uuid::parse_str(s).ok()).collect())
        .unwrap_or_default();
    let notif = FiredNotification { name: m.title.clone(), details: m.details.clone(), url: m.url.clone() };
    // Empty = every channel the scanner is granted, the broker's convention.
    notif_send::dispatch(pool, &cx.cipher, &cx.http, &notif, MODULE, if channels.is_empty() { None } else { Some(&channels) })
        .await;
    Ok(())
}

/// The connector an item reads through: its own when the scanner may use it, else the
/// oldest one granted to the scanner for that provider.
pub(crate) async fn resolve_connector(pool: &PgPool, it: &Item) -> Result<Uuid> {
    if let Some(id) = it.connector_id {
        if let Some(c) = conn_store::get(pool, id).await? {
            if c.allows(MODULE) {
                return Ok(c.id);
            }
            return Err(anyhow!(
                "the connector {} reads through ({}) is not granted to the Scanner: grant it in the data broker",
                it.ticker,
                c.name
            ));
        }
    }
    conn_store::default_for_module(pool, &it.provider, MODULE)
        .await?
        .map(|c| c.id)
        .ok_or_else(|| {
            anyhow!(
                "no {} connector is granted to the Scanner, so {} cannot be read: grant one in the data broker",
                it.provider,
                it.ticker
            )
        })
}

/// The newest `want` bars of an item ([`crate::recent_bars`]): the catalog when it reaches the
/// present, else the provider through the item's connector. Nothing is stored.
pub(crate) async fn load_bars(pool: &PgPool, cx: &ScanCx, it: &Item, want: usize, now: OffsetDateTime) -> Result<Vec<Bar>> {
    let src = Source { provider: &it.provider, asset_type: &it.asset_type, ticker: &it.ticker, timeframe: &it.timeframe };
    let recent = recent_bars::load(pool, &cx.cipher, &cx.http, &src, want as i64, now, || resolve_connector(pool, it)).await?;
    Ok(recent.bars)
}

// ── Run now ──────────────────────────────────────────────────────────────────

/// One item of a run-now.
#[derive(Debug, Serialize)]
pub struct RunRow {
    pub item_id: Uuid,
    pub ticker: String,
    pub timeframe: String,
    pub held: bool,
    /// What a held bar became: `new` (recorded and notified), `recorded` (already was),
    /// `cooldown` (silenced). Empty when the signals did not hold.
    pub outcome: &'static str,
    /// Each signal's state on the newest closed bar, by id.
    pub states: BTreeMap<String, bool>,
    pub values: Value,
    #[serde(with = "time::serde::rfc3339::option")]
    pub bar_ts: Option<OffsetDateTime>,
    pub error: String,
    /// Not read before the deadline: said on the row, not an error of the alert.
    #[serde(skip)]
    late: bool,
}

impl RunRow {
    fn of(it: &Item) -> RunRow {
        RunRow {
            item_id: it.id,
            ticker: it.ticker.clone(),
            timeframe: it.timeframe.clone(),
            held: false,
            outcome: "",
            states: BTreeMap::new(),
            values: json!({}),
            bar_ts: None,
            error: String::new(),
            late: false,
        }
    }
}

/// Scan one alert's items now, like the job does: hits are recorded and notified.
///
/// The items themselves are left untouched: their last bar is what the scheduled pass goes
/// by, and it is shared by every alert on the item, so moving it here would hide the bar from
/// the others. The pass judges the bar again and finds the hit already recorded.
pub(crate) async fn run_now(
    pool: &PgPool,
    cx: &ScanCx,
    a: &Alert,
    items: Vec<Item>,
    signals: &HashMap<Uuid, Result<Compiled, String>>,
) -> Result<Vec<RunRow>> {
    let sigs = alert_signals(a, signals).map_err(|e| anyhow!(e))?;
    let mut rows = look(pool, cx, &items, &sigs).await;
    fire(&mut DbIo { pool, cx }, a, &items, &mut rows).await?;
    Ok(rows)
}

/// Judge every item, one row each in the items' order, writing nothing. Bounded: a few reads
/// at once, and what has not answered by the deadline is reported as such.
async fn look(pool: &PgPool, cx: &ScanCx, items: &[Item], sigs: &[&Compiled]) -> Vec<RunRow> {
    let now = OffsetDateTime::now_utc();
    let mut rows: HashMap<Uuid, RunRow> = HashMap::new();
    let jobs = items.to_vec().into_iter().map(|it| async move {
        let row = look_one(pool, cx, &it, sigs, now).await;
        (it.id, row)
    });
    let mut stream = futures::stream::iter(jobs).buffer_unordered(RUN_CONCURRENCY);
    let deadline = tokio::time::Instant::now() + RUN_DEADLINE;
    while let Ok(Some((id, row))) = tokio::time::timeout_at(deadline, stream.next()).await {
        rows.insert(id, row);
    }
    drop(stream);
    items
        .iter()
        .map(|it| {
            rows.remove(&it.id).unwrap_or_else(|| RunRow {
                error: "not read before the time limit: run it again, or scan a smaller hive".into(),
                late: true,
                ..RunRow::of(it)
            })
        })
        .collect()
}

async fn look_one(pool: &PgPool, cx: &ScanCx, it: &Item, sigs: &[&Compiled], now: OffsetDateTime) -> RunRow {
    let mut row = RunRow::of(it);
    let tf = match crate::histdata::timeframe_secs(&it.timeframe) {
        Ok(tf) => tf,
        Err(e) => {
            row.error = e.to_string();
            return row;
        }
    };
    let want = eval::bars_wanted(sigs, tf);
    let bars = match load_bars(pool, cx, it, want, now).await {
        Ok(b) => b,
        Err(e) => {
            row.error = short(&format!("{e:#}"));
            return row;
        }
    };
    let mut closed = closed_bars(&bars, tf, now);
    if closed.len() > want {
        closed.drain(..closed.len() - want);
    }
    let s = Ohlcv::of(&closed);
    let v = match judged(sigs, &s, it, tf, syminfo(pool, it)).await {
        Ok(Some(v)) => v,
        Ok(None) => {
            row.error = format!("no closed {} bar came back for {}", it.timeframe, it.ticker);
            return row;
        }
        Err(e) => {
            row.error = short(&format!("{e:#}"));
            return row;
        }
    };
    row.states = v.states.iter().map(|(id, held)| (id.to_string(), *held)).collect();
    row.held = v.held;
    row.values = v.values;
    row.bar_ts = Some(v.bar_ts);
    row
}

/// Record and notify what a run-now found, and how the run ended. `rows` follows `items`.
async fn fire<I: ScanIo>(io: &mut I, a: &Alert, items: &[Item], rows: &mut [RunRow]) -> Result<()> {
    let mut errs: Vec<String> = Vec::new();
    let mut ids: Vec<Uuid> = Vec::new();
    let mut lines: Vec<HitLine> = Vec::new();
    for (it, row) in items.iter().zip(rows) {
        if !row.error.is_empty() && !row.late {
            add_error(&mut errs, it, &row.error);
        }
        let (true, Some(bar_ts)) = (row.held, row.bar_ts) else { continue };
        row.outcome = match claim(io, a, it, bar_ts, &row.values).await? {
            Claim::New(id) => {
                ids.push(id);
                lines.push(hit_line(it, bar_ts, &row.values));
                "new"
            }
            Claim::Recorded => "recorded",
            Claim::Cooldown => "cooldown",
        };
    }
    announce(io, a, &ids, &lines).await?;
    settle(io, a, &joined(&errs)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::eval::{parse, Library};
    use std::collections::HashSet;
    use time::macros::datetime;

    /// Over a scratch database (`OTW_TEST_DATABASE_URL`, skipped without it): a signal reads a
    /// series indicator with its points; one whose series is gone stays out of the library.
    #[tokio::test]
    async fn a_series_indicator_is_bound_for_the_pass() {
        use crate::backtest::custom::Node;
        use otw_store::fundamentals::{self as fund, Observation, SeriesMeta};
        let Some(state) = crate::brokers::mock_tests::scratch_state().await else { return };
        let pool = &state.pool;
        let meta = SeriesMeta {
            provider: "test".into(),
            code: Uuid::new_v4().to_string(),
            title: "Rate".into(),
            category: "other".into(),
            country: String::new(),
            unit: String::new(),
            frequency: "D".into(),
            seasonal_adj: false,
            notes: String::new(),
        };
        let series = fund::ensure_series(pool, &meta).await.unwrap();
        let row = Observation { period_start: time::macros::date!(2024 - 01 - 01), released_at: None, value: 1.5 };
        fund::upsert_observations(pool, series, &[row]).await.unwrap();
        let def = serde_json::json!({ "nodes": [{ "op": "series", "series": series.to_string() }], "output": 0 });
        let (name, gone_name) = (format!("rate {series}"), format!("gone {series}"));
        let write = bt_store::IndicatorWrite { name: &name, description: "", kind: "dag", definition: Some(&def), source: None, meta: None };
        let good = bt_store::create_indicator(pool, &write).await.unwrap();
        let gone = serde_json::json!({ "nodes": [{ "op": "series", "series": Uuid::new_v4().to_string() }], "output": 0 });
        let bad = bt_store::create_indicator(pool, &bt_store::IndicatorWrite { name: &gone_name, definition: Some(&gone), ..write }).await.unwrap();

        let spec = |id: Uuid| parse("signal", &serde_json::json!({ "conditions": [{ "left": { "kind": "custom_indicator", "id": id.to_string() }, "op": "rising" }] })).unwrap();
        let specs = [spec(good), spec(bad)];
        let lib = library_for(pool, specs.iter()).await.unwrap();
        let bound = lib.dag.get(&good.to_string()).expect("the indicator is in the library");
        assert!(matches!(&bound.nodes[0], Node::Series { points: Some(p), .. } if p.len() == 1));
        assert!(!lib.dag.contains_key(&bad.to_string()), "its signal reports the indicator as gone");

        bt_store::delete_indicator(pool, good).await.unwrap();
        bt_store::delete_indicator(pool, bad).await.unwrap();
        fund::delete_series(pool, series).await.unwrap();
    }

    fn item(n: u128, ticker: &str) -> Item {
        Item {
            id: Uuid::from_u128(n),
            provider: "binance".into(),
            asset_type: "crypto".into(),
            ticker: ticker.into(),
            timeframe: "1h".into(),
            connector_id: None,
            label: String::new(),
            color: String::new(),
            last_close: None,
            last_open: None,
            last_volume: None,
            avg_volume: None,
            prev_close: None,
            day_open: None,
            last_bar_ts: None,
            spark: json!([]),
            signal_state: json!({}),
            checked_at: None,
            last_error: String::new(),
            updated_at: None,
            created_at: OffsetDateTime::UNIX_EPOCH,
            hive_ids: vec![],
        }
    }

    fn alert(n: u128, signals: Vec<Uuid>, notify: &str) -> Alert {
        Alert {
            id: Uuid::from_u128(1000 + n),
            name: format!("A{n}"),
            enabled: true,
            target_kind: "hive".into(),
            target_id: Uuid::from_u128(500),
            signal_ids: signals,
            notify: notify.into(),
            channels: json!([]),
            cooldown_secs: 0,
            last_run_at: None,
            last_error: String::new(),
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    fn bar(ts: OffsetDateTime, o: f64, h: f64, l: f64, c: f64) -> Bar {
        Bar { ts, open: o, high: h, low: l, close: c, volume: 100.0, adj_open: None, adj_high: None, adj_low: None, adj_close: None }
    }

    /// An in-memory database and provider: scripted bars per ticker, a refusal per ticker,
    /// and a unique set standing for the hits index.
    #[derive(Default)]
    struct Fake {
        bars: HashMap<String, Vec<Bar>>,
        refuse: HashMap<String, String>,
        reads: Vec<String>,
        hits: HashSet<(Uuid, Uuid, i64)>,
        notes: Vec<Message>,
        errors: HashMap<Uuid, String>,
        caches: HashMap<Uuid, ItemCache>,
        /// The database refuses hits, as if the pass was cut there.
        cut: bool,
        /// Instrument facts that cannot be read, by ticker.
        no_syminfo: HashSet<String>,
    }

    impl ScanIo for Fake {
        async fn read(&mut self, item: &Item, _want: usize, _now: OffsetDateTime) -> Result<Vec<Bar>, String> {
            self.reads.push(item.ticker.clone());
            if let Some(e) = self.refuse.get(&item.ticker) {
                return Err(e.clone());
            }
            Ok(self.bars.get(&item.ticker).cloned().unwrap_or_default())
        }
        async fn save_cache(&mut self, item: Uuid, c: &ItemCache) -> Result<()> {
            self.caches.insert(item, c.clone());
            Ok(())
        }
        async fn item_checked(&mut self, _item: Uuid) -> Result<()> {
            Ok(())
        }
        async fn item_error(&mut self, _item: Uuid, _msg: &str) -> Result<()> {
            Ok(())
        }
        async fn merge_state(&mut self, _item: Uuid, _state: &Value) -> Result<()> {
            Ok(())
        }
        async fn last_hit_bar(&mut self, alert: Uuid, item: Uuid) -> Result<Option<OffsetDateTime>> {
            let last = self.hits.iter().filter(|h| h.0 == alert && h.1 == item).map(|h| h.2).max();
            Ok(last.map(|t| OffsetDateTime::from_unix_timestamp(t).unwrap()))
        }
        async fn record_hit(&mut self, alert: Uuid, item: Uuid, bar_ts: OffsetDateTime, _values: &Value) -> Result<Option<Uuid>> {
            if self.cut {
                return Err(anyhow!("connection closed"));
            }
            Ok(self.hits.insert((alert, item, bar_ts.unix_timestamp())).then(Uuid::new_v4))
        }
        async fn notify(&mut self, _alert: &Alert, m: &Message) -> Result<()> {
            self.notes.push(m.clone());
            Ok(())
        }
        async fn hits_notified(&mut self, _ids: &[Uuid]) -> Result<()> {
            Ok(())
        }
        async fn alert_ran(&mut self, alert: Uuid, error: &str) -> Result<()> {
            self.errors.insert(alert, error.to_string());
            Ok(())
        }
        async fn syminfo(&mut self, item: &Item) -> Result<otw_script::input::SymInfo> {
            if self.no_syminfo.contains(&item.ticker) {
                return Err(anyhow!("no metadata"));
            }
            Ok(crate::script::syminfo_for(&item.provider, &item.asset_type, &item.ticker, None))
        }
    }

    fn compiled(id: u128, builder: &str, config: Value) -> (Uuid, Result<Compiled, String>) {
        let uid = Uuid::from_u128(id);
        let spec = parse(builder, &config).unwrap();
        (uid, Compiled::new(uid, builder, spec, &Library::default()))
    }

    /// Five items in one hive, hourly bars to 10:00. Items 1 and 3 end on a bullish
    /// engulfing bar that also closed higher; the others drift.
    fn scripted() -> (Fake, Vec<Item>) {
        let mut f = Fake::default();
        let mut items = Vec::new();
        for (n, t) in ["AAA", "BBB", "CCC", "DDD", "EEE"].iter().enumerate() {
            let it = item(n as u128 + 1, t);
            let t0 = datetime!(2026-09-07 06:00 UTC);
            let mut bs: Vec<Bar> = (0..4)
                .map(|k| bar(t0 + time::Duration::hours(k), 100.0, 100.6, 99.4, 100.2))
                .collect();
            if n % 2 == 0 && n < 4 {
                bs.push(bar(t0 + time::Duration::hours(4), 100.5, 100.6, 99.6, 99.8));
                bs.push(bar(t0 + time::Duration::hours(5), 99.7, 101.2, 99.6, 101.0));
            } else {
                bs.push(bar(t0 + time::Duration::hours(4), 100.2, 100.5, 100.0, 100.3));
                bs.push(bar(t0 + time::Duration::hours(5), 100.3, 100.6, 100.1, 100.4));
            }
            // A forming bar: never judged.
            bs.push(bar(t0 + time::Duration::hours(6), 101.0, 150.0, 50.0, 140.0));
            f.bars.insert(t.to_string(), bs);
            items.push(it);
        }
        (f, items)
    }

    fn input<'a>(
        now: OffsetDateTime,
        alerts: &'a [Alert],
        items: &[Item],
        signals: &'a HashMap<Uuid, Result<Compiled, String>>,
    ) -> PassInput<'a> {
        PassInput {
            now,
            alerts,
            targets: alerts.iter().map(|a| (a.id, Ok(items.to_vec()))).collect(),
            signals,
            watched: vec![],
        }
    }

    #[tokio::test]
    async fn scanner_job_signal_pattern_and_time_hit_once_and_dedupe_on_a_second_pass() {
        let (mut f, items) = scripted();
        let signals: HashMap<Uuid, Result<Compiled, String>> = [
            compiled(1, "signal", json!({"conditions": [{"left": {"kind": "price", "field": "close"}, "op": "rising"}]})),
            compiled(2, "pattern", json!({"kind": "engulfing", "direction": "up"})),
            compiled(3, "time", json!({"from": "08:00", "to": "20:00", "timezone": "UTC"})),
        ]
        .into_iter()
        .collect();
        let alerts = vec![alert(1, vec![Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3)], "digest")];
        let now = datetime!(2026-09-07 12:30:04 UTC);
        let r = run(&mut f, input(now, &alerts, &items, &signals)).await.unwrap();
        assert_eq!(r.reads, 5);
        assert_eq!(r.hits, 2, "{:?}", f.notes);
        assert_eq!(f.notes.len(), 1, "a digest is one notification");
        assert!(f.notes[0].title.ends_with("2 hits"));
        assert!(f.notes[0].details.contains("AAA") && f.notes[0].details.contains("CCC"));
        assert_eq!(f.errors[&alerts[0].id], "");
        // The forming 12:00 bar was not judged: the cache stops at 11:00.
        assert_eq!(f.caches[&items[0].id].last_bar_ts, Some(datetime!(2026-09-07 11:00 UTC)));

        // A second pass over the same bars (a restart) records nothing new.
        let r = run(&mut f, input(now, &alerts, &items, &signals)).await.unwrap();
        assert_eq!(r.hits, 0);
        assert_eq!(f.notes.len(), 1);
    }

    #[tokio::test]
    async fn scanner_job_per_hit_notifies_each_hit() {
        let (mut f, items) = scripted();
        let signals: HashMap<Uuid, Result<Compiled, String>> =
            [compiled(2, "pattern", json!({"kind": "engulfing", "direction": "up"}))].into_iter().collect();
        let alerts = vec![alert(1, vec![Uuid::from_u128(2)], "per_hit")];
        run(&mut f, input(datetime!(2026-09-07 12:30:04 UTC), &alerts, &items, &signals)).await.unwrap();
        assert_eq!(f.notes.len(), 2);
        assert!(f.notes.iter().all(|n| n.url.starts_with("/histviz?")));
    }

    #[tokio::test]
    async fn scanner_job_items_shared_by_alerts_are_read_once() {
        let (mut f, items) = scripted();
        let signals: HashMap<Uuid, Result<Compiled, String>> = [
            compiled(1, "signal", json!({"conditions": [{"left": {"kind": "price", "field": "close"}, "op": "rising"}]})),
            compiled(2, "pattern", json!({"kind": "doji"})),
        ]
        .into_iter()
        .collect();
        // Two alerts reuse signal 1 over the same hive.
        let alerts = vec![
            alert(1, vec![Uuid::from_u128(1)], "digest"),
            alert(2, vec![Uuid::from_u128(1), Uuid::from_u128(2)], "digest"),
        ];
        let r = run(&mut f, input(datetime!(2026-09-07 12:30:04 UTC), &alerts, &items, &signals)).await.unwrap();
        assert_eq!(r.reads, 5);
        let mut seen = f.reads.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), f.reads.len(), "each item read once: {:?}", f.reads);
    }

    #[tokio::test]
    async fn scanner_job_refused_connector_reported_once_then_recovery() {
        let (mut f, items) = scripted();
        let items = items[..1].to_vec();
        f.refuse.insert("AAA".into(), "the key was refused".into());
        let signals: HashMap<Uuid, Result<Compiled, String>> =
            [compiled(2, "pattern", json!({"kind": "doji"}))].into_iter().collect();
        let mut a = alert(1, vec![Uuid::from_u128(2)], "digest");
        let mut it = items[0].clone();

        // First failure: notified.
        run(&mut f, input(datetime!(2026-09-07 12:30:04 UTC), std::slice::from_ref(&a), &[it.clone()], &signals))
            .await
            .unwrap();
        assert_eq!(f.notes.len(), 1);
        assert!(f.notes[0].title.contains("cannot scan"));
        assert!(f.notes[0].details.contains("AAA: the key was refused"));
        a.last_error = f.errors[&a.id].clone();

        // Same failure later: written, not notified again.
        it.checked_at = Some(datetime!(2026-09-07 12:30:05 UTC));
        it.last_error = "the key was refused".into();
        run(&mut f, input(datetime!(2026-09-07 13:30:04 UTC), std::slice::from_ref(&a), &[it.clone()], &signals))
            .await
            .unwrap();
        assert_eq!(f.notes.len(), 1);
        a.last_error = f.errors[&a.id].clone();

        // The key works again: one recovery notice.
        f.refuse.clear();
        it.checked_at = Some(datetime!(2026-09-07 13:30:05 UTC));
        run(&mut f, input(datetime!(2026-09-07 14:30:04 UTC), std::slice::from_ref(&a), &[it], &signals))
            .await
            .unwrap();
        assert_eq!(f.notes.len(), 2, "{:?}", f.notes);
        assert!(f.notes[1].title.contains("scans again"));
        assert_eq!(f.errors[&a.id], "");
    }

    #[tokio::test]
    async fn scanner_job_hive_over_the_cap_is_an_error_not_a_scan() {
        let mut f = Fake::default();
        let signals: HashMap<Uuid, Result<Compiled, String>> =
            [compiled(2, "pattern", json!({"kind": "doji"}))].into_iter().collect();
        let alerts = vec![alert(1, vec![Uuid::from_u128(2)], "digest")];
        let why = store::cap_refusal(230, 200).unwrap();
        let input = PassInput {
            now: datetime!(2026-09-07 12:30:04 UTC),
            alerts: &alerts,
            targets: [(alerts[0].id, Err(why.clone()))].into_iter().collect(),
            signals: &signals,
            watched: vec![],
        };
        let r = run(&mut f, input).await.unwrap();
        assert_eq!(r.reads, 0);
        assert_eq!(f.notes.len(), 1);
        assert!(f.notes[0].details.contains("230 items"));
    }

    #[tokio::test]
    async fn scanner_job_a_board_item_without_an_alert_gets_its_cache() {
        let (mut f, items) = scripted();
        let watched = vec![items[0].clone()];
        let id = watched[0].id;
        let signals = HashMap::new();
        let input = PassInput { now: datetime!(2026-09-07 12:30:04 UTC), alerts: &[], targets: HashMap::new(), signals: &signals, watched };
        let r = run(&mut f, input).await.unwrap();
        assert_eq!(r.reads, 1);
        assert_eq!(r.hits, 0);
        assert!(f.caches.get(&id).is_some_and(|c| c.last_close.is_some()));
        assert!(f.notes.is_empty());
    }

    fn engulfing() -> HashMap<Uuid, Result<Compiled, String>> {
        [compiled(2, "pattern", json!({"kind": "engulfing", "direction": "up"}))].into_iter().collect()
    }

    /// What `look` returns for the scripted items: AAA and CCC hold on the 11:00 bar.
    fn looked(items: &[Item]) -> Vec<RunRow> {
        items
            .iter()
            .map(|it| RunRow {
                held: ["AAA", "CCC"].contains(&it.ticker.as_str()),
                bar_ts: Some(datetime!(2026-09-07 11:00 UTC)),
                values: json!({"close": 101.0}),
                ..RunRow::of(it)
            })
            .collect()
    }

    #[tokio::test]
    async fn scanner_job_run_now_hits_once_and_hides_the_bar_from_no_alert() {
        let (mut f, items) = scripted();
        let signals = engulfing();
        let sig = vec![Uuid::from_u128(2)];
        let alerts = vec![alert(1, sig.clone(), "digest"), alert(2, sig, "digest")];

        let mut rows = looked(&items);
        fire(&mut f, &alerts[0], &items, &mut rows).await.unwrap();
        let outcomes: Vec<_> = rows.iter().map(|r| r.outcome).collect();
        assert_eq!(outcomes, ["new", "", "new", "", ""]);
        assert_eq!(f.notes.len(), 1, "one digest");
        assert!(f.caches.is_empty(), "the items' last bar is the scheduled pass's");

        // Pressed again, with a cooldown too: nothing new, and the row says why.
        for cooldown in [0, 86_400] {
            let a = Alert { cooldown_secs: cooldown, ..alerts[0].clone() };
            let mut rows = looked(&items);
            fire(&mut f, &a, &items, &mut rows).await.unwrap();
            assert_eq!(rows[0].outcome, "recorded");
        }
        assert_eq!(f.notes.len(), 1);

        // The scheduled pass: the other alert gets its hits, this one is not repeated.
        let r = run(&mut f, input(datetime!(2026-09-07 12:30:04 UTC), &alerts, &items, &signals)).await.unwrap();
        assert_eq!(r.hits, 2);
        assert_eq!(f.notes.len(), 2);
        assert!(f.notes[1].title.starts_with("A2"), "{:?}", f.notes);
    }

    #[tokio::test]
    async fn scanner_job_run_now_respects_the_cooldown_and_reports_errors_not_lateness() {
        let (mut f, items) = scripted();
        let a = Alert { cooldown_secs: 7200, ..alert(1, vec![Uuid::from_u128(2)], "digest") };
        f.hits.insert((a.id, items[0].id, datetime!(2026-09-07 10:00 UTC).unix_timestamp()));
        let mut rows = looked(&items);
        rows[1].error = "the key was refused".into();
        rows[3].error = "not read before the time limit".into();
        rows[3].late = true;
        fire(&mut f, &a, &items, &mut rows).await.unwrap();
        assert_eq!((rows[0].outcome, rows[2].outcome), ("cooldown", "new"));
        assert_eq!(f.errors[&a.id], "BBB: the key was refused.");
    }

    #[tokio::test]
    async fn scanner_job_a_pass_cut_halfway_judges_its_bars_again() {
        let (mut f, items) = scripted();
        let signals = engulfing();
        let alerts = vec![alert(1, vec![Uuid::from_u128(2)], "digest")];
        let now = datetime!(2026-09-07 12:30:04 UTC);
        f.cut = true;
        assert!(run(&mut f, input(now, &alerts, &items, &signals)).await.is_err());
        assert!(f.caches.is_empty(), "no bar is seen before it is judged");
        f.cut = false;
        let r = run(&mut f, input(now, &alerts, &items, &signals)).await.unwrap();
        assert_eq!((r.hits, f.notes.len(), f.caches.len()), (2, 1, 5));
    }

    #[tokio::test]
    async fn scanner_job_an_item_that_cannot_be_judged_stops_no_other() {
        let (mut f, items) = scripted();
        let source = "//@version=6\nindicator(\"C\")\nplot(close, \"c\")";
        let def = ScriptDef { name: "C".into(), source: source.into(), inputs: BTreeMap::new() };
        let mut lib = Library::default();
        lib.scripts.insert("s1".into(), def);
        let spec = parse("signal", &json!({"conditions": [{"left": {"kind": "custom_indicator", "id": "s1", "plot": "c"}, "op": "rising"}]})).unwrap();
        let mut signals = engulfing();
        let sid = Uuid::from_u128(9);
        signals.insert(sid, Compiled::new(sid, "script", spec, &lib));
        let alerts = vec![alert(1, vec![sid], "digest"), alert(2, vec![Uuid::from_u128(2)], "digest")];
        f.no_syminfo.insert("AAA".into());
        run(&mut f, input(datetime!(2026-09-07 12:30:04 UTC), &alerts, &items, &signals)).await.unwrap();
        assert!(f.errors[&alerts[0].id].starts_with("AAA: no metadata"), "{:?}", f.errors);
        assert_eq!(f.errors[&alerts[1].id], "");
        assert!(f.hits.iter().any(|h| h.0 == alerts[1].id && h.1 == items[0].id));
        assert!(!f.caches.contains_key(&items[0].id), "its bar is retried");
        assert_eq!(f.caches.len(), 4);
    }

    /// Over a scratch database (`OTW_TEST_DATABASE_URL`, skipped without it): run now records
    /// and notifies, and leaves the item's row exactly as it was, on success and on failure.
    #[tokio::test]
    async fn run_now_leaves_the_item_row_alone() {
        use otw_store::histdata as hist;
        let Some(state) = crate::brokers::mock_tests::scratch_state().await else { return };
        let pool = &state.pool;
        let cx = ScanCx { cipher: state.cipher.clone(), http: state.http.clone() };
        let ticker = format!("T{}", Uuid::new_v4().simple());
        let ds = hist::upsert_dataset(pool, "binance", "crypto", &ticker, "1h").await.unwrap();
        let hour = OffsetDateTime::now_utc().unix_timestamp() / 3600 * 3600;
        let bars: Vec<Bar> = (0..100)
            .map(|k| {
                let c = 100.0 + k as f64;
                bar(OffsetDateTime::from_unix_timestamp(hour - (99 - k) * 3600).unwrap(), c, c + 1.0, c - 1.0, c)
            })
            .collect();
        hist::write_bars(pool, ds, &bars).await.unwrap();
        let make = |ticker: String, timeframe: &'static str| async move {
            let i = store::ItemInput { provider: "binance", asset_type: "crypto", ticker: &ticker, timeframe, connector_id: None, label: "", color: "" };
            store::create_item(pool, i).await.unwrap()
        };
        let good = make(ticker.clone(), "1h").await;
        // No stored bars and no connector granted: this read fails.
        let bad = make(ticker.clone(), "4h").await;
        let cfg = json!({"conditions": [{"left": {"kind": "price", "field": "close"}, "op": "rising"}]});
        let sig = store::create_signal(pool, &ticker, "signal", &cfg, "").await.unwrap();
        let compiled = compile_all(pool, [sig.id]).await.unwrap();
        let row = |id: Uuid| async move {
            sqlx::query_scalar::<_, Value>("SELECT to_jsonb(i) FROM scanner_items i WHERE id = $1").bind(id).fetch_one(pool).await.unwrap()
        };
        for (it, outcomes) in [(&good, ["new", "recorded"]), (&bad, ["", ""])] {
            let input = store::AlertInput { name: &ticker, enabled: false, target_kind: "item", target_id: it.id, signal_ids: &[sig.id], notify: "digest", channels: &json!([]), cooldown_secs: 0 };
            let a = store::create_alert(pool, input).await.unwrap();
            let before = row(it.id).await;
            for want in outcomes {
                let a = store::get_alert(pool, a.id).await.unwrap().unwrap();
                let rows = run_now(pool, &cx, &a, vec![it.clone()], &compiled).await.unwrap();
                assert_eq!(rows[0].outcome, want, "{rows:?}");
                assert_eq!(rows[0].error.is_empty(), it.id == good.id, "{rows:?}");
            }
            assert_eq!(row(it.id).await, before);
            let (notes,): (i64,) = sqlx::query_as("SELECT count(*) FROM notifications WHERE linked_id = $1").bind(a.id).fetch_one(pool).await.unwrap();
            assert_eq!(notes, 1, "one hit, or one failure, told once");
            let a = store::get_alert(pool, a.id).await.unwrap().unwrap();
            assert!(a.last_run_at.is_some());
            store::delete_alert(pool, a.id).await.unwrap();
            store::delete_item(pool, it.id).await.unwrap();
        }
        store::delete_signal(pool, sig.id).await.unwrap();
    }

    #[test]
    fn scanner_job_wakes_after_each_minute() {
        assert_eq!(until_next_wake(datetime!(2026-09-07 12:00:59.5 UTC)).as_millis(), 4_500);
        assert_eq!(until_next_wake(datetime!(2026-09-07 12:01:04 UTC)).as_millis(), 60_000);
    }

    #[test]
    fn scanner_job_an_item_is_read_once_its_next_bar_closed_then_backs_off() {
        let mut it = item(1, "X");
        let tf = 3600;
        assert!(item_due(&it, tf, datetime!(2026-09-07 12:00 UTC)));
        // Judged the 10:00 bar at 11:00:04.
        it.last_bar_ts = Some(datetime!(2026-09-07 10:00 UTC));
        it.checked_at = Some(datetime!(2026-09-07 11:00:04 UTC));
        assert!(!item_due(&it, tf, datetime!(2026-09-07 11:30:04 UTC)));
        // The 11:00 bar closed at 12:00: read at the first wake-up after.
        assert!(item_due(&it, tf, datetime!(2026-09-07 12:00:04 UTC)));
        // Not published yet at 12:00:04: retried after the bounded interval, not every minute.
        it.checked_at = Some(datetime!(2026-09-07 12:00:05 UTC));
        assert!(!item_due(&it, tf, datetime!(2026-09-07 12:01:04 UTC)));
        assert!(item_due(&it, tf, datetime!(2026-09-07 12:15:04 UTC)));
        // A failing item waits its retry too.
        it.last_error = "quota".into();
        assert!(!item_due(&it, tf, datetime!(2026-09-07 12:05:04 UTC)));
    }
}
