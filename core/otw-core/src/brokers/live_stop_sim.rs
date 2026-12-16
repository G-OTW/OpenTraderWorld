//! Simulation book of the live stop. A venue written for it trades at prices set by hand and
//! fails the ways a real one does: an equity that stands still, fills that come in late, a
//! refused close, a closed market, reads that stop answering. Each scenario plays a day on it
//! and checks what went out, and at which loss.
//!
//! The scenarios run the real path (limits, halts, stored orders and audit in the database)
//! over a scratch database (`OTW_TEST_DATABASE_URL`, skipped without it); the result of a day
//! is checked without one. No venue is reached: every order stays in [`Venue`].

use std::sync::Arc;

use otw_connector_model::{OrderStatus, OrderType, Side};
use otw_store::order_log;

use super::super::live_stop_close::closing;
use super::super::{AccountSummary, BrokerCapability, Lookup, OpenOrder, OrderLeg, OrderTicket, Placed, LIVE_UNTESTED};
use super::*;

pub const ID: &str = "sim";

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum OnClose {
    #[default]
    Fill,
    /// Refused this many times, then filled.
    Refuse(u32),
    /// Accepted and left working: the market is closed.
    Work,
}

/// What one unit of an instrument held is worth a point, and in which currency.
#[derive(Debug, Clone)]
struct Spec {
    class: &'static str,
    point: f64,
    currency: &'static str,
}

#[derive(Default)]
struct Venue {
    specs: HashMap<String, Spec>,
    /// Signed sizes.
    held: BTreeMap<String, f64>,
    prices: HashMap<String, f64>,
    fills: Vec<Execution>,
    /// Fills not listed yet, or a book that still shows what it held before them.
    late_fills: usize,
    late_book: Option<BTreeMap<String, f64>>,
    orders: Vec<OpenOrder>,
    /// No live mark (Binance): the venue only values positions when they are read.
    no_marks: bool,
    on_close: OnClose,
    refuse_cancels: u32,
    /// Position reads that fail before one answers.
    blind: u32,
    /// Closes go out only on an account marked as an acknowledged untested broker.
    untested: bool,
    /// Every close that reached the venue: the position's id and the client id.
    closes: Vec<(String, String)>,
}

impl Venue {
    fn trade(&mut self, id: &str, size: f64, price: f64) {
        self.trade_at(id, size, price, OffsetDateTime::now_utc());
    }

    fn trade_at(&mut self, id: &str, size: f64, price: f64, at: OffsetDateTime) {
        let s = self.specs[id].clone();
        *self.held.entry(id.into()).or_default() += size;
        self.held.retain(|_, q| *q != 0.0);
        self.prices.insert(id.into(), price);
        self.fills.push(Execution {
            id: self.fills.len().to_string(),
            order_id: String::new(),
            client_id: String::new(),
            at,
            symbol: id.into(),
            side: if size > 0.0 { "buy" } else { "sell" }.into(),
            qty: size.abs(),
            price,
            fee: 0.0,
            fee_currency: s.currency.into(),
            currency: s.currency.into(),
            asset_class: s.class.into(),
            multiplier: s.point,
            venue: String::new(),
            account: String::new(),
        });
    }
}

static VENUES: LazyLock<Mutex<HashMap<Uuid, Arc<Mutex<Venue>>>>> = LazyLock::new(Default::default);

struct SimBroker(Arc<Mutex<Venue>>);

pub fn bound(id: Uuid) -> Box<dyn Broker> {
    Box::new(SimBroker(VENUES.lock().unwrap().get(&id).cloned().unwrap_or_default()))
}

