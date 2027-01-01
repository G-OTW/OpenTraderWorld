//! A study's agent settings (`lab_studies.agent_settings`): what the user set, checked, and
//! the values a run uses with every default filled in.
//!
//! No provider or model is ever chosen here: an absent one means the Agent module's own
//! resolution (the conversation, then the persona, then the default agent).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

/// Context window a study assumes when it sets none, in tokens.
pub const DEFAULT_CONTEXT_TOKENS: u32 = 200_000;
/// Compaction starts at this share of the context window when the study sets no threshold.
pub const DEFAULT_COMPACT_PERCENT: u32 = 70;
pub const DEFAULT_MAX_TOOL_ROUNDS: u32 = 500;
pub const DEFAULT_IDLE_TIMEOUT_S: u32 = 300;
pub const DEFAULT_OFFLOAD_CHARS: u32 = 8000;
pub const DEFAULT_SUMMARY_MAX_TOKENS: u32 = 4000;
pub const DEFAULT_MAX_PARALLEL_SUBAGENTS: u32 = 3;
pub const DEFAULT_SUBAGENT_MAX_TOOL_ROUNDS: u32 = 60;

/// A provider and model pair; either may be absent (inherit).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModelRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// The settings as the user set them. Every field optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persona_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_token_id: Option<Uuid>,
    /// What the run reaches other modules with: `lab` (the built-in Lab research envelope),
    /// `token` (`mcp_token_id`, a token of the user's) or `none`. Absent: `token` when a token
    /// is set, else `lab`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub envelope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_server_ids: Option<Vec<Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main: Option<ModelRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent: Option<ModelRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compact_at: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_cache: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tool_rounds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout_s: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_parallel_subagents: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent_max_tool_rounds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_mode: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_output_tokens: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_cost_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offload_chars: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_max_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

fn range(key: &str, v: Option<u32>, lo: u32, hi: u32) -> Result<(), String> {
    match v {
        Some(n) if n < lo || n > hi => Err(format!("{key} must be between {lo} and {hi}")),
        _ => Ok(()),
    }
}

impl Settings {
    /// Parse a stored or sent object; an unknown key or a wrong type is an error naming it.
    pub fn parse(v: &Value) -> Result<Self, String> {
        let s: Settings = serde_json::from_value(v.clone()).map_err(|e| format!("agent settings: {e}"))?;
        s.check()?;
        Ok(s)
    }

    /// Ranges and shapes; ids are checked against the database by the API.
    pub fn check(&self) -> Result<(), String> {
        range("context_tokens", self.context_tokens, 4000, 10_000_000)?;
        if let Some(at) = self.compact_at {
            let ctx = self.context_tokens.unwrap_or(DEFAULT_CONTEXT_TOKENS);
            if at < 1000 || at >= ctx {
                return Err(format!("compact_at must be at least 1000 and below context_tokens ({ctx})"));
            }
        }
        range("max_output_tokens", self.max_output_tokens, 256, 1_000_000)?;
        range("max_tool_rounds", self.max_tool_rounds, 10, 10_000)?;
        range("idle_timeout_s", self.idle_timeout_s, 30, 1800)?;
        range("max_parallel_subagents", self.max_parallel_subagents, 0, 16)?;
        range("subagent_max_tool_rounds", self.subagent_max_tool_rounds, 5, 2000)?;
        range("offload_chars", self.offload_chars, 2000, 100_000)?;
        range("summary_max_tokens", self.summary_max_tokens, 256, 64_000)?;
        if let Some(r) = &self.reasoning {
            if !matches!(r.as_str(), "off" | "low" | "medium" | "high") {
                return Err("reasoning must be off, low, medium or high".into());
            }
        }
        match self.envelope.as_deref() {
            None | Some("lab") | Some("none") => {}
            Some("token") if self.mcp_token_id.is_none() => {
                return Err("envelope token needs mcp_token_id: pick one of your tokens".into());
            }
            Some("token") => {}
            Some(_) => return Err("envelope must be lab, token or none".into()),
        }
        if self.limit_output_tokens.is_some_and(|n| n <= 0) {
            return Err("limit_output_tokens must be above 0".into());
        }
        if self.limit_cost_usd.is_some_and(|c| !c.is_finite() || c <= 0.0) {
            return Err("limit_cost_usd must be above 0".into());
        }
        if self.params.as_ref().is_some_and(|p| !p.is_object()) {
            return Err("params must be an object".into());
        }
        for (key, m) in [("main", &self.main), ("subagent", &self.subagent)] {
            if m.as_ref().and_then(|m| m.model.as_deref()).is_some_and(|s| s.trim().is_empty()) {
                return Err(format!("{key}.model is empty: leave it out to inherit"));
            }
        }
        Ok(())
    }

