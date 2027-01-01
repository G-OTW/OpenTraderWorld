//! What a run's references name: a strategy, a signal, a universe or a series given by its
//! exact name is resolved to its id before the run (an unknown or ambiguous name is an error
//! listing the candidates, nothing is guessed), and on read every id is shown by its name
//! (`display`), so a run header or a report never prints a UUID.

use std::collections::HashMap;

use serde_json::{json, Map, Value};
use uuid::Uuid;

use super::actions::{self, Action, Form, Init, Kind, Param, RefKind, Unit};
use super::texts;
use crate::AppState;

/// Candidates listed in an error at most.
const LIST_MAX: usize = 15;

/// Every object of a kind: `(id, names it answers to)`. A series answers to its title and its
/// code.
async fn candidates(state: &AppState, kind: RefKind) -> Result<Vec<(Uuid, Vec<String>)>, String> {
    let pool = &state.pool;
    let e = |e: anyhow::Error| e.to_string();
    Ok(match kind {
        RefKind::Strategy => otw_store::backtest::list_strategies(pool).await.map_err(e)?.into_iter().map(|s| (s.id, vec![s.name])).collect(),
        RefKind::Signal => otw_store::scanner::list_signals(pool).await.map_err(e)?.into_iter().map(|s| (s.id, vec![s.name])).collect(),
        RefKind::Universe => otw_store::lab::list_universes(pool).await.map_err(e)?.into_iter().map(|u| (u.id, vec![u.name])).collect(),
        RefKind::Series => {
            otw_store::fundamentals::list_series(pool).await.map_err(e)?.into_iter().map(|s| (s.id, vec![s.title, s.code])).collect()
        }
        RefKind::Ticker => Vec::new(),
    })
}

