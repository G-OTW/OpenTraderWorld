//! The Lab's host of the run loop: frames become stored events, the run never depends on a
//! consumer, stop and pause come from the run's handle, a write confirmation waits until the
//! user answers, and the round boundary steers, parks or compacts.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use uuid::Uuid;

use otw_store::lab_agent::{self as store, AgentRun, Usage};

use super::{Emitter, Role as RunRole, RunHandle, Settings};
use crate::agent::provider::{Block, ChatRequest, Msg, Role};
use crate::agent::run::{Boundary, Frame, RunConfig, RunHost, TurnEnd};
use crate::{ApiError, AppState};

/// The summary section's heading in a Lab run's prompt.
pub const SUMMARY_TITLE: &str = "Summary of earlier work";

/// How much of each latest tool result rides on the row a compaction continues from.
const LATEST_RESULT_CAP: usize = 2000;

pub struct LabHost {
    state: AppState,
    em: Arc<Emitter>,
    handle: Arc<RunHandle>,
    run_id: Uuid,
    conversation_id: Uuid,
    goal: String,
    notes_doc: Uuid,
    compact_at: u64,
    /// Assistant turns so far in the run (the next one's index).
    turn: AtomicUsize,
    /// Tool rounds the run has completed (the stored `rounds`), kept current at each boundary.
    round: AtomicUsize,
    /// The run's usage before this segment plus every turn since.
    usage: Mutex<Usage>,
    last_text: Mutex<String>,
    /// Confirmations waiting for the user, by tool call id.
    confirms: Mutex<Vec<String>>,
    /// What a compaction needs to call the summary model and rebuild the tail.
    provider_id: Option<Uuid>,
    model: String,
    params: Value,
    clock: time::OffsetDateTime,
    role: RunRole,
    /// What stops this run: the root's token, or a sub-agent's child token of it.
    cancel: tokio_util::sync::CancellationToken,
}

impl LabHost {
    #[allow(clippy::too_many_arguments)]
    pub async fn new(
        state: &AppState,
        em: Arc<Emitter>,
        handle: Arc<RunHandle>,
        run: &AgentRun,
        settings: &Settings,
        cfg: &RunConfig,
        clock: time::OffsetDateTime,
        notes_doc: Uuid,
        role: RunRole,
    ) -> Result<Self, ApiError> {
        let cancel = match &role {
            RunRole::Main => handle.cancel.clone(),
            RunRole::Sub(s) => s.cancel.clone(),
        };
        let rows = otw_store::agent::list_messages(&state.pool, run.conversation_id).await?;
        let turns = rows.iter().filter(|m| m.role == "assistant").count();
        let usage = store::conversation_usage(&state.pool, run.conversation_id).await?;
        Ok(Self {
            state: state.clone(),
            em,
            handle,
            run_id: run.id,
            conversation_id: run.conversation_id,
            goal: run.goal.clone(),
            notes_doc,
            compact_at: settings.compact_at() as u64,
            turn: AtomicUsize::new(turns),
            round: AtomicUsize::new(run.rounds.max(0) as usize),
            usage: Mutex::new(usage),
            last_text: Mutex::new(String::new()),
            confirms: Mutex::new(Vec::new()),
            provider_id: cfg.origin.provider_id,
            model: cfg.req.model.clone(),
            params: cfg.req.params.clone(),
            clock,
            role,
            cancel,
        })
    }

