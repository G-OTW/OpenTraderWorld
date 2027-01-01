//! Goal metrics fed by the Trading Journal.
//!
//! A goal's KPI may carry a `source`: one journal statistic, a bound ("at least" / "at
//! most") and the trades it counts. Its value is computed on read by `journal::breakdown`,
//! the code behind the journal's own page, so the two screens always show the same figure
//! and any change to a trade moves the goal. Nothing computed is ever stored.
//!
//! The goal's deadline bounds the trades: a goal "before 31 March" reads the trades up to
//! the end of that day, in the app's timezone, and stands still afterwards.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use time::{Date, Duration, OffsetDateTime};
use time_tz::Tz;
use uuid::Uuid;

use otw_store::goals::Goal;
use otw_store::journal::{self, Breakdown, TradeFilter};

/// Every statistic a goal can follow: the figures of the journal's breakdown page.
pub(crate) const METRICS: [&str; 22] = [
    "current_equity",
    "realized_pnl",
    "return_pct",
    "win_rate",
    "profit_factor",
    "expectancy",
    "sharpe",
    "sortino",
    "max_drawdown",
    "closed_count",
    "avg_win",
    "avg_loss",
    "best_trade",
    "worst_trade",
    "total_fees",
    "account_costs",
    "adjusted_pnl",
    "adjusted_equity",
    "all_in_costs",
    "invested_capital",
    "peak_margin",
    "return_on_margin",
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Bound {
    /// At least the target.
    Gte,
    /// At most the target.
    Lte,
}

/// The `source` object of a KPI, as stored.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Source {
    /// `journal`, the only source there is.
    pub kind: String,
    pub metric: String,
    pub op: Bound,
    /// The journal it reads; null = all of them.
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub strategy_id: Option<Uuid>,
    /// Currency the target is written in. The statistic is computed in it, so changing the
    /// journal's display currency never changes what a goal asks for.
    pub currency: String,
}

/// Check a KPI's `source` and write it back in its stored shape, without the figures that
/// are computed on read. `Ok` and untouched for a KPI the user fills by hand.
pub(crate) fn normalize(kpi: &mut Value) -> Result<(), String> {
    let Some(obj) = kpi.as_object_mut() else { return Ok(()) };
    obj.remove("live");
    let raw = match obj.get("source") {
        None => return Ok(()),
        Some(Value::Null) => {
            obj.remove("source");
            return Ok(());
        }
        Some(v) => v.clone(),
    };
    let mut src: Source = serde_json::from_value(raw).map_err(|e| format!("bad source: {e}"))?;
    if src.kind != "journal" {
        return Err("source kind must be 'journal'".into());
    }
    if !METRICS.contains(&src.metric.as_str()) {
        return Err(format!("unknown journal metric '{}', expected one of: {}", src.metric, METRICS.join(", ")));
    }
    src.currency = src.currency.trim().to_uppercase();
    if src.currency.is_empty() || src.currency.len() > 10 || !src.currency.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("source currency must be a currency code".into());
    }
    if !obj.get("target").and_then(Value::as_f64).is_some_and(f64::is_finite) {
        return Err("a journal metric needs a numeric target".into());
    }
    obj.insert("source".into(), serde_json::to_value(&src).map_err(|e| e.to_string())?);
    obj.insert("current".into(), json!(0));
    obj.insert("reached".into(), json!(false));
    Ok(())
}

/// The statistic's value, in the unit the journal page shows it (a win rate in percent).
/// `None` when the journal has nothing to compute it from.
fn value_of(bd: &Breakdown, metric: &str) -> Option<f64> {
    // Account costs belong to no strategy, so a strategy-scoped goal has no such figure.
    let costs = bd.account_costs_applied.then_some(bd.account_costs);
    match metric {
        "current_equity" => Some(bd.current_equity),
        "realized_pnl" => Some(bd.realized_pnl),
        "return_pct" => bd.return_pct,
        "win_rate" => bd.win_rate.map(|r| r * 100.0),
        "profit_factor" => bd.profit_factor,
        "expectancy" => bd.expectancy,
        "sharpe" => bd.sharpe,
        "sortino" => bd.sortino,
        "max_drawdown" => bd.max_drawdown,
        "closed_count" => Some(bd.closed_count as f64),
        "avg_win" => bd.avg_win,
        "avg_loss" => bd.avg_loss,
        "best_trade" => bd.best_trade,
        "worst_trade" => bd.worst_trade,
        "total_fees" => Some(bd.total_fees),
        "account_costs" => costs,
        "adjusted_pnl" => costs.map(|_| bd.adjusted_pnl),
        "adjusted_equity" => costs.map(|c| bd.current_equity + c),
        // Trade fees are a positive cost, account costs are signed (negative = cost).
        "all_in_costs" => costs.map(|c| bd.total_fees - c),
        "invested_capital" => Some(bd.invested_capital),
        "peak_margin" => Some(bd.peak_margin),
        "return_on_margin" => bd.return_on_margin,
        _ => None,
    }
}

