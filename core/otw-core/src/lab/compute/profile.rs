//! `profile`: the characteristics of one asset in one run, composed from the quant module
//! (single-asset risk, return statistics, volatility report, seasonality) plus the trend
//! state of [`super::math`]. `similar`: other catalog datasets of the same timeframe ranked
//! by return correlation over their common periods (aligned by period through
//! `crate::align`) and by the distance between their standardised profiles.

use serde_json::{json, Value};
use uuid::Uuid;

use otw_store::histdata as hd;

use super::{bound, dataset_ids, load, math, num, opt, rfc3339, thin, MAX_BARS};
use crate::quant::{self, stats as st};
use crate::lab::texts::{self, arg_int, arg_text, count, said};
use crate::{align, timeframe, AppState};

/// Fewest bars a profile reads.
pub const MIN_BARS: usize = 30;
/// Points each series chart keeps.
const CHART_POINTS: usize = 500;
/// The window of the volatility rank and the rolling volatility, in bars.
const VOL_WINDOW: usize = 21;
/// Fewest common periods a correlation is read over.
pub const MIN_OVERLAP: usize = 30;
/// Most candidates one similarity run compares.
pub const MAX_CANDIDATES: usize = 200;
/// Bars a candidate is read with for the similarity (the newest).
const SIMILAR_BARS: i64 = 5000;

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The figures the similarity compares, in this order.
pub const FEATURES: &[&str] =
    &["annual_return", "volatility", "sharpe", "max_drawdown", "skew", "excess_kurtosis", "hurst", "autocorr_1", "abs_autocorr_1", "avg_range"];

/// A profile and its feature vector.
pub struct Profiled {
    pub result: Value,
    pub features: Vec<Option<f64>>,
}

fn buckets(b: &[quant::SeasonBucket], label: impl Fn(usize) -> String) -> Vec<Value> {
    b.iter()
        .filter(|x| x.count > 0)
        .map(|x| json!({ "key": x.key, "label": label(x.key), "count": x.count, "mean_return": num(x.value), "hit_rate": num(x.win_rate) }))
        .collect()
}

/// Bars the spacing of the data is read over, the newest.
const SPACING_BARS: usize = 250;

/// Real monthly returns, from one month-end close to the next, by the calendar month of the
/// later one: `(month 0..11, return)`. None for bars of a month or longer.
///
/// The last month of the data counts only when it is complete. The rule: the data's spacing is
/// the longest gap between two consecutive bars among the newest [`SPACING_BARS`] (a weekend,
/// a holiday); the month is complete when the last bar plus that gap reaches the next month,
/// that is, no bar of the month can still be missing. A month that ends on a weekend for an
/// exchange calendar is therefore complete on its last Friday. A hole in the data longer than
/// a holiday inside that window would make an unfinished last month count; only the newest
/// bars are read to keep that unlikely.
pub fn monthly_returns(bars: &[hd::Bar], timeframe: &str) -> Vec<(u8, f64)> {
    let monthly_or_longer = crate::timeframe::Timeframe::parse(timeframe).ok().and_then(|t| t.secs()).is_none();
    if monthly_or_longer || bars.is_empty() {
        return Vec::new();
    }
    let mut ends: Vec<((i32, u8), f64)> = Vec::new();
    for b in bars {
        let key = (b.ts.year(), b.ts.month() as u8 - 1);
        match ends.last_mut() {
            Some((k, c)) if *k == key => *c = b.close,
            _ => ends.push((key, b.close)),
        }
    }
    if !last_month_complete(bars) {
        ends.pop();
    }
    ends.windows(2).filter(|w| w[0].1 > 0.0).map(|w| (w[1].0 .1, w[1].1 / w[0].1 - 1.0)).collect()
}

