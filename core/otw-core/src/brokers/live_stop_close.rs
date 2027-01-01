//! Closing an account at its loss limit: its working orders cancelled, then the positions held
//! at that moment closed at the market, until they are flat.
//!
//! - **Only what was held then.** The positions are listed once; one opened elsewhere later, or
//!   again on the same instrument once flat, is left alone.
//! - **Only the assets in scope** (`live_stop::covers`), orders and positions alike.
//! - **Sent again, never doubled.** A close the broker refused is sent again; one still working
//!   there (a closed market) is waited for.
//! - **Ends with the halt**: lifted by the user or over, what is still open is theirs again.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use otw_connector_model::OrderStatus;
use otw_store::brokers::BrokerRow;
use uuid::Uuid;

use super::live_stop::{covers, halted};
use super::{Broker, Lookup, Position};
use crate::AppState;

type Settings = HashMap<String, String>;

/// After the closes went out: how often, and how long, the account is read until it is flat.
const FLAT_EVERY: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 1000 });
const FLAT_WITHIN: Duration = Duration::from_millis(if cfg!(test) { 200 } else { 10_000 });
/// Between two attempts on what is still open: doubled each time up to the longest.
const RETRY_FIRST: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 5000 });
const RETRY_MAX: Duration = Duration::from_millis(if cfg!(test) { 40 } else { 60_000 });

/// Accounts being closed now.
static CLOSING: LazyLock<Mutex<HashSet<Uuid>>> = LazyLock::new(Default::default);

struct Closing(Uuid);

impl Closing {
    fn start(id: Uuid) -> Option<Closing> {
        // Built only once taken, and out of the lock: dropping one takes the lock again.
        let taken = CLOSING.lock().unwrap_or_else(|e| e.into_inner()).insert(id);
        taken.then(|| Closing(id))
    }
}

