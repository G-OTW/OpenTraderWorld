//! Readings of what the Fundamentals module stores, through its own routes: a company's
//! ratios and annual history, a macro series, companies side by side. Nothing is fetched from
//! a provider here: a company or a series that is not stored is an error naming where to add
//! it. Fundamentals gives margins and yields in percent; the Lab stores them as fractions,
//! like every other result.

use serde_json::{json, Value};

use super::{math, num, opt, RunError};
use crate::lab::texts::{self, arg_text, said};
use crate::AppState;

/// Annual statements the history keeps, the newest.
const HISTORY_YEARS: usize = 12;
/// Observations a macro reading keeps for its chart.
const SERIES_POINTS: usize = 600;
/// Rows of the recent observations table.
const RECENT: usize = 12;
/// Companies one comparison reads.
const MAX_COMPANIES: usize = 30;

/// GET a Fundamentals route; `Ok(None)` for a 404 (not stored).
async fn get(state: &AppState, path: &str) -> Result<Option<Value>, String> {
    let (status, text) = crate::internal_call::call(state, "GET", path, None).await.map_err(|e| e.to_string())?;
    if status == axum::http::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status.is_success() {
        Ok(Some(v))
    } else {
        Err(v.get("error").and_then(Value::as_str).map(str::to_string).unwrap_or(text))
    }
}

fn percent(v: &Value, key: &str) -> Value {
    v.get(key).and_then(Value::as_f64).map(|x| num(x / 100.0)).unwrap_or(Value::Null)
}

fn ratio(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) if b != 0.0 => Some(a / b),
        _ => None,
    }
}

/// The sentence a person reads; the call that adds the company is the machine field `fix`
/// ([`add_fix`]), never spelled out here.
fn not_stored(ticker: &str) -> String {
    format!("{ticker} is not stored in Fundamentals: add it there from the company search, then run again.")
}

/// The one call that adds a company by ticker in Fundamentals (`POST /api/fundamentals/companies
/// {ticker}`, which resolves it on EDGAR and fetches it in the background). The page offers it
/// as a button, through the user's own session.
pub fn add_fix(ticker: &str) -> Value {
    json!({ "kind": "fundamentals_add", "ticker": ticker, "method": "POST", "path": "/api/fundamentals/companies", "body": { "ticker": ticker } })
}

fn missing(ticker: &str) -> RunError {
    RunError { message: not_stored(ticker), fix: Some(add_fix(ticker)) }
}

/// A ticker as Fundamentals keys it: trimmed, upper case. No other rewriting.
fn clean_ticker(t: &str) -> String {
    t.trim().to_ascii_uppercase()
}

/// The ratios of a stored company, as fractions where Fundamentals gives percents.
fn ratios(m: &Value) -> Value {
    json!({
        "pe": m.get("pe").cloned().unwrap_or(Value::Null),
        "ps": m.get("ps").cloned().unwrap_or(Value::Null),
        "pb": m.get("pb").cloned().unwrap_or(Value::Null),
        "ev_ebitda": m.get("ev_ebitda").cloned().unwrap_or(Value::Null),
        "dividend_yield": percent(m, "dividend_yield"),
        "fcf_yield": percent(m, "fcf_yield"),
        "gross_margin": percent(m, "gross_margin"),
        "operating_margin": percent(m, "operating_margin"),
        "net_margin": percent(m, "net_margin"),
        "roe": percent(m, "roe"),
        "roic": percent(m, "roic"),
        "debt_equity": m.get("debt_equity").cloned().unwrap_or(Value::Null),
        "current_ratio": m.get("current_ratio").cloned().unwrap_or(Value::Null),
    })
}