/// Whether the month of the last bar is complete, by the rule of [`monthly_returns`].
fn last_month_complete(bars: &[hd::Bar]) -> bool {
    let tail = &bars[bars.len().saturating_sub(SPACING_BARS)..];
    let Some(gap) = tail.windows(2).map(|w| w[1].ts - w[0].ts).max() else { return false };
    let last = bars[bars.len() - 1].ts;
    (last + gap).month() != last.month() || (last + gap).year() != last.year()
}

fn monthly_buckets(rets: &[(u8, f64)]) -> Vec<Value> {
    (0u8..12)
        .filter_map(|m| {
            let xs: Vec<f64> = rets.iter().filter(|(k, _)| *k == m).map(|(_, r)| *r).collect();
            (!xs.is_empty()).then(|| {
                let hit = xs.iter().filter(|r| **r > 0.0).count() as f64 / xs.len() as f64;
                json!({ "key": m, "label": MONTHS[m as usize], "count": xs.len(), "mean_monthly": num(crate::quant::mean(&xs)), "hit_rate": num(hit) })
            })
        })
        .collect()
}

/// What a profile names of its dataset.
pub struct Meta<'a> {
    pub id: Uuid,
    pub ticker: &'a str,
    pub timeframe: &'a str,
    pub provider: &'a str,
}

impl<'a> From<&'a hd::Dataset> for Meta<'a> {
    fn from(d: &'a hd::Dataset) -> Self {
        Meta { id: d.id, ticker: &d.ticker, timeframe: &d.timeframe, provider: &d.provider }
    }
}

