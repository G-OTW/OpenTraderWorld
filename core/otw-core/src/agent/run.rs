//! The agent run loop — assemble the prompt, stream provider turns to the client, dispatch
//! any tool calls, and persist each message.
//!
//! A run is a bounded loop: stream one provider turn; if it ends asking for tools and the
//! agent has a tool context, dispatch them in-process (OTW MCP), feed the results back, and
//! stream the next turn. Caps: at most [`MAX_TOOL_ITERS`] tool rounds, or the agent's own
//! `max_tool_rounds` (see [`tool_rounds`]). A client abort (SSE
//! disconnect) drops the channel and cancels the run.
//!
//! SSE protocol (one event per frame): `delta` (text), `thinking`, `tool` (a tool_use, with
//! its result once run), `done` (stop reason + tokens), `error`.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use axum::response::sse::Event;
use futures::stream::StreamExt;
use serde_json::json;
use sqlx::PgPool;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use uuid::Uuid;

use super::provider::{Block, ChatRequest, Msg, Provider, ProviderEvent, Role, StopReason};
use super::tools::ToolContext;
use crate::AppState;
use otw_store::agent;

/// Tool-dispatch rounds per run when the agent sets none (`agent_agents.max_tool_rounds`).
const MAX_TOOL_ITERS: usize = 40;

/// The range an agent's own `max_tool_rounds` is clamped to.
pub(crate) const TOOL_ROUNDS_MIN: i32 = 5;
pub(crate) const TOOL_ROUNDS_MAX: i32 = 200;

/// The round cap a run uses: the agent's own, clamped, else [`MAX_TOOL_ITERS`].
pub(crate) fn tool_rounds(stored: Option<i32>) -> usize {
    stored.map_or(MAX_TOOL_ITERS, |n| n.clamp(TOOL_ROUNDS_MIN, TOOL_ROUNDS_MAX) as usize)
}

/// Told to the model once, with this many rounds left, so it lands before the wrap-up.
const ROUNDS_LEFT_WARNING_AT: usize = 5;
const ROUNDS_LEFT_WARNING: &str = "[system] 5 tool rounds left before the wrap-up; converge.";

/// Abort a turn when the provider sends nothing for this long (a hung upstream would
/// otherwise stall the run forever — SSE keep-alives keep the client connection open).
const IDLE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

/// Marker inside the provider error that means "this model cannot call tools at all"
/// (see `friendly_http_error`). Matched as a substring: the adapters wrap it in context.
const NO_TOOL_SUPPORT: &str = "does not support tool calling";

/// Said once when the turn is replayed with the tools withdrawn.
const TOOLLESS_NOTICE: &str = "This model cannot call tools; answering without them. Memory, \
     skills and your data are unavailable in this conversation until you switch model.";

/// Shown to the user when the tool budget runs out — the run is not failing, it is landing.
const TOOL_LIMIT_NOTICE: &str =
    "Tool-call limit reached for this message; wrapping up with what was gathered.";

/// Told to the model when the same call fails twice in one message: a third identical try
/// fails the same way and burns the tool budget.
const REPEATED_FAILURE: &str = "[system] same call failed twice; change the approach or ask.";

/// Failed calls of one message, keyed on the tool and its exact arguments: how many times,
/// and the first line of the last error.
type FailureLog = std::collections::HashMap<String, (usize, String)>;

/// Identical failures after which the call is no longer sent.
const REPEAT_LIMIT: usize = 3;

/// The longest error line quoted back when a repeated call is refused.
const REPEAT_ERROR_CAP: usize = 4200;

/// Count a failed call; true on its second identical failure in this message, the moment the
/// model is told to stop retrying it.
fn note_failure(log: &mut FailureLog, name: &str, input: &serde_json::Value, error: &str) -> bool {
    let line: String = error.lines().next().unwrap_or_default().trim().chars().take(REPEAT_ERROR_CAP).collect();
    let entry = log.entry(format!("{name} {input}")).or_insert((0, String::new()));
    entry.0 += 1;
    entry.1 = line;
    entry.0 == 2
}

/// The tool error that replaces a call already failed [`REPEAT_LIMIT`] times in this message
/// with these exact arguments: it is not sent again (audit AGENT_MACD_RUN2 #2, where the
/// fifth identical bodiless call burned a round 50 seconds after the guard had spoken).
fn refuse_repeat(log: &FailureLog, name: &str, input: &serde_json::Value) -> Option<String> {
    let (n, error) = log.get(&format!("{name} {input}"))?;
    (*n >= REPEAT_LIMIT).then(|| {
        format!("this exact call failed {REPEAT_LIMIT} times and was not sent again: {error}; change the arguments or stop")
    })
}

/// True once per message, when `done` rounds leave [`ROUNDS_LEFT_WARNING_AT`] before `cap`.
fn rounds_left_warning(warned: &mut bool, done: usize, cap: usize) -> bool {
    if *warned || cap <= ROUNDS_LEFT_WARNING_AT || done + ROUNDS_LEFT_WARNING_AT < cap {
        return false;
    }
    *warned = true;
    true
}

/// Handed to the model with the tools withdrawn, so the last turn is a conclusion rather
/// than a truncated exploration.
const WRAP_UP: &str = "You have reached the tool-call limit for this message: no further tool \
     calls are possible. Answer now with what you already gathered. Report ONLY what a tool \
     actually returned in this conversation — mark everything else \"not checked\" rather than \
     inferring it, list what is missing, and say what you would do next.";

/// Conversations with a run in flight. One run at a time per conversation: two concurrent
/// runs would interleave persisted messages (mispairing tool_use/tool_result, which
/// providers then reject on every later turn) and race the summarizer's watermark.
static ACTIVE_RUNS: OnceLock<Mutex<HashSet<Uuid>>> = OnceLock::new();