#[async_trait::async_trait]
impl Broker for SimBroker {
    fn capability(&self) -> &'static BrokerCapability {
        &super::super::paper::PAPER
    }

    async fn positions(&self, _: &reqwest::Client, _: &Settings) -> Result<Vec<Position>> {
        let mut v = self.0.lock().unwrap();
        if v.blind > 0 {
            v.blind -= 1;
            anyhow::bail!("no answer");
        }
        let held = v.late_book.as_ref().unwrap_or(&v.held);
        Ok(held.iter().map(|(id, q)| position(id, *q, &v.specs[id], v.prices[id])).collect())
    }

    async fn executions(&self, _: &reqwest::Client, _: &Settings, _: &ExecQuery) -> Result<Vec<Execution>> {
        let v = self.0.lock().unwrap();
        Ok(v.fills[..v.fills.len() - v.late_fills].to_vec())
    }

    async fn marks(&self, _: &Settings, ids: &[String]) -> Result<HashMap<String, f64>> {
        let v = self.0.lock().unwrap();
        Ok(ids.iter().filter(|_| !v.no_marks).filter_map(|i| v.prices.get(i).map(|p| (i.clone(), *p))).collect())
    }

    /// An equity restated never: what Interactive Brokers does for minutes.
    async fn account(&self, _: &Settings, _: Option<&str>) -> Result<Vec<AccountSummary>> {
        Ok(vec![AccountSummary { currency: "CHF".into(), equity: Some(10_000.0), ..Default::default() }])
    }

    async fn orders(&self, _: &reqwest::Client, _: &Settings) -> Result<Vec<OpenOrder>> {
        Ok(self.0.lock().unwrap().orders.clone())
    }

    async fn cancel(&self, _: &Settings, id: &str) -> Result<()> {
        self.0.lock().unwrap().orders.retain(|o| o.id != id);
        Ok(())
    }

    async fn cancel_all(&self, _: &Settings) -> Result<usize> {
        let mut v = self.0.lock().unwrap();
        if v.refuse_cancels > 0 {
            v.refuse_cancels -= 1;
            anyhow::bail!("cancel refused");
        }
        Ok(std::mem::take(&mut v.orders).len())
    }

    async fn close_position(&self, s: &Settings, native: &str, _: &str, key: &str) -> Result<Placed> {
        let mut v = self.0.lock().unwrap();
        if v.untested && !s.contains_key(LIVE_UNTESTED) {
            anyhow::bail!("never tested against the venue");
        }
        v.closes.push((native.into(), key.into()));
        match v.on_close {
            OnClose::Refuse(n) if n > 0 => {
                v.on_close = OnClose::Refuse(n - 1);
                anyhow::bail!("order refused");
            }
            OnClose::Work => {}
            _ => {
                let (size, price) = (v.held[native], v.prices[native]);
                v.trade(native, -size, price);
            }
        }
        Ok(Placed { key: key.into(), id: format!("v-{key}"), tick: None })
    }

    async fn lookup(&self, _: &Settings, _: &str, _: &str, key: &str) -> Result<Lookup> {
        let v = self.0.lock().unwrap();
        let Some((native, _)) = v.closes.iter().find(|(_, k)| k == key) else { return Ok(Lookup::NotFound) };
        let status = if v.held.contains_key(native) { OrderStatus::New } else { OrderStatus::Filled };
        Ok(Lookup::Found { id: format!("v-{key}"), status, filled_qty: Decimal::ZERO, fills_as: None })
    }
}

fn position(id: &str, size: f64, s: &Spec, price: f64) -> Position {
    Position {
        symbol: id.into(),
        side: if size < 0.0 { "short" } else { "long" }.into(),
        qty: size.abs(),
        avg_price: None,
        fill_price: None,
        currency: s.currency.into(),
        asset_class: s.class.into(),
        multiplier: s.point,
        venue: String::new(),
        account: String::new(),
        native_id: Some(id.into()),
        market_price: Some(price),
        unrealized_pnl: None,
        opened_at: None,
        entry_fee: None,
        fee_currency: String::new(),
        leverage: None,
        margin_mode: None,
        liquidation_price: None,
        margin_ratio: None,
        funding: None,
    }
}

fn order(id: &str, symbol: &str) -> OpenOrder {
    OpenOrder {
        id: id.into(),
        symbol: symbol.into(),
        side: "buy".into(),
        order_type: "limit".into(),
        qty: 1.0,
        filled_qty: 0.0,
        limit_price: Some(1.0),
        stop_price: None,
        trail_start: None,
        trail_rate: None,
        currency: String::new(),
        asset_class: "future".into(),
        placed_at: None,
        venue: String::new(),
        account: String::new(),
        parent_id: None,
        reduce_only: false,
    }
}

