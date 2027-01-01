//! Lab code sandbox: the routes without a sandbox, the job a code run sends and what it keeps
//! of the answer (against a stand-in sandbox served by the test), and, when
//! `OTW_TEST_SANDBOX_URL` names a real sandbox container, real scripts end to end.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::StatusCode;
use axum::Router;
use base64::Engine;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::{app, request, send, signed_in, state_over};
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
    async fn new(pool: &PgPool) -> Self {
        let cookie = signed_in(pool).await;
        let state = state_over(pool.clone()).await;
        let app = app(state.clone());
        let mut lab = Lab { app, cookie, pool: pool.clone(), state, study: Value::Null };
        lab.study = lab.ok("POST", "/api/lab/studies", Some(json!({ "title": "Code study" }))).await;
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

    fn code_path(&self) -> String {
        format!("/api/lab/studies/{}/code", self.study_id())
    }

    /// A dataset of three daily bars.
    async fn dataset(&self) -> Uuid {
        let id = otw_store::histdata::upsert_dataset(&self.pool, "binance", "crypto", "BTCUSDT", "1d").await.unwrap();
        let bars: Vec<otw_store::histdata::Bar> = (0..3)
            .map(|i| otw_store::histdata::Bar {
                ts: time::OffsetDateTime::from_unix_timestamp(1_704_067_200 + i * 86_400).unwrap(),
                open: 100.0 + i as f64,
                high: 101.0 + i as f64,
                low: 99.0 + i as f64,
                close: 100.5 + i as f64,
                volume: 10.0,
                adj_open: None,
                adj_high: None,
                adj_low: None,
                adj_close: None,
            })
            .collect();
        otw_store::histdata::write_bars(&self.pool, id, &bars).await.unwrap();
        id
    }

    /// A study table with one row.
    async fn table(&self) -> Uuid {
        let t = self.ok("POST", &format!("/api/lab/studies/{}/tables", self.study_id()), Some(json!({ "title": "Picks" }))).await;
        let id: Uuid = t["id"].as_str().unwrap().parse().unwrap();
        let col = self.ok("POST", &format!("/api/databases/{id}/columns"), Some(json!({ "name": "asset", "type": "text" }))).await;
        let cells = json!({ col["column"]["id"].as_str().unwrap(): "BTC" });
        self.ok("POST", &format!("/api/databases/{id}/rows"), Some(json!({ "cells": cells }))).await;
        id
    }

    async fn piece(&self, name: &str, content: &str) -> Uuid {
        let p = self
            .ok("POST", &format!("/api/lab/studies/{}/pieces/text", self.study_id()), Some(json!({ "name": name, "content": content })))
            .await;
        p["id"].as_str().unwrap().parse().unwrap()
    }

    async fn piece_bytes(&self, id: &str) -> (otw_store::lab::Piece, Vec<u8>) {
        let p = otw_store::lab::get_piece(&self.pool, id.parse().unwrap()).await.unwrap().unwrap();
        let bytes = tokio::fs::read(crate::lab_pieces_api::piece_path(&self.state, &p)).await.unwrap();
        (p, bytes)
    }
}

