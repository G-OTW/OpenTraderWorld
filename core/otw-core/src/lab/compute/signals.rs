//! `signal_scan`: one Scanner signal judged over the stored history of each asset with the
//! Scanner's own engine (`crate::scanner::eval`, the code its signal test runs), then what
//! followed each hit through the quant event study. A saved signal is named by id; an inline
//! one is a `builder` and `config` exactly as the Scanner takes them. With `save_as_scanner`
//! the Scanner gets a hive of the assets and an alert on it through its own routes, linked to
//! the study as temporary objects.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{dataset_ids, load, num, rfc3339, RunCx};
use crate::lab::texts::{self, arg_text, said};
use crate::scanner::{eval, Ohlcv};
use crate::AppState;

/// Bars of each asset the scan reads, the newest.
pub const SCAN_BARS: i64 = 20_000;
const DEFAULT_HORIZONS: &[usize] = &[1, 5, 20];
/// Forward horizons a scan reports at most (the columns of its table).
const MAX_HORIZONS: usize = 3;

/// The forward horizons asked, in bars: whole numbers (or numeric texts) from 1 to 500, at
/// most three.
pub fn horizons(body: &Value) -> Result<Vec<usize>, String> {
    let Some(list) = body.get("horizons").and_then(Value::as_array) else {
        return Ok(DEFAULT_HORIZONS.to_vec());
    };
    let mut out = Vec::new();
    for v in list {
        let s = match v {
            Value::Number(n) => n.to_string(),
            other => other.as_str().map(str::trim).unwrap_or("").to_string(),
        };
        let h: usize = s.parse().map_err(|_| format!("horizons: {s} is not a whole number of bars"))?;
        if !(1..=500).contains(&h) {
            return Err(format!("horizons: {h} is outside 1 to 500 bars"));
        }
        if !out.contains(&h) {
            out.push(h);
        }
    }
    if out.is_empty() || out.len() > MAX_HORIZONS {
        return Err(format!("horizons: give 1 to {MAX_HORIZONS} horizons"));
    }
    out.sort_unstable();
    Ok(out)
}

/// The bucket a hit is counted in on the timeline: its month for daily and slower bars, its
/// day for intraday ones.
fn bucket(t: OffsetDateTime, intraday: bool) -> String {
    let d = t.date();
    if intraday {
        d.to_string()
    } else {
        format!("{}-{:02}", d.year(), d.month() as u8)
    }
}

/// The signal to judge: `(id, name, builder, config, saved)`.
async fn signal_of(state: &AppState, body: &Value) -> Result<(Uuid, String, String, Value, bool), String> {
    let saved = body.get("signal_id").and_then(Value::as_str);
    let builder = body.get("builder").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
    match (saved, builder) {
        (Some(_), Some(_)) => Err("give signal_id (a saved Scanner signal) or builder and config, not both".into()),
        (Some(id), None) => {
            let id: Uuid = id.parse().map_err(|_| "signal_id must be a Scanner signal id".to_string())?;
            let s = otw_store::scanner::get_signal(&state.pool, id)
                .await
                .map_err(|e| e.to_string())?
                .ok_or_else(|| format!("unknown Scanner signal {id}: pick one from the Scanner's signals"))?;
            Ok((s.id, s.name, s.builder, s.config, true))
        }
        (None, Some(b)) => {
            let config = body.get("config").cloned().ok_or("config is required with builder (the Scanner's shape for that builder)")?;
            // Named for what it is, so what the Scanner gets reads as the signal.
            let name = eval::parse(b, &config).map(|s| s.describe()).map_err(|e| format!("signal: {e}"))?;
            Ok((Uuid::nil(), name, b.to_string(), config, false))
        }
        (None, None) => Err("give signal_id (a saved Scanner signal) or builder and config".into()),
    }
}

/// Refuse a signal that does not exist or that the Scanner would not judge, before the run is
/// recorded.
pub async fn precheck(state: &AppState, body: &Value) -> Result<(), String> {
    let (sig_id, name, builder, config, _) = signal_of(state, body).await?;
    crate::scanner_api::compile(state, sig_id, &name, &builder, &config).await.map(|_| ()).map_err(|e| format!("signal: {}", e.message()))
}

