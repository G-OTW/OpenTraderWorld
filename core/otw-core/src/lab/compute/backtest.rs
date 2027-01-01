//! `backtest`: one strategy over each asset. A saved strategy (`strategy_id`) or the engine's
//! settings object (`settings`) runs through the Backtest module's own run route (`POST
//! /api/backtest/run`, so its validation, limits and demo budget apply); runs are kept in the
//! Backtest history only with `save`, each then named `lab:<code>/<TICKER tf>, <date>` and
//! linked to the study as a temporary object. The built-in rule `condition_hold` (`rule`) is
//! computed in the Lab ([`super::hold`]): the engine cannot express it, and the result says so
//! (`engine: "lab"`).
//!
//! An asset that fails keeps a row with its reason; the run is an error, naming the first
//! cause, only when every asset failed.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use uuid::Uuid;

use super::hold::{self, Costs, Rule};
use super::{bound, dataset_ids, load_adjusted, math, num, opt, rfc3339, thin, RunCx, MAX_BARS};
use crate::lab::texts::{self, arg_int, arg_pct, arg_text, said};
use crate::AppState;

/// Points of each equity curve the result keeps.
const CURVE_POINTS: usize = 400;

/// What runs: the engine with settings, or the Lab's own rule.
enum Plan {
    Engine { settings: Value, strategy_id: Option<Uuid>, name: String },
    Rule(Rule),
}

/// A saved strategy's settings, or the ones given, checked the way the run route checks them,
/// so a run that cannot start is refused before anything is recorded. `Err` names the field.
pub fn check_settings(settings: &Value, whose: &str) -> Result<(), String> {
    let s: crate::backtest::Settings =
        serde_json::from_value(settings.clone()).map_err(|e| format!("{whose} cannot run: {e} (Backtest settings)"))?;
    match s.validate() {
        Some(e) => Err(format!("{whose} cannot run: {e}")),
        None => Ok(()),
    }
}

/// The plan of a body, its strategy checked.
async fn plan_of(state: &AppState, body: &Value) -> Result<Plan, String> {
    if let Some(rule) = body.get("rule").filter(|v| v.is_object()) {
        return Rule::parse(rule).map(Plan::Rule);
    }
    let id = body.get("strategy_id").and_then(Value::as_str);
    let inline = body.get("settings").filter(|v| v.as_object().is_some_and(|o| !o.is_empty()));
    match (id, inline) {
        (Some(_), Some(_)) => Err("give strategy_id (a saved Backtest strategy) or settings, not both".into()),
        (Some(id), None) => {
            let id: Uuid = id.parse().map_err(|_| "strategy_id must be a Backtest strategy id".to_string())?;
            let s = otw_store::backtest::get_strategy(&state.pool, id)
                .await
                .map_err(|e| e.to_string())?
                .ok_or_else(|| format!("unknown Backtest strategy {id}: pick one from the Backtest strategies"))?;
            check_settings(&s.settings, &format!("the saved strategy {}", s.name))?;
            Ok(Plan::Engine { settings: s.settings, strategy_id: Some(id), name: s.name })
        }
        (None, Some(s)) => {
            check_settings(s, "the settings")?;
            Ok(Plan::Engine { settings: s.clone(), strategy_id: None, name: "inline settings".to_string() })
        }
        // The engine settings variant picked with nothing in it.
        (None, None) if body.get("settings").is_some() => Err(
            "the engine settings are empty: give the Backtest settings object (mode, entry and exit rules, as a Backtest strategy stores them), or pick a saved strategy or the condition rule".into(),
        ),
        (None, None) => Err("strategy is required: a saved Backtest strategy, or a condition rule".into()),
    }
}

/// Refuse a body whose strategy cannot run, before the run is recorded.
pub async fn precheck(state: &AppState, body: &Value) -> Result<(), String> {
    plan_of(state, body).await.map(|_| ())
}

/// The JSON answer of the run route, or its error.
async fn run_one(state: &AppState, body: Value) -> Result<Value, String> {
    let (status, text) = crate::internal_call::call(state, "POST", "/api/backtest/run", Some(body)).await.map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status.is_success() {
        Ok(v)
    } else {
        Err(v.get("error").and_then(Value::as_str).map(str::to_string).unwrap_or(text))
    }
}

/// A percent of the engine's stats as a fraction.
fn frac(stats: &Value, key: &str) -> Value {
    stats.get(key).and_then(Value::as_f64).map(|x| num(x / 100.0)).unwrap_or(Value::Null)
}