/// Whether the bound holds, and how far along it is (0 to 1; 1 only when it holds). A
/// floating-point crumb under the target still counts as the target.
fn measure(value: f64, op: Bound, target: f64) -> (bool, f64) {
    let eps = 1e-9 * target.abs().max(1.0);
    let reached = match op {
        Bound::Gte => value >= target - eps,
        Bound::Lte => value <= target + eps,
    };
    let progress = match op {
        _ if reached => 1.0,
        // Only a positive target is a distance to travel; a ceiling is kept or broken.
        Bound::Gte if target > 0.0 => (value / target).clamp(0.0, 1.0),
        _ => 0.0,
    };
    (reached, progress)
}

/// The last instant of `day` in `tz`.
fn end_of_day(tz: &Tz, day: Date) -> OffsetDateTime {
    let next = day.next_day().unwrap_or(day);
    crate::automator::schedule::at_local(tz, next, 0, 0)
        .unwrap_or_else(|| next.midnight().assume_utc())
        - Duration::microseconds(1)
}

/// Fill the journal-fed KPIs of `goals`: `current` and `reached` like any other KPI, plus a
/// `live` object (`state`: ok | no_data | unavailable, `value`, `progress`, the names of the
/// journal and strategy it reads). Goals without one cost no query.
pub(crate) async fn hydrate(pool: &PgPool, goals: &mut [Goal]) -> anyhow::Result<()> {
    let fed = |k: &Value| k.get("source").is_some_and(Value::is_object);
    if !goals.iter().any(|g| g.kpis.as_array().is_some_and(|a| a.iter().any(fed))) {
        return Ok(());
    }
    let categories = journal::category_names(pool).await?;
    let strategies = journal::strategy_names(pool).await?;
    let tz_name = otw_store::settings::get_or(pool, "default_timezone", "UTC").await?;
    let tz = time_tz::timezones::get_by_name(&tz_name).unwrap_or(time_tz::timezones::db::UTC);
    // Several metrics often read the same trades: one breakdown per distinct scope.
    type Scope = (Option<Uuid>, Option<Uuid>, Option<Date>, String);
    let mut seen: HashMap<Scope, Breakdown> = HashMap::new();

    for goal in goals.iter_mut() {
        let deadline = goal.deadline;
        let Some(kpis) = goal.kpis.as_array_mut() else { continue };
        for kpi in kpis.iter_mut().filter(|k| fed(k)) {
            let parsed = serde_json::from_value::<Source>(kpi["source"].clone()).ok();
            let target = kpi.get("target").and_then(Value::as_f64);
            let (Some(src), Some(target)) = (parsed, target) else {
                set_live(kpi, "unavailable", None, (false, 0.0), None, None);
                continue;
            };
            let category = src.category_id.map(|id| categories.get(&id));
            let strategy = src.strategy_id.map(|id| strategies.get(&id));
            let names = (category.flatten().cloned(), strategy.flatten().cloned());
            // A deleted journal or strategy is said, never widened to every trade.
            if category == Some(None) || strategy == Some(None) {
                set_live(kpi, "unavailable", None, (false, 0.0), names.0, names.1);
                continue;
            }
            let scope = (src.category_id, src.strategy_id, deadline, src.currency.clone());
            if !seen.contains_key(&scope) {
                let filter = TradeFilter {
                    category_id: src.category_id,
                    strategy_id: src.strategy_id,
                    until: deadline.map(|d| end_of_day(tz, d)),
                    ..Default::default()
                };
                let bd = journal::breakdown(pool, &filter, &src.currency).await?;
                seen.insert(scope.clone(), bd);
            }
            match value_of(&seen[&scope], &src.metric).filter(|v| v.is_finite()) {
                Some(v) => set_live(kpi, "ok", Some(v), measure(v, src.op, target), names.0, names.1),
                None => set_live(kpi, "no_data", None, (false, 0.0), names.0, names.1),
            }
        }
    }
    Ok(())
}

