//! Sub-agents: the main agent of a study hands bounded tasks to sub-agents that run in
//! parallel, each in its own conversation with its own context and round cap, and gets back
//! only their structured results.
//!
//! One `lab_spawn_subagents` call takes several tasks and blocks the parent's round until all
//! of them end; at most `max_parallel_subagents` run at once. A sub-agent is a `lab_runs` row
//! (actor `subagent`, `parent_run_id` = the parent) with its `lab_agent_runs` row (role
//! `subagent`, its task, the spawning tool call id). It has the Lab tools minus spawning (one
//! level), the notes and the report writers, plus `lab_return`, the only way its work reaches
//! the parent. Its events go to the root's feed under its own run id; the parent's feed gets
//! `subagent` events. A stop of the root cancels every sub-agent (child tokens); a pause
//! waits for the spawn to end; a resume after a restart completes an interrupted spawn from
//! the sub-agents that already finished.

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use otw_store::lab_agent::{self as store, AgentRun};

use super::tools::LabTools;
use super::{add_user_row, pair_dangling, rfc3339, Emitter, Role, RunHandle, Settings, SUB_ACTOR};
use crate::agent::provider::Block;
use crate::agent::run::EndReason;
use crate::{ApiError, AppState};

pub const SPAWN: &str = "lab_spawn_subagents";
const MAX_TASKS: usize = 20;
const TITLE_MAX: usize = 120;
const SUMMARY_MAX: usize = 2000;
const NOTES_MAX: usize = 500;
const MAX_RETURN_ROWS: usize = 500;
/// Rows handed back inline at most; more go to a JSON piece.
const INLINE_ROWS: usize = 50;
const INLINE_ROWS_CHARS: usize = 4000;
const MIN_ROUNDS: usize = 5;

/// The line a sub-agent's prompt adds to the shared stable prefix (the same for every
/// sibling, so they share a cached prefix).
pub const PROMPT: &str = "\n\n## Sub-agent\nYou are a sub-agent of the study's main agent. You work on the one task \
of your first message and nothing else. The main agent sees nothing you write except what you give \
lab_return: call it once, at the end, with a short summary, and rows when your task asks for a table. \
You cannot start sub-agents, and the study notes and report are the main agent's: read them, do not \
write them.\n";

pub fn spawn_schema() -> Value {
    json!({
        "type": "object", "required": ["tasks"],
        "properties": {
            "tasks": { "type": "array", "minItems": 1, "maxItems": MAX_TASKS, "items": {
                "type": "object", "required": ["title", "instructions"],
                "properties": {
                    "title": { "type": "string", "maxLength": TITLE_MAX },
                    "instructions": { "type": "string", "description": "Self contained: the sub-agent sees nothing of your context but the study brief." },
                    "dataset_ids": { "type": "array", "items": { "type": "string" } },
                    "piece_ids": { "type": "array", "items": { "type": "string" } },
                    "table_id": { "type": "string", "description": "Rows returned are appended to this study table." },
                    "columns": { "type": "array", "items": { "type": "object" }, "description": "Expected result columns: [{name, type}]." },
                    "max_tool_rounds": { "type": "integer", "minimum": MIN_ROUNDS }
                }
            } }
        }
    })
}

pub fn return_schema() -> Value {
    json!({
        "type": "object", "required": ["summary", "status"],
        "properties": {
            "summary": { "type": "string", "maxLength": SUMMARY_MAX },
            "status": { "type": "string", "enum": ["ok", "partial", "failed"] },
            "columns": { "type": "array", "items": { "type": "object", "properties": { "name": { "type": "string" }, "type": { "type": "string" } } } },
            "rows": { "type": "array", "maxItems": MAX_RETURN_ROWS, "items": { "type": "object" } },
            "piece_ids": { "type": "array", "items": { "type": "string" } },
            "notes": { "type": "string", "maxLength": NOTES_MAX, "description": "For the main agent." }
        }
    })
}

// ── Tasks ────────────────────────────────────────────────────────────────────

