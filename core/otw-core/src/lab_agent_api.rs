//! Lab API, the agent of a study (`crate::lab::agent`).
//!
//! - `GET/PUT   /api/lab/studies/{id}/agent/settings`   `{settings, effective}`
//! - `GET/POST  /api/lab/studies/{id}/agent/runs`       list main runs / start one `{goal}`
//! - `GET       /api/lab/studies/{id}/agent/usage`
//! - `GET/DELETE /api/lab/agent-runs/{id}`              `?delete_temporary=true`
//! - `GET       /api/lab/agent-runs/{id}/events`        `?after=&limit=` (whole tree of the root)
//! - `POST      /api/lab/agent-runs/{id}/pause|resume|stop|message`
//! - `GET       /api/lab/agent/stream?run=<root>&after=<event id>`  replay then live
//!
//! Write confirmations are answered on the agent's own route,
//! `POST /api/agent/conversations/{conversation_id}/confirm`. In the MCP catalog only the
//! reads: the list of runs, a run, its events and the usage. Starting, pausing, resuming,
//! stopping, messaging a run, its settings and the stream stay out: a run is started by the
//! user from the Lab page.

use std::convert::Infallible;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::sse::{Event, Sse},
    routing::{get, post},
    Json, Router,
};
use futures::Stream;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc};
use uuid::Uuid;

use otw_store::lab_agent::{self as store, Usage};

use crate::lab::agent::{self, LiveEvent, Settings};
use crate::sse::{Frame, Frames};
use crate::{ApiError, AppState};

/// Largest page of the events route.
const EVENTS_PAGE: i64 = 500;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/lab/studies/{id}/agent/settings", get(get_settings).put(put_settings))
        .route("/api/lab/studies/{id}/agent/runs", get(list_runs).post(start_run))
        .route("/api/lab/studies/{id}/agent/usage", get(usage))
        .route("/api/lab/agent-runs/{id}", get(get_run).delete(delete_run))
        .route("/api/lab/agent-runs/{id}/events", get(events))
        .route("/api/lab/agent-runs/{id}/pause", post(pause))
        .route("/api/lab/agent-runs/{id}/resume", post(resume))
        .route("/api/lab/agent-runs/{id}/stop", post(stop))
        .route("/api/lab/agent-runs/{id}/message", post(message))
        .route("/api/lab/agent/stream", get(stream))
}

async fn study_exists(state: &AppState, id: Uuid) -> Result<otw_store::lab::Study, ApiError> {
    otw_store::lab::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))
}

async fn run_or_404(state: &AppState, id: Uuid) -> Result<store::AgentRun, ApiError> {
    store::get_agent_run(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("agent run not found"))
}

// ── Settings ─────────────────────────────────────────────────────────────────

/// What a provider and model pair resolves to now, by the Agent module's rule: provider id,
/// its label, the model (the provider's default when none is named).
pub(crate) async fn resolve_pair(
    state: &AppState,
    s: &Settings,
    persona: &otw_store::agent::Agent,
    default: &otw_store::agent::Agent,
    m: &crate::lab::agent::settings::ModelRef,
) -> Result<(Option<Uuid>, Option<String>, String), ApiError> {
    use otw_store::agent as ag;
    let pool = &state.pool;
    let now = time::OffsetDateTime::now_utc();
    let probe = ag::Conversation {
        id: Uuid::nil(),
        agent_id: persona.id,
        title: String::new(),
        summary: String::new(),
        summary_covers: 0,
        mcp_token_id: s.mcp_token_id,
        mcp_servers: json!([]),
        backtest_runs: 0,
        provider_id: m.provider_id,
        model: m.model.clone().unwrap_or_default(),
        limit_output_tokens: None,
        limit_cost_usd: None,
        memory_enabled: s.memory(),
        kind: "lab".into(),
        created_at: now,
        updated_at: now,
        last_message_at: None,
    };
    Ok(match crate::agent_api::resolve_model(&probe, persona, default) {
        Some(choice) => {
            let row = ag::get_provider(pool, choice.provider_id).await?;
            let model = if choice.model.trim().is_empty() {
                row.as_ref().map(|r| r.default_model.clone()).unwrap_or_default()
            } else {
                choice.model
            };
            (Some(choice.provider_id), row.map(|r| r.label), model)
        }
        None => (None, None, String::new()),
    })
}