/// The annual income history of a stored company, oldest first: revenue, income, margins
/// and revenue growth on the year before.
async fn history(state: &AppState, ticker: &str) -> Result<Vec<Value>, String> {
    let path = format!("/api/fundamentals/companies/{ticker}/statements?kind=income&freq=annual");
    let v = get(state, &path).await?.ok_or_else(|| not_stored(ticker))?;
    let rows: Vec<&Value> = v["statements"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let start = rows.len().saturating_sub(HISTORY_YEARS + 1);
    let mut out = Vec::new();
    let mut prev_revenue: Option<f64> = None;
    for (i, s) in rows.iter().enumerate() {
        let line = |k: &str| s["lines"].get(k).and_then(Value::as_f64);
        let revenue = line("revenue");
        let growth = match (revenue, prev_revenue) {
            (Some(r), Some(p)) if p > 0.0 => Some(r / p - 1.0),
            _ => None,
        };
        prev_revenue = revenue;
        if i < start {
            continue;
        }
        out.push(json!({
            "period": s["period"],
            "fiscal_year": s["fiscal_year"],
            "period_end": s["period_end"],
            "revenue": opt(revenue),
            "net_income": opt(line("net_income")),
            "operating_income": opt(line("operating_income")),
            "gross_margin": opt(ratio(line("gross_profit"), revenue)),
            "operating_margin": opt(ratio(line("operating_income"), revenue)),
            "net_margin": opt(ratio(line("net_income"), revenue)),
            "revenue_growth": opt(growth),
        }));
    }
    // The extra year read before the window only served the first growth.
    if out.len() > HISTORY_YEARS {
        out.remove(0);
    }
    Ok(out)
}

pub async fn company(state: &AppState, body: &Value) -> Result<Value, RunError> {
    let ticker = clean_ticker(body["ticker"].as_str().unwrap_or(""));
    if ticker.is_empty() {
        return Err("ticker is required".to_string().into());
    }
    let c = get(state, &format!("/api/fundamentals/companies/{ticker}")).await?.ok_or_else(|| missing(&ticker))?;
    let c = &c["company"];
    let m = &c["metrics"];
    let history = history(state, &ticker).await.map_err(|e| if e.contains("is not stored") { missing(&ticker) } else { e.into() })?;
    let latest = history.last().cloned().unwrap_or(Value::Null);
    Ok(json!({
        "ticker": c["ticker"],
        "name": c["name"],
        "sector": c["sector"],
        "industry": c["industry"],
        "exchange": c["exchange"],
        "currency": c["currency"],
        "status": c["status"],
        "basis": m.get("basis").cloned().unwrap_or(Value::Null),
        "price": m.get("price").cloned().unwrap_or(Value::Null),
        "market_cap": m.get("market_cap").cloned().unwrap_or(Value::Null),
        "enterprise_value": m.get("enterprise_value").cloned().unwrap_or(Value::Null),
        "ratios": ratios(m),
        "latest": latest,
        "history": history,
    }))
}

pub async fn compare(state: &AppState, body: &Value) -> Result<Value, RunError> {
    let mut tickers: Vec<String> = Vec::new();
    for t in body["tickers"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let t = clean_ticker(t);
        if !t.is_empty() && !tickers.contains(&t) {
            tickers.push(t);
        }
    }
    if tickers.is_empty() {
        return Err("tickers: give at least one ticker".to_string().into());
    }
    if tickers.len() > MAX_COMPANIES {
        return Err(format!("tickers: at most {MAX_COMPANIES}").into());
    }
    let mut rows = Vec::new();
    for t in &tickers {
        match get(state, &format!("/api/fundamentals/companies/{t}")).await? {
            None => {
                let mut row = json!({
                    "ticker": t, "name": null, "sector": null, "currency": null, "market_cap": null, "pe": null, "ps": null, "pb": null,
                    "net_margin": null, "roe": null, "revenue_growth": null, "debt_equity": null, "fix": add_fix(t),
                });
                texts::put(&mut row, "note", vec![said("note", "not_in_fundamentals", &[("ticker", arg_text(t.clone()))])]);
                rows.push(row);
            }
            Some(c) => {
                let c = &c["company"];
                let m = &c["metrics"];
                let r = ratios(m);
                let growth = history(state, t).await.ok().and_then(|h| h.last().map(|l| l["revenue_growth"].clone())).unwrap_or(Value::Null);
                rows.push(json!({
                    "ticker": t,
                    "name": c["name"],
                    "sector": c["sector"],
                    "currency": c["currency"],
                    "market_cap": m.get("market_cap").cloned().unwrap_or(Value::Null),
                    "pe": r["pe"], "ps": r["ps"], "pb": r["pb"],
                    "net_margin": r["net_margin"], "roe": r["roe"],
                    "revenue_growth": growth,
                    "debt_equity": r["debt_equity"],
                    "note": Value::Null,
                }));
            }
        }
    }
    let found = rows.iter().filter(|r| r["note"].is_null()).count();
    if found == 0 {
        let mut fix = add_fix(&tickers[0]);
        fix["tickers"] = json!(tickers);
        return Err(RunError {
            message: format!(
                "None of {} is stored in Fundamentals: add them there from the company search, then run again.",
                tickers.join(", ")
            ),
            fix: Some(fix),
        });
    }
    let pick = |k: &str| rows.iter().filter_map(|r| r[k].as_f64()).collect::<Vec<f64>>();
    Ok(json!({
        "summary": {
            "companies": tickers.len(),
            "found": found,
            "median_pe": opt(math::median(&pick("pe"))),
            "median_net_margin": opt(math::median(&pick("net_margin"))),
        },
        "rows": rows,
    }))
}

/// The decimals a series is published with: the most any of its values carries, up to 6, so
/// every figure of the reading is written alike (2.90 beside 3.16).
fn decimals(values: &[f64]) -> usize {
    values
        .iter()
        .filter(|v| v.is_finite())
        .map(|v| {
            let s = v.to_string();
            if s.contains('e') { 6 } else { s.split_once('.').map_or(0, |(_, d)| d.len()) }
        })
        .max()
        .unwrap_or(0)
        .min(6)
}

/// A day of the observations route's `[epoch ms, value]` pairs.
fn day(ms: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp(ms.div_euclid(1000)).map(|t| t.date().to_string()).unwrap_or_default()
}

pub async fn macro_series(state: &AppState, body: &Value) -> Result<Value, String> {
    let id = body["series"].as_str().unwrap_or("").trim().to_string();
    let not_found = || format!("unknown series {id}: add it in Fundamentals first, then pick it from the stored series");
    let s = get(state, &format!("/api/fundamentals/series/{id}")).await?.ok_or_else(not_found)?;
    let s = &s["series"];
    // The route takes days, `to` exclusive: the window's last day is included by asking for
    // the day after it.
    let mut q = Vec::new();
    if let Some(f) = body["from"].as_str() {
        q.push(format!("from={}", &f[..10.min(f.len())]));
    }
    if let Some(u) = body["until"].as_str() {
        let d = time::Date::parse(&u[..10.min(u.len())], time::macros::format_description!("[year]-[month]-[day]"))
            .map_err(|_| "until is not a date".to_string())?;
        q.push(format!("to={}", d.next_day().unwrap_or(d)));
    }
    let qs = if q.is_empty() { String::new() } else { format!("?{}", q.join("&")) };
    let o = get(state, &format!("/api/fundamentals/series/{id}/observations{qs}")).await?.ok_or_else(not_found)?;
    let points: Vec<(String, f64)> = o["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some((day(p.get(0)?.as_i64()?), p.get(1)?.as_f64()?)))
        .collect();
    if points.is_empty() {
        return Err(format!("the series {} has no observation in this window: refresh it in Fundamentals or widen the dates", s["code"].as_str().unwrap_or(&id)));
    }
    let n = points.len();
    let (lp, lv) = points[n - 1].clone();
    let prev = (n >= 2).then(|| points[n - 2].clone());
    // A year earlier: the last observation dated no later than a year before the latest.
    let year_ago = lp.get(..4).and_then(|y| y.parse::<i32>().ok()).and_then(|y| {
        let target = format!("{}{}", y - 1, &lp[4..]);
        points.iter().rev().find(|(p, _)| p.as_str() <= target.as_str()).cloned()
    });
    let change = prev.as_ref().map(|(_, v)| lv - v);
    let change_pct = prev.as_ref().and_then(|(_, v)| (*v != 0.0).then(|| lv / v - 1.0));
    let year_change_pct = year_ago.as_ref().and_then(|(_, v)| (*v != 0.0).then(|| lv / v - 1.0));
    let values: Vec<f64> = points.iter().map(|p| p.1).collect();
    let recent: Vec<Value> = points
        .iter()
        .enumerate()
        .rev()
        .take(RECENT)
        .map(|(i, (p, v))| json!({ "period": p, "value": num(*v), "change": if i > 0 { num(v - points[i - 1].1) } else { Value::Null } }))
        .collect();
    Ok(json!({
        "series": { "id": s["id"], "code": s["code"], "title": s["title"], "provider": s["provider"], "unit": s["unit"], "freq": s["freq"] },
        "name": if s["title"].as_str().is_some_and(|t| !t.trim().is_empty()) { s["title"].clone() } else { s["code"].clone() },
        "unit": s["unit"],
        "latest": { "period": lp, "value": num(lv) },
        "previous": prev.map(|(p, v)| json!({ "period": p, "value": num(v) })),
        "change": opt(change),
        "change_pct": opt(change_pct),
        "year_change_pct": opt(year_change_pct),
        "min": opt(values.iter().copied().reduce(f64::min)),
        "max": opt(values.iter().copied().reduce(f64::max)),
        "count": n,
        "decimals": decimals(&values),
        "observations": super::thin(&points, SERIES_POINTS).into_iter().map(|(p, v)| json!({ "period": p, "value": num(v) })).collect::<Vec<_>>(),
        "recent": recent,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percents_become_fractions_and_tickers_are_kept_as_given() {
        let r = ratios(&json!({ "pe": 20.0, "net_margin": 25.0, "roe": null }));
        assert_eq!(r["pe"], 20.0);
        assert_eq!(r["net_margin"], 0.25);
        assert_eq!(r["roe"], Value::Null);
        assert_eq!(clean_ticker(" aapl "), "AAPL");
        assert_eq!(day(1_704_067_200_000), "2024-01-01");
        assert!(not_stored("ZZZ").contains("add it there"));
        assert_eq!(decimals(&[2.9, 3.16, 4.0]), 2);
        assert_eq!(decimals(&[1.0, 2.0]), 0);
        assert_eq!(decimals(&[0.1234567]), 6);
        assert_eq!(add_fix("ZZZ")["kind"], "fundamentals_add");
        assert_eq!(add_fix("ZZZ")["ticker"], "ZZZ");
    }
}