    /// The model of a sub-agent: `subagent` over `main`, field by field. A provider named for
    /// sub-agents comes with its own model (or that provider's default), never the main one's.
    pub fn subagent_model(&self) -> ModelRef {
        let main = self.main.clone().unwrap_or_default();
        let sub = self.subagent.clone().unwrap_or_default();
        match sub.provider_id {
            Some(p) => ModelRef { provider_id: Some(p), model: sub.model },
            None => ModelRef { provider_id: main.provider_id, model: sub.model.or(main.model) },
        }
    }

    /// The envelope in force: as set, else `token` when a token is set, else `lab`.
    pub fn envelope(&self) -> &str {
        match self.envelope.as_deref() {
            Some(e) => e,
            None if self.mcp_token_id.is_some() => "token",
            None => "lab",
        }
    }

    pub fn max_parallel_subagents(&self) -> usize {
        self.max_parallel_subagents.unwrap_or(DEFAULT_MAX_PARALLEL_SUBAGENTS) as usize
    }

    pub fn subagent_max_tool_rounds(&self) -> usize {
        self.subagent_max_tool_rounds.unwrap_or(DEFAULT_SUBAGENT_MAX_TOOL_ROUNDS) as usize
    }

    pub fn context_tokens(&self) -> u32 {
        self.context_tokens.unwrap_or(DEFAULT_CONTEXT_TOKENS)
    }

    /// The prompt size at which a run compacts, in tokens.
    pub fn compact_at(&self) -> u32 {
        self.compact_at.unwrap_or(self.context_tokens() / 100 * DEFAULT_COMPACT_PERCENT)
    }

    pub fn max_tool_rounds(&self) -> usize {
        self.max_tool_rounds.unwrap_or(DEFAULT_MAX_TOOL_ROUNDS) as usize
    }