/// The id a name stands for. `name` is not an id here.
pub async fn id_by_name(state: &AppState, kind: RefKind, field: &str, name: &str) -> Result<Uuid, String> {
    let all = candidates(state, kind).await?;
    let hits: Vec<Uuid> = all.iter().filter(|(_, names)| names.iter().any(|n| n.trim() == name)).map(|(id, _)| *id).collect();
    match hits.as_slice() {
        [one] => Ok(*one),
        [] => {
            let names: Vec<String> = all.iter().take(LIST_MAX).map(|(_, n)| format!("\"{}\"", n[0])).collect();
            let more = if all.len() > LIST_MAX { format!(" and {} more", all.len() - LIST_MAX) } else { String::new() };
            Err(if names.is_empty() {
                format!("{field}: no {} named \"{name}\", and none exists yet", kind.as_str())
            } else {
                format!("{field}: no {} named \"{name}\" (exact name or id). Known: {}{more}", kind.as_str(), names.join(", "))
            })
        }
        many => Err(format!(
            "{field}: {} {}s are named \"{name}\": give the id, one of {}",
            many.len(),
            kind.as_str(),
            many.iter().map(Uuid::to_string).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Resolve, in place, every reference of `params` given by name to its id.
pub async fn resolve_names(state: &AppState, action: &Action, params: &mut Map<String, Value>) -> Result<(), String> {
    for (key, field, kind) in actions::refs(action, params) {
        let slot = match &field {
            None => params.get_mut(&key),
            Some(f) => params.get_mut(&key).and_then(|v| v.get_mut(f.as_str())),
        };
        let Some(v) = slot else { continue };
        let Some(s) = v.as_str().map(str::trim).map(str::to_string) else { continue };
        if s.parse::<Uuid>().is_ok() {
            continue;
        }
        let name = match &field {
            None => key.clone(),
            Some(f) => format!("{key}.{f}"),
        };
        *v = json!(id_by_name(state, kind, &name, &s).await?);
    }
    Ok(())
}

/// Names of what runs refer to, read once per id.
#[derive(Default)]
pub struct Resolver {
    names: HashMap<(&'static str, Uuid), Option<String>>,
    datasets: HashMap<Uuid, otw_store::lab::DatasetRef>,
}

impl Resolver {
    /// The name of a referenced object now; `None` when it is gone.
    pub async fn name(&mut self, state: &AppState, kind: RefKind, id: Uuid) -> Option<String> {
        let key = (kind.as_str(), id);
        if let Some(n) = self.names.get(&key) {
            return n.clone();
        }
        let pool = &state.pool;
        let found = match kind {
            RefKind::Strategy => otw_store::backtest::get_strategy(pool, id).await.ok().flatten().map(|s| s.name),
            RefKind::Signal => otw_store::scanner::get_signal(pool, id).await.ok().flatten().map(|s| s.name),
            RefKind::Universe => otw_store::lab::get_universe(pool, id).await.ok().flatten().map(|u| u.name),
            RefKind::Series => otw_store::fundamentals::get_series(pool, id)
                .await
                .ok()
                .flatten()
                .map(|s| if s.title.trim().is_empty() { s.code } else { format!("{} ({})", s.title, s.code) }),
            RefKind::Ticker => None,
        };
        self.names.insert(key, found.clone());
        found
    }

    /// Load the datasets of these ids not read yet.
    pub async fn load_datasets(&mut self, state: &AppState, ids: &[Uuid]) {
        let missing: Vec<Uuid> = ids.iter().copied().filter(|id| !self.datasets.contains_key(id)).collect();
        if missing.is_empty() {
            return;
        }
        if let Ok(found) = otw_store::lab::datasets_by_ids(&state.pool, &missing).await {
            for d in found {
                self.datasets.insert(d.id, d);
            }
        }
    }

    /// `TICKER timeframe (provider)`, or `missing dataset <id>`.
    pub fn dataset_label(&self, id: &Uuid) -> String {
        match self.datasets.get(id) {
            Some(d) => format!("{} {} ({})", d.ticker, d.timeframe, d.provider),
            None => format!("missing dataset {id}"),
        }
    }

    /// Whether the run's bars are intraday: any of its datasets below a day. `None` without a
    /// dataset (a calculator, fundamentals).
    pub fn intraday(&self, ids: &[Uuid]) -> Option<bool> {
        let tfs: Vec<&str> = ids.iter().filter_map(|id| self.datasets.get(id)).map(|d| d.timeframe.as_str()).collect();
        if tfs.is_empty() {
            return None;
        }
        Some(tfs.iter().any(|tf| crate::timeframe::Timeframe::parse(tf).map(|t| t.is_intraday()).unwrap_or(false)))
    }
}

/// A number as typed, without a trailing `.0`.
fn plain(v: &Value) -> String {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(x) if x.fract() == 0.0 && x.abs() < 1e15 => format!("{}", x as i64),
            _ => n.to_string(),
        },
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// A value as a person reads it, in English: enum labels, names for references, the unit.
async fn value_label(state: &AppState, r: &mut Resolver, p: &Param, v: &Value) -> String {
    let with_unit = |s: String| match p.unit {
        Some(Unit::Percent | Unit::PercentAsFraction) => format!("{s} %"),
        Some(Unit::Bars) => texts::singular_counts(&format!("{s} bars")),
        Some(Unit::Periods) => texts::singular_counts(&format!("{s} periods")),
        None => s,
    };
    match p.kind {
        Kind::Enum => {
            let s = v.as_str().unwrap_or("");
            let (_, label) = texts::option(p.choice, s);
            if label.is_empty() { s.to_string() } else { label.to_string() }
        }
        Kind::Ref(kind) if kind.is_id() => match v.as_str().and_then(|s| s.trim().parse::<Uuid>().ok()) {
            Some(id) => r.name(state, kind, id).await.unwrap_or_else(|| format!("a deleted {}", kind.as_str())),
            None => plain(v),
        },
        Kind::Bool => if v.as_bool() == Some(true) { "yes".into() } else { "no".into() },
        Kind::IntList(..) => with_unit(v.as_array().map(|a| a.iter().map(plain).collect::<Vec<_>>().join(", ")).unwrap_or_else(|| plain(v))),
        Kind::List => v.as_array().map(|a| a.iter().map(plain).collect::<Vec<_>>().join(", ")).unwrap_or_else(|| plain(v)),
        Kind::Object => "settings object".into(),
        Kind::Date => plain(v),
        Kind::Form(f) => Box::pin(form_label(state, r, f, v)).await,
        _ => with_unit(plain(v)),
    }
}

/// A form value in one line: its variant, then each field read under it.
async fn form_label(state: &AppState, r: &mut Resolver, f: &Form, v: &Value) -> String {
    let Some(obj) = v.as_object() else { return plain(v) };
    let Some(var) = obj.get(f.discriminator).and_then(Value::as_str).and_then(|id| f.variant(id)) else { return plain(v) };
    let (_, vlabel) = texts::variant(f.key, var.id);
    let mut parts = Vec::new();
    for x in var.fields {
        if let Some(w) = x.when {
            let cur = obj.get(w.key).and_then(Value::as_str).map(str::to_string).or_else(|| match var.fields.iter().find(|q| q.key == w.key).map(|q| q.default) {
                Some(Init::Text(t)) => Some(t.to_string()),
                _ => None,
            });
            if !cur.is_some_and(|c| w.any.contains(&c.as_str())) {
                continue;
            }
        }
        let val = match obj.get(x.key).filter(|v| !v.is_null() && v.as_str() != Some("")) {
            Some(v) => v.clone(),
            None => match actions::default_of(x) {
                Value::Null => continue,
                d => d,
            },
        };
        let (label, _) = texts::param(&actions::field_suffix(f, var, x)).unwrap_or(("", ""));
        parts.push(format!("{}: {}", label, Box::pin(value_label(state, r, x, &val)).await));
    }
    if parts.is_empty() { vlabel.to_string() } else { format!("{vlabel} ({})", parts.join(", ")) }
}

/// A run's `display`: its parameters as read (given or default, enum labels, names, units)
/// and its datasets by name.
pub async fn display(state: &AppState, r: &mut Resolver, action_id: &str, params: &Value, dataset_ids: &[Uuid]) -> Value {
    r.load_datasets(state, dataset_ids).await;
    let datasets: Vec<Value> = dataset_ids.iter().map(|id| json!({ "id": id, "label": r.dataset_label(id) })).collect();
    let Some(action) = actions::find(action_id) else {
        return json!({ "params": [], "datasets": datasets });
    };
    let given = params.as_object().cloned().unwrap_or_default();
    let given = actions::normalize(action, &given).unwrap_or(given);
    let mut out = Vec::new();
    for p in action.params {
        if let Some(w) = p.when {
            let cur = given.get(w.key).and_then(Value::as_str).map(str::to_string).or_else(|| {
                action.params.iter().find(|q| q.key == w.key).and_then(|q| actions::default_of(q).as_str().map(str::to_string))
            });
            if !cur.is_some_and(|c| w.any.contains(&c.as_str())) {
                continue;
            }
        }
        let (value, is_default) = match given.get(p.key).filter(|v| !v.is_null() && v.as_str() != Some("")) {
            Some(v) => (v.clone(), false),
            None => match actions::default_of(p) {
                Value::Null => continue,
                d => (d, true),
            },
        };
        let suffix = texts::suffix(action.id, p.key);
        let (label, _) = texts::param(&suffix).unwrap_or(("", ""));
        let mut item = json!({
            "key": p.key,
            "label_key": format!("lab.params.{suffix}"),
            "label": label,
            "value": value,
            "value_label": value_label(state, r, p, &value).await,
            "default": is_default,
        });
        if let Some(u) = p.unit {
            item["unit"] = json!(u.as_str());
        }
        out.push(item);
    }
    json!({ "params": out, "datasets": datasets })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_as_typed() {
        assert_eq!(plain(&json!(2.0)), "2");
        assert_eq!(plain(&json!(2.5)), "2.5");
        assert_eq!(plain(&json!("x")), "x");
    }
}
