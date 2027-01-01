//! A batch: one action of arity one run over several datasets, the runs sharing a group id.
//! Its comparison is read from the stored results: one row per run, one column per figure of
//! the action's view (the key figures marked `key`, shown by default), plus, for an event
//! study, one set of columns per horizon. A batch reads back the same whenever it is asked.
//!
//! The same comparison is what a saved table and a CSV export hold ([`sheet`]): values rounded
//! for reading and typed (a percent column holds percent numbers and says `(%)` in its title;
//! the Editor's number columns have no display format of their own).

use std::collections::{BTreeSet, HashMap};

use serde_json::{json, Map, Value};
use uuid::Uuid;

use otw_store::lab::Run;

use super::actions::Action;
use super::view::{self, Fmt};

/// Most datasets one batch runs over.
pub const MAX_DATASETS: usize = 100;
/// Runs of one batch going at once.
pub const CONCURRENCY: usize = 4;

/// The per-horizon columns of an event study: `(field, English label, format, signed)`.
const EVENT_FIELDS: &[(&str, &str, Fmt, bool)] = &[
    ("mean", "Mean forward return, {h} bars", Fmt::Pct, true),
    ("hit_rate", "Share positive, {h} bars", Fmt::Pct, false),
    ("base_mean", "Baseline mean, {h} bars", Fmt::Pct, true),
    ("p_vs_base", "p-value against the baseline, {h} bars", Fmt::Number, false),
    ("n", "Events with a full window, {h} bars", Fmt::Int, false),
];

/// The English labels of the per-horizon columns, for the locales.
#[cfg(test)]
pub fn horizon_labels() -> Vec<(String, &'static str)> {
    EVENT_FIELDS.iter().map(|(f, l, _, _)| (format!("lab.col.events.h_{f}"), *l)).collect()
}

/// The comparison of a batch's runs, in run order. `names` labels each dataset. Results are
/// completed as on read ([`super::verdict::ensure`]) first.
pub fn comparison(action: &Action, runs: &[Run], names: &HashMap<Uuid, String>) -> Value {
    let results: Vec<Option<Value>> = runs
        .iter()
        .map(|r| {
            r.result.clone().map(|mut v| {
                let params = r.params.as_object().cloned().unwrap_or_default();
                super::verdict::ensure(action.id, &params, &mut v, None);
                v
            })
        })
        .collect();
    let sample = results.iter().flatten().next().cloned().unwrap_or(Value::Null);
    let mut columns: Vec<Value> = action
        .view
        .metrics
        .iter()
        .map(|m| {
            let mut c = json!({
                "key": m.name,
                "label_key": format!("lab.metric.{}.{}", action.id, m.name),
                "label": view::fill_label(m.label, m.label_args, &sample),
                "format": m.format.wire(),
                "signed": m.signed,
                // `key` is the column's id here: the key-figure flag is `default` (shown by
                // default) and `key_figure`.
                "default": m.key,
                "key_figure": m.key,
            });
            if m.loss {
                c["sign"] = json!("loss");
            }
            if !m.label_args.is_empty() {
                let values: Map<String, Value> =
                    m.label_args.iter().map(|(k, p)| (k.to_string(), view::resolve(&sample, p).cloned().unwrap_or(Value::Null))).collect();
                c["label_values"] = Value::Object(values);
            }
            c
        })
        .collect();
    // The horizons any run returned, for an event study, less the key horizon when every run
    // reads the same one: its figures are already the key columns (`key.*`), so each column
    // comes once.
    let mut horizons: BTreeSet<u64> = if action.id == "events" {
        results
            .iter()
            .flatten()
            .flat_map(|r| r.pointer("/result/horizons").and_then(Value::as_array).cloned().unwrap_or_default())
            .filter_map(|h| h["horizon"].as_u64())
            .collect()
    } else {
        BTreeSet::new()
    };
    let keys: BTreeSet<Option<u64>> = results.iter().flatten().map(|r| r.pointer("/key/horizon").and_then(Value::as_u64)).collect();
    if let [Some(k)] = keys.into_iter().collect::<Vec<_>>().as_slice() {
        horizons.remove(k);
    }
    for h in &horizons {
        for (field, label, fmt, signed) in EVENT_FIELDS {
            columns.push(json!({
                "key": format!("h{h}_{field}"),
                "label_key": format!("lab.col.events.h_{field}"),
                "label": super::texts::singular_counts(&label.replace("{h}", &h.to_string())),
                "label_values": { "h": h },
                "format": fmt.as_str(),
                "signed": signed,
                "default": false,
                "key_figure": false,
            }));
        }
    }
    let rows: Vec<Value> = runs
        .iter()
        .zip(&results)
        .map(|(r, result)| {
            let dataset = r.dataset_ids.first().copied();
            let label = dataset.and_then(|d| names.get(&d).cloned()).unwrap_or_else(|| match dataset {
                Some(d) => format!("missing dataset {d}"),
                None => String::new(),
            });
            let mut values = Map::new();
            for m in action.view.metrics {
                let v = result.as_ref().and_then(|res| view::resolve(res, m.path)).cloned().unwrap_or(Value::Null);
                values.insert(m.name.to_string(), v);
            }
            for h in &horizons {
                let row = result
                    .as_ref()
                    .and_then(|res| res.pointer("/result/horizons").and_then(Value::as_array).cloned())
                    .and_then(|hs| hs.into_iter().find(|x| x["horizon"].as_u64() == Some(*h)));
                for (field, ..) in EVENT_FIELDS {
                    values.insert(format!("h{h}_{field}"), row.as_ref().map(|x| x[*field].clone()).unwrap_or(Value::Null));
                }
            }
            json!({
                "dataset_id": dataset,
                "label": label,
                "run_id": r.id,
                "status": r.status,
                "error": r.error,
                "verdict": result.as_ref().and_then(|res| res.pointer("/verdict/code").cloned()),
                "values": values,
            })
        })
        .collect();
    let intraday = sample.get("intraday").cloned().unwrap_or(Value::Null);
    json!({
        "action_id": action.id,
        "group_id": runs.first().and_then(|r| r.group_id),
        "intraday": intraday,
        "columns": columns,
        "rows": rows,
    })
}

