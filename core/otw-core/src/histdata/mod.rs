//! Historical Data connectors.
//!
//! Each provider is a [`Connector`]: it declares a capability matrix (which asset types,
//! timeframes, key requirement, adjusted-close availability, max bars per request) and a
//! `fetch_chunk` that pulls one page of bars. The download worker (see `histdata_job`)
//! drives connectors generically — chunking, progress, retries and persistence live there,
//! not in the connectors.
//!
//! There is no separate validate step: a connector returning no data / an HTTP error for a
//! bad ticker is surfaced as the job result.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use serde::Serialize;
use time::OffsetDateTime;

use otw_store::histdata::{Bar, QuoteBar};

pub(crate) mod caps;
pub(crate) mod native;
pub(crate) mod chains;
pub(crate) mod continuous;
pub(crate) mod kinds;

#[cfg(test)]
mod net_tests;

const TIMEOUT: Duration = Duration::from_secs(20);

/// Static description of what a provider can do — drives the UI's greying-out of
/// impossible combinations and is enforced again server-side before a job is queued.
#[derive(Debug, Clone, Serialize)]
pub struct Capability {
    pub provider: &'static str,
    pub label: &'static str,
    pub website: &'static str,
    /// Link to the provider's API/historical-data documentation (shown as an info tooltip).
    pub docs_url: &'static str,
    /// Short human note on rate limits / error handling for this provider (info tooltip).
    /// The worker already retries 429/5xx with backoff; this sets expectations.
    pub rate_limit: &'static str,
    /// Secret names the connector needs (empty = keyless). Surfaced on the settings page.
    pub required_secrets: &'static [&'static str],
    pub asset_types: &'static [&'static str],
    pub timeframes: &'static [&'static str],
    /// Whether the provider returns split/dividend-adjusted OHLC (equities/ETFs).
    pub adjusted: bool,
    /// Max bars one request returns; the worker pages in steps of this.
    pub max_bars_per_req: u32,
    /// Minimum delay the worker leaves between two requests to this provider, in
    /// milliseconds. Derived from `rate_limit` above: it keeps a long batch under the
    /// published ceiling instead of tripping 429 and waiting out the penalty.
    pub min_interval_ms: u64,
    /// Whether the connector can look symbols up (`search_symbols`). When false the UI
    /// falls back to free-text entry validated by the first fetch.
    pub searchable: bool,
    /// Non-secret settings this provider needs on every connector (an IB Gateway host and
    /// port, say). Empty for the REST providers, whose only variable is the key. Values
    /// are stored in the clear on `histdata_connectors.config` and reach the connector
    /// through the same map as the credentials.
    pub config_fields: &'static [ConfigField],
    /// Whether `test` says something useful. A REST provider fails loudly on the first
    /// fetch; a socket provider needs a preflight, because "nothing came back" has half a
    /// dozen distinct causes the user has to fix in a different application.
    pub testable: bool,
    /// Fundamentals data families this provider serves (`macro`, `statements`, `filings`,
    /// `insiders`, `transcripts`, ...). Empty for a market-data-only provider. A provider
    /// with no `asset_types` serves fundamentals only and is granted to that module alone.
    pub fundamentals: &'static [&'static str],
    /// Asset types this provider can stream live, empty when it has no live feed. Live is
    /// not the same reach as history: Alpaca downloads daily equity bars but streams
    /// minute ones, and Massive's futures live on a different service entirely.
    pub stream_asset_types: &'static [&'static str],
    /// Timeframes the live feed can serve. A provider that publishes minute bars can fold
    /// them into any intraday period, but a **daily** candle is a session rather than 1440
    /// epoch-aligned minutes, so it is refused rather than approximated: a live daily bar
    /// built that way would disagree with the one the download stores.
    pub stream_timeframes: &'static [&'static str],
    /// One line on what live costs with this provider — the plan, the entitlement or the
    /// subscription it needs. Shown next to the live control, because an empty live chart
    /// is nearly always an entitlement rather than a fault.
    pub stream_note: &'static str,
}

/// One non-secret setting a provider needs, as the connector form should render it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct ConfigField {
    /// Key in `histdata_connectors.config` and in the map the connector reads.
    pub name: &'static str,
    /// English label. The frontend translates `connectors.field.<name>` when it has one.
    pub label: &'static str,
    pub placeholder: &'static str,
    /// `text`, `number` or `json`: the input type, and how the value is stored. A `json`
    /// field is a multi-line text holding a JSON document (a custom source's column mapping),
    /// stored as that text.
    pub kind: &'static str,
    /// A connector cannot run without it.
    pub required: bool,
    /// One line under the field.
    pub help: &'static str,
}

