//! The agent of a Lab study: detached runs of the one agent loop (`crate::agent::run`), driven
//! through its host and tool seams.
//!
//! A run is a `lab_runs` row (action `agent`) with its `lab_agent_runs` row and its own agent
//! conversation (kind `lab`). It runs in its own task, so it outlives the request that started
//! it and any page watching it; what it does is persisted as events and broadcast to whoever
//! streams them. A run is driven in segments: a segment is one call of the loop, ended by the
//! model, a pause at a round boundary, a stop, or an error. Resume starts a new segment from
//! the stored messages, so the conversation is the whole resume state.

pub mod creators;
pub mod host;
pub mod notes;
pub mod offload;
pub mod prompt;
pub mod settings;
pub mod subagents;
pub mod tools;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{json, Value};
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use otw_store::lab_agent::{self as store, AgentRun};

use crate::agent::provider::Block;
use crate::agent::run::{EndReason, RunEnd};
use crate::{ApiError, AppState};

pub use settings::Settings;

/// The actor of a main run's rows.
pub const ACTOR: &str = "agent";
/// The actor of a sub-agent run's rows.
pub const SUB_ACTOR: &str = "subagent";

/// Who drives a segment: the study's main agent, or one of its sub-agents.
#[derive(Clone)]
pub enum Role {
    Main,
    Sub(Arc<subagents::SubRun>),
}

impl Role {
    pub fn actor(&self) -> &'static str {
        match self {
            Role::Main => ACTOR,
            Role::Sub(_) => SUB_ACTOR,
        }
    }

    pub fn is_sub(&self) -> bool {
        matches!(self, Role::Sub(_))
    }
}

/// Events a slow stream may fall behind by before it re-reads the table.
const BROADCAST: usize = 1024;

// ── Events ───────────────────────────────────────────────────────────────────

/// One event of a run's feed. `id` is `None` for the ones only streamed (`delta`,
/// `thinking`, the final `status` of a replay).
#[derive(Debug, Clone)]
pub struct LiveEvent {
    pub id: Option<i64>,
    pub run_id: Uuid,
    pub kind: &'static str,
    pub at: String,
    pub data: Value,
}

impl LiveEvent {
    /// The envelope every stream frame and every row of the events page carries.
    pub fn envelope(&self) -> Value {
        json!({ "id": self.id, "run_id": self.run_id, "kind": self.kind, "at": self.at, "data": self.data })
    }

    /// The name the stream sends it under. `error` is reserved by the live socket (a refused
    /// subscription), so a run's error goes out as `run_error`.
    pub fn stream_name(&self) -> &'static str {
        if self.kind == "error" { "run_error" } else { self.kind }
    }

    /// A stored row as a live event.
    pub fn from_row(e: &store::Event) -> Self {
        Self { id: Some(e.id), run_id: e.run_id, kind: static_kind(&e.kind), at: rfc3339(e.created_at), data: e.data.clone() }
    }
}

/// The kinds a run emits, as static names for the stream.
const KINDS: &[&str] = &[
    "status", "turn", "delta", "thinking", "tool", "confirm", "action_run", "table", "piece", "link",
    "untracked_creation", "notes", "compaction", "usage", "subagent", "error", "done", "user", "resync",
];

fn static_kind(k: &str) -> &'static str {
    KINDS.iter().find(|s| **s == k).copied().unwrap_or("event")
}