fn active_runs() -> &'static Mutex<HashSet<Uuid>> {
    ACTIVE_RUNS.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Exclusive claim on a conversation for the duration of one run. Released on drop, so an
/// aborted client / crashed task can never leave the conversation locked.
pub struct RunGuard(Uuid);

impl RunGuard {
    /// Claim `conversation_id`; `None` when a run is already in flight for it.
    ///
    /// The guard is built AFTER the lock is released, and never inside the same expression:
    /// `then_some(Self(id))` would construct one eagerly and drop it while the `MutexGuard`
    /// is still alive, so `Drop` would re-lock the same non-reentrant mutex on the same
    /// thread — a self-deadlock that holds the lock forever and takes the whole API down.
    pub fn acquire(conversation_id: Uuid) -> Option<Self> {
        let claimed = {
            let mut runs = active_runs().lock().unwrap();
            runs.insert(conversation_id)
        };
        claimed.then(|| Self(conversation_id))
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        active_runs().lock().unwrap().remove(&self.0);
    }
}

/// Everything one run needs. `req.messages` is the assembled history; the loop mutates a
/// local copy as it appends assistant/tool turns.
pub struct RunConfig {
    pub state: AppState,
    pub conversation_id: Uuid,
    pub provider: Box<dyn Provider>,
    pub req: ChatRequest,
    pub tools: ToolContext,
    /// Non-fatal setup notices (e.g. an external MCP server that didn't answer) —
    /// surfaced as error frames before the first turn, run continues without them.
    pub warnings: Vec<String>,
    /// Exclusive claim on the conversation — held until this run's task ends.
    pub guard: RunGuard,
    /// Model, provider and persona this run is actually using, stamped on every turn it
    /// persists so the usage breakdown stays true after any of the three is switched.
    pub origin: otw_store::agent::MsgOrigin,
    /// This chat's spend limits and what it had spent before the run started.
    pub limits: ChatLimits,
    /// Tool rounds this message may spend before the wrap-up turn (see [`tool_rounds`]).
    pub max_tool_rounds: usize,
    /// Rounds already spent before this run started (a resumed Lab run); counts toward
    /// `max_tool_rounds` and the rounds-left warning. 0 for chat.
    pub start_round: usize,
    /// How long a provider turn may stay silent before it is given up ([`IDLE_TIMEOUT`] for chat).
    pub idle_timeout: std::time::Duration,
}

/// The idle timeout a chat run uses.
pub(crate) const CHAT_IDLE_TIMEOUT: std::time::Duration = IDLE_TIMEOUT;

/// What a host decides at a round boundary.
pub enum Boundary {
    /// Go on with the next provider turn.
    Continue,
    /// Stop here: everything is persisted, the run can be resumed from its stored messages.
    Park,
}

/// Why a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    /// The model ended its turn (or the run landed on the wrap-up or a spend limit).
    Finished,
    /// The consumer went away or the host stopped it; pending tool calls were paired.
    Cancelled,
    /// The host parked it at a round boundary.
    Parked,
    /// The last turn failed (provider error, idle timeout).
    Failed,
}

/// How a run ended, for a caller that keeps going after it (the Lab driver).
#[derive(Debug, Clone)]
pub struct RunEnd {
    pub reason: EndReason,
    pub stop: StopReason,
    /// Tool rounds spent when the run ended, `start_round` included.
    pub rounds: usize,
    pub total: otw_store::agent::MsgTokens,
    /// The last error said to the consumer, if any.
    pub error: Option<String>,
}

/// One assistant turn as it ended, for a host that records turns (the chat does not).
pub struct TurnEnd<'a> {
    pub text: &'a str,
    pub thinking_chars: usize,
    pub tool_calls: usize,
    pub usage: otw_store::agent::MsgTokens,
}

/// Where a run's frames go and who may stop it. The chat's host is a channel to the request
/// that started the run ([`run_frames`]); every default below is the chat's behaviour, so a
/// host only overrides what differs. The Lab's host keeps the run going without a consumer.
#[async_trait::async_trait]
pub trait RunHost: Send + Sync {
    /// Deliver one frame. `Err(())` means the consumer is gone: the run stops.
    async fn send(&self, f: Frame) -> Result<(), ()>;
    /// Resolves when the run must stop now. The chat's never resolves.
    async fn stopped(&self) {
        std::future::pending::<()>().await
    }
    /// The same, without waiting.
    fn is_stopped(&self) -> bool {
        false
    }
    /// How long a write confirmation waits for the user; `None` waits until they answer or
    /// the run is stopped.
    fn confirm_wait(&self) -> Option<std::time::Duration> {
        Some(super::confirm::WAIT)
    }
    /// Called once per assistant turn, after it is persisted.
    async fn turn_end(&self, _turn: TurnEnd<'_>) {}
    /// Called at each round boundary, after the tool results were persisted and added to
    /// `req`, before the next provider turn. May rewrite `req` (compaction, steering).
    async fn boundary(
        &self,
        _round: usize,
        _last_turn: &otw_store::agent::MsgTokens,
        _req: &mut ChatRequest,
    ) -> Boundary {
        Boundary::Continue
    }
}

/// The chat's host: frames go to the request's channel, nothing else.
struct ChannelHost(mpsc::Sender<Frame>);

#[async_trait::async_trait]
impl RunHost for ChannelHost {
    async fn send(&self, f: Frame) -> Result<(), ()> {
        self.0.send(f).await.map_err(|_| ())
    }
}

/// A conversation's spend limits, with what it had already spent when the run began.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChatLimits {
    pub output_tokens: Option<i32>,
    pub cost_usd: Option<f64>,
    pub spent_output: i64,
    pub spent_cost: f64,
}

