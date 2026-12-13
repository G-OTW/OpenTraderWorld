//! MEXC accounts, read only, one book per adapter.
//!
//!   - Spot: balances and the key's trade permission from `/api/v3/account`, open orders of
//!     every pair (no symbol, as ccxt asks them), fills per named pair. `myTrades` answers
//!     one pair at a time, the last month only, at most 100 rows and with no cursor: a
//!     slice whose page comes back full is asked again at half the width before anything of
//!     it is kept, down to a second; a quiet slice lets the next one widen again, up to a
//!     week.
//!   - Futures (contracts settled in their quote coin): the futures assets, open positions,
//!     open orders by page, fills per named contract over 30-day slices (the venue allows
//!     90), each paged (`order_deals/v3`, the path the futures docs name).
//!
//! A broker account names spot pairs (`BTCUSDT`) and contracts (`BTC_USDT`) in one list;
//! each book reads the names spelled its way and leaves the others to the other book.
//! Futures orders and positions are read in the base coin, as the order path states them: the
//! venue counts contracts, so the read first takes the contract list and multiplies each row by
//! its contract's `contractSize`; a row whose contract size is not known is an error, never a
//! guess. Futures fills too, as the order path reads them.

use std::collections::HashMap;

use otw_connector_model::{
    AccountItems, AccountKind, AccountSummary, Balance, Command, ConnectorError, CorrId, Decimal, Envelope, ErrorKind, Event, Fill, InstrumentId,
    Mapped, Money, Order, Position, PositionRisk, Price, Qty, Side, TimeRange,
};
use otw_connector_sdk::parse::{ts_millis, Int, OptDec};
use otw_connector_sdk::{HttpRequest, MapCtx, NativeRequest};
use serde::Deserialize;

use super::trade::{cond_rows, CondList};
use super::{Book, Data, FUT, REST};

const SPOT_FILL_PAGE: usize = 100;
const FUT_PAGE: usize = 100;
/// Spot fill slices, widest and narrowest, in milliseconds.
const MAX_SPAN: i64 = 7 * 86_400_000;
const MIN_SPAN: i64 = 1_000;
/// Futures fill slices: the venue takes 90 days per call.
const FUT_SPAN: i64 = 30 * 86_400_000;
const MAX_PAGES: u32 = 2_000;

pub enum Pending {
    Summary,
    Balances,
    SpotOrders,
    Positions,
    FuturesOrders { page: u32 },
    /// One list of working conditional orders placed elsewhere (plan, stop, trailing), read
    /// after the plain ones.
    FuturesCond { list: CondList, page: u32 },
    Fills { symbols: Vec<InstrumentId>, cur: Cursor, range: TimeRange },
}

/// Where a fill walk stands: the symbol, the slice's end (inclusive, ms), its width (spot)
/// or the page in it (futures), pages used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub idx: usize,
    pub slice_to: i64,
    pub span: i64,
    pub page: u32,
    pub pages: u32,
}

fn bad(c: &str) -> ConnectorError {
    ConnectorError::invalid(format!("bad cursor `{c}`"))
}

impl Cursor {
    fn first(range: &TimeRange, book: Book) -> Self {
        Cursor { idx: 0, slice_to: range.to.millis() - 1, span: if book == Book::Spot { MAX_SPAN } else { FUT_SPAN }, page: 1, pages: 0 }
    }

    fn encode(&self) -> String {
        format!("{}:{}:{}:{}:{}", self.idx, self.slice_to, self.span, self.page, self.pages)
    }

    fn parse(c: &str) -> Result<Self, ConnectorError> {
        let parts: Vec<&str> = c.split(':').collect();
        let [idx, to, span, page, pages] = parts.as_slice() else { return Err(bad(c)) };
        Ok(Cursor {
            idx: idx.parse().map_err(|_| bad(c))?,
            slice_to: to.parse().map_err(|_| bad(c))?,
            span: span.parse().map_err(|_| bad(c))?,
            page: page.parse().map_err(|_| bad(c))?,
            pages: pages.parse().map_err(|_| bad(c))?,
        })
    }

    fn slice_from(&self, from_ms: i64) -> i64 {
        (self.slice_to - self.span + 1).max(from_ms)
    }
}

fn signed(endpoint: &'static str, base: &'static str, path: &str, req_id: CorrId) -> HttpRequest {
    HttpRequest::get(endpoint, base, path, req_id).signed()
}