/// The profile of one dataset's bars (ascending, at least [`MIN_BARS`]).
pub fn compute(ds: &Meta<'_>, bars: &[hd::Bar]) -> Profiled {
    let ts: Vec<String> = bars.iter().map(|b| rfc3339(b.ts)).collect();
    let closes: Vec<f64> = bars.iter().map(|b| b.close).collect();
    let ppy = align::observed_ppy(&ts, quant::periods_per_year(ds.timeframe));
    let single = quant::analyze_single(&closes, &ts, ds.timeframe, 0.95);
    let rets = quant::returns(&closes);
    let positive = closes.iter().all(|c| *c > 0.0);
    let lr: Vec<f64> = if positive { st::log_returns(&closes) } else { Vec::new() };
    let moments = st::moments(&lr);
    let tail = st::tail_risk(&rets, 0.95, 0.10);
    let hurst = st::hurst(&lr);
    let sharpe = st::sharpe_inference(&rets, ppy, 0.0, 0.0, 0.95);
    let acf = st::acf(&lr, 1);
    let abs: Vec<f64> = lr.iter().map(|r| r.abs()).collect();
    let abs_acf = st::acf(&abs, 1);
    let total = match (closes.first(), closes.last()) {
        (Some(a), Some(b)) if *a > 0.0 => Some(b / a - 1.0),
        _ => None,
    };
    let years = rets.len() as f64 / ppy;
    let annual = total.and_then(|t| quant::cagr(t, years));

    let ohlc: Vec<quant::vol::Bar> = bars.iter().map(|b| quant::vol::Bar { open: b.open, high: b.high, low: b.low, close: b.close }).collect();
    let report = quant::vol::vol_report(&ohlc, &ts, ppy, VOL_WINDOW, VOL_WINDOW);
    let cone = report.as_ref().and_then(|r| r.cones.iter().find(|c| c.window == VOL_WINDOW).or(r.cones.first()));
    let rank = cone.map(|c| c.current_rank);
    let rolling: Vec<Value> = report
        .as_ref()
        .map(|r| r.rolling.iter().map(|p| json!({ "ts": p.ts, "vol": opt(p.cc) })).collect())
        .unwrap_or_default();

    let trend = math::trend(&closes);
    let has_hour = quant::periods_per_year(ds.timeframe) >= 2.0 * 252.0;
    let months: Vec<u8> = bars.iter().map(|b| b.ts.month() as u8 - 1).collect();
    let weekdays: Vec<u8> = bars.iter().map(|b| b.ts.weekday().number_days_from_monday()).collect();
    let hours: Vec<u8> = bars.iter().map(|b| b.ts.hour()).collect();
    let season = quant::seasonality(&closes, &months, &weekdays, &hours, false, has_hour);

    let volume: Vec<f64> = bars.iter().map(|b| b.volume).collect();
    let dollar: Vec<f64> = bars.iter().map(|b| b.volume * b.close).collect();
    let range: Vec<f64> = bars.iter().filter(|b| b.close > 0.0).map(|b| (b.high - b.low) / b.close).collect();
    let avg_range = math::mean(&range);

    let price: Vec<Value> = thin(&bars.iter().map(|b| (rfc3339(b.ts), b.close)).collect::<Vec<_>>(), CHART_POINTS)
        .into_iter()
        .map(|(t, c)| json!({ "ts": t, "close": c }))
        .collect();
    let drawdown: Vec<Value> =
        thin(&single.drawdown_curve.iter().map(|p| (p.ts.clone(), p.dd)).collect::<Vec<_>>(), CHART_POINTS)
            .into_iter()
            .map(|(t, dd)| json!({ "ts": t, "dd": num(dd) }))
            .collect();

    let features = vec![
        annual,
        Some(single.hv_annual),
        sharpe.as_ref().map(|s| s.sharpe_annual),
        Some(single.max_drawdown),
        moments.as_ref().map(|m| m.skew),
        moments.as_ref().map(|m| m.excess_kurtosis),
        hurst.rs,
        acf.get(1).copied(),
        abs_acf.get(1).copied(),
        avg_range,
    ];
    let result = json!({
        "dataset_id": ds.id,
        "ticker": ds.ticker,
        "timeframe": ds.timeframe,
        "provider": ds.provider,
        "from": ts.first(),
        "until": ts.last(),
        "bars": bars.len(),
        "intraday": crate::timeframe::Timeframe::parse(ds.timeframe).map(|t| t.is_intraday()).unwrap_or(false),
        "periods_per_year": num(ppy),
        "returns": {
            "annual_return": opt(annual),
            "total_return": opt(total),
            "volatility": num(single.hv_annual),
            "sharpe": opt(sharpe.as_ref().map(|s| s.sharpe_annual)),
            "max_drawdown": num(single.max_drawdown),
            "var_95": num(single.var_hist),
            "cvar_95": num(single.cvar),
            "mean_return": num(single.mean_return),
        },
        "distribution": {
            "skew": opt(moments.as_ref().map(|m| m.skew)),
            "excess_kurtosis": opt(moments.as_ref().map(|m| m.excess_kurtosis)),
            "jb_pvalue": opt(moments.as_ref().map(|m| m.jb_pvalue)),
            "tail_ratio": opt(tail.as_ref().and_then(|t| t.tail_ratio)),
            "var_cornish_fisher": opt(tail.as_ref().map(|t| t.var_cornish_fisher)),
        },
        "dependence": {
            "hurst": opt(hurst.rs),
            "hurst_dfa": opt(hurst.dfa),
            "autocorr_1": opt(acf.get(1).copied()),
            "abs_autocorr_1": opt(abs_acf.get(1).copied()),
        },
        "volatility": {
            "current": opt(cone.map(|c| c.current)),
            "median": opt(cone.map(|c| c.median)),
            "rank": opt(rank),
            "window": VOL_WINDOW,
            "regime": math::vol_regime(rank),
        },
        "trend": {
            "state": trend.state,
            "short_period": trend.short_period,
            "long_period": trend.long_period,
            "sma_short": opt(trend.sma_short),
            "sma_long": opt(trend.sma_long),
            "close_vs_long": opt(trend.close_vs_long),
        },
        "seasonality": {
            // Each bucket's `mean_return` is the mean return of one bar (one period) of that
            // weekday, month or hour; `monthly_return` is a real month to month return.
            "basis": "per_period",
            "weekday": buckets(&season.weekday, |k| WEEKDAYS.get(k).unwrap_or(&"?").to_string()),
            "month": buckets(&season.month, |k| MONTHS.get(k).unwrap_or(&"?").to_string()),
            "monthly_return": monthly_buckets(&monthly_returns(bars, ds.timeframe)),
            "monthly_note": "Month-end close to month-end close; the last month of the data counts only once its last bar is in.",
            "hour": buckets(&season.hour, |k| format!("{k:02}h")),
            "has_hour": season.has_hour,
            // The stored bars are stamped in UTC and the hours read those stamps.
            "timezone": "UTC",
        },
        "liquidity": {
            "avg_volume": opt(math::mean(&volume)),
            // Volume times close: in the quote currency of the dataset.
            "avg_dollar_volume": opt(math::mean(&dollar)),
            "avg_range": opt(avg_range),
        },
        "features": FEATURES.iter().zip(&features).map(|(k, v)| (k.to_string(), opt(*v))).collect::<serde_json::Map<String, Value>>(),
        "series": {
            "price": price,
            "drawdown": drawdown,
            "rolling_vol": thin(&rolling, CHART_POINTS),
        },
    });
    Profiled { result, features }
}