impl ChatLimits {
    /// The user-facing notice when the chat, plus `run` spent so far, is at a limit.
    pub fn exceeded(&self, run: &otw_store::agent::MsgTokens) -> Option<String> {
        let out = self.spent_output + run.output as i64;
        if let Some(lim) = self.output_tokens {
            if out >= lim as i64 {
                return Some(format!(
                    "Chat limit reached: {out} of {lim} output tokens. Raise it from the budget \
                     bar to continue."
                ));
            }
        }
        let cost = self.spent_cost + run.cost_usd.unwrap_or(0.0);
        if let Some(lim) = self.cost_usd {
            if cost >= lim {
                return Some(format!(
                    "Chat limit reached: ${cost:.4} of ${lim:.2}. Raise it from the budget bar \
                     to continue."
                ));
            }
        }
        None
    }

    /// Output tokens left before the cap, if there is one.
    fn remaining_output(&self, run: &otw_store::agent::MsgTokens) -> Option<u32> {
        self.output_tokens
            .map(|lim| (lim as i64 - self.spent_output - run.output as i64).max(0) as u32)
    }
}

/// Lower the reply budget to what the output cap still allows, so the last turn cannot
/// overshoot it. Left alone when the user removed `max_tokens` (`null`: they size the reply
/// through another key the adapter does not read).
fn cap_reply_budget(params: &mut serde_json::Value, remaining: u32) {
    if params.get("max_tokens").is_some_and(|v| v.is_null()) {
        return;
    }
    let current = super::provider::param_u32(params, "max_tokens", super::provider::DEFAULT_MAX_TOKENS);
    if remaining < current {
        if let Some(o) = params.as_object_mut() {
            o.insert("max_tokens".into(), json!(remaining.max(1)));
        } else {
            *params = json!({ "max_tokens": remaining.max(1) });
        }
    }
}

/// One event of a run, before it is dressed as anything. The loop speaks in frames and
/// the caller decides what they become: SSE for a browser, a chat message for a control
/// channel. Keeping the loop transport-agnostic is what lets a second caller reuse it
/// without a second run loop drifting out of step with this one.
pub struct Frame {
    pub event: &'static str,
    pub data: serde_json::Value,
}

/// Drive the run to completion, yielding raw frames. The run starts immediately and stops
/// when the receiver is dropped (that is how a client hang-up cancels it).
pub fn run_frames(cfg: RunConfig) -> mpsc::Receiver<Frame> {
    let (tx, rx) = mpsc::channel::<Frame>(64);
    tokio::spawn(async move {
        // A cancelled end only means the receiver hung up; nothing more to send.
        let _ = drive_with(cfg, &ChannelHost(tx)).await;
    });
    rx
}

/// Drive the run to completion through `host`; the one run loop every caller uses.
pub async fn drive_with(cfg: RunConfig, host: &dyn RunHost) -> RunEnd {
    let mut end = RunEnd {
        reason: EndReason::Finished,
        stop: StopReason::EndTurn,
        rounds: cfg.start_round,
        total: Default::default(),
        error: None,
    };
    if let Err(()) = drive(cfg, host, &mut end).await {
        end.reason = EndReason::Cancelled;
    }
    end
}

/// Drive the run to completion, streaming SSE events. Returns a stream for `Sse::new(...)`.
pub fn run(cfg: RunConfig) -> impl futures::Stream<Item = Result<Event, std::convert::Infallible>> {
    ReceiverStream::new(run_frames(cfg))
        .map(|f| Ok(Event::default().event(f.event).data(f.data.to_string())))
}

/// What a stop says in place of a tool call it interrupted or never ran.
const STOPPED_RESULT: &str = "[tool call was not run: the run was stopped]";