/// One page of bars plus whether more remain after `next_from`.
pub struct Chunk {
    pub bars: Vec<Bar>,
    /// Bid/ask for the same bars, from the providers that publish both sides. Empty
    /// everywhere else; written after `bars`, onto the rows they key to.
    pub quotes: Vec<QuoteBar>,
}

impl Chunk {
    pub fn of(bars: Vec<Bar>) -> Chunk {
        Chunk { bars, quotes: Vec::new() }
    }
}

/// A bid series and an ask series of the same bars, joined into quotes. A bar one side lacks is
/// dropped: half a quote prices nothing.
pub(crate) fn join_sides(bid: &[Bar], ask: &[Bar]) -> Vec<QuoteBar> {
    let asks: HashMap<OffsetDateTime, &Bar> = ask.iter().map(|b| (b.ts, b)).collect();
    bid.iter()
        .filter_map(|b| {
            let a = asks.get(&b.ts)?;
            Some(QuoteBar {
                ts: b.ts,
                quote: otw_store::histdata::Quote {
                    bid_open: b.open,
                    bid_high: b.high,
                    bid_low: b.low,
                    bid_close: b.close,
                    ask_open: a.open,
                    ask_high: a.high,
                    ask_low: a.low,
                    ask_close: a.close,
                },
            })
        })
        .collect()
}

/// How a provider can give a past bar's bid and ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteHistory {
    /// No historical bid/ask: fills fall back to the spread.
    None,
    /// Bid and ask candles, a page of bars per request.
    Candles,
    /// Individual quotes: the bid/ask in force at a moment, one request per moment.
    Ticks,
}

/// One instrument a provider serves, as returned by a symbol lookup.
#[derive(Debug, Clone, Serialize)]
pub struct SymbolHit {
    /// Symbol in the provider's own format — what goes into `ticker`.
    pub symbol: String,
    /// Human name ("Bitcoin / TetherUS", "Apple Inc."); empty when the provider has none.
    pub name: String,
    /// Which of the provider's asset types this instrument belongs to.
    pub asset_type: String,
    /// Exchange/market label when the provider reports one.
    pub exchange: String,
}

/// A live connector: capability metadata + the fetch primitive.
#[async_trait::async_trait]
pub trait Connector: Send + Sync {
    fn capability(&self) -> &'static Capability;

    /// Fetch bars for `[from, to)` at `timeframe`, starting at `from`. Connectors return up
    /// to `max_bars_per_req` bars; the worker advances `from` and calls again until `to`.
    /// `secrets` holds decrypted credentials (may be empty for keyless providers).
    async fn fetch_chunk(
        &self,
        client: &reqwest::Client,
        secrets: &HashMap<String, String>,
        ticker: &str,
        asset_type: &str,
        timeframe: &str,
        from: OffsetDateTime,
        to: OffsetDateTime,
    ) -> Result<Chunk>;

    /// [`Self::fetch_chunk`] plus the period still running, when the venue serves it. For the
    /// live seed only: a fold adopts that bar as the period in progress instead of starting
    /// from the first tick after connect. Never stored as it comes.
    #[allow(clippy::too_many_arguments)]
    async fn fetch_seed(
        &self,
        client: &reqwest::Client,
        secrets: &HashMap<String, String>,
        ticker: &str,
        asset_type: &str,
        timeframe: &str,
        from: OffsetDateTime,
        to: OffsetDateTime,
    ) -> Result<Chunk> {
        self.fetch_chunk(client, secrets, ticker, asset_type, timeframe, from, to).await
    }

    /// Look instruments up by free text. `asset_type` empty means "any this provider serves".
    /// Providers without a search endpoint keep the default and are reported as such — their
    /// symbols are typed by hand and validated by the first fetch.
    async fn search_symbols(
        &self,
        _client: &reqwest::Client,
        _secrets: &HashMap<String, String>,
        _query: &str,
        _asset_type: &str,
        _limit: usize,
    ) -> Result<Vec<SymbolHit>> {
        Err(anyhow!(
            "{} has no symbol search — type the symbol as the provider spells it",
            self.capability().label
        ))
    }

    /// Check a connector's non-secret settings before they are stored. Providers with no
    /// `config_fields` have nothing to check; the required-field pass is the API's.
    fn validate_config(&self, _config: &HashMap<String, String>) -> Result<()> {
        Ok(())
    }