pub async fn profile(state: &AppState, body: &Value) -> Result<Value, String> {
    let id = *dataset_ids(body).first().ok_or("profile takes one dataset")?;
    let (ds, bars) = load(state, id, bound(body, "from")?, bound(body, "until")?, MAX_BARS).await?;
    if bars.len() < MIN_BARS {
        return Err(format!(
            "a profile needs at least {MIN_BARS} bars in the selected range, {} {} has {}",
            ds.ticker,
            ds.timeframe,
            bars.len()
        ));
    }
    Ok(compute(&Meta::from(&ds), &bars).result)
}

/// A correlation of period returns over the common periods of two series.
#[derive(Debug, Clone, PartialEq)]
pub struct Corr {
    pub r: Option<f64>,
    /// Common periods the returns were read over (the returns count), also when too few.
    pub overlap: usize,
    /// The clock it was measured on when coarser than the stored one (`1w` for mixed
    /// calendars); `None` on the stored clock.
    pub measured_on: Option<String>,
    /// Why no correlation is read, a coded sentence (`texts::said`).
    pub note: Option<Value>,
}

/// Correlation of period returns of two series over their common periods, through `align`
/// (mixed calendars measured on the coarser clock, as the quant module does).
fn correlation(stored: timeframe::Timeframe, a: (&str, &[String], &[f64]), b: (&str, &[String], &[f64]), window: Option<usize>) -> Corr {
    let series = [align::Series { label: a.0, ts: a.1 }, align::Series { label: b.0, ts: b.1 }];
    let (grain, _) = align::measure_grain(stored, &series);
    let measured_on = (grain != stored).then(|| grain.label());
    let merged = align::merge(&series, align::Grain::At(grain), align::Join::Intersection);
    let mut ca: Vec<f64> = Vec::new();
    let mut cb: Vec<f64> = Vec::new();
    for row in 0..merged.rows() {
        if let (Some(i), Some(j)) = (merged.maps[0][row], merged.maps[1][row]) {
            ca.push(a.2[i]);
            cb.push(b.2[j]);
        }
    }
    if let Some(w) = window.filter(|w| *w > 0) {
        let keep = (w + 1).min(ca.len());
        ca.drain(..ca.len() - keep);
        cb.drain(..cb.len() - keep);
    }
    let overlap = ca.len().saturating_sub(1);
    if overlap < MIN_OVERLAP {
        return Corr {
            r: None,
            overlap,
            measured_on,
            note: Some(said("note", "corr_too_few", &[("n", arg_int(overlap)), ("min", arg_int(MIN_OVERLAP))])),
        };
    }
    let labels = vec![a.0.to_string(), b.0.to_string()];
    let m = quant::correlation_matrix(&labels, &[quant::returns(&ca), quant::returns(&cb)]);
    Corr { r: Some(m.matrix[0][1]), overlap, measured_on, note: None }
}