fn set_live(
    kpi: &mut Value,
    state: &str,
    value: Option<f64>,
    (reached, progress): (bool, f64),
    category: Option<String>,
    strategy: Option<String>,
) {
    kpi["current"] = json!(value);
    kpi["reached"] = json!(reached);
    kpi["live"] = json!({
        "state": state,
        "value": value,
        "progress": progress,
        "category": category,
        "strategy": strategy,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::{date, datetime};

    fn kpi(source: Value) -> Value {
        json!({ "name": "Equity", "target": 15000, "points": 1, "current": 99, "reached": true,
                "live": { "value": 99 }, "source": source })
    }

    #[test]
    fn a_source_is_stored_without_its_computed_figures() {
        let mut k = kpi(json!({ "kind": "journal", "metric": "current_equity", "op": "gte", "currency": "usd", "junk": 1 }));
        normalize(&mut k).unwrap();
        assert_eq!(
            k,
            json!({ "name": "Equity", "target": 15000, "points": 1, "current": 0, "reached": false,
                    "source": { "kind": "journal", "metric": "current_equity", "op": "gte",
                                "category_id": null, "strategy_id": null, "currency": "USD" } })
        );
    }

    #[test]
    fn a_manual_kpi_is_left_alone() {
        let mut k = json!({ "name": "Books", "target": 5, "current": 2, "reached": false, "points": 1 });
        let before = k.clone();
        normalize(&mut k).unwrap();
        assert_eq!(k, before);
    }

    #[test]
    fn a_bad_source_is_refused() {
        for (src, why) in [
            (json!({ "kind": "wealth", "metric": "sharpe", "op": "gte", "currency": "USD" }), "kind"),
            (json!({ "kind": "journal", "metric": "luck", "op": "gte", "currency": "USD" }), "unknown"),
            (json!({ "kind": "journal", "metric": "sharpe", "op": "eq", "currency": "USD" }), "bad source"),
            (json!({ "kind": "journal", "metric": "sharpe", "op": "gte", "currency": "" }), "currency"),
            (json!({ "kind": "journal", "metric": "sharpe", "op": "gte", "currency": "USD", "category_id": "x" }), "bad source"),
        ] {
            let e = normalize(&mut kpi(src)).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        let mut k = kpi(json!({ "kind": "journal", "metric": "sharpe", "op": "gte", "currency": "USD" }));
        k["target"] = json!("55%");
        assert!(normalize(&mut k).unwrap_err().contains("target"));
    }

    #[test]
    fn bounds_and_progress() {
        assert_eq!(measure(7500.0, Bound::Gte, 15000.0), (false, 0.5));
        assert_eq!(measure(15000.0, Bound::Gte, 15000.0), (true, 1.0));
        assert_eq!(measure(0.1 + 0.2, Bound::Lte, 0.3), (true, 1.0));
        assert_eq!(measure(-200.0, Bound::Gte, 1000.0), (false, 0.0));
        // An average loss no worse than -50.
        assert_eq!(measure(-40.0, Bound::Gte, -50.0), (true, 1.0));
        assert_eq!(measure(-60.0, Bound::Gte, -50.0), (false, 0.0));
        // A drawdown ceiling is kept or broken.
        assert_eq!(measure(8.0, Bound::Lte, 10.0), (true, 1.0));
        assert_eq!(measure(12.0, Bound::Lte, 10.0), (false, 0.0));
    }

    #[test]
    fn a_deadline_lasts_its_whole_local_day() {
        let tz = time_tz::timezones::get_by_name("Europe/Paris").unwrap();
        assert_eq!(end_of_day(tz, date!(2026 - 03 - 31)), datetime!(2026-03-31 21:59:59.999999 UTC));
        assert_eq!(end_of_day(tz, date!(2026 - 12 - 31)), datetime!(2026-12-31 22:59:59.999999 UTC));
    }
}