pub fn rfc3339(t: time::OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

// ── Registry of live runs ────────────────────────────────────────────────────

/// A run that has a task right now, by root run id.
pub struct RunHandle {
    pub root: Uuid,
    pub study_id: Uuid,
    pub conversation_id: Uuid,
    pub cancel: CancellationToken,
    pause: AtomicBool,
    steer: Mutex<Vec<String>>,
    pub tx: broadcast::Sender<LiveEvent>,
    /// `pausing` or `stopping` while it is asked and not done yet.
    transient: Mutex<Option<&'static str>>,
    /// Write confirmations waiting for the user.
    waiting: AtomicUsize,
    /// Sub-agent tasks of this tree that have not ended yet.
    children: AtomicUsize,
    children_idle: tokio::sync::Notify,
}

impl RunHandle {
    fn new(root: Uuid, study_id: Uuid, conversation_id: Uuid) -> Self {
        let (tx, _) = broadcast::channel(BROADCAST);
        Self {
            root,
            study_id,
            conversation_id,
            cancel: CancellationToken::new(),
            pause: AtomicBool::new(false),
            steer: Mutex::new(Vec::new()),
            tx,
            transient: Mutex::new(None),
            waiting: AtomicUsize::new(0),
            children: AtomicUsize::new(0),
            children_idle: tokio::sync::Notify::new(),
        }
    }

    /// A sub-agent task starts; the guard ends it, however the task ends.
    pub fn child_started(self: &Arc<Self>) -> ChildGuard {
        self.children.fetch_add(1, Ordering::SeqCst);
        ChildGuard(self.clone())
    }

    /// Wait until every sub-agent task of the tree has ended.
    pub async fn children_done(&self) {
        loop {
            let idle = self.children_idle.notified();
            if self.children.load(Ordering::SeqCst) == 0 {
                return;
            }
            idle.await;
        }
    }

    /// Park at the next round boundary.
    pub fn ask_pause(&self) {
        self.pause.store(true, Ordering::SeqCst);
        *self.transient.lock().unwrap_or_else(|e| e.into_inner()) = Some("pausing");
    }

    pub fn pause_asked(&self) -> bool {
        self.pause.load(Ordering::SeqCst)
    }

    pub fn take_steer(&self) -> Vec<String> {
        std::mem::take(&mut *self.steer.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub fn is_waiting(&self) -> bool {
        self.waiting.load(Ordering::SeqCst) > 0
    }

    pub fn set_waiting(&self, on: bool) {
        if on {
            self.waiting.fetch_add(1, Ordering::SeqCst);
        } else {
            if self.waiting.load(Ordering::SeqCst) > 0 {
                self.waiting.fetch_sub(1, Ordering::SeqCst);
            }
        }
    }

    fn transient(&self) -> Option<&'static str> {
        *self.transient.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Ends a sub-agent task's count on its root's handle.
pub struct ChildGuard(Arc<RunHandle>);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.0.children.fetch_sub(1, Ordering::SeqCst) == 1 {
            self.0.children_idle.notify_waiters();
        }
    }
}

fn runs() -> &'static Mutex<HashMap<Uuid, Arc<RunHandle>>> {
    static RUNS: OnceLock<Mutex<HashMap<Uuid, Arc<RunHandle>>>> = OnceLock::new();
    RUNS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The live handle of a root run, if it has a task now.
pub fn live(root: Uuid) -> Option<Arc<RunHandle>> {
    runs().lock().unwrap_or_else(|e| e.into_inner()).get(&root).cloned()
}

/// A study's live root run.
pub fn live_in_study(study_id: Uuid) -> Option<Arc<RunHandle>> {
    runs().lock().unwrap_or_else(|e| e.into_inner()).values().find(|h| h.study_id == study_id).cloned()
}

/// Register a handle; `None` when the run already has one.
fn claim(root: Uuid, study_id: Uuid, conversation_id: Uuid) -> Option<Arc<RunHandle>> {
    let mut map = runs().lock().unwrap_or_else(|e| e.into_inner());
    if map.contains_key(&root) {
        return None;
    }
    let h = Arc::new(RunHandle::new(root, study_id, conversation_id));
    map.insert(root, h.clone());
    Some(h)
}

fn release(root: Uuid) {
    runs().lock().unwrap_or_else(|e| e.into_inner()).remove(&root);
}

/// Persists and broadcasts the events of one run.
pub struct Emitter {
    pub state: AppState,
    pub root: Uuid,
    pub run: Uuid,
    pub handle: Arc<RunHandle>,
}

impl Emitter {
    /// Store the event, then broadcast it with its id. A failed store is logged and the
    /// event is still broadcast, without an id.
    pub async fn persist(&self, kind: &'static str, data: Value) -> Option<i64> {
        let (id, at) = match store::insert_event(&self.state.pool, self.root, self.run, kind, &data).await {
            Ok((id, at)) => (Some(id), rfc3339(at)),
            Err(e) => {
                tracing::warn!("lab agent: storing a {kind} event failed: {e:#}");
                (None, rfc3339(time::OffsetDateTime::now_utc()))
            }
        };
        let _ = self.handle.tx.send(LiveEvent { id, run_id: self.run, kind, at, data });
        id
    }

    /// Broadcast an event that is not stored (text and thinking deltas).
    pub fn ephemeral(&self, kind: &'static str, data: Value) {
        let at = rfc3339(time::OffsetDateTime::now_utc());
        let _ = self.handle.tx.send(LiveEvent { id: None, run_id: self.run, kind, at, data });
    }
}

/// Store a status change of a run that has no task (stop of a paused run, a restart).
async fn status_event(state: &AppState, root: Uuid, run: Uuid, status: &str, reason: Option<&str>) {
    let data = json!({ "status": status, "reason": reason, "waiting": false });
    if let Err(e) = store::insert_event(&state.pool, root, run, "status", &data).await {
        tracing::warn!("lab agent: storing a status event failed: {e:#}");
    }
}

// ── Status ───────────────────────────────────────────────────────────────────

/// The status the API reports: the stored one, or `pausing`/`stopping` while asked; and
/// whether a write confirmation waits for the user.
pub fn status_of(run: &AgentRun) -> (String, bool) {
    match live(run.root_run_id) {
        // A sub-agent goes on while its root is pausing: only a stop reaches it.
        Some(h) if run.status == "running" && run.role == "subagent" => {
            (h.transient().filter(|t| *t == "stopping").unwrap_or("running").to_string(), false)
        }
        Some(h) if run.status == "running" => {
            (h.transient().unwrap_or("running").to_string(), h.is_waiting())
        }
        _ => (run.status.clone(), false),
    }
}

/// A study's agent status for the study list: its latest main run's status, `waiting` when a
/// confirmation is pending, `None` without any run.
pub async fn study_status(state: &AppState, study_id: Uuid) -> Result<Option<String>, ApiError> {
    let runs = store::list_main_runs(&state.pool, study_id).await?;
    Ok(runs.first().map(|r| match status_of(r) {
        (_, true) => "waiting".to_string(),
        (s, false) => s,
    }))
}

// ── Pages ────────────────────────────────────────────────────────────────────

/// The study's `Notes` page, made in its Editor folder when missing.
pub async fn notes_page(state: &AppState, study: &otw_store::lab::Study, goal: &str) -> Result<Uuid, ApiError> {
    let (notes, _) = store::pages(&state.pool, study.id).await?;
    if let Some(id) = notes {
        if otw_store::documents::get(&state.pool, id).await?.is_some() {
            return Ok(id);
        }
    }
    let folder = crate::lab_api::study_folder(state, study).await?;
    let doc = otw_store::documents::create(&state.pool, Some(folder), "page", "Notes").await?;
    otw_store::documents::update(&state.pool, doc.id, None, Some(&notes::template(goal)), None).await?;
    store::set_notes_page(&state.pool, study.id, doc.id).await?;
    Ok(doc.id)
}

/// The study's `Report` page, made in its Editor folder when missing.
pub async fn report_page(state: &AppState, study: &otw_store::lab::Study) -> Result<Uuid, ApiError> {
    let (_, report) = store::pages(&state.pool, study.id).await?;
    if let Some(id) = report {
        if otw_store::documents::get(&state.pool, id).await?.is_some() {
            return Ok(id);
        }
    }
    let folder = crate::lab_api::study_folder(state, study).await?;
    let doc = otw_store::documents::create(&state.pool, Some(folder), "page", "Report").await?;
    store::set_report_page(&state.pool, study.id, doc.id).await?;
    Ok(doc.id)
}

/// The notes as markdown, now.
pub async fn notes_md(state: &AppState, doc_id: Uuid) -> Result<String, ApiError> {
    let doc = otw_store::documents::get(&state.pool, doc_id).await?;
    Ok(doc.and_then(|d| d.content).map(|c| notes::doc_to_md(&c)).unwrap_or_default())
}

/// Set the Goal section of the notes to `goal`.
async fn write_goal(state: &AppState, doc_id: Uuid, goal: &str) -> Result<(), ApiError> {
    let doc = otw_store::documents::get(&state.pool, doc_id).await?;
    let content = doc.and_then(|d| d.content).unwrap_or_else(|| json!({ "type": "doc", "content": [] }));
    let next = notes::write_section_plain(&content, "Goal", goal);
    otw_store::documents::update(&state.pool, doc_id, None, Some(&next), None).await?;
    Ok(())
}

// ── Conversation ─────────────────────────────────────────────────────────────

fn origin() -> otw_store::agent::MsgOrigin {
    otw_store::agent::MsgOrigin { source: Some("lab".into()), ..Default::default() }
}

/// Store a user row in the run's conversation.
pub async fn add_user_row(state: &AppState, conversation_id: Uuid, text: &str) -> Result<(), ApiError> {
    let content = json!([{ "type": "text", "text": text }]);
    otw_store::agent::add_message(&state.pool, conversation_id, "user", &content, Default::default(), &origin()).await?;
    Ok(())
}

/// Apply the study's settings to the run's conversation: persona, token, external servers,
/// provider and model, limits, memory. Re-applied at every segment, so a change of the
/// settings reaches a resumed run. A sub-agent takes the `subagent` model, field by field
/// over the main one.
async fn apply_to_conversation(state: &AppState, conversation_id: Uuid, s: &Settings, sub: bool) -> Result<(), ApiError> {
    let pool = &state.pool;
    use otw_store::agent as ag;
    let persona = match s.persona_id {
        Some(id) => id,
        None => ag::default_agent(pool).await?.id,
    };
    ag::set_conversation_agent(pool, conversation_id, persona).await?;
    ag::set_conversation_token(pool, conversation_id, run_token(state, s).await?).await?;
    ag::set_conversation_servers(pool, conversation_id, s.mcp_server_ids.as_deref().unwrap_or(&[])).await?;
    let main = if sub { s.subagent_model() } else { s.main.clone().unwrap_or_default() };
    ag::set_conversation_model(pool, conversation_id, Some(main.provider_id), Some(main.model.as_deref().unwrap_or(""))).await?;
    ag::set_conversation_limits(pool, conversation_id, s.limit_output_tokens, s.limit_cost_usd).await?;
    ag::set_conversation_memory(pool, conversation_id, s.memory()).await?;
    Ok(())
}

/// The token a run reaches other modules with: the Lab research envelope (made when
/// missing), the user's token, or none, by the settings' `envelope`.
pub async fn run_token(state: &AppState, s: &Settings) -> Result<Option<Uuid>, ApiError> {
    Ok(match s.envelope() {
        "lab" => Some(crate::lab::envelope::token_id(state).await?),
        "token" => s.mcp_token_id,
        _ => None,
    })
}

/// The study's settings as stored (an unreadable object reads as the defaults: it was
/// checked when it was written).
pub async fn study_settings(state: &AppState, study_id: Uuid) -> Result<Settings, ApiError> {
    let raw = store::agent_settings(&state.pool, study_id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    Ok(Settings::parse(&raw).unwrap_or_default())
}

/// A stored tool call that never got its result (the process died mid-round) gets one, so
/// the history stays paired.
async fn pair_dangling(state: &AppState, conversation_id: Uuid) -> Result<(), ApiError> {
    let rows = otw_store::agent::list_messages(&state.pool, conversation_id).await?;
    let Some(last) = rows.last() else { return Ok(()) };
    if last.role != "assistant" {
        return Ok(());
    }
    let blocks: Vec<Block> = serde_json::from_value(last.content.clone()).unwrap_or_default();
    let results: Vec<Block> = blocks
        .iter()
        .filter_map(|b| match b {
            Block::ToolUse { id, .. } => Some(Block::ToolResult {
                tool_use_id: id.clone(),
                content: "[tool call was not run: the run was interrupted]".into(),
                is_error: true,
            }),
            _ => None,
        })
        .collect();
    if !results.is_empty() {
        let content = serde_json::to_value(&results).unwrap_or_else(|_| json!([]));
        otw_store::agent::add_message(&state.pool, conversation_id, "tool", &content, Default::default(), &origin()).await?;
    }
    Ok(())
}

// ── Lifecycle ────────────────────────────────────────────────────────────────

/// Start the study's main agent run on `goal`. Refused while the study already has one that
/// is not finished (one main agent per study), on an archived study, and when no provider
/// resolves.
pub async fn start(state: &AppState, study_id: Uuid, goal: &str) -> Result<Uuid, ApiError> {
    let goal = goal.trim();
    if goal.is_empty() {
        return Err(ApiError::bad_request("goal is required"));
    }
    let study = otw_store::lab::get_study(&state.pool, study_id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    if study.status == "archived" {
        return Err(ApiError::conflict("this study is archived: unarchive it to run its agent"));
    }
    if store::open_main_run(&state.pool, study_id).await?.is_some() || live_in_study(study_id).is_some() {
        return Err(ApiError::conflict(
            "this study's agent already has a run that is not finished: resume it, or stop it first",
        ));
    }
    let settings = study_settings(state, study_id).await?;
    let pool = &state.pool;
    let persona = match settings.persona_id {
        Some(id) => id,
        None => otw_store::agent::default_agent(pool).await?.id,
    };
    // Same resolution the run will make, checked before anything is stored.
    check_provider(state, &settings, persona).await?;
    let title = format!("Lab {}: {}", study.code, crate::agent::truncate(goal, 60));
    let token = run_token(state, &settings).await?;
    let conv = otw_store::agent::create_lab_conversation(pool, persona, token, &title).await?;
    apply_to_conversation(state, conv.id, &settings, false).await?;
    let snapshot = settings.effective();
    let run_id = store::create_agent_run(
        pool,
        &store::NewAgentRun {
            study_id,
            actor: ACTOR,
            role: "main",
            goal,
            conversation_id: conv.id,
            settings: &snapshot,
            parent_run_id: None,
            root_run_id: None,
        },
    )
    .await?;
    otw_store::lab::touch_study(pool, study_id).await?;
    // The model the run will use, known before its first round: the run row and the first
    // status event carry it.
    let (provider_id, provider_label, model) = resolved_main(state, &settings, persona).await?;
    store::set_resolved(pool, run_id, &model, provider_id, &snapshot).await?;
    let notes_doc = notes_page(state, &study, goal).await?;
    write_goal(state, notes_doc, goal).await?;
    let notes = notes_md(state, notes_doc).await?;
    add_user_row(
        state,
        conv.id,
        &format!(
            "Goal: {goal}\n\nYour study notes (Editor page Notes, your working memory: keep them current \
             with lab_notes_write):\n\n{notes}"
        ),
    )
    .await?;
    let handle = claim(run_id, study_id, conv.id).ok_or_else(|| ApiError::conflict("this run is already live"))?;
    let em = Emitter { state: state.clone(), root: run_id, run: run_id, handle: handle.clone() };
    em.persist("status", json!({ "status": "running", "waiting": false, "model": model, "provider_label": provider_label })).await;
    spawn_segment(state.clone(), handle, run_id, None);
    Ok(run_id)
}

/// The provider and model a main run resolves to now, by the Agent module's rule.
async fn resolved_main(state: &AppState, s: &Settings, persona: Uuid) -> Result<(Option<Uuid>, Option<String>, String), ApiError> {
    use otw_store::agent as ag;
    let pool = &state.pool;
    let default = ag::default_agent(pool).await?;
    let agent = ag::get_agent(pool, persona).await?.unwrap_or_else(|| default.clone());
    crate::lab_agent_api::resolve_pair(state, s, &agent, &default, &s.main.clone().unwrap_or_default()).await
}

/// The provider a run would use resolves and is usable; the same messages as the chat's.
async fn check_provider(state: &AppState, s: &Settings, persona: Uuid) -> Result<(), ApiError> {
    use otw_store::agent as ag;
    let pool = &state.pool;
    let agent = ag::get_agent(pool, persona).await?.ok_or_else(|| ApiError::bad_request("persona not found"))?;
    let default = ag::default_agent(pool).await?;
    let main = s.main.clone().unwrap_or_default();
    let provider = main.provider_id.or(agent.provider_id).or(default.provider_id);
    let Some(provider) = provider else {
        return Err(ApiError::bad_request("no provider configured: add one in agent settings"));
    };
    let row = ag::get_provider(pool, provider).await?.ok_or_else(|| ApiError::bad_request("configured provider was deleted"))?;
    if !row.enabled {
        return Err(ApiError::bad_request("the configured provider is disabled"));
    }
    Ok(())
}

/// Resume a paused or interrupted run from its stored messages.
pub async fn resume(state: &AppState, run_id: Uuid) -> Result<(), ApiError> {
    let run = store::get_agent_run(&state.pool, run_id).await?.ok_or_else(|| ApiError::not_found("agent run not found"))?;
    if run.root_run_id != run.id {
        return Err(ApiError::bad_request("resume the root run of the study"));
    }
    if !matches!(run.status.as_str(), "paused" | "interrupted") {
        return Err(ApiError::conflict(&format!("this run is {}: only a paused or interrupted run resumes", run.status)));
    }
    continue_run(state, &run, None).await
}

/// The row a segment starts from, stored only once the interrupted round is closed (a spawn
/// of sub-agents completed from its children): a tool result must follow its call.
pub(crate) struct Deferred {
    text: String,
    /// The user's message, for its `user` event.
    message: Option<String>,
}

/// Start a new segment of `run`: pair what a crash left dangling, store the row the segment
/// starts from (the user's message, or a resume note with the notes), then go. An interrupted
/// spawn of sub-agents is completed from its children by the segment's task first.
async fn continue_run(state: &AppState, run: &AgentRun, message: Option<&str>) -> Result<(), ApiError> {
    let study = otw_store::lab::get_study(&state.pool, run.study_id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    if study.status == "archived" {
        return Err(ApiError::conflict("this study is archived: unarchive it to run its agent"));
    }
    let handle = claim(run.id, run.study_id, run.conversation_id).ok_or_else(|| ApiError::conflict("this run is already live"))?;
    let go = async {
        let spawn_pending = run.status == "interrupted" && subagents::dangling_spawn(state, run.conversation_id).await?;
        let em = Emitter { state: state.clone(), root: run.id, run: run.id, handle: handle.clone() };
        let row = match message {
            Some(text) => Deferred { text: text.to_string(), message: Some(text.to_string()) },
            None => {
                let notes_doc = notes_page(state, &study, &run.goal).await?;
                let notes = notes_md(state, notes_doc).await?;
                let now = rfc3339(time::OffsetDateTime::now_utc());
                Deferred {
                    text: format!("[resumed at {now}] Continue the goal: {}\n\nYour study notes:\n\n{notes}", run.goal),
                    message: None,
                }
            }
        };
        let deferred = if spawn_pending {
            Some(row)
        } else {
            pair_dangling(state, run.conversation_id).await?;
            store_row(state, &em, run.conversation_id, &row).await?;
            None
        };
        store::set_status(&state.pool, run.id, "running", None, None).await?;
        em.persist("status", json!({ "status": "running", "waiting": false })).await;
        Ok::<Option<Deferred>, ApiError>(deferred)
    };
    match go.await {
        Ok(deferred) => {
            spawn_segment(state.clone(), handle, run.id, deferred);
            Ok(())
        }
        Err(e) => {
            release(run.id);
            Err(e)
        }
    }
}

async fn store_row(state: &AppState, em: &Emitter, conversation_id: Uuid, row: &Deferred) -> Result<(), ApiError> {
    add_user_row(state, conversation_id, &row.text).await?;
    if let Some(text) = &row.message {
        em.persist("user", json!({ "run_id": em.run, "text": text })).await;
    }
    Ok(())
}

/// Ask a running run to park at its next round boundary (a turn and its tools complete).
pub async fn pause(state: &AppState, run_id: Uuid) -> Result<(), ApiError> {
    let run = store::get_agent_run(&state.pool, run_id).await?.ok_or_else(|| ApiError::not_found("agent run not found"))?;
    let Some(h) = live(run.root_run_id).filter(|_| run.status == "running" && run.root_run_id == run.id) else {
        return Err(ApiError::conflict("only a running root run can be paused"));
    };
    h.ask_pause();
    let em = Emitter { state: state.clone(), root: run.id, run: run.id, handle: h.clone() };
    em.persist("status", json!({ "status": "pausing", "waiting": h.is_waiting() })).await;
    Ok(())
}

/// Stop a run: a live one stops at once (pending tool calls are paired), a paused or
/// interrupted one is marked stopped. Answers the status it is now in.
pub async fn stop(state: &AppState, run_id: Uuid) -> Result<&'static str, ApiError> {
    let run = store::get_agent_run(&state.pool, run_id).await?.ok_or_else(|| ApiError::not_found("agent run not found"))?;
    if run.root_run_id != run.id {
        return Err(ApiError::bad_request("stop the root run of the study"));
    }
    if let Some(h) = live(run.id) {
        *h.transient.lock().unwrap_or_else(|e| e.into_inner()) = Some("stopping");
        let em = Emitter { state: state.clone(), root: run.id, run: run.id, handle: h.clone() };
        em.persist("status", json!({ "status": "stopping", "waiting": false })).await;
        h.cancel.cancel();
        return Ok("stopping");
    }
    match run.status.as_str() {
        "paused" | "interrupted" | "running" => {
            store::set_status(&state.pool, run.id, "stopped", None, None).await?;
            status_event(state, run.id, run.id, "stopped", Some("stopped by the user")).await;
            // Its sub-agents left unfinished by a restart stop with it.
            for child in store::stop_open_children(&state.pool, run.id).await? {
                status_event(state, run.id, child, "stopped", Some("stopped by the user")).await;
                subagents::status_note(state, child, "stopped").await;
            }
            Ok("stopped")
        }
        other => Err(ApiError::conflict(&format!("this run is already {other}"))),
    }
}

/// A message from the user: queued for the next round boundary while the run is live; on a
/// finished or paused run it is stored and the run goes on from it.
pub async fn message(state: &AppState, run_id: Uuid, text: &str) -> Result<Value, ApiError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ApiError::bad_request("text is required"));
    }
    let run = store::get_agent_run(&state.pool, run_id).await?.ok_or_else(|| ApiError::not_found("agent run not found"))?;
    if run.root_run_id != run.id {
        return Err(ApiError::bad_request("send messages to the root run of the study"));
    }
    if let Some(h) = live(run.id) {
        h.steer.lock().unwrap_or_else(|e| e.into_inner()).push(text.to_string());
        return Ok(json!({ "queued": true }));
    }
    if matches!(run.status.as_str(), "done" | "stopped" | "error" | "paused" | "interrupted") {
        if matches!(run.status.as_str(), "done" | "stopped" | "error") {
            if let Some(other) = store::open_main_run(&state.pool, run.study_id).await? {
                if other != run.id {
                    return Err(ApiError::conflict("another run of this study is not finished"));
                }
            }
        }
        continue_run(state, &run, Some(text)).await?;
        return Ok(json!({ "status": "running" }));
    }
    Err(ApiError::conflict(&format!("this run is {}", run.status)))
}

/// After a restart: runs whose task died with the process are `interrupted`. Resume is the
/// user's call.
pub async fn recover(state: &AppState) {
    match store::interrupt_running(&state.pool).await {
        Ok(rows) => {
            for (run, root) in rows {
                status_event(state, root, run, "interrupted", Some("the server restarted")).await;
                if run != root {
                    subagents::status_note(state, run, "interrupted").await;
                }
            }
        }
        Err(e) => tracing::warn!("lab agent: marking interrupted runs failed: {e:#}"),
    }
}

// ── Segments ─────────────────────────────────────────────────────────────────

fn spawn_segment(state: AppState, handle: Arc<RunHandle>, run_id: Uuid, deferred: Option<Deferred>) {
    tokio::spawn(async move {
        if let Some(row) = deferred {
            let em = Emitter { state: state.clone(), root: handle.root, run: run_id, handle: handle.clone() };
            if let Err(e) = subagents::complete_dangling(&state, &handle, run_id).await {
                tracing::warn!("lab agent: completing an interrupted spawn failed: {e}");
                let _ = pair_dangling(&state, handle.conversation_id).await;
            }
            if let Err(e) = store_row(&state, &em, handle.conversation_id, &row).await {
                tracing::warn!("lab agent: storing the resume row failed: {}", e.message());
            }
        }
        let mut retried_compaction = false;
        loop {
            let em = Arc::new(Emitter { state: state.clone(), root: handle.root, run: run_id, handle: handle.clone() });
            let outcome = segment(&state, &handle, &em, run_id, &Role::Main).await;
            // A user message that came in after the last boundary goes on as a new segment.
            let pending = handle.take_steer();
            match outcome {
                Ok((end, _)) if end.reason == EndReason::Finished && !pending.is_empty() && !handle.cancel.is_cancelled() => {
                    let conv = handle.conversation_id;
                    for text in pending {
                        let _ = add_user_row(&state, conv, &text).await;
                        em.persist("user", json!({ "run_id": run_id, "text": text })).await;
                    }
                    continue;
                }
                Ok((end, _))
                    if end.reason == EndReason::Failed
                        && !retried_compaction
                        && end.error.as_deref().is_some_and(prompt_too_long) =>
                {
                    retried_compaction = true;
                    if host::force_compaction(&state, &em, run_id).await {
                        continue;
                    }
                    finish(&state, &em, run_id, Ok((end, String::new()))).await;
                }
                other => finish(&state, &em, run_id, other).await,
            }
            break;
        }
        // Sub-agents stopped with the run finish closing their own rows first.
        handle.children_done().await;
        release(handle.root);
    });
}

/// An answer that says the prompt no longer fits the model's window.
fn prompt_too_long(msg: &str) -> bool {
    let m = msg.to_ascii_lowercase();
    m.contains("prompt is too long") || m.contains("context length") || m.contains("context window") || m.contains("too many tokens")
}

/// One call of the loop for this run. Answers how it ended and the last turn's text.
async fn segment(
    state: &AppState,
    handle: &Arc<RunHandle>,
    em: &Arc<Emitter>,
    run_id: Uuid,
    role: &Role,
) -> Result<(RunEnd, String), String> {
    let run = store::get_agent_run(&state.pool, run_id).await.map_err(|e| e.to_string())?.ok_or("agent run not found")?;
    let study = otw_store::lab::get_study(&state.pool, run.study_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("study not found")?;
    let settings = study_settings(state, study.id).await.map_err(|e| e.message().to_string())?;
    apply_to_conversation(state, run.conversation_id, &settings, role.is_sub()).await.map_err(|e| e.message().to_string())?;
    let guard = crate::agent::run::RunGuard::acquire(run.conversation_id)
        .ok_or("another reply is already running in this run's conversation")?;
    let notes_doc = notes_page(state, &study, &run.goal).await.map_err(|e| e.message().to_string())?;
    let extra = format!(
        "{}{}{}",
        prompt::RULES,
        prompt::brief(state, &study).await.map_err(|e| e.message().to_string())?,
        if role.is_sub() { subagents::PROMPT } else { "" }
    );
    let started = time::OffsetDateTime::now_utc();
    let ext = Arc::new(
        tools::LabTools::new(state, &study, run_id, role.clone(), &settings, em.clone(), notes_doc)
            .await
            .map_err(|e| e.message().to_string())?,
    );
    let profile = crate::agent_api::RunProfile {
        history_window: None,
        summarize_before: false,
        clock: crate::agent_api::Clock::Fixed(started),
        intents: false,
        extra_stable: extra,
        summary_title: host::SUMMARY_TITLE,
        source: "lab",
    };
    let input = crate::agent_api::RunInput {
        text: None,
        page: None,
        charts: true,
        guard,
        profile,
        ext: Some(ext),
    };
    let mut cfg = crate::agent_api::prepare_run_with(state, run.conversation_id, input)
        .await
        .map_err(|e| e.message().to_string())?;
    cfg.req.params = settings.apply_params(&cfg.req.params);
    cfg.max_tool_rounds = match role {
        Role::Main => settings.max_tool_rounds(),
        Role::Sub(s) => s.max_rounds,
    };
    cfg.start_round = run.rounds.max(0) as usize;
    cfg.idle_timeout = settings.idle_timeout();
    let mut snapshot = settings.effective();
    snapshot["model"] = json!(cfg.origin.model);
    snapshot["max_tool_rounds"] = json!(cfg.max_tool_rounds);
    store::set_resolved(&state.pool, run_id, &cfg.origin.model, cfg.origin.provider_id, &snapshot)
        .await
        .map_err(|e| e.to_string())?;
    let host = host::LabHost::new(state, em.clone(), handle.clone(), &run, &settings, &cfg, started, notes_doc, role.clone())
        .await
        .map_err(|e| e.message().to_string())?;
    let end = crate::agent::run::drive_with(cfg, &host).await;
    let _ = store::set_rounds(&state.pool, run_id, end.rounds as i32).await;
    Ok((end, host.last_text()))
}

/// Close a segment: the run's status, its result, the status event, a notification.
async fn finish(state: &AppState, em: &Emitter, run_id: Uuid, outcome: Result<(RunEnd, String), String>) {
    let pool = &state.pool;
    let (status, error, result, reason): (&str, Option<String>, Option<Value>, Option<String>) = match outcome {
        Err(e) => ("error", Some(e.clone()), None, Some(e)),
        Ok((end, text)) => match end.reason {
            EndReason::Finished => {
                let report = store::pages(pool, em.handle.study_id).await.ok().and_then(|p| p.1);
                ("done", None, Some(json!({ "summary": text, "report_doc_id": report })), end.error)
            }
            EndReason::Parked => ("paused", None, None, None),
            EndReason::Cancelled => ("stopped", None, None, Some("stopped by the user".into())),
            EndReason::Failed => {
                let e = end.error.unwrap_or_else(|| "the run failed".into());
                ("error", Some(e.clone()), None, Some(e))
            }
        },
    };
    if let Err(e) = store::set_status(pool, run_id, status, error.as_deref(), result.as_ref()).await {
        tracing::warn!("lab agent: closing run {run_id} failed: {e:#}");
    }
    em.persist("status", json!({ "status": status, "reason": reason, "waiting": false })).await;
    if matches!(status, "done" | "error") {
        let study = otw_store::lab::get_study(pool, em.handle.study_id).await.ok().flatten();
        let code = study.map(|s| s.code).unwrap_or_default();
        let title = if status == "done" {
            format!("Lab {code}: the agent finished")
        } else {
            format!("Lab {code}: the agent stopped on an error")
        };
        let details = error.unwrap_or_default();
        notify(state, &title, &details, &format!("/lab/study/{}", em.handle.study_id)).await;
    }
}

/// Through the channel broker, under the `lab` module.
pub async fn notify(state: &AppState, title: &str, details: &str, link: &str) {
    match otw_store::reminders::add_linked_notification(&state.pool, "lab", title, details, link).await {
        Ok(mut n) => {
            n.url.clear();
            crate::notif_send::dispatch(&state.pool, &state.cipher, &state.http, &n, "lab", None).await;
        }
        Err(e) => tracing::warn!("lab agent notification: {e:#}"),
    }
}

// ── Reading ──────────────────────────────────────────────────────────────────

/// A run as the API answers it.
pub async fn run_json(state: &AppState, run: &AgentRun, with_children: bool) -> Result<Value, ApiError> {
    let (status, waiting) = status_of(run);
    // `usage` is the run's own; `usage_total` adds its sub-agents. Same meaning in the list
    // and in the detail.
    let usage = store::conversation_usage(&state.pool, run.conversation_id).await?;
    let mut usage_total = usage;
    let mut children: Vec<Value> = Vec::new();
    for c in store::child_runs(&state.pool, run.id).await? {
        let u = store::conversation_usage(&state.pool, c.conversation_id).await?;
        usage_total.add(&u);
        let title = c.task.as_ref().and_then(|t| t.get("title")).and_then(Value::as_str).unwrap_or(&c.goal).to_string();
        let mut child = json!({ "id": c.id, "title": title, "status": status_of(&c).0 });
        if with_children {
            child["usage"] = json!(u);
        }
        children.push(child);
    }
    let last_event_id = store::last_event_id(&state.pool, run.root_run_id).await?;
    let provider_label = match run.provider_id {
        Some(p) => otw_store::agent::get_provider(&state.pool, p).await?.map(|r| r.label),
        None => None,
    };
    let max = run.settings.get("max_tool_rounds").cloned().unwrap_or(json!(settings::DEFAULT_MAX_TOOL_ROUNDS));
    Ok(json!({
        "id": run.id,
        "study_id": run.study_id,
        "parent_run_id": run.parent_run_id,
        "root_run_id": run.root_run_id,
        "role": run.role,
        "goal": run.goal,
        "status": status,
        "waiting": waiting,
        "conversation_id": run.conversation_id,
        "rounds": run.rounds,
        "max_tool_rounds": max,
        "model": run.model,
        "provider_id": run.provider_id,
        "provider_label": provider_label,
        "usage": usage,
        "usage_total": usage_total,
        "children": children,
        "result": run.result,
        "error": run.error,
        "started_at": rfc3339(run.started_at),
        "finished_at": run.finished_at.map(rfc3339),
        "last_event_id": last_event_id,
    }))
}
