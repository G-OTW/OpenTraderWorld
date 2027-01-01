//! The live stop: the kill switch of one account, fired by its result of the period.
//!
//! - **What fires it.** The result since the period started (the day, by default), closed and
//!   open trades together, at the loss limit. Nothing else: a loss covered by an earlier gain
//!   fires nothing.
//! - **How it is measured.** From the period's fills and the live prices, instrument by
//!   instrument ([`Row::result`]), every second. The equity the broker states is not used: one
//!   may restate it minutes apart (Interactive Brokers), and a withdrawal is not a loss. What
//!   was held when the period started counts from its price then.
//! - **Scope.** By default the whole account is measured, closed and blocked. With assets
//!   listed (`Limits::loss_symbols`), only those are, and only their result counts, unless
//!   `loss_on_account` measures the whole account. A future is listed by its root: `MNQ` is
//!   every month of it ([`covers`]).
//! - **Fired**: the account halts on that scope (`risk::halt_for_loss`), its working orders are
//!   cancelled and the positions held then are closed ([`super::live_stop_close`]). While the
//!   halt holds nothing more is measured or closed: it blocks new orders from here, and a
//!   position opened elsewhere is left alone.
//! - **The server watches**, every trading account with the option on ([`spawn`]), no page
//!   needed. An open chart page adds its own prices, for a broker that streams none ([`show`]).
//! - **Checked again before firing**: positions, fills and prices are read once more, and a
//!   position whose fills have not come in yet waits for them.
//! - **Nothing guessed.** A position with no price, or in a currency with no rate, makes the
//!   reading `unknown` and names the fix.

use std::collections::{BTreeMap, HashMap};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::Result;
use otw_connector_model::Decimal;
use otw_store::broker_risk::{self as store, Limits};
use otw_store::brokers::BrokerRow;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use super::chart_guards::{bare, fee_in_quote};
use super::risk::{self, Loss};
use super::{AccountEvent, Broker, ExecQuery, Execution, Position};
use crate::AppState;

type Settings = HashMap<String, String>;
type Events = futures::stream::BoxStream<'static, AccountEvent>;

/// How often the result is measured, and how often accounts to watch are looked for.
const TICK: Duration = Duration::from_secs(1);
const LOOK: Duration = Duration::from_secs(2);
/// How often positions are read again. A change the broker pushes is read at once; the longer
/// wait is for a broker that pushes them, or that just failed to answer.
const READ_EVERY: Duration = Duration::from_secs(5);
const READ_EVERY_PUSHED: Duration = Duration::from_secs(15);
/// Fills are read again when a position changed, and at least this often.
const FILLS_EVERY: Duration = Duration::from_secs(60);
/// A chart's own price stands in for the broker's mark this long.
const CHART_PRICE_MAX: Duration = Duration::from_secs(10);
/// Positions not read for this long are no longer a reading.
const READ_MAX: Duration = Duration::from_secs(60);
/// Positions and fills that disagree for this long are taken as they are: a transfer, a fill
/// the broker does not list.
const DOUBT: Duration = Duration::from_secs(10);
/// A broker whose pushes stopped, or that has none, is asked for them again after this long.
const ASK_EVERY: Duration = Duration::from_secs(60);
/// A broker's answer is waited for this long within a measure.
const MARKS_WAIT: Duration = Duration::from_secs(2);
const CHECK_WAIT: Duration = Duration::from_secs(5);
const FIRST_WAIT: Duration = Duration::from_secs(30);

/// What a chart knows of a position it shows: the broker's id, the chart's last price, and the
/// point value set in Symbol info, for a future whose broker states none.
#[derive(Debug, Clone, Deserialize)]
pub struct Shown {
    pub id: String,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub point_value: Option<f64>,
}

/// Where the live stop stands on an account. `loss` is the period's, negative for a gain.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum LiveStop {
    Off,
    /// On, not measured yet.
    Starting,
    Unknown { reason: String },
    Watching { loss: Decimal, cap: Decimal, currency: String },
    /// It fired, here.
    Reached { loss: Decimal, cap: Decimal, currency: String },
    /// The loss halt is in force.
    Halted,
}