/// One task of a spawn, as stored in `lab_agent_runs.task`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub index: usize,
    pub title: String,
    pub instructions: String,
    #[serde(default)]
    pub dataset_ids: Vec<Uuid>,
    #[serde(default)]
    pub piece_ids: Vec<Uuid>,
    #[serde(default)]
    pub table_id: Option<Uuid>,
    #[serde(default)]
    pub columns: Vec<Value>,
    #[serde(default)]
    pub max_tool_rounds: Option<usize>,
}

fn ids(v: Option<&Value>, key: &str, i: usize) -> Result<Vec<Uuid>, String> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(Vec::new()) };
    let arr = v.as_array().ok_or_else(|| format!("tasks[{i}].{key} must be a list of ids"))?;
    arr.iter()
        .map(|x| x.as_str().and_then(|s| s.trim().parse::<Uuid>().ok()).ok_or_else(|| format!("tasks[{i}].{key}: {x} is not an id")))
        .collect()
}

/// The tasks of a spawn call, checked: titles and instructions present, ids well formed, a
/// table of the study, at most [`MAX_TASKS`].
pub async fn parse_tasks(state: &AppState, study_id: Uuid, args: &Value) -> Result<Vec<Task>, String> {
    let list = args.get("tasks").and_then(Value::as_array).ok_or("tasks must be a list")?;
    if list.is_empty() || list.len() > MAX_TASKS {
        return Err(format!("give between 1 and {MAX_TASKS} tasks"));
    }
    let mut out = Vec::new();
    for (i, t) in list.iter().enumerate() {
        let text = |k: &str| t.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let title = text("title").ok_or_else(|| format!("tasks[{i}].title is required"))?;
        let instructions = text("instructions").ok_or_else(|| format!("tasks[{i}].instructions is required"))?;
        let table_id = match text("table_id") {
            Some(tid) => Some(super::tools::study_table(state, study_id, &tid).await.map_err(|e| format!("tasks[{i}].table_id: {e}"))?),
            None => None,
        };
        let columns = t.get("columns").and_then(Value::as_array).cloned().unwrap_or_default();
        out.push(Task {
            index: i,
            title: title.chars().take(TITLE_MAX).collect(),
            instructions,
            dataset_ids: ids(t.get("dataset_ids"), "dataset_ids", i)?,
            piece_ids: ids(t.get("piece_ids"), "piece_ids", i)?,
            table_id,
            columns,
            max_tool_rounds: t.get("max_tool_rounds").and_then(Value::as_u64).map(|n| n as usize),
        });
    }
    Ok(out)
}

/// The first message of a sub-agent: its task, its inputs named, how to end.
async fn task_message(state: &AppState, t: &Task, rounds: usize) -> String {
    let pool = &state.pool;
    let mut m = format!("Task: {}\n\n{}\n", t.title, t.instructions);
    if !t.dataset_ids.is_empty() {
        m.push_str("\nDatasets (dataset_id | ticker | timeframe):\n");
        let found = otw_store::lab::datasets_by_ids(pool, &t.dataset_ids).await.unwrap_or_default();
        for id in &t.dataset_ids {
            match found.iter().find(|d| d.id == *id) {
                Some(d) => m.push_str(&format!("- {} | {} | {}\n", d.id, d.ticker, d.timeframe)),
                None => m.push_str(&format!("- {id} | missing\n")),
            }
        }
    }
    if !t.piece_ids.is_empty() {
        m.push_str("\nPieces (piece_id | name), read them with lab_piece_read:\n");
        for id in &t.piece_ids {
            let name = otw_store::lab::get_piece(pool, *id).await.ok().flatten().map(|p| p.name).unwrap_or_else(|| "missing".into());
            m.push_str(&format!("- {id} | {name}\n"));
        }
    }
    if let Some(table) = t.table_id {
        let cols = otw_store::databases::load(pool, table).await.map(|d| d.columns).unwrap_or_default();
        let names: Vec<String> = cols.into_iter().map(|c| c.name).collect();
        m.push_str(&format!(
            "\nThe rows you return go to the study table {table} (columns: {}): key each row by column name.\n",
            names.join(", ")
        ));
    }
    if !t.columns.is_empty() {
        let cols: Vec<String> = t
            .columns
            .iter()
            .map(|c| {
                let name = c.get("name").and_then(Value::as_str).unwrap_or("");
                match c.get("type").and_then(Value::as_str) {
                    Some(k) => format!("{name} ({k})"),
                    None => name.to_string(),
                }
            })
            .collect();
        m.push_str(&format!("\nExpected result columns: {}\n", cols.join(", ")));
    }
    m.push_str(&format!(
        "\nYou have at most {rounds} tool rounds. When done, call lab_return once with your summary (and rows when the task asks for a table)."
    ));
    m
}