    /// Whether the provider cuts its intraday bars on the UTC grid and opens each session with
    /// a short bar off it (Interactive Brokers). That bar ends at the next grid point
    /// ([`crate::timeframe::Timeframe::closes_on_utc_grid`]). False for a provider whose
    /// off-grid bars are full periods (Yahoo's hours start at :30).
    fn intraday_on_utc_grid(&self) -> bool {
        false
    }

    /// How this provider gives a past bar's bid and ask for `asset_type`.
    fn quote_history(&self, _asset_type: &str) -> QuoteHistory {
        QuoteHistory::None
    }

    /// Bid and ask candles for `[from, to)` ([`QuoteHistory::Candles`]).
    #[allow(clippy::too_many_arguments)]
    async fn fetch_quote_bars(
        &self,
        _client: &reqwest::Client,
        _secrets: &HashMap<String, String>,
        _ticker: &str,
        _asset_type: &str,
        _timeframe: &str,
        _from: OffsetDateTime,
        _to: OffsetDateTime,
    ) -> Result<Vec<QuoteBar>> {
        Err(anyhow!("{} publishes no historical bid/ask", self.capability().label))
    }

    /// The bid and ask in force at `at` ([`QuoteHistory::Ticks`]): the first quote at or after
    /// it, or with `before`, the last one before it. None = no quote in reach.
    async fn quote_at(
        &self,
        _client: &reqwest::Client,
        _secrets: &HashMap<String, String>,
        _ticker: &str,
        _asset_type: &str,
        _at: OffsetDateTime,
        _before: bool,
    ) -> Result<Option<(f64, f64)>> {
        Err(anyhow!("{} publishes no historical quotes", self.capability().label))
    }

    /// The best bid and ask right now, for a fill priced the moment it triggers live.
    async fn best_quote(
        &self,
        _client: &reqwest::Client,
        _secrets: &HashMap<String, String>,
        _ticker: &str,
        _asset_type: &str,
    ) -> Result<(f64, f64)> {
        Err(anyhow!("{} gives no live bid/ask", self.capability().label))
    }

    /// The continuous series a dated futures contract belongs to, and when the contract's own
    /// bars start, so a chart reaching further back can be served from it
    /// ([`continuous::junction`]). `None` (the default): not a dated future, or this provider
    /// serves no continuous series.
    async fn continuous_of(
        &self,
        _client: &reqwest::Client,
        _secrets: &HashMap<String, String>,
        _ticker: &str,
        _asset_type: &str,
    ) -> Result<Option<continuous::Continuous>> {
        Ok(None)
    }

    /// Reach the provider and report what answered, or fail with a message naming what to
    /// fix. Only for connectors that declare `testable`.
    async fn test(
        &self,
        _client: &reqwest::Client,
        _secrets: &HashMap<String, String>,
    ) -> Result<String> {
        Err(anyhow!("{} has no connection test", self.capability().label))
    }

    /// [`Self::test`] plus what the test read, for a connector that can show it (the parsed
    /// sample bars of a custom source). None everywhere else.
    async fn test_sample(
        &self,
        client: &reqwest::Client,
        secrets: &HashMap<String, String>,
    ) -> Result<(String, Option<serde_json::Value>)> {
        self.test(client, secrets).await.map(|detail| (detail, None))
    }
}

// ── Instrument-list cache ──────────────────────────────────────────────────────
//
// Exchanges that only expose "the whole universe" (Binance's exchangeInfo, Kraken's
// AssetPairs, Coinbase's products) answer one keystroke with a megabyte of JSON. Fetch
// that once per process and filter locally; the list changes on the scale of days.

const SYMBOLS_TTL: Duration = Duration::from_secs(6 * 3600);

/// Provider key → (fetched at, its whole instrument list).
type SymbolCache = HashMap<String, (Instant, Vec<SymbolHit>)>;

static SYMBOL_CACHE: Mutex<Option<SymbolCache>> = Mutex::new(None);

/// Cached full instrument list for `key`, or None when absent/stale.
pub(super) fn cached_symbols(key: &str) -> Option<Vec<SymbolHit>> {
    let guard = SYMBOL_CACHE.lock().ok()?;
    let map = guard.as_ref()?;
    let (at, hits) = map.get(key)?;
    (at.elapsed() < SYMBOLS_TTL).then(|| hits.clone())
}