// ── Scope ─────────────────────────────────────────────────────────────────────

/// A future's root: `MNQH7`, `MNQ.20261218@CME` and `FDXM 20261218 M` are `MNQ` and `FDXM`.
fn root(symbol: &str) -> String {
    let s = bare(symbol.split(['.', '@', ' ']).next().unwrap_or_default());
    let year = s.chars().rev().take_while(char::is_ascii_digit).count();
    let head = &s[..s.len() - year];
    match head.chars().last() {
        Some(m) if (1..=2).contains(&year) && head.len() > 1 && "FGHJKMNQUVXZ".contains(m) => head[..head.len() - 1].to_string(),
        _ => s,
    }
}

/// Whether a list of assets holds this instrument; an empty one holds them all.
pub fn covers(list: &[String], symbol: &str, class: &str) -> bool {
    let name = bare(symbol);
    let future = matches!(class, "future" | "futures").then(|| root(symbol));
    list.is_empty() || list.iter().map(|e| bare(e)).any(|e| !e.is_empty() && (e == name || future.as_ref() == Some(&e)))
}

/// Whether the live stop watches an account with these limits: on, at a broker that reports
/// positions. A spot account holds assets: its loss limit is checked on its equity as without
/// the option.
pub fn watched(l: &Limits, connector: &dyn Broker) -> bool {
    l.max_loss.is_some() && l.max_loss_flatten && connector.capability().positions
}

// ── Measuring ─────────────────────────────────────────────────────────────────

fn dec(v: f64) -> Option<Decimal> {
    Decimal::try_from(v).ok()
}

/// One instrument over the period. Sizes are signed (long positive) and carry the point value.
#[derive(Debug, Clone)]
struct Row {
    symbol: String,
    class: String,
    currency: String,
    /// Held now, the sum of the period's fills, and what those fills paid, at [`Row::worth`].
    held: Decimal,
    filled: Decimal,
    paid: Decimal,
    fees: Decimal,
    first_fill: Option<Decimal>,
    /// The broker's ids of the positions held, and the price it last valued them at.
    ids: Vec<String>,
    stated: Option<Decimal>,
    /// A book sized in the quote currency: worth `-1/price` a unit, in the coin.
    inverse: bool,
    /// What it was worth when the period started.
    base: Option<Decimal>,
    /// One unit of its currency in the account's (of a dollar, for an inverse book), or why
    /// there is none.
    rate: Result<Decimal, String>,
}

impl Row {
    fn new(symbol: &str, class: &str, currency: &str, inverse: bool) -> Row {
        Row {
            symbol: symbol.into(),
            class: class.into(),
            currency: currency.into(),
            held: Decimal::ZERO,
            filled: Decimal::ZERO,
            paid: Decimal::ZERO,
            fees: Decimal::ZERO,
            first_fill: None,
            ids: Vec::new(),
            stated: None,
            inverse,
            base: None,
            rate: Ok(Decimal::ONE),
        }
    }

    /// What was held when the period started: what is held now, less what was filled since.
    fn start(&self) -> Decimal {
        self.held - self.filled
    }

    fn worth(&self, price: Decimal) -> Option<Decimal> {
        if self.inverse { Decimal::NEGATIVE_ONE.checked_div(price) } else { Some(price) }
    }

    fn fill(&mut self, e: &Execution, multiplier: f64) -> Option<()> {
        let price = dec(e.price).filter(|p| *p > Decimal::ZERO)?;
        let size = dec(e.qty.abs())? * dec(multiplier)?;
        let size = if e.side.eq_ignore_ascii_case("buy") { size } else { -size };
        self.filled += size;
        self.paid += size * self.worth(price)?;
        self.fees += fee_in_quote(e);
        self.first_fill.get_or_insert(price);
        Some(())
    }

    /// Its price now: the live one, else what the broker last valued it at.
    fn price(&self, quotes: &HashMap<String, Quote>) -> Option<Decimal> {
        self.ids.iter().find_map(|id| quotes.get(id)?.price).and_then(dec).or(self.stated).filter(|p| *p > Decimal::ZERO)
    }