fn d(v: f64) -> Decimal {
    Decimal::try_from(v).unwrap()
}

/// One simulated CHF account with the live stop at 250, driven second by second. `ESH7` and
/// `NQH7` are futures worth 1 CHF a point, `MNQH7` is worth 2 USD a point, a USD is 0.80 CHF.
struct Desk {
    state: AppState,
    account: BrokerRow,
    venue: Arc<Mutex<Venue>>,
    watcher: Watcher,
    now: Instant,
}

impl Desk {
    async fn open() -> Option<Desk> {
        Desk::listing(&[], false).await
    }

    async fn listing(symbols: &[&str], on_account: bool) -> Option<Desk> {
        let state = super::super::mock_tests::scratch_state().await?;
        let modules = ["*".to_string(), "trading".to_string()];
        let account = otw_store::brokers::create(&state.pool, ID, &format!("sim {}", Uuid::new_v4()), &modules, &serde_json::json!({})).await.unwrap();
        let spec = |class, point, currency| Spec { class, point, currency };
        let specs = [("ESH7", spec("future", 1.0, "CHF")), ("NQH7", spec("future", 1.0, "CHF")), ("MNQH7", spec("future", 2.0, "USD")), ("ODD", spec("stock", 1.0, "XXX"))];
        let venue = Arc::new(Mutex::new(Venue {
            specs: specs.into_iter().map(|(k, v)| (k.into(), v)).collect(),
            orders: vec![order("es1", "ESH7"), order("mnq1", "MNQH7")],
            ..Default::default()
        }));
        VENUES.lock().unwrap().insert(account.id, venue.clone());
        otw_store::journal_fx::upsert_rates(&state.pool, OffsetDateTime::now_utc().date(), &[("CHF".into(), 0.8)], "manual").await.unwrap();
        let l = Limits {
            max_loss: Some(d(250.0)),
            max_loss_flatten: true,
            loss_symbols: symbols.iter().map(|s| s.to_string()).collect(),
            loss_on_account: on_account,
            ..Default::default()
        };
        store::set_limits(&state.pool, account.id, &l).await.unwrap();
        Some(Desk { state, account, venue, watcher: Watcher::default(), now: Instant::now() })
    }

