//! What the Lab adds to a stored result so it reads by itself: the key figures of an event
//! study at one horizon, a verdict where one makes sense, `null` where nothing was observed,
//! and whether the bars were intraday. Applied when a run is closed and again on read (a run
//! stored before this existed reads the same), never changing a number the module returned.
//!
//! A verdict is a small code derived from returned figures by a written rule, with the
//! figures, an English sentence and the i18n key of that sentence. The rules:
//!
//! - **events**, **signal_scan** (key horizon): `too_few` under [`MIN_EVENTS`] events with a
//!   full window; else `above` when the p-value of the mean against the baseline is under
//!   [`ALPHA`] and the mean is above it, `below` when under [`ALPHA`] and below it, `no_edge`
//!   otherwise (no p-value counts as no edge).
//! - **backtest**: `too_few` under [`MIN_TRADES`] trades over every asset; else, comparing
//!   each asset's total return with buying and holding it over the same bars, `beats_hold`
//!   when the mean difference is above zero and more than half the assets beat it,
//!   `trails_hold` when the mean difference is below zero and more than half trail it, `mixed`
//!   otherwise.
//! - **pairs**: `too_few` under [`MIN_PAIR_PERIODS`] common periods; else `cointegrated` when
//!   the Engle-Granger p-value is under [`ALPHA`], `not_cointegrated` otherwise.
//! - **similar**: `too_few` when no candidate could be scored; else by the closest asset's
//!   correlation when the method reads correlations (`close_match` from [`CLOSE_CORR`],
//!   `loose_match` from [`LOOSE_CORR`], `no_match` below), by its feature distance otherwise
//!   (`close_match` up to [`CLOSE_DIST`], `loose_match` up to [`LOOSE_DIST`], `no_match`
//!   above).

use serde_json::{json, Map, Value};

use super::view::Fmt;

/// Significance level of every test a verdict reads.
pub const ALPHA: f64 = 0.05;
/// Fewest events (or hits) with a full forward window an edge verdict is given on.
pub const MIN_EVENTS: u64 = 10;
/// Fewest trades, over every asset, a backtest verdict is given on.
pub const MIN_TRADES: u64 = 10;
/// Fewest common periods a cointegration verdict is given on.
pub const MIN_PAIR_PERIODS: u64 = 60;
pub const CLOSE_CORR: f64 = 0.8;
pub const LOOSE_CORR: f64 = 0.5;
pub const CLOSE_DIST: f64 = 0.5;
pub const LOOSE_DIST: f64 = 1.0;