/// A stand-in sandbox on a local port: answers health, records each job, and answers it with
/// what `answer` makes of it.
async fn stand_in(answer: impl Fn(&Value) -> Value + Send + Sync + 'static) -> (String, Arc<Mutex<Vec<Value>>>) {
    use axum::routing::{get, post};
    let jobs: Arc<Mutex<Vec<Value>>> = Default::default();
    let seen = jobs.clone();
    let answer = Arc::new(answer);
    let router = Router::new()
        .route(
            "/health",
            get(|| async {
                axum::Json(json!({
                    "ok": true,
                    "packages": [{ "name": "numpy", "version": "2.1.0" }, { "name": "pandas", "version": "2.2.3" }, { "name": "six", "version": "1.0" }],
                    "requested": ["pandas", "numpy"],
                    "extra": [],
                }))
            }),
        )
        .route(
            "/run",
            post(move |axum::Json(job): axum::Json<Value>| {
                let seen = seen.clone();
                let answer = answer.clone();
                async move {
                    seen.lock().unwrap().push(job.clone());
                    axum::Json(answer(&job))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (format!("http://{addr}"), jobs)
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn unb64(s: &Value) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(s.as_str().unwrap()).unwrap()
}

/// The app as `main` layers it: a request whose peer is the sandbox is refused with an empty
/// 403 on any route, public, protected or MCP; another peer, or none, goes through.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_request_from_the_sandbox_is_refused(pool: PgPool) {
    use axum::extract::ConnectInfo;
    use crate::lab::sandbox_guard::{refuse, SandboxPeers};
    use std::net::SocketAddr;
    use tower::ServiceExt;

    let cookie = signed_in(&pool).await;
    let state = state_over(pool.clone()).await;
    let peers = Arc::new(SandboxPeers::fixed(&["172.30.0.2".parse().unwrap()]));
    let app = app(state).layer(axum::middleware::from_fn_with_state(peers, refuse));
    let from = |peer: Option<&str>, method: &str, path: &str| {
        let mut req = request(method, path, None, Some(&cookie), &[]);
        if let Some(p) = peer {
            req.extensions_mut().insert(ConnectInfo(p.parse::<SocketAddr>().unwrap()));
        }
        req
    };
    for (method, path) in [("GET", "/api/health"), ("GET", "/api/lab/studies"), ("POST", "/api/mcp")] {
        let resp = app.clone().oneshot(from(Some("172.30.0.2:41000"), method, path)).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{method} {path}");
        let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
        assert!(body.is_empty(), "{method} {path}");
    }
    for peer in [Some("172.28.53.20:41000"), Some("127.0.0.1:41000"), None] {
        let (status, _) = send(&app, from(peer, "GET", "/api/lab/studies")).await;
        assert_eq!(status, StatusCode::OK, "{peer:?}");
    }
}

/// No sandbox: the status says so with the host command, a code run answers 409 with it, and
/// a package list is checked line by line before anything is written.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn without_a_sandbox_code_answers_409_with_the_command(pool: PgPool) {
    let lab = Lab::new(&pool).await;
    let v = lab.ok("GET", "/api/lab/sandbox/status", None).await;
    assert_eq!(v["available"], false);
    assert_eq!(v["packages"], json!([]));
    let command = v["command"].as_str().unwrap();
    assert!(command.contains("--profile lab") && command.contains("lab-sandbox"), "{command}");
    let (status, e) = lab.call("POST", &lab.code_path(), Some(json!({ "code": "print(1)" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let msg = e["error"].as_str().unwrap();
    assert!(msg.contains("the code sandbox is not running") && msg.contains(command), "{msg}");
    let runs = lab.ok("GET", &format!("/api/lab/studies/{}/runs", lab.study_id()), None).await;
    assert_eq!(runs, json!([]), "a refused run records nothing");
    for bad in ["git+https://x/y", "-r other.txt", "pkg[extra]", "../pkg"] {
        let (status, e) = lab.call("PUT", "/api/lab/sandbox/packages", Some(json!({ "extra": ["arch", bad] }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}: {e}");
    }
}

/// The job a code run sends: the script, each dataset as a CSV of its Hist Data bars, each
/// table as a CSV, each piece as is, and the manifest. What comes back is kept: the script,
/// stdout and stderr and the other outputs as pieces of the run, `out/*.csv` as a table.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_code_run_sends_its_inputs_and_keeps_its_outputs(pool: PgPool) {
    let lab = Lab::new(&pool).await;
    let (url, jobs) = stand_in(|_| {
        json!({
            "exit_code": 0, "timed_out": false, "stdout": "rows: 3\n", "stderr": "", "duration_ms": 42, "truncated": false,
            "files": [
                { "path": "result.csv", "size": 0, "data": b64(b"asset,sharpe\nBTC,1.5\nETH,0.7\n") },
                { "path": "charts/equity.png", "size": 0, "data": b64(b"\x89PNG\r\n\x1a\nfake") },
            ],
        })
    })
    .await;
    crate::lab::sandbox::set_test_url(&lab.state, &url);
    let status = lab.ok("GET", "/api/lab/sandbox/status", None).await;
    assert_eq!(status["available"], true);
    assert_eq!(status["packages"].as_array().unwrap().len(), 3);

    let ds = lab.dataset().await;
    let table = lab.table().await;
    let piece = lab.piece("notes.md", "# hello").await;
    let run = lab
        .ok(
            "POST",
            &lab.code_path(),
            Some(json!({ "code": "print('hi')", "dataset_ids": [ds], "table_ids": [table], "piece_ids": [piece], "tables_from_csv": true })),
        )
        .await;
    assert_eq!(run["action_id"], "code");
    assert_eq!(run["status"], "done", "{run}");
    assert_eq!(run["params"]["timeout_s"], 120);
    assert!(run["params"].get("code").is_none(), "the code is a piece, not a param");

    let job = jobs.lock().unwrap()[0].clone();
    assert_eq!(job["code"], "print('hi')");
    assert_eq!(job["timeout_s"], 120);
    assert_eq!(job["output_max_bytes"], 50 * 1024 * 1024);
    let file = |p: &str| job["files"].as_array().unwrap().iter().find(|f| f["path"] == p).map(|f| unb64(&f["data"]));
    let csv = String::from_utf8(file("data/BTCUSDT_1d.csv").unwrap()).unwrap();
    assert_eq!(
        csv,
        "time,open,high,low,close,volume\n2024-01-01T00:00:00Z,100,101,99,100.5,10\n2024-01-02T00:00:00Z,101,102,100,101.5,10\n2024-01-03T00:00:00Z,102,103,101,102.5,10\n"
    );
    assert_eq!(String::from_utf8(file("tables/Picks.csv").unwrap()).unwrap(), "asset\nBTC\n");
    assert_eq!(file("pieces/notes.md").unwrap(), b"# hello");
    let manifest: Value = serde_json::from_slice(&file("inputs.json").unwrap()).unwrap();
    let kinds: Vec<&str> = manifest["inputs"].as_array().unwrap().iter().map(|i| i["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["dataset", "table", "piece"]);
    assert_eq!(manifest["inputs"][0]["id"], json!(ds));

    let result = &run["result"];
    assert_eq!((result["exit_code"].clone(), result["stdout"].clone(), result["truncated"].clone()), (json!(0), json!("rows: 3\n"), json!(false)));
    let run_id: Uuid = run["id"].as_str().unwrap().parse().unwrap();
    let mut names = Vec::new();
    for p in result["piece_ids"].as_array().unwrap() {
        let (piece, bytes) = lab.piece_bytes(p.as_str().unwrap()).await;
        assert_eq!((piece.kind.as_str(), piece.run_id, piece.created_by.as_str()), ("script", Some(run_id), "user"));
        if piece.name.ends_with("-script.py") {
            assert_eq!(bytes, b"print('hi')");
        }
        names.push(piece.name);
    }
    // Named after the run, so two runs' files tell apart.
    let short: String = run_id.simple().to_string().chars().take(8).collect();
    assert_eq!(names, [format!("{short}-script.py"), format!("{short}-stdout.txt"), format!("{short}-charts_equity.png")]);
    let tables = result["table_ids"].as_array().unwrap();
    assert_eq!(tables.len(), 1);
    let data = otw_store::databases::load(&pool, tables[0].as_str().unwrap().parse().unwrap()).await.unwrap();
    let cols: Vec<(&str, &str)> = data.columns.iter().map(|c| (c.name.as_str(), c.kind.as_str())).collect();
    assert_eq!(cols, [("asset", "text"), ("sharpe", "number")]);
    assert_eq!(data.rows[0].cells[data.columns[1].id.to_string()], json!(1.5));
    let listed = lab.ok("GET", &format!("/api/lab/studies/{}/tables", lab.study_id()), None).await;
    assert!(listed.as_array().unwrap().iter().any(|t| t["title"] == "result"));
    // The table names the code run that made it, so the graph draws code run to table.
    let links = otw_store::lab::list_links(&pool, lab.study_id(), None, Some(run_id)).await.unwrap();
    let link = links.iter().find(|l| l.object_id == tables[0].as_str().unwrap()).expect("the table is linked to its code run");
    assert_eq!((link.created_by.as_str(), link.temporary), ("user", false));

    // A table or a piece of another study is refused before anything runs.
    let other = lab.ok("POST", "/api/lab/studies", Some(json!({ "title": "Other" }))).await;
    let foreign = format!("/api/lab/studies/{}/code", other["id"].as_str().unwrap());
    let (status, _) = lab.call("POST", &foreign, Some(json!({ "code": "x", "table_ids": [table] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = lab.call("POST", &foreign, Some(json!({ "code": "x", "piece_ids": [piece] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(jobs.lock().unwrap().len(), 1);

    // A failing script: an error run that still keeps its output.
    let (url, _) = stand_in(|_| json!({ "exit_code": 1, "timed_out": false, "stdout": "", "stderr": "Traceback: boom", "duration_ms": 5, "files": [] })).await;
    crate::lab::sandbox::set_test_url(&lab.state, &url);
    let run = lab.ok("POST", &lab.code_path(), Some(json!({ "code": "raise SystemExit(1)" }))).await;
    assert_eq!((run["status"].clone(), run["error"].clone()), (json!("error"), json!("the script exited with code 1")));
    assert_eq!(run["result"]["stderr"], "Traceback: boom");
}

/// The sandbox a test may reach: `OTW_TEST_SANDBOX_URL`, a real container of
/// `deploy/sandbox` (for example `docker run -p 127.0.0.1:18765:8000 ...`).
fn real_sandbox() -> Option<String> {
    let url = std::env::var("OTW_TEST_SANDBOX_URL").ok().filter(|u| !u.trim().is_empty());
    if url.is_none() {
        eprintln!("OTW_TEST_SANDBOX_URL is not set: the real sandbox part is skipped");
    }
    url
}

/// Against the real sandbox: a script reads a dataset CSV and writes a CSV and a PNG (a run
/// with pieces and, asked, a table), and a script that never ends is killed at its timeout.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn real_scripts_run_in_the_sandbox(pool: PgPool) {
    let Some(url) = real_sandbox() else { return };
    let lab = Lab::new(&pool).await;
    crate::lab::sandbox::set_test_url(&lab.state, &url);
    let status = lab.ok("GET", "/api/lab/sandbox/status", None).await;
    assert_eq!(status["available"], true);
    let names: Vec<&str> = status["packages"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    for p in ["pandas", "numpy", "scipy", "statsmodels", "scikit-learn", "matplotlib", "pyarrow"] {
        assert!(names.iter().any(|n| n.eq_ignore_ascii_case(p)), "{p} missing in {names:?}");
    }
    let ds = lab.dataset().await;
    let code = r#"
import json
import pandas as pd
import matplotlib.pyplot as plt
inputs = json.load(open("inputs.json"))["inputs"]
df = pd.read_csv(inputs[0]["path"], parse_dates=["time"])
df["ret"] = df["close"].pct_change()
df[["time", "close", "ret"]].to_csv("out/result.csv", index=False)
plt.plot(df["time"], df["close"])
plt.savefig("out/chart.png")
print("bars", len(df))
"#;
    let run = lab.ok("POST", &lab.code_path(), Some(json!({ "code": code, "dataset_ids": [ds], "tables_from_csv": true }))).await;
    assert_eq!(run["status"], "done", "{run}");
    assert_eq!(run["result"]["stdout"], "bars 3\n");
    let mut kinds = Vec::new();
    for p in run["result"]["piece_ids"].as_array().unwrap() {
        let (piece, _) = lab.piece_bytes(p.as_str().unwrap()).await;
        kinds.push((piece.name, piece.mime));
    }
    assert!(kinds.iter().any(|(n, m)| n.ends_with("-chart.png") && m == "image/png"), "{kinds:?}");
    let table: Uuid = run["result"]["table_ids"][0].as_str().unwrap().parse().unwrap();
    let data = otw_store::databases::load(&pool, table).await.unwrap();
    assert_eq!(data.rows.len(), 3);
    assert_eq!(data.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["time", "close", "ret"]);

    let started = std::time::Instant::now();
    let run = lab.ok("POST", &lab.code_path(), Some(json!({ "code": "while True:\n    pass\n", "timeout_s": 3 }))).await;
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(run["status"], "error");
    assert_eq!(run["error"], "the script was killed at its 3 s timeout");
    assert_eq!(run["result"]["timed_out"], true);
}

/// Against the real sandbox: the agent's `lab_run_code`, offered with the installed
/// packages, runs a script as the agent's run and gets the head of its output.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_agent_runs_code_through_its_tool(pool: PgPool) {
    let Some(url) = real_sandbox() else { return };
    let name = format!("code-{}", Uuid::new_v4());
    let seen = scripted::register(&name, |req, n| match n {
        0 => {
            let tool = req.tools.iter().find(|t| t.name == "lab_run_code").expect("lab_run_code offered");
            assert!(tool.description.contains("no network") && tool.description.contains("pandas"), "{}", tool.description);
            Turn::tool("c", "lab_run_code", json!({ "code": "open('out/a.txt','w').write('x')\nprint(6*7)" }))
        }
        _ => Turn::text("done"),
    });
    let lab = Lab::new(&pool).await;
    crate::lab::sandbox::set_test_url(&lab.state, &url);
    let input = otw_store::agent::ProviderInput {
        kind: "openai_compat".into(),
        label: "scripted".into(),
        base_url: format!("scripted://{name}"),
        default_model: "m".into(),
        enabled: true,
        ..Default::default()
    };
    let provider = otw_store::agent::add_provider(&pool, &lab.state.cipher, &input).await.unwrap();
    let default = otw_store::agent::default_agent(&pool).await.unwrap();
    sqlx::query("UPDATE agent_agents SET provider_id = $1 WHERE id = $2").bind(provider.id).bind(default.id).execute(&pool).await.unwrap();
    let v = lab.ok("POST", &format!("/api/lab/studies/{}/agent/runs", lab.study_id()), Some(json!({ "goal": "compute" }))).await;
    let id: Uuid = v["id"].as_str().unwrap().parse().unwrap();
    let mut run = Value::Null;
    for _ in 0..1500 {
        run = lab.ok("GET", &format!("/api/lab/agent-runs/{id}"), None).await;
        if run["status"] == "done" && crate::lab::agent::live(id).is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(run["status"], "done", "{run}");
    let second = seen.lock().unwrap()[1].clone();
    let result = second
        .messages
        .iter()
        .flat_map(|m| m.blocks.iter())
        .find_map(|b| match b {
            crate::agent::provider::Block::ToolResult { tool_use_id, content, .. } if tool_use_id == "c" => Some(content.clone()),
            _ => None,
        })
        .unwrap();
    let r: Value = serde_json::from_str(&result).unwrap();
    assert_eq!((r["status"].clone(), r["stdout_head"].clone()), (json!("done"), json!("42\n")));
    let code_run: Uuid = r["action_run_id"].as_str().unwrap().parse().unwrap();
    let row = otw_store::lab::get_run(&pool, code_run).await.unwrap().unwrap();
    assert_eq!((row.action_id.as_str(), row.actor.as_str()), ("code", "agent"));
    let parent: (Option<Uuid>,) = sqlx::query_as("SELECT parent_run_id FROM lab_runs WHERE id = $1").bind(code_run).fetch_one(&pool).await.unwrap();
    assert_eq!(parent.0, Some(id));
    let pieces = otw_store::lab::list_pieces(&pool, lab.study_id()).await.unwrap();
    assert!(pieces.iter().any(|p| p.name.ends_with("-a.txt") && p.created_by == "agent" && p.run_id == Some(code_run)));
    let events = lab.ok("GET", &format!("/api/lab/agent-runs/{id}/events"), None).await;
    assert!(events["events"].as_array().unwrap().iter().any(|e| e["kind"] == "action_run" && e["data"]["action_id"] == "code"));
}
