//! HTTP API for the user's risk limits, the halt policy and the global kill switch
//! (`brokers::risk`).
//!
//! - `GET  /api/brokers/risk`               policy, halts in force, every account's limits
//! - `PUT  /api/brokers/risk/policy`        how halts end (hour | day | week | manual, password lift)
//! - `PUT  /api/brokers/{id}/risk`          one account's limits
//! - `POST /api/brokers/{id}/risk/live`     where the live stop stands; a chart page adds the prices it shows
//! - `POST /api/brokers/kill-switch`        cancel every working order on every trading account, then halt them all
//! - `POST /api/brokers/halts/lift`         lift one halt (`{id}`) or every one (`{}`)
//! - `POST /api/brokers/chart-freeze`       freeze new chart entries for ten minutes, cancel working ones
//!
//! Changing limits or the policy and lifting a halt ask for the password (`reauth_once_required`,
//! answered by the client's password prompt): each of them can open more risk. The kill switch
//! asks nothing, like cancelling: it only takes risk off, and neither does the charts' freeze, which
//! has no lift at all: it ends at its fixed end, server time. The live stop asks nothing either:
//! it acts only when the limit the user set is reached. Demo mode denies `/api/brokers`
//! wholesale, and none of this is in the MCP catalog.

use axum::{
    extract::{Path, State},
    routing::{get, post, put},
    Json, Router,
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::brokers::{live_stop, risk};
use crate::{brokers_api, security, ApiError, AppState};
use otw_store::broker_risk::{self as store, Limits, Policy};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/brokers/risk", get(overview))
        .route("/api/brokers/risk/policy", put(set_policy))
        .route("/api/brokers/{id}/risk", put(set_limits))
        .route("/api/brokers/{id}/risk/live", post(live_stop))
        .route("/api/brokers/kill-switch", post(kill_switch))
        .route("/api/brokers/halts/lift", post(lift))
        .route("/api/brokers/chart-freeze", post(freeze_charts))
}

async fn overview(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let now = OffsetDateTime::now_utc();
    let policy = store::policy(&state.pool).await?;
    let halts = store::halts(&state.pool, None, now).await?;
    let limits: serde_json::Map<String, Value> = store::all_limits(&state.pool)
        .await?
        .into_iter()
        .map(|(id, l)| (id.to_string(), serde_json::to_value(l).unwrap_or(Value::Null)))
        .collect();
    let (start, next) = risk::period(&policy.reset, &policy.timezone, now);
    let freeze = store::chart_freeze(&state.pool, now).await?;
    Ok(Json(json!({
        "policy": policy,
        "halts": halts,
        "chart_freeze": freeze.map(|until| json!({ "until": rfc(until) })),
        "limits": limits,
        "period": { "start": rfc(start), "next": rfc(next) },
    })))
}