/// The settings with what they resolve to now: provider, model and persona (by the Agent
/// module's rule) and every default filled in. `effective` stays flat for the main agent and
/// also carries `main`, `subagent` and `summary`, each `{provider_label, model}`, and the
/// envelope in force with the token it names.
async fn settings_json(state: &AppState, s: &Settings) -> Result<Value, ApiError> {
    use otw_store::agent as ag;
    let pool = &state.pool;
    let default = ag::default_agent(pool).await?;
    let persona = match s.persona_id {
        Some(id) => ag::get_agent(pool, id).await?.unwrap_or_else(|| default.clone()),
        None => default.clone(),
    };
    let main = s.main.clone().unwrap_or_default();
    let mut effective = s.effective();
    effective["persona_id"] = json!(persona.id);
    effective["persona_name"] = json!(persona.name);
    let (provider_id, provider_label, model) = resolve_pair(state, s, &persona, &default, &main).await?;
    let (_, sub_label, sub_model) = resolve_pair(state, s, &persona, &default, &s.subagent_model()).await?;
    let summary_model = s.summary_model.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(str::to_string);
    effective["provider_id"] = json!(provider_id);
    effective["provider_label"] = json!(provider_label);
    effective["model"] = json!(model);
    effective["main"] = json!({ "provider_label": provider_label, "model": model });
    effective["subagent"] = json!({ "provider_label": sub_label, "model": sub_model });
    // The summary call goes to the main provider, on the summary model when one is named.
    effective["summary"] = json!({ "provider_label": provider_label, "model": summary_model.unwrap_or_else(|| model.clone()) });
    effective["envelope"] = json!(s.envelope());
    effective["mcp_token_id"] = json!(match s.envelope() {
        "lab" => crate::lab::envelope::existing(state).await?,
        "token" => s.mcp_token_id,
        _ => None,
    });
    effective["envelope_name"] = json!(crate::lab::envelope::NAME);
    // What decides an outside write in a Lab run: the study's automatic mode only, never the
    // persona's chat auto-approve (`lab::agent::tools::approves`).
    effective["write_rule"] = json!("lab_auto_mode");
    effective["outside_writes"] = json!(if s.auto_mode() { "creations_pass_deletes_ask" } else { "ask" });
    Ok(json!({ "settings": s, "effective": effective }))
}

async fn get_settings(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let s = agent::study_settings(&state, id).await?;
    Ok(Json(settings_json(&state, &s).await?))
}

/// Replace the study's settings. Every id must name something that exists.
async fn put_settings(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let s = Settings::parse(&body).map_err(|e| ApiError::bad_request(&e))?;
    let pool = &state.pool;
    if let Some(p) = s.persona_id {
        otw_store::agent::get_agent(pool, p).await?.ok_or_else(|| ApiError::bad_request(&format!("persona_id: no persona {p}")))?;
    }
    if let Some(t) = s.mcp_token_id {
        otw_store::mcp::get_token(pool, t).await?.ok_or_else(|| ApiError::bad_request(&format!("mcp_token_id: no token {t}")))?;
    }
    for srv in s.mcp_server_ids.iter().flatten() {
        otw_store::agent::get_mcp_server(pool, *srv)
            .await?
            .ok_or_else(|| ApiError::bad_request(&format!("mcp_server_ids: no server {srv}")))?;
    }
    for (key, m) in [("main", &s.main), ("subagent", &s.subagent)] {
        if let Some(p) = m.as_ref().and_then(|m| m.provider_id) {
            otw_store::agent::get_provider(pool, p)
                .await?
                .ok_or_else(|| ApiError::bad_request(&format!("{key}.provider_id: no provider {p}")))?;
        }
    }
    store::set_agent_settings(pool, id, &json!(s)).await?;
    Ok(Json(settings_json(&state, &s).await?))
}