    fn venue(&self) -> MutexGuard<'_, Venue> {
        self.venue.lock().unwrap()
    }

    fn price(&self, id: &str, px: f64) {
        self.venue().prices.insert(id.into(), px);
    }

    /// One second of the watch.
    async fn second(&mut self) -> LiveStop {
        self.now += TICK;
        self.watcher.step(&self.state, self.account.id, self.now).await.expect("still watched")
    }

    /// Long enough for every read to be taken again.
    async fn seconds(&mut self, n: u32) -> LiveStop {
        let mut last = LiveStop::Starting;
        for _ in 0..n {
            last = self.second().await;
            // A read on the side gets its turn.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        last
    }

    async fn closed(&self) {
        for _ in 0..500 {
            if !closing(self.account.id) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("still closing");
    }

    /// What is held, and the orders still working.
    fn left(&self) -> (Vec<String>, Vec<String>) {
        let v = self.venue();
        (v.held.keys().cloned().collect(), v.orders.iter().map(|o| o.id.clone()).collect())
    }

    /// A market order sent from here, as the gate answers it.
    async fn sends(&self, ticker: &str, side: Side, qty: f64) -> Result<(), String> {
        let t = OrderTicket {
            ticker: ticker.into(),
            asset_type: "future".into(),
            legs: vec![OrderLeg::new("k", side, OrderType::Market, d(qty))],
            provider: None,
            connector: None,
            reference: None,
            reference_at: None,
            confirm_duplicate: false,
        };
        risk::gate(&self.state, &self.account, bound(self.account.id).as_ref(), &HashMap::new(), &t, false).await.map_err(|e| e.to_string())
    }
}

fn watching(loss: f64) -> LiveStop {
    LiveStop::Watching { loss: d(loss).round_dp(2), cap: d(250.0), currency: "CHF".into() }
}

fn fired(loss: f64) -> LiveStop {
    LiveStop::Reached { loss: d(loss).round_dp(2), cap: d(250.0), currency: "CHF".into() }
}

macro_rules! desk {
    ($($args:tt)*) => {
        match Desk::$($args)*.await {
            Some(d) => d,
            None => return,
        }
    };
}

const NONE: Vec<String> = Vec::new();

// ── The agreed cases ──────────────────────────────────────────────────────────

/// The agreed table, the result of the day alone deciding. ES is worth 1 CHF a point: each
/// trade is (size, price), the last price is the one now.
#[tokio::test]
async fn the_result_of_the_day_decides() {
    type Case = (&'static str, &'static [(f64, f64)], f64, f64);
    let cases: &[Case] = &[
        ("a position at -249", &[(1.0, 6000.0)], 5751.0, 249.0),
        ("a position at -250", &[(1.0, 6000.0)], 5750.0, 250.0),
        ("a short at -250", &[(-1.0, 6000.0)], 6250.0, 250.0),
        ("+1000 this morning, a position at -250", &[(1.0, 5000.0), (-1.0, 6000.0), (1.0, 6000.0)], 5750.0, -750.0),
        ("+1000 this morning, a position at -1250", &[(1.0, 5000.0), (-1.0, 6000.0), (1.0, 6000.0)], 4750.0, 250.0),
        ("-200 this morning, a position at -50", &[(1.0, 6000.0), (-1.0, 5800.0), (1.0, 5800.0)], 5750.0, 250.0),
        ("closed at -240", &[(1.0, 6000.0), (-1.0, 5760.0)], 5000.0, 240.0),
        ("half closed at -100, the other half at -150", &[(2.0, 6000.0), (-1.0, 5900.0)], 5850.0, 250.0),
        ("long, turned short at -100, then -150", &[(1.0, 6000.0), (-2.0, 5900.0)], 6050.0, 250.0),
        ("added to on the way down", &[(1.0, 6000.0), (1.0, 5900.0)], 5825.0, 250.0),
    ];
    for (name, trades, price, loss) in cases {
        let mut k = desk!(open());
        for (size, px) in *trades {
            k.venue().trade("ESH7", *size, *px);
        }
        k.price("ESH7", *price);
        let kills = *loss >= 250.0;
        assert_eq!(k.second().await, if kills { fired(*loss) } else { watching(*loss) }, "{name}");
        k.closed().await;
        let (held, orders) = k.left();
        if kills {
            assert_eq!((held, orders), (NONE, NONE), "{name}");
        } else {
            assert_eq!((k.venue().closes.len(), orders.len()), (0, 2), "{name}");
        }
    }
}

/// Two positions count together, on a chart or not: no page ever spoke here.
#[tokio::test]
async fn positions_count_together() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.venue().trade("NQH7", 1.0, 20_000.0);
    k.price("ESH7", 5600.0);
    k.price("NQH7", 20_200.0);
    assert_eq!(k.second().await, watching(200.0));
    k.price("NQH7", 20_150.0);
    assert_eq!(k.second().await, fired(250.0));
    k.closed().await;
    assert_eq!(k.left(), (NONE, NONE));
}

/// A position from before today counts from what it was worth when the day started, whatever
/// it lost before; what it loses today counts.
#[tokio::test]
async fn a_loss_from_before_today_does_not_count() {
    let mut k = desk!(open());
    k.venue().trade_at("ESH7", 1.0, 6300.0, OffsetDateTime::now_utc() - time::Duration::days(8));
    k.price("ESH7", 6000.0);
    assert_eq!(k.seconds(8).await, watching(0.0));
    k.price("ESH7", 5751.0);
    assert_eq!(k.second().await, watching(249.0));
    // The server starts again: the day is still counted from its start.
    k.watcher = Watcher::default();
    assert_eq!(k.second().await, watching(249.0));
    k.price("ESH7", 5750.0);
    assert_eq!(k.second().await, fired(250.0));
}

