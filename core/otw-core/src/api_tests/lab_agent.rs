//! Lab agent: the chat's run is unchanged through the shared loop, and a Lab run is detached,
//! goes past the chat's round cap, pauses, resumes, stops, survives a restart, registers what
//! it creates, offloads big results and is billed as the Lab's.
//!
//! The loop is driven by a scripted provider (`agent::scripted`): a provider row whose base URL
//! is `scripted://<name>`. No network call is made.

use std::time::Duration;

use axum::http::StatusCode;
use axum::Router;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::{app, request, send, signed_in, state_over};
use crate::agent::provider::{Block, ChatRequest, ProviderEvent, Role, StopReason};
use crate::agent::scripted::{self, Turn};
use crate::AppState;

struct Lab {
    app: Router,
    cookie: String,
    pool: PgPool,
    state: AppState,
    study: Value,
}

impl Lab {
    /// An admin, a scripted provider on the default agent, and one study.
    async fn new(pool: &PgPool, script: &str) -> Self {
        let cookie = signed_in(pool).await;
        let state = state_over(pool.clone()).await;
        let input = otw_store::agent::ProviderInput {
            kind: "openai_compat".into(),
            label: "scripted".into(),
            base_url: format!("scripted://{script}"),
            default_model: "m".into(),
            enabled: true,
            ..Default::default()
        };
        let provider = otw_store::agent::add_provider(pool, &state.cipher, &input).await.unwrap();
        let default = otw_store::agent::default_agent(pool).await.unwrap();
        sqlx::query("UPDATE agent_agents SET provider_id = $1 WHERE id = $2")
            .bind(provider.id)
            .bind(default.id)
            .execute(pool)
            .await
            .unwrap();
        let app = app(state.clone());
        let mut lab = Lab { app, cookie, pool: pool.clone(), state, study: Value::Null };
        lab.study = lab.ok("POST", "/api/lab/studies", Some(json!({ "title": "BTC vol" }))).await;
        lab
    }

    async fn call(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let body = body.map(|b| b.to_string());
        send(&self.app, request(method, path, body.as_deref(), Some(&self.cookie), &[])).await
    }

    async fn ok(&self, method: &str, path: &str, body: Option<Value>) -> Value {
        let (status, v) = self.call(method, path, body).await;
        assert!(status.is_success(), "{method} {path}: {status} {v}");
        v
    }

    fn study_id(&self) -> Uuid {
        self.study["id"].as_str().unwrap().parse().unwrap()
    }

    fn code(&self) -> String {
        self.study["code"].as_str().unwrap().to_string()
    }

    async fn settings(&self, s: Value) {
        self.ok("PUT", &format!("/api/lab/studies/{}/agent/settings", self.study_id()), Some(s)).await;
    }

    async fn start(&self, goal: &str) -> Uuid {
        let v = self.ok("POST", &format!("/api/lab/studies/{}/agent/runs", self.study_id()), Some(json!({ "goal": goal }))).await;
        v["id"].as_str().unwrap().parse().unwrap()
    }

    async fn run(&self, id: Uuid) -> Value {
        self.ok("GET", &format!("/api/lab/agent-runs/{id}"), None).await
    }