// ── Runs ─────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct StartBody {
    goal: String,
}

async fn start_run(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<StartBody>,
) -> Result<Json<Value>, ApiError> {
    let run_id = agent::start(&state, id, &b.goal).await?;
    let run = run_or_404(&state, run_id).await?;
    Ok(Json(agent::run_json(&state, &run, true).await?))
}

async fn list_runs(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let mut out = Vec::new();
    for r in store::list_main_runs(&state.pool, id).await? {
        out.push(agent::run_json(&state, &r, false).await?);
    }
    Ok(Json(json!(out)))
}

async fn get_run(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let run = run_or_404(&state, id).await?;
    Ok(Json(agent::run_json(&state, &run, true).await?))
}

#[derive(Deserialize)]
struct DeleteQuery {
    #[serde(default)]
    delete_temporary: bool,
}

/// A run with its sub-agent runs, events and conversations. Its temporary objects go first
/// when asked. Refused while the run is live. Action runs it started stay in the study.
async fn delete_run(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<DeleteQuery>,
) -> Result<StatusCode, ApiError> {
    let run = run_or_404(&state, id).await?;
    if agent::live(run.root_run_id).is_some() {
        return Err(ApiError::conflict("this run is live: stop it first"));
    }
    let children = store::child_runs(&state.pool, run.id).await?;
    if q.delete_temporary {
        crate::lab::links::cleanup(&state, run.study_id, Some(run.id)).await?;
        for c in &children {
            crate::lab::links::cleanup(&state, run.study_id, Some(c.id)).await?;
        }
    }
    let mut conversations: Vec<Uuid> = children.iter().map(|c| c.conversation_id).collect();
    conversations.push(run.conversation_id);
    for c in &children {
        otw_store::lab::delete_run(&state.pool, c.id).await?;
    }
    otw_store::lab::delete_run(&state.pool, run.id).await?;
    store::delete_conversations(&state.pool, &conversations).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn pause(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    agent::pause(&state, id).await?;
    Ok(Json(json!({ "status": "pausing" })))
}

async fn resume(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    agent::resume(&state, id).await?;
    Ok(Json(json!({ "status": "running" })))
}

async fn stop(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let status = agent::stop(&state, id).await?;
    Ok(Json(json!({ "status": status })))
}

#[derive(Deserialize)]
struct MessageBody {
    text: String,
}

async fn message(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<MessageBody>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(agent::message(&state, id, &b.text).await?))
}

// ── Usage ────────────────────────────────────────────────────────────────────

async fn usage(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let pool = &state.pool;
    let by_run = store::study_usage_by_run(pool, id).await?;
    let by_model = store::study_usage_by_model(pool, id).await?;
    let summary = store::study_summary_usage(pool, id).await?;
    let mut main = Usage::default();
    let mut sub = Usage::default();
    for r in &by_run {
        if r.role == "subagent" { sub.add(&r.usage) } else { main.add(&r.usage) }
    }
    let mut total = main;
    total.add(&sub);
    total.add(&summary);
    let by_run: Vec<Value> = by_run
        .iter()
        .map(|r| {
            // A short title: the sub-agent's task title, else the goal's first 80 characters.
            let title = r.task_title.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| crate::agent::truncate(r.goal.trim(), 80));
            json!({ "run_id": r.run_id, "goal": r.goal, "title": title, "role": r.role, "usage": r.usage })
        })
        .collect();
    let by_model: Vec<Value> = by_model.iter().map(|m| json!({ "model": m.model, "usage": m.usage })).collect();
    Ok(Json(json!({
        "total": total,
        "by_run": by_run,
        "by_model": by_model,
        "by_role": { "main": main, "subagent": sub, "summary": summary },
    })))
}

// ── Events and stream ────────────────────────────────────────────────────────

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct EventsQuery {
    /// Only events with an id above this one.
    after: Option<i64>,
    /// Page size, at most 500.
    limit: Option<i64>,
    /// Only the events one run of the tree emitted (a sub-agent on its own view).
    run: Option<Uuid>,
}