/// The failure this was rewritten for: 2 MNQ in USD on a CHF account, the price slides and the
/// broker's equity does not move. Fired at the first second at 250 CHF, not a point later.
#[tokio::test]
async fn a_slide_fires_on_the_exact_second_while_the_equity_stands_still() {
    let mut k = desk!(open());
    k.venue().trade("MNQH7", 2.0, 26_000.0);
    let mut px = 26_000.0;
    let fired_at = loop {
        px -= 1.0;
        k.price("MNQH7", px);
        match k.seconds(1).await {
            LiveStop::Watching { loss, .. } => assert_eq!(loss, d((26_000.0 - px) * 3.2).round_dp(2)),
            other => break other,
        }
        assert!(px > 25_800.0, "never fired");
    };
    // 4 USD a point is 3.20 CHF: 250 CHF is 78.125 points, reached at the 79th.
    assert_eq!((fired_at, px), (fired(252.8), 25_921.0));
    k.closed().await;
    assert_eq!(k.left(), (NONE, NONE));
    let log = order_log::list(&k.state.pool, Some(k.account.id), 10).await.unwrap();
    let done: Vec<&str> = log.iter().rev().map(|e| e.action.as_str()).collect();
    assert_eq!(done, ["cancel_all", "close"], "orders are cancelled before the position closes");
}

// ── Listed assets ─────────────────────────────────────────────────────────────

/// MNQ listed, with or without the whole account's result: what fires, and what is closed.
/// MNQ is worth 1.60 CHF a point.
#[tokio::test]
async fn listed_assets_are_measured_closed_and_blocked_alone() {
    // (whole account's result, MNQ's loss, ES's loss, the loss counted)
    let cases = [
        (false, 256.0, -1000.0, 256.0),
        (false, 160.0, 300.0, 160.0),
        (true, 160.0, 300.0, 460.0),
        (true, 256.0, -1000.0, -744.0),
    ];
    for (whole, mnq, es, counted) in cases {
        let name = format!("whole account {whole}, MNQ -{mnq}, ES {}", -es);
        let mut k = desk!(listing(&["MNQ"], whole));
        k.venue().trade("MNQH7", 1.0, 26_000.0);
        k.venue().trade("ESH7", 1.0, 6000.0);
        k.venue().trade("NQH7", 1.0, 20_000.0);
        k.price("MNQH7", 26_000.0 - mnq / 1.6);
        k.price("ESH7", 6000.0 - es);
        let kills = counted >= 250.0;
        assert_eq!(k.second().await, if kills { fired(counted) } else { watching(counted) }, "{name}");
        k.closed().await;
        if !kills {
            assert!(k.venue().closes.is_empty(), "{name}");
            continue;
        }
        // NQ is not MNQ, ES is not listed: both stay, with their orders.
        assert_eq!(k.left(), (vec!["ESH7".into(), "NQH7".into()], vec!["es1".into()]), "{name}");
        let refused = k.sends("MNQ.20270319@CME", Side::Buy, 1.0).await.unwrap_err();
        assert!(refused.contains("MNQ on this account") && refused.contains("the loss limit was reached"), "{refused}");
        k.sends("ESH7", Side::Buy, 1.0).await.unwrap();
        k.sends("NQH7", Side::Buy, 1.0).await.unwrap();
    }
}

#[test]
fn an_asset_is_every_month_of_its_future_and_nothing_alike() {
    let l = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    for symbol in ["MNQH7", "MNQZ26", "MNQ.20261218@CME", "MNQ", "mnqh7"] {
        assert!(covers(&l(&["MNQ"]), symbol, "future"), "{symbol}");
    }
    assert!(covers(&l(&["FDXM"]), "FDXM 20261218 M", "future"));
    assert!(covers(&l(&["6E"]), "6EH7", "future") && covers(&l(&["M2K"]), "M2KH7", "future"));
    assert!(covers(&l(&["btc/usdt"]), "BTCUSDT", "crypto"));
    for (entry, symbol, class) in [("NQ", "MNQH7", "future"), ("MNQ", "NQH7", "future"), ("MNQH7", "MNQM7", "future"), ("ES", "ESH7", "stock"), ("BTC", "BTCUSDT", "crypto")] {
        assert!(!covers(&l(&[entry]), symbol, class), "{entry} is not {symbol}");
    }
    assert!(covers(&[], "ANY", "stock"), "nothing listed is the whole account");
}

// ── Once fired ────────────────────────────────────────────────────────────────