    /// Wait until the run reports `status`.
    async fn until(&self, id: Uuid, status: &str) -> Value {
        for _ in 0..1500 {
            let r = self.run(id).await;
            if r["status"] == status {
                return r;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("run {id} never reached {status}: {}", self.run(id).await);
    }

    /// Wait until the run's live task is gone (its last status written).
    async fn settled(&self, id: Uuid) {
        for _ in 0..1500 {
            if crate::lab::agent::live(id).is_none() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("run {id} never settled");
    }

    async fn events(&self, id: Uuid, after: i64) -> Vec<Value> {
        let v = self.ok("GET", &format!("/api/lab/agent-runs/{id}/events?after={after}&limit=500"), None).await;
        v["events"].as_array().unwrap().clone()
    }

    async fn rows(&self, conversation: &str) -> Vec<otw_store::agent::Message> {
        otw_store::agent::list_messages(&self.pool, conversation.parse().unwrap()).await.unwrap()
    }

    async fn token(&self, perms: Value) -> Uuid {
        let (t, _) = otw_store::mcp::create_token(&self.pool, "lab tests", &perms, None, false).await.unwrap();
        t.id
    }
}

fn kinds(events: &[Value]) -> Vec<&str> {
    events.iter().map(|e| e["kind"].as_str().unwrap()).collect()
}

/// The text of the last user-side blocks of a request (tool results and text).
fn last_user_text(req: &ChatRequest) -> String {
    let m = req.messages.last().unwrap();
    assert_eq!(m.role, Role::User);
    m.blocks
        .iter()
        .map(|b| match b {
            Block::Text { text } => text.clone(),
            Block::ToolResult { content, .. } => content.clone(),
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The result text of the tool call `id` in a request's history.
fn tool_result(req: &ChatRequest, id: &str) -> String {
    for m in &req.messages {
        for b in &m.blocks {
            if let Block::ToolResult { tool_use_id, content, .. } = b {
                if tool_use_id == id {
                    return content.clone();
                }
            }
        }
    }
    panic!("no result for {id}");
}

async fn frames_of(state: &AppState, q: crate::lab_agent_api::StreamQuery) -> crate::sse::Frames {
    match crate::lab_agent_api::stream_frames(state, q).await {
        Ok(f) => f,
        Err(e) => panic!("{}", e.message()),
    }
}

fn unique(name: &str) -> String {
    format!("{name}-{}", Uuid::new_v4())
}

/// The chat's run through the refactored loop: the same frames, in the same order, with the
/// same payloads, and the same rows stored.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_chat_run_streams_the_same_frames(pool: PgPool) {
    let name = unique("chat");
    scripted::register(&name, |_, n| match n {
        0 => Turn::tool("t1", "memory_search", json!({ "query": "zzz" })),
        _ => Turn::text("all good"),
    });
    let lab = Lab::new(&pool, &name).await;
    let default = otw_store::agent::default_agent(&pool).await.unwrap();
    let conv = otw_store::agent::create_conversation(&pool, default.id, None).await.unwrap();
    let guard = crate::agent::run::RunGuard::acquire(conv.id).unwrap();
    let cfg = match crate::agent_api::prepare_run(&lab.state, conv.id, "hello", None, true, guard).await {
        Ok(c) => c,
        Err(e) => panic!("{}", e.message()),
    };
    assert_eq!((cfg.start_round, cfg.max_tool_rounds), (0, 40));
    let mut rx = crate::agent::run::run_frames(cfg);
    let mut frames = Vec::new();
    while let Some(f) = rx.recv().await {
        frames.push((f.event, f.data));
    }
    assert_eq!(
        frames,
        vec![
            ("tool", json!({ "id": "t1", "name": "memory_search", "input": { "query": "zzz" }, "result": "no memory matches \"zzz\"", "is_error": false })),
            ("delta", json!({ "text": "all good" })),
            ("done", json!({ "stop": "end_turn", "input_tokens": 20, "output_tokens": 10, "cache_write_tokens": 4, "cache_read_tokens": 6, "cost_usd": null })),
        ]
    );
    let rows = otw_store::agent::list_messages(&pool, conv.id).await.unwrap();
    let roles: Vec<&str> = rows.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, ["user", "assistant", "tool", "assistant"]);
    assert_eq!(rows[1].content, json!([{ "type": "tool_use", "id": "t1", "name": "memory_search", "input": { "query": "zzz" } }]));
    let source: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT source FROM agent_messages").fetch_all(&pool).await.unwrap();
    assert_eq!(source, vec![("chat".to_string(),)]);
}

/// A Lab run goes past the chat's 40 rounds, records its events, is billed as the Lab's, and
/// its conversation stays out of the chat list.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_lab_run_goes_past_forty_rounds(pool: PgPool) {
    let name = unique("long");
    let seen = scripted::register(&name, |_, n| {
        if n < 45 {
            Turn::tool(&format!("t{n}"), "lab_notes_read", json!({ "section": "goal" }))
        } else {
            Turn::text("finished")
        }
    });
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("Is volatility mean reverting?").await;
    // One main run per study.
    let (status, _) = lab.call("POST", &format!("/api/lab/studies/{}/agent/runs", lab.study_id()), Some(json!({ "goal": "again" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["rounds"], 45);
    assert_eq!(run["max_tool_rounds"], 500);
    assert_eq!(run["result"]["summary"], "finished");
    assert_eq!(run["usage"]["input_tokens"], 460);
    assert_eq!(run["usage"]["requests"], 46);
    assert_eq!(run["usage_total"], run["usage"]);
    assert_eq!(run["waiting"], false);
    assert_eq!(seen.lock().unwrap().len(), 46);
    // The goal is in the notes the model read, and in its prompt the Lab rules and the brief.
    let first = seen.lock().unwrap()[0].clone();
    assert!(first.system.contains("## Lab rules") && first.system.contains("## Study brief"));
    assert!(first.tools.iter().any(|t| t.name == "lab_notes_write"));
    assert!(!first.tools.iter().any(|t| t.name == "lab_run_code"), "the sandbox tool is not offered");
    assert_eq!(tool_result(&seen.lock().unwrap()[1], "t0"), "Is volatility mean reverting?");

    let events = lab.events(id, 0).await;
    let k = kinds(&events);
    assert_eq!(k.iter().filter(|k| **k == "tool").count(), 45);
    assert_eq!(k.iter().filter(|k| **k == "turn").count(), 46);
    assert_eq!(k.first(), Some(&"status"));
    assert!(k.ends_with(&["done", "status"]), "{k:?}");
    assert_eq!(events.last().unwrap()["data"]["status"], "done");
    let ids: Vec<i64> = events.iter().map(|e| e["id"].as_i64().unwrap()).collect();
    assert!(ids.windows(2).all(|w| w[0] < w[1]), "ascending ids");
    for e in &events {
        for key in ["id", "run_id", "kind", "at", "data"] {
            assert!(e.get(key).is_some(), "{key} missing in {e}");
        }
    }

    // Billed as the Lab's, in the agent's usage breakdown and the Lab's own.
    let report = otw_store::agent::usage_breakdown(&pool, time::OffsetDateTime::UNIX_EPOCH, "day", 0, "?").await.unwrap();
    let lab_row = report.by_source.iter().find(|r| r.key == "lab").expect("lab usage");
    assert_eq!(lab_row.requests, 46);
    let usage = lab.ok("GET", &format!("/api/lab/studies/{}/agent/usage", lab.study_id()), None).await;
    assert_eq!(usage["total"]["input_tokens"], 460);
    assert_eq!(usage["by_role"]["main"]["requests"], 46);
    assert_eq!(usage["by_run"][0]["run_id"], json!(id));
    // The conversation is the Lab's.
    let convs = lab.ok("GET", "/api/agent/conversations", None).await;
    assert!(!convs.to_string().contains(run["conversation_id"].as_str().unwrap()));
    // The study list carries its agent's status and notes page.
    let studies = lab.ok("GET", "/api/lab/studies", None).await;
    assert_eq!(studies[0]["agent_status"], "done");
    assert!(studies[0]["notes_doc_id"].is_string());
}

/// The run lives in its own task: a stream consumer can come and go; a cursor replays only
/// what came after it, and nothing twice.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_detached_run_survives_its_consumer_and_replays_from_a_cursor(pool: PgPool) {
    use futures::StreamExt;
    let name = unique("detached");
    scripted::register(&name, |_, n| {
        if n < 8 {
            Turn::tool(&format!("t{n}"), "lab_notes_read", json!({}))
        } else {
            Turn::text("end")
        }
    });
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("goal").await;
    let q = crate::lab_agent_api::StreamQuery { run: id, after: None };
    let mut s = frames_of(&lab.state, q).await;
    let first = s.next().await.unwrap();
    assert_eq!(first.event, "status");
    drop(s);
    lab.until(id, "done").await;
    lab.settled(id).await;

    let all = lab.events(id, 0).await;
    let cut = all[all.len() - 4]["id"].as_i64().unwrap();
    let after = lab.events(id, cut).await;
    assert_eq!(after.len(), 3);
    assert!(after.iter().all(|e| e["id"].as_i64().unwrap() > cut));
    // The stream of a finished run: the same three, then where it stands, then the end.
    let q = crate::lab_agent_api::StreamQuery { run: id, after: Some(cut) };
    let frames: Vec<crate::sse::Frame> = frames_of(&lab.state, q).await.collect().await;
    assert_eq!(frames.len(), 4);
    for (f, e) in frames.iter().zip(&after) {
        let v: Value = serde_json::from_str(&f.data).unwrap();
        assert_eq!(&v, e);
    }
    let last: Value = serde_json::from_str(&frames[3].data).unwrap();
    assert_eq!((frames[3].event, &last["data"]["status"], &last["id"]), ("status", &json!("done"), &Value::Null));
}

/// Pause parks at a round boundary with a well formed history; resume goes on from the stored
/// messages with the notes re-read, and the rounds keep counting.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn pause_parks_at_a_boundary_and_resume_rereads_the_notes(pool: PgPool) {
    let name = unique("pause");
    let study_slot: std::sync::Arc<std::sync::Mutex<Option<Uuid>>> = Default::default();
    let slot = study_slot.clone();
    let seen = scripted::register(&name, move |_, n| match n {
        0 => Turn::tool("w", "lab_notes_write", json!({ "section": "plan", "mode": "replace", "text": "PLAN-XYZ" })),
        1 => Turn::tool("r1", "lab_notes_read", json!({ "section": "plan" })),
        2 => {
            if let Some(h) = slot.lock().unwrap().and_then(crate::lab::agent::live_in_study) {
                h.ask_pause();
            }
            Turn::tool("r2", "lab_notes_read", json!({}))
        }
        3 => Turn::tool("r3", "lab_notes_read", json!({ "section": "plan" })),
        _ => Turn::text("done after resume"),
    });
    let lab = Lab::new(&pool, &name).await;
    *study_slot.lock().unwrap() = Some(lab.study_id());
    let id = lab.start("goal").await;
    let run = lab.until(id, "paused").await;
    lab.settled(id).await;
    assert_eq!(run["rounds"], 3);
    assert_eq!(seen.lock().unwrap().len(), 3);
    let rows = lab.rows(run["conversation_id"].as_str().unwrap()).await;
    assert_eq!(rows.last().unwrap().role, "tool", "parked after the round's results were stored");
    let (status, _) = lab.call("POST", &format!("/api/lab/agent-runs/{id}/pause"), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "only a running run pauses");

    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/resume"), None).await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["rounds"], 4);
    let resumed = seen.lock().unwrap()[3].clone();
    let text = last_user_text(&resumed);
    assert!(text.starts_with("[resumed at "), "{text}");
    assert!(text.contains("PLAN-XYZ"), "the notes come back on resume: {text}");
    assert_eq!(tool_result(&resumed, "r1"), "PLAN-XYZ");
    let statuses: Vec<String> = lab
        .events(id, 0)
        .await
        .iter()
        .filter(|e| e["kind"] == "status")
        .map(|e| e["data"]["status"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(statuses, ["running", "paused", "running", "done"]);
}

/// A delete asks even in automatic mode, and the run waits for the answer with no timeout.
/// Stop while it waits: nothing is written and every pending call of the round is paired.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_delete_asks_in_automatic_mode_and_stop_pairs_the_pending_calls(pool: PgPool) {
    let name = unique("stop");
    scripted::register(&name, |_, n| match n {
        0 => Turn::tools(&[
            ("d1", "otw_write", json!({ "method": "DELETE", "path": "/api/scanner/hives/00000000-0000-0000-0000-000000000001" })),
            ("n2", "lab_notes_read", json!({})),
        ]),
        _ => Turn::text("never"),
    });
    let lab = Lab::new(&pool, &name).await;
    let token = lab.token(json!({ "scanner": "rwd" })).await;
    lab.settings(json!({ "mcp_token_id": token, "auto_mode": true })).await;
    let id = lab.start("goal").await;
    let mut run = Value::Null;
    for _ in 0..500 {
        run = lab.run(id).await;
        if run["waiting"] == true {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(run["waiting"], true, "{run}");
    let studies = lab.ok("GET", "/api/lab/studies", None).await;
    assert_eq!(studies[0]["agent_status"], "waiting");
    let confirm = lab.events(id, 0).await.into_iter().find(|e| e["kind"] == "confirm").unwrap();
    assert_eq!(confirm["data"]["destructive"], true);
    assert_eq!(confirm["data"]["conversation_id"], run["conversation_id"]);
    assert_eq!(confirm["data"]["id"], "d1");

    let v = lab.ok("POST", &format!("/api/lab/agent-runs/{id}/stop"), None).await;
    assert_eq!(v["status"], "stopping");
    lab.until(id, "stopped").await;
    lab.settled(id).await;
    let rows = lab.rows(run["conversation_id"].as_str().unwrap()).await;
    let last = rows.last().unwrap();
    assert_eq!(last.role, "tool");
    let ids: Vec<&str> = last.content.as_array().unwrap().iter().map(|b| b["tool_use_id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["d1", "n2"], "both calls of the round are paired");
    assert!(last.content[0]["content"].as_str().unwrap().contains("stopped"));
    assert_eq!(last.content[0]["is_error"], true);
    // A stopped run takes no pause, and a new run may start.
    let (status, _) = lab.call("POST", &format!("/api/lab/agent-runs/{id}/pause"), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

/// Stop ends a turn the provider keeps silent on, without waiting for the idle timeout.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn stop_ends_a_silent_turn(pool: PgPool) {
    let name = unique("silent");
    scripted::register(&name, |_, _| Turn::silent());
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("goal").await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/stop"), None).await;
    let started = std::time::Instant::now();
    lab.until(id, "stopped").await;
    assert!(started.elapsed() < Duration::from_secs(10));
}

/// After a restart a running row is interrupted; resume pairs the dangling call and goes on
/// from the stored messages.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_restart_interrupts_and_resume_continues_from_the_stored_messages(pool: PgPool) {
    let name = unique("restart");
    let seen = scripted::register(&name, |_, _| Turn::text("back on track"));
    let lab = Lab::new(&pool, &name).await;
    // What a process that died mid-round leaves: a running run, its tool call never answered.
    let default = otw_store::agent::default_agent(&pool).await.unwrap();
    let conv = otw_store::agent::create_lab_conversation(&pool, default.id, None, "t").await.unwrap();
    let id = otw_store::lab_agent::create_agent_run(
        &pool,
        &otw_store::lab_agent::NewAgentRun {
            study_id: lab.study_id(),
            actor: "agent",
            role: "main",
            goal: "the goal",
            conversation_id: conv.id,
            settings: &json!({}),
            parent_run_id: None,
            root_run_id: None,
        },
    )
    .await
    .unwrap();
    let origin = otw_store::agent::MsgOrigin { source: Some("lab".into()), ..Default::default() };
    otw_store::agent::add_message(&pool, conv.id, "user", &json!([{ "type": "text", "text": "Goal: the goal" }]), Default::default(), &origin).await.unwrap();
    let tool_use = json!([{ "type": "tool_use", "id": "x1", "name": "lab_notes_read", "input": {} }]);
    otw_store::agent::add_message(&pool, conv.id, "assistant", &tool_use, Default::default(), &origin).await.unwrap();

    crate::lab::agent::recover(&lab.state).await;
    let run = lab.run(id).await;
    assert_eq!(run["status"], "interrupted");
    assert_eq!(lab.events(id, 0).await.last().unwrap()["data"]["status"], "interrupted");
    // An interrupted run still holds the study's agent.
    let (status, _) = lab.call("POST", &format!("/api/lab/studies/{}/agent/runs", lab.study_id()), Some(json!({ "goal": "other" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);

    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/resume"), None).await;
    lab.until(id, "done").await;
    lab.settled(id).await;
    let req = seen.lock().unwrap()[0].clone();
    let roles: Vec<Role> = req.messages.iter().map(|m| m.role).collect();
    assert_eq!(roles, [Role::User, Role::Assistant, Role::User, Role::User]);
    assert_eq!(tool_result(&req, "x1"), "[tool call was not run: the run was interrupted]");
    assert!(last_user_text(&req).contains("[resumed at "));
}

/// A creation through the gateway is named for the study and linked to it as temporary with
/// the run, even when the model's pick drops the id; a write that fails registers nothing;
/// deleting the run with its temporary objects removes what it created.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_gateway_creation_is_prefixed_and_linked_and_a_failed_one_is_not(pool: PgPool) {
    let name = unique("create");
    scripted::register(&name, |_, n| match n {
        0 => Turn::tool("h1", "otw_write", json!({ "method": "POST", "path": "/api/scanner/hives", "body": { "name": "Momentum" }, "pick": ["name"] })),
        1 => Turn::tool("h2", "otw_write", json!({ "method": "POST", "path": "/api/scanner/hives", "body": { "name": "Bad", "color": 12 } })),
        _ => Turn::text("done"),
    });
    let lab = Lab::new(&pool, &name).await;
    let token = lab.token(json!({ "scanner": "rwd" })).await;
    lab.settings(json!({ "mcp_token_id": token, "auto_mode": true })).await;
    let id = lab.start("goal").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    let names: Vec<(String,)> = sqlx::query_as("SELECT name FROM scanner_hives").fetch_all(&pool).await.unwrap();
    assert_eq!(names, vec![(format!("lab:{}/Momentum", lab.code()),)]);
    let links = otw_store::lab::list_links(&pool, lab.study_id(), None, None).await.unwrap();
    let hives: Vec<_> = links.iter().filter(|l| l.module == "scanner").collect();
    assert_eq!(hives.len(), 1, "the failed write registered nothing");
    assert!(hives[0].temporary);
    assert_eq!(hives[0].created_by, "agent");
    assert_eq!(hives[0].run_id, Some(id));
    let rows = lab.rows(run["conversation_id"].as_str().unwrap()).await;
    let results: Vec<&Value> = rows.iter().filter(|m| m.role == "tool").map(|m| &m.content[0]).collect();
    assert_eq!(results[0]["is_error"], false);
    assert_eq!(results[1]["is_error"], true, "{}", results[1]);
    let k = kinds(&lab.events(id, 0).await).join(",");
    assert!(k.contains("link"), "{k}");

    lab.ok("DELETE", &format!("/api/lab/agent-runs/{id}?delete_temporary=true"), None).await;
    let left: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM scanner_hives").fetch_one(&pool).await.unwrap();
    assert_eq!(left.0, 0);
    let (status, _) = lab.call("GET", &format!("/api/lab/agent-runs/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let conv: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM agent_conversations WHERE kind = 'lab'").fetch_one(&pool).await.unwrap();
    assert_eq!(conv.0, 0, "the run's conversation went with it");
}

/// A tool result over the study's threshold becomes a piece; the model, the feed and the
/// transcript get its head and the reference.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_big_tool_result_is_offloaded_to_a_piece(pool: PgPool) {
    let name = unique("offload");
    let seen = scripted::register(&name, |req, n| match n {
        0 => Turn::tool("c", "lab_table_create", json!({ "title": "Notes table", "columns": [{ "name": "note" }] })),
        1 => {
            let table: Value = serde_json::from_str(&tool_result(req, "c")).unwrap();
            let rows: Vec<Value> = (0..50).map(|i| json!({ "note": format!("{i} {}", "y".repeat(100)) })).collect();
            Turn::tool("a", "lab_table_append", json!({ "table_id": table["table_id"], "rows": rows }))
        }
        2 => {
            let table: Value = serde_json::from_str(&tool_result(req, "c")).unwrap();
            let path = format!("/api/databases/{}", table["table_id"].as_str().unwrap());
            Turn::tool("big", "otw_read", json!({ "path": path }))
        }
        _ => Turn::text("done"),
    });
    let lab = Lab::new(&pool, &name).await;
    let token = lab.token(json!({ "editor": "r" })).await;
    lab.settings(json!({ "mcp_token_id": token, "offload_chars": 2000 })).await;
    let id = lab.start("goal").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    let append: Value = serde_json::from_str(&tool_result(&seen.lock().unwrap()[2], "a")).unwrap();
    assert_eq!((append["appended"].clone(), append["total_rows"].clone()), (json!(50), json!(50)));
    let reference = tool_result(&seen.lock().unwrap()[3], "big");
    assert!(reference.len() < 2000, "{}", reference.len());
    assert!(reference.contains("[full result: piece "), "{reference}");
    let pieces = otw_store::lab::list_pieces(&pool, lab.study_id()).await.unwrap();
    assert_eq!(pieces.len(), 1);
    let p = &pieces[0];
    assert_eq!((p.kind.as_str(), p.created_by.as_str(), p.run_id), ("export", "agent", Some(id)));
    assert!(p.size > 5000);
    assert!(reference.contains(&p.id.to_string()));
    // The stored transcript holds the reference too.
    let rows = lab.rows(run["conversation_id"].as_str().unwrap()).await;
    assert!(rows.iter().any(|m| m.content.to_string().contains("[full result: piece ")));
    let events = lab.events(id, 0).await;
    let table_events: Vec<&Value> = events.iter().filter(|e| e["kind"] == "table").collect();
    assert_eq!(table_events.iter().map(|e| e["data"]["rows_added"].as_i64().unwrap()).collect::<Vec<_>>(), [0, 50]);
    assert!(events.iter().any(|e| e["kind"] == "piece"));
    // The table is the study's, linked as written by the agent with its run.
    let links = otw_store::lab::list_links(&pool, lab.study_id(), Some(false), None).await.unwrap();
    assert_eq!((links[0].kind.as_str(), links[0].created_by.as_str(), links[0].run_id), ("database", "agent", Some(id)));
}

/// A message sent while the run is live is injected at the next boundary, stored, and
/// replayed as a `user` event; one sent after the end continues the same conversation.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn messages_steer_a_live_run_and_continue_a_finished_one(pool: PgPool) {
    let name = unique("steer");
    let gate = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let g = gate.clone();
    let seen = scripted::register(&name, move |req, n| {
        let last = last_user_text(req);
        if last.contains("STEER") || last.contains("AFTER") {
            return Turn::text("ok");
        }
        if !g.load(std::sync::atomic::Ordering::SeqCst) || n < 60 {
            std::thread::sleep(Duration::from_millis(10));
            Turn::tool(&format!("t{n}"), "lab_notes_read", json!({}))
        } else {
            Turn::text("gave up")
        }
    });
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("goal").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let v = lab.ok("POST", &format!("/api/lab/agent-runs/{id}/message"), Some(json!({ "text": "STEER now" }))).await;
    assert_eq!(v["queued"], true);
    gate.store(true, std::sync::atomic::Ordering::SeqCst);
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["result"]["summary"], "ok");
    let users: Vec<Value> = lab.events(id, 0).await.into_iter().filter(|e| e["kind"] == "user").collect();
    assert_eq!(users[0]["data"]["text"], "STEER now");

    let v = lab.ok("POST", &format!("/api/lab/agent-runs/{id}/message"), Some(json!({ "text": "AFTER the end" }))).await;
    assert_eq!(v["status"], "running");
    lab.until(id, "done").await;
    lab.settled(id).await;
    let n = seen.lock().unwrap().len();
    let last = seen.lock().unwrap()[n - 1].clone();
    assert!(last_user_text(&last).contains("AFTER the end"));
}

/// Settings: unknown keys and out of range values are refused by name; ids must exist; the
/// answer carries the effective values with no provider chosen by the code.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn settings_are_checked_and_resolved(pool: PgPool) {
    let name = unique("settings");
    scripted::register(&name, |_, _| Turn::text("x"));
    let lab = Lab::new(&pool, &name).await;
    let path = format!("/api/lab/studies/{}/agent/settings", lab.study_id());
    let v = lab.ok("GET", &path, None).await;
    assert_eq!(v["settings"], json!({}));
    assert_eq!(v["effective"]["context_tokens"], 200_000);
    assert_eq!(v["effective"]["compact_at"], 140_000);
    assert_eq!(v["effective"]["max_tool_rounds"], 500);
    assert_eq!(v["effective"]["model"], "m");
    let (status, e) = lab.call("PUT", &path, Some(json!({ "bogus": 1 }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(e.to_string().contains("bogus"), "{e}");
    let (status, e) = lab.call("PUT", &path, Some(json!({ "persona_id": Uuid::new_v4() }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(e.to_string().contains("persona_id"), "{e}");
    let v = lab.ok("PUT", &path, Some(json!({ "max_tool_rounds": 2000, "auto_mode": true }))).await;
    assert_eq!(v["settings"], json!({ "max_tool_rounds": 2000, "auto_mode": true }));
    assert_eq!(v["effective"]["max_tool_rounds"], 2000);
    // The flat main values, and each role's resolved pair.
    assert_eq!(v["effective"]["main"]["model"], "m");
    assert_eq!(v["effective"]["main"]["provider_label"], v["effective"]["provider_label"]);
    assert_eq!(v["effective"]["subagent"]["model"], "m", "a sub-agent inherits the main model");
    assert_eq!(v["effective"]["summary"]["model"], "m");
    let v = lab.ok("PUT", &path, Some(json!({ "summary_model": "small", "subagent": { "model": "sub" } }))).await;
    assert_eq!((v["effective"]["summary"]["model"].clone(), v["effective"]["subagent"]["model"].clone()), (json!("small"), json!("sub")));
    // The envelope: the Lab's by default, a token needs its id.
    assert_eq!(v["effective"]["envelope"], "lab");
    assert_eq!(v["effective"]["envelope_name"], "Lab research");
    let (status, e) = lab.call("PUT", &path, Some(json!({ "envelope": "token" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(e.to_string().contains("mcp_token_id"), "{e}");
    let token = lab.token(json!({ "editor": "r" })).await;
    let v = lab.ok("PUT", &path, Some(json!({ "mcp_token_id": token }))).await;
    assert_eq!((v["effective"]["envelope"].clone(), v["effective"]["mcp_token_id"].clone()), (json!("token"), json!(token)));
}

/// The Lab research envelope: made on first need with research levels and no secret, used
/// by a run's conversation by default, never by the network endpoint; `none` uses no token.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_run_reaches_other_modules_through_the_lab_envelope(pool: PgPool) {
    let name = unique("envelope");
    scripted::register(&name, |_, _| Turn::text("done"));
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("goal").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    let tokens = otw_store::mcp::list_tokens(&pool).await.unwrap();
    let env: Vec<_> = tokens.iter().filter(|t| t.name == crate::lab::envelope::NAME).collect();
    assert_eq!(env.len(), 1, "made once, listed like any token");
    let env = env[0];
    assert_eq!((env.prefix.as_str(), env.external, env.expires_at), ("internal", false, None));
    assert_eq!(env.permissions, crate::lab::envelope::default_permissions());
    assert!(env.permissions.get("robots").is_none());
    assert_eq!(env.permissions["lab"], "rw");
    assert_eq!(env.permissions["journal"], "r");
    // Its conversation works under it.
    let conv = otw_store::agent::get_conversation(&pool, run["conversation_id"].as_str().unwrap().parse().unwrap()).await.unwrap().unwrap();
    assert_eq!(conv.mcp_token_id, Some(env.id));
    // No bearer can present it: the lookup compares SHA-256 digests, and its stored value is
    // not one.
    assert!(otw_store::mcp::is_internal(&pool, env.id).await.unwrap());
    let stored: (String,) = sqlx::query_as("SELECT token_hash FROM mcp_tokens WHERE id = $1").bind(env.id).fetch_one(&pool).await.unwrap();
    for guess in [stored.0.clone(), env.id.to_string(), "internal".to_string(), String::new()] {
        assert!(otw_store::mcp::find_by_token(&pool, &guess).await.unwrap().is_none(), "{guess}");
    }
    // A second run reuses it; `none` runs with no token at all.
    let path = format!("/api/lab/studies/{}/agent/settings", lab.study_id());
    lab.ok("PUT", &path, Some(json!({ "envelope": "none" }))).await;
    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/message"), Some(json!({ "text": "again" }))).await;
    lab.until(id, "done").await;
    lab.settled(id).await;
    let conv = otw_store::agent::get_conversation(&pool, conv.id).await.unwrap().unwrap();
    assert_eq!(conv.mcp_token_id, None);
    let count = otw_store::mcp::list_tokens(&pool).await.unwrap().iter().filter(|t| t.name == crate::lab::envelope::NAME).count();
    assert_eq!(count, 1);
}

/// The reasoning signature travels from the stream to the stored turn when the Lab asks for
/// replay; the chat stores what it always stored.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_signed_thinking_block_is_kept_for_replay(pool: PgPool) {
    let name = unique("thinking");
    let seen = scripted::register(&name, |_, n| match n {
        0 => Turn::of(
            vec![
                ProviderEvent::ThinkingDelta("hmm".into()),
                ProviderEvent::ThinkingSignature("sig".into()),
                ProviderEvent::ToolUse { id: "t".into(), name: "lab_notes_read".into(), input: json!({}) },
            ],
            StopReason::ToolUse,
        ),
        _ => Turn::text("done"),
    });
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("goal").await;
    lab.until(id, "done").await;
    lab.settled(id).await;
    let second = seen.lock().unwrap()[1].clone();
    assert_eq!(second.params["replay_thinking"], true);
    let assistant = second.messages.iter().find(|m| m.role == Role::Assistant).unwrap();
    assert!(matches!(&assistant.blocks[0], Block::Thinking { signature: Some(s), .. } if s == "sig"));
}

// ── Sub-agents ───────────────────────────────────────────────────────────────

/// The task title of a sub-agent's request (its first message starts `Task: <title>`), or
/// `None` for the main run.
fn sub_title(req: &ChatRequest) -> Option<String> {
    if !req.system.contains("## Sub-agent") {
        return None;
    }
    let first = req.messages.first()?;
    first.blocks.iter().find_map(|b| match b {
        Block::Text { text } => text.strip_prefix("Task: ").map(|t| t.lines().next().unwrap_or("").to_string()),
        _ => None,
    })
}

fn assistant_turns(req: &ChatRequest) -> usize {
    req.messages.iter().filter(|m| m.role == Role::Assistant).count()
}

/// The largest number of the runs that were open at the same moment.
fn max_overlap(spans: &[(time::OffsetDateTime, time::OffsetDateTime)]) -> usize {
    let mut edges: Vec<(time::OffsetDateTime, i32)> = Vec::new();
    for (a, b) in spans {
        edges.push((*a, 1));
        edges.push((*b, -1));
    }
    // An end and a start at the same instant: the end first.
    edges.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.cmp(&y.1)));
    let (mut cur, mut max) = (0i32, 0i32);
    for (_, d) in edges {
        cur += d;
        max = max.max(cur);
    }
    max as usize
}

/// One spawn call of five tasks with at most two at a time: each sub-agent works in its own
/// conversation with its own tools (no spawning, `lab_return`), what it creates is its own,
/// and the parent gets only the structured results; usage is split by role.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_spawn_runs_bounded_subagents_and_returns_only_their_results(pool: PgPool) {
    let name = unique("spawn");
    let seen = scripted::register(&name, |req, _| {
        let n = assistant_turns(req);
        match sub_title(req).as_deref() {
            None => match n {
                0 => Turn::tool("c", "lab_table_create", json!({ "title": "Results", "columns": [{ "name": "asset" }, { "name": "sharpe", "type": "number" }] })),
                1 => {
                    let table: Value = serde_json::from_str(&tool_result(req, "c")).unwrap();
                    Turn::tool("s", "lab_spawn_subagents", json!({ "tasks": [
                        { "title": "T-spawn", "instructions": "try to spawn" },
                        { "title": "T-table", "instructions": "fill the table", "table_id": table["table_id"] },
                        { "title": "T-many", "instructions": "many rows" },
                        { "title": "T-a", "instructions": "make a table of your own" },
                        { "title": "T-implicit", "instructions": "end without lab_return" },
                    ] }))
                }
                _ => Turn::text("all done"),
            },
            Some("T-spawn") => match n {
                0 => Turn::tool("x", "lab_spawn_subagents", json!({ "tasks": [{ "title": "nested", "instructions": "no" }] })),
                _ => Turn::tool("r", "lab_return", json!({ "summary": "could not nest", "status": "ok" })),
            },
            Some("T-table") => Turn::tool("r", "lab_return", json!({ "summary": "two rows", "status": "ok", "rows": [
                { "asset": "BTC", "sharpe": 1.2 }, { "asset": "ETH", "sharpe": 0.8 },
            ] })),
            Some("T-many") => {
                let rows: Vec<Value> = (0..60).map(|i| json!({ "i": i })).collect();
                Turn::tool("r", "lab_return", json!({ "summary": "sixty rows", "status": "partial", "rows": rows, "notes": "see the piece" }))
            }
            Some("T-a") => match n {
                0 => Turn::of(
                    vec![
                        ProviderEvent::TextDelta("SECRET-CHILD-CONTEXT".into()),
                        ProviderEvent::ToolUse { id: "t".into(), name: "lab_table_create".into(), input: json!({ "title": "Sub table", "columns": [] }) },
                    ],
                    StopReason::ToolUse,
                ),
                _ => Turn::tool("r", "lab_return", json!({ "summary": "sum T-a", "status": "ok", "rows": [{ "x": 1 }] })),
            },
            Some(_) => Turn::text("implicit end"),
        }
    });
    let lab = Lab::new(&pool, &name).await;
    lab.settings(json!({ "max_parallel_subagents": 2 })).await;
    let id = lab.start("compare assets").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["result"]["summary"], "all done");

    let reqs = seen.lock().unwrap().clone();
    let main: Vec<&ChatRequest> = reqs.iter().filter(|r| sub_title(r).is_none()).collect();
    assert_eq!(main.len(), 3);
    assert!(main[0].tools.iter().any(|t| t.name == "lab_spawn_subagents"));
    assert!(!main[0].tools.iter().any(|t| t.name == "lab_return"));
    // The parent reads the structured results and nothing of the sub-agents' own context.
    for r in &main {
        let all = serde_json::to_string(&r.messages).unwrap();
        assert!(!all.contains("SECRET-CHILD"), "a sub-agent's context reached the parent");
    }
    let results: Value = serde_json::from_str(&tool_result(main[2], "s")).unwrap();
    let titles: Vec<&str> = results.as_array().unwrap().iter().map(|e| e["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["T-spawn", "T-table", "T-many", "T-a", "T-implicit"]);
    let by = |t: &str| results.as_array().unwrap().iter().find(|e| e["title"] == t).unwrap().clone();
    assert_eq!((by("T-spawn")["status"].clone(), by("T-spawn")["summary"].clone()), (json!("done"), json!("could not nest")));
    let table = by("T-table");
    assert_eq!((table["status"].clone(), table["rows_added"].clone()), (json!("done"), json!(2)));
    assert!(table["table_id"].is_string() && table.get("rows").is_none());
    let many = by("T-many");
    assert_eq!((many["status"].clone(), many["notes"].clone()), (json!("partial"), json!("see the piece")));
    assert!(many["rows_piece_id"].is_string() && many.get("rows").is_none());
    let a = by("T-a");
    assert_eq!((a["status"].clone(), a["rows"].clone()), (json!("done"), json!([{ "x": 1 }])));
    assert_eq!(a["usage"]["requests"], 2);
    let implicit = by("T-implicit");
    assert_eq!((implicit["status"].clone(), implicit["summary"].clone()), (json!("partial"), json!("implicit end")));

    // A sub-agent has its own tools: no spawning, no notes or report writing, lab_return.
    let child_req = reqs.iter().find(|r| sub_title(r).as_deref() == Some("T-spawn")).unwrap();
    let names: Vec<&str> = child_req.tools.iter().map(|t| t.name.as_str()).collect();
    assert!(names.contains(&"lab_return") && names.contains(&"lab_notes_read"));
    for absent in ["lab_spawn_subagents", "lab_notes_write", "lab_report_write"] {
        assert!(!names.contains(&absent), "{absent} offered to a sub-agent");
    }
    let nested = reqs.iter().find(|r| sub_title(r).as_deref() == Some("T-spawn") && assistant_turns(r) == 1).unwrap();
    assert!(tool_result(nested, "x").contains("cannot start sub-agents"));

    // The rows went to the main table; the many rows to a JSON piece of the sub-agent.
    let rows = otw_store::databases::load(&pool, table["table_id"].as_str().unwrap().parse().unwrap()).await.unwrap().rows;
    assert_eq!(rows.len(), 2);
    let piece = otw_store::lab::get_piece(&pool, many["rows_piece_id"].as_str().unwrap().parse().unwrap()).await.unwrap().unwrap();
    assert_eq!((piece.created_by.as_str(), piece.run_id.map(|r| r.to_string())), ("subagent", many["run_id"].as_str().map(str::to_string)));

    // What a sub-agent creates is linked as its own.
    let a_run: Uuid = a["run_id"].as_str().unwrap().parse().unwrap();
    let links = otw_store::lab::list_links(&pool, lab.study_id(), None, None).await.unwrap();
    let sub_link = links.iter().find(|l| l.created_by == "subagent").expect("a sub-agent's link");
    assert_eq!(sub_link.run_id, Some(a_run));

    // The run lists its children, the feed has their events and the parent's subagent events.
    let run = lab.run(id).await;
    let children = run["children"].as_array().unwrap();
    assert_eq!(children.len(), 5);
    assert!(children.iter().all(|c| c["status"] == "done"), "{children:?}");
    let child = lab.run(a_run).await;
    assert_eq!((child["role"].clone(), child["parent_run_id"].clone(), child["root_run_id"].clone()), (json!("subagent"), json!(id), json!(id)));
    let events = lab.events(id, 0).await;
    let sub_events: Vec<&Value> = events.iter().filter(|e| e["kind"] == "subagent").collect();
    assert_eq!(sub_events.len(), 10, "running then done for each");
    assert!(sub_events.iter().all(|e| e["run_id"] == json!(id)));
    let done_a = sub_events.iter().find(|e| e["data"]["run_id"] == json!(a_run) && e["data"]["status"] == "done").unwrap();
    assert_eq!(done_a["data"]["summary"], "sum T-a");
    assert!(events.iter().any(|e| e["kind"] == "turn" && e["run_id"] == json!(a_run)));
    assert!(!events.iter().any(|e| e["kind"] == "delta"), "deltas are never stored");
    // A sub-agent on its own: its run reads by id, its events by `run`, from either id.
    let own = lab.ok("GET", &format!("/api/lab/agent-runs/{a_run}/events?run={a_run}"), None).await;
    let own = own["events"].as_array().unwrap();
    assert!(!own.is_empty() && own.iter().all(|e| e["run_id"] == json!(a_run)), "{own:?}");
    let via_root = lab.ok("GET", &format!("/api/lab/agent-runs/{id}/events?run={a_run}"), None).await;
    assert_eq!(via_root["events"].as_array().unwrap().len(), own.len());
    let (status, _) = lab.call("GET", &format!("/api/lab/agent-runs/{id}/events?run={}", Uuid::new_v4()), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Each turn carries the round it opens, live.
    let turns: Vec<&Value> = events.iter().filter(|e| e["kind"] == "turn" && e["run_id"] == json!(id)).collect();
    assert!(turns.iter().all(|t| t["data"]["round"].is_u64()), "{turns:?}");

    // At most two at a time, and two did run together.
    let spans: Vec<(time::OffsetDateTime, Option<time::OffsetDateTime>)> =
        sqlx::query_as("SELECT started_at, finished_at FROM lab_runs WHERE parent_run_id = $1 AND action_id = 'agent'")
            .bind(id)
            .fetch_all(&pool)
            .await
            .unwrap();
    let spans: Vec<_> = spans.into_iter().map(|(a, b)| (a, b.unwrap())).collect();
    assert_eq!(spans.len(), 5);
    assert_eq!(max_overlap(&spans), 2);

    // Usage by role: the parent's three turns, the sub-agents' seven.
    let usage = lab.ok("GET", &format!("/api/lab/studies/{}/agent/usage", lab.study_id()), None).await;
    assert_eq!(usage["by_role"]["main"]["requests"], 3);
    assert_eq!(usage["by_role"]["subagent"]["requests"], 7);
    assert_eq!(usage["total"]["requests"], 10);
    assert_eq!(run["usage"]["requests"], 3, "a run's usage is its own");
    assert_eq!(run["usage_total"]["requests"], 10, "usage_total includes its children");
    // The list means the same.
    let listed = lab.ok("GET", &format!("/api/lab/studies/{}/agent/runs", lab.study_id()), None).await;
    assert_eq!((listed[0]["usage"]["requests"].clone(), listed[0]["usage_total"]["requests"].clone()), (json!(3), json!(10)));
}

/// A stop of the root reaches its sub-agents at once, even mid-turn.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_stop_reaches_the_subagents(pool: PgPool) {
    let name = unique("substop");
    scripted::register(&name, |req, _| match sub_title(req) {
        None => Turn::tool("s", "lab_spawn_subagents", json!({ "tasks": [
            { "title": "slow-1", "instructions": "x" }, { "title": "slow-2", "instructions": "y" },
        ] })),
        Some(_) => Turn::silent(),
    });
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("goal").await;
    for _ in 0..500 {
        let run = lab.run(id).await;
        let kids = run["children"].as_array().unwrap();
        if kids.len() == 2 && kids.iter().all(|c| c["status"] == "running") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/stop"), None).await;
    let run = lab.until(id, "stopped").await;
    lab.settled(id).await;
    let kids = lab.run(id).await["children"].as_array().unwrap().clone();
    assert_eq!(kids.len(), 2);
    assert!(kids.iter().all(|c| c["status"] == "stopped"), "{kids:?}");
    let rows = lab.rows(run["conversation_id"].as_str().unwrap()).await;
    let last = rows.last().unwrap();
    assert_eq!((last.role.as_str(), last.content[0]["tool_use_id"].as_str()), ("tool", Some("s")));
    let events = lab.events(id, 0).await;
    let stopped = events.iter().filter(|e| e["kind"] == "subagent" && e["data"]["status"] == "stopped").count();
    assert_eq!(stopped, 2);
}

/// After a restart, a resume completes the interrupted spawn: the sub-agent that had finished
/// keeps its result and is not run again, the one cut mid-task goes on, the one never
/// started starts; then the parent continues with all three results.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_resume_completes_an_interrupted_spawn_from_the_finished_subagents(pool: PgPool) {
    let name = unique("subresume");
    let seen = scripted::register(&name, |req, _| match sub_title(req).as_deref() {
        None => Turn::text("resumed done"),
        Some("B") => {
            assert!(last_user_text(req).contains("[resumed at "), "B goes on from where it was cut");
            Turn::tool("r", "lab_return", json!({ "summary": "B resumed", "status": "ok" }))
        }
        Some("C") => Turn::tool("r", "lab_return", json!({ "summary": "C fresh", "status": "ok" })),
        Some(other) => panic!("{other} must not run again"),
    });
    let lab = Lab::new(&pool, &name).await;
    let study = lab.study_id();
    let default = otw_store::agent::default_agent(&pool).await.unwrap();
    let origin = otw_store::agent::MsgOrigin { source: Some("lab".into()), ..Default::default() };
    let text = |t: &str| json!([{ "type": "text", "text": t }]);
    // The root, cut inside its spawn of three tasks.
    let conv = otw_store::agent::create_lab_conversation(&pool, default.id, None, "root").await.unwrap();
    let empty = json!({});
    let new_run = |conv: Uuid, role: &'static str, parent: Option<Uuid>, root: Option<Uuid>, goal: &'static str| otw_store::lab_agent::NewAgentRun {
        study_id: study,
        actor: if role == "main" { "agent" } else { "subagent" },
        role,
        goal,
        conversation_id: conv,
        settings: &empty,
        parent_run_id: parent,
        root_run_id: root,
    };
    let root = otw_store::lab_agent::create_agent_run(&pool, &new_run(conv.id, "main", None, None, "the goal")).await.unwrap();
    otw_store::agent::add_message(&pool, conv.id, "user", &text("Goal: the goal"), Default::default(), &origin).await.unwrap();
    let tasks = json!({ "tasks": [
        { "title": "A", "instructions": "a" }, { "title": "B", "instructions": "b" }, { "title": "C", "instructions": "c" },
    ] });
    let call = json!([{ "type": "tool_use", "id": "sp", "name": "lab_spawn_subagents", "input": tasks }]);
    otw_store::agent::add_message(&pool, conv.id, "assistant", &call, Default::default(), &origin).await.unwrap();
    // A had finished; B was cut after its task message; C never started.
    let mut kids = Vec::new();
    for (i, t) in ["A", "B"].iter().enumerate() {
        let c = otw_store::agent::create_lab_conversation(&pool, default.id, None, t).await.unwrap();
        let goal: &'static str = if i == 0 { "A: a" } else { "B: b" };
        let kid = otw_store::lab_agent::create_agent_run(&pool, &new_run(c.id, "subagent", Some(root), Some(root), goal)).await.unwrap();
        let task = json!({ "index": i, "title": t, "instructions": t.to_lowercase() });
        otw_store::lab_agent::set_task(&pool, kid, &task, "sp").await.unwrap();
        otw_store::agent::add_message(&pool, c.id, "user", &text(&format!("Task: {t}\n\n{}", t.to_lowercase())), Default::default(), &origin).await.unwrap();
        kids.push((kid, c.id));
    }
    let stored = json!({ "status": "ok", "summary": "A stored", "rows": [], "piece_ids": [] });
    otw_store::lab_agent::set_status(&pool, kids[0].0, "done", None, Some(&stored)).await.unwrap();

    crate::lab::agent::recover(&lab.state).await;
    assert_eq!(lab.run(kids[1].0).await["status"], "interrupted");
    let a_rows_before = lab.rows(&kids[0].1.to_string()).await.len();

    lab.ok("POST", &format!("/api/lab/agent-runs/{root}/resume"), None).await;
    let run = lab.until(root, "done").await;
    lab.settled(root).await;
    assert_eq!(run["result"]["summary"], "resumed done");
    assert_eq!(lab.rows(&kids[0].1.to_string()).await.len(), a_rows_before, "A was not run again");

    let reqs = seen.lock().unwrap().clone();
    let main = reqs.iter().find(|r| sub_title(r).is_none()).unwrap();
    let roles: Vec<Role> = main.messages.iter().map(|m| m.role).collect();
    assert_eq!(roles, [Role::User, Role::Assistant, Role::User, Role::User], "the spawn's results right after its call, then the resume note");
    assert!(last_user_text(main).contains("[resumed at "));
    let results: Value = serde_json::from_str(&tool_result(main, "sp")).unwrap();
    let summaries: Vec<&str> = results.as_array().unwrap().iter().map(|e| e["summary"].as_str().unwrap()).collect();
    assert_eq!(summaries, ["A stored", "B resumed", "C fresh"]);
    let c_run: Uuid = results[2]["run_id"].as_str().unwrap().parse().unwrap();
    let c = otw_store::lab_agent::get_agent_run(&pool, c_run).await.unwrap().unwrap();
    assert_eq!((c.parent_run_id, c.status.as_str()), (Some(root), "done"));
    let kids_now = lab.run(root).await["children"].as_array().unwrap().len();
    assert_eq!(kids_now, 3);
}

/// In a Lab run the study's automatic mode is the only switch for outside writes: with it off,
/// a creation outside the study asks even when the persona auto-approves its chat writes. The
/// run's model is known from its start (the start answer and the first status event).
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_persona_auto_approve_does_not_reach_a_lab_run(pool: PgPool) {
    let name = unique("approve");
    scripted::register(&name, |_, n| match n {
        0 => Turn::tool("h1", "otw_write", json!({ "method": "POST", "path": "/api/scanner/hives", "body": { "name": "Momentum" } })),
        _ => Turn::text("never"),
    });
    let lab = Lab::new(&pool, &name).await;
    let default = otw_store::agent::default_agent(&pool).await.unwrap();
    sqlx::query("UPDATE agent_agents SET auto_approve_writes = true WHERE id = $1").bind(default.id).execute(&pool).await.unwrap();
    let token = lab.token(json!({ "scanner": "rwd" })).await;
    lab.settings(json!({ "mcp_token_id": token, "auto_mode": false })).await;
    let s = lab.ok("GET", &format!("/api/lab/studies/{}/agent/settings", lab.study_id()), None).await;
    assert_eq!((s["effective"]["write_rule"].as_str(), s["effective"]["outside_writes"].as_str()), (Some("lab_auto_mode"), Some("ask")));
    let started = lab.ok("POST", &format!("/api/lab/studies/{}/agent/runs", lab.study_id()), Some(json!({ "goal": "make a hive" }))).await;
    assert_eq!(started["model"], "m");
    assert_eq!(started["provider_label"], "scripted");
    let id: Uuid = started["id"].as_str().unwrap().parse().unwrap();
    let first = lab.events(id, 0).await.into_iter().find(|e| e["kind"] == "status").unwrap();
    assert_eq!(first["data"]["model"], "m");
    let mut run = Value::Null;
    for _ in 0..500 {
        run = lab.run(id).await;
        if run["waiting"] == true {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(run["waiting"], true, "the creation waits for the user: {run}");
    let confirm = lab.events(id, 0).await.into_iter().find(|e| e["kind"] == "confirm").unwrap();
    assert_eq!(confirm["data"]["destructive"], false);
    let hives: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM scanner_hives").fetch_one(&pool).await.unwrap();
    assert_eq!(hives.0, 0);
    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/stop"), None).await;
    lab.until(id, "stopped").await;
    lab.settled(id).await;
}

/// A tool call whose turn bills `cache_read` tokens of cached prompt on top of 10 fresh ones.
fn big_turn(id: &str, name: &str, input: Value, cache_read: i32) -> Turn {
    let usage = crate::agent::provider::Usage { cache_read_tokens: cache_read, ..scripted::usage() };
    Turn {
        events: vec![
            ProviderEvent::ToolUse { id: id.into(), name: name.into(), input },
            ProviderEvent::Done { stop: StopReason::ToolUse, usage },
        ],
        hang: false,
    }
}

/// The request is a compaction's summary call, not a turn of the run.
fn is_summary_call(req: &ChatRequest) -> bool {
    req.system.starts_with("You compress the transcript of a long research run")
}

/// Past `compact_at` (cached tokens count) the run compacts at the boundary and goes on from
/// the summary, the goal, the notes and the latest results. A second compaction builds on the
/// first summary, and a later message does not bring the old rows back.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_long_run_compacts_and_goes_on_from_its_notes(pool: PgPool) {
    let name = unique("compact");
    let seen = scripted::register(&name, |_, n| match n {
        0 => Turn::tool("w", "lab_notes_write", json!({ "section": "plan", "mode": "replace", "text": "PLAN-XYZ" })),
        1 => big_turn("r1", "lab_notes_read", json!({ "section": "plan" }), 2000),
        2 => Turn::text("SUMMARY-ONE"),
        3 => big_turn("r2", "lab_notes_read", json!({ "section": "goal" }), 2000),
        4 => Turn::text("SUMMARY-TWO"),
        5 => Turn::text("finished"),
        _ => Turn::text("continued"),
    });
    let lab = Lab::new(&pool, &name).await;
    lab.settings(json!({ "compact_at": 1000, "summary_model": "small" })).await;
    let id = lab.start("GOAL-ABC").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["result"]["summary"], "finished");
    assert_eq!(run["rounds"], 3, "a compaction is not a round");

    let reqs = seen.lock().unwrap().clone();
    assert_eq!(reqs.len(), 6);
    let summaries: Vec<usize> = (0..reqs.len()).filter(|i| is_summary_call(&reqs[*i])).collect();
    assert_eq!(summaries, [2, 4], "the small first turn does not compact");
    assert_eq!((reqs[1].model.as_str(), reqs[2].model.as_str()), ("m", "small"));
    assert!(reqs[2].tools.is_empty());
    let transcript = last_user_text(&reqs[2]);
    assert!(transcript.contains("GOAL-ABC") && transcript.contains("[called tool lab_notes_write]"), "{transcript}");

    // The next turn: one message with everything the run needs, the summary in the prompt.
    assert_eq!(reqs[3].messages.len(), 1);
    let text = last_user_text(&reqs[3]);
    assert!(text.contains("Continue the goal: GOAL-ABC"), "{text}");
    let (notes, latest) = text.split_once("Results of your last tool calls").expect("the latest results");
    assert!(notes.contains("PLAN-XYZ"), "the notes: {text}");
    assert!(latest.contains("- r1: PLAN-XYZ"), "the latest result: {text}");
    assert!(reqs[3].system_tail.contains("## Summary of earlier work\nSUMMARY-ONE"), "{}", reqs[3].system_tail);
    assert!(!reqs[3].tools.is_empty(), "the tools stay offered");

    // The second summary folds the first one; only the newest stays in the prompt.
    assert!(last_user_text(&reqs[4]).contains("[previous summary]\nSUMMARY-ONE"));
    assert!(reqs[5].system_tail.contains("SUMMARY-TWO") && !reqs[5].system_tail.contains("SUMMARY-ONE"));

    let events = lab.events(id, 0).await;
    let compactions: Vec<&Value> = events.iter().filter(|e| e["kind"] == "compaction").map(|e| &e["data"]).collect();
    assert_eq!(compactions.len(), 2);
    assert_eq!(compactions[0]["prompt_tokens_before"], 2012);
    assert_eq!(compactions[0]["covered_messages"], 5);
    assert_eq!(compactions[0]["usage"]["requests"], 1);

    // Read back from the stored rows: the summary and what follows it, nothing older.
    lab.ok("POST", &format!("/api/lab/agent-runs/{id}/message"), Some(json!({ "text": "AND-THEN" }))).await;
    lab.until(id, "done").await;
    lab.settled(id).await;
    let last = seen.lock().unwrap().last().unwrap().clone();
    let all = serde_json::to_string(&last.messages).unwrap();
    assert!(all.contains("AND-THEN") && all.contains("Continue the goal: GOAL-ABC"), "{all}");
    assert!(!all.contains("\"tool_use\""), "a summarized call came back: {all}");
    assert!(format!("{}{}", last.system, last.system_tail).contains("SUMMARY-TWO"));
}

/// A summary call that says nothing changes nothing: the run keeps its whole history.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_compaction_without_a_summary_keeps_the_history(pool: PgPool) {
    let name = unique("compact-empty");
    let seen = scripted::register(&name, |req, n| match n {
        0 => big_turn("r0", "lab_notes_read", json!({ "section": "goal" }), 2000),
        _ if is_summary_call(req) => Turn::text("  "),
        _ => Turn::text("finished"),
    });
    let lab = Lab::new(&pool, &name).await;
    lab.settings(json!({ "compact_at": 1000 })).await;
    let id = lab.start("GOAL-ABC").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["result"]["summary"], "finished");
    let reqs = seen.lock().unwrap().clone();
    assert_eq!(reqs.len(), 3);
    assert!(is_summary_call(&reqs[1]));
    assert_eq!(tool_result(&reqs[2], "r0"), "GOAL-ABC");
    assert!(!kinds(&lab.events(id, 0).await).contains(&"compaction"));
}

/// A prompt the provider refuses for its size is compacted once and the turn is sent again;
/// refused a second time, the run ends in error instead of looping.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_prompt_too_long_is_compacted_once(pool: PgPool) {
    fn refused() -> Turn {
        Turn { events: vec![ProviderEvent::Error("prompt is too long: 210000 tokens".into())], hang: false }
    }
    let name = unique("too-long");
    let seen = scripted::register(&name, |req, n| match n {
        0 => Turn::tool("r0", "lab_notes_read", json!({ "section": "goal" })),
        1 => refused(),
        _ if is_summary_call(req) => Turn::text("SUMMARY-ONE"),
        _ => Turn::text("finished"),
    });
    let lab = Lab::new(&pool, &name).await;
    let id = lab.start("GOAL-ABC").await;
    let run = lab.until(id, "done").await;
    lab.settled(id).await;
    assert_eq!(run["result"]["summary"], "finished");
    let reqs = seen.lock().unwrap().clone();
    assert_eq!(reqs.len(), 4);
    assert!(is_summary_call(&reqs[2]));
    assert!(last_user_text(&reqs[3]).contains("Continue the goal: GOAL-ABC"));
    assert!(format!("{}{}", reqs[3].system, reqs[3].system_tail).contains("SUMMARY-ONE"));
    assert!(!serde_json::to_string(&reqs[3].messages).unwrap().contains("\"tool_use\""));

    let name = unique("always-too-long");
    let seen = scripted::register(&name, |req, _| if is_summary_call(req) { Turn::text("SUMMARY") } else { refused() });
    sqlx::query("UPDATE agent_providers SET base_url = $1").bind(format!("scripted://{name}")).execute(&pool).await.unwrap();
    let id = lab.start("again").await;
    let run = lab.until(id, "error").await;
    lab.settled(id).await;
    assert!(run["error"].as_str().unwrap().contains("prompt is too long"), "{run}");
    assert_eq!(seen.lock().unwrap().len(), 3, "the turn, the summary, the turn again");
    assert_eq!(kinds(&lab.events(id, 0).await).iter().filter(|k| **k == "compaction").count(), 1);
}