impl Drop for Closing {
    fn drop(&mut self) {
        CLOSING.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

#[cfg(test)]
pub(super) fn closing(id: Uuid) -> bool {
    CLOSING.lock().unwrap_or_else(|e| e.into_inner()).contains(&id)
}

/// Close the account, or the assets of `scope` when it names some.
pub fn close(state: &AppState, account: &BrokerRow, scope: &[String]) {
    let Some(closing) = Closing::start(account.id) else { return };
    let mut job = Job { state: state.clone(), account: account.clone(), scope: scope.to_vec(), open: None, closed: 0, cancelled: None, sent: HashMap::new() };
    tokio::spawn(async move {
        let _closing = closing;
        job.run().await;
    });
}

struct Job {
    state: AppState,
    account: BrokerRow,
    scope: Vec<String>,
    /// The positions to close, the broker's id and the symbol, once they were listed.
    open: Option<HashMap<String, String>>,
    closed: usize,
    /// Orders cancelled, once every one was.
    cancelled: Option<usize>,
    /// The close sent for each position.
    sent: HashMap<String, String>,
}

impl Job {
    async fn run(&mut self) {
        let mut told = String::new();
        let mut wait = RETRY_FIRST;
        loop {
            let left = self.attempt().await;
            let done = format!("{} working order(s) cancelled, {} position(s) closed at the market.", self.cancelled.unwrap_or(0), self.closed);
            let summary = if left.is_empty() { done } else { format!("{done} Tried again until done, check at the broker: {}.", left.join("; ")) };
            if summary != told {
                crate::security_events::log("trading_loss_flatten", &format!("loss limit on “{}”: {summary}", self.account.name));
                super::reconcile::notify_flatten(&self.state, &self.account, &summary);
                told = summary;
            }
            if left.is_empty() {
                return;
            }
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(RETRY_MAX);
            if matches!(halted(&self.state, self.account.id).await, Ok(false)) {
                return;
            }
        }
    }

    /// One go at what is left; answers what still is, in words.
    async fn attempt(&mut self) -> Vec<String> {
        let (connector, settings, account) = match crate::brokers_api::resolve(&self.state, self.account.id, None).await {
            Ok(v) => v,
            Err(e) => return vec![format!("the account could not be opened: {}", e.message())],
        };
        let http = match super::client() {
            Ok(h) => h,
            Err(e) => return vec![format!("{e:#}")],
        };
        let mut left = Vec::new();
        // Closes of an earlier go that may still fill: left alone, and nothing is cancelled
        // under them.
        let mut waiting = HashSet::new();
        for (native, key) in &self.sent {
            if self.is_open(native) && may_fill(&self.state, account.id, connector.as_ref(), &settings, native, key).await {
                waiting.insert(native.clone());
            }
        }
        if self.cancelled.is_none() {
            if waiting.is_empty() {
                match self.cancel(connector.as_ref(), &settings, &http).await {
                    Ok(n) => self.cancelled = Some(n),
                    Err(e) => left.push(format!("cancelling the working orders: {e}")),
                }
            } else {
                left.push("the working orders are cancelled once the closes are done".into());
            }
        }
        // A spot account holds assets, not positions: there is none to close.
        if !connector.capability().positions {
            return left;
        }
        let rows = match held(connector.as_ref(), &settings, &http).await {
            Ok(r) => r,
            Err(e) => {
                left.push(e);
                return left;
            }
        };
        if self.open.is_none() {
            let mine = rows.iter().filter(|p| covers(&self.scope, &p.symbol, &p.asset_class));
            self.open = Some(mine.map(|p| (id_of(p), p.symbol.clone())).collect());
        }
        self.settle(&rows);
        let mut why: HashMap<String, String> = HashMap::new();
        for p in &rows {
            let native = id_of(p);
            if !self.is_open(&native) {
                continue;
            }
            if waiting.contains(&native) {
                why.insert(native, "its close is working at the broker".into());
                continue;
            }
            let key = crate::alert_trade::mint_key();
            self.sent.insert(native.clone(), key.clone());
            if let Err(e) = super::chart_guards::close_at_market(&self.state, &account, connector.as_ref(), &settings, p, &key, "loss_limit", "loss_limit").await {
                why.insert(native, e);
            }
        }
        // Flat once the broker says so, not because the closes were accepted.
        let deadline = Instant::now() + FLAT_WITHIN;
        while self.open.as_ref().is_some_and(|o| !o.is_empty()) {
            let late = Instant::now() >= deadline;
            match held(connector.as_ref(), &settings, &http).await {
                Ok(rows) => self.settle(&rows),
                Err(e) if late => left.push(e),
                Err(_) => {}
            }
            if late {
                break;
            }
            tokio::time::sleep(FLAT_EVERY).await;
        }
        for (native, symbol) in self.open.iter().flatten() {
            left.push(format!("{symbol} still open{}", why.get(native).map(|w| format!(" ({w})")).unwrap_or_default()));
        }
        left
    }

    fn is_open(&self, native: &str) -> bool {
        self.open.as_ref().is_some_and(|o| o.contains_key(native))
    }

    /// Positions no longer held are done with: what opens under the same id later is new.
    fn settle(&mut self, rows: &[Position]) {
        if let Some(open) = &mut self.open {
            let before = open.len();
            open.retain(|native, _| rows.iter().any(|p| id_of(p) == *native));
            self.closed += before - open.len();
        }
    }

    /// Every working order in scope cancelled, those placed elsewhere included: how many.
    async fn cancel(&self, connector: &dyn Broker, settings: &Settings, http: &reqwest::Client) -> Result<usize, String> {
        use crate::brokers_api::audited;
        let request = serde_json::json!({ "loss_limit": true });
        if self.scope.is_empty() {
            return audited(&self.state, &self.account, "cancel_all", request, connector.cancel_all(settings)).await.map_err(|e| e.message().to_string());
        }
        let mine = || async {
            let rows = connector.orders(http, settings).await.map_err(|e| format!("{e:#}"))?;
            Ok::<_, String>(rows.into_iter().filter(|o| covers(&self.scope, &o.symbol, &o.asset_class)).collect::<Vec<_>>())
        };
        let orders = mine().await?;
        let mut refused = None;
        for o in &orders {
            let request = serde_json::json!({ "order": o.id, "loss_limit": true });
            if let Err(e) = audited(&self.state, &self.account, "cancel", request, connector.cancel(settings, &o.id)).await {
                refused = Some(e.message().to_string());
            }
        }
        // An exit goes with its entry, so its own cancel is refused: what counts is what is left.
        match refused {
            Some(e) if !mine().await?.is_empty() => Err(e),
            _ => Ok(orders.len()),
        }
    }
}

fn id_of(p: &Position) -> String {
    p.native_id.clone().unwrap_or_default()
}

async fn held(connector: &dyn Broker, settings: &Settings, http: &reqwest::Client) -> Result<Vec<Position>, String> {
    let rows = connector.positions(http, settings).await.map_err(|e| format!("reading the positions: {e:#}"))?;
    Ok(rows.into_iter().filter(|p| p.qty.abs() > 0.0).collect())
}

/// Whether a close already sent may still fill: working at the broker, or not known. One the
/// broker refused, or that never left, may not.
async fn may_fill(state: &AppState, account: Uuid, connector: &dyn Broker, settings: &Settings, native: &str, key: &str) -> bool {
    match otw_store::broker_orders::get(&state.pool, account, key).await {
        Ok(None) => return false,
        Ok(Some(l)) if l.status == "rejected" => return false,
        _ => {}
    }
    match connector.lookup(settings, native, "", key).await {
        Ok(Lookup::Found { status, .. }) => !matches!(status, OrderStatus::Filled | OrderStatus::Cancelled | OrderStatus::Rejected | OrderStatus::Expired),
        Ok(Lookup::NotFound) => false,
        Err(_) => true,
    }
}