pub(super) fn cache_symbols(key: &str, hits: &[SymbolHit]) {
    if let Ok(mut guard) = SYMBOL_CACHE.lock() {
        guard
            .get_or_insert_with(SymbolCache::new)
            .insert(key.to_string(), (Instant::now(), hits.to_vec()));
    }
}

/// Drop a provider's cached list (tests comparing two connectors on one provider key).
#[cfg(test)]
pub(super) fn forget_symbols(key: &str) {
    if let Ok(mut guard) = SYMBOL_CACHE.lock() {
        if let Some(m) = guard.as_mut() {
            m.remove(key);
        }
    }
}

/// Rank a provider's full instrument list against a query: exact symbol first, then
/// prefix, then any substring of symbol or name. Empty query keeps the provider's order.
pub(super) fn filter_symbols(all: &[SymbolHit], query: &str, limit: usize) -> Vec<SymbolHit> {
    let q = query.trim().to_ascii_uppercase();
    if q.is_empty() {
        return all.iter().take(limit).cloned().collect();
    }
    let mut scored: Vec<(u8, &SymbolHit)> = all
        .iter()
        .filter_map(|h| {
            let sym = h.symbol.to_ascii_uppercase();
            let name = h.name.to_ascii_uppercase();
            let rank = if sym == q {
                0
            } else if sym.starts_with(&q) {
                1
            } else if sym.contains(&q) {
                2
            } else if name.contains(&q) {
                3
            } else {
                return None;
            };
            Some((rank, h))
        })
        .collect();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.symbol.cmp(&b.1.symbol)));
    scored.into_iter().take(limit).map(|(_, h)| h.clone()).collect()
}

/// All providers' capabilities, for the settings/download UI: the static providers, each
/// config-driven kind's template, and every connector minted from a kind (each its own
/// provider id). The create form lists the first two only.
pub fn capabilities() -> Vec<&'static Capability> {
    all_connectors().iter().map(|c| c.capability()).collect()
}

fn all_connectors() -> Vec<Box<dyn Connector>> {
    let mut all = static_connectors();
    all.extend(kinds::templates());
    all.extend(kinds::instances());
    all
}

/// The providers written in Rust, whose behaviour does not depend on a connector row.
fn static_connectors() -> Vec<Box<dyn Connector>> {
    // A venue whose capabilities do not parse is left out; its provider test makes that a
    // build failure.
    let native: Vec<Option<Box<dyn Connector>>> = vec![
        native::binance().map(|c| Box::new(c) as Box<dyn Connector>),
        native::binance_futures().map(|c| Box::new(c) as Box<dyn Connector>),
        native::bitget().map(|c| Box::new(c) as Box<dyn Connector>),
        native::bybit().map(|c| Box::new(c) as Box<dyn Connector>),
        native::bybit_eu().map(|c| Box::new(c) as Box<dyn Connector>),
        native::coinbase().map(|c| Box::new(c) as Box<dyn Connector>),
        native::kraken().map(|c| Box::new(c) as Box<dyn Connector>),
        native::gateio().map(|c| Box::new(c) as Box<dyn Connector>),
        native::kucoin().map(|c| Box::new(c) as Box<dyn Connector>),
        native::kucoin_futures().map(|c| Box::new(c) as Box<dyn Connector>),
        native::mexc().map(|c| Box::new(c) as Box<dyn Connector>),
        native::bitfinex().map(|c| Box::new(c) as Box<dyn Connector>),
        native::deribit().map(|c| Box::new(c) as Box<dyn Connector>),
        native::alphavantage().map(|c| Box::new(c) as Box<dyn Connector>),
        native::eodhd().map(|c| Box::new(c) as Box<dyn Connector>),
        native::yahoo().map(|c| Box::new(c) as Box<dyn Connector>),
        native::alpaca().map(|c| Box::new(c) as Box<dyn Connector>),
        native::massive().map(|c| Box::new(c) as Box<dyn Connector>),
        native::ibkr().map(|c| Box::new(c) as Box<dyn Connector>),
        native::oanda().map(|c| Box::new(c) as Box<dyn Connector>),
        native::okx().map(|c| Box::new(c) as Box<dyn Connector>),
        native::tradestation().map(|c| Box::new(c) as Box<dyn Connector>),
        native::forexcom().map(|c| Box::new(c) as Box<dyn Connector>),
        native::capitalcom().map(|c| Box::new(c) as Box<dyn Connector>),
    ];
    let mut all: Vec<Box<dyn Connector>> = native.into_iter().flatten().collect();
    all.extend(crate::fundamentals::connectors());
    all
}