    pub fn idle_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.idle_timeout_s.unwrap_or(DEFAULT_IDLE_TIMEOUT_S) as u64)
    }

    pub fn offload_chars(&self) -> usize {
        self.offload_chars.unwrap_or(DEFAULT_OFFLOAD_CHARS) as usize
    }

    pub fn auto_mode(&self) -> bool {
        self.auto_mode.unwrap_or(false)
    }

    pub fn memory(&self) -> bool {
        self.memory.unwrap_or(true)
    }

    /// The run's params on top of the persona's: the internal keys the settings drive, then
    /// the study's raw `params` (same rule as everywhere: `null` removes a key from the wire).
    pub fn apply_params(&self, base: &Value) -> Value {
        let mut p = base.as_object().cloned().unwrap_or_default();
        if let Some(m) = self.summary_model.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
            p.insert("summary_model".into(), json!(m));
        }
        p.insert(
            "summary_max_tokens".into(),
            json!(self.summary_max_tokens.unwrap_or(DEFAULT_SUMMARY_MAX_TOKENS)),
        );
        if let Some(n) = self.max_output_tokens {
            p.insert("max_tokens".into(), json!(n));
        }
        if let Some(r) = &self.reasoning {
            p.insert("reasoning".into(), json!(r));
        }
        if let Some(c) = self.prompt_cache {
            p.insert("prompt_cache".into(), json!(c));
        }
        // A long tool loop with reasoning on needs the signed thinking block sent back on the
        // wire that checks it; the other wire ignores the key.
        p.insert("replay_thinking".into(), json!(true));
        // Kept as given, nulls included: the adapter reads a null as "remove this key from
        // the wire body", exactly as for a persona's params.
        if let Some(Value::Object(extra)) = &self.params {
            for (k, v) in extra {
                p.insert(k.clone(), v.clone());
            }
        }
        Value::Object(p)
    }

    /// Every numeric and switch setting with its default filled in.
    pub fn effective(&self) -> Value {
        json!({
            "context_tokens": self.context_tokens(),
            "compact_at": self.compact_at(),
            "max_output_tokens": self.max_output_tokens,
            "reasoning": self.reasoning,
            "prompt_cache": self.prompt_cache.unwrap_or(true),
            "max_tool_rounds": self.max_tool_rounds(),
            "idle_timeout_s": self.idle_timeout_s.unwrap_or(DEFAULT_IDLE_TIMEOUT_S),
            "max_parallel_subagents": self.max_parallel_subagents.unwrap_or(DEFAULT_MAX_PARALLEL_SUBAGENTS),
            "subagent_max_tool_rounds": self.subagent_max_tool_rounds.unwrap_or(DEFAULT_SUBAGENT_MAX_TOOL_ROUNDS),
            "auto_mode": self.auto_mode(),
            "memory": self.memory(),
            "limit_output_tokens": self.limit_output_tokens,
            "limit_cost_usd": self.limit_cost_usd,
            "offload_chars": self.offload_chars(),
            "summary_max_tokens": self.summary_max_tokens.unwrap_or(DEFAULT_SUMMARY_MAX_TOKENS),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_ranges() {
        let s = Settings::default();
        assert_eq!(s.context_tokens(), 200_000);
        assert_eq!(s.compact_at(), 140_000);
        assert_eq!(s.max_tool_rounds(), 500);
        assert_eq!(s.offload_chars(), 8000);
        assert!(!s.auto_mode());
        let e = Settings::parse(&json!({ "max_tool_rounds": 5 })).unwrap_err();
        assert!(e.contains("max_tool_rounds"), "{e}");
        let e = Settings::parse(&json!({ "nope": 1 })).unwrap_err();
        assert!(e.contains("nope"), "{e}");
        let e = Settings::parse(&json!({ "context_tokens": 50000, "compact_at": 60000 })).unwrap_err();
        assert!(e.contains("compact_at"), "{e}");
        let e = Settings::parse(&json!({ "reasoning": "max" })).unwrap_err();
        assert!(e.contains("reasoning"), "{e}");
        let e = Settings::parse(&json!({ "envelope": "token" })).unwrap_err();
        assert!(e.contains("mcp_token_id"), "{e}");
        assert!(Settings::parse(&json!({ "envelope": "all" })).is_err());
        assert_eq!(s.envelope(), "lab");
        let t = Settings::parse(&json!({ "mcp_token_id": "00000000-0000-0000-0000-000000000001" })).unwrap();
        assert_eq!(t.envelope(), "token");
        assert_eq!(Settings::parse(&json!({ "envelope": "none" })).unwrap().envelope(), "none");
        let ok = Settings::parse(&json!({ "context_tokens": 50000, "compact_at": 30000, "max_tool_rounds": 2000 })).unwrap();
        assert_eq!(ok.compact_at(), 30000);
        assert_eq!(ok.max_tool_rounds(), 2000);
    }

    #[test]
    fn params_layer_the_settings_then_the_raw_params() {
        let s = Settings::parse(&json!({
            "max_output_tokens": 9000, "reasoning": "high", "summary_model": "small",
            "params": { "temperature": 0.2, "max_tokens": null }
        }))
        .unwrap();
        let p = s.apply_params(&json!({ "top_p": 0.9, "max_tokens": 100 }));
        assert_eq!(p["top_p"], 0.9);
        assert_eq!(p["reasoning"], "high");
        assert_eq!(p["summary_model"], "small");
        assert_eq!(p["summary_max_tokens"], 4000);
        assert_eq!(p["replay_thinking"], true);
        assert_eq!(p["temperature"], 0.2);
        assert!(p["max_tokens"].is_null(), "null rides on, the adapter removes the key");
    }
}
