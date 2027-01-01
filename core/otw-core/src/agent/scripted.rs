//! A scripted provider for tests: the run loop is driven turn by turn from a closure, with no
//! network call. A provider row whose base URL is `scripted://<name>` builds one (see
//! [`super::build_provider`]); the script registered under `<name>` answers each request.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use async_trait::async_trait;
use futures::stream::{BoxStream, StreamExt};
use serde_json::Value;

use super::provider::{ChatRequest, Provider, ProviderEvent, StopReason, Usage};

/// One provider turn: the events it streams, then either the end of the stream or silence.
pub struct Turn {
    pub events: Vec<ProviderEvent>,
    /// After the events, stay silent until the caller hangs up.
    pub hang: bool,
}

impl Turn {
    /// A final answer.
    pub fn text(text: &str) -> Self {
        Self::of(vec![ProviderEvent::TextDelta(text.to_string())], StopReason::EndTurn)
    }

    /// One tool call.
    pub fn tool(id: &str, name: &str, input: Value) -> Self {
        Self::tools(&[(id, name, input)])
    }

    /// Several tool calls in one turn.
    pub fn tools(calls: &[(&str, &str, Value)]) -> Self {
        let events = calls
            .iter()
            .map(|(id, name, input)| ProviderEvent::ToolUse {
                id: id.to_string(),
                name: name.to_string(),
                input: input.clone(),
            })
            .collect();
        Self::of(events, StopReason::ToolUse)
    }

    /// Events then `Done` with a fixed usage (10 in, 5 out, 3 cache read, 2 cache write).
    pub fn of(mut events: Vec<ProviderEvent>, stop: StopReason) -> Self {
        events.push(ProviderEvent::Done { stop, usage: usage() });
        Self { events, hang: false }
    }

    /// A turn that sends nothing at all.
    pub fn silent() -> Self {
        Self { events: Vec::new(), hang: true }
    }
}

/// The usage every scripted turn reports.
pub fn usage() -> Usage {
    Usage { input_tokens: 10, output_tokens: 5, cache_write_tokens: 2, cache_read_tokens: 3, cost_usd: None }
}

type Script = Arc<dyn Fn(&ChatRequest, usize) -> Turn + Send + Sync>;

/// What a script saw: every request, in order.
pub type Seen = Arc<Mutex<Vec<ChatRequest>>>;

fn scripts() -> &'static Mutex<HashMap<String, (Script, Seen)>> {
    static S: OnceLock<Mutex<HashMap<String, (Script, Seen)>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register `script` under `name`: it gets each request and its index (0 for the first).
pub fn register(name: &str, script: impl Fn(&ChatRequest, usize) -> Turn + Send + Sync + 'static) -> Seen {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    scripts().lock().unwrap().insert(name.to_string(), (Arc::new(script), seen.clone()));
    seen
}

pub struct Scripted {
    pub name: String,
}

#[async_trait]
impl Provider for Scripted {
    async fn stream(&self, req: ChatRequest) -> anyhow::Result<BoxStream<'static, ProviderEvent>> {
        let (script, seen) = scripts()
            .lock()
            .unwrap()
            .get(&self.name)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("no script named {}", self.name))?;
        let n = {
            let mut s = seen.lock().unwrap();
            s.push(req.clone());
            s.len() - 1
        };
        let turn = script(&req, n);
        let head = futures::stream::iter(turn.events);
        Ok(if turn.hang { head.chain(futures::stream::pending()).boxed() } else { head.boxed() })
    }

    async fn models(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec!["scripted".into()])
    }
}