    /// Its result over the period in the account's currency, or what keeps it from being told:
    /// what is held is worth now, less what was held was worth then, less what the fills paid.
    fn result(&self, quotes: &HashMap<String, Quote>) -> Result<Decimal, String> {
        let priced = |size: Decimal, price: Option<Decimal>, when: &str| {
            if size.is_zero() {
                return Ok(Decimal::ZERO);
            }
            price.and_then(|p| self.worth(p)).map(|w| size * w).ok_or_else(|| format!("{} has no {when}", self.symbol))
        };
        let now = self.price(quotes);
        let own = priced(self.held, now, "live price")? - priced(self.start(), self.base, "price at the start of the period")? - self.paid - self.fees;
        if own.is_zero() {
            return Ok(own);
        }
        let mut rate = self.rate.clone()?;
        if self.inverse {
            rate *= now.or(self.first_fill).ok_or_else(|| format!("{} has no live price", self.symbol))?;
        }
        Ok(own * rate)
    }
}

/// The period's fills and the positions, read together.
#[derive(Debug, Clone)]
struct Snapshot {
    /// When the read was asked for.
    at: Instant,
    /// When the period started, and the equity it started with.
    period: OffsetDateTime,
    equity: Decimal,
    currency: String,
    rows: BTreeMap<String, Row>,
    fills: Fills,
    /// The point value each instrument held since the start was sized at: its fills may not
    /// say, and it may be flat now.
    points: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
struct Fills {
    at: Instant,
    /// What was held when they were read: they are read again once it changed.
    held: BTreeMap<String, Decimal>,
    list: Vec<Execution>,
}

impl Snapshot {
    /// What was held at the start, by instrument. It cannot change: when it does, a position
    /// moved whose fills have not come in (or the other way round).
    fn starts(&self) -> BTreeMap<String, Decimal> {
        self.rows.iter().map(|(k, r)| (k.clone(), r.start())).filter(|(_, s)| !s.is_zero()).collect()
    }

