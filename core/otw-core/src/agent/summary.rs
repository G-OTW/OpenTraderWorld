//! Rolling short-term memory — the OpenClaw-style pattern.
//!
//! When the *unsummarized* span of a conversation grows past a token threshold (estimated
//! cheaply as chars/4), fold everything but the most recent messages into
//! `agent_conversations.summary` and advance the `summary_covers` watermark. The run then
//! sends the summary (in the system prompt) plus only the messages after the watermark.
//!
//! The watermark keeps this bounded: each summarize call transcribes only the span between
//! the previous watermark and the keep-recent tail, and once folded that span is neither
//! re-transcribed nor re-sent verbatim. The whole call is best-effort and capped by
//! [`SUMMARY_TIMEOUT`] so a hung provider can't stall the run that triggered it.

use futures::stream::StreamExt;
use serde_json::Value;
use std::time::Duration;

use super::provider::{param_u32, Block, ChatRequest, Msg, ProviderEvent, Role};
use crate::AppState;
use otw_store::agent::{self, Conversation};
use otw_store::agent::Provider as ProviderRow;

/// Trigger once the prompt the provider actually billed exceeds this many tokens. Measured,
/// not estimated: see [`measured_prompt`].
const SUMMARY_TRIGGER_TOKENS: usize = 12_000;
/// Fallback trigger, on the chars/4 estimate, used only until a first turn has been billed
/// (a resumed conversation, or a provider that reports no usage). Lower on purpose: the
/// estimate covers the messages alone and misses the system prompt and the tool schemas.
const ESTIMATE_TRIGGER_TOKENS: usize = 6000;
/// Keep this many of the most recent messages out of the summary (sent verbatim).
const KEEP_RECENT: usize = 16;
/// Hard cap on the whole summarize call (it runs before the user's turn streams).
const SUMMARY_TIMEOUT: Duration = Duration::from_secs(90);
/// Cheap ~chars-per-token estimate, for the fallback path only.
fn est_tokens(chars: usize) -> usize {
    chars / 4
}

/// Summarize older turns into `conversation.summary` when the unsummarized span is large.
/// Best-effort; returns Ok(()) even when nothing was summarized.
pub async fn maybe_summarize(
    state: &AppState,
    conversation_id: uuid::Uuid,
    conv: &Conversation,
    prow: &ProviderRow,
    model: &str,
    params: &Value,
) -> anyhow::Result<()> {
    let stored = agent::list_messages(&state.pool, conversation_id).await?;
    let covers = (conv.summary_covers.max(0) as usize).min(stored.len());
    let fresh = &stored[covers..];
    if fresh.len() <= KEEP_RECENT {
        return Ok(());
    }

    // What did the last turn really cost? The provider billed a prompt that included the
    // system block, the tool schemas and the module catalog — none of which a chars/4 pass
    // over the stored messages can see. Fall back to the estimate only when nothing has been
    // billed yet.
    let trigger = param_u32(params, "summary_trigger_tokens", SUMMARY_TRIGGER_TOKENS as u32) as usize;
    match agent::last_prompt_tokens(&state.pool, conversation_id).await? {
        Some(billed) if (billed.max(0) as usize) < trigger => return Ok(()),
        Some(_) => {}
        None => {
            let total_chars: usize = conv.summary.len()
                + fresh.iter().map(|m| m.content.to_string().len()).sum::<usize>();
            if est_tokens(total_chars) < ESTIMATE_TRIGGER_TOKENS {
                return Ok(());
            }
        }
    }

    // Fold the span between the watermark and the keep-recent tail into the summary.
    // Advance the cutoff to the next plain user message so the unsummarized tail always
    // starts on a user turn: a watermark landing mid-exchange would leave assistant/tool
    // rows that are neither in the summary nor safely sendable (see build_messages).
    let mut cutoff = stored.len() - KEEP_RECENT;
    while cutoff < stored.len() && stored[cutoff].role != "user" {
        cutoff += 1;
    }
    if cutoff >= stored.len() {
        return Ok(()); // no clean boundary in the tail — try again next run
    }
    let older = &stored[covers..cutoff];
    let transcript = render_transcript(&conv.summary, older);
    if transcript.trim().is_empty() {
        return Ok(());
    }

    let key = agent::provider_key(&state.pool, &state.cipher, prow.id).await?.unwrap_or_default();
    let Some(provider) = super::build_provider(&prow.kind, &prow.base_url, key) else {
        return Ok(());
    };

    let sys = "You compress a chat transcript into a concise running summary for the assistant's \
        own future reference. Preserve durable facts, decisions, user preferences, open threads, \
        and any tool results that still matter. Drop pleasantries. Write terse notes, not prose. \
        Output only the summary.";
    // Compacting is mechanical work: a transcript in, terse notes out. Running it on the
    // conversation's own model means paying frontier prices for it, so `summary_model` can
    // point at a cheap one on the same provider.
    let summary_model = params
        .get("summary_model")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(model);
    let req = ChatRequest {
        model: summary_model.to_string(),
        system: sys.to_string(),
        system_tail: String::new(),
        messages: vec![Msg {
            role: Role::User,
            blocks: vec![Block::Text {
                text: format!("Summarize this conversation so far:\n\n{transcript}"),
            }],
        }],
        tools: Vec::new(),
        // Cap the summary itself; ignore the run's max_tokens which may be large.
        params: summary_params(params),
    };

    let summary = match tokio::time::timeout(SUMMARY_TIMEOUT, async {
        Ok::<_, anyhow::Error>(collect_text(provider.stream(req).await?).await)
    })
    .await
    {
        Ok(res) => res?,
        Err(_) => anyhow::bail!("summarize call timed out after {}s", SUMMARY_TIMEOUT.as_secs()),
    };
    if summary.trim().is_empty() {
        return Ok(());
    }
    agent::set_summary(&state.pool, conversation_id, summary.trim(), cutoff as i32).await?;
    tracing::info!(
        "agent: rolled {} older messages into summary (model {summary_model})",
        older.len()
    );
    Ok(())
}