/// Returns `Err(())` if the client disconnected mid-run (caller just stops).
async fn drive(cfg: RunConfig, tx: &dyn RunHost, end: &mut RunEnd) -> Result<(), ()> {
    let RunConfig {
        state,
        conversation_id,
        provider,
        mut req,
        tools,
        warnings,
        guard,
        origin,
        limits,
        max_tool_rounds,
        start_round,
        idle_timeout,
    } = cfg;
    // Hold the conversation claim for the whole run; released on drop (any exit path).
    let _guard = guard;
    let pool = state.pool.clone();

    for w in &warnings {
        send(tx, sse_error(w)).await?;
    }

    let mut total = otw_store::agent::MsgTokens::default();
    let mut final_stop = StopReason::EndTurn;

    let mut iter = start_round;
    // Failed (tool, args) pairs of this message, for the repeated-failure guard.
    let mut failures = FailureLog::new();
    // One-shot: the rounds-left line is said once per message.
    let mut warned_rounds_left = false;
    // One-shot: a model that cannot take tools gets the turn replayed without them.
    let mut retried_toolless = false;
    loop {
        // Every round re-sends the whole conversation, so a tool payload read once is paid for
        // again on each later turn. Older ones are trimmed to their head before the turn goes
        // out — the model has already taken what it needed, and it can call the tool again.
        trim_old_tool_results(&mut req.messages);
        if let Some(left) = limits.remaining_output(&total) {
            cap_reply_budget(&mut req.params, left);
        }
        let streamed = tokio::select! {
            biased;
            _ = tx.stopped() => None,
            s = provider.stream(req.clone()) => Some(s),
        };
        let Some(streamed) = streamed else {
            end.total = total;
            return Err(());
        };
        let mut inner = match streamed {
            Ok(s) => s,
            Err(e) => {
                let msg = format!("{e:#}");
                // A model with no tool support refuses the whole request, so the chat is dead
                // even with no data tools attached — the memory and skill tools are always
                // offered. Drop them and answer anyway: a plain conversation is what the user
                // asked for, and losing the tools is worth saying once, not failing over.
                if !retried_toolless && !req.tools.is_empty() && msg.contains(NO_TOOL_SUPPORT) {
                    retried_toolless = true;
                    req.tools.clear();
                    send(tx, sse_error(TOOLLESS_NOTICE)).await?;
                    continue;
                }
                send(tx, sse_error(&msg)).await?;
                end.error = Some(msg);
                end.reason = EndReason::Failed;
                break;
            }
        };

        let mut text = String::new();
        let mut thinking = String::new();
        // The thinking block's signature, kept only when the adapter sends one (replay asked).
        // A second one in the same turn means two blocks were merged here: neither signature
        // matches the merged text, so none is kept.
        let mut signature: Option<String> = None;
        let mut signatures = 0usize;
        let mut tool_uses: Vec<(String, String, serde_json::Value)> = Vec::new();
        let mut stop = StopReason::EndTurn;
        // Per-turn usage; totals accumulate across tool rounds for the final `done` frame.
        let mut turn = otw_store::agent::MsgTokens::default();
        let mut errored = false;
        // Client hung up (Stop button / closed tab): finish persisting what streamed, then
        // stop quietly — no further frames can be delivered.
        let mut client_gone = false;
        // This model refuses tool definitions outright: replay the turn without them.
        let mut toolless_retry = false;

        loop {
            let waited = tokio::select! {
                biased;
                _ = tx.stopped() => None,
                w = tokio::time::timeout(idle_timeout, inner.next()) => Some(w),
            };
            let Some(waited) = waited else {
                client_gone = true;
                break;
            };
            let ev = match waited {
                Err(_) => {
                    let msg = format!(
                        "Provider sent nothing for {}s; giving up on this turn.",
                        idle_timeout.as_secs()
                    );
                    let _ = send(tx, sse_error(&msg)).await;
                    end.error = Some(msg);
                    errored = true;
                    break;
                }
                Ok(None) => break,
                Ok(Some(ev)) => ev,
            };
            match ev {
                ProviderEvent::TextDelta(d) => {
                    text.push_str(&d);
                    if send(tx, sse_json("delta", json!({ "text": d }))).await.is_err() {
                        client_gone = true;
                        break;
                    }
                }
                ProviderEvent::ThinkingDelta(d) => {
                    thinking.push_str(&d);
                    if send(tx, sse_json("thinking", json!({ "text": d }))).await.is_err() {
                        client_gone = true;
                        break;
                    }
                }
                ProviderEvent::ThinkingSignature(sig) => {
                    signatures += 1;
                    signature = (signatures == 1).then_some(sig);
                }
                ProviderEvent::ToolUse { id, name, input } => {
                    tool_uses.push((id, name, input));
                }
                ProviderEvent::Done { stop: s, usage } => {
                    turn.input += usage.input_tokens;
                    turn.output += usage.output_tokens;
                    turn.cache_write += usage.cache_write_tokens;
                    turn.cache_read += usage.cache_read_tokens;
                    if let Some(c) = usage.cost_usd {
                        turn.cost_usd = Some(turn.cost_usd.unwrap_or(0.0) + c);
                    }
                    stop = s;
                }
                ProviderEvent::Error(msg) => {
                    // The adapters deliver an HTTP failure as an event on a successful
                    // stream, so this — not the `Err` arm above — is where a model that
                    // cannot take tools shows up. Swallow the frame and replay the turn
                    // without them; the user gets one notice instead of a dead chat.
                    if !retried_toolless && !req.tools.is_empty() && msg.contains(NO_TOOL_SUPPORT)
                    {
                        toolless_retry = true;
                        errored = true;
                        break;
                    }
                    if send(tx, sse_error(&msg)).await.is_err() {
                        client_gone = true;
                        break;
                    }
                    end.error = Some(msg);
                    errored = true;
                }
            }
        }
        // Close the upstream connection promptly (matters on abort/timeout).
        drop(inner);
        if toolless_retry {
            retried_toolless = true;
            req.tools.clear();
            send(tx, sse_error(TOOLLESS_NOTICE)).await?;
            continue;
        }
        total.input += turn.input;
        total.output += turn.output;
        total.cache_write += turn.cache_write;
        total.cache_read += turn.cache_read;
        if let Some(c) = turn.cost_usd {
            total.cost_usd = Some(total.cost_usd.unwrap_or(0.0) + c);
        }
        final_stop = stop;
        end.stop = stop;
        end.total = total;

        let had_text = !text.is_empty();
        let thinking_chars = thinking.chars().count();
        // Build + persist this assistant message (thinking, text, tool_use blocks) — even a
        // partial one when the client aborted, so a stopped reply isn't lost on reload.
        let mut blocks: Vec<Block> = Vec::new();
        let turn_text = text.clone();
        if !thinking.is_empty() {
            blocks.push(Block::Thinking { text: thinking, signature });
        }
        if !text.is_empty() {
            blocks.push(Block::Text { text });
        }
        for (id, name, input) in &tool_uses {
            blocks.push(Block::ToolUse { id: id.clone(), name: name.clone(), input: input.clone() });
        }
        if !blocks.is_empty() {
            persist(&pool, conversation_id, "assistant", &blocks, turn, &origin).await;
            // Append to the working history so the next turn sees this turn's tool_use.
            req.messages.push(Msg { role: Role::Assistant, blocks: blocks.clone() });
            tx.turn_end(TurnEnd {
                text: &turn_text,
                thinking_chars,
                tool_calls: tool_uses.len(),
                usage: turn,
            })
            .await;
        }
        if client_gone {
            // A persisted tool_use must never dangle without its tool_result (providers
            // reject the history on the next run) — record the calls as cancelled.
            persist_cancelled_tools(&pool, conversation_id, &tool_uses, &origin).await;
            return Err(());
        }

        // Surface a refusal or a mid-generation cutoff that produced nothing, so the user isn't
        // left staring at an empty turn.
        if !errored {
            if matches!(stop, StopReason::Refusal) {
                send(tx, sse_error("The model declined to answer (content filter / refusal).")).await?;
            } else if matches!(stop, StopReason::MaxTokens) && !had_text && tool_uses.is_empty() {
                send(tx, sse_error("The reply hit the max-tokens limit before any output. Raise max tokens in agent settings.")).await?;
            }
        }

        // Decide whether to run tools and loop, or finish.
        let wants_tools = matches!(stop, StopReason::ToolUse) || !tool_uses.is_empty();
        let tools_offered = !req.tools.is_empty();
        // The chat's spend limit ends the run before another paid turn starts.
        let over = limits.exceeded(&total);
        let will_dispatch = wants_tools
            && !errored
            && tools.has_tools()
            && tools_offered
            && iter < max_tool_rounds
            && over.is_none();
        if !will_dispatch {
            let cancelled = cancelled_blocks(&tool_uses);
            if !cancelled.is_empty() {
                persist(&pool, conversation_id, "tool", &cancelled, Default::default(), &origin)
                    .await;
            }
            if let Some(notice) = over.filter(|_| wants_tools && !errored) {
                send(tx, sse_error(&notice)).await?;
                end.error = Some(notice);
                break;
            }
            // Cap reached with the model still calling tools: cutting here leaves the user a
            // half-written answer. Spend one more turn with the tools withdrawn so the run
            // ends on a conclusion drawn from what was actually gathered.
            if wants_tools && !errored && tools_offered && iter >= max_tool_rounds {
                send(tx, sse_error(TOOL_LIMIT_NOTICE)).await?;
                req.tools.clear();
                let mut blocks = cancelled;
                blocks.push(Block::Text { text: WRAP_UP.into() });
                req.messages.push(Msg { role: Role::User, blocks });
                iter += 1;
                end.rounds = iter;
                continue;
            }
            if errored {
                end.reason = EndReason::Failed;
            }
            break;
        }

        // Dispatch each tool call, stream the chip (with result), collect tool_result blocks.
        // On a client abort mid-dispatch, stop running further tools but still persist a
        // result row for every tool_use (pending ones as cancelled) so history stays paired.
        let mut result_blocks: Vec<Block> = Vec::new();
        let mut aborted = false;
        let mut repeated: Vec<String> = Vec::new();
        for (id, name, input) in &tool_uses {
            if !aborted && tx.is_stopped() {
                aborted = true;
            }
            if aborted {
                result_blocks.push(Block::ToolResult {
                    tool_use_id: id.clone(),
                    content: "[tool call was not run: the run ended first]".into(),
                    is_error: true,
                });
                continue;
            }
            // A call that already failed REPEAT_LIMIT times with these exact arguments is
            // answered from the log, before any confirm, and not counted again.
            let refused = refuse_repeat(&failures, name, input);
            // R5: a write waits for the user. The chip carries the exact call; nothing runs
            // until it is approved, and a decline is reported to the model as a refusal
            // rather than an error it should route around.
            let (output, is_error) = match tools.confirm_required(name, input) {
                _ if refused.is_some() => (refused.clone().unwrap_or_default(), true),
                Some(intent) => {
                    let pending = super::confirm::register(conversation_id, id);
                    if send(tx, sse_json("confirm", intent.to_json(id))).await.is_err() {
                        // Client gone: the user can no longer answer, so the write does not
                        // happen. Persist a paired result and stop.
                        aborted = true;
                        (
                            super::confirm::declined_message(
                                &intent,
                                super::confirm::Decision::TimedOut,
                            ),
                            true,
                        )
                    } else {
                        let decided = tokio::select! {
                            biased;
                            _ = tx.stopped() => None,
                            d = pending.wait_for(tx.confirm_wait()) => Some(d),
                        };
                        match decided {
                            // Stopped while the user had not answered: nothing was written.
                            None => {
                                aborted = true;
                                (STOPPED_RESULT.to_string(), true)
                            }
                            Some(super::confirm::Decision::Approved) => {
                                call_unless_stopped(tx, &tools, &state, name, input, &mut aborted).await
                            }
                            // A refusal and a timeout are told apart: reported as one, the
                            // model reads a decision as a failed request and retries it.
                            Some(d) => (super::confirm::declined_message(&intent, d), true),
                        }
                    }
                }
                None => call_unless_stopped(tx, &tools, &state, name, input, &mut aborted).await,
            };
            let output = match &tools.ext {
                Some(e) => e.after_call(&state, name, id, input, output, is_error).await,
                None => output,
            };
            if send(
                tx,
                sse_json(
                    "tool",
                    json!({
                        "id": id,
                        "name": name,
                        "input": input,
                        "result": truncate_for_ui(&output),
                        "is_error": is_error,
                    }),
                ),
            )
            .await
            .is_err()
            {
                aborted = true;
            }
            if is_error && refused.is_none() && note_failure(&mut failures, name, input, &output) {
                repeated.push(name.clone());
            }
            result_blocks.push(Block::ToolResult {
                tool_use_id: id.clone(),
                content: output,
                is_error,
            });
        }
        // Tool results are delivered on a user-role turn (both wire formats expect this).
        // Persisted in full (the transcript, the UI and the export show what the tool really
        // said); capped on the way to the model.
        persist(&pool, conversation_id, "tool", &result_blocks, Default::default(), &origin).await;
        if aborted {
            return Err(());
        }
        let catalog: std::collections::HashSet<String> = tool_uses
            .iter()
            .filter(|(_, name, _)| name == "otw_catalog")
            .map(|(id, ..)| id.clone())
            .collect();
        let mut blocks = cap_blocks(result_blocks, &catalog);
        if !repeated.is_empty() {
            // Rides on the results turn, to the model only: the transcript keeps what the
            // tools said.
            repeated.dedup();
            blocks.push(Block::Text { text: format!("{REPEATED_FAILURE} ({})", repeated.join(", ")) });
        }
        iter += 1;
        end.rounds = iter;
        if rounds_left_warning(&mut warned_rounds_left, iter, max_tool_rounds) {
            blocks.push(Block::Text { text: ROUNDS_LEFT_WARNING.into() });
        }
        req.messages.push(Msg { role: Role::User, blocks });
        if let Boundary::Park = tx.boundary(iter, &turn, &mut req).await {
            end.reason = EndReason::Parked;
            return Ok(());
        }
        // …then loop for the next assistant turn.
    }

    send(
        tx,
        sse_json(
            "done",
            json!({
                "stop": stop_label(final_stop),
                "input_tokens": total.input,
                "output_tokens": total.output,
                "cache_write_tokens": total.cache_write,
                "cache_read_tokens": total.cache_read,
                "cost_usd": total.cost_usd,
            }),
        ),
    )
    .await?;
    Ok(())
}