fn f(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

use super::texts::{arg, arg_int, arg_ratio, said, sentence};

/// The English templates of every verdict sentence: `(i18n key, template)`.
pub const SENTENCES: &[(&str, &str)] = &[
    ("lab.verdict.events.above", "Over {h} bars after the condition, the mean return was {mean} against {base} for any bar ({n} events, p = {p}): above the baseline."),
    ("lab.verdict.events.below", "Over {h} bars after the condition, the mean return was {mean} against {base} for any bar ({n} events, p = {p}): below the baseline."),
    ("lab.verdict.events.no_edge", "Over {h} bars after the condition, the mean return was {mean} against {base} for any bar ({n} events, p = {p}): no significant difference at the 5 % level."),
    ("lab.verdict.events.too_few", "Only {n} events with a full {h} bar window: too few to judge (at least {min_n} are needed)."),
    ("lab.verdict.signal_scan.above", "Over {h} bars after a hit, the mean return across the assets was {mean} against {base} for any bar ({n} hits, p = {p}): above the baseline."),
    ("lab.verdict.signal_scan.below", "Over {h} bars after a hit, the mean return across the assets was {mean} against {base} for any bar ({n} hits, p = {p}): below the baseline."),
    ("lab.verdict.signal_scan.no_edge", "Over {h} bars after a hit, the mean return across the assets was {mean} against {base} for any bar ({n} hits, p = {p}): no significant difference at the 5 % level."),
    ("lab.verdict.signal_scan.too_few", "Only {n} hits with a full {h} bar window: too few to judge (at least {min_n} are needed)."),
    ("lab.verdict.backtest.beats_hold", "The strategy returned {mean} on average against {hold} for buy and hold, and beat it on {beat} of {ran} assets ({trades} trades)."),
    ("lab.verdict.backtest.trails_hold", "The strategy returned {mean} on average against {hold} for buy and hold, and trailed it on {trail} of {ran} assets ({trades} trades)."),
    ("lab.verdict.backtest.mixed", "The strategy returned {mean} on average against {hold} for buy and hold, beating it on {beat} of {ran} assets: no clear edge ({trades} trades)."),
    ("lab.verdict.backtest.too_few", "Only {trades} trades over every asset: too few to judge (at least {min_trades} are needed)."),
    ("lab.verdict.pairs.cointegrated", "The pair is cointegrated: Engle-Granger p = {p} over {periods} common periods."),
    ("lab.verdict.pairs.not_cointegrated", "No cointegration found: Engle-Granger p = {p} over {periods} common periods."),
    ("lab.verdict.pairs.too_few", "Only {periods} common periods: too few to test cointegration (at least {min_periods} are needed)."),
    ("lab.verdict.similar.close_match_correlation", "{ticker} moves most alike: return correlation {value}."),
    ("lab.verdict.similar.loose_match_correlation", "{ticker} is the closest, loosely: return correlation {value}."),
    ("lab.verdict.similar.no_match_correlation", "No asset moves alike: the closest, {ticker}, has a return correlation of {value}."),
    ("lab.verdict.similar.close_match_features", "{ticker} has the closest profile: feature distance {value}."),
    ("lab.verdict.similar.loose_match_features", "{ticker} has the closest profile, loosely: feature distance {value}."),
    ("lab.verdict.similar.no_match_features", "No profile is close: the closest, {ticker}, is at a feature distance of {value}."),
    ("lab.verdict.similar.too_few", "No candidate could be compared: see the notes of each row."),
];

/// How the verdict of `action` is decided, as a coded sentence (`lab.rule.<action>`) with its
/// thresholds; `None` for an action that gives no verdict.
pub fn rule(action: &str) -> Option<Value> {
    let args: Vec<(&str, Value)> = match action {
        "events" | "signal_scan" => vec![("min_n", arg_int(MIN_EVENTS)), ("alpha", arg_ratio(ALPHA))],
        "backtest" => vec![("min_trades", arg_int(MIN_TRADES))],
        "pairs" => vec![("min_periods", arg_int(MIN_PAIR_PERIODS)), ("alpha", arg_ratio(ALPHA))],
        "similar" => vec![
            ("close_corr", arg_ratio(CLOSE_CORR)),
            ("loose_corr", arg_ratio(LOOSE_CORR)),
            ("close_dist", arg_ratio(CLOSE_DIST)),
            ("loose_dist", arg_ratio(LOOSE_DIST)),
        ],
        _ => return None,
    };
    Some(said("rule", action, &args))
}

/// Write the rule of a verdict object: its English in `rule`, its coded sentence in
/// `rule_coded` (a verdict stored before the rule was coded reads the same once completed).
fn put_rule(v: &mut Value, action: &str) {
    if let Some(r) = rule(action) {
        super::texts::put(v, "rule", vec![r]);
    }
}

/// A verdict object: code, sentence key, English sentence, its placeholders, the rule of
/// `action` and the figures it read.
fn verdict(sentence_key: &str, code: &str, action: &str, args: Map<String, Value>, figures: Value) -> Value {
    let template = SENTENCES.iter().find(|(k, _)| *k == sentence_key).map(|(_, t)| *t).unwrap_or("");
    let mut v = json!({
        "code": code,
        "sentence_key": sentence_key,
        "sentence": sentence(template, &args),
        "args": args,
    });
    put_rule(&mut v, action);
    if let (Some(o), Value::Object(fig)) = (v.as_object_mut(), figures) {
        for (k, x) in fig {
            o.insert(k, x);
        }
    }
    v
}

/// The edge code of a mean against its baseline.
pub fn edge_code(n: u64, mean: Option<f64>, base: Option<f64>, p: Option<f64>) -> &'static str {
    if n < MIN_EVENTS {
        return "too_few";
    }
    match (mean, base, p) {
        (Some(m), Some(b), Some(p)) if p < ALPHA && m > b => "above",
        (Some(m), Some(b), Some(p)) if p < ALPHA && m < b => "below",
        _ => "no_edge",
    }
}