    /// The loss of the instruments the limit counts (negative: a gain).
    fn loss(&self, limits: &Limits, quotes: &HashMap<String, Quote>) -> Result<Decimal, String> {
        let counted: &[String] = if limits.loss_on_account { &[] } else { &limits.loss_symbols };
        let mut sum = Decimal::ZERO;
        for r in self.rows.values().filter(|r| covers(counted, &r.symbol, &r.class)) {
            sum -= r.result(quotes)?;
        }
        Ok(sum)
    }
}

/// A live price, and the point value the chart knows.
#[derive(Debug, Clone, Default)]
struct Quote {
    price: Option<f64>,
    point_value: Option<f64>,
}

// ── Reading ───────────────────────────────────────────────────────────────────

/// One unit of `from` in `to`: a dollar stablecoin counts as a dollar, like everywhere else.
async fn rate(state: &AppState, from: &str, to: &str) -> Result<Decimal, String> {
    let (a, b) = (crate::wealth::broker::money_of(from), crate::wealth::broker::money_of(to));
    if a == b {
        return Ok(Decimal::ONE);
    }
    match otw_store::journal_fx::convert(&state.pool, 1.0, &a, &b, OffsetDateTime::now_utc().date()).await {
        Ok(Some(r)) if r > 0.0 => dec(r).ok_or_else(|| format!("the {a} to {b} rate cannot be read")),
        Ok(_) => Err(format!("there is no {a} to {b} rate yet: refresh the currency rates in the Trading Journal")),
        Err(e) => Err(format!("the {a} to {b} rate could not be read: {e:#}")),
    }
}

/// What a read needs besides the broker.
#[derive(Clone)]
struct Ask {
    state: AppState,
    account: BrokerRow,
    settings: Settings,
    hints: HashMap<String, Quote>,
    period: OffsetDateTime,
    now: Instant,
    last: Option<Snapshot>,
    /// Read the fills whatever the last ones say.
    fresh: bool,
}

/// The broker's point value; on a future stated at 1, the one set in Symbol info.
fn multiplier(stated: f64, class: &str, set: Option<f64>) -> f64 {
    match set.filter(|v| v.is_finite() && *v > 0.0) {
        Some(v) if stated == 1.0 && class == "future" => v,
        _ if stated > 0.0 => stated,
        _ => 1.0,
    }
}

async fn read(ask: &Ask, connector: &dyn Broker) -> Result<Snapshot, String> {
    let Ask { state, account, settings, hints, period, now, last, fresh } = ask;
    let text = |e: anyhow::Error| format!("{e:#}");
    let last = last.as_ref().filter(|s| s.period == *period);
    // The equity of the period's start and its currency: once a period, only a limit in
    // percent counts on it.
    let (equity, currency) = match last {
        Some(s) => (s.equity, s.currency.clone()),
        None => {
            let c = risk::period_change(state, account, connector, settings, OffsetDateTime::now_utc()).await.map_err(text)??;
            (c.start, c.currency)
        }
    };
    let http = super::client().map_err(text)?;
    let positions: Vec<Position> = connector.positions(&http, settings).await.map_err(|e| format!("the positions could not be read: {e:#}"))?;
    let positions: Vec<Position> = positions.into_iter().filter(|p| p.qty.abs() > 0.0).collect();

    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    let mut points = last.map(|s| s.points.clone()).unwrap_or_default();
    for p in &positions {
        let id = p.native_id.clone().unwrap_or_default();
        let key = bare(&p.symbol);
        let m = multiplier(p.multiplier, &p.asset_class, hints.get(&id).and_then(|q| q.point_value));
        points.insert(key.clone(), m);
        let size = dec(p.qty.abs()).zip(dec(m)).map(|(q, m)| q * m).ok_or_else(|| format!("the size held on {} cannot be read", p.symbol))?;
        if !rows.contains_key(&key) {
            let inverse = connector.quote_sized(settings, &p.symbol).await.ok().flatten().is_some();
            rows.insert(key.clone(), Row::new(&p.symbol, &p.asset_class, &p.currency, inverse));
        }
        if let Some(r) = rows.get_mut(&key) {
            r.held += if p.side == "short" { -size } else { size };
            r.ids.push(id);
            r.stated = r.stated.or(p.market_price.and_then(dec));
        }
    }

    let held: BTreeMap<String, Decimal> = rows.iter().map(|(k, r)| (k.clone(), r.held)).collect();
    let kept = last.map(|s| &s.fills).filter(|f| !fresh && f.held == held && now.saturating_duration_since(f.at) < FILLS_EVERY);
    let fills = match kept {
        Some(f) => f.clone(),
        None => Fills { at: *now, list: fills_since(ask, connector, &http, &positions, last).await?, held },
    };
    for e in &fills.list {
        let key = bare(&e.symbol);
        if !rows.contains_key(&key) {
            let inverse = match last.and_then(|s| s.rows.get(&key)) {
                Some(r) => r.inverse,
                None => connector.quote_sized(settings, &e.symbol).await.ok().flatten().is_some(),
            };
            rows.insert(key.clone(), Row::new(&e.symbol, &e.asset_class, &e.currency, inverse));
        }
        let m = if e.multiplier == 1.0 { points.get(&key).copied().unwrap_or(1.0) } else { multiplier(e.multiplier, &e.asset_class, None) };
        if let Some(r) = rows.get_mut(&key) {
            r.fill(e, m).ok_or_else(|| format!("a fill on {} cannot be read", e.symbol))?;
        }
    }

    let ids: Vec<String> = rows.values().flat_map(|r| r.ids.clone()).collect();
    let quotes = priced(connector, settings, hints, &ids).await;
    let known: HashMap<String, Decimal> = store::period_prices(&state.pool, account.id, *period).await.map_err(text)?.into_iter().collect();
    let mut rates: HashMap<String, Result<Decimal, String>> = HashMap::new();
    for (key, r) in &mut rows {
        let from = if r.inverse { "USD".to_string() } else { r.currency.clone() };
        if !rates.contains_key(&from) {
            rates.insert(from.clone(), rate(state, &from, &currency).await);
        }
        r.rate = rates[&from].clone();
        if r.start().is_zero() {
            continue;
        }
        // The first read of the period sets it. One read late, after fills, starts from the
        // first of them.
        r.base = known.get(key).copied().or(r.first_fill).or_else(|| r.price(&quotes));
        if let Some(price) = r.base.filter(|_| !known.contains_key(key)) {
            store::add_period_price(&state.pool, account.id, *period, key, price).await.map_err(text)?;
        }
    }
    Ok(Snapshot { at: *now, period: *period, equity, currency, rows, fills, points })
}

/// The fills since the period started, oldest first. A broker that answers one instrument at a
/// time is asked for those held, seen trading since, or sent orders on from here.
async fn fills_since(ask: &Ask, connector: &dyn Broker, http: &reqwest::Client, positions: &[Position], last: Option<&Snapshot>) -> Result<Vec<Execution>, String> {
    if !connector.chart_fills() {
        return Err(format!("{} does not report the period's fills", connector.capability().label));
    }
    let mut symbols: Vec<String> = Vec::new();
    if connector.capability().needs_symbols {
        symbols.extend(positions.iter().map(|p| p.symbol.clone()));
        symbols.extend(last.iter().flat_map(|s| s.rows.values().map(|r| r.symbol.clone())));
        let sent = otw_store::broker_orders::tickers_since(&ask.state.pool, ask.account.id, ask.period).await.map_err(|e| format!("{e:#}"))?;
        symbols.extend(sent.into_iter().filter_map(|t| t.split(':').next().map(String::from)));
        symbols.sort();
        symbols.dedup();
        if symbols.is_empty() {
            return Ok(Vec::new());
        }
    }
    let q = ExecQuery { from: ask.period, to: OffsetDateTime::now_utc(), symbols };
    let mut list = connector.executions(http, &ask.settings, &q).await.map_err(|e| format!("the fills could not be read: {e:#}"))?;
    list.retain(|e| e.at >= ask.period && e.qty.abs() > 0.0);
    list.sort_by_key(|e| e.at);
    Ok(list)
}

/// The broker's live marks of these positions, over the charts' prices.
async fn priced(connector: &dyn Broker, settings: &Settings, hints: &HashMap<String, Quote>, ids: &[String]) -> HashMap<String, Quote> {
    let mut quotes = hints.clone();
    if ids.is_empty() {
        return quotes;
    }
    if let Ok(Ok(marks)) = tokio::time::timeout(MARKS_WAIT, connector.marks(settings, ids)).await {
        for (id, px) in marks.into_iter().filter(|(_, px)| px.is_finite() && *px > 0.0) {
            quotes.entry(id).or_default().price = Some(px);
        }
    }
    quotes
}

// ── Watching ──────────────────────────────────────────────────────────────────

/// One account watched: what the charts know of it, and where it stands.
#[derive(Debug, Default)]
struct Watch {
    shown: HashMap<String, (Shown, Instant)>,
    state: Option<LiveStop>,
}

impl Watch {
    /// What the charts know of each position, the price while it is recent.
    fn hints(&self, now: Instant) -> HashMap<String, Quote> {
        let hint = |(s, at): &(Shown, Instant)| Quote {
            price: s.price.filter(|_| now.saturating_duration_since(*at) < CHART_PRICE_MAX),
            point_value: s.point_value,
        };
        self.shown.iter().map(|(id, s)| (id.clone(), hint(s))).collect()
    }
}

static WATCHES: LazyLock<Mutex<HashMap<Uuid, Watch>>> = LazyLock::new(Default::default);

fn watches() -> MutexGuard<'static, HashMap<Uuid, Watch>> {
    WATCHES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Takes what a chart page shows of the account, and answers where its live stop stands.
pub async fn show(state: &AppState, account: &BrokerRow, shown: Vec<Shown>) -> Result<LiveStop> {
    let l = store::limits(&state.pool, account.id).await?;
    if !watched(&l, super::for_account(&state.pool, account)?.as_ref()) {
        return Ok(LiveStop::Off);
    }
    let now = Instant::now();
    let mut all = watches();
    let Some(w) = all.get_mut(&account.id) else { return Ok(LiveStop::Starting) };
    w.shown.extend(shown.into_iter().map(|s| (s.id.clone(), (s, now))));
    Ok(w.state.clone().unwrap_or(LiveStop::Starting))
}

/// The loss the gate holds a new order to, as last measured.
pub fn loss_now(account: Uuid, limits: &Limits) -> Loss {
    let start = |cap: Decimal| match limits.max_loss {
        // The equity a percentage was taken of, so the gate finds the same amount.
        Some(pct) if limits.max_loss_pct && pct > Decimal::ZERO => cap * Decimal::ONE_HUNDRED / pct,
        _ => cap,
    };
    match watches().get(&account).and_then(|w| w.state.clone()) {
        Some(LiveStop::Watching { loss, cap, currency } | LiveStop::Reached { loss, cap, currency }) => Loss::Known { loss, start: start(cap), currency },
        Some(LiveStop::Unknown { reason }) => Loss::Unknown(reason),
        _ => Loss::Unknown("the result of the period is being read, send the order again in a moment".into()),
    }
}

/// Watch every trading account with the live stop on, from the start on and as it is turned on.
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        loop {
            if let Err(e) = look(&state).await {
                tracing::warn!("live stop: {e:#}");
            }
            tokio::time::sleep(LOOK).await;
        }
    });
}