fn rfc(t: OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

async fn set_policy(State(state): State<AppState>, jar: CookieJar, Json(p): Json<Policy>) -> Result<Json<Value>, ApiError> {
    if !["hour", "day", "week", "manual"].contains(&p.reset.as_str()) {
        return Err(ApiError::bad_request("reset is hour, day, week or manual"));
    }
    if time_tz::timezones::get_by_name(p.timezone.trim()).is_none() {
        return Err(ApiError::bad_request(&format!("{:?} is not a time zone name (Europe/Paris, America/New_York, UTC)", p.timezone)));
    }
    if p.reset == "manual" && !p.password_lift {
        return Err(ApiError::bad_request("a halt that never ends on its own must be lifted with the password: keep password lifting on"));
    }
    // Turned off, password lifting stays off while a halt is in force: turning it back on (or
    // going manual, which needs it) would be a way around the halt. A drift does not count, it
    // is always acknowledged with the password.
    if p.password_lift && !store::policy(&state.pool).await?.password_lift {
        let now = OffsetDateTime::now_utc();
        let halts = store::halts(&state.pool, None, now).await?;
        if let Some(until) = halts.iter().filter(|h| h.reason != crate::brokers::reconcile::DRIFT).map(|h| h.until).max() {
            let until = until.map(rfc).unwrap_or_else(|| "it is lifted".into());
            return Err(ApiError::bad_request(&format!(
                "a halt is in force and lifting with the password was off: it can be turned back on once the halt ends ({until})"
            )));
        }
    }
    security::require_password_once(&jar)?;
    let p = Policy { timezone: p.timezone.trim().to_string(), ..p };
    store::set_policy(&state.pool, &p).await?;
    Ok(Json(json!({ "policy": p })))
}

async fn set_limits(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Json(l): Json<Limits>) -> Result<Json<Value>, ApiError> {
    let (connector, _, account) = brokers_api::resolve(&state, id, None).await?;
    let l = scoped(l)?;
    if !l.loss_symbols.is_empty() && !connector.capability().positions {
        return Err(ApiError::bad_request("this account holds assets, not positions: its live stop covers the whole account"));
    }
    risk::validate(&l).map_err(|e| ApiError::bad_request(&format!("{e:#}")))?;
    security::require_password_once(&jar)?;
    store::set_limits(&state.pool, account.id, &l).await?;
    Ok(Json(json!({ "limits": l })))
}

/// What goes with a limit goes away without it: the percentage and the live stop without a loss
/// limit, the assets without the live stop, the account's result without assets.
fn scoped(mut l: Limits) -> Result<Limits, ApiError> {
    l.max_loss_pct &= l.max_loss.is_some();
    l.max_loss_flatten &= l.max_loss.is_some();
    let mut symbols: Vec<String> = Vec::new();
    for s in l.loss_symbols.iter().filter(|_| l.max_loss_flatten).map(|s| s.trim().to_uppercase()) {
        if s.len() > 64 || !s.chars().any(|c| c.is_ascii_alphanumeric()) {
            return Err(ApiError::bad_request(&format!("{s:?} is not an asset")));
        }
        if !symbols.contains(&s) {
            symbols.push(s);
        }
    }
    if symbols.len() > SHOWN_MAX {
        return Err(ApiError::bad_request(&format!("a live stop lists at most {SHOWN_MAX} assets")));
    }
    l.loss_on_account &= !symbols.is_empty();
    l.loss_symbols = symbols;
    Ok(l)
}

#[derive(Deserialize)]
struct LiveStopBody {
    #[serde(default)]
    positions: Vec<live_stop::Shown>,
}

/// Positions a page may show of one account, and the length of an id.
const SHOWN_MAX: usize = 200;

/// Where the live stop stands on the account (`brokers::live_stop`), which takes the prices of
/// the positions the chart page shows on the way.
async fn live_stop(State(state): State<AppState>, Path(id): Path<Uuid>, Json(b): Json<LiveStopBody>) -> Result<Json<Value>, ApiError> {
    if b.positions.len() > SHOWN_MAX || b.positions.iter().any(|p| p.id.is_empty() || p.id.len() > SHOWN_MAX) {
        return Err(ApiError::bad_request("name the positions shown by the broker's id"));
    }
    let account = otw_store::brokers::get(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("broker account not found"))?;
    if !account.trades() {
        return Err(ApiError::bad_request(&format!("trading is off for “{}”", account.name)));
    }
    let out = live_stop::show(&state, &account, b.positions).await?;
    Ok(Json(serde_json::to_value(out).unwrap_or(Value::Null)))
}

/// Every working order on every trading account cancelled at its broker (orders placed
/// elsewhere included), each cancel written to its audit log; then every account halted. An
/// account whose broker could not be reached is named, and the halt holds for it too.
async fn kill_switch(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    kill_all(&state).await.map(Json)
}

/// The kill switch itself, for the route and for a chart guard that fires it.
pub(crate) async fn kill_all(state: &AppState) -> Result<Value, ApiError> {
    let policy = store::policy(&state.pool).await?;
    let halt = store::add_halt(&state.pool, None, "kill_switch", "", risk::halt_until(&policy, OffsetDateTime::now_utc())).await?;
    // Nothing armed fires once the halt lifts: the user re-arms knowingly.
    crate::brokers::dispatch::disarm_logged(state, None, "kill switch").await;
    let mut results = serde_json::Map::new();
    for account in otw_store::brokers::list(&state.pool).await?.into_iter().filter(|a| a.trades()) {
        let id = account.id;
        let out = match brokers_api::resolve(state, id, None).await {
            Ok((connector, settings, account)) => {
                match brokers_api::audited(state, &account, "cancel_all", json!({ "kill_switch": true }), connector.cancel_all(&settings)).await {
                    Ok(n) => json!({ "name": account.name, "cancelled": n }),
                    Err(e) => json!({ "name": account.name, "error": e.message() }),
                }
            }
            Err(e) => json!({ "error": e.message() }),
        };
        results.insert(id.to_string(), out);
    }
    crate::security_events::log("trading_kill_switch", &format!("kill switch: {} account(s)", results.len()));
    Ok(json!({ "halt": halt, "accounts": results }))
}

/// The charts' freeze: for ten minutes an order from a chart that does not reduce is refused on
/// every account ([`risk::gate`]), and every entry working now on an account the charts trade
/// is cancelled at its broker, each cancel written to the audit log. Started again while it
/// runs, the later end holds. Nothing ends it sooner.
async fn freeze_charts(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let until = store::freeze_charts(&state.pool, OffsetDateTime::now_utc() + risk::FREEZE).await?;
    let mut results = serde_json::Map::new();
    let charts = "histviz";
    for account in otw_store::brokers::list(&state.pool).await?.into_iter().filter(|a| a.trades() && a.allows(charts)) {
        let id = account.id;
        let out = match brokers_api::resolve(&state, id, None).await {
            Ok((connector, settings, account)) => match cancel_entries(&state, connector.as_ref(), &settings, &account).await {
                Ok(n) => json!({ "name": account.name, "cancelled": n }),
                Err(e) => json!({ "name": account.name, "error": e }),
            },
            Err(e) => json!({ "error": e.message() }),
        };
        results.insert(id.to_string(), out);
    }
    crate::security_events::log("trading_chart_freeze", &format!("charts frozen for new entries until {}", rfc(until)));
    Ok(Json(json!({ "until": rfc(until), "accounts": results })))
}

/// Cancel the account's working entries ([`risk::freeze_cancels`]): how many went, or the
/// first failure in words.
async fn cancel_entries(
    state: &AppState,
    connector: &dyn crate::brokers::Broker,
    settings: &std::collections::HashMap<String, String>,
    account: &otw_store::brokers::BrokerRow,
) -> Result<usize, String> {
    let http = crate::brokers::client().map_err(|e| format!("{e:#}"))?;
    let orders = connector.orders(&http, settings).await.map_err(|e| format!("{e:#}"))?;
    // What is held, by symbol, decides whether an unlinked order shrinks it. Unread, every
    // unlinked order counts as an entry.
    let mut held: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    if let Ok(rows) = connector.positions(&http, settings).await {
        for p in rows {
            *held.entry(p.symbol.to_uppercase()).or_default() += if p.side == "short" { -p.qty.abs() } else { p.qty.abs() };
        }
    }
    let spot_only = connector.capability().spot_only;
    let mut n = 0;
    let mut failed = None;
    for o in orders.iter().filter(|o| risk::freeze_cancels(o, held.get(&o.symbol.to_uppercase()).copied(), spot_only)) {
        let request = json!({ "order": o.id, "chart_freeze": true });
        match brokers_api::audited(state, account, "cancel", request, connector.cancel(settings, &o.id)).await {
            Ok(()) => n += 1,
            Err(e) => {
                failed.get_or_insert_with(|| format!("{}: {}", o.id, e.message()));
            }
        }
    }
    failed.map_or(Ok(n), Err)
}

#[derive(Deserialize)]
struct LiftBody {
    #[serde(default)]
    id: Option<i64>,
}

/// Lift a halt before it ends on its own, with the password, when the policy allows it. A
/// manual policy always does: the password is then the only way out.
async fn lift(State(state): State<AppState>, jar: CookieJar, Json(b): Json<LiftBody>) -> Result<Json<Value>, ApiError> {
    let policy = store::policy(&state.pool).await?;
    let now = OffsetDateTime::now_utc();
    let halts = store::halts(&state.pool, None, now).await?;
    let wanted: Vec<_> = halts.iter().filter(|h| b.id.is_none_or(|id| h.id == id)).collect();
    if wanted.is_empty() {
        return Err(ApiError::bad_request("no halt in force to lift"));
    }
    // A drift is acknowledged, not waited out: the password always lifts it.
    let acknowledging = wanted.iter().all(|h| h.reason == crate::brokers::reconcile::DRIFT);
    if !policy.password_lift && policy.reset != "manual" && !acknowledging {
        let until = wanted.iter().filter_map(|h| h.until).max().map(rfc).unwrap_or_default();
        return Err(ApiError::bad_request(&format!(
            "halts end on their own ({until}) and lifting them sooner is off: turn on lifting with the password in Settings, Brokers"
        )));
    }
    security::require_password_once(&jar)?;
    let mut n = 0;
    for h in wanted {
        n += store::lift(&state.pool, Some(h.id)).await?;
    }
    crate::security_events::log("trading_halt_lifted", &format!("{n} trading halt(s) lifted"));
    Ok(Json(json!({ "lifted": n })))
}