/// The halt blocks orders from here and nothing else: what opens elsewhere, on the same
/// instrument too, winning or losing, is left alone.
#[tokio::test]
async fn once_fired_it_blocks_orders_from_here_and_closes_nothing_more() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5700.0);
    assert_eq!(k.second().await, fired(300.0));
    k.closed().await;
    for size in [1.0, -1.0] {
        k.venue().trade("ESH7", size, 5700.0);
        k.venue().trade("NQH7", 1.0, 20_000.0);
        k.price("NQH7", 19_000.0);
        assert_eq!(k.seconds(8).await, LiveStop::Halted);
        assert_eq!(k.venue().closes.len(), 1);
        assert!(k.sends("ESH7", if size > 0.0 { Side::Buy } else { Side::Sell }, 1.0).await.unwrap_err().contains("trading is halted"));
        // Closing it from here goes out.
        k.sends("ESH7", if size > 0.0 { Side::Sell } else { Side::Buy }, 1.0).await.unwrap();
        k.venue().held.clear();
    }
    let halts = store::halts(&k.state.pool, Some(k.account.id), OffsetDateTime::now_utc()).await.unwrap();
    let policy = store::policy(&k.state.pool).await.unwrap();
    assert_eq!((halts.len(), halts[0].until), (1, risk::halt_until(&policy, OffsetDateTime::now_utc())), "until the next day");
}

/// A position opened elsewhere while a refused close is tried again is not one of those.
#[tokio::test]
async fn a_refused_close_is_sent_again_for_the_positions_held_then() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5700.0);
    k.venue().on_close = OnClose::Refuse(3);
    k.venue().refuse_cancels = 1;
    assert_eq!(k.second().await, fired(300.0));
    while k.venue().closes.is_empty() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    k.venue().trade("NQH7", 1.0, 20_000.0);
    k.closed().await;
    assert_eq!(k.left(), (vec!["NQH7".into()], NONE));
    assert!(k.venue().closes.iter().all(|(id, _)| id == "ESH7"));
    assert_eq!(k.venue().closes.len(), 4);
}

/// The market is closed: the close waits at the broker. A second one would open the other side.
#[tokio::test]
async fn a_close_still_working_is_never_doubled() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5700.0);
    k.venue().on_close = OnClose::Work;
    assert_eq!(k.second().await, fired(300.0));
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert_eq!(k.venue().closes.len(), 1);
    // It opens, the close fills.
    k.venue().held.clear();
    k.closed().await;
    assert_eq!(k.venue().closes.len(), 1);
}

#[tokio::test]
async fn lifting_the_halt_ends_the_closing() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5700.0);
    k.venue().on_close = OnClose::Refuse(u32::MAX);
    assert_eq!(k.second().await, fired(300.0));
    sqlx::query("UPDATE trading_halts SET lifted_at = now() WHERE account_id = $1").bind(k.account.id).execute(&k.state.pool).await.unwrap();
    k.closed().await;
    assert_eq!(k.left().0, ["ESH7"]);
}

// ── A broker that fails ───────────────────────────────────────────────────────

/// Closed by hand at -130 while the broker still lists the position: the fill and the position
/// count the loss twice, which is not a loss of 260.
#[tokio::test]
async fn a_position_and_its_fills_that_disagree_fire_nothing() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5870.0);
    assert_eq!(k.second().await, watching(130.0));
    let before = k.venue().held.clone();
    k.venue().late_book = Some(before);
    k.venue().trade("ESH7", -1.0, 5870.0);
    k.now += FILLS_EVERY;
    for _ in 0..6 {
        assert!(!matches!(k.seconds(1).await, LiveStop::Reached { .. }));
    }
    k.venue().late_book = None;
    assert_eq!(k.seconds(3).await, watching(130.0));
    // The other way round: sold at a loss of 200 more, the fill not listed yet, then it is.
    k.venue().trade("ESH7", 1.0, 5870.0);
    assert_eq!(k.seconds(8).await, watching(130.0));
    k.venue().trade("ESH7", -1.0, 5670.0);
    k.venue().late_fills = 1;
    for _ in 0..6 {
        assert!(!matches!(k.seconds(1).await, LiveStop::Reached { .. }));
    }
    // Listed at last: read on the side within the second, fired on the next.
    k.venue().late_fills = 0;
    k.seconds(1).await;
    assert_eq!(k.second().await, fired(330.0));
}