/// A page of the run tree's stored events, ascending by id. `run` narrows the page to one run
/// of the same tree.
async fn events(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<EventsQuery>,
) -> Result<Json<Value>, ApiError> {
    let run = run_or_404(&state, id).await?;
    if let Some(only) = q.run {
        let other = run_or_404(&state, only).await?;
        if other.root_run_id != run.root_run_id {
            return Err(ApiError::bad_request("run: not a run of this run's tree"));
        }
    }
    let limit = q.limit.unwrap_or(EVENTS_PAGE).clamp(1, EVENTS_PAGE);
    let rows = store::list_events(&state.pool, run.root_run_id, q.run, q.after.unwrap_or(0), limit).await?;
    let last_id = rows.last().map(|e| e.id).or(q.after);
    let events: Vec<Value> = rows.iter().map(|e| LiveEvent::from_row(e).envelope()).collect();
    Ok(Json(json!({ "events": events, "last_id": last_id })))
}

#[derive(Deserialize)]
pub(crate) struct StreamQuery {
    pub run: Uuid,
    pub after: Option<i64>,
}

fn frame(ev: &LiveEvent) -> Frame {
    Frame { event: ev.stream_name(), data: ev.envelope().to_string() }
}

/// Replay the stored events after `after`, then relay the live ones with no gap and no
/// repeat (the broadcast is subscribed before the replay; an id already sent is dropped). A
/// stream that falls behind reads the table again. A run with no task: replay, its status,
/// and the stream ends.
pub(crate) async fn stream_frames(state: &AppState, q: StreamQuery) -> Result<Frames, ApiError> {
    let run = run_or_404(state, q.run).await?;
    let root = run.root_run_id;
    let live_rx = agent::live(root).map(|h| h.tx.subscribe());
    let (tx, rx) = mpsc::channel::<Frame>(256);
    let pool = state.pool.clone();
    let state = state.clone();
    tokio::spawn(async move {
        let mut last = q.after.unwrap_or(0);
        // Every stored event after `last`; false when the consumer is gone.
        async fn catch_up(pool: &sqlx::PgPool, root: Uuid, last: &mut i64, tx: &mpsc::Sender<Frame>) -> bool {
            loop {
                let page = match store::list_events(pool, root, None, *last, EVENTS_PAGE).await {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::warn!("lab agent stream: reading events failed: {e:#}");
                        return true;
                    }
                };
                let n = page.len();
                for e in page {
                    *last = e.id;
                    if tx.send(frame(&LiveEvent::from_row(&e))).await.is_err() {
                        return false;
                    }
                }
                if (n as i64) < EVENTS_PAGE {
                    return true;
                }
            }
        }
        if !catch_up(&pool, root, &mut last, &tx).await {
            return;
        }
        if let Some(mut rx) = live_rx {
            loop {
                match rx.recv().await {
                    Ok(ev) => {
                        if let Some(id) = ev.id {
                            if id <= last {
                                continue;
                            }
                            last = id;
                        }
                        if tx.send(frame(&ev)).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        if !catch_up(&pool, root, &mut last, &tx).await {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        if !catch_up(&pool, root, &mut last, &tx).await {
                            return;
                        }
                        break;
                    }
                }
            }
        }
        // The run has no task (any more): say where it stands, then end.
        if let Ok(Some(r)) = store::get_agent_run(&state.pool, root).await {
            let (status, waiting) = agent::status_of(&r);
            let ev = LiveEvent {
                id: None,
                run_id: root,
                kind: "status",
                at: agent::rfc3339(time::OffsetDateTime::now_utc()),
                data: json!({ "status": status, "waiting": waiting }),
            };
            let _ = tx.send(frame(&ev)).await;
        }
    });
    Ok(Box::pin(tokio_stream::wrappers::ReceiverStream::new(rx)))
}

async fn stream(
    State(state): State<AppState>,
    Query(q): Query<StreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    Ok(crate::sse::respond(stream_frames(&state, q).await?))
}