/// The name a kept run carries in the Backtest history: `lab:<code>/<TICKER tf>, <date>`.
pub fn kept_name(code: &str, ticker: &str, timeframe: &str, day: time::Date) -> String {
    crate::lab::links::temp_name(code, &format!("{ticker} {timeframe}, {day}"))
}

/// One asset through the engine: its row and its curve.
#[allow(clippy::too_many_arguments)]
async fn engine_asset(
    state: &AppState,
    cx: &RunCx,
    body: &Value,
    settings: &Value,
    d: &otw_store::lab::DatasetRef,
    save: bool,
    row: &mut Value,
) -> Result<Vec<(String, f64)>, String> {
    let mut req = json!({ "dataset_id": d.id, "settings": settings, "record": save, "view": "full" });
    // The study's clock rules are the run's filters: its weekdays, sessions and dates replace
    // the strategy's, what the strategy does at a window's end stays its own.
    if let Some((_, rules)) = crate::lab::scope::current().and_then(|s| s.rules_for(&d.timeframe)) {
        if !req["settings"]["filters"].is_object() {
            req["settings"]["filters"] = json!({});
        }
        for (k, v) in rules.as_object().into_iter().flatten() {
            req["settings"]["filters"][k] = v.clone();
        }
    }
    if let Some(f) = body.get("from").and_then(Value::as_str) {
        req["from"] = json!(f);
    }
    if let Some(u) = body.get("until").and_then(Value::as_str) {
        req["to"] = json!(u);
    }
    let v = run_one(state, req).await?;
    let stats = &v["stats"];
    row["total_return"] = frac(stats, "return_pct");
    row["buy_hold"] = frac(stats, "buy_hold_return_pct");
    row["cagr"] = frac(stats, "cagr_pct");
    row["sharpe"] = stats.get("sharpe").cloned().unwrap_or(Value::Null);
    row["max_drawdown"] = frac(stats, "max_drawdown_pct");
    row["trades"] = stats.get("trades").cloned().unwrap_or(Value::Null);
    row["win_rate"] = frac(stats, "win_rate");
    row["profit_factor"] = stats.get("profit_factor").and_then(Value::as_f64).map(num).unwrap_or(Value::Null);
    row["warnings"] = v.get("warnings").cloned().unwrap_or(json!([]));
    // The engine's first warning: coded when the Lab knows it, as the engine wrote it otherwise.
    let first = v["warnings"].get(0).cloned().unwrap_or(Value::Null);
    match first.as_str().and_then(texts::engine_warning) {
        Some(coded) => {
            row["note"] = first;
            row["note_coded"] = json!([coded]);
        }
        None => texts::put_foreign(row, "note", first),
    }
    row["run_id"] = v.get("run_id").cloned().unwrap_or(Value::Null);
    if let Some(run) = v["run_id"].as_str().filter(|_| save).and_then(|r| r.parse::<Uuid>().ok()) {
        // Kept: named after the study, so the history says where it came from.
        let name = kept_name(&cx.code, &d.ticker, &d.timeframe, time::OffsetDateTime::now_utc().date());
        if let Err(e) = otw_store::backtest::pin_run(&state.pool, run, &name).await {
            tracing::warn!("lab backtest: naming run {run}: {e:#}");
        }
        match crate::lab::links::link_object(state, cx.study_id, "backtest", "run", &run.to_string(), true, cx.actor, Some(cx.run_id)).await {
            Ok(l) => row["link_id"] = json!(l.id),
            Err(e) => tracing::warn!("lab backtest: linking run {run}: {}", e.message()),
        }
    }
    Ok(v["equity"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p.get("ts")?.as_str()?.to_string(), p.get("equity")?.as_f64()?)))
        .collect())
}