// ── A sub-agent's run ────────────────────────────────────────────────────────

/// What a sub-agent's segments share: its task, its cap, its stop, and its return.
pub struct SubRun {
    pub parent_run_id: Uuid,
    pub task: Task,
    pub max_rounds: usize,
    pub cancel: CancellationToken,
    returned: Mutex<Option<Value>>,
}

impl SubRun {
    pub fn has_returned(&self) -> bool {
        self.returned.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    pub fn set_returned(&self, v: Value) {
        *self.returned.lock().unwrap_or_else(|e| e.into_inner()) = Some(v);
    }

    fn returned(&self) -> Option<Value> {
        self.returned.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// A sub-agent's structured result, stored in its run's `result`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Returned {
    pub status: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default)]
    pub columns: Vec<Value>,
    #[serde(default)]
    pub rows: Vec<Value>,
    #[serde(default)]
    pub piece_ids: Vec<Uuid>,
    #[serde(default)]
    pub table_id: Option<Uuid>,
    #[serde(default)]
    pub rows_added: usize,
    #[serde(default)]
    pub rows_piece_id: Option<Uuid>,
    /// The sub-agent ended without `lab_return`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub implicit: bool,
}

/// `lab_return`'s arguments, checked; long texts are cut to their limit.
pub fn check_return(args: &Value) -> Result<Returned, String> {
    let summary = args.get("summary").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or("summary is required")?;
    let status = args.get("status").and_then(Value::as_str).unwrap_or("ok");
    if !matches!(status, "ok" | "partial" | "failed") {
        return Err("status is ok, partial or failed".into());
    }
    let rows = args.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    if rows.len() > MAX_RETURN_ROWS {
        return Err(format!("at most {MAX_RETURN_ROWS} rows: put the rest in a piece (lab_piece_save) and give its id"));
    }
    if rows.iter().any(|r| !r.is_object()) {
        return Err("each row is an object keyed by column name".into());
    }
    let piece_ids = ids(args.get("piece_ids"), "piece_ids", 0).map_err(|e| e.replace("tasks[0].", ""))?;
    Ok(Returned {
        status: status.to_string(),
        summary: summary.chars().take(SUMMARY_MAX).collect(),
        notes: args.get("notes").and_then(Value::as_str).unwrap_or("").chars().take(NOTES_MAX).collect(),
        columns: args.get("columns").and_then(Value::as_array).cloned().unwrap_or_default(),
        rows,
        piece_ids,
        ..Default::default()
    })
}

/// Rows too many or too big to hand back inline.
pub fn rows_need_piece(rows: &[Value]) -> bool {
    rows.len() > INLINE_ROWS || json!(rows).to_string().len() > INLINE_ROWS_CHARS
}

// ── Spawning ─────────────────────────────────────────────────────────────────

/// What spawning needs of the parent run.
#[derive(Clone)]
struct SpawnCtx {
    state: AppState,
    handle: Arc<RunHandle>,
    study_id: Uuid,
    parent_run_id: Uuid,
    max_parallel: usize,
    sub_max_rounds: usize,
}