    /// The text of the last assistant turn of this segment.
    pub fn last_text(&self) -> String {
        self.last_text.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn turn(&self) -> usize {
        self.turn.load(Ordering::SeqCst)
    }

    async fn status(&self) {
        self.em
            .persist("status", json!({ "status": "running", "waiting": self.handle.is_waiting() }))
            .await;
    }

    /// Compact the conversation now: summary of everything so far, a fresh start row with the
    /// notes and the latest results. Rewrites `req` in place. False when nothing was done.
    async fn compact(&self, req: &mut ChatRequest, prompt_before: u64) -> bool {
        let latest = latest_results(&req.messages);
        let notes = super::notes_md(&self.state, self.notes_doc).await.unwrap_or_default();
        let continuation = continuation_text(&self.goal, &notes, &latest);
        match compact_now(&self.state, self.conversation_id, self.provider_id, &self.model, &self.params, &continuation).await {
            Some(done) => {
                req.system_tail = format!(
                    "{}{}",
                    crate::agent_api::now_section(crate::agent_api::Clock::Fixed(self.clock)),
                    crate::agent_api::summary_section(SUMMARY_TITLE, &done.summary)
                );
                req.messages = vec![Msg { role: Role::User, blocks: vec![Block::Text { text: continuation }] }];
                self.em
                    .persist(
                        "compaction",
                        json!({
                            "run_id": self.run_id,
                            "covered_messages": done.covered,
                            "prompt_tokens_before": prompt_before,
                            "usage": done.usage,
                        }),
                    )
                    .await;
                true
            }
            None => false,
        }
    }
}

/// The tool results of the last message, each cut, for the row a compaction continues from.
fn latest_results(msgs: &[Msg]) -> String {
    let Some(last) = msgs.last() else { return String::new() };
    let mut out = String::new();
    for b in &last.blocks {
        if let Block::ToolResult { tool_use_id, content, is_error } = b {
            let flag = if *is_error { " (error)" } else { "" };
            out.push_str(&format!("- {tool_use_id}{flag}: {}\n", crate::agent::truncate(content, LATEST_RESULT_CAP)));
        }
    }
    out
}

fn continuation_text(goal: &str, notes: &str, latest: &str) -> String {
    let mut t = format!(
        "Context was compacted: the summary of the earlier work is in the system prompt.\n\nYour study \
         notes:\n\n{notes}\n"
    );
    if !latest.is_empty() {
        t.push_str(&format!("\nResults of your last tool calls (cut):\n{latest}"));
    }
    t.push_str(&format!("\nContinue the goal: {goal}"));
    t
}

/// What a compaction did.
pub struct Compacted {
    pub summary: String,
    pub covered: usize,
    pub usage: Usage,
}

/// Summarize every stored row of the conversation, move the watermark past them and store the
/// row the run continues from. `None` when the summary call failed or said nothing.
async fn compact_now(
    state: &AppState,
    conversation_id: Uuid,
    provider_id: Option<Uuid>,
    model: &str,
    params: &Value,
    continuation: &str,
) -> Option<Compacted> {
    let prow = otw_store::agent::get_provider(&state.pool, provider_id?).await.ok().flatten()?;
    let origin = otw_store::agent::MsgOrigin { source: Some("lab".into()), ..Default::default() };
    match crate::agent::summary::compact_run(state, conversation_id, &prow, model, params, continuation, &origin).await {
        Ok(Some((summary, covered, u))) => Some(Compacted {
            summary,
            covered,
            usage: Usage {
                input_tokens: u.input_tokens as i64,
                output_tokens: u.output_tokens as i64,
                cache_read_tokens: u.cache_read_tokens as i64,
                cache_write_tokens: u.cache_write_tokens as i64,
                cost_usd: u.cost_usd,
                requests: 1,
            },
        }),
        Ok(None) => None,
        Err(e) => {
            tracing::warn!("lab agent: compaction failed: {e:#}");
            None
        }
    }
}

/// After a turn refused for its size: compact what is stored and let the run go on. False
/// when it could not.
pub async fn force_compaction(state: &AppState, em: &Emitter, run_id: Uuid) -> bool {
    let Ok(Some(run)) = store::get_agent_run(&state.pool, run_id).await else { return false };
    let Ok(Some(study)) = otw_store::lab::get_study(&state.pool, run.study_id).await else { return false };
    let notes = match super::notes_page(state, &study, &run.goal).await {
        Ok(doc) => super::notes_md(state, doc).await.unwrap_or_default(),
        Err(_) => String::new(),
    };
    let continuation = continuation_text(&run.goal, &notes, "");
    let params = super::study_settings(state, study.id).await.map(|s| s.apply_params(&json!({}))).unwrap_or_default();
    match compact_now(state, run.conversation_id, run.provider_id, &run.model, &params, &continuation).await {
        Some(done) => {
            em.persist(
                "compaction",
                json!({ "run_id": run_id, "covered_messages": done.covered, "prompt_tokens_before": null, "usage": done.usage }),
            )
            .await;
            true
        }
        None => false,
    }
}

#[async_trait::async_trait]
impl RunHost for LabHost {
    async fn send(&self, f: Frame) -> Result<(), ()> {
        let d = f.data;
        match f.event {
            // A sub-agent's text streams nowhere: its turns are stored whole.
            "delta" | "thinking" if self.role.is_sub() => {}
            "delta" | "thinking" => {
                let kind = if f.event == "delta" { "delta" } else { "thinking" };
                self.em.ephemeral(kind, json!({ "run_id": self.run_id, "turn": self.turn(), "text": d["text"] }));
            }
            "tool" => {
                let id = d["id"].as_str().unwrap_or("").to_string();
                self.em
                    .persist(
                        "tool",
                        json!({
                            "run_id": self.run_id, "tool_use_id": id, "name": d["name"], "input": d["input"],
                            "result": d["result"], "is_error": d["is_error"],
                        }),
                    )
                    .await;
                let was_waiting = {
                    let mut c = self.confirms.lock().unwrap_or_else(|e| e.into_inner());
                    let before = c.len();
                    c.retain(|x| x != &id);
                    before != c.len()
                };
                if was_waiting {
                    self.handle.set_waiting(false);
                    self.status().await;
                }
            }
            "confirm" => {
                let id = d["id"].as_str().unwrap_or("").to_string();
                let mut data = d.clone();
                data["run_id"] = json!(self.run_id);
                data["conversation_id"] = json!(self.conversation_id);
                self.em.persist("confirm", data).await;
                self.confirms.lock().unwrap_or_else(|e| e.into_inner()).push(id);
                self.handle.set_waiting(true);
                self.status().await;
                let what = format!("{} {}", d["method"].as_str().unwrap_or(""), d["path"].as_str().unwrap_or(""));
                super::notify(
                    &self.state,
                    "Lab: the agent waits for your approval",
                    &what,
                    &format!("/lab/study/{}", self.handle.study_id),
                )
                .await;
            }
            "done" => {
                let mut data = d.clone();
                data["run_id"] = json!(self.run_id);
                self.em.persist("done", data).await;
            }
            "error" => {
                self.em.persist("error", json!({ "run_id": self.run_id, "message": d["message"] })).await;
            }
            _ => {}
        }
        // A Lab run has no consumer to lose: it goes on whoever watches.
        Ok(())
    }