/// Hard cap on a single tool result, applied the moment it enters the history and again when
/// history is rebuilt from the database, so the value the model sees never depends on where
/// the message sits. Position-dependent trimming happens on top of this (see
/// [`trim_old_tool_results`]) — this one is the ceiling nothing gets past.
///
/// An unpicked series endpoint can return megabytes; before this, that whole payload was
/// re-sent on every remaining round of the run and again on the next run. 24 000 characters
/// is roughly 6k tokens: enough for any answer worth reading in one pass, and the note tells
/// the model how to get a narrower slice instead of a longer one.
pub(crate) const TOOL_RESULT_HARD_CAP: usize = 24_000;

/// The ceiling for an `otw_catalog` result. A body schema is asked for on purpose, right
/// before a write, and a cut one is worse than none (the engine `Settings` is ~35 KB, and
/// truncated it lost its `required` list, so the agent fetched it again and again).
/// Bounded by the catalog itself, unlike a data response.
pub(crate) const CATALOG_RESULT_CAP: usize = 64_000;

/// Ids of the `otw_catalog` calls among `blocks`, added to `into`.
pub(crate) fn note_catalog_calls(blocks: &[Block], into: &mut std::collections::HashSet<String>) {
    for b in blocks {
        if let Block::ToolUse { id, name, .. } = b {
            if name == "otw_catalog" {
                into.insert(id.clone());
            }
        }
    }
}