/// Closed by hand at -240 in the second before: the last read still holds it, the check does not.
#[tokio::test]
async fn a_position_closed_in_the_meantime_fires_nothing() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5770.0);
    k.second().await;
    k.venue().trade("ESH7", -1.0, 5760.0);
    k.price("ESH7", 5700.0);
    assert_eq!(k.second().await, watching(240.0));
    assert!(k.venue().closes.is_empty());
}

#[tokio::test]
async fn a_broker_that_stops_answering_does_not_stop_the_watch() {
    let mut k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.second().await;
    k.venue().blind = 3;
    k.price("ESH7", 5700.0);
    assert_eq!(k.second().await, fired(300.0));
    k.closed().await;
    assert_eq!(k.left(), (NONE, NONE));
}

/// A broker that streams no mark: the chart's price counts while it is recent, then the price
/// of the last read, at most some seconds old.
#[tokio::test]
async fn without_a_live_mark_the_chart_then_the_last_read_price_it() {
    let mut k = desk!(open());
    k.venue().no_marks = true;
    k.venue().trade("ESH7", 1.0, 6000.0);
    let shown = (Shown { id: "ESH7".into(), price: Some(5800.0), point_value: None }, k.now);
    watches().insert(k.account.id, Watch { shown: [("ESH7".to_string(), shown)].into(), state: None });
    assert_eq!(k.second().await, watching(200.0));
    k.now += CHART_PRICE_MAX;
    assert_eq!(k.second().await, watching(0.0));
    k.price("ESH7", 5750.0);
    let mut waited = 0;
    while !matches!(k.seconds(1).await, LiveStop::Reached { .. }) {
        waited += 1;
        assert!(waited <= 6, "read again within 5 s");
    }
    watches().remove(&k.account.id);
}

#[tokio::test]
async fn what_cannot_be_measured_is_said_and_holds_new_orders() {
    let mut k = desk!(open());
    k.venue().trade("ODD", 1.0, 100.0);
    k.price("ODD", 90.0);
    let LiveStop::Unknown { reason } = k.second().await else { panic!() };
    assert!(reason.contains("XXX to CHF"), "{reason}");
    watches().insert(k.account.id, Watch { state: Some(LiveStop::Unknown { reason }), ..Default::default() });
    assert!(k.sends("ESH7", Side::Buy, 1.0).await.unwrap_err().contains("cannot be checked"));
    watches().remove(&k.account.id);
}

#[tokio::test]
async fn a_broker_never_tested_live_closes_once_its_owner_acknowledged_it() {
    let mut k = desk!(open());
    k.venue().untested = true;
    sqlx::query("INSERT INTO broker_live_untested (account_id, statement) VALUES ($1, 'x')").bind(k.account.id).execute(&k.state.pool).await.unwrap();
    k.venue().trade("ESH7", 1.0, 6000.0);
    k.price("ESH7", 5700.0);
    k.second().await;
    k.closed().await;
    assert_eq!(k.left(), (NONE, NONE));
}