fn period(range: &Option<TimeRange>) -> Result<TimeRange, ConnectorError> {
    let range = range.ok_or_else(|| ConnectorError::invalid("a fill history needs a period"))?;
    if range.to.millis() <= range.from.millis() {
        return Err(ConnectorError::invalid("the period ends before it starts"));
    }
    Ok(range)
}

fn fills_request(book: Book, req_id: CorrId, symbols: &[InstrumentId], cur: &Cursor, range: &TimeRange) -> Result<HttpRequest, ConnectorError> {
    if cur.pages >= MAX_PAGES {
        return Err(ConnectorError::invalid(format!("this period holds more {} fills than one pull reads. Ask for a shorter period.", book.label())));
    }
    let symbol = symbols.get(cur.idx).ok_or_else(|| ConnectorError::invalid("cursor past the symbol list"))?;
    let from = cur.slice_from(range.from.millis());
    Ok(match book {
        Book::Spot => signed("myTrades", REST, "/api/v3/myTrades", req_id)
            .query("symbol", &symbol.native)
            .query("startTime", from)
            .query("endTime", cur.slice_to)
            .query("limit", SPOT_FILL_PAGE),
        Book::Futures => signed("orderDeals", FUT, "/api/v1/private/order/list/order_deals/v3", req_id)
            .query("symbol", &symbol.native)
            .query("start_time", from)
            .query("end_time", cur.slice_to)
            .query("page_num", cur.page)
            .query("page_size", FUT_PAGE),
    })
}

pub fn encode(book: Book, cmd: &Command, pending: &mut HashMap<CorrId, super::Pending>) -> Result<Vec<NativeRequest>, ConnectorError> {
    let Command::QueryAccount { req_id, kind, symbols, range, cursor, .. } = cmd else {
        return Err(ConnectorError::invalid("not an account command"));
    };
    let req_id = *req_id;
    let (req, p) = match (book, kind) {
        (Book::Spot, AccountKind::Summary) => (signed("account", REST, "/api/v3/account", req_id), Pending::Summary),
        (Book::Spot, AccountKind::Balances) => (signed("account", REST, "/api/v3/account", req_id), Pending::Balances),
        (Book::Spot, AccountKind::OpenOrders) => (signed("openOrders", REST, "/api/v3/openOrders", req_id), Pending::SpotOrders),
        (Book::Futures, AccountKind::Summary) => (signed("assets", FUT, "/api/v1/private/account/assets", req_id), Pending::Summary),
        (Book::Futures, AccountKind::Positions) => (signed("openPositions", FUT, "/api/v1/private/position/open_positions", req_id), Pending::Positions),
        // A cursor `plan:1` (`stop:`, `track0:`, `track1:`) walks the conditional lists after
        // the plain one.
        (Book::Futures, AccountKind::OpenOrders) if cursor.as_deref().is_some_and(|c| c.contains(':')) => {
            let c = cursor.as_deref().unwrap_or_default();
            let (word, page) = c.split_once(':').ok_or_else(|| bad(c))?;
            let list = CondList::of_word(word).ok_or_else(|| bad(c))?;
            let page = page.parse::<u32>().map_err(|_| bad(c))?;
            (list.request(page, req_id), Pending::FuturesCond { list, page })
        }
        (Book::Futures, AccountKind::OpenOrders) => {
            let page = match cursor {
                Some(c) => c.parse::<u32>().map_err(|_| bad(c))?,
                None => 1,
            };
            let h = signed("openOrders", FUT, "/api/v1/private/order/list/open_orders", req_id).query("page_num", page).query("page_size", FUT_PAGE);
            (h, Pending::FuturesOrders { page })
        }
        (_, AccountKind::Fills) => {
            let range = period(range)?;
            // The names spelled this book's way; the other book reads the rest.
            let mine: Vec<InstrumentId> = symbols.iter().filter(|s| book.owns(&s.native)).cloned().collect();
            if symbols.is_empty() {
                return Err(ConnectorError::invalid(format!(
                    "{} answers its trade history one instrument at a time. Name the pairs (BTCUSDT) or contracts (BTC_USDT) to pull.",
                    book.label()
                )));
            }
            if mine.is_empty() {
                return Ok(vec![]);
            }
            let cur = match cursor {
                Some(c) => Cursor::parse(c)?,
                None => Cursor::first(&range, book),
            };
            (fills_request(book, req_id, &mine, &cur, &range)?, Pending::Fills { symbols: mine, cur, range })
        }
        (b, k) => return Err(ConnectorError::unsupported(format!("{} has no {k:?}", b.label()))),
    };
    pending.insert(req_id, super::Pending::Account(p));
    Ok(vec![NativeRequest::Http(req)])
}