/// Apply the ceiling to every tool result in a message; results of the `catalog` calls get
/// [`CATALOG_RESULT_CAP`].
pub(crate) fn cap_blocks(
    blocks: Vec<Block>,
    catalog: &std::collections::HashSet<String>,
) -> Vec<Block> {
    blocks
        .into_iter()
        .map(|b| match b {
            Block::ToolResult { tool_use_id, content, is_error } => {
                let cap = if catalog.contains(&tool_use_id) {
                    CATALOG_RESULT_CAP
                } else {
                    TOOL_RESULT_HARD_CAP
                };
                Block::ToolResult { content: cap_at(&content, cap), tool_use_id, is_error }
            }
            other => other,
        })
        .collect()
}

/// Apply that ceiling. Deterministic in the content alone: same input, same output, whichever
/// turn it is — which is what keeps the cached prompt prefix stable across tool rounds.
#[cfg(test)]
pub(crate) fn cap_tool_result(content: &str) -> String {
    cap_at(content, TOOL_RESULT_HARD_CAP)
}

fn cap_at(content: &str, cap: usize) -> String {
    if content.len() <= cap {
        return content.to_string();
    }
    let dropped = content.len() - cap;
    format!(
        "{}\n[truncated: {dropped} more characters. Call the tool again: pass view=\"summary\" \
         (where the endpoint has one) or pick: [...] to select the fields you need, or \"head\" \
         to cap the arrays.]",
        super::truncate(content, cap)
    )
}

/// Messages left untouched at the tail of the history (roughly the last two rounds): the
/// results the model is actually working from right now.
const VERBATIM_TAIL: usize = 4;
/// How much of an older tool result survives. A module catalog is ~11 000 characters and a
/// bars page is longer; keeping the head is enough to remember what the call returned.
const OLD_TOOL_RESULT_CAP: usize = 1500;

/// Trim tool payloads outside the recent tail, in place. Only what goes over the wire is
/// affected — the persisted transcript keeps every result in full, so the UI and the export
/// still show what the tool really said.
///
/// An `otw_catalog` result is reduced to its endpoint lines instead of its head: a head cut
/// kept the first endpoints and dropped the rest, so the model believed the later ones did
/// not exist and listed the module again, round after round.
fn trim_old_tool_results(msgs: &mut [Msg]) {
    let catalog_calls: std::collections::HashSet<String> = msgs
        .iter()
        .flat_map(|m| &m.blocks)
        .filter_map(|b| match b {
            Block::ToolUse { id, name, .. } if name == "otw_catalog" => Some(id.clone()),
            _ => None,
        })
        .collect();
    let cut = msgs.len().saturating_sub(VERBATIM_TAIL);
    for m in msgs[..cut].iter_mut() {
        for b in m.blocks.iter_mut() {
            let Block::ToolResult { tool_use_id, content, .. } = b else { continue };
            if content.len() <= OLD_TOOL_RESULT_CAP {
                continue;
            }
            if catalog_calls.contains(tool_use_id.as_str()) {
                let compact = crate::mcp::compact_catalog(content);
                if !compact.is_empty() {
                    *content = format!(
                        "{compact}[earlier otw_catalog result, reduced to its endpoints. Call \
                         otw_catalog with \"endpoint\" for one body schema, or with the module \
                         for the descriptions.]"
                    );
                    continue;
                }
            }
            let dropped = content.len() - OLD_TOOL_RESULT_CAP;
            *content = format!(
                "{}\n[trimmed: {dropped} more characters of an earlier tool result. Call the \
                 tool again if you need the rest.]",
                super::truncate(content, OLD_TOOL_RESULT_CAP)
            );
        }
    }
}