async fn look(state: &AppState) -> Result<()> {
    let on: Vec<(Uuid, Limits)> = store::all_limits(&state.pool).await?.into_iter().filter(|(_, l)| l.max_loss.is_some() && l.max_loss_flatten).collect();
    for (id, l) in on {
        if watches().contains_key(&id) {
            continue;
        }
        let Some(account) = otw_store::brokers::get(&state.pool, id).await?.filter(|a| a.trades()) else { continue };
        if watched(&l, super::for_account(&state.pool, &account)?.as_ref()) {
            watches().insert(id, Watch::default());
            tokio::spawn(follow(state.clone(), id));
        }
    }
    Ok(())
}

/// Takes the account's watch away when its task ends, however it ends: [`look`] then starts
/// another if the option is still on.
struct Ended(Uuid);

impl Drop for Ended {
    fn drop(&mut self) {
        watches().remove(&self.0);
    }
}

async fn follow(state: AppState, id: Uuid) {
    let _ended = Ended(id);
    let mut w = Watcher::default();
    let mut every = tokio::time::interval(TICK);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        every.tick().await;
        let Some(now) = w.step(&state, id, Instant::now()).await else { return };
        let mut all = watches();
        let Some(watch) = all.get_mut(&id) else { return };
        if let (LiveStop::Unknown { reason }, false) = (&now, watch.state.as_ref() == Some(&now)) {
            tracing::warn!("live stop on account {id}: {reason}");
        }
        // Having fired here stays said while its halt holds: a page asks once a second.
        if !(now == LiveStop::Halted && matches!(watch.state, Some(LiveStop::Reached { .. }))) {
            watch.state = Some(now);
        }
    }
}