/// The reserved provider id of a series that came from a file instead of a provider.
///
/// It is not a connector and never will be: there is no account behind it, nothing to
/// fetch and nothing to append. Keeping it in the same namespace is what lets every
/// reader that works on stored bars (backtests, journal enrichment, the portfolio's
/// factor proxies) find an imported series without knowing it was imported, while
/// [`connector_for`] refuses it loudly the moment something tries to download it.
pub const IMPORT_PROVIDER: &str = "import";

/// Look up a connector by provider id. A connector minted from a config-driven kind is found
/// through the kinds registry, which holds its row's settings ([`kinds`]).
pub fn connector_for(provider: &str) -> Result<Box<dyn Connector>> {
    if provider == IMPORT_PROVIDER {
        return Err(anyhow!(
            "this series was imported from a file, so there is no provider to fetch it from: \
             import an updated file to extend it"
        ));
    }
    if kinds::kind_of(provider).is_some() {
        return kinds::connector_for(provider);
    }
    static_connectors()
        .into_iter()
        .find(|c| c.capability().provider == provider)
        .ok_or_else(|| anyhow!("unknown provider: {provider}"))
}

/// Look up the connector a stored row describes. A config-driven kind is built from the row's
/// own settings (and the registry refreshed with them); a static provider is the same as
/// [`connector_for`].
pub fn connector_for_row(row: &otw_store::connectors::ConnectorRow) -> Result<Box<dyn Connector>> {
    connector_for_config(&row.provider, &row.name, &row.config)
}

/// [`connector_for_row`] from its parts: a provider id, the connector's name and its settings.
pub fn connector_for_config(provider: &str, name: &str, config: &serde_json::Value) -> Result<Box<dyn Connector>> {
    if kinds::is_instance(provider) {
        kinds::register(provider, name, config);
        return kinds::build(provider, name, kinds::config_map(config));
    }
    connector_for(provider)
}

/// Validate a download request against the provider's capability matrix. Returns the
/// capability on success so the caller can reuse its `max_bars_per_req`, etc.
pub fn validate_request(
    provider: &str,
    asset_type: &str,
    timeframe: &str,
) -> Result<&'static Capability> {
    let cap = connector_for(provider)?.capability();
    if !cap.asset_types.contains(&asset_type) {
        return Err(anyhow!("{} does not support asset type {asset_type}", cap.label));
    }
    if !cap.timeframes.contains(&timeframe) {
        return Err(anyhow!("{} does not support timeframe {timeframe}", cap.label));
    }
    Ok(cap)
}

/// Percent-encode one query value, the strict way (RFC 3986 unreserved set only).
///
/// Shared by the keyed connectors: a signed request signs the string it sends, so the
/// encoding and the signature must not disagree about what a symbol looks like.
pub(crate) fn enc(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(TIMEOUT)
        .user_agent("OpenTraderWorld/histdata")
        .build()
        .map_err(|e| anyhow!("building histdata http client: {e}"))
}

/// An option contract parsed from the canonical OCC symbol the download form submits.
///
/// The UI collects underlying / expiry / call-put / strike separately (the convention every
/// broker uses) and joins them into the OCC form `UND[YYMMDD][C|P][strike*1000, 8 digits]`,
/// e.g. `SPY251219C00650000`. Connectors take this apart and re-emit whatever wire format
/// their provider wants (Polygon prefixes `O:`, Alpaca uses the bare OCC string). An
/// incoming symbol may already carry an `O:` prefix (append jobs replay the stored ticker);
/// we strip it before parsing so both paths normalize to the same struct.
pub struct OptionContract {
    pub underlying: String,
    /// Expiry as `YYMMDD`.
    pub yymmdd: String,
    /// `'C'` or `'P'`.
    pub cp: char,
    /// Strike × 1000, zero-padded to 8 digits (OCC encoding).
    pub strike8: String,
}

impl OptionContract {
    /// The bare OCC symbol with no vendor prefix, e.g. `SPY251219C00650000`.
    pub fn occ(&self) -> String {
        format!("{}{}{}{}", self.underlying, self.yymmdd, self.cp, self.strike8)
    }
}