/// `x` rounded for reading: 2 decimals from 1 in magnitude, 3 significant digits below.
pub fn round_for_reading(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return 0.0;
    }
    let a = x.abs();
    let decimals = if a >= 1.0 { 2 } else { (2 - a.log10().floor() as i32).clamp(2, 12) };
    let f = 10f64.powi(decimals);
    let r = (x * f).round() / f;
    if r == 0.0 { 0.0 } else { r }
}

/// The format of a comparison column.
fn fmt_of(c: &Value) -> Fmt {
    match c["format"].as_str() {
        Some("pct") => Fmt::Pct,
        Some("ratio") => Fmt::Ratio,
        Some("int") => Fmt::Int,
        // A bar stamp is served as `date` (`Fmt::wire`): read as one, a calendar date (no time)
        // prints the same.
        Some("date") | Some("datetime") => Fmt::DateTime,
        Some("text") => Fmt::Text,
        Some("money") => Fmt::Money,
        _ => Fmt::Number,
    }
}

/// A comparison as a sheet: the headers (title, Editor column type) and the rows of typed,
/// rounded cells, an `Asset` column first. `all` keeps every column, else the default ones.
pub fn sheet(comparison: &Value, all: bool) -> (Vec<(String, &'static str)>, Vec<Vec<Value>>) {
    let intraday = comparison["intraday"].as_bool().unwrap_or(true);
    let cols: Vec<&Value> = comparison["columns"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| all || c["default"].as_bool().unwrap_or(true))
        .collect();
    let mut headers = vec![("Asset".to_string(), "text")];
    for c in &cols {
        let label = c["label"].as_str().unwrap_or("").to_string();
        let (title, kind) = match fmt_of(c) {
            Fmt::Pct => (format!("{label} (%)"), "number"),
            Fmt::Text => (label, "text"),
            Fmt::Date => (label, "date"),
            Fmt::DateTime if !intraday => (label, "date"),
            Fmt::DateTime => (format!("{label} (UTC)"), "text"),
            _ => (label, "number"),
        };
        headers.push((title, kind));
    }
    let rows = comparison["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let mut cells = vec![row["label"].clone()];
            for c in &cols {
                let v = &row["values"][c["key"].as_str().unwrap_or("")];
                cells.push(cell(v, fmt_of(c), intraday));
            }
            cells
        })
        .collect();
    (headers, rows)
}