pub async fn scan(state: &AppState, cx: &RunCx, body: &Value) -> Result<Value, String> {
    let ids = dataset_ids(body);
    let horizons = horizons(body)?;
    let (sig_id, name, builder, config, saved) = signal_of(state, body).await?;
    let compiled = crate::scanner_api::compile(state, sig_id, &name, &builder, &config).await.map_err(|e| e.message().to_string())?;
    let summary_text = eval::parse(&builder, &config).map(|s| s.describe()).unwrap_or_default();
    let now = OffsetDateTime::now_utc();
    let mut rows: Vec<Value> = Vec::new();
    let mut timeline: BTreeMap<String, usize> = BTreeMap::new();
    // Pooled over every asset, per horizon: the forward returns after each hit, and those
    // after every bar (the baseline), measured as the event study measures them.
    let mut pooled: Vec<(Vec<f64>, Vec<f64>)> = vec![(Vec::new(), Vec::new()); horizons.len()];
    let mut any_intraday = false;
    let mut datasets = Vec::new();
    for id in &ids {
        let (ds, bars) = load(state, *id, None, None, SCAN_BARS).await?;
        // Every key of a row, so a table reads each one whatever happened to this asset.
        let base = json!({
            "dataset_id": ds.id, "ticker": ds.ticker, "timeframe": ds.timeframe, "provider": ds.provider,
            "bars": null, "hits": null, "first_hit": null, "last_hit": null, "hit_now": null,
            "fwd_1": null, "fwd_2": null, "fwd_3": null, "hit_rate_1": null, "hit_rate_2": null, "hit_rate_3": null,
            "note": null,
        });
        let tf = match crate::histdata::timeframe_secs(&ds.timeframe) {
            Ok(t) => t,
            Err(e) => {
                rows.push(with_note(base, said("note", "scan_unknown_timeframe", &[("error", arg_text(e.to_string()))])));
                continue;
            }
        };
        let closed = crate::histviz_alerts::closed_bars(&bars, tf, now);
        if closed.len() < 2 {
            rows.push(with_note(base, said("note", "scan_too_few_bars", &[])));
            continue;
        }
        let s = Ohlcv::of(&closed);
        let held = if compiled.reads_script() {
            let meta = crate::instrument_meta_api::resolved_or_stored(&state.pool, &ds.provider, &ds.asset_type, &ds.ticker)
                .await
                .map_err(|e| e.to_string())?;
            let info = crate::script::syminfo_for(&ds.provider, &ds.asset_type, &ds.ticker, meta.as_ref());
            let h = eval::script_history(info, &ds.timeframe);
            crate::script::watched(|| eval::held_bars(&[&compiled], &s, tf, Some(&h))).await
        } else {
            eval::held_bars(&[&compiled], &s, tf, None)
        };
        let intraday = tf < 86_400;
        any_intraday |= intraday;
        for &i in &held {
            *timeline.entry(bucket(s.ts[i], intraday)).or_default() += 1;
        }
        let ts: Vec<String> = s.ts.iter().map(|t| rfc3339(*t)).collect();
        let kept: Vec<usize> = horizons.iter().copied().filter(|h| *h <= s.len() / 2).collect();
        let study = crate::quant::events::study(&s.close, &ts, &held, held.len(), &kept, 10, 20);
        let mut row = base;
        row["bars"] = json!(s.len());
        row["hits"] = json!(held.len());
        row["first_hit"] = json!(held.first().map(|&i| &ts[i]));
        row["last_hit"] = json!(held.last().map(|&i| &ts[i]));
        row["hit_now"] = json!(held.last() == Some(&(s.len() - 1)));
        for (k, h) in horizons.iter().enumerate() {
            let st = study.horizons.iter().find(|x| x.horizon == *h).filter(|x| x.n > 0);
            row[format!("fwd_{}", k + 1)] = st.map(|x| num(x.mean)).unwrap_or(Value::Null);
            row[format!("hit_rate_{}", k + 1)] = st.map(|x| num(x.hit_rate)).unwrap_or(Value::Null);
            if kept.contains(h) {
                let c = &s.close;
                let fwd = |i: usize| (i + h < c.len() && c[i] > 0.0).then(|| c[i + h] / c[i] - 1.0);
                pooled[k].0.extend(held.iter().filter_map(|&i| fwd(i)));
                pooled[k].1.extend((0..c.len()).filter_map(fwd));
            }
        }
        if kept.len() < horizons.len() {
            texts::put(&mut row, "note", vec![said("note", "scan_horizon_left_out", &[])]);
        }
        rows.push(row);
        datasets.push(ds);
    }
    // Last hit first; assets that never hit, then those that could not be read, at the end.
    rows.sort_by(|a, b| b["last_hit"].as_str().unwrap_or("").cmp(a["last_hit"].as_str().unwrap_or("")));
    let hits: usize = rows.iter().filter_map(|r| r["hits"].as_u64()).sum::<u64>() as usize;
    let last_hit = rows.iter().filter_map(|r| r["last_hit"].as_str()).max().map(str::to_string);
    let mut summary = json!({
        "assets": ids.len(),
        "assets_hit": rows.iter().filter(|r| r["hits"].as_u64().is_some_and(|n| n > 0)).count(),
        "hits": hits,
        "hit_now": rows.iter().filter(|r| r["hit_now"] == json!(true)).count(),
        "last_hit": last_hit,
    });
    for (k, (fwd, base)) in pooled.iter().enumerate() {
        let n = fwd.len();
        summary[format!("fwd_{}", k + 1)] = if n > 0 { num(crate::quant::mean(fwd)) } else { Value::Null };
        summary[format!("hit_rate_{}", k + 1)] =
            if n > 0 { num(fwd.iter().filter(|r| **r > 0.0).count() as f64 / n as f64) } else { Value::Null };
        summary[format!("base_{}", k + 1)] = if base.is_empty() { Value::Null } else { num(crate::quant::mean(base)) };
        summary[format!("n_{}", k + 1)] = json!(n);
    }
    // The verdict reads the first horizon: the pooled mean after a hit against the pooled
    // baseline, the event study's own test (t of the difference over the hits' standard
    // error, n - 1 degrees of freedom).
    let verdict = match pooled.first() {
        Some((fwd, base)) => {
            let n = fwd.len();
            let m = crate::quant::mean(fwd);
            let b = crate::quant::mean(base);
            let se = if n > 1 { crate::quant::stddev(fwd) / (n as f64).sqrt() } else { f64::NAN };
            let t = if se > 0.0 { (m - b) / se } else { f64::NAN };
            let p = if t.is_finite() { crate::quant::special::t_two_sided(t, (n as f64 - 1.0).max(1.0)) } else { f64::NAN };
            let or_null = |x: f64, ok: bool| if ok { num(x) } else { Value::Null };
            crate::lab::verdict::edge_verdict("signal_scan", horizons[0] as u64, n as u64, or_null(m, n > 0), or_null(b, !base.is_empty()), num(p))
        }
        None => Value::Null,
    };
    let mut out = json!({
        "signal": { "id": if saved { json!(sig_id) } else { Value::Null }, "name": name, "builder": builder, "summary": summary_text, "saved": saved },
        "horizons": horizons,
        "columns": horizons.iter().enumerate().map(|(k, h)| json!({ "key": format!("fwd_{}", k + 1), "hit_rate_key": format!("hit_rate_{}", k + 1), "horizon": h })).collect::<Vec<_>>(),
        "intraday": any_intraday,
        "summary": summary,
        "verdict": verdict,
        "rows": rows,
        "timeline": timeline.into_iter().map(|(period, hits)| json!({ "period": period, "hits": hits })).collect::<Vec<_>>(),
        "bars_read": SCAN_BARS,
    });
    if body.get("save_as_scanner").and_then(Value::as_bool) == Some(true) {
        out["scanner"] = save(state, cx, &datasets, (sig_id, &name, &builder, &config, saved)).await;
    }
    Ok(out)
}