/// Parse an OCC option symbol (with or without a leading `O:`). Rejects anything that isn't a
/// well-formed contract so a hand-typed / malformed ticker fails fast with a clear message
/// rather than 404ing at the provider.
pub fn parse_option_symbol(sym: &str) -> Result<OptionContract> {
    let s = sym.trim();
    let s = s.strip_prefix("O:").or_else(|| s.strip_prefix("o:")).unwrap_or(s);
    // The fixed tail is always 15 chars: 6 (date) + 1 (C/P) + 8 (strike). The underlying is
    // whatever precedes it (1–6 chars).
    if s.len() < 16 {
        return Err(anyhow!("not a valid option symbol: {sym}"));
    }
    let (underlying, tail) = s.split_at(s.len() - 15);
    let (yymmdd, rest) = tail.split_at(6);
    let cp = rest.as_bytes()[0].to_ascii_uppercase() as char;
    let strike8 = &rest[1..];
    if underlying.is_empty()
        || !underlying.chars().all(|c| c.is_ascii_alphanumeric())
        || !yymmdd.chars().all(|c| c.is_ascii_digit())
        || !matches!(cp, 'C' | 'P')
        || strike8.len() != 8
        || !strike8.chars().all(|c| c.is_ascii_digit())
    {
        return Err(anyhow!("not a valid option symbol: {sym}"));
    }
    Ok(OptionContract {
        underlying: underlying.to_ascii_uppercase(),
        yymmdd: yymmdd.to_string(),
        cp,
        strike8: strike8.to_string(),
    })
}

/// The timeframes the download pipeline supports. Deliberately a closed list: the arithmetic
/// below would happily size a `2h` window that no provider mapping knows how to request.
pub const SUPPORTED_TIMEFRAMES: [&str; 7] = ["1m", "5m", "15m", "1h", "4h", "1d", "1w"];

/// Helper: seconds in one canonical timeframe (used for paging windows). The length itself
/// comes from [`crate::timeframe::Timeframe`], which is the single source for timeframe
/// arithmetic; this only guards the closed list above.
/// The bars of `chunk` whose period has ended by `now`, with the quotes of those bars only. A
/// provider answers a request reaching `now` with the period still running too: stored, that
/// bar's high, low, close and volume would be a fragment, and later appends start after it.
pub fn closed_only(chunk: Chunk, provider: &str, timeframe: &str, now: OffsetDateTime) -> Chunk {
    let Ok(tf) = crate::timeframe::Timeframe::parse(timeframe) else { return chunk };
    let grid = on_utc_grid(provider);
    let closed = |ts: OffsetDateTime| bar_end(grid, tf, ts) <= now;
    Chunk {
        bars: chunk.bars.into_iter().filter(|b| closed(b.ts)).collect(),
        quotes: chunk.quotes.into_iter().filter(|q| closed(q.ts)).collect(),
    }
}

/// How long after its close a provider may still revise a bar. Binance's REST klines trail the
/// trades by up to a few seconds, and a robot reads the bar the moment it closes: measured
/// 2026-11-16, 70 to 90 % of the 1m bars read within half a second of their close carried a
/// close (sometimes a high or a low) the venue changed after.
pub const SETTLE: time::Duration = time::Duration::seconds(30);

/// Whether the last stored bar of a dataset may be a fragment: it was written before its period
/// ended, or so soon after that the provider may still have been revising it ([`SETTLE`]). An
/// append or a top-up then reads it again instead of starting after it.
pub fn last_bar_unsettled(provider: &str, timeframe: &str, last: OffsetDateTime, written: OffsetDateTime) -> bool {
    crate::timeframe::Timeframe::parse(timeframe).is_ok_and(|tf| written < bar_end(on_utc_grid(provider), tf, last) + SETTLE)
}

/// Whether `provider` cuts its intraday bars on the UTC grid ([`Connector::intraday_on_utc_grid`]).
pub fn on_utc_grid(provider: &str) -> bool {
    connector_for(provider).is_ok_and(|c| c.intraday_on_utc_grid())
}

/// When a bar stamped `ts` ends: at the next grid point for a provider on the UTC grid
/// (`grid`, from [`on_utc_grid`]), a full period after its stamp otherwise.
pub fn bar_end(grid: bool, tf: crate::timeframe::Timeframe, ts: OffsetDateTime) -> OffsetDateTime {
    if grid {
        tf.closes_on_utc_grid(ts)
    } else {
        tf.closes_at(ts)
    }
}

pub fn timeframe_secs(tf: &str) -> Result<i64> {
    if !SUPPORTED_TIMEFRAMES.contains(&tf) {
        return Err(anyhow!("unknown timeframe {tf}"));
    }
    crate::timeframe::Timeframe::parse(tf)?
        .secs()
        .ok_or_else(|| anyhow!("timeframe {tf} has no fixed length"))
}