/// The edge verdict of an event study or a signal scan at one horizon.
pub fn edge_verdict(action: &str, horizon: u64, n: u64, mean: Value, base: Value, p: Value) -> Value {
    let code = edge_code(n, f(&mean), f(&base), f(&p));
    let mut args = Map::new();
    args.insert("h".into(), arg(json!(horizon), Fmt::Int, false));
    args.insert("n".into(), arg(json!(n), Fmt::Int, false));
    args.insert("min_n".into(), arg(json!(MIN_EVENTS), Fmt::Int, false));
    args.insert("mean".into(), arg(mean.clone(), Fmt::Pct, true));
    args.insert("base".into(), arg(base.clone(), Fmt::Pct, true));
    args.insert("p".into(), arg(p.clone(), Fmt::Number, false));
    verdict(
        &format!("lab.verdict.{action}.{code}"),
        code,
        action,
        args,
        json!({ "horizon": horizon, "n": n, "mean": mean, "base_mean": base, "p_vs_base": p, "alpha": ALPHA, "min_n": MIN_EVENTS }),
    )
}

/// The verdict of a backtest over its rows (`total_return`, `buy_hold`, `trades`).
pub fn backtest_verdict(rows: &[Value]) -> Value {
    let ran: Vec<&Value> = rows.iter().filter(|r| f(&r["total_return"]).is_some()).collect();
    let trades: u64 = ran.iter().filter_map(|r| r["trades"].as_u64()).sum();
    let diffs: Vec<f64> = ran.iter().filter_map(|r| Some(f(&r["total_return"])? - f(&r["buy_hold"])?)).collect();
    let beat = diffs.iter().filter(|d| **d > 0.0).count();
    let trail = diffs.iter().filter(|d| **d < 0.0).count();
    let mean = super::compute::math::mean(&ran.iter().filter_map(|r| f(&r["total_return"])).collect::<Vec<_>>());
    let hold = super::compute::math::mean(&ran.iter().filter_map(|r| f(&r["buy_hold"])).collect::<Vec<_>>());
    let mean_diff = super::compute::math::mean(&diffs);
    let half = diffs.len() as f64 / 2.0;
    let code = if trades < MIN_TRADES {
        "too_few"
    } else {
        match mean_diff {
            Some(d) if d > 0.0 && beat as f64 > half => "beats_hold",
            Some(d) if d < 0.0 && trail as f64 > half => "trails_hold",
            _ => "mixed",
        }
    };
    let num = |x: Option<f64>| x.map(|x| json!(x)).unwrap_or(Value::Null);
    let mut args = Map::new();
    args.insert("mean".into(), arg(num(mean), Fmt::Pct, true));
    args.insert("hold".into(), arg(num(hold), Fmt::Pct, true));
    args.insert("beat".into(), arg(json!(beat), Fmt::Int, false));
    args.insert("trail".into(), arg(json!(trail), Fmt::Int, false));
    args.insert("ran".into(), arg(json!(diffs.len()), Fmt::Int, false));
    args.insert("trades".into(), arg(json!(trades), Fmt::Int, false));
    args.insert("min_trades".into(), arg(json!(MIN_TRADES), Fmt::Int, false));
    verdict(
        &format!("lab.verdict.backtest.{code}"),
        code,
        "backtest",
        args,
        json!({
            "assets_compared": diffs.len(), "beat_hold": beat, "trail_hold": trail, "mean_return": num(mean),
            "mean_buy_hold": num(hold), "mean_excess": num(mean_diff), "trades": trades, "min_trades": MIN_TRADES,
        }),
    )
}