#[derive(Default)]
struct Watcher {
    snap: Option<Snapshot>,
    /// What the period started with, and since when the reads say otherwise: nothing fires on
    /// those, until they say so for [`DOUBT`].
    starts: Option<BTreeMap<String, Decimal>>,
    doubt: Option<Instant>,
    /// A read on its way: a slow broker never holds a measure back.
    reading: Option<tokio::task::JoinHandle<Result<Snapshot, String>>>,
    last_read: Option<Instant>,
    /// Why the last read failed.
    failed: Option<String>,
    events: Option<Events>,
    /// The broker's pushes asked for, and when: a broker that pushes none is asked again later.
    asking: Option<tokio::task::JoinHandle<Option<Events>>>,
    asked: Option<Instant>,
}

impl Watcher {
    /// One measure; `None` once the account is no longer to be watched.
    async fn step(&mut self, state: &AppState, id: Uuid, now: Instant) -> Option<LiveStop> {
        let unknown = |reason: String| Some(LiveStop::Unknown { reason });
        let (connector, settings, account) = match crate::brokers_api::resolve(state, id, None).await {
            Ok(v) => v,
            Err(e) => return unknown(e.message().to_string()),
        };
        let (limits, policy) = match tokio::try_join!(store::limits(&state.pool, id), store::policy(&state.pool)) {
            Ok(v) => v,
            Err(e) => return unknown(format!("the limits could not be read: {e:#}")),
        };
        if !account.trades() || !watched(&limits, connector.as_ref()) {
            return None;
        }
        match halted(state, id).await {
            Ok(false) => {}
            Ok(true) => return Some(LiveStop::Halted),
            Err(e) => return unknown(format!("the halts could not be read: {e:#}")),
        }
        let period = risk::period(&policy.reset, &policy.timezone, OffsetDateTime::now_utc()).0;
        if self.snap.as_ref().is_some_and(|s| s.period != period) {
            // A new period: what the last one read says nothing of it.
            *self = Watcher { events: self.events.take(), asking: self.asking.take(), asked: self.asked, ..Default::default() };
        }
        let hints = watches().get(&id).map(|w| w.hints(now)).unwrap_or_default();
        let ask = Ask { state: state.clone(), account, settings, hints, period, now, last: None, fresh: false };
        self.refresh(&ask, connector.as_ref()).await;
        let Some(snap) = self.snap.as_ref().filter(|s| now.saturating_duration_since(s.at) <= READ_MAX) else {
            return unknown(self.failed.clone().unwrap_or_else(|| "the positions have not been read yet".into()));
        };
        let (at_limit, standing) = weigh(snap, &limits, &ask, connector.as_ref()).await?;
        if !at_limit {
            return Some(standing);
        }
        self.check(ask, &limits, connector.as_ref()).await
    }

