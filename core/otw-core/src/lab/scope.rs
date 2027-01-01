//! A study's run scope: what every run of the study is narrowed to. A window inside the
//! universe's, and the clock rules of the Backtest filters (weekdays, intraday sessions,
//! only or never these dates), stored on the study as
//! `{ from, until, filters: { tz_offset_min, timezone, weekdays, sessions, include_dates,
//! exclude_dates } }`.
//!
//! - The window narrows the `from` / `until` of an action that has them: the later start,
//!   the earlier end. A bound neither the scope nor the action sets is the universe's
//!   ([`Scope::or_window`]).
//! - A backtest takes the rules as its engine filters: they gate entries, exits keep running
//!   on every bar, no bar is dropped (the Backtest module's own meaning).
//! - Every other action reads only the bars the rules allow ([`trim`]): the statistics are
//!   those of the kept bars.
//!
//! A session cannot apply to a bar of one day or more (it is stamped at midnight), so
//! sessions are left out for those timeframes; the other rules still apply.

use std::future::Future;
use std::sync::Arc;

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use otw_store::histdata as hd;

use super::actions::{self, Action, Kind};
use crate::backtest::Filters;

tokio::task_local! {
    /// The scope of the run this task executes. Bars read for it are trimmed by [`trim`].
    static ACTIVE: Option<Arc<Scope>>;
}

#[derive(Debug, Clone, Default)]
pub struct Scope {
    pub from: Option<OffsetDateTime>,
    pub until: Option<OffsetDateTime>,
    /// The clock rules, `None` when none is set.
    pub filters: Option<Filters>,
    /// The rules as stored, for the Backtest settings and the result's record.
    raw: Value,
}

const FILTER_KEYS: [&str; 6] = ["tz_offset_min", "timezone", "weekdays", "sessions", "include_dates", "exclude_dates"];

fn instant(key: &str, v: &Value) -> Result<Option<OffsetDateTime>, String> {
    let Some(s) = v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) else { return Ok(None) };
    let norm = actions::normalize_date(key, s).ok_or_else(|| format!("run_scope.{key} is a day (YYYY-MM-DD) or an RFC 3339 instant"))?;
    OffsetDateTime::parse(&norm, &Rfc3339).map(Some).map_err(|_| format!("run_scope.{key} is not a date"))
}

/// Read a scope, refusing what cannot apply. `Err` names the field.
pub fn parse(v: &Value) -> Result<Scope, String> {
    if v.is_null() {
        return Ok(Scope::default());
    }
    if !v.is_object() {
        return Err("run_scope is an object: { from, until, filters }".into());
    }
    let (from, until) = (instant("from", v)?, instant("until", v)?);
    if let (Some(a), Some(b)) = (from, until) {
        if a >= b {
            return Err("run_scope.from must be before run_scope.until".into());
        }
    }
    let mut raw = serde_json::Map::new();
    if let Some(f) = v.get("filters").filter(|f| !f.is_null()) {
        let o = f.as_object().ok_or("run_scope.filters is an object (the Backtest filters)")?;
        for k in FILTER_KEYS {
            if let Some(x) = o.get(k) {
                raw.insert(k.to_string(), x.clone());
            }
        }
    }
    let raw = Value::Object(raw);
    let filters: Filters = serde_json::from_value(raw.clone()).map_err(|e| format!("run_scope.filters: {e}"))?;
    if let Some(e) = filters.validate() {
        return Err(format!("run_scope.{e}"));
    }
    Ok(Scope { from, until, filters: filters.is_active().then_some(filters), raw })
}

/// The scope as the study stores it: the bounds as typed, the rules it knows. `Err` as [`parse`].
pub fn clean(v: &Value) -> Result<Value, String> {
    let s = parse(v)?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::trim).unwrap_or("").to_string();
    Ok(json!({ "from": text("from"), "until": text("until"), "filters": s.raw }))
}

/// Whether bars of this timeframe can carry a session (they are shorter than a day).
fn intraday(timeframe: &str) -> bool {
    crate::timeframe::Timeframe::parse(timeframe).ok().and_then(|t| t.secs()).is_some_and(|s| s < 86_400)
}

impl Scope {
    pub fn is_empty(&self) -> bool {
        self.from.is_none() && self.until.is_none() && self.filters.is_none()
    }

    /// The scope with the universe's `window` for each bound nobody set: neither the scope nor
    /// the action's own dates. A default that would empty the window is left out.
    pub fn or_window(mut self, action: &Action, body: &Value, window: (Option<OffsetDateTime>, Option<OffsetDateTime>)) -> Self {
        let takes = |key: &str| action.params.iter().any(|p| p.key == key && matches!(p.kind, Kind::Date));
        let typed = |key: &str| body.get(key).and_then(Value::as_str).and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok());
        let (from, until) = (typed("from").or(self.from), typed("until").or(self.until));
        if from.is_none() && takes("from") {
            self.from = window.0.filter(|w| until.is_none_or(|u| *w < u));
        }
        if until.is_none() && takes("until") {
            self.until = window.1.filter(|w| from.is_none_or(|f| f < *w));
        }
        self
    }

    /// Narrow the window of a built body, for an action that has one.
    pub fn narrow(&self, action: &Action, body: &mut Value) {
        let has = |key: &str| action.params.iter().any(|p| p.key == key && matches!(p.kind, Kind::Date));
        let read = |body: &Value, key: &str| body.get(key).and_then(Value::as_str).and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok());
        if let (true, Some(from)) = (has("from"), self.from) {
            let at = read(body, "from").map_or(from, |b| b.max(from));
            body["from"] = json!(at.format(&Rfc3339).unwrap_or_default());
        }
        if let (true, Some(until)) = (has("until"), self.until) {
            let at = read(body, "until").map_or(until, |b| b.min(until));
            body["until"] = json!(at.format(&Rfc3339).unwrap_or_default());
        }
    }

    /// The rules that apply to bars of `timeframe`, parsed and as stored. `None` when none does.
    pub fn rules_for(&self, timeframe: &str) -> Option<(Filters, Value)> {
        let mut f = self.filters.clone()?;
        let mut raw = self.raw.clone();
        if !intraday(timeframe) {
            f.sessions.clear();
            raw["sessions"] = json!([]);
        }
        f.is_active().then_some((f, raw))
    }

    /// What the result records of the scope it ran under.
    pub fn record(&self, gates_entries: bool) -> Value {
        let at = |t: Option<OffsetDateTime>| t.and_then(|t| t.format(&Rfc3339).ok());
        json!({
            "from": at(self.from),
            "until": at(self.until),
            "filters": if self.filters.is_some() { self.raw.clone() } else { Value::Null },
            "applies_to": if gates_entries { "entries" } else { "bars" },
        })
    }
}