/// `lab_spawn_subagents`, for the main run.
pub async fn spawn_tool(tools: &LabTools, state: &AppState, conversation_id: Uuid, args: &Value) -> (String, bool) {
    let tasks = match parse_tasks(state, tools.study_id(), args).await {
        Ok(t) => t,
        Err(e) => return (e, true),
    };
    let tool_use_id = tools.spawn_call_id(conversation_id, args).await;
    let cx = SpawnCtx {
        state: state.clone(),
        handle: tools.emitter().handle.clone(),
        study_id: tools.study_id(),
        parent_run_id: tools.run_id(),
        max_parallel: tools.max_parallel().max(1),
        sub_max_rounds: tools.sub_max_rounds(),
    };
    (run_tasks(&cx, &tool_use_id, tasks).await.to_string(), false)
}

/// Run every task of one spawn call, at most `max_parallel` at once, and answer one entry per
/// task in order. A task whose sub-agent already finished (a resumed spawn) is not run again;
/// one that was cut by a restart goes on; one never started starts.
async fn run_tasks(cx: &SpawnCtx, tool_use_id: &str, tasks: Vec<Task>) -> Value {
    let existing = store::spawned_by(&cx.state.pool, cx.parent_run_id, tool_use_id).await.unwrap_or_default();
    let sem = Arc::new(tokio::sync::Semaphore::new(cx.max_parallel));
    let mut joins = Vec::new();
    for task in tasks {
        let prior = existing
            .iter()
            .find(|r| r.task.as_ref().and_then(|t| t.get("index")).and_then(Value::as_u64) == Some(task.index as u64))
            .cloned();
        let cx = cx.clone();
        let sem = sem.clone();
        let id = tool_use_id.to_string();
        let guard = cx.handle.child_started();
        let fallback = task.clone();
        // Its own task: a stop of the parent drops this call, never a sub-agent mid-write.
        let join = tokio::spawn(async move {
            let _guard = guard;
            let _permit = sem.acquire_owned().await;
            run_one(&cx, &id, task, prior).await
        });
        joins.push((join, fallback));
    }
    let mut out = Vec::new();
    for (join, task) in joins {
        out.push(match join.await {
            Ok(v) => v,
            Err(e) => json!({ "title": task.title, "run_id": null, "status": "failed", "summary": format!("the sub-agent task stopped: {e}") }),
        });
    }
    Value::Array(out)
}

fn finished(status: &str) -> bool {
    matches!(status, "done" | "error" | "stopped")
}

async fn run_one(cx: &SpawnCtx, tool_use_id: &str, task: Task, prior: Option<AgentRun>) -> Value {
    let state = &cx.state;
    if let Some(r) = prior.as_ref().filter(|r| finished(&r.status)) {
        return entry(state, r).await;
    }
    let cancel = cx.handle.cancel.child_token();
    if cancel.is_cancelled() && prior.is_none() {
        return json!({ "title": task.title, "run_id": null, "status": "stopped", "summary": "not started: the run was stopped" });
    }
    let rounds = task.max_tool_rounds.unwrap_or(cx.sub_max_rounds).clamp(MIN_ROUNDS, cx.sub_max_rounds.max(MIN_ROUNDS));
    let child = match prior {
        Some(r) => match resume_child(state, &r).await {
            Ok(()) => r.id,
            Err(e) => return json!({ "title": task.title, "run_id": r.id, "status": "failed", "summary": e.message() }),
        },
        None => match create_child(cx, tool_use_id, &task, rounds).await {
            Ok(id) => id,
            Err(e) => return json!({ "title": task.title, "run_id": null, "status": "failed", "summary": e.message() }),
        },
    };
    let sub = Arc::new(SubRun { parent_run_id: cx.parent_run_id, task, max_rounds: rounds, cancel, returned: Mutex::new(None) });
    drive(state, &cx.handle, child, sub).await;
    match store::get_agent_run(&state.pool, child).await {
        Ok(Some(r)) => entry(state, &r).await,
        _ => json!({ "run_id": child, "status": "failed", "summary": "the sub-agent run is gone" }),
    }
}