/// Errored results for tool calls that were never dispatched, so the history stays
/// well-formed (every tool_use paired with a tool_result — providers reject it otherwise).
fn cancelled_blocks(tool_uses: &[(String, String, serde_json::Value)]) -> Vec<Block> {
    tool_uses
        .iter()
        .map(|(id, ..)| Block::ToolResult {
            tool_use_id: id.clone(),
            content: "[tool call was not run: the run ended first]".into(),
            is_error: true,
        })
        .collect()
}

/// Persist those cancelled results. No-op when there are none.
async fn persist_cancelled_tools(
    pool: &PgPool,
    conversation_id: Uuid,
    tool_uses: &[(String, String, serde_json::Value)],
    origin: &otw_store::agent::MsgOrigin,
) {
    if tool_uses.is_empty() {
        return;
    }
    persist(
        pool,
        conversation_id,
        "tool",
        &cancelled_blocks(tool_uses),
        Default::default(),
        origin,
    )
    .await;
}

async fn persist(
    pool: &PgPool,
    conversation_id: Uuid,
    role: &str,
    blocks: &[Block],
    tokens: otw_store::agent::MsgTokens,
    origin: &otw_store::agent::MsgOrigin,
) {
    let content = serde_json::to_value(blocks).unwrap_or_else(|_| json!([]));
    if let Err(e) = agent::add_message(pool, conversation_id, role, &content, tokens, origin).await
    {
        tracing::error!("agent: persisting {role} message failed: {e:#}");
    }
}

/// Send one frame; `Err(())` means the consumer hung up.
async fn send(tx: &dyn RunHost, f: Frame) -> Result<(), ()> {
    tx.send(f).await
}

/// Run one tool call, unless the host stops the run first: then the call is dropped where it
/// stands, `aborted` is set and the result says so.
async fn call_unless_stopped(
    tx: &dyn RunHost,
    tools: &ToolContext,
    state: &AppState,
    name: &str,
    input: &serde_json::Value,
    aborted: &mut bool,
) -> (String, bool) {
    tokio::select! {
        biased;
        _ = tx.stopped() => {
            *aborted = true;
            (STOPPED_RESULT.to_string(), true)
        }
        r = tools.call(state, name, input) => r,
    }
}

fn sse_json(event: &'static str, data: serde_json::Value) -> Frame {
    Frame { event, data }
}

fn sse_error(msg: &str) -> Frame {
    sse_json("error", json!({ "message": msg }))
}

fn stop_label(stop: StopReason) -> &'static str {
    match stop {
        StopReason::EndTurn => "end_turn",
        StopReason::ToolUse => "tool_use",
        StopReason::MaxTokens => "max_tokens",
        StopReason::Refusal => "refusal",
        StopReason::Other => "other",
    }
}