/// On the real clock, with no page: closed within two seconds of the price, then off with the
/// option.
#[tokio::test]
async fn the_server_closes_by_itself_on_the_real_clock() {
    let k = desk!(open());
    k.venue().trade("ESH7", 1.0, 6000.0);
    watches().insert(k.account.id, Watch::default());
    let task = tokio::spawn(follow(k.state.clone(), k.account.id));
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(show(&k.state, &k.account, vec![]).await.unwrap(), watching(0.0));
    let started = Instant::now();
    k.price("ESH7", 5750.0);
    while !k.venue().held.is_empty() {
        assert!(started.elapsed() < Duration::from_secs(2), "not closed within 2 s");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(show(&k.state, &k.account, vec![]).await.unwrap(), fired(250.0), "it stays said");
    store::set_limits(&k.state.pool, k.account.id, &Limits::default()).await.unwrap();
    tokio::time::timeout(Duration::from_secs(3), task).await.unwrap().unwrap();
    assert_eq!(show(&k.state, &k.account, vec![]).await.unwrap(), LiveStop::Off);
}

// ── The result of a day, alone ────────────────────────────────────────────────

/// 1000 random days of trades on two instruments, longs, shorts, reversals and positions held
/// from the day before, against a ledger kept apart in whole cents: the same result at every
/// step, to the cent.
#[test]
fn the_result_of_random_days_matches_a_ledger_kept_apart() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut rnd = |n: i64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as i64
    };
    for _ in 0..1000 {
        let points = [1, [2, 5, 20, 50][rnd(4) as usize]];
        let mut rows = BTreeMap::new();
        // Size held, price now and cash, per instrument; prices in quarters of a point.
        let mut ledger = Vec::new();
        for (i, point) in points.iter().enumerate() {
            let (held, px) = (rnd(7) - 3, 4 * (1000 + rnd(20_000)));
            let mut r = Row::new(&format!("S{i}"), "future", "USD", false);
            r.held = Decimal::from(held * point);
            r.base = Some(Decimal::new(px * 25, 2));
            r.ids = vec![format!("S{i}")];
            rows.insert(format!("S{i}"), r);
            // The day starts with what is held paid for at the price of then.
            ledger.push((held, px, -held * px * 25 * point));
        }
        let fills = Fills { at: Instant::now(), held: BTreeMap::new(), list: vec![] };
        let mut snap = Snapshot { at: Instant::now(), period: OffsetDateTime::UNIX_EPOCH, equity: Decimal::ONE, currency: "USD".into(), rows, fills, points: HashMap::new() };
        for step in 0..60 {
            let i = rnd(2) as usize;
            ledger[i].1 += rnd(41) - 20;
            let (held, px, _) = ledger[i];
            let size = rnd(9) - 4;
            if size != 0 {
                let price = px as f64 / 4.0;
                let e = Execution { symbol: format!("S{i}"), side: if size > 0 { "buy" } else { "sell" }.into(), qty: size.abs() as f64, price, ..blank() };
                let r = snap.rows.get_mut(&format!("S{i}")).unwrap();
                r.fill(&e, points[i] as f64).unwrap();
                r.held += Decimal::from(size * points[i]);
                ledger[i] = (held + size, px, ledger[i].2 - size * px * 25 * points[i]);
            }
            let quotes = ledger.iter().enumerate().map(|(i, l)| (format!("S{i}"), Quote { price: Some(l.1 as f64 / 4.0), point_value: None })).collect();
            let cents: i64 = ledger.iter().zip(points).map(|((held, px, cash), point)| held * px * 25 * point + cash).sum();
            assert_eq!(snap.loss(&Limits::default(), &quotes), Ok(Decimal::new(-cents, 2)), "step {step}");
        }
    }
}

fn blank() -> Execution {
    let mut v = Venue::default();
    v.specs.insert("X".into(), Spec { class: "future", point: 1.0, currency: "USD" });
    v.trade("X", 1.0, 1.0);
    v.fills.remove(0)
}

/// An inverse perpetual: 10 000 USD long from 50 000 to 40 000 loses 10000 x (1/40000 - 1/50000)
/// = 0.05 BTC, worth 2000 USD at 40 000.
#[test]
fn a_book_sized_in_dollars_is_not_linear_in_the_price() {
    let mut r = Row::new("BTC-PERPETUAL", "crypto", "BTC", true);
    r.held = Decimal::from(10_000);
    r.fill(&Execution { qty: 10_000.0, price: 50_000.0, ..blank() }, 1.0).unwrap();
    r.ids = vec!["b".into()];
    let quotes = [("b".to_string(), Quote { price: Some(40_000.0), point_value: None })].into();
    assert_eq!(r.result(&quotes).unwrap().round_dp(6), Decimal::from(-2000));
}

#[test]
fn the_point_value_set_in_symbol_info_counts_for_a_future_stated_at_one() {
    assert_eq!(multiplier(1.0, "future", Some(50.0)), 50.0);
    assert_eq!(multiplier(20.0, "future", Some(50.0)), 20.0, "the broker's own comes first");
    assert_eq!(multiplier(0.01, "crypto", Some(50.0)), 0.01, "a venue's contract size is not replaced");
}