fn with_note(mut row: Value, note: Value) -> Value {
    row["hits"] = Value::Null;
    texts::put(&mut row, "note", vec![note]);
    row
}

/// One call to a Scanner route; the JSON answer, or the route's error.
async fn call(state: &AppState, method: &str, path: &str, body: Value) -> Result<Value, String> {
    let (status, text) = crate::internal_call::call(state, method, path, Some(body)).await.map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status.is_success() {
        Ok(v)
    } else {
        Err(v.get("error").and_then(Value::as_str).map(str::to_string).unwrap_or(text))
    }
}

fn id_of(v: &Value) -> Option<String> {
    v.get("id").and_then(Value::as_str).map(str::to_string)
}

/// Make the Scanner hive of the scanned assets, the signal when it was inline, and an alert
/// on the hive, each named `lab:<code>/<signal name>`; every object it made is linked to the
/// study as temporary, an item or a signal that already existed as consulted. `objects` lists
/// each with its link, its name and the page that opens it. What failed is answered as
/// `error`, the run itself stands.
async fn save(state: &AppState, cx: &RunCx, datasets: &[otw_store::histdata::Dataset], sig: (Uuid, &str, &str, &Value, bool)) -> Value {
    let (sig_id, name, builder, config, saved) = sig;
    let mut made = json!({ "hive_id": null, "alert_id": null, "signal_id": null, "item_ids": [], "objects": [], "error": null });
    let mut objects: Vec<Value> = Vec::new();
    let link = |module: &'static str, kind: &'static str, id: String, temporary: bool| {
        let state = state.clone();
        let cx = cx.clone();
        async move {
            match crate::lab::links::link_object(&state, cx.study_id, module, kind, &id, temporary, cx.actor, Some(cx.run_id)).await {
                Ok(l) => Some(json!({
                    "link_id": l.id, "module": module, "kind": kind, "id": id, "name": l.label, "temporary": temporary,
                    "url": crate::lab::links::find(module, kind).and_then(|k| k.url(&id)),
                })),
                Err(e) => {
                    tracing::warn!("lab signal scan: linking {module} {kind} {id}: {}", e.message());
                    None
                }
            }
        }
    };
    let named = crate::lab::links::temp_name(&cx.code, name);
    let go = async {
        let signal = if saved {
            objects.extend(link("scanner", "signal", sig_id.to_string(), false).await);
            sig_id.to_string()
        } else {
            let body = json!({ "name": named, "builder": builder, "config": config });
            let v = call(state, "POST", "/api/scanner/signals", body).await?;
            let id = id_of(&v).ok_or("the Scanner made the signal without an id")?;
            objects.extend(link("scanner", "signal", id.clone(), true).await);
            id
        };
        made["signal_id"] = json!(signal);
        let mut items = Vec::new();
        for d in datasets {
            let body = json!({ "provider": d.provider, "asset_type": d.asset_type, "ticker": d.ticker, "timeframe": d.timeframe });
            match call(state, "POST", "/api/scanner/items", body).await {
                Ok(v) => {
                    let id = id_of(&v).ok_or("the Scanner made an item without an id")?;
                    objects.extend(link("scanner", "item", id.clone(), true).await);
                    items.push(id);
                }
                Err(e) => {
                    // Already an item of the Scanner: use it, it stays the user's.
                    let found = otw_store::scanner::find_item(&state.pool, &d.provider, &d.ticker, &d.timeframe, None)
                        .await
                        .map_err(|e| e.to_string())?;
                    match found {
                        Some(it) => {
                            objects.extend(link("scanner", "item", it.id.to_string(), false).await);
                            items.push(it.id.to_string());
                        }
                        None => return Err(format!("{} {}: {e}", d.ticker, d.timeframe)),
                    }
                }
            }
        }
        made["item_ids"] = json!(items);
        let hive = call(state, "POST", "/api/scanner/hives", json!({ "name": named })).await?;
        let hive_id = id_of(&hive).ok_or("the Scanner made the hive without an id")?;
        objects.extend(link("scanner", "hive", hive_id.clone(), true).await);
        made["hive_id"] = json!(hive_id);
        call(state, "PUT", &format!("/api/scanner/hives/{hive_id}/items"), json!({ "item_ids": items })).await?;
        let alert = json!({ "name": named, "target_kind": "hive", "target_id": hive_id, "signal_ids": [signal] });
        let a = call(state, "POST", "/api/scanner/alerts", alert).await?;
        let alert_id = id_of(&a).ok_or("the Scanner made the alert without an id")?;
        objects.extend(link("scanner", "alert", alert_id.clone(), true).await);
        made["alert_id"] = json!(alert_id);
        Ok::<(), String>(())
    };
    if let Err(e) = go.await {
        made["error"] = json!(e);
    }
    made["objects"] = json!(objects);
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizons_are_whole_bars_up_to_three() {
        assert_eq!(horizons(&json!({})).unwrap(), vec![1, 5, 20]);
        assert_eq!(horizons(&json!({ "horizons": ["10", "2", "2"] })).unwrap(), vec![2, 10]);
        assert_eq!(horizons(&json!({ "horizons": [5, 1] })).unwrap(), vec![1, 5]);
        assert!(horizons(&json!({ "horizons": ["x"] })).unwrap_err().contains("x is not"));
        assert!(horizons(&json!({ "horizons": ["0"] })).is_err());
        assert!(horizons(&json!({ "horizons": ["1", "2", "3", "4"] })).is_err());
    }

    #[test]
    fn hits_bucket_by_month_or_day() {
        let t = OffsetDateTime::from_unix_timestamp(1_704_153_600).unwrap(); // 2024-01-02
        assert_eq!(bucket(t, false), "2024-01");
        assert_eq!(bucket(t, true), "2024-01-02");
    }
}
