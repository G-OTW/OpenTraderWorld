//! The catalog creation endpoints a Lab run's writes are registered from: for each, the link
//! kind of what it creates, the body field that names it, and where the created id sits in the
//! answer. A write through one of these is named `lab:<code>/<name>` before it is sent and
//! linked to the study as temporary, with the run, once the API answered 2xx.
//!
//! Only endpoints whose answer was read in the handler, and only kinds `crate::lab::links`
//! resolves (so they can be cleaned up). A creation anywhere else is reported, not prefixed.

use serde_json::Value;

/// One creation endpoint.
pub struct Creator {
    pub method: &'static str,
    /// The catalog path, exactly as `mcp::catalog` lists it.
    pub path: &'static str,
    pub module: &'static str,
    pub kind: &'static str,
    /// The body field that names the object.
    pub name_field: &'static str,
    /// The name given when the body names nothing.
    pub fallback_name: &'static str,
    /// JSON pointers into the answer, first non-empty string wins.
    pub id_pointers: &'static [&'static str],
}

pub static CREATORS: &[Creator] = &[
    // `{"document": doc}`; kind `database` in the body makes a database.
    Creator { method: "POST", path: "/api/documents", module: "editor", kind: "document", name_field: "title", fallback_name: "untitled", id_pointers: &["/document/id"] },
    // The bare hive, signal, alert.
    Creator { method: "POST", path: "/api/scanner/hives", module: "scanner", kind: "hive", name_field: "name", fallback_name: "hive", id_pointers: &["/id"] },
    Creator { method: "POST", path: "/api/scanner/signals", module: "scanner", kind: "signal", name_field: "name", fallback_name: "signal", id_pointers: &["/id"] },
    Creator { method: "POST", path: "/api/scanner/alerts", module: "scanner", kind: "alert", name_field: "name", fallback_name: "alert", id_pointers: &["/id"] },
    // `{"id": ...}`.
    Creator { method: "POST", path: "/api/backtest/runs", module: "backtest", kind: "run", name_field: "name", fallback_name: "run", id_pointers: &["/id"] },
    Creator { method: "POST", path: "/api/backtest/indicators", module: "backtest", kind: "indicator", name_field: "name", fallback_name: "indicator", id_pointers: &["/id"] },
    Creator { method: "POST", path: "/api/backtest/strategies", module: "backtest", kind: "strategy", name_field: "name", fallback_name: "strategy", id_pointers: &["/id"] },
    // The bare list.
    Creator { method: "POST", path: "/api/histviz/lists", module: "histviz", kind: "list", name_field: "name", fallback_name: "list", id_pointers: &["/id"] },
];

/// The creator of a catalog entry.
pub fn find(method: &str, path: &str) -> Option<&'static Creator> {
    CREATORS.iter().find(|c| c.method == method && c.path == path)
}

/// A body sent as a JSON string, read as the object it holds.
fn as_object(body: &mut Option<Value>) -> Option<&mut serde_json::Map<String, Value>> {
    if let Some(Value::String(s)) = body {
        if let Ok(v @ Value::Object(_)) = serde_json::from_str::<Value>(s) {
            *body = Some(v);
        }
    }
    match body {
        Some(Value::Object(m)) => Some(m),
        _ => None,
    }
}

impl Creator {
    /// Name the object `lab:<code>/<name>` in the body before it is sent; never twice.
    pub fn prefix(&self, code: &str, body: &mut Option<Value>) {
        let Some(map) = as_object(body) else { return };
        let name = map.get(self.name_field).and_then(Value::as_str).map(str::trim).unwrap_or("");
        let name = if name.is_empty() { self.fallback_name } else { name };
        let prefixed = crate::lab::links::temp_name(code, name);
        map.insert(self.name_field.to_string(), Value::String(prefixed));
    }

    /// The link kind of what the body creates.
    pub fn kind_for(&self, body: Option<&Value>) -> &'static str {
        if self.module == "editor" && body.and_then(|b| b.get("kind")).and_then(Value::as_str) == Some("database") {
            return "database";
        }
        self.kind
    }

    /// The created object's id in the answer.
    pub fn id_in(&self, answer: &Value) -> Option<String> {
        self.id_pointers.iter().find_map(|p| {
            answer.pointer(p).and_then(|v| match v {
                Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
        })
    }

    /// The name the object got (from the body sent).
    pub fn name_in(&self, body: Option<&Value>) -> String {
        body.and_then(|b| b.get(self.name_field)).and_then(Value::as_str).unwrap_or("").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_creator_is_a_catalog_creation_with_a_cleanable_kind() {
        for c in CREATORS {
            let e = crate::mcp::catalog::lookup(c.method, c.path).unwrap_or_else(|| panic!("{} {} not in the catalog", c.method, c.path));
            assert_eq!(e.module, c.module, "{}", c.path);
            assert!(!e.compute, "{} is a compute endpoint", c.path);
            for kind in [c.kind, c.kind_for(Some(&json!({ "kind": "database" })))] {
                let k = crate::lab::links::find(c.module, kind).unwrap_or_else(|| panic!("no resolver for {}/{kind}", c.module));
                assert!(k.can_be_temporary(), "{}/{kind}", c.module);
            }
        }
    }

    #[test]
    fn ids_are_read_from_each_answer_shape() {
        let doc = find("POST", "/api/documents").unwrap();
        assert_eq!(doc.id_in(&json!({ "document": { "id": "d1", "title": "x" } })).as_deref(), Some("d1"));
        assert_eq!(doc.kind_for(Some(&json!({ "kind": "database" }))), "database");
        assert_eq!(doc.kind_for(Some(&json!({ "kind": "page" }))), "document");
        let hive = find("POST", "/api/scanner/hives").unwrap();
        assert_eq!(hive.id_in(&json!({ "id": "h1", "name": "n" })).as_deref(), Some("h1"));
        assert_eq!(hive.id_in(&json!({ "name": "n" })), None);
        assert!(find("POST", "/api/backtest/run").is_none(), "a compute call creates nothing");
        assert!(find("DELETE", "/api/scanner/hives").is_none());
    }

    #[test]
    fn the_prefix_is_applied_once_even_to_a_string_body() {
        let hive = find("POST", "/api/scanner/hives").unwrap();
        let mut body = Some(json!({ "name": "Momentum" }));
        hive.prefix("btc-vol", &mut body);
        assert_eq!(body.as_ref().unwrap()["name"], "lab:btc-vol/Momentum");
        hive.prefix("btc-vol", &mut body);
        assert_eq!(body.as_ref().unwrap()["name"], "lab:btc-vol/Momentum");
        let mut s = Some(json!("{\"color\":\"\"}"));
        hive.prefix("btc-vol", &mut s);
        assert_eq!(s.unwrap()["name"], "lab:btc-vol/hive");
        let mut none: Option<Value> = None;
        hive.prefix("x", &mut none);
        assert!(none.is_none());
    }
}