/// What to check when MEXC refuses the key.
/// The cursor of the conditional list after `list`, `None` after the last.
fn cond_after(list: CondList) -> Option<String> {
    list.next().map(|l| format!("{}:1", l.word()))
}

/// A list of working conditional orders the venue refused (a parameter it reads its own way,
/// a key without that read): read as empty, the walk goes on to the next list, so the plain
/// orders and the other lists are still shown. Any other refusal, or any other read: `None`.
pub fn cond_refused(p: &Pending, e: &ConnectorError, corr: CorrId, ctx: &MapCtx<'_>) -> Option<Vec<Envelope>> {
    let Pending::FuturesCond { list, .. } = p else { return None };
    if !matches!(e.kind, ErrorKind::InvalidRequest | ErrorKind::Permission) {
        return None;
    }
    tracing::warn!("mexc: the {} conditional order list was refused ({}), read as empty", list.word(), e.message);
    Some(vec![chunk(ctx, corr, AccountItems::Orders(Vec::new()), cond_after(*list))])
}

pub fn hint(book: Book, p: &Pending, e: ConnectorError) -> ConnectorError {
    let code = e.provider_code.as_deref().unwrap_or_default();
    let fix = match (e.kind, code, book) {
        (ErrorKind::Auth, "700006" | "406", _) => "The key is bound to IP addresses and this server is not one of them: add its address to the key, or remove the restriction.",
        (ErrorKind::Auth, "700003", _) | (ErrorKind::Auth, "513", _) => "This server's clock is off from MEXC's: set it right (NTP).",
        (ErrorKind::Auth, _, _) => "Check the key and its secret. A key without a bound IP address expires after 90 days.",
        (ErrorKind::Permission, _, Book::Spot) => "The key needs the spot Account read and Order read permissions.",
        (ErrorKind::Permission, _, Book::Futures) => "The key needs the futures Order and Position read permissions.",
        // Measured: the contract API answers an unknown key with code 500.
        (ErrorKind::Transient, "500", Book::Futures) if !matches!(p, Pending::Fills { .. }) => {
            "MEXC's futures API answers an unknown or mistyped key this way too: check the key if it persists."
        }
        _ => return e,
    };
    ConnectorError { message: format!("{}. {fix}", e.message), ..e }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpotAccount {
    #[serde(default)]
    can_trade: Option<bool>,
    #[serde(default)]
    account_type: Option<String>,
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default)]
    balances: Vec<SpotBalance>,
}