    async fn stopped(&self) {
        self.cancel.cancelled().await
    }

    fn is_stopped(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// Nobody may be watching a detached run: a write waits until the user answers or stops it.
    fn confirm_wait(&self) -> Option<std::time::Duration> {
        None
    }

    async fn turn_end(&self, t: TurnEnd<'_>) {
        let turn = self.turn.fetch_add(1, Ordering::SeqCst);
        *self.last_text.lock().unwrap_or_else(|e| e.into_inner()) = t.text.to_string();
        let u = Usage {
            input_tokens: t.usage.input as i64,
            output_tokens: t.usage.output as i64,
            cache_read_tokens: t.usage.cache_read as i64,
            cache_write_tokens: t.usage.cache_write as i64,
            cost_usd: t.usage.cost_usd,
            requests: 1,
        };
        let total = {
            let mut acc = self.usage.lock().unwrap_or_else(|e| e.into_inner());
            acc.add(&u);
            *acc
        };
        // The round this turn opens: a turn that calls tools starts the next tool round.
        let done = self.round.load(Ordering::SeqCst);
        let round = if t.tool_calls > 0 { done + 1 } else { done };
        self.em
            .persist(
                "turn",
                json!({
                    "run_id": self.run_id, "turn": turn, "round": round, "text": t.text,
                    "thinking_chars": t.thinking_chars, "tool_calls": t.tool_calls, "usage": u,
                }),
            )
            .await;
        self.em.persist("usage", json!({ "run_id": self.run_id, "usage": total })).await;
    }

    async fn boundary(&self, round: usize, last: &otw_store::agent::MsgTokens, req: &mut ChatRequest) -> Boundary {
        let _ = store::set_rounds(&self.state.pool, self.run_id, round as i32).await;
        self.round.store(round, Ordering::SeqCst);
        if let RunRole::Sub(sub) = &self.role {
            // A sub-agent answers to its parent only: no user message, no pause. It ends at
            // the boundary after its `lab_return`.
            if sub.has_returned() {
                return Boundary::Park;
            }
            let prompt = (last.input.max(0) + last.cache_read.max(0) + last.cache_write.max(0)) as u64;
            if prompt > self.compact_at {
                self.compact(req, prompt).await;
            }
            return Boundary::Continue;
        }
        // The user's messages, in the order sent: stored, then added to what the model reads.
        for text in self.handle.take_steer() {
            if let Err(e) = super::add_user_row(&self.state, self.conversation_id, &text).await {
                tracing::warn!("lab agent: storing a user message failed: {}", e.message());
            }
            if let Some(m) = req.messages.last_mut() {
                m.blocks.push(Block::Text { text: text.clone() });
            }
            self.em.persist("user", json!({ "run_id": self.run_id, "text": text })).await;
        }
        if self.handle.pause_asked() {
            return Boundary::Park;
        }
        let prompt = (last.input.max(0) + last.cache_read.max(0) + last.cache_write.max(0)) as u64;
        if prompt > self.compact_at {
            self.compact(req, prompt).await;
        }
        Boundary::Continue
    }
}