struct Candidate {
    ds: hd::Dataset,
    features: Option<Vec<Option<f64>>>,
    correlation: Corr,
    /// The correlation was read on a clock (stored or coarser); `false` when nothing could be
    /// aligned (no bars, intraday bars of another provider).
    clocked: bool,
}

/// The clock every correlation of a ranking was read on, when it is one coarser clock for all
/// of them: what the result announces once at its top. `None` as soon as one was read on the
/// stored clock (each row then says its own), when they differ, or when none was read.
/// `clocks` holds each read correlation's coarser clock, `None` for the stored one.
fn common_coarser_clock(clocks: &[Option<String>]) -> Option<String> {
    let first = clocks.first()?.clone()?;
    clocks.iter().all(|c| c.as_deref() == Some(first.as_str())).then_some(first)
}

pub async fn similar(state: &AppState, cx: &super::RunCx, body: &Value) -> Result<Value, String> {
    let id = *dataset_ids(body).first().ok_or("similar takes one dataset")?;
    let method = body["method"].as_str().unwrap_or("both");
    let scope = body["scope"].as_str().unwrap_or("universe");
    let top = body["top"].as_u64().unwrap_or(10).clamp(1, 100) as usize;
    let window = body["window"].as_u64().map(|w| w as usize);
    let (target, bars) = load(state, id, None, None, SIMILAR_BARS).await?;
    if bars.len() < MIN_BARS {
        return Err(format!("{} {} has {}: at least {MIN_BARS} are needed", target.ticker, target.timeframe, count(bars.len(), "bar", "bars")));
    }
    let stored = timeframe::Timeframe::parse(&target.timeframe).map_err(|e| format!("unknown timeframe: {e}"))?;
    let pool = &state.pool;
    let pool_ids: Vec<Uuid> = match scope {
        "universe" => {
            // The universe named, else the study's own when it has exactly one.
            let named: Option<Uuid> = body["universe_id"].as_str().and_then(|s| s.parse().ok());
            let own = otw_store::lab::get_study(pool, cx.study_id).await.map_err(|e| e.to_string())?.map(|s| s.universe_ids).unwrap_or_default();
            let uid = match (named, own.as_slice()) {
                (Some(u), _) => u,
                (None, [only]) => *only,
                (None, _) => return Err("universe_id is required with scope universe: pick one of the study's universes".into()),
            };
            let u = otw_store::lab::get_universe(pool, uid)
                .await
                .map_err(|e| e.to_string())?
                .ok_or_else(|| format!("unknown universe {uid}: pick one from the Lab's universes"))?;
            u.dataset_ids
        }
        _ => hd::list_datasets(pool).await.map_err(|e| e.to_string())?.into_iter().map(|d| d.id).collect(),
    };
    let found = otw_store::lab::datasets_by_ids(pool, &pool_ids).await.map_err(|e| e.to_string())?;
    let mut ids: Vec<Uuid> = pool_ids
        .iter()
        .copied()
        .filter(|c| *c != id && found.iter().any(|d| d.id == *c && d.timeframe == target.timeframe))
        .collect();
    let candidates = ids.len();
    ids.truncate(MAX_CANDIDATES);
    let target_profile = compute(&Meta::from(&target), &bars);
    let tts: Vec<String> = bars.iter().map(|b| rfc3339(b.ts)).collect();
    let tcl: Vec<f64> = bars.iter().map(|b| b.close).collect();
    let mut cands: Vec<Candidate> = Vec::new();
    for cid in &ids {
        let (ds, cbars) = load(state, *cid, None, None, SIMILAR_BARS).await?;
        let features = (cbars.len() >= MIN_BARS).then(|| compute(&Meta::from(&ds), &cbars).features);
        let none = |note: Value| Corr { r: None, overlap: 0, measured_on: None, note: Some(note) };
        let (correlation, clocked) = if cbars.len() < 2 {
            (none(said("note", "corr_no_bars", &[])), false)
        } else if stored.is_intraday() && ds.provider != target.provider {
            (none(said("note", "corr_other_provider", &[])), false)
        } else {
            let cts: Vec<String> = cbars.iter().map(|b| rfc3339(b.ts)).collect();
            let ccl: Vec<f64> = cbars.iter().map(|b| b.close).collect();
            (correlation(stored, (&target.ticker, &tts, &tcl), (&ds.ticker, &cts, &ccl), window), true)
        };
        cands.push(Candidate { ds, features, correlation, clocked });
    }
    // Standardise over the target and every candidate that has a profile.
    let mut matrix: Vec<Vec<Option<f64>>> = vec![target_profile.features.clone()];
    matrix.extend(cands.iter().map(|c| c.features.clone().unwrap_or_else(|| vec![None; FEATURES.len()])));
    let z = math::standardise(&matrix);
    let mut rows: Vec<Value> = Vec::new();
    for (i, c) in cands.iter().enumerate() {
        let dist = c.features.as_ref().and_then(|_| math::distance(&z[0], &z[i + 1]));
        let (corr, overlap) = (c.correlation.r, c.correlation.overlap);
        let mut notes: Vec<Value> = Vec::new();
        if method != "features" {
            notes.extend(c.correlation.note.clone());
            if let Some(g) = &c.correlation.measured_on {
                notes.push(said("note", "corr_coarser_clock", &[("tf", arg_text(g.clone()))]));
            }
        }
        if method != "correlation" && dist.is_none() {
            notes.push(said("note", "profile_too_few_bars", &[("min", arg_int(MIN_BARS))]));
        }
        let score = math::score(method, if method == "features" { None } else { corr }, if method == "correlation" { None } else { dist });
        rows.push(json!({
            "dataset_id": c.ds.id,
            "ticker": c.ds.ticker,
            "provider": c.ds.provider,
            "timeframe": c.ds.timeframe,
            "label": c.ds.label,
            "correlation": opt(corr),
            "overlap": if method == "features" { Value::Null } else { json!(overlap) },
            // The clock this row's correlation was read on, the stored one included; null when
            // no correlation was read.
            "measured_on": if method != "features" && c.clocked {
                json!(c.correlation.measured_on.clone().unwrap_or_else(|| target.timeframe.clone()))
            } else {
                Value::Null
            },
            "feature_distance": opt(dist),
            "score": opt(score),
        }));
        texts::put(rows.last_mut().expect("just pushed"), "note", notes);
    }
    // Scored first, best score first; the unscored keep their note at the end.
    rows.sort_by(|a, b| {
        let (x, y) = (a["score"].as_f64(), b["score"].as_f64());
        match (x, y) {
            (Some(x), Some(y)) => y.total_cmp(&x),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });
    let scored = rows.iter().filter(|r| r["score"].is_number()).count();
    let unscored: Vec<Value> = rows.iter().filter(|r| !r["score"].is_number()).cloned().collect();
    let mut ranked: Vec<Value> = rows.into_iter().filter(|r| r["score"].is_number()).take(top).collect();
    for (n, r) in ranked.iter_mut().enumerate() {
        r["rank"] = json!(n + 1);
    }
    let best = ranked.first().cloned().unwrap_or(Value::Null);
    ranked.extend(unscored);
    // Announced once at the top only when every correlation read used one coarser clock.
    let clocks: Vec<Option<String>> = if method == "features" {
        Vec::new()
    } else {
        cands.iter().filter(|c| c.clocked).map(|c| c.correlation.measured_on.clone()).collect()
    };
    let measured_on = common_coarser_clock(&clocks);
    let measured_note = measured_on
        .as_ref()
        .map(|g| vec![said("note", "all_coarser_clock", &[("tf", arg_text(g.clone())), ("ticker", arg_text(target.ticker.clone()))])])
        .unwrap_or_default();
    let mut out = json!({
        "target": { "dataset_id": target.id, "ticker": target.ticker, "timeframe": target.timeframe, "provider": target.provider },
        "method": method,
        "scope": scope,
        "window": window,
        "candidates": candidates,
        "measured_on": measured_on,
        "intraday": stored.is_intraday(),
        "compared": ids.len(),
        "scored": scored,
        "features": FEATURES,
        "best": best,
        "rows": ranked,
    });
    texts::put(&mut out, "measured_note", measured_note);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bars(n: usize, f: impl Fn(usize) -> f64) -> Vec<hd::Bar> {
        (0..n)
            .map(|i| {
                let c = f(i);
                hd::Bar {
                    ts: time::OffsetDateTime::from_unix_timestamp(1_700_000_000 + i as i64 * 86_400).unwrap(),
                    open: c,
                    high: c * 1.01,
                    low: c * 0.99,
                    close: c,
                    volume: 100.0,
                    adj_open: None,
                    adj_high: None,
                    adj_low: None,
                    adj_close: None,
                }
            })
            .collect()
    }

    fn ds() -> Meta<'static> {
        Meta { id: Uuid::nil(), ticker: "X", timeframe: "1d", provider: "p" }
    }

    #[test]
    fn a_profile_reads_every_figure_its_view_names() {
        // A growing series with a wobble, so every estimator has something to read.
        let b = bars(400, |i| 100.0 * (1.0005f64).powi(i as i32) * (1.0 + 0.02 * ((i as f64) * 0.7).sin()));
        let p = compute(&ds(), &b);
        for m in crate::lab::view::PROFILE.metrics {
            assert!(crate::lab::view::resolve(&p.result, m.path).is_some(), "{}", m.path);
        }
        assert_eq!(p.result["trend"]["state"], "up");
        assert_eq!(p.result["liquidity"]["avg_volume"], json!(100.0));
        assert!((p.result["liquidity"]["avg_range"].as_f64().unwrap() - 0.02).abs() < 1e-9);
        assert_eq!(p.features.len(), FEATURES.len());
        // Daily bars every day of the week: seven weekday buckets, no hour axis.
        assert_eq!(p.result["seasonality"]["weekday"].as_array().unwrap().len(), 7);
        assert_eq!(p.result["seasonality"]["hour"], json!([]));
        assert!(p.result["series"]["price"].as_array().unwrap().len() <= CHART_POINTS + 1);
        assert_eq!(p.result["seasonality"]["basis"], "per_period");
        assert_eq!(p.result["seasonality"]["timezone"], "UTC");
        assert!(!p.result["seasonality"]["monthly_return"].as_array().unwrap().is_empty());
    }

    #[test]
    fn monthly_returns_go_from_month_end_to_month_end() {
        // Daily bars every day from 2023-11-14: closes rise by one each day.
        let b = bars(80, |i| 100.0 + i as f64);
        let m = monthly_returns(&b, "1d");
        // Month ends: Nov 30 (116), Dec 31 (147), Jan 31 (178), Feb 1 (179). The data stops on
        // February 1, before that month's last bar: February is left out.
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].0, 11);
        assert!((m[0].1 - (147.0 / 116.0 - 1.0)).abs() < 1e-12, "{m:?}");
        assert_eq!(m[1].0, 0);
        assert!((m[1].1 - (178.0 / 147.0 - 1.0)).abs() < 1e-12);
        assert!(monthly_returns(&b, "1M").is_empty());
        // Stopping on January 31, the month's last bar: January is complete and kept.
        let m = monthly_returns(&b[..79], "1d");
        assert_eq!(m.len(), 2);
        assert_eq!(m[1].0, 0);
        // Stopping on January 30: one bar of January is still to come, it is left out.
        let m = monthly_returns(&b[..78], "1d");
        assert_eq!(m.len(), 1);
    }

    #[test]
    fn an_exchange_month_is_complete_on_its_last_trading_day() {
        // Weekdays only, from Monday 2023-11-06; December 2023 ends on a Sunday, so Friday the
        // 29th is its last bar.
        let start = time::macros::datetime!(2023-11-06 0:00 UTC);
        let mut b: Vec<hd::Bar> = Vec::new();
        let mut day = start;
        while day <= time::macros::datetime!(2023-12-29 0:00 UTC) {
            if day.weekday().number_days_from_monday() < 5 {
                let c = 100.0 + b.len() as f64;
                b.push(hd::Bar { ts: day, open: c, high: c, low: c, close: c, volume: 1.0, adj_open: None, adj_high: None, adj_low: None, adj_close: None });
            }
            day += time::Duration::days(1);
        }
        let m = monthly_returns(&b, "1d");
        assert_eq!(m.iter().map(|x| x.0).collect::<Vec<_>>(), vec![11], "December kept: {m:?}");
        // Ending on Wednesday the 27th, two trading days are missing: December is dropped.
        let cut = b.iter().position(|x| x.ts == time::macros::datetime!(2023-12-28 0:00 UTC)).unwrap();
        assert!(monthly_returns(&b[..cut], "1d").is_empty());
    }

    #[test]
    fn identical_series_correlate_fully_and_a_short_overlap_says_so() {
        let tf = timeframe::Timeframe::parse("1d").unwrap();
        let b = bars(120, |i| 100.0 + ((i * 7919) % 13) as f64);
        let ts: Vec<String> = b.iter().map(|x| rfc3339(x.ts)).collect();
        let cl: Vec<f64> = b.iter().map(|x| x.close).collect();
        let c = correlation(tf, ("A", &ts, &cl), ("B", &ts, &cl), None);
        assert!((c.r.unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(c.overlap, 119);
        let c = correlation(tf, ("A", &ts, &cl), ("B", &ts[100..], &cl[100..]), None);
        assert!(c.r.is_none());
        // The real count is kept with the note, a full sentence.
        assert_eq!(c.overlap, 19);
        let note = c.note.unwrap();
        assert_eq!(note["text"], "Only 19 common periods: at least 30 are needed for a correlation.");
        assert_eq!((note["code"].as_str(), note["args"]["n"]["value"].as_u64()), (Some("corr_too_few"), Some(19)));
        for from in [117, 118] {
            let c = correlation(tf, ("A", &ts, &cl), ("B", &ts[from..], &cl[from..]), None);
            let text = format!("Only {}: at least 30 are needed for a correlation.", count(c.overlap, "common period", "common periods"));
            assert_eq!(c.note.unwrap()["text"], json!(text));
        }
        let c = correlation(tf, ("A", &ts, &cl), ("B", &ts, &cl), Some(40));
        assert_eq!(c.overlap, 40);
        assert!(c.measured_on.is_none());
    }

    #[test]
    fn the_top_notice_names_a_coarser_clock_only_when_every_correlation_used_it() {
        let w = || Some("1w".to_string());
        assert_eq!(common_coarser_clock(&[w(), w()]), w());
        // One row weekly, the others on the stored clock: no top notice, each row says its own.
        assert_eq!(common_coarser_clock(&[None, w(), None]), None);
        // No row weekly (a whole catalog of one calendar): none.
        assert_eq!(common_coarser_clock(&[None, None]), None);
        assert_eq!(common_coarser_clock(&[w(), Some("1M".into())]), None);
        assert_eq!(common_coarser_clock(&[]), None);
    }
}