/// One asset through the Lab's rule: its row and its curve.
async fn rule_asset(state: &AppState, body: &Value, rule: &Rule, costs: &Costs, d: &otw_store::lab::DatasetRef, row: &mut Value) -> Result<Vec<(String, f64)>, String> {
    // The prices the Backtest engine trades by default, so a rule and a saved strategy over one
    // dataset read the same bars (and the same buy and hold).
    let (ds, bars, adjusted) = load_adjusted(state, d.id, bound(body, "from")?, bound(body, "until")?, MAX_BARS).await?;
    if bars.len() < rule.hold + 2 {
        let why = said(
            "note",
            "rule_too_few_bars",
            &[("asset", arg_text(format!("{} {}", ds.ticker, ds.timeframe))), ("n", arg_int(bars.len())), ("hold", arg_int(rule.hold))],
        );
        let text = why["text"].as_str().unwrap_or("").to_string();
        row["note_coded"] = json!([why]);
        return Err(text);
    }
    row["adjusted"] = json!(adjusted);
    let col = |f: fn(&otw_store::histdata::Bar) -> f64| bars.iter().map(f).collect::<Vec<f64>>();
    let (o, h, l, c, v) = (col(|b| b.open), col(|b| b.high), col(|b| b.low), col(|b| b.close), col(|b| b.volume));
    let ts: Vec<String> = bars.iter().map(|b| rfc3339(b.ts)).collect();
    // The study's clock rules gate entries, as the engine's filters do.
    let gate: Option<Vec<bool>> = crate::lab::scope::current().and_then(|s| s.rules_for(&ds.timeframe)).map(|(f, _)| ts.iter().map(|t| f.allows(t)).collect());
    let sim = hold::simulate(rule, &hold::Bars { open: &o, high: &h, low: &l, close: &c, volume: &v, may_open: gate.as_deref() }, costs);
    let ppy = crate::align::observed_ppy(&ts, crate::quant::periods_per_year(&ds.timeframe));
    let s = hold::stats(&sim, &c, ppy);
    for k in ["total_return", "buy_hold", "cagr", "sharpe", "max_drawdown", "trades", "win_rate", "profit_factor", "signals", "exposure", "exits"] {
        row[k] = s[k].clone();
    }
    if s["trades"].as_u64() == Some(0) {
        let fired = s["signals"].as_u64().unwrap_or(0);
        texts::put(row, "note", vec![said("note", "condition_never_traded", &[("n", arg_int(fired))])]);
    } else if s["closed_at_end"].as_u64().unwrap_or(0) > 0 {
        texts::put(row, "note", vec![said("note", "closed_at_end", &[])]);
    }
    Ok(ts.into_iter().zip(sim.equity.iter().map(|e| e * 100.0)).collect())
}