#[derive(Deserialize)]
struct SpotBalance {
    asset: String,
    #[serde(default)]
    free: OptDec,
    #[serde(default)]
    locked: OptDec,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpotOrder {
    symbol: String,
    #[serde(default)]
    order_id: Option<serde_json::Value>,
    #[serde(default)]
    price: OptDec,
    #[serde(default)]
    orig_qty: OptDec,
    #[serde(default)]
    executed_qty: OptDec,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    side: String,
    #[serde(default)]
    stop_price: OptDec,
    #[serde(default)]
    time: Option<Int>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpotTrade {
    symbol: String,
    #[serde(default)]
    id: Option<serde_json::Value>,
    #[serde(default)]
    order_id: Option<serde_json::Value>,
    #[serde(default)]
    price: OptDec,
    #[serde(default)]
    qty: OptDec,
    #[serde(default)]
    commission: OptDec,
    #[serde(default)]
    commission_asset: Option<String>,
    time: Int,
    #[serde(default)]
    is_buyer: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FutAsset {
    currency: String,
    #[serde(default)]
    equity: OptDec,
    #[serde(default)]
    unrealized: OptDec,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FutPosition {
    symbol: String,
    /// Contracts held.
    #[serde(default)]
    hold_vol: OptDec,
    /// 1 long, 2 short.
    #[serde(default)]
    position_type: Option<Int>,
    #[serde(default)]
    hold_avg_price: OptDec,
    /// 1 isolated, 2 cross.
    #[serde(default)]
    open_type: Option<Int>,
    #[serde(default)]
    liquidate_price: OptDec,
    #[serde(default)]
    leverage: OptDec,
    /// Funding of the position: positive received, negative paid (the docs' own words).
    #[serde(default)]
    hold_fee: OptDec,
}

impl FutPosition {
    /// What the row says of the position's risk. `marginRatio` is not read: the docs do not
    /// say which way round it is.
    fn risk(&self) -> PositionRisk {
        PositionRisk {
            liquidation_price: positive(self.liquidate_price),
            margin_ratio: None,
            funding: self.hold_fee.0.map(Money),
            leverage: positive(self.leverage).map(|l| l.0),
            margin_mode: match self.open_type.as_ref().map(|t| t.0) {
                Some(1) => Some("isolated".into()),
                Some(2) => Some("cross".into()),
                _ => None,
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FutOrder {
    symbol: String,
    #[serde(default)]
    order_id: Option<serde_json::Value>,
    #[serde(default)]
    price: OptDec,
    /// Contracts.
    #[serde(default)]
    vol: OptDec,
    #[serde(default)]
    deal_vol: OptDec,
    /// 1 open long, 2 close short, 3 open short, 4 close long.
    #[serde(default)]
    side: Option<Int>,
    /// 1 limit, 2 post only, 3 IOC, 4 FOK, 5 market, 6 market to limit.
    #[serde(default)]
    order_type: Option<Int>,
    #[serde(default)]
    create_time: Option<Int>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FutDeal {
    symbol: String,
    #[serde(default)]
    id: Option<serde_json::Value>,
    #[serde(default)]
    order_id: Option<serde_json::Value>,
    #[serde(default)]
    side: Option<Int>,
    /// Contracts.
    #[serde(default)]
    vol: OptDec,
    #[serde(default)]
    price: OptDec,
    #[serde(default)]
    fee: OptDec,
    #[serde(default)]
    fee_currency: Option<String>,
    timestamp: Int,
}

/// An id MEXC writes as a number on one endpoint and a string on another.
fn id_of(v: &Option<serde_json::Value>) -> String {
    match v {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn env(ctx: &MapCtx<'_>, corr: CorrId, event: Event) -> Envelope {
    Envelope::new(ctx.connector.clone(), Some(corr), ctx.received_ts, event)
}

fn chunk(ctx: &MapCtx<'_>, corr: CorrId, items: AccountItems, next: Option<String>) -> Envelope {
    let done = next.is_none();
    env(ctx, corr, Event::AccountChunk { items, next_cursor: next, done })
}

fn decode_err(what: &str, e: serde_json::Error) -> ConnectorError {
    ConnectorError::decode(format!("mexc {what}: {e}"))
}

fn side(raw: &str) -> Mapped<Side> {
    match raw.to_ascii_uppercase().as_str() {
        "BUY" => Mapped::Known(Side::Buy),
        "SELL" => Mapped::Known(Side::Sell),
        _ => otw_connector_sdk::enums::unknown("mexc", "side", raw),
    }
}

/// A futures side: opening a long and closing a short buy, the other two sell.
fn fut_side(v: Option<Int>) -> Mapped<Side> {
    match v.map(|v| v.0) {
        Some(1 | 2) => Mapped::Known(Side::Buy),
        Some(3 | 4) => Mapped::Known(Side::Sell),
        other => otw_connector_sdk::enums::unknown("mexc", "futures side", &other.map(|v| v.to_string()).unwrap_or_default()),
    }
}

fn fut_order_type(v: Option<Int>) -> String {
    match v.map(|v| v.0) {
        Some(1) => "limit",
        Some(2) => "post only",
        Some(3) => "ioc",
        Some(4) => "fok",
        Some(5) => "market",
        Some(6) => "market to limit",
        _ => "",
    }
    .to_string()
}

fn positive(d: OptDec) -> Option<Price> {
    d.0.filter(|p| p.is_sign_positive() && !p.is_zero()).map(Price)
}

/// The quote of a contract name (`BTC_USDT`): what it settles in.
fn quote_of(contract: &str) -> Option<String> {
    contract.rsplit_once('_').map(|(_, q)| q.to_ascii_uppercase()).filter(|q| !q.is_empty())
}

/// The next step of a spot fill walk, from how full this page came back. `keep`: whether
/// this page's rows are kept (a full page of a slice wider than a second is not: the slice
/// is asked again at half the width).
fn next_spot(cur: Cursor, n: usize, from_ms: i64, symbols: usize) -> Result<(Option<Cursor>, bool), ConnectorError> {
    let pages = cur.pages + 1;
    if n >= SPOT_FILL_PAGE {
        if cur.span > MIN_SPAN {
            return Ok((Some(Cursor { span: (cur.span / 2).max(MIN_SPAN), pages, ..cur }), false));
        }
        // MEXC pages no further than this: more fills than that in one second would be lost.
        return Err(ConnectorError::invalid(format!(
            "MEXC answers {SPOT_FILL_PAGE} spot fills per call and had that many in one second; this period cannot be read over the API. Export it from the MEXC website."
        )));
    }
    let start = cur.slice_from(from_ms);
    if start > from_ms {
        let span = if n < SPOT_FILL_PAGE / 2 { (cur.span * 2).min(MAX_SPAN) } else { cur.span };
        return Ok((Some(Cursor { slice_to: start - 1, span, pages, ..cur }), true));
    }
    Ok((next_symbol(cur, pages, symbols, MAX_SPAN), true))
}

fn next_symbol(cur: Cursor, pages: u32, symbols: usize, span: i64) -> Option<Cursor> {
    (cur.idx + 1 < symbols).then_some(Cursor { idx: cur.idx + 1, slice_to: i64::MAX, span, page: 1, pages })
}

/// Base coin per contract (one on spot): the contract list just read, else the loaded
/// instruments. Unknown is an error naming the contract, never a guess.
fn size(book: Book, symbol: &str, sizes: &HashMap<String, Decimal>, ctx: &MapCtx<'_>) -> Result<Decimal, ConnectorError> {
    if book == Book::Spot {
        return Ok(Decimal::ONE);
    }
    sizes
        .get(symbol)
        .copied()
        .or_else(|| ctx.instruments.get(&InstrumentId::new(book.venue(), symbol)).map(|c| c.multiplier))
        .filter(|m| m.is_sign_positive() && !m.is_zero())
        .ok_or_else(|| ConnectorError::decode(format!("MEXC futures: the contract size of {symbol} is not in the contract list, so its contracts cannot be read in the coin")))
}

/// The fills answer's rows: a list (the doc's example), or a page object holding `resultList`
/// (the doc's field table).
fn deals(data: serde_json::Value) -> Result<Vec<FutDeal>, ConnectorError> {
    let rows = match data {
        serde_json::Value::Object(mut o) => o.remove("resultList").unwrap_or(serde_json::Value::Null),
        other => other,
    };
    if rows.is_null() {
        return Ok(Vec::new());
    }
    serde_json::from_value(rows).map_err(|e| decode_err("order deals", e))
}

pub fn decode(book: Book, p: Pending, corr: CorrId, body: &[u8], sizes: &HashMap<String, Decimal>, ctx: &MapCtx<'_>) -> Result<Vec<Envelope>, ConnectorError> {
    let venue = book.venue();
    let evs = match p {
        Pending::Summary if book == Book::Spot => {
            let a: SpotAccount = serde_json::from_slice(body).map_err(|e| decode_err("account", e))?;
            let held = a.balances.iter().filter(|b| b.free.0.unwrap_or_default() + b.locked.0.unwrap_or_default() > Decimal::ZERO).count();
            vec![env(
                ctx,
                corr,
                Event::AccountSummary(AccountSummary {
                    account_type: a.account_type,
                    permissions: a.permissions,
                    assets_held: u32::try_from(held).unwrap_or(u32::MAX),
                    can_trade: a.can_trade,
                    open_positions: None,
                    wallet_balance: None,
                    detail: None,
                }),
            )]
        }
        Pending::Summary => {
            let d: Data<Vec<FutAsset>> = serde_json::from_slice(body).map_err(|e| decode_err("assets", e))?;
            let main = d.data.iter().find(|a| a.currency.eq_ignore_ascii_case("USDT"));
            let detail = match main {
                // Rounded, not cut: `Decimal` precision formatting truncates.
                Some(a) => format!(
                    "MEXC futures: {:.2} USDT equity, {:.2} unrealised",
                    a.equity.0.unwrap_or_default().round_dp(2),
                    a.unrealized.0.unwrap_or_default().round_dp(2)
                ),
                None => format!("MEXC futures: {} currency account(s)", d.data.len()),
            };
            vec![env(
                ctx,
                corr,
                Event::AccountSummary(AccountSummary { account_type: None, permissions: vec![], assets_held: 0, can_trade: None, open_positions: None, wallet_balance: None, detail: Some(detail) }),
            )]
        }
        Pending::Balances => {
            let a: SpotAccount = serde_json::from_slice(body).map_err(|e| decode_err("account", e))?;
            let out = a
                .balances
                .into_iter()
                .filter_map(|b| {
                    let free = b.free.0.unwrap_or_default();
                    let total = free + b.locked.0.unwrap_or_default();
                    (total > Decimal::ZERO).then(|| Balance { asset: b.asset.to_ascii_uppercase(), total: Money(total), available: Money(free.min(total)), name: None, fiat: false, account: None })
                })
                .collect();
            vec![chunk(ctx, corr, AccountItems::Balances(out), None)]
        }
        Pending::SpotOrders => {
            let rows: Vec<SpotOrder> = serde_json::from_slice(body).map_err(|e| decode_err("open orders", e))?;
            let mut orders = Vec::with_capacity(rows.len());
            for o in rows {
                orders.push(Order {
                    id: id_of(&o.order_id),
                    instrument: InstrumentId::new(venue, &o.symbol.to_ascii_uppercase()),
                    side: side(&o.side),
                    order_type: o.kind.to_ascii_lowercase(),
                    qty: Qty(o.orig_qty.0.unwrap_or_default()),
                    filled_qty: Qty(o.executed_qty.0.unwrap_or_default()),
                    limit_price: positive(o.price),
                    stop_price: positive(o.stop_price),
                    placed_at: o.time.map(|t| ts_millis(t.0)).transpose()?,
                    quote_ccy: None,
                    account: None,
                    venue: None,
                    class: None,
                });
            }
            vec![chunk(ctx, corr, AccountItems::Orders(orders), None)]
        }
        Pending::Positions => {
            let d: Data<Vec<FutPosition>> = serde_json::from_slice(body).map_err(|e| decode_err("open positions", e))?;
            let mut out = Vec::new();
            for p in d.data {
                let Some(held) = p.hold_vol.0.filter(|v| !v.is_zero()) else { continue };
                let symbol = p.symbol.to_ascii_uppercase();
                let qty = match p.position_type.map(|t| t.0) {
                    Some(1) => held.abs(),
                    Some(2) => -held.abs(),
                    other => {
                        tracing::warn!("mexc position {}: position type {other:?}, left out", p.symbol);
                        continue;
                    }
                };
                out.push(Position {
                    instrument: InstrumentId::new(venue, &symbol),
                    // Contracts in the coin, signed: negative short.
                    qty: Qty(qty * size(book, &symbol, sizes, ctx)?),
                    avg_price: positive(p.hold_avg_price),
                    unrealized_pnl: None,
                    currency: quote_of(&p.symbol),
                    mark_price: None,
                    venue: None,
                    account: None,
                    class: None,
                    // Already in the coin: one unit is one coin, not one contract.
                    multiplier: Some(Decimal::ONE),
                    name: None,
                    risk: p.risk(),
                });
            }
            vec![chunk(ctx, corr, AccountItems::Positions(out), None)]
        }
        Pending::FuturesOrders { page } => {
            let d: Data<Vec<FutOrder>> = serde_json::from_slice(body).map_err(|e| decode_err("open orders", e))?;
            let n = d.data.len();
            let mut orders = Vec::with_capacity(n);
            for o in d.data {
                let symbol = o.symbol.to_ascii_uppercase();
                let cs = size(book, &symbol, sizes, ctx)?;
                orders.push(Order {
                    id: id_of(&o.order_id),
                    instrument: InstrumentId::new(venue, &symbol),
                    side: fut_side(o.side),
                    order_type: fut_order_type(o.order_type),
                    qty: Qty(o.vol.0.unwrap_or_default() * cs),
                    filled_qty: Qty(o.deal_vol.0.unwrap_or_default() * cs),
                    limit_price: positive(o.price),
                    stop_price: None,
                    placed_at: o.create_time.map(|t| ts_millis(t.0)).transpose()?,
                    quote_ccy: quote_of(&o.symbol),
                    account: None,
                    venue: None,
                    class: None,
                });
            }
            // The last plain page leads to the conditional lists.
            let next = if n >= FUT_PAGE { (page + 1).to_string() } else { format!("{}:1", CondList::Plan.word()) };
            vec![chunk(ctx, corr, AccountItems::Orders(orders), Some(next))]
        }
        Pending::FuturesCond { list, page } => {
            let kind = list.kind();
            let d: Data<serde_json::Value> = serde_json::from_slice(body).map_err(|e| decode_err("conditional orders", e))?;
            let rows = cond_rows(d.data)?;
            let n = rows.len();
            let mut orders = Vec::with_capacity(n);
            for o in rows {
                let symbol = o.symbol.to_ascii_uppercase();
                let cs = size(book, &symbol, sizes, ctx)?;
                let (word, limit, stop) = o.shape(kind);
                orders.push(Order {
                    id: kind.tag(&o.id),
                    instrument: InstrumentId::new(venue, &symbol),
                    side: o.direction().0,
                    order_type: word.to_string(),
                    qty: Qty(o.vol.0.unwrap_or_default().abs() * cs),
                    filled_qty: Qty(Decimal::ZERO),
                    limit_price: limit.map(Price),
                    stop_price: stop.map(Price),
                    placed_at: o.create_time.map(|t| ts_millis(t.0)).transpose()?,
                    quote_ccy: quote_of(&o.symbol),
                    account: None,
                    venue: None,
                    class: None,
                });
            }
            // A full page of a paged list asks the next; then the next list.
            let next = if n >= FUT_PAGE && list.paged() { Some(format!("{}:{}", list.word(), page + 1)) } else { cond_after(list) };
            vec![chunk(ctx, corr, AccountItems::Orders(orders), next)]
        }
        Pending::Fills { symbols, cur, range } => {
            let from_ms = range.from.millis();
            let mut fills = Vec::new();
            let (next, keep) = match book {
                Book::Spot => {
                    let rows: Vec<SpotTrade> = serde_json::from_slice(body).map_err(|e| decode_err("my trades", e))?;
                    let n = rows.len();
                    for t in rows {
                        let symbol = t.symbol.to_ascii_uppercase();
                        fills.push(Fill {
                            id: id_of(&t.id),
                            order_id: Some(id_of(&t.order_id)).filter(|o| !o.is_empty()),
                            instrument: InstrumentId::new(venue, &symbol),
                            ts: ts_millis(t.time.0)?,
                            side: Mapped::Known(if t.is_buyer { Side::Buy } else { Side::Sell }),
                            qty: Qty(t.qty.0.unwrap_or_default()),
                            price: Price(t.price.0.unwrap_or_default()),
                            fee: Money(t.commission.0.unwrap_or_default()),
                            fee_asset: t.commission_asset.map(|a| a.to_ascii_uppercase()).filter(|a| !a.is_empty()),
                            // The row names no quote; the instrument list does.
                            quote_ccy: None,
                            account: None,
                            venue: None,
                            class: None,
                            multiplier: None,
                        });
                    }
                    next_spot(cur, n, from_ms, symbols.len())?
                }
                Book::Futures => {
                    let d: Data<serde_json::Value> = serde_json::from_slice(body).map_err(|e| decode_err("order deals", e))?;
                    let rows = deals(d.data)?;
                    let n = rows.len();
                    for t in rows {
                        let symbol = t.symbol.to_ascii_uppercase();
                        // Contracts in the coin, as the order path reads a fill.
                        let cs = size(book, &symbol, sizes, ctx)?;
                        fills.push(Fill {
                            id: id_of(&t.id),
                            order_id: Some(id_of(&t.order_id)).filter(|o| !o.is_empty()),
                            instrument: InstrumentId::new(venue, &symbol),
                            ts: ts_millis(t.timestamp.0)?,
                            side: fut_side(t.side),
                            qty: Qty(t.vol.0.unwrap_or_default().abs() * cs),
                            price: Price(t.price.0.unwrap_or_default()),
                            fee: Money(t.fee.0.unwrap_or_default()),
                            fee_asset: t.fee_currency.map(|a| a.to_ascii_uppercase()).filter(|a| !a.is_empty()),
                            quote_ccy: quote_of(&t.symbol),
                            account: None,
                            venue: None,
                            class: None,
                            // Already in the coin: one unit is one coin, not one contract.
                            multiplier: Some(Decimal::ONE),
                        });
                    }
                    let pages = cur.pages + 1;
                    let start = cur.slice_from(from_ms);
                    let next = if n >= FUT_PAGE {
                        Some(Cursor { page: cur.page + 1, pages, ..cur })
                    } else if start > from_ms {
                        Some(Cursor { slice_to: start - 1, page: 1, pages, ..cur })
                    } else {
                        next_symbol(cur, pages, symbols.len(), FUT_SPAN)
                    };
                    (next, true)
                }
            };
            if !keep {
                fills.clear();
            }
            // A new symbol starts again from the period's end.
            let next = next.map(|c| if c.slice_to == i64::MAX { Cursor { slice_to: range.to.millis() - 1, ..c } } else { c });
            vec![chunk(ctx, corr, AccountItems::Fills(fills), next.map(|c| c.encode()))]
        }
    };
    Ok(evs)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The fills page's field table writes a page holding `resultList`, its example a list.
    #[test]
    fn futures_fills_read_both_shapes_the_page_shows() {
        let row = serde_json::json!({"id":"9466823344","symbol":"DOGE_USDT","side":3,"vol":1,"price":0.18695,"fee":0,"feeCurrency":"USDT","timestamp":1761912240000_i64,"orderId":"739211854408619008"});
        assert_eq!(deals(serde_json::json!([row.clone()])).unwrap().len(), 1);
        assert_eq!(deals(serde_json::json!({"pageSize":20,"totalCount":1,"totalPage":1,"currentPage":1,"resultList":[row]})).unwrap().len(), 1);
        assert!(deals(serde_json::Value::Null).unwrap().is_empty());
    }

    #[test]
    fn a_full_spot_page_halves_the_slice_and_a_quiet_one_widens_the_next() {
        let week = Cursor { idx: 0, slice_to: 10_000_000_000, span: MAX_SPAN, page: 1, pages: 0 };
        assert_eq!(next_spot(week, SPOT_FILL_PAGE, 0, 1).unwrap(), (Some(Cursor { span: MAX_SPAN / 2, pages: 1, ..week }), false));
        // At a second, a full page cannot be read further.
        let second = Cursor { span: MIN_SPAN, ..week };
        assert!(next_spot(second, SPOT_FILL_PAGE, 0, 1).unwrap_err().message.contains("Export"));
        // A quiet slice moves on below itself, twice as wide.
        let half = Cursor { span: MAX_SPAN / 2, ..week };
        assert_eq!(next_spot(half, 3, 0, 1).unwrap(), (Some(Cursor { slice_to: 10_000_000_000 - MAX_SPAN / 2, span: MAX_SPAN, pages: 1, ..half }), true));
        // The slice that reaches the period's start moves to the next symbol, or ends.
        assert_eq!(next_spot(week, 3, 10_000_000_000 - 10, 1).unwrap(), (None, true));
        assert_eq!(next_spot(week, 3, 10_000_000_000 - 10, 2).unwrap().0.map(|c| c.idx), Some(1));
        assert_eq!(Cursor::parse(&week.encode()).unwrap(), week);
    }
}

#[cfg(test)]
mod risk_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// The documented open position: isolated at 100x, its liquidation price, no funding yet.
    #[test]
    fn an_isolated_position_reads_its_leverage_liquidation_price_and_funding() {
        let page: serde_json::Value = serde_json::from_str(include_str!("fixtures/trade/doc_fut_open_positions.json")).unwrap();
        let row: FutPosition = serde_json::from_value(page["data"][0].clone()).unwrap();
        let r = row.risk();
        assert_eq!(r.margin_mode.as_deref(), Some("isolated"));
        assert_eq!(r.leverage.map(|l| l.to_string()).as_deref(), Some("100"));
        assert_eq!(r.liquidation_price.map(|p| p.0.to_string()).as_deref(), Some("1211.2"));
        assert_eq!(r.funding.map(|f| f.0.to_string()).as_deref(), Some("0"));
        assert_eq!(r.margin_ratio, None);
    }

    /// A cross row: funding paid stays negative, a liquidation price of 0 is none.
    #[test]
    fn a_cross_position_keeps_the_funding_sign_and_drops_a_zero_liquidation_price() {
        let row: FutPosition = serde_json::from_str(
            r#"{"symbol":"BTC_USDT","holdVol":10,"positionType":2,"openType":2,"liquidatePrice":0,"leverage":20,"holdFee":-1.5}"#,
        )
        .unwrap();
        let r = row.risk();
        assert_eq!(r.margin_mode.as_deref(), Some("cross"));
        assert_eq!(r.liquidation_price, None);
        assert_eq!(r.funding.map(|f| f.0.to_string()).as_deref(), Some("-1.5"));
    }
}