fn pairs_verdict(r: &Value) -> Value {
    let p = r.pointer("/engle_granger_yx/pvalue").cloned().unwrap_or(Value::Null);
    let periods = r["periods"].as_u64().unwrap_or(0);
    let code = if periods < MIN_PAIR_PERIODS {
        "too_few"
    } else if f(&p).is_some_and(|p| p < ALPHA) {
        "cointegrated"
    } else {
        "not_cointegrated"
    };
    let mut args = Map::new();
    args.insert("p".into(), arg(p.clone(), Fmt::Number, false));
    args.insert("periods".into(), arg(json!(periods), Fmt::Int, false));
    args.insert("min_periods".into(), arg(json!(MIN_PAIR_PERIODS), Fmt::Int, false));
    verdict(
        &format!("lab.verdict.pairs.{code}"),
        code,
        "pairs",
        args,
        json!({
            "pvalue": p, "periods": periods, "half_life": r.pointer("/spread/half_life/half_life").cloned().unwrap_or(Value::Null),
            "correlation": r["correlation"], "alpha": ALPHA, "min_periods": MIN_PAIR_PERIODS,
        }),
    )
}

fn similar_verdict(r: &Value) -> Value {
    let best = &r["best"];
    let method = r["method"].as_str().unwrap_or("both");
    if r["scored"].as_u64().unwrap_or(0) == 0 || best.is_null() {
        return verdict("lab.verdict.similar.too_few", "too_few", "similar", Map::new(), json!({}));
    }
    let corr = f(&best["correlation"]).filter(|_| method != "features");
    let (basis, value, code) = match corr {
        Some(c) => ("correlation", c, if c >= CLOSE_CORR { "close_match" } else if c >= LOOSE_CORR { "loose_match" } else { "no_match" }),
        None => {
            let d = f(&best["feature_distance"]).unwrap_or(f64::INFINITY);
            ("features", d, if d <= CLOSE_DIST { "close_match" } else if d <= LOOSE_DIST { "loose_match" } else { "no_match" })
        }
    };
    let mut args = Map::new();
    args.insert("ticker".into(), arg(best["ticker"].clone(), Fmt::Text, false));
    args.insert("value".into(), arg(json!(value), Fmt::Ratio, false));
    verdict(
        &format!("lab.verdict.similar.{code}_{basis}"),
        code,
        "similar",
        args,
        json!({
            "basis": basis, "ticker": best["ticker"], "dataset_id": best["dataset_id"], "correlation": best["correlation"],
            "feature_distance": best["feature_distance"], "score": best["score"],
        }),
    )
}

/// The key horizon of an event study: `key_horizon` when it is one of the horizons returned,
/// else `post` (20 by default) when it is, else the first horizon returned.
fn key_horizon(params: &Map<String, Value>, returned: &[u64]) -> Option<u64> {
    let num = |k: &str| params.get(k).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
    let asked = num("key_horizon");
    let post = num("post").unwrap_or(20);
    asked
        .filter(|h| returned.contains(h))
        .or_else(|| returned.contains(&post).then_some(post))
        .or_else(|| returned.first().copied())
}

/// Fields of a horizon that mean nothing without an observation.
const NO_OBSERVATION_NULLS: &[&str] = &[
    "mean", "median", "stdev", "hit_rate", "t_stat", "p_value", "ci_low", "ci_high", "boot_low", "boot_high", "t_vs_base", "p_vs_base",
];