/// Run `f` as a run under `scope`: the bars it reads are trimmed.
pub async fn within<F: Future>(scope: Option<Arc<Scope>>, f: F) -> F::Output {
    ACTIVE.scope(scope, f).await
}

/// The scope of the run this task executes, if it has one.
pub fn current() -> Option<Arc<Scope>> {
    ACTIVE.try_with(|s| s.clone()).ok().flatten()
}

/// Keep only the bars the running scope's rules allow. Outside a Lab run, or without rules,
/// nothing changes.
pub fn trim(bars: &mut Vec<hd::Bar>, timeframe: &str) {
    let Some((f, _)) = current().and_then(|s| s.rules_for(timeframe)) else { return };
    bars.retain(|b| b.ts.format(&Rfc3339).map(|t| f.allows(&t)).unwrap_or(true));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope() -> Scope {
        parse(&json!({
            "from": "2024-01-01", "until": "2024-06-30",
            "filters": { "weekdays": [1, 2, 3, 4, 5], "sessions": [{ "from": "09:30", "to": "16:00" }], "exclude_dates": [{ "from": "2024-03-01", "to": null }] }
        }))
        .unwrap()
    }

    #[test]
    fn a_scope_is_checked_and_narrows_the_window() {
        assert!(parse(&json!({})).unwrap().is_empty());
        assert!(parse(&json!({ "from": "2024-02-01", "until": "2024-01-01" })).unwrap_err().contains("before"));
        assert!(parse(&json!({ "filters": { "weekdays": [9] } })).unwrap_err().contains("run_scope.filters"));
        let s = scope();
        let single = actions::find("single").unwrap();
        // No bound typed: the scope's. A wider one: the scope's. A narrower one: kept.
        let mut body = json!({});
        s.narrow(single, &mut body);
        assert_eq!(body["from"], "2024-01-01T00:00:00Z");
        assert_eq!(body["until"], "2024-06-30T23:59:59Z");
        let mut body = json!({ "from": "2023-01-01T00:00:00Z", "until": "2024-03-31T23:59:59Z" });
        s.narrow(single, &mut body);
        assert_eq!(body["from"], "2024-01-01T00:00:00Z");
        assert_eq!(body["until"], "2024-03-31T23:59:59Z");
    }

    #[test]
    fn a_bound_nobody_set_is_the_universes() {
        let at = |s: &str| OffsetDateTime::parse(s, &Rfc3339).ok();
        let window = (at("2020-01-01T00:00:00Z"), at("2024-12-31T23:59:59Z"));
        let single = actions::find("single").unwrap();
        let run = |scope: Value, mut body: Value| {
            let s = parse(&scope).unwrap().or_window(single, &body, window);
            s.narrow(single, &mut body);
            (body["from"].as_str().unwrap_or("").to_string(), body["until"].as_str().unwrap_or("").to_string())
        };
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(run(json!({}), json!({})), pair("2020-01-01T00:00:00Z", "2024-12-31T23:59:59Z"));
        // One bound set in the scope: the other is the universe's.
        assert_eq!(run(json!({ "from": "2022-01-01" }), json!({})), pair("2022-01-01T00:00:00Z", "2024-12-31T23:59:59Z"));
        // The action's own dates win over the default, even wider.
        assert_eq!(run(json!({}), json!({ "from": "2015-01-01T00:00:00Z" })), pair("2015-01-01T00:00:00Z", "2024-12-31T23:59:59Z"));
        // A default past the date typed is left out.
        assert_eq!(run(json!({}), json!({ "until": "2018-01-01T00:00:00Z" })), pair("", "2018-01-01T00:00:00Z"));
    }

    #[test]
    fn sessions_are_left_out_of_daily_bars() {
        let s = scope();
        let (hourly, _) = s.rules_for("1h").unwrap();
        assert!(hourly.allows("2024-02-05T10:00:00Z"));
        assert!(!hourly.allows("2024-02-05T20:00:00Z"), "outside the session");
        assert!(!hourly.allows("2024-03-01T10:00:00Z"), "an excluded date");
        let (daily, raw) = s.rules_for("1d").unwrap();
        assert_eq!(raw["sessions"], json!([]));
        assert!(daily.allows("2024-02-05T00:00:00Z"));
        assert!(!daily.allows("2024-02-03T00:00:00Z"), "a Saturday");
        // Sessions only: nothing applies to a daily bar.
        let only = parse(&json!({ "filters": { "sessions": [{ "from": "09:30", "to": "16:00" }] } })).unwrap();
        assert!(only.rules_for("1d").is_none());
    }
}