/// How long a Lab compaction's summary call may take: it summarizes far more than a chat's.
const COMPACT_TIMEOUT: Duration = Duration::from_secs(300);
/// Each tool result is cut to this in a compaction's transcript (big ones are pieces already).
const COMPACT_RESULT_CAP: usize = 1500;

/// Full compaction of a long agentic run at a round boundary (the Lab): every stored row after
/// the watermark goes into the summary, the watermark moves past all of them, and the row the
/// run continues from (`continuation`) is stored as the first row after it. The chat's
/// [`maybe_summarize`] cannot do this: its cut must land on a user row, and a tool loop has
/// only one. Answers the summary, how many rows it now covers, and what the call cost; `None`
/// when the call said nothing (nothing is changed then).
pub async fn compact_run(
    state: &AppState,
    conversation_id: uuid::Uuid,
    prow: &ProviderRow,
    model: &str,
    params: &Value,
    continuation: &str,
    origin: &agent::MsgOrigin,
) -> anyhow::Result<Option<(String, usize, super::provider::Usage)>> {
    let conv = agent::get_conversation(&state.pool, conversation_id).await?.context_missing()?;
    let stored = agent::list_messages(&state.pool, conversation_id).await?;
    let covers = (conv.summary_covers.max(0) as usize).min(stored.len());
    let transcript = render_transcript_capped(&conv.summary, &stored[covers..], Some(COMPACT_RESULT_CAP));
    if transcript.trim().is_empty() {
        return Ok(None);
    }
    let key = agent::provider_key(&state.pool, &state.cipher, prow.id).await?.unwrap_or_default();
    let Some(provider) = super::build_provider(&prow.kind, &prow.base_url, key) else {
        return Ok(None);
    };
    let sys = "You compress the transcript of a long research run into a running summary the same \
        agent will continue from. Keep: the goal, what was tried and how it came out, every id \
        it will need again (datasets, runs, tables, pieces, created objects), figures that \
        matter, decisions, dead ends, and what was about to happen next. Write terse notes, \
        not prose. Output only the summary.";
    let summary_model = params
        .get("summary_model")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(model);
    let req = ChatRequest {
        model: summary_model.to_string(),
        system: sys.to_string(),
        system_tail: String::new(),
        messages: vec![Msg {
            role: Role::User,
            blocks: vec![Block::Text { text: format!("Summarize this run so far:\n\n{transcript}") }],
        }],
        tools: Vec::new(),
        params: summary_params(params),
    };
    let (summary, usage) = match tokio::time::timeout(COMPACT_TIMEOUT, async {
        Ok::<_, anyhow::Error>(collect_text_usage(provider.stream(req).await?).await)
    })
    .await
    {
        Ok(res) => res?,
        Err(_) => anyhow::bail!("compaction call timed out after {}s", COMPACT_TIMEOUT.as_secs()),
    };
    if summary.trim().is_empty() {
        return Ok(None);
    }
    agent::set_summary(&state.pool, conversation_id, summary.trim(), stored.len() as i32).await?;
    let content = serde_json::json!([{ "type": "text", "text": continuation }]);
    agent::add_message(&state.pool, conversation_id, "user", &content, Default::default(), origin).await?;
    Ok(Some((summary.trim().to_string(), stored.len(), usage)))
}