fn events(params: &Map<String, Value>, r: &mut Value) {
    let study = &mut r["result"];
    if let Some(hs) = study["horizons"].as_array_mut() {
        for h in hs.iter_mut().filter(|h| h["n"].as_u64() == Some(0)) {
            for k in NO_OBSERVATION_NULLS {
                h[*k] = Value::Null;
            }
        }
    }
    if study["events"].as_u64() == Some(0) {
        if let Some(path) = study["path"].as_array_mut() {
            for pt in path {
                for k in ["mean", "low", "high"] {
                    pt[k] = Value::Null;
                }
            }
        }
    }
    let returned: Vec<u64> = study["horizons"].as_array().into_iter().flatten().filter_map(|h| h["horizon"].as_u64()).collect();
    let Some(kh) = key_horizon(params, &returned) else {
        r["key"] = Value::Null;
        return;
    };
    let h = study["horizons"].as_array().and_then(|a| a.iter().find(|h| h["horizon"].as_u64() == Some(kh))).cloned().unwrap_or(Value::Null);
    let asked = params.get("key_horizon").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
    let mut key = json!({
        "horizon": kh, "mean": h["mean"], "hit_rate": h["hit_rate"], "base_mean": h["base_mean"],
        "base_hit_rate": h["base_hit_rate"], "p_vs_base": h["p_vs_base"], "n": h["n"],
    });
    if let Some(a) = asked.filter(|a| *a != kh) {
        super::texts::put(&mut key, "note", vec![said("note", "key_horizon_moved", &[("asked", arg_int(a)), ("h", arg_int(kh))])]);
    }
    let n = h["n"].as_u64().unwrap_or(0);
    r["verdict"] = edge_verdict("events", kh, n, h["mean"].clone(), h["base_mean"].clone(), h["p_vs_base"].clone());
    r["key"] = key;
}

/// Per lookback returns of each relative strength row. When no asset has a 12-1 momentum,
/// `strength.note` says why once (a result note the page shows); when only some lack it, each
/// of those rows says why in its `note` (the table's note column).
fn basket(r: &mut Value) {
    let Some(strength) = r.get_mut("strength") else { return };
    let names = ["ret_1m", "ret_3m", "ret_6m", "ret_12m"];
    let mut any_momentum = false;
    if let Some(rows) = strength["rows"].as_array_mut() {
        for row in rows.iter_mut() {
            let rets: Vec<Value> = row["returns"].as_array().cloned().unwrap_or_default();
            for (i, name) in names.iter().enumerate() {
                row[*name] = rets.get(i).cloned().unwrap_or(Value::Null);
            }
            any_momentum |= f(&row["momentum_12_1"]).is_some();
        }
        for row in rows.iter_mut() {
            let lacks = any_momentum && f(&row["momentum_12_1"]).is_none();
            super::texts::put(row, "note", if lacks { vec![said("note", "momentum_some", &[])] } else { Vec::new() });
        }
    }
    if !any_momentum {
        super::texts::put(strength, "note", vec![said("note", "momentum_none", &[])]);
    }
}

/// Regimes read from 1 wherever they are shown: each state row and each segment gets
/// `state_number`, the module's own 0-based `state` staying as it returned it.
fn regimes(r: &mut Value) {
    let Some(res) = r.get_mut("result") else { return };
    if let Some(states) = res.get_mut("states").and_then(Value::as_array_mut) {
        for (i, s) in states.iter_mut().enumerate().filter(|(_, s)| s.is_object()) {
            s["state_number"] = json!(i + 1);
        }
    }
    if let Some(segs) = res.get_mut("segments").and_then(Value::as_array_mut) {
        for s in segs.iter_mut().filter(|s| s.is_object()) {
            s["state_number"] = s["state"].as_u64().map(|k| json!(k + 1)).unwrap_or(Value::Null);
        }
    }
}