/// GET a Massive endpoint and validate its envelope. A served response carries status OK or
/// DELAYED (free tier is delayed); anything else — ERROR (bad request), NOT_AUTHORIZED (window
/// outside the plan's history depth) — carries a human `message`/`error` we surface so the job
/// fails with the real reason rather than looking like an empty range. Returns the parsed body.
pub(crate) async fn massive_get(client: &reqwest::Client, url: &str) -> Result<serde_json::Value> {
    // error_for_status() keeps a 429 (free-tier over-limit) as a retryable reqwest error so the
    // worker backs off rather than treating it as a permanent failure.
    // The key rides in the query string, and a reqwest error prints its URL: strip it, or the
    // key ends up in a job error, a chart message or an MCP answer.
    use anyhow::Context;
    use serde_json::Value;
    let body: Value = crate::rate::send("massive", client.get(url))
        .await
        .map_err(|e| e.without_url())
        .context("massive request")?
        .error_for_status()
        .map_err(|e| e.without_url())
        .context("massive status")?
        .json()
        .await
        .context("massive decode")?;
    let status = body.get("status").and_then(Value::as_str).unwrap_or("");
    if !status.eq_ignore_ascii_case("OK") && !status.eq_ignore_ascii_case("DELAYED") {
        let msg = body.get("message").or_else(|| body.get("error")).and_then(Value::as_str)
            .unwrap_or("request failed");
        // Some over-limit conditions arrive as an ERROR envelope rather than a 429.
        if msg.to_ascii_lowercase().contains("exceeded") || status.eq_ignore_ascii_case("ERROR")
            && msg.to_ascii_lowercase().contains("limit")
        {
            crate::rate::note_limited("massive", url, msg);
        }
        return Err(anyhow!("massive ({status}): {msg}"));
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> OffsetDateTime {
        OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339).unwrap()
    }

    fn bar_at(ts: &str) -> Bar {
        Bar { ts: at(ts), open: 1.0, high: 1.0, low: 1.0, close: 1.0, volume: 0.0, adj_open: None, adj_high: None, adj_low: None, adj_close: None }
    }

    /// #18/#19 of the lookahead audit: the running period is dropped before a write, the weekly
    /// one included on a Friday (the epoch grid would call it closed since Thursday).
    #[test]
    fn a_running_period_is_never_stored() {
        let friday = at("2024-01-12T10:30:00Z");
        let weeks = closed_only(Chunk::of(vec![bar_at("2024-01-01T00:00:00Z"), bar_at("2024-01-08T00:00:00Z")]), "binance", "1w", friday);
        assert_eq!(weeks.bars.len(), 1);
        let hours = closed_only(Chunk::of(vec![bar_at("2024-01-12T09:00:00Z"), bar_at("2024-01-12T10:00:00Z")]), "binance", "1h", friday);
        assert_eq!(hours.bars.len(), 1);
        // Written at 10:30 for the 10:00 hour: a fragment, read again on the next append.
        assert!(last_bar_unsettled("binance", "1h", at("2024-01-12T10:00:00Z"), friday));
        assert!(!last_bar_unsettled("binance", "1h", at("2024-01-12T09:00:00Z"), friday));
        // Written half a second after its close: the provider may still revise it.
        assert!(last_bar_unsettled("binance", "1m", at("2024-01-12T10:29:00Z"), at("2024-01-12T10:30:00.500Z")));
        assert!(!last_bar_unsettled("binance", "1m", at("2024-01-12T10:29:00Z"), at("2024-01-12T10:30:31Z")));
    }

    /// Interactive Brokers' ES 4h, read 2026-12-09: the session opens with a bar at 23:00 UTC
    /// that ends at midnight. At 00:00 it is closed and stored; Yahoo's hour stamped 15:30 is a
    /// full period and still runs at 16:00.
    #[test]
    fn a_session_opening_bar_on_the_utc_grid_is_closed_at_the_grid_point() {
        assert!(on_utc_grid("ibkr") && !on_utc_grid("yahoo") && !on_utc_grid("binance"));
        let midnight = at("2026-12-09T00:00:00Z");
        let es = vec![bar_at("2026-12-08T20:00:00Z"), bar_at("2026-12-08T23:00:00Z"), bar_at("2026-12-09T00:00:00Z")];
        let ib = closed_only(Chunk::of(es.clone()), "ibkr", "4h", midnight);
        assert_eq!(ib.bars.iter().map(|b| b.ts).collect::<Vec<_>>(), vec![at("2026-12-08T20:00:00Z"), at("2026-12-08T23:00:00Z")]);
        assert!(!last_bar_unsettled("ibkr", "4h", at("2026-12-08T23:00:00Z"), at("2026-12-09T00:00:31Z")));
        // The same stamps from a provider off the grid: 23:00 runs until 03:00.
        assert_eq!(closed_only(Chunk::of(es), "binance", "4h", midnight).bars.len(), 1);
        let yahoo = closed_only(Chunk::of(vec![bar_at("2026-12-09T14:30:00Z"), bar_at("2026-12-09T15:30:00Z")]), "yahoo", "1h", at("2026-12-09T16:00:00Z"));
        assert_eq!(yahoo.bars.len(), 1);
    }

    /// A provider id is stored on every dataset and every connector row, so two connectors
    /// answering to one id would hand each other's data to the same rows.
    #[test]
    fn every_provider_id_is_its_own() {
        let mut seen: Vec<&str> = Vec::new();
        for cap in capabilities() {
            assert!(!cap.provider.is_empty(), "{}: a provider needs an id", cap.label);
            assert!(
                !seen.contains(&cap.provider),
                "two connectors answer to the provider id {}",
                cap.provider
            );
            assert_ne!(
                cap.provider, IMPORT_PROVIDER,
                "the import id is reserved for series that came from a file"
            );
            // A kind's template serves nothing until a connector is made from it.
            if kinds::is_template(cap.provider) {
                seen.push(cap.provider);
                continue;
            }
            // Bars, or fundamentals: a provider that serves neither is a dead entry.
            let bars = !cap.timeframes.is_empty() && !cap.asset_types.is_empty();
            assert!(
                bars || !cap.fundamentals.is_empty(),
                "{}: says nothing about what it can download",
                cap.provider
            );
            seen.push(cap.provider);
        }
    }

    fn hit(symbol: &str, name: &str) -> SymbolHit {
        SymbolHit {
            symbol: symbol.into(),
            name: name.into(),
            asset_type: "crypto".into(),
            exchange: "X".into(),
        }
    }

    #[test]
    fn symbol_ranking_puts_the_exact_match_first() {
        let all = vec![
            hit("WBTCUSDT", "Wrapped BTC"),
            hit("BTCUSDT", "Bitcoin/TetherUS"),
            hit("BTCUSDC", "Bitcoin/USDC"),
            hit("ETHUSDT", "Ether/TetherUS"),
        ];
        let out = filter_symbols(&all, "btcusdt", 10);
        assert_eq!(out[0].symbol, "BTCUSDT"); // exact
        assert_eq!(out[1].symbol, "WBTCUSDT"); // substring
        assert_eq!(out.len(), 2);
        // Prefix beats substring, and a name-only match still shows up.
        let out = filter_symbols(&all, "BTC", 10);
        assert_eq!(out[0].symbol, "BTCUSDC");
        assert_eq!(out[1].symbol, "BTCUSDT");
        assert_eq!(out[2].symbol, "WBTCUSDT");
        // A name-only match (the symbol says nothing about "wrapped").
        let out = filter_symbols(&all, "wrapped", 10);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].symbol, "WBTCUSDT");
        // No query = the provider's own order, capped.
        assert_eq!(filter_symbols(&all, "  ", 2).len(), 2);
    }

    #[test]
    fn parses_occ_symbols() {
        let c = parse_option_symbol("SPY251219C00650000").unwrap();
        assert_eq!(c.underlying, "SPY");
        assert_eq!(c.yymmdd, "251219");
        assert_eq!(c.cp, 'C');
        assert_eq!(c.strike8, "00650000");
        assert_eq!(c.occ(), "SPY251219C00650000");
        // O: prefix (from a replayed append job) is stripped and normalized identically.
        assert_eq!(parse_option_symbol("O:SPY251219C00650000").unwrap().occ(), "SPY251219C00650000");
        // Single-letter underlying, put.
        assert_eq!(parse_option_symbol("F260116P00012500").unwrap().cp, 'P');
    }

    #[test]
    fn rejects_bad_option_symbols() {
        for bad in ["AAPL", "", "SPY251219X00650000", "SPY2512C00650000", "SPY251219C0065000"] {
            assert!(parse_option_symbol(bad).is_err(), "should reject {bad}");
        }
    }
}