/// Keep tool-result payloads sent to the UI bounded (the full result still goes to the model).
fn truncate_for_ui(s: &str) -> String {
    const MAX: usize = 4000;
    super::truncate(s, MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two concurrent claims on one conversation: the second must simply say no. It used to
    /// self-deadlock instead (a guard built eagerly inside the locked expression, dropped
    /// while the lock was still held), which parked the thread holding the mutex forever and
    /// took every later request down with it. If this test ever hangs, that is back.
    #[test]
    fn second_claim_is_refused_without_deadlocking() {
        let conv = Uuid::new_v4();
        let first = RunGuard::acquire(conv).expect("first claim");
        assert!(RunGuard::acquire(conv).is_none(), "a second run must be refused");
        assert!(RunGuard::acquire(conv).is_none(), "and stay refused");
        drop(first);
        // Released: the conversation is claimable again.
        assert!(RunGuard::acquire(conv).is_some());
    }

    /// Only the tail keeps its payloads; older ones shrink to a head plus a note saying how to
    /// get the rest. The transcript is untouched — this is a wire-format economy, not history
    /// rewriting.
    #[test]
    fn old_tool_results_are_trimmed_but_the_tail_is_not() {
        let big = "x".repeat(20_000);
        let result = |s: &str| Msg {
            role: Role::User,
            blocks: vec![Block::ToolResult {
                tool_use_id: "t".into(),
                content: s.to_string(),
                is_error: false,
            }],
        };
        let mut msgs: Vec<Msg> = (0..6).map(|_| result(&big)).collect();
        trim_old_tool_results(&mut msgs);
        let len = |m: &Msg| match &m.blocks[0] {
            Block::ToolResult { content, .. } => content.len(),
            _ => unreachable!(),
        };
        assert!(len(&msgs[0]) < OLD_TOOL_RESULT_CAP + 200, "old result not trimmed");
        assert!(len(&msgs[1]) < OLD_TOOL_RESULT_CAP + 200);
        for m in &msgs[2..] {
            assert_eq!(len(m), big.len(), "the recent tail must stay verbatim");
        }
    }

    /// An old catalog listing keeps every endpoint line, not the first 1500 characters.
    #[test]
    fn old_catalog_results_keep_their_endpoint_list() {
        let listing = crate::mcp::agent_catalog(&serde_json::json!({ "editor": "rwd" }), Some("editor"));
        assert!(listing.len() > OLD_TOOL_RESULT_CAP);
        let mut msgs = vec![
            Msg {
                role: Role::Assistant,
                blocks: vec![Block::ToolUse {
                    id: "c".into(),
                    name: "otw_catalog".into(),
                    input: serde_json::json!({ "module": "editor" }),
                }],
            },
            Msg {
                role: Role::User,
                blocks: vec![Block::ToolResult {
                    tool_use_id: "c".into(),
                    content: listing.clone(),
                    is_error: false,
                }],
            },
        ];
        msgs.extend((0..VERBATIM_TAIL).map(|_| Msg { role: Role::User, blocks: vec![] }));
        trim_old_tool_results(&mut msgs);
        let Block::ToolResult { content, .. } = &msgs[1].blocks[0] else { unreachable!() };
        assert!(content.len() < listing.len());
        assert!(content.contains("POST /api/documents/{id}/versions/{vid}/restore"), "{content}");
        assert!(content.contains("reduced to its endpoints"));
    }

    /// A catalog result passes the data cap: a body schema is worth nothing cut.
    #[test]
    fn catalog_results_get_their_own_ceiling() {
        let schema = "s".repeat(TOOL_RESULT_HARD_CAP + 10_000);
        let result = |id: &str| Block::ToolResult {
            tool_use_id: id.into(),
            content: schema.clone(),
            is_error: false,
        };
        let catalog: std::collections::HashSet<String> = ["cat".to_string()].into();
        let capped = cap_blocks(vec![result("cat"), result("data")], &catalog);
        let len = |b: &Block| match b {
            Block::ToolResult { content, .. } => content.len(),
            _ => unreachable!(),
        };
        assert_eq!(len(&capped[0]), schema.len());
        assert!(len(&capped[1]) < schema.len());
    }

    /// The hard cap depends on the content and nothing else — not on the turn, not on the
    /// message's position. That is what lets a cached prompt prefix survive a tool loop: the
    /// same result has to serialize to the same bytes every round.
    #[test]
    fn the_hard_cap_is_deterministic_and_says_how_to_get_less() {
        let huge = "y".repeat(TOOL_RESULT_HARD_CAP * 3);
        let once = cap_tool_result(&huge);
        assert_eq!(once, cap_tool_result(&huge), "same input, same bytes");
        assert!(once.len() < huge.len());
        assert!(once.contains("pick"), "the note must name the way out: {once:.120}");
        // Under the cap, nothing is touched at all.
        let small = "small result";
        assert_eq!(cap_tool_result(small), small);
    }

    #[test]
    fn the_second_identical_failure_trips_the_guard_once() {
        let mut log = FailureLog::new();
        let a = json!({ "path": "/api/backtest/run", "body": { "x": 1 } });
        let b = json!({ "path": "/api/backtest/run", "body": { "x": 2 } });
        assert!(!note_failure(&mut log, "otw_write", &a, "e"));
        assert!(!note_failure(&mut log, "otw_write", &b, "e"), "other args are another call");
        assert!(!note_failure(&mut log, "otw_read", &a, "e"), "another tool is another call");
        assert!(note_failure(&mut log, "otw_write", &a, "e"), "second identical failure");
        assert!(!note_failure(&mut log, "otw_write", &a, "e"), "said once, not on every retry");
        assert!(REPEATED_FAILURE.contains("same call failed twice; change the approach or ask"));
    }

    /// Audit AGENT_MACD_RUN2 #2: the fourth identical call is answered from the log with the
    /// last error's first line, whichever round it comes in; other arguments still go out.
    #[test]
    fn a_call_failed_three_times_is_not_sent_again() {
        let mut log = FailureLog::new();
        let a = json!({ "method": "POST", "path": "/api/histdata/resolve" });
        let b = json!({ "method": "POST", "path": "/api/histdata/resolve", "body": { "ticker": "AAPL" } });
        let err = "HTTP 400 Bad Request: invalid body\nFields (* required):";
        for _ in 0..2 {
            note_failure(&mut log, "otw_write", &a, err);
            assert_eq!(refuse_repeat(&log, "otw_write", &a), None, "two failures still dispatch");
        }
        note_failure(&mut log, "otw_write", &a, err);
        assert_eq!(
            refuse_repeat(&log, "otw_write", &a).as_deref(),
            Some("this exact call failed 3 times and was not sent again: HTTP 400 Bad Request: invalid body; change the arguments or stop")
        );
        assert_eq!(refuse_repeat(&log, "otw_write", &b), None, "other arguments are another call");
        assert_eq!(refuse_repeat(&log, "otw_read", &a), None, "another tool is another call");
    }

    #[test]
    fn tool_rounds_default_clamp_and_warning() {
        assert_eq!(tool_rounds(None), 40);
        assert_eq!(tool_rounds(Some(1)), 5);
        assert_eq!(tool_rounds(Some(500)), 200);
        assert_eq!(tool_rounds(Some(60)), 60);
        let mut warned = false;
        assert!(!rounds_left_warning(&mut warned, 34, 40));
        assert!(rounds_left_warning(&mut warned, 35, 40), "5 rounds left");
        assert!(!rounds_left_warning(&mut warned, 36, 40), "said once");
        let mut warned = false;
        assert!(!rounds_left_warning(&mut warned, 1, 5), "a cap of 5 has no warning to give");
    }

    #[test]
    fn the_cap_note_names_the_summary_view() {
        let capped = cap_tool_result(&"y".repeat(TOOL_RESULT_HARD_CAP + 10));
        assert!(capped.contains("view=\"summary\" (where the endpoint has one) or pick: [...]"), "{capped:.200}");
    }

    /// The cap applies to tool results only; text and tool_use blocks pass through.
    #[test]
    fn capping_a_message_leaves_other_blocks_alone() {
        let blocks = vec![
            Block::Text { text: "keep me".into() },
            Block::ToolResult {
                tool_use_id: "t".into(),
                content: "z".repeat(TOOL_RESULT_HARD_CAP * 2),
                is_error: false,
            },
        ];
        let capped = cap_blocks(blocks, &Default::default());
        match &capped[0] {
            Block::Text { text } => assert_eq!(text, "keep me"),
            other => panic!("text block was rewritten: {other:?}"),
        }
        match &capped[1] {
            Block::ToolResult { content, .. } => {
                assert!(content.len() < TOOL_RESULT_HARD_CAP * 2)
            }
            other => panic!("expected a tool result: {other:?}"),
        }
    }
}