/// A new sub-agent: its conversation, its rows, its task, its first message.
async fn create_child(cx: &SpawnCtx, tool_use_id: &str, task: &Task, rounds: usize) -> Result<Uuid, ApiError> {
    let state = &cx.state;
    let pool = &state.pool;
    let study = otw_store::lab::get_study(pool, cx.study_id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    let settings: Settings = super::study_settings(state, cx.study_id).await?;
    let persona = match settings.persona_id {
        Some(id) => id,
        None => otw_store::agent::default_agent(pool).await?.id,
    };
    let title = format!("Lab {} sub-agent: {}", study.code, crate::agent::truncate(&task.title, 60));
    let token = super::run_token(state, &settings).await?;
    let conv = otw_store::agent::create_lab_conversation(pool, persona, token, &title).await?;
    super::apply_to_conversation(state, conv.id, &settings, true).await?;
    let mut snapshot = settings.effective();
    snapshot["max_tool_rounds"] = json!(rounds);
    let goal = crate::agent::truncate(&format!("{}: {}", task.title, task.instructions), 4000);
    let id = store::create_agent_run(
        pool,
        &store::NewAgentRun {
            study_id: cx.study_id,
            actor: SUB_ACTOR,
            role: "subagent",
            goal: &goal,
            conversation_id: conv.id,
            settings: &snapshot,
            parent_run_id: Some(cx.parent_run_id),
            root_run_id: Some(cx.handle.root),
        },
    )
    .await?;
    store::set_task(pool, id, &json!(task), tool_use_id).await?;
    add_user_row(state, conv.id, &task_message(state, task, rounds).await).await?;
    Ok(id)
}

/// A sub-agent a restart cut: its dangling call paired, a resume note, running again.
async fn resume_child(state: &AppState, r: &AgentRun) -> Result<(), ApiError> {
    pair_dangling(state, r.conversation_id).await?;
    let now = rfc3339(time::OffsetDateTime::now_utc());
    add_user_row(state, r.conversation_id, &format!("[resumed at {now}] Continue your task, then call lab_return.")).await?;
    store::set_status(&state.pool, r.id, "running", None, None).await?;
    Ok(())
}

/// The parent's feed: a sub-agent's status, under the parent's run id.
async fn note(state: &AppState, handle: &Arc<RunHandle>, parent: Uuid, child: Uuid, title: &str, status: &str, summary: Option<&str>) {
    let em = Emitter { state: state.clone(), root: handle.root, run: parent, handle: handle.clone() };
    em.persist("subagent", json!({ "run_id": child, "title": title, "status": status, "summary": summary })).await;
}

/// A `subagent` event for a sub-agent that has no task now (a restart, a stop while parked).
pub async fn status_note(state: &AppState, child: Uuid, status: &str) {
    let Ok(Some(r)) = store::get_agent_run(&state.pool, child).await else { return };
    let title = title_of(&r);
    let data = json!({ "run_id": child, "title": title, "status": status, "summary": null });
    let parent = r.parent_run_id.unwrap_or(r.root_run_id);
    if let Err(e) = store::insert_event(&state.pool, r.root_run_id, parent, "subagent", &data).await {
        tracing::warn!("lab agent: storing a subagent event failed: {e:#}");
    }
}

fn title_of(r: &AgentRun) -> String {
    r.task.as_ref().and_then(|t| t.get("title")).and_then(Value::as_str).unwrap_or(&r.goal).to_string()
}

/// Drive one sub-agent to its end, in segments like a main run, and close its row.
async fn drive(state: &AppState, handle: &Arc<RunHandle>, child: Uuid, sub: Arc<SubRun>) {
    let em = Arc::new(Emitter { state: state.clone(), root: handle.root, run: child, handle: handle.clone() });
    let title = sub.task.title.clone();
    em.persist("status", json!({ "status": "running", "waiting": false })).await;
    note(state, handle, sub.parent_run_id, child, &title, "running", None).await;
    let role = Role::Sub(sub.clone());
    let mut retried = false;
    let outcome = loop {
        let outcome = super::segment(state, handle, &em, child, &role).await;
        match &outcome {
            Ok((end, _))
                if end.reason == EndReason::Failed
                    && !retried
                    && end.error.as_deref().is_some_and(super::prompt_too_long)
                    && super::host::force_compaction(state, &em, child).await =>
            {
                retried = true;
            }
            _ => break outcome,
        }
    };
    let pool = &state.pool;
    let (status, error, result): (&str, Option<String>, Option<Value>) = match outcome {
        Err(e) => ("error", Some(e), None),
        Ok((end, text)) => match end.reason {
            EndReason::Finished | EndReason::Parked => {
                let r = sub.returned().unwrap_or_else(|| {
                    json!(Returned { status: "partial".into(), summary: text.chars().take(SUMMARY_MAX).collect(), implicit: true, ..Default::default() })
                });
                ("done", None, Some(r))
            }
            EndReason::Cancelled => ("stopped", None, None),
            EndReason::Failed => ("error", Some(end.error.unwrap_or_else(|| "the sub-agent failed".into())), None),
        },
    };
    if let Err(e) = store::set_status(pool, child, status, error.as_deref(), result.as_ref()).await {
        tracing::warn!("lab agent: closing sub-agent run {child} failed: {e:#}");
    }
    let reason = match status {
        "stopped" => Some("stopped by the user".to_string()),
        "error" => error.clone(),
        _ => None,
    };
    em.persist("status", json!({ "status": status, "reason": reason, "waiting": false })).await;
    let summary = result.as_ref().and_then(|r| r.get("summary")).and_then(Value::as_str).map(str::to_string).or(error);
    note(state, handle, sub.parent_run_id, child, &title, status, summary.as_deref()).await;
}

/// What the parent gets of one finished sub-agent: its structured result only.
async fn entry(state: &AppState, r: &AgentRun) -> Value {
    let usage = store::conversation_usage(&state.pool, r.conversation_id).await.unwrap_or_default();
    let title = title_of(r);
    let returned: Option<Returned> = r.result.clone().and_then(|v| serde_json::from_value(v).ok());
    let (status, summary) = match (r.status.as_str(), &returned) {
        ("done", Some(ret)) => (
            match ret.status.as_str() {
                "ok" => "done",
                "failed" => "failed",
                _ => "partial",
            },
            ret.summary.clone(),
        ),
        ("stopped", _) => ("stopped", "the sub-agent was stopped".to_string()),
        ("error", _) => ("failed", r.error.clone().unwrap_or_else(|| "the sub-agent failed".into())),
        (other, _) => (if other == "done" { "partial" } else { "failed" }, r.error.clone().unwrap_or_default()),
    };
    let ret = returned.unwrap_or_default();
    let mut e = json!({
        "title": title,
        "run_id": r.id,
        "status": status,
        "summary": summary,
        "table_id": ret.table_id,
        "rows_added": ret.rows_added,
        "piece_ids": ret.piece_ids,
        "usage": usage,
    });
    if !ret.notes.is_empty() {
        e["notes"] = json!(ret.notes);
    }
    if let Some(p) = ret.rows_piece_id {
        e["rows_piece_id"] = json!(p);
    } else if ret.table_id.is_none() && !ret.rows.is_empty() {
        e["rows"] = json!(ret.rows);
    }
    e
}

// ── Resume of an interrupted spawn ───────────────────────────────────────────

/// The tool calls of the conversation's last row when it is an assistant turn with no
/// results after it.
async fn dangling_calls(state: &AppState, conversation_id: Uuid) -> Result<Vec<(String, String, Value)>, ApiError> {
    let rows = otw_store::agent::list_messages(&state.pool, conversation_id).await?;
    let Some(last) = rows.last().filter(|m| m.role == "assistant") else { return Ok(Vec::new()) };
    let blocks: Vec<Block> = serde_json::from_value(last.content.clone()).unwrap_or_default();
    Ok(blocks
        .into_iter()
        .filter_map(|b| match b {
            Block::ToolUse { id, name, input } => Some((id, name, input)),
            _ => None,
        })
        .collect())
}

/// True when the run stopped inside a spawn of sub-agents.
pub async fn dangling_spawn(state: &AppState, conversation_id: Uuid) -> Result<bool, ApiError> {
    Ok(dangling_calls(state, conversation_id).await?.iter().any(|(_, n, _)| n == SPAWN))
}

/// Close the interrupted round of a resumed root: each spawn is completed from its
/// sub-agents (finished ones kept, cut ones resumed, missing ones started), any other call
/// of the round is reported as not run; the round's results are stored as one row.
pub async fn complete_dangling(state: &AppState, handle: &Arc<RunHandle>, run_id: Uuid) -> Result<(), String> {
    let run = store::get_agent_run(&state.pool, run_id).await.map_err(|e| e.to_string())?.ok_or("agent run not found")?;
    let calls = dangling_calls(state, run.conversation_id).await.map_err(|e| e.message().to_string())?;
    let settings = super::study_settings(state, run.study_id).await.map_err(|e| e.message().to_string())?;
    let cx = SpawnCtx {
        state: state.clone(),
        handle: handle.clone(),
        study_id: run.study_id,
        parent_run_id: run.id,
        max_parallel: settings.max_parallel_subagents().max(1),
        sub_max_rounds: settings.subagent_max_tool_rounds(),
    };
    let em = Emitter { state: state.clone(), root: handle.root, run: run.id, handle: handle.clone() };
    let mut results = Vec::new();
    for (id, name, input) in calls {
        let (content, is_error) = if name == SPAWN {
            match parse_tasks(state, run.study_id, &input).await {
                Ok(tasks) => (run_tasks(&cx, &id, tasks).await.to_string(), false),
                Err(e) => (e, true),
            }
        } else {
            ("[tool call was not run: the run was interrupted]".to_string(), true)
        };
        em.persist(
            "tool",
            json!({ "run_id": run.id, "tool_use_id": id, "name": name, "input": input, "result": crate::agent::truncate(&content, 4000), "is_error": is_error }),
        )
        .await;
        results.push(Block::ToolResult { tool_use_id: id, content, is_error });
    }
    if results.is_empty() {
        return Ok(());
    }
    let content = serde_json::to_value(&results).unwrap_or_else(|_| json!([]));
    let origin = otw_store::agent::MsgOrigin { source: Some("lab".into()), ..Default::default() };
    otw_store::agent::add_message(&state.pool, run.conversation_id, "tool", &content, Default::default(), &origin)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_return_is_checked_and_cut() {
        let r = check_return(&json!({ "summary": "x".repeat(3000), "status": "ok", "notes": "n".repeat(900), "rows": [{ "a": 1 }] })).unwrap();
        assert_eq!((r.summary.len(), r.notes.len(), r.rows.len()), (SUMMARY_MAX, NOTES_MAX, 1));
        assert!(check_return(&json!({ "status": "ok" })).is_err());
        assert!(check_return(&json!({ "summary": "s", "status": "great" })).is_err());
        assert!(check_return(&json!({ "summary": "s", "status": "ok", "rows": [1] })).is_err());
        let many: Vec<Value> = (0..501).map(|i| json!({ "i": i })).collect();
        assert!(check_return(&json!({ "summary": "s", "status": "ok", "rows": many })).is_err());
        assert!(check_return(&json!({ "summary": "s", "status": "ok", "piece_ids": ["nope"] })).is_err());
        let few: Vec<Value> = (0..10).map(|i| json!({ "i": i })).collect();
        assert!(!rows_need_piece(&few));
        let lots: Vec<Value> = (0..51).map(|i| json!({ "i": i })).collect();
        assert!(rows_need_piece(&lots));
        assert!(rows_need_piece(&[json!({ "t": "x".repeat(5000) })]));
    }
}