/// Add what the Lab reads into a finished result: idempotent, run on write and on read.
/// `intraday` is set when the run's bars are known.
pub fn ensure(action_id: &str, params: &Map<String, Value>, result: &mut Value, intraday: Option<bool>) {
    if !result.is_object() {
        return;
    }
    if let Some(i) = intraday {
        result["intraday"] = json!(i);
    }
    match action_id {
        "events" => events(params, result),
        "pairs" => result["verdict"] = pairs_verdict(result),
        "similar" => result["verdict"] = similar_verdict(result),
        "basket" => basket(result),
        "regimes" => regimes(result),
        _ => {}
    }
    // A verdict stored before its rule was coded gets it.
    if result["verdict"].is_object() && result["verdict"].get("rule_coded").is_none() {
        put_rule(&mut result["verdict"], action_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn study(n: u64, mean: f64, base: f64, p: f64) -> Value {
        json!({
            "ticker": "X", "timeframe": "1d",
            "result": {
                "events": n, "events_raw": n,
                "horizons": [
                    { "horizon": 5, "n": n, "mean": mean, "hit_rate": 0.6, "base_mean": base, "base_hit_rate": 0.5, "p_vs_base": p, "median": 0.0 },
                    { "horizon": 20, "n": 0, "mean": 0.0, "hit_rate": 0.0, "base_mean": base, "base_hit_rate": 0.5, "p_vs_base": 0.9, "median": 0.0 },
                ],
                "path": [ { "offset": 0, "mean": 0.0, "low": 0.0, "high": 0.0 } ],
            }
        })
    }

    fn params(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn events_read_the_key_horizon_and_judge_it() {
        let mut r = study(40, 0.02, 0.005, 0.01);
        ensure("events", &params(json!({ "post": 5 })), &mut r, Some(false));
        assert_eq!(r["key"]["horizon"], 5);
        assert_eq!(r["verdict"]["code"], "above");
        assert_eq!(r["verdict"]["sentence_key"], "lab.verdict.events.above");
        assert!(r["verdict"]["sentence"].as_str().unwrap().contains("+2.00%"), "{}", r["verdict"]["sentence"]);
        assert_eq!(r["intraday"], false);
        // A horizon with no observation reads null, never 0.
        assert!(r["result"]["horizons"][1]["mean"].is_null());
        assert!(r["result"]["horizons"][1]["base_mean"].is_number());
        let mut r = study(40, -0.02, 0.005, 0.01);
        ensure("events", &params(json!({ "key_horizon": 5 })), &mut r, None);
        assert_eq!(r["verdict"]["code"], "below");
        let mut r = study(40, 0.02, 0.005, 0.2);
        ensure("events", &params(json!({ "key_horizon": "5" })), &mut r, None);
        assert_eq!(r["verdict"]["code"], "no_edge");
        let mut r = study(9, 0.05, 0.0, 0.0001);
        ensure("events", &params(json!({})), &mut r, None);
        // post 20 is returned but has no observation: it is still the key horizon.
        assert_eq!(r["key"]["horizon"], 20);
        assert_eq!(r["verdict"]["code"], "too_few");
        assert!(r["key"]["mean"].is_null());
        // A key horizon that was not measured falls back, and says so.
        let mut r = study(40, 0.02, 0.005, 0.01);
        ensure("events", &params(json!({ "key_horizon": 60, "post": 5 })), &mut r, None);
        assert_eq!(r["key"]["horizon"], 5);
        assert!(r["key"]["note"].as_str().unwrap().contains("60"));
        assert_eq!(r["key"]["note_coded"][0]["code"], "key_horizon_moved");
        assert_eq!(r["verdict"]["rule_coded"][0]["code"], "events");
        assert!(!r["verdict"]["rule"].as_str().unwrap().contains("no_edge"), "the rule names outcomes in words");
        // No event at all: the path is null too.
        let mut r = study(0, 0.0, 0.0, 0.5);
        ensure("events", &params(json!({})), &mut r, None);
        assert!(r["result"]["path"][0]["mean"].is_null());
        assert_eq!(r["verdict"]["code"], "too_few");
    }

    #[test]
    fn a_sentence_counts_one_in_the_singular() {
        let v = edge_verdict("signal_scan", 1, 1, json!(0.01), json!(0.0), json!(0.5));
        let s = v["sentence"].as_str().unwrap();
        assert!(s.starts_with("Only 1 hit with a full 1 bar window: too few"), "{s}");
        let v = edge_verdict("events", 1, 40, json!(0.01), json!(0.0), json!(0.5));
        let s = v["sentence"].as_str().unwrap();
        assert!(s.starts_with("Over 1 bar after the condition") && s.contains("(40 events"), "{s}");
        let v = backtest_verdict(&[json!({ "total_return": 0.2, "buy_hold": 0.1, "trades": 1 })]);
        assert!(v["sentence"].as_str().unwrap().starts_with("Only 1 trade over every asset"), "{}", v["sentence"]);
        let mut r = study(40, 0.02, 0.005, 0.01);
        r["result"]["horizons"][0]["horizon"] = json!(1);
        ensure("events", &params(json!({ "key_horizon": 60, "post": 1 })), &mut r, None);
        assert!(r["key"]["note"].as_str().unwrap().ends_with("read 1 bar."), "{}", r["key"]["note"]);
    }

    #[test]
    fn edge_codes_follow_the_rule() {
        assert_eq!(edge_code(9, Some(1.0), Some(0.0), Some(0.0)), "too_few");
        assert_eq!(edge_code(10, Some(1.0), Some(0.0), Some(0.049)), "above");
        assert_eq!(edge_code(10, Some(-1.0), Some(0.0), Some(0.049)), "below");
        assert_eq!(edge_code(10, Some(1.0), Some(0.0), Some(0.05)), "no_edge");
        assert_eq!(edge_code(10, Some(1.0), Some(0.0), None), "no_edge");
    }

    #[test]
    fn a_backtest_is_judged_against_buy_and_hold() {
        let row = |ret: f64, hold: f64, trades: u64| json!({ "total_return": ret, "buy_hold": hold, "trades": trades });
        let v = backtest_verdict(&[row(0.2, 0.1, 6), row(0.1, 0.05, 6), row(-0.1, 0.0, 6)]);
        assert_eq!(v["code"], "beats_hold");
        assert_eq!(v["beat_hold"], 2);
        let v = backtest_verdict(&[row(0.0, 0.1, 6), row(0.1, 0.3, 6)]);
        assert_eq!(v["code"], "trails_hold");
        let v = backtest_verdict(&[row(0.3, 0.1, 6), row(0.0, 0.1, 6)]);
        assert_eq!(v["code"], "mixed");
        let v = backtest_verdict(&[row(0.3, 0.1, 3), row(0.0, 0.1, 3)]);
        assert_eq!(v["code"], "too_few");
        // A failed asset (no figures) is left out of the counts.
        let v = backtest_verdict(&[row(0.2, 0.1, 12), json!({ "total_return": null, "trades": null })]);
        assert_eq!((v["code"].as_str(), v["assets_compared"].as_u64()), (Some("beats_hold"), Some(1)));
    }

    #[test]
    fn a_pair_is_judged_on_its_cointegration_test() {
        let pair = |p: f64, periods: u64| json!({ "engle_granger_yx": { "pvalue": p }, "periods": periods, "correlation": 0.5 });
        for (p, n, code) in [(0.01, 200, "cointegrated"), (0.3, 200, "not_cointegrated"), (0.01, 59, "too_few")] {
            let mut r = pair(p, n);
            ensure("pairs", &Map::new(), &mut r, None);
            assert_eq!(r["verdict"]["code"], code);
        }
    }

    #[test]
    fn similar_reads_the_closest_asset() {
        let sim = |method: &str, corr: Value, dist: f64| json!({ "method": method, "scored": 3, "best": { "ticker": "ETH", "correlation": corr, "feature_distance": dist } });
        for (r, code, key) in [
            (sim("both", json!(0.85), 2.0), "close_match", "lab.verdict.similar.close_match_correlation"),
            (sim("correlation", json!(0.6), 2.0), "loose_match", "lab.verdict.similar.loose_match_correlation"),
            (sim("both", json!(0.1), 0.1), "no_match", "lab.verdict.similar.no_match_correlation"),
            (sim("features", json!(0.95), 0.4), "close_match", "lab.verdict.similar.close_match_features"),
            (sim("both", Value::Null, 0.9), "loose_match", "lab.verdict.similar.loose_match_features"),
            (sim("features", Value::Null, 3.0), "no_match", "lab.verdict.similar.no_match_features"),
        ] {
            let mut r = r;
            ensure("similar", &Map::new(), &mut r, None);
            assert_eq!((r["verdict"]["code"].as_str(), r["verdict"]["sentence_key"].as_str()), (Some(code), Some(key)));
        }
        let mut r = json!({ "scored": 0, "best": null });
        ensure("similar", &Map::new(), &mut r, None);
        assert_eq!(r["verdict"]["code"], "too_few");
    }

    #[test]
    fn every_sentence_key_a_rule_can_give_has_a_template() {
        for k in [
            "events.above", "events.below", "events.no_edge", "events.too_few",
            "signal_scan.above", "signal_scan.below", "signal_scan.no_edge", "signal_scan.too_few",
            "backtest.beats_hold", "backtest.trails_hold", "backtest.mixed", "backtest.too_few",
            "pairs.cointegrated", "pairs.not_cointegrated", "pairs.too_few", "similar.too_few",
        ] {
            assert!(SENTENCES.iter().any(|(s, _)| *s == format!("lab.verdict.{k}")), "{k}");
        }
        for (k, t) in SENTENCES {
            println!("{k} = {t}");
        }
    }

    #[test]
    fn every_verdict_rule_is_coded_and_an_old_verdict_gets_its_rule() {
        for a in ["events", "signal_scan", "backtest", "pairs", "similar"] {
            let r = rule(a).unwrap();
            assert_eq!(r["code"], a);
            assert!(!r["text"].as_str().unwrap().contains('_'), "{a}: {}", r["text"]);
        }
        assert!(rule("profile").is_none());
        let mut old = json!({ "verdict": { "code": "beats_hold", "rule": "beats_hold when ..." } });
        ensure("backtest", &Map::new(), &mut old, None);
        assert_eq!(old["verdict"]["rule_coded"][0]["args"]["min_trades"]["value"], MIN_TRADES);
    }

    #[test]
    fn regimes_read_from_one() {
        let mut r = json!({ "result": { "states": [{ "mean_annual": 0.1 }, { "mean_annual": 0.2 }], "segments": [{ "state": 0 }, { "state": 1 }] } });
        ensure("regimes", &Map::new(), &mut r, None);
        assert_eq!(r["result"]["states"][1]["state_number"], 2);
        assert_eq!((r["result"]["segments"][0]["state"].as_u64(), r["result"]["segments"][0]["state_number"].as_u64()), (Some(0), Some(1)));
    }

    #[test]
    fn a_basket_shows_its_lookback_returns_and_says_why_momentum_is_missing() {
        let mut r = json!({ "strength": { "rows": [ { "returns": [0.01, 0.02, null, null], "momentum_12_1": null } ] } });
        ensure("basket", &Map::new(), &mut r, None);
        assert_eq!(r["strength"]["rows"][0]["ret_3m"], 0.02);
        assert!(r["strength"]["rows"][0]["ret_12m"].is_null());
        assert!(r["strength"]["note"].as_str().unwrap().contains("12-1"));
        // Said once: no row repeats it.
        assert!(r["strength"]["rows"][0]["note"].is_null());
        // Only some rows lack it: those say why in the table's note column, no result note.
        let mut r = json!({ "strength": { "rows": [ { "returns": [0.01], "momentum_12_1": 0.05 }, { "returns": [0.01], "momentum_12_1": null } ] } });
        ensure("basket", &Map::new(), &mut r, None);
        assert!(r["strength"]["rows"][0]["note"].is_null());
        assert!(r["strength"]["rows"][1]["note"].as_str().unwrap().contains("12-1"));
        assert!(r["strength"].get("note").is_none());
        let col = crate::lab::view::BASKET.tables.iter().find(|t| t.name == "strength").unwrap().columns.iter().find(|c| c.key == "note");
        assert!(col.is_some(), "the strength table shows the row note");
        let mut r = json!({ "strength": { "rows": [ { "returns": [0.01, 0.02, 0.03, 0.04], "momentum_12_1": 0.05 } ] } });
        ensure("basket", &Map::new(), &mut r, None);
        assert!(r["strength"]["rows"][0]["note"].is_null());
        assert!(r["strength"].get("note").is_none());
    }
}