pub async fn run(state: &AppState, cx: &RunCx, body: &Value) -> Result<Value, String> {
    let ids = dataset_ids(body);
    let plan = plan_of(state, body).await?;
    let save = body.get("save").and_then(Value::as_bool) == Some(true);
    let costs = Costs::backtest_defaults();
    let found = otw_store::lab::datasets_by_ids(&state.pool, &ids).await.map_err(|e| e.to_string())?;
    let mut rows: Vec<Value> = Vec::new();
    let mut curves: Vec<(String, Vec<(String, f64)>)> = Vec::new();
    for id in &ids {
        let d = found.iter().find(|d| d.id == *id).ok_or_else(|| format!("unknown dataset {id}: pick one from the Hist Data catalog"))?;
        let mut label = d.ticker.clone();
        if curves.iter().any(|(l, _)| *l == label) || found.iter().filter(|x| x.ticker == d.ticker).count() > 1 {
            label = format!("{} ({})", d.ticker, d.provider);
        }
        // Every key of a row, so a table reads each one whether the run went through or not.
        let mut row = json!({
            "dataset_id": id, "ticker": label, "timeframe": d.timeframe, "provider": d.provider,
            "total_return": null, "buy_hold": null, "cagr": null, "sharpe": null, "max_drawdown": null, "trades": null,
            "win_rate": null, "profit_factor": null, "warnings": [], "run_id": null, "note": null, "status": "done",
        });
        let outcome = match &plan {
            Plan::Engine { settings, .. } => engine_asset(state, cx, body, settings, d, save, &mut row).await,
            Plan::Rule(rule) => rule_asset(state, body, rule, &costs, d, &mut row).await,
        };
        match outcome {
            Ok(points) => {
                if let Some(first) = points.first().map(|p| p.1).filter(|e| *e > 0.0) {
                    let rebased: Vec<(String, f64)> = points.iter().map(|(t, e)| (t.clone(), e / first * 100.0)).collect();
                    curves.push((label, thin(&rebased, CURVE_POINTS)));
                }
            }
            Err(e) => {
                row["status"] = json!("error");
                // The Lab's own reason has its coded form already (`rule_asset`); another
                // module's error reads as it came.
                row["note"] = json!(e);
            }
        }
        rows.push(row);
    }
    let failed: Vec<&Value> = rows.iter().filter(|r| r["status"] == "error").collect();
    if !rows.is_empty() && failed.len() == rows.len() {
        let first = failed[0]["note"].as_str().unwrap_or("no reason given");
        return Err(if rows.len() == 1 {
            first.to_string()
        } else {
            format!("every asset failed; the first, {}: {first}", failed[0]["ticker"].as_str().unwrap_or(""))
        });
    }
    let failed = failed.len();
    // One row per stamp of any curve, each curve's value where it has one.
    let mut by_ts: BTreeMap<String, serde_json::Map<String, Value>> = BTreeMap::new();
    for (label, pts) in &curves {
        for (t, e) in pts {
            by_ts.entry(t.clone()).or_default().insert(label.clone(), num(*e));
        }
    }
    let equity: Vec<Value> = by_ts
        .into_iter()
        .map(|(t, mut m)| {
            m.insert("ts".into(), json!(t));
            Value::Object(m)
        })
        .collect();
    let returns: Vec<f64> = rows.iter().filter_map(|r| r["total_return"].as_f64()).collect();
    let holds: Vec<f64> = rows.iter().filter_map(|r| r["buy_hold"].as_f64()).collect();
    let best = rows
        .iter()
        .filter(|r| r["total_return"].is_number())
        .max_by(|a, b| a["total_return"].as_f64().unwrap_or(0.0).total_cmp(&b["total_return"].as_f64().unwrap_or(0.0)));
    let sharpes: Vec<f64> = rows.iter().filter_map(|r| r["sharpe"].as_f64()).collect();
    let summary = json!({
        "assets": ids.len(),
        "ran": returns.len(),
        "failed": failed,
        "profitable": returns.iter().filter(|r| **r > 0.0).count(),
        "mean_return": opt(math::mean(&returns)),
        "mean_buy_hold": opt(math::mean(&holds)),
        "best": best.map(|b| b["ticker"].clone()).unwrap_or(Value::Null),
        "best_return": best.map(|b| b["total_return"].clone()).unwrap_or(Value::Null),
        "worst_return": opt(returns.iter().copied().reduce(f64::min)),
        "mean_sharpe": opt(math::mean(&sharpes)),
        "trades": rows.iter().filter_map(|r| r["trades"].as_u64()).sum::<u64>(),
    });
    let verdict = crate::lab::verdict::backtest_verdict(&rows);
    let mut out = json!({
        "summary": summary,
        "verdict": verdict,
        "rows": rows,
        "equity": equity,
    });
    match plan {
        Plan::Engine { strategy_id, name, .. } => {
            out["engine"] = json!("backtest");
            out["strategy"] = json!({ "id": strategy_id, "name": name });
            out["saved"] = json!(save);
        }
        Plan::Rule(rule) => {
            out["engine"] = json!("lab");
            out["saved"] = json!(false);
            out["strategy"] = json!({ "id": null, "name": "condition_hold", "rule": body["rule"] });
            // Each assumption in English, and coded beside it (`execution_coded`, the same keys).
            let mut exec = json!({});
            let mut coded = json!({});
            let c = costs.json();
            let pct = |k: &str| arg_pct(c[k].as_f64().unwrap_or(0.0) / 100.0);
            for (key, sentence) in [
                ("entry", said("exec", "entry_next_open", &[])),
                ("exit", said("exec", "exit_after_hold", &[("hold", arg_int(rule.hold))])),
                ("positions", said("exec", "one_position", &[])),
                ("prices", said("exec", "adjusted_prices", &[])),
                ("costs", said("exec", "backtest_costs", &[("fee", pct("fee_pct")), ("spread", pct("spread_pct")), ("slippage", pct("slippage_pct"))])),
                ("why_lab", said("exec", "why_lab", &[])),
            ] {
                // The costs stay figures in English: the coded sentence names them.
                exec[key] = if key == "costs" { c.clone() } else { sentence["text"].clone() };
                coded[key] = json!([sentence]);
            }
            out["execution"] = exec;
            out["execution_coded"] = coded;
            if save {
                texts::put(&mut out, "save_note", vec![said("note", "rule_not_kept", &[])]);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_run_is_named_after_the_study_once() {
        let day = time::macros::date!(2026 - 12 - 22);
        assert_eq!(kept_name("btc-vol", "BTCUSDT", "1d", day), "lab:btc-vol/BTCUSDT 1d, 2026-12-22");
    }

    #[test]
    fn settings_missing_a_field_are_refused_naming_it() {
        let e = check_settings(&json!({}), "the settings").unwrap_err();
        assert!(e.contains("mode"), "{e}");
    }
}