/// One cell: a percent as a percent number, numbers rounded, a date as `YYYY-MM-DD`, a bar
/// stamp within the day as `YYYY-MM-DD HH:MM`. Null stays null (nothing observed).
fn cell(v: &Value, f: Fmt, intraday: bool) -> Value {
    if v.is_null() {
        return Value::Null;
    }
    match f {
        Fmt::Text => match v {
            Value::String(_) => v.clone(),
            other => json!(other.to_string()),
        },
        Fmt::Date => v.as_str().map(|s| json!(s.get(..10).unwrap_or(s))).unwrap_or(Value::Null),
        Fmt::DateTime if !intraday => v.as_str().map(|s| json!(s.get(..10).unwrap_or(s))).unwrap_or(Value::Null),
        Fmt::DateTime => v
            .as_str()
            .map(|s| json!(match (s.get(..10), s.get(11..16)) { (Some(d), Some(t)) => format!("{d} {t}"), _ => s.to_string() }))
            .unwrap_or(Value::Null),
        Fmt::Int => v.as_f64().map(|x| json!(x.round() as i64)).unwrap_or(Value::Null),
        Fmt::Pct => v.as_f64().filter(|x| x.is_finite()).map(|x| json!(round_for_reading(x * 100.0))).unwrap_or(Value::Null),
        Fmt::Money => v.as_f64().filter(|x| x.is_finite()).map(|x| json!((x * 100.0).round() / 100.0)).unwrap_or(Value::Null),
        _ => v.as_f64().filter(|x| x.is_finite()).map(|x| json!(round_for_reading(x))).unwrap_or(Value::Null),
    }
}