    /// At the limit: everything is read once more, and only a loss still there fires. A broker
    /// that does not answer leaves the reading that got here.
    async fn check(&mut self, mut ask: Ask, limits: &Limits, connector: &dyn Broker) -> Option<LiveStop> {
        ask.last = self.snap.clone();
        ask.fresh = true;
        self.last_read = Some(ask.now);
        let out = tokio::time::timeout(CHECK_WAIT, read(&ask, connector)).await.unwrap_or_else(|_| Err("no answer in time".into()));
        if let Err(e) = &out {
            tracing::warn!("live stop on “{}”: checked on the last positions read: {e}", ask.account.name);
        }
        self.take(out);
        let snap = self.snap.as_ref()?;
        let (at_limit, standing) = weigh(snap, limits, &ask, connector).await?;
        let LiveStop::Watching { loss, cap, currency } = &standing else { return Some(standing) };
        if !at_limit || self.doubt.is_some() {
            return Some(standing);
        }
        let words = risk::loss_cap(limits, snap.equity, currency)?.1;
        risk::halt_for_loss(&ask.state, &ask.account, *loss, currency, &words, Some(&limits.loss_symbols)).await;
        Some(LiveStop::Reached { loss: *loss, cap: *cap, currency: currency.clone() })
    }

    /// Positions and fills read again when due, or at once when the broker pushed a change of a
    /// position. The first read is waited for; the next ones come in when they are there.
    async fn refresh(&mut self, ask: &Ask, connector: &dyn Broker) {
        self.listen(ask).await;
        let changed = self.pushed();
        if changed {
            // What is on its way may be from before the change.
            if let Some(task) = self.reading.take() {
                task.abort();
            }
        }
        if self.reading.as_ref().is_some_and(|t| t.is_finished()) {
            if let Some(task) = self.reading.take() {
                self.take(task.await.unwrap_or_else(|e| Err(format!("the read stopped: {e}"))));
            }
        }
        let every = if self.doubt.is_some() {
            TICK
        } else if self.events.is_some() || self.failed.is_some() { READ_EVERY_PUSHED } else { READ_EVERY };
        let due = changed || self.last_read.is_none_or(|t| ask.now.saturating_duration_since(t) >= every);
        if !due || self.reading.is_some() {
            return;
        }
        self.last_read = Some(ask.now);
        let ask = Ask { last: self.snap.clone(), fresh: changed || self.doubt.is_some(), ..ask.clone() };
        if self.snap.is_none() || changed {
            let wait = if self.snap.is_none() { FIRST_WAIT } else { CHECK_WAIT };
            let out = tokio::time::timeout(wait, read(&ask, connector)).await;
            return self.take(out.unwrap_or_else(|_| Err("the broker did not answer in time".into())));
        }
        self.reading = Some(tokio::spawn(async move {
            let connector = super::for_account(&ask.state.pool, &ask.account).map_err(|e| format!("{e:#}"))?;
            tokio::time::timeout(FIRST_WAIT, read(&ask, connector.as_ref())).await.unwrap_or_else(|_| Err("the broker did not answer in time".into()))
        }));
    }

