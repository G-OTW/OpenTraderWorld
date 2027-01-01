//! The Lab research envelope: the built-in `mcp_tokens` row a study's agent works under by
//! default, so it can read the app and create research objects without the user handing it
//! one of their own (broad) tokens.
//!
//! The row has no secret: its `token_hash` is not a digest any bearer can produce
//! (`otw_store::mcp::create_internal_token`), so it can never authenticate on `/api/mcp`. It
//! is listed in Settings like any token, and the user may change its levels there; the Lab
//! never resets them. Deleted, it is made again with the defaults on next need.

use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::{ApiError, AppState};

/// The row's name, as Settings lists it.
pub const NAME: &str = "Lab research";
/// Setting holding the row's id.
const KEY: &str = "lab_envelope_token_id";

/// Catalog keys on the trading side: never granted, at any level.
pub const TRADING: &[&str] = &["robots"];
/// Keys granted read and write; every other non-trading key is read only. No key gets the
/// delete level: what a study created is deleted by the Lab's own cleanup, which the user
/// triggers.
pub const WRITE: &[&str] = &["lab", "editor", "scanner", "backtest", "histviz", "quant", "fundamentals", "histdata"];

/// The levels a fresh envelope gets, by catalog key.
pub fn default_permissions() -> Value {
    let mut m = Map::new();
    for (key, _) in crate::mcp::catalog::MODULES {
        if TRADING.contains(key) {
            continue;
        }
        let level = if WRITE.contains(key) { "rw" } else { "r" };
        m.insert((*key).to_string(), json!(level));
    }
    Value::Object(m)
}

/// The envelope's id, the row made when it is missing.
pub async fn token_id(state: &AppState) -> Result<Uuid, ApiError> {
    let pool = &state.pool;
    if let Some(id) = otw_store::settings::get(pool, KEY).await?.and_then(|s| s.parse::<Uuid>().ok()) {
        if otw_store::mcp::get_token(pool, id).await?.is_some() {
            return Ok(id);
        }
    }
    let row = otw_store::mcp::create_internal_token(pool, NAME, &default_permissions()).await?;
    otw_store::settings::set(pool, KEY, &row.id.to_string()).await?;
    Ok(row.id)
}

/// The envelope's id when it exists now, without making it.
pub async fn existing(state: &AppState) -> Result<Option<Uuid>, ApiError> {
    let pool = &state.pool;
    match otw_store::settings::get(pool, KEY).await?.and_then(|s| s.parse::<Uuid>().ok()) {
        Some(id) if otw_store::mcp::get_token(pool, id).await?.is_some() => Ok(Some(id)),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_read_everything_but_trading_and_write_the_research_modules() {
        let p = default_permissions();
        for t in TRADING {
            assert!(p.get(*t).is_none(), "{t} must get no level");
        }
        for w in WRITE {
            assert_eq!(p[*w], "rw", "{w}");
            assert!(crate::mcp::catalog::MODULES.iter().any(|(k, _)| k == w), "{w} is a catalog key");
        }
        assert_eq!(p["journal"], "r");
        assert!(p.as_object().unwrap().values().all(|v| v == "r" || v == "rw"), "no delete level anywhere");
        assert_eq!(p.as_object().unwrap().len(), crate::mcp::catalog::MODULES.len() - TRADING.len());
    }
}