/// A sheet as CSV text (RFC 4180 quoting).
pub fn csv(headers: &[(String, &'static str)], rows: &[Vec<Value>]) -> String {
    fn field(s: &str) -> String {
        if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
    }
    let mut out = headers.iter().map(|(h, _)| field(h)).collect::<Vec<_>>().join(",");
    out.push('\n');
    for r in rows {
        let line: Vec<String> = r
            .iter()
            .map(|v| match v {
                Value::Null => String::new(),
                Value::String(s) => field(s),
                other => field(&other.to_string()),
            })
            .collect();
        out.push_str(&line.join(","));
        out.push('\n');
    }
    out
}

/// The Editor column type a figure is saved as.
#[cfg(test)]
pub fn column_type(f: Fmt) -> &'static str {
    match f {
        Fmt::Text | Fmt::DateTime => "text",
        Fmt::Date => "date",
        _ => "number",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(ds: Uuid, action: &str, status: &str, result: Option<Value>) -> Run {
        Run {
            id: Uuid::new_v4(),
            study_id: Uuid::nil(),
            action_id: action.into(),
            actor: "user".into(),
            dataset_ids: vec![ds],
            params: json!({}),
            status: status.into(),
            error: (status == "error").then(|| "too few bars".to_string()),
            result,
            started_at: time::OffsetDateTime::UNIX_EPOCH,
            finished_at: None,
            duration_ms: None,
            group_id: Some(Uuid::nil()),
        }
    }

    #[test]
    fn rows_read_every_figure_and_an_error_run_has_none() {
        let action = super::super::actions::find("single").unwrap();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let names: HashMap<Uuid, String> = [(a, "BTCUSDT 1d (binance)".to_string())].into_iter().collect();
        let runs = vec![
            run(a, "single", "done", Some(json!({ "result": { "hv_annual": 0.5, "max_drawdown": 0.3, "periods": 100 }, "tail": null }))),
            run(b, "single", "error", None),
        ];
        let c = comparison(action, &runs, &names);
        assert_eq!(c["columns"][0]["key"], "volatility");
        assert_eq!(c["columns"][0]["format"], "pct");
        assert_eq!(c["columns"][0]["default"], true);
        assert_eq!(c["columns"][1]["sign"], "loss");
        assert_eq!(c["rows"][0]["label"], "BTCUSDT 1d (binance)");
        assert_eq!(c["rows"][0]["values"]["volatility"], 0.5);
        assert_eq!(c["rows"][0]["values"]["var_cf"], Value::Null);
        assert_eq!(c["rows"][1]["status"], "error");
        assert_eq!(c["rows"][1]["label"], format!("missing dataset {b}"));
        assert!(c["rows"][1]["values"].as_object().unwrap().values().all(Value::is_null));
        assert_eq!(column_type(Fmt::Pct), "number");
        assert_eq!(column_type(Fmt::Text), "text");
    }

    #[test]
    fn an_event_batch_gets_columns_per_horizon_and_null_for_no_event() {
        let action = super::super::actions::find("events").unwrap();
        let a = Uuid::new_v4();
        let study = |n: u64| {
            json!({ "result": { "events": n, "horizons": [
                { "horizon": 5, "n": n, "mean": 0.0, "hit_rate": 0.0, "base_mean": 0.001, "base_hit_rate": 0.5, "p_vs_base": 0.5 },
                { "horizon": 20, "n": n, "mean": 0.0, "hit_rate": 0.0, "base_mean": 0.004, "base_hit_rate": 0.5, "p_vs_base": 0.5 },
            ], "path": [] } })
        };
        let runs = vec![run(a, "events", "done", Some(study(0)))];
        let c = comparison(action, &runs, &HashMap::new());
        let keys: Vec<&str> = c["columns"].as_array().unwrap().iter().map(|c| c["key"].as_str().unwrap()).collect();
        assert!(keys.contains(&"h5_mean") && keys.contains(&"h5_n"), "{keys:?}");
        // The key horizon (20) is the key columns only: no h20 set beside them, no column twice.
        assert!(!keys.iter().any(|k| k.starts_with("h20_")), "{keys:?}");
        let labels: Vec<&str> = c["columns"].as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap()).collect();
        for (i, l) in labels.iter().enumerate() {
            assert!(!labels[..i].contains(l), "{l} twice in {labels:?}");
        }
        // The key figure reads the default key horizon (post 20) and no event is null, not 0.
        assert!(c["rows"][0]["values"]["mean"].is_null());
        assert!(c["rows"][0]["values"]["h5_mean"].is_null());
        assert_eq!(c["rows"][0]["values"]["h5_base_mean"], 0.001);
        let mean = c["columns"].as_array().unwrap().iter().find(|c| c["key"] == "mean").unwrap();
        assert_eq!(mean["label"], "Mean forward return, 20 bars");
        assert_eq!(c["rows"][0]["verdict"], "too_few");
    }

    #[test]
    fn a_sheet_holds_rounded_typed_values() {
        let comparison = json!({
            "intraday": false,
            "columns": [
                { "key": "v", "label": "Annual volatility", "format": "pct", "default": true },
                { "key": "s", "label": "Sharpe", "format": "ratio", "default": true },
                { "key": "d", "label": "Last hit", "format": "datetime", "default": true },
                { "key": "x", "label": "Hidden", "format": "number", "default": false },
            ],
            "rows": [ { "label": "AAPL 1d (yahoo)", "values": { "v": 0.2345678912345, "s": 1.234567, "d": "2024-03-01T00:00:00Z", "x": 1 } } ],
        });
        let (h, rows) = sheet(&comparison, false);
        assert_eq!(h, vec![("Asset".into(), "text"), ("Annual volatility (%)".into(), "number"), ("Sharpe".into(), "number"), ("Last hit".into(), "date")]);
        assert_eq!(rows[0], vec![json!("AAPL 1d (yahoo)"), json!(23.46), json!(1.23), json!("2024-03-01")]);
        let (h, _) = sheet(&comparison, true);
        assert_eq!(h.len(), 5);
        assert_eq!(round_for_reading(0.000123456), 0.000123);
        assert_eq!(round_for_reading(-0.0), 0.0);
        let text = csv(&[("A, b".into(), "text"), ("C".into(), "number")], &[vec![json!("x\"y"), Value::Null]]);
        assert_eq!(text, "\"A, b\",C\n\"x\"\"y\",\n");
    }
}
