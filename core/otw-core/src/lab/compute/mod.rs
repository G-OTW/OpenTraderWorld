//! The Lab actions that are not one Quant endpoint: a profile and a similarity ranking
//! composed from the quant functions, a signal scan through the Scanner's signal engine, a
//! backtest per asset through the Backtest run route, and readings of what Fundamentals
//! stores. New math lives only in [`math`] (trend state, standardised features, distance),
//! as pure functions.
//!
//! Every action answers a JSON object whose paths the action's view (`crate::lab::view`)
//! names. An unresolvable dataset, strategy, signal, series or ticker is an error that names
//! the fix; nothing is guessed.

pub mod backtest;
pub mod fundamentals;
pub mod hold;
pub mod math;
pub mod profile;
pub mod signals;

use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

use otw_store::histdata as hd;

use crate::AppState;

/// Most bars one dataset is read with (the quant module's cap).
pub const MAX_BARS: i64 = 200_000;

/// Who runs a Lab action, for what it creates in other modules.
#[derive(Clone)]
pub struct RunCx {
    pub study_id: Uuid,
    pub code: String,
    pub run_id: Uuid,
    /// `user`, `agent` or `subagent`.
    pub actor: &'static str,
}

/// Why a Lab computation failed: the sentence, and the machine-readable fix when one call of
/// another module would remove the cause (`fundamentals_add`).
#[derive(Debug, Clone)]
pub struct RunError {
    pub message: String,
    pub fix: Option<Value>,
}

impl From<String> for RunError {
    fn from(message: String) -> Self {
        RunError { message, fix: None }
    }
}

impl From<&str> for RunError {
    fn from(message: &str) -> Self {
        RunError { message: message.to_string(), fix: None }
    }
}

/// Run a Lab-computed action over its built body.
pub async fn run(state: &AppState, cx: &RunCx, action_id: &str, body: &Value) -> Result<Value, RunError> {
    match action_id {
        "profile" => profile::profile(state, body).await.map_err(RunError::from),
        "similar" => profile::similar(state, cx, body).await.map_err(RunError::from),
        "signal_scan" => signals::scan(state, cx, body).await.map_err(RunError::from),
        "backtest" => backtest::run(state, cx, body).await.map_err(RunError::from),
        "fundamentals_company" => fundamentals::company(state, body).await,
        "fundamentals_macro" => fundamentals::macro_series(state, body).await.map_err(RunError::from),
        "fundamentals_compare" => fundamentals::compare(state, body).await,
        other => Err(format!("the action {other} is not computed by the Lab").into()),
    }
}

/// What a run checks before it is recorded, beyond its parameters' shapes: the saved strategy
/// or signal exists and can run. `Err` is the 400 the route answers, naming the field.
pub async fn precheck(state: &AppState, action_id: &str, body: &Value) -> Result<(), String> {
    match action_id {
        "backtest" => backtest::precheck(state, body).await,
        "signal_scan" => signals::precheck(state, body).await,
        _ => Ok(()),
    }
}

/// The datasets of a body, as built by `actions::build_body`.
pub fn dataset_ids(body: &Value) -> Vec<Uuid> {
    body["dataset_ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str()?.parse().ok())
        .collect()
}

/// An optional RFC 3339 bound of a body (already normalised by the catalog).
pub fn bound(body: &Value, key: &str) -> Result<Option<OffsetDateTime>, String> {
    match body.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s) => OffsetDateTime::parse(s, &Rfc3339).map(Some).map_err(|_| format!("{key} is not a date")),
    }
}

pub fn rfc3339(t: OffsetDateTime) -> String {
    t.format(&Rfc3339).unwrap_or_default()
}

/// A dataset and its bars over the window, ascending, at most `limit` (the newest kept), less
/// the bars the study's clock rules leave out (`crate::lab::scope`).
pub async fn load(
    state: &AppState,
    id: Uuid,
    from: Option<OffsetDateTime>,
    until: Option<OffsetDateTime>,
    limit: i64,
) -> Result<(hd::Dataset, Vec<hd::Bar>), String> {
    let ds = hd::get_dataset(&state.pool, id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("unknown dataset {id}: pick one from the Hist Data catalog"))?;
    let mut bars = hd::read_bars(&state.pool, id, from, until, limit).await.map_err(|e| e.to_string())?;
    crate::lab::scope::trim(&mut bars, &ds.timeframe);
    Ok((ds, bars))
}

/// [`load`] on the prices the Backtest engine trades by default: adjusted for splits and
/// dividends where the dataset stores an adjusted series (`backtest_api::adjust_bars`, the
/// engine's own step), raw otherwise. `true` when any bar carried an adjustment.
pub async fn load_adjusted(
    state: &AppState,
    id: Uuid,
    from: Option<OffsetDateTime>,
    until: Option<OffsetDateTime>,
    limit: i64,
) -> Result<(hd::Dataset, Vec<hd::Bar>, bool), String> {
    let ds = hd::get_dataset(&state.pool, id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("unknown dataset {id}: pick one from the Hist Data catalog"))?;
    let mut bars = hd::read_bars_adj(&state.pool, id, from, until, limit).await.map_err(|e| e.to_string())?;
    let adjusted = crate::backtest_api::adjust_bars(&mut bars);
    Ok((ds, bars, adjusted))
}

/// Every `step`-th element so at most `max` remain, the last one always kept.
pub fn thin<T: Clone>(xs: &[T], max: usize) -> Vec<T> {
    if xs.len() <= max || max < 2 {
        return xs.to_vec();
    }
    let step = xs.len().div_ceil(max - 1);
    let mut out: Vec<T> = xs.iter().step_by(step).cloned().collect();
    if (xs.len() - 1) % step != 0 {
        out.push(xs[xs.len() - 1].clone());
    }
    out
}

/// A finite number as JSON, `null` otherwise (a NaN would not serialise).
pub fn num(x: f64) -> Value {
    if x.is_finite() { serde_json::json!(x) } else { Value::Null }
}

pub fn opt(x: Option<f64>) -> Value {
    x.map(num).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinning_keeps_the_ends() {
        let xs: Vec<i32> = (0..10).collect();
        assert_eq!(thin(&xs, 20), xs);
        let t = thin(&xs, 4);
        assert_eq!(t.first(), Some(&0));
        assert_eq!(t.last(), Some(&9));
        assert!(t.len() <= 5);
        assert_eq!(num(f64::NAN), Value::Null);
    }
}