trait ContextMissing<T> {
    fn context_missing(self) -> anyhow::Result<T>;
}

impl<T> ContextMissing<T> for Option<T> {
    fn context_missing(self) -> anyhow::Result<T> {
        self.ok_or_else(|| anyhow::anyhow!("conversation not found"))
    }
}

/// A bounded max_tokens for the summary call (keeps it cheap regardless of run params).
fn summary_params(params: &Value) -> Value {
    // Honour a small explicit cap if set, else 800.
    let mt = param_u32(params, "summary_max_tokens", 800);
    serde_json::json!({ "max_tokens": mt })
}

/// Render the prior summary + a slice of messages as a plain-text transcript for summarizing.
fn render_transcript(prior_summary: &str, msgs: &[agent::Message]) -> String {
    render_transcript_capped(prior_summary, msgs, None)
}

/// [`render_transcript`] with every tool result cut to `cap` characters when given.
fn render_transcript_capped(prior_summary: &str, msgs: &[agent::Message], cap: Option<usize>) -> String {
    let mut out = String::new();
    if !prior_summary.trim().is_empty() {
        out.push_str("[previous summary]\n");
        out.push_str(prior_summary.trim());
        out.push_str("\n\n");
    }
    for m in msgs {
        let blocks: Vec<Block> = serde_json::from_value(m.content.clone()).unwrap_or_default();
        let text: String = blocks
            .iter()
            .filter_map(|b| match b {
                Block::Text { text } => Some(text.clone()),
                Block::ToolResult { content, .. } => Some(match cap {
                    Some(c) => format!("[tool result] {}", super::truncate(content, c)),
                    None => format!("[tool result] {content}"),
                }),
                Block::ToolUse { name, .. } => Some(format!("[called tool {name}]")),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        if text.trim().is_empty() {
            continue;
        }
        let who = match m.role.as_str() {
            "assistant" => "assistant",
            "tool" => "tool",
            _ => "user",
        };
        out.push_str(&format!("{who}: {text}\n"));
    }
    out
}

/// [`collect_text`] that also keeps the usage the provider reported.
async fn collect_text_usage(
    mut stream: futures::stream::BoxStream<'static, ProviderEvent>,
) -> (String, super::provider::Usage) {
    let mut text = String::new();
    let mut usage = super::provider::Usage::default();
    while let Some(ev) = stream.next().await {
        match ev {
            ProviderEvent::TextDelta(d) => text.push_str(&d),
            ProviderEvent::Done { usage: u, .. } => usage = u,
            ProviderEvent::Error(_) => break,
            _ => {}
        }
    }
    (text, usage)
}

/// Drain a provider stream to its concatenated visible text (ignoring thinking/tools).
async fn collect_text(
    mut stream: futures::stream::BoxStream<'static, ProviderEvent>,
) -> String {
    let mut text = String::new();
    while let Some(ev) = stream.next().await {
        match ev {
            ProviderEvent::TextDelta(d) => text.push_str(&d),
            ProviderEvent::Error(_) => break,
            _ => {}
        }
    }
    text
}