    /// Follow what the broker pushes, asked for on the side so no measure waits for it.
    async fn listen(&mut self, ask: &Ask) {
        if self.asking.as_ref().is_some_and(|t| t.is_finished()) {
            if let Some(t) = self.asking.take() {
                self.events = t.await.ok().flatten();
            }
        }
        let due = self.asked.is_none_or(|t| ask.now.saturating_duration_since(t) >= ASK_EVERY);
        if self.events.is_some() || self.asking.is_some() || !due {
            return;
        }
        self.asked = Some(ask.now);
        let (state, account, settings) = (ask.state.clone(), ask.account.clone(), ask.settings.clone());
        self.asking = Some(tokio::spawn(async move {
            let connector = super::for_account(&state.pool, &account).ok()?;
            tokio::time::timeout(FIRST_WAIT, connector.events(&settings)).await.ok()?.ok()?
        }));
    }

    fn take(&mut self, out: Result<Snapshot, String>) {
        match out {
            Ok(s) => {
                let starts = s.starts();
                let same = self.starts.as_ref().is_none_or(|was| *was == starts);
                if same || s.at.saturating_duration_since(*self.doubt.get_or_insert(s.at)) >= DOUBT {
                    self.doubt = None;
                    self.starts = Some(starts);
                }
                self.snap = Some(s);
                self.failed = None;
            }
            Err(e) => self.failed = Some(e),
        }
    }

    /// Whether the broker pushed a change of a position, or a fill, since the last measure.
    fn pushed(&mut self) -> bool {
        use futures::{FutureExt, StreamExt};
        let mut changed = false;
        while let Some(ev) = self.events.as_mut().and_then(|s| s.next().now_or_never()) {
            match ev {
                Some(AccountEvent::Position { .. } | AccountEvent::Filled { .. } | AccountEvent::Resync) => changed = true,
                Some(_) => {}
                None => self.events = None,
            }
        }
        changed
    }
}

/// The loss at the prices of now: whether it is at the limit, and what to say of it.
async fn weigh(snap: &Snapshot, limits: &Limits, ask: &Ask, connector: &dyn Broker) -> Option<(bool, LiveStop)> {
    let cap = risk::loss_cap(limits, snap.equity, &snap.currency)?.0;
    let ids: Vec<String> = snap.rows.values().flat_map(|r| r.ids.clone()).collect();
    let quotes = priced(connector, &ask.settings, &ask.hints, &ids).await;
    Some(match snap.loss(limits, &quotes) {
        Ok(loss) => (loss > Decimal::ZERO && loss >= cap, LiveStop::Watching { loss: loss.round_dp(2), cap, currency: snap.currency.clone() }),
        Err(reason) => (false, LiveStop::Unknown { reason }),
    })
}

/// Whether the account's own loss halt is in force.
pub async fn halted(state: &AppState, account: Uuid) -> Result<bool> {
    let halts = store::halts(&state.pool, Some(account), OffsetDateTime::now_utc()).await?;
    Ok(halts.iter().any(|h| h.account_id == Some(account) && h.reason == "loss_limit"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "live_stop_sim.rs"]
pub(crate) mod sim;
