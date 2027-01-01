//! Lab: the study graph built on read, and the report (page, default build, exports).

use axum::http::{header, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use super::{app, request, send, signed_in, state_over};
use crate::internal_call::{call_as, LabCaller};
use crate::AppState;

struct Client {
    app: Router,
    cookie: String,
    state: AppState,
}

impl Client {
    async fn new(pool: &PgPool) -> Self {
        let cookie = signed_in(pool).await;
        let state = state_over(pool.clone()).await;
        Client { app: app(state.clone()), cookie, state }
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

    /// A GET answered as bytes, with its headers.
    async fn raw(&self, path: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        let resp = self.app.clone().oneshot(request("GET", path, None, Some(&self.cookie), &[])).await.unwrap();
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = axum::body::to_bytes(resp.into_body(), 16 * 1024 * 1024).await.unwrap();
        (status, headers, bytes.to_vec())
    }

    /// A call made by a Lab agent run for itself.
    async fn as_run(&self, run: Uuid, method: &str, path: &str, body: Value) -> Value {
        let caller = LabCaller { actor: "agent", run_id: run };
        let (status, text) = call_as(&self.state, method, path, Some(body), caller).await.unwrap();
        assert!(status.is_success(), "{method} {path}: {status} {text}");
        serde_json::from_str(&text).unwrap()
    }
}

fn sid(v: &Value) -> Uuid {
    v["id"].as_str().unwrap().parse().unwrap()
}

/// An agent run row (main or sub-agent) with its conversation.
async fn agent_run(pool: &PgPool, study: Uuid, role: &str, goal: &str, parent: Option<Uuid>) -> Uuid {
    let persona = otw_store::agent::default_agent(pool).await.unwrap().id;
    let conv = otw_store::agent::create_lab_conversation(pool, persona, None, goal).await.unwrap();
    let id = otw_store::lab_agent::create_agent_run(
        pool,
        &otw_store::lab_agent::NewAgentRun {
            study_id: study,
            actor: if role == "main" { "agent" } else { "subagent" },
            role,
            goal,
            conversation_id: conv.id,
            settings: &json!({}),
            parent_run_id: parent,
            root_run_id: parent,
        },
    )
    .await
    .unwrap();
    if role == "subagent" {
        sqlx::query("UPDATE lab_agent_runs SET task = $2 WHERE run_id = $1")
            .bind(id)
            .bind(json!({ "title": "Check the ETH side" }))
            .execute(pool)
            .await
            .unwrap();
    }
    otw_store::lab_agent::set_status(pool, id, "done", None, Some(&json!({ "summary": "ok" }))).await.unwrap();
    id
}

fn node<'a>(g: &'a Value, id: &str) -> &'a Value {
    g["nodes"].as_array().unwrap().iter().find(|n| n["id"] == id).unwrap_or_else(|| panic!("no node {id} in {g}"))
}

fn has_edge(g: &Value, from: &str, to: &str, kind: &str) -> bool {
    g["edges"].as_array().unwrap().iter().any(|e| e["from"] == from && e["to"] == to && e["kind"] == kind)
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_graph_says_what_ran_what_it_made_and_what_it_read(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.ok("POST", "/api/lab/studies", Some(json!({ "title": "Graph" }))).await;
    let study = sid(&s);
    let base = format!("/api/lab/studies/{study}");
    let study_node = format!("study:{study}");

    // A manual run over a dataset.
    let ds = otw_store::histdata::upsert_dataset(&pool, "binance", "crypto", "BTCUSDT", "1d").await.unwrap();
    let manual = otw_store::lab::start_run(&pool, study, "single", "user", &[ds], &json!({}), None).await.unwrap();
    otw_store::lab::finish_run(&pool, manual, Ok(json!({ "result": { "sharpe": 1.0 } }))).await.unwrap();

    // An agent run, the action run it started, a sub-agent and the code run the sub-agent made.
    let main = agent_run(&pool, study, "main", "Is BTC vol mean reverting?", None).await;
    let child = c.as_run(main, "POST", &format!("{base}/runs"), json!({ "action_id": "kelly", "params": { "win_rate": 50, "avg_win": 2.0, "avg_loss": 1.0 } })).await;
    let sub = agent_run(&pool, study, "subagent", "ETH side", Some(main)).await;
    let code = otw_store::lab::start_run(&pool, study, "code", "subagent", &[], &json!({}), None).await.unwrap();
    otw_store::lab_agent::set_parent(&pool, code, sub).await.unwrap();

    // A table by the agent, one by the user, a web piece of the agent, objects linked.
    let t_agent = c.as_run(main, "POST", &format!("{base}/tables"), json!({ "title": "Results" })).await;
    let t_user = c.ok("POST", &format!("{base}/tables"), Some(json!({ "title": "Mine" }))).await;
    let web = otw_store::lab::create_piece(
        &pool,
        &otw_store::lab::NewPiece {
            id: Uuid::new_v4(),
            study_id: study,
            run_id: Some(main),
            name: "paper.html",
            kind: "web",
            mime: "text/html",
            size: 10,
            source_url: Some("https://example.com/papers/vol.html"),
            created_by: "agent",
        },
    )
    .await
    .unwrap();
    let page = otw_store::documents::create(&pool, None, "page", "Consulted page").await.unwrap();
    let consulted = c.ok("POST", &format!("{base}/links"), Some(json!({ "module": "editor", "kind": "document", "object_id": page.id }))).await;
    let gone = otw_store::documents::create(&pool, None, "page", "Soon gone").await.unwrap();
    let broken = c.ok("POST", &format!("{base}/links"), Some(json!({ "module": "editor", "kind": "document", "object_id": gone.id }))).await;
    otw_store::versions::delete_doc(&pool, gone.id).await.unwrap();
    let made = otw_store::documents::create(&pool, None, "page", "lab:graph/Draft").await.unwrap();
    let temp = c.as_run(main, "POST", &format!("{base}/links"), json!({ "module": "editor", "kind": "document", "object_id": made.id, "temporary": true })).await;

    // The agent read the piece and the table, and wrote the report.
    for (name, input) in [("lab_piece_read", json!({ "piece_id": web.id })), ("lab_table_read", json!({ "table_id": t_agent["id"] }))] {
        let data = json!({ "run_id": main, "tool_use_id": "t", "name": name, "input": input, "result": "x", "is_error": false });
        otw_store::lab_agent::insert_event(&pool, main, main, "tool", &data).await.unwrap();
    }
    c.ok("PUT", &format!("{base}/report"), Some(json!({ "markdown": "# Report\n\nText." }))).await;
    otw_store::lab_agent::insert_event(&pool, main, main, "notes", &json!({ "run_id": main, "section": "report", "mode": "replace" })).await.unwrap();

    let g = c.ok("GET", &format!("{base}/graph"), None).await;
    assert_eq!(g["truncated"], false);
    let ids: Vec<&str> = g["nodes"].as_array().unwrap().iter().map(|n| n["id"].as_str().unwrap()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "node ids are unique");
    let ats: Vec<&str> = g["nodes"].as_array().unwrap().iter().map(|n| n["at"].as_str().unwrap()).collect();
    assert!(ats.windows(2).all(|w| time::OffsetDateTime::parse(w[0], &time::format_description::well_known::Rfc3339).unwrap()
        <= time::OffsetDateTime::parse(w[1], &time::format_description::well_known::Rfc3339).unwrap()));

    let study_n = node(&g, &study_node);
    assert_eq!((study_n["type"].as_str(), study_n["ref"]["kind"].as_str()), (Some("study"), Some("study")));

    let m = format!("action_run:{manual}");
    assert_eq!(node(&g, &m)["label"], "single BTCUSDT 1d");
    assert_eq!(node(&g, &m)["ref"], json!({ "kind": "run", "id": manual }));
    assert!(node(&g, &m)["url"].is_null());
    assert!(has_edge(&g, &study_node, &m, "spawned"));
    let d = format!("dataset:{ds}");
    assert_eq!(node(&g, &d)["url"], format!("/histviz?dataset={ds}"));
    assert!(has_edge(&g, &m, &d, "used"));

    let a = format!("agent_run:{main}");
    assert_eq!(node(&g, &a)["ref"], json!({ "kind": "agent_run", "id": main }));
    assert_eq!(node(&g, &a)["status"], "done");
    assert!(has_edge(&g, &study_node, &a, "spawned"));
    let k = format!("action_run:{}", child["id"].as_str().unwrap());
    assert!(has_edge(&g, &a, &k, "spawned"));
    let sa = format!("subagent:{sub}");
    assert_eq!(node(&g, &sa)["label"], "Check the ETH side");
    assert_eq!(node(&g, &sa)["ref"]["kind"], "agent_run");
    assert!(has_edge(&g, &a, &sa, "spawned"));
    let cr = format!("code_run:{code}");
    assert_eq!(node(&g, &cr)["ref"]["kind"], "run");
    assert!(has_edge(&g, &sa, &cr, "spawned"));

    let ta = format!("table:{}", t_agent["id"].as_str().unwrap());
    assert_eq!(node(&g, &ta)["url"], format!("/editor?doc={}", t_agent["id"].as_str().unwrap()));
    assert!(has_edge(&g, &a, &ta, "produced"));
    assert!(has_edge(&g, &a, &ta, "used"));
    let tu = format!("table:{}", t_user["id"].as_str().unwrap());
    assert!(has_edge(&g, &study_node, &tu, "produced"));
    // A table is one node, not also a linked object.
    assert!(!ids.iter().any(|i| i.starts_with("object:") && node(&g, i)["label"] == "Results"));

    let p = format!("piece:{}", web.id);
    let w = format!("web_source:{}", web.id);
    assert_eq!(node(&g, &w)["label"], "example.com");
    assert_eq!(node(&g, &w)["url"], "https://example.com/papers/vol.html");
    assert!(node(&g, &p)["url"].is_null());
    assert!(has_edge(&g, &w, &p, "produced"));
    assert!(has_edge(&g, &a, &p, "produced"));
    assert!(has_edge(&g, &a, &p, "used"));

    let o = format!("object:{}", consulted["id"].as_str().unwrap());
    assert_eq!(node(&g, &o)["label"], "Consulted page");
    assert_eq!(node(&g, &o)["ref"], json!({ "kind": "link", "id": consulted["id"] }));
    assert_eq!(node(&g, &o)["broken"], false);
    assert!(has_edge(&g, &study_node, &o, "used"));
    let b = format!("object:{}", broken["id"].as_str().unwrap());
    assert_eq!(node(&g, &b)["broken"], true);
    assert_eq!(node(&g, &b)["label"], "Soon gone");
    let tmp = format!("object:{}", temp["id"].as_str().unwrap());
    assert_eq!(node(&g, &tmp)["temporary"], true);
    assert!(has_edge(&g, &a, &tmp, "produced"));

    let report = g["nodes"].as_array().unwrap().iter().find(|n| n["type"] == "report").expect("a report node");
    assert_eq!(report["ref"]["kind"], "report");
    assert!(report["url"].as_str().unwrap().starts_with("/editor?doc="));
    assert!(has_edge(&g, &a, report["id"].as_str().unwrap(), "produced"));

    // Every edge joins two nodes of the graph.
    for e in g["edges"].as_array().unwrap() {
        assert!(ids.contains(&e["from"].as_str().unwrap()) && ids.contains(&e["to"].as_str().unwrap()), "{e}");
    }

    let (status, _) = c.call("GET", "/api/lab/studies/00000000-0000-0000-0000-000000000000/graph", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_large_graph_keeps_its_newest_nodes(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.ok("POST", "/api/lab/studies", Some(json!({ "title": "Big" }))).await;
    let study = sid(&s);
    let n = crate::lab_graph_api::MAX_NODES as i64 + 20;
    sqlx::query(
        "INSERT INTO lab_pieces (study_id, name, kind, mime, size, created_at) \
         SELECT $1, 'p' || g, 'upload', 'text/plain', 1, now() - make_interval(secs => $2 - g) FROM generate_series(1, $2) g",
    )
    .bind(study)
    .bind(n)
    .execute(&pool)
    .await
    .unwrap();
    let g = c.ok("GET", &format!("/api/lab/studies/{study}/graph"), None).await;
    assert_eq!(g["truncated"], true);
    let nodes = g["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), crate::lab_graph_api::MAX_NODES);
    assert_eq!(nodes[0]["type"], "study");
    assert!(nodes.iter().any(|x| x["label"] == format!("p{n}")), "the newest piece is kept");
    assert!(!nodes.iter().any(|x| x["label"] == "p1"), "the oldest piece is cut");
    for e in g["edges"].as_array().unwrap() {
        assert!(nodes.iter().any(|x| x["id"] == e["from"]) && nodes.iter().any(|x| x["id"] == e["to"]));
    }
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_report_is_read_written_built_and_exported(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.ok("POST", "/api/lab/studies", Some(json!({ "title": "Sizing", "question": "How much to bet?" }))).await;
    let study = sid(&s);
    let base = format!("/api/lab/studies/{study}");

    let empty = c.ok("GET", &format!("{base}/report"), None).await;
    assert_eq!(empty, json!({ "doc_id": null, "markdown": "", "updated_at": null }));
    let (status, _, _) = c.raw(&format!("{base}/report/export?format=md")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A finished run, a table, a piece: the build cites each.
    let run = c.ok("POST", &format!("{base}/runs"), Some(json!({ "action_id": "kelly", "params": { "win_rate": 55, "avg_win": 2.0, "avg_loss": 1.0 } }))).await;
    assert_eq!(run["status"], "done", "{run}");
    let failed = otw_store::lab::start_run(&pool, study, "single", "user", &[], &json!({}), None).await.unwrap();
    otw_store::lab::finish_run(&pool, failed, Err("no".into())).await.unwrap();
    let table = c.ok("POST", &format!("{base}/tables"), Some(json!({ "title": "Sizes" }))).await;
    let piece = c.ok("POST", &format!("{base}/pieces/text"), Some(json!({ "name": "notes.md", "content": "# n" }))).await;

    let built = c.ok("POST", &format!("{base}/report/build"), None).await;
    let md = built["markdown"].as_str().unwrap();
    assert!(built["doc_id"].is_string() && built["updated_at"].is_string());
    assert!(md.starts_with("# Sizing\n\n## Question\n\nHow much to bet?"), "{md}");
    let run_id = run["id"].as_str().unwrap();
    assert!(md.contains(&format!("[run:{run_id}]")), "{md}");
    assert!(!md.contains(&failed.to_string()), "an error run has no figure");
    assert!(md.contains(&format!("[table:{}]", table["id"].as_str().unwrap())));
    assert!(md.contains(&format!("[piece:{}]", piece["id"].as_str().unwrap())));
    // Every figure is one the stored result holds, printed by its format, and the section
    // cites its run once.
    let result = &run["result"];
    let mut figures = 0;
    for m in crate::lab::view::KELLY.metrics {
        let head = format!("- {}: ", m.label);
        let Some(line) = md.lines().find(|l| l.starts_with(&head)) else { continue };
        let stored = crate::lab::view::resolve(result, m.path).unwrap_or_else(|| panic!("{} not in {result}", m.path));
        assert_eq!(&line[head.len()..], crate::lab::view::fmt_value(stored, m.format, m.signed), "{}", m.path);
        figures += 1;
    }
    assert_eq!(md.matches(&format!("[run:{run_id}]")).count(), 1, "{md}");
    assert!(md.contains("## Failed runs\n\n- Risk of one asset: no"), "{md}");
    assert!(figures >= 3, "{md}");
    // The page is the study's Report page in its Editor folder.
    let doc = otw_store::documents::get(&pool, built["doc_id"].as_str().unwrap().parse().unwrap()).await.unwrap().unwrap();
    assert_eq!(doc.title, "Report");
    assert_eq!(doc.parent_id.map(|p| p.to_string()), s["editor_folder_id"].as_str().map(str::to_string));

    // A report with content is not replaced unless asked.
    let (status, v) = c.call("POST", &format!("{base}/report/build"), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    c.ok("POST", &format!("{base}/report/build?overwrite=true"), None).await;

    // A manual edit, read back as written.
    let mine = format!("# Kelly sizing\n\nHalf Kelly [run:{run_id}], see [piece:{}] and again [run:{run_id}].\n\n## Data\n\n| Metric | Value |\n|---|---:|\n| payoff | 2 [table:{}] |\n", piece["id"].as_str().unwrap(), table["id"].as_str().unwrap());
    let put = c.ok("PUT", &format!("{base}/report"), Some(json!({ "markdown": mine }))).await;
    assert_eq!(put["markdown"].as_str().unwrap().trim_end(), mine.trim_end());
    assert_eq!(put["doc_id"], built["doc_id"]);
    assert_eq!(c.ok("GET", &format!("{base}/report"), None).await["markdown"], put["markdown"]);

    // Exports: numbered footnotes, attachments.
    let (status, h, body) = c.raw(&format!("{base}/report/export?format=md")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(h[header::CONTENT_TYPE].to_str().unwrap().starts_with("text/markdown"));
    let disp = h[header::CONTENT_DISPOSITION].to_str().unwrap();
    assert!(disp.starts_with("attachment; ") && disp.contains("sizing-report.md"), "{disp}");
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains("Half Kelly [^1], see [^2] and again [^1]."), "{text}");
    assert!(text.contains("| payoff | 2 [^3] |"), "{text}");
    // A source reads like the page's sources list: its name and its minute, never an id.
    assert!(text.contains("[^1]: Kelly sizing, ") && text.contains(" UTC\n[^2]"), "{text}");
    assert!(!text.contains(run_id) && !text.contains("(run ") && !text.contains("Run Kelly"), "{text}");
    assert!(text.contains("[^2]: Piece notes.md"), "{text}");
    assert!(text.contains("[^3]: Table Sizes"), "{text}");

    let (status, h, body) = c.raw(&format!("{base}/report/export?format=txt")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(h[header::CONTENT_TYPE].to_str().unwrap().starts_with("text/plain"));
    assert!(h[header::CONTENT_DISPOSITION].to_str().unwrap().contains("sizing-report.txt"));
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains("Half Kelly [1], see [2] and again [1]."), "{text}");
    assert!(text.contains("Sources\n[1] Kelly sizing, "), "{text}");
    assert!(!text.contains(run_id), "{text}");
    assert!(!text.contains("##") && !text.contains("| "), "{text}");

    let (status, h, body) = c.raw(&format!("{base}/report/export?format=pdf")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(h[header::CONTENT_TYPE], "application/pdf");
    assert!(h[header::CONTENT_DISPOSITION].to_str().unwrap().starts_with("attachment; "));
    assert!(body.starts_with(b"%PDF"));
    let pdf = String::from_utf8_lossy(&body);
    assert!(pdf.contains("Kelly sizing") && pdf.contains("Sources"), "the title and the sources are drawn");

    let (status, _, _) = c.raw(&format!("{base}/report/export?format=docx")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

/// A chart block draws what its source stores, on the page and in the PDF; one that names a
/// source of another study, or a column that is not there, says so and draws nothing.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn report_charts_are_read_from_their_source(pool: PgPool) {
    let c = Client::new(&pool).await;
    let study = sid(&c.ok("POST", "/api/lab/studies", Some(json!({ "title": "Charts" }))).await);
    let other = sid(&c.ok("POST", "/api/lab/studies", Some(json!({ "title": "Other" }))).await);
    let base = format!("/api/lab/studies/{study}");
    let csv = "day,ret\n2026-01-01,0.01\n2026-01-02,-0.02\n2026-01-03,0.03\n";
    let text = |name: &str| json!({ "name": name, "content": csv });
    let piece = c.ok("POST", &format!("{base}/pieces/text"), Some(text("ret.csv"))).await;
    let foreign = c.ok("POST", &format!("/api/lab/studies/{other}/pieces/text"), Some(text("ret.csv"))).await;
    let foreign_table = c.ok("POST", &format!("/api/lab/studies/{other}/tables"), Some(json!({ "title": "T" }))).await;
    let run = c.ok("POST", &format!("{base}/runs"), Some(json!({ "action_id": "kelly", "params": { "win_rate": 55, "avg_win": 2.0, "avg_loss": 1.0 } }))).await;

    // An image a script made: its bytes are written where the store keeps them.
    let mut png_bytes = Vec::new();
    let mut enc = png::Encoder::new(&mut png_bytes, 2, 1);
    enc.set_color(png::ColorType::Rgb);
    enc.write_header().unwrap().write_image_data(&[255, 0, 0, 0, 0, 255]).unwrap();
    let new = otw_store::lab::NewPiece {
        id: Uuid::new_v4(), study_id: study, run_id: None, name: "plot.png", kind: "script", mime: "image/png",
        size: png_bytes.len() as i64, source_url: None, created_by: "user",
    };
    let image = otw_store::lab::create_piece(&pool, &new).await.unwrap();
    let path = crate::lab_pieces_api::piece_path(&c.state, &image);
    tokio::fs::create_dir_all(path.parent().unwrap()).await.unwrap();
    tokio::fs::write(&path, &png_bytes).await.unwrap();

    let block = |v: Value| format!("```chart\n{v}\n```\n\n");
    let md = format!(
        "# Charts\n\nText.\n\n{}{}{}{}{}{}",
        block(json!({ "piece": piece["id"], "kind": "line", "x": "day", "y": ["ret"], "format": "pct", "title": "Daily return" })),
        block(json!({ "piece": image.id, "title": "Script plot" })),
        block(json!({ "piece": piece["id"], "kind": "line", "x": "day", "y": ["nope"] })),
        block(json!({ "piece": foreign["id"], "kind": "line", "x": "day", "y": ["ret"] })),
        block(json!({ "table": foreign_table["id"], "kind": "bar", "x": "a", "y": ["b"] })),
        block(json!({ "run": run["id"], "chart": "nope" })),
    );
    c.ok("PUT", &format!("{base}/report"), Some(json!({ "markdown": md }))).await;
    let f = c.ok("GET", &format!("{base}/report/figures"), None).await;
    assert_eq!(f.as_array().unwrap().len(), 6, "{f}");
    assert_eq!(f[0]["data"]["series"][0]["values"], json!([0.01, -0.02, 0.03]), "{f}");
    assert_eq!((&f[0]["data"]["xKind"], &f[0]["format"], &f[0]["title"]), (&json!("time"), &json!("pct"), &json!("Daily return")));
    assert_eq!(f[1]["image"], json!(image.id));
    assert!(f[2]["error"].as_str().unwrap().contains("nope"), "{f}");
    for i in 2..6 {
        assert!(f[i]["error"].is_string() && f[i]["data"].is_null(), "{f}");
    }

    let (status, _, body) = c.raw(&format!("{base}/report/export?format=pdf")).await;
    assert_eq!(status, StatusCode::OK);
    let pdf = String::from_utf8_lossy(&body);
    assert!(pdf.contains("/Im0 Do") && pdf.contains("/Width 2 /Height 1"), "the image is embedded");
    assert!(pdf.contains("Daily return") && pdf.contains("Chart not drawn"), "captions are printed");
    let (_, _, body) = c.raw(&format!("{base}/report/export?format=md")).await;
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains("Daily return [^1]") && !text.contains("```chart") && !text.contains('\u{E002}'), "{text}");
}

/// Stored bars for a demo dataset: a seeded random walk, `n` bars of `step` seconds ending now.
async fn walk(pool: &PgPool, provider: &str, asset: &str, ticker: &str, tf: &str, step: i64, n: usize, seed: u64) -> Uuid {
    let id = otw_store::histdata::upsert_dataset(pool, provider, asset, ticker, tf).await.unwrap();
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let end = time::OffsetDateTime::now_utc().unix_timestamp() / step * step - step;
    let mut close = 100.0;
    let mut bars = Vec::with_capacity(n);
    for i in 0..n {
        let z = (next() + next() + next() - 1.5) * 2.0;
        let open = close;
        close = open * (0.01 * z).exp();
        bars.push(otw_store::histdata::Bar {
            ts: time::OffsetDateTime::from_unix_timestamp(end - (n - 1 - i) as i64 * step).unwrap(),
            open,
            high: open.max(close) * 1.002,
            low: open.min(close) * 0.998,
            close,
            volume: 1000.0 + 500.0 * next(),
            adj_open: None,
            adj_high: None,
            adj_low: None,
            adj_close: None,
        });
    }
    otw_store::histdata::write_bars(pool, id, &bars).await.unwrap();
    id
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}"))).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_demo_lab_is_seeded_from_the_stored_bars_once(pool: PgPool) {
    let c = Client::new(&pool).await;
    walk(&pool, "binance", "crypto", "BTCUSDT", "1h", 3600, 900, 1).await;
    walk(&pool, "binance", "crypto", "ETHUSDT", "15m", 900, 900, 2).await;
    walk(&pool, "yahoo", "equity", "AAPL", "1d", 86_400, 400, 3).await;
    for (i, t) in ["SPY", "MSFT", "AMZN", "GOOGL"].iter().enumerate() {
        walk(&pool, "yahoo", "equity", t, "1d", 86_400, 300, 10 + i as u64).await;
    }
    for (i, t) in ["SOLUSDT", "XRPUSDT"].iter().enumerate() {
        walk(&pool, "binance", "crypto", t, "1h", 3600, 800, 20 + i as u64).await;
    }

    crate::demo_modules::lab_seed(&c.state).await.unwrap();
    let counts = |p: PgPool| async move {
        let mut v = Vec::new();
        for t in ["lab_studies", "lab_runs", "lab_pieces", "lab_links", "lab_agent_runs", "lab_agent_events", "lab_universes", "lab_folders"] {
            v.push(count(&p, t).await);
        }
        v
    };
    let first = counts(pool.clone()).await;
    crate::demo_modules::lab_seed(&c.state).await.unwrap();
    assert_eq!(counts(pool.clone()).await, first, "a second seed adds nothing");

    let studies = c.ok("GET", "/api/lab/studies", None).await;
    let studies = studies.as_array().unwrap();
    assert_eq!(studies.len(), 4);
    let by_title = |t: &str| studies.iter().find(|s| s["title"] == t).unwrap_or_else(|| panic!("no study {t}")).clone();
    let crypto = by_title(crate::demo_modules::LAB_STUDIES[0]);
    let equity = by_title(crate::demo_modules::LAB_STUDIES[1]);
    assert_eq!(crypto["agent_status"], "done");
    assert_eq!(crypto["universe_ids"].as_array().unwrap().len(), 1);

    for s in [&crypto, &equity] {
        let base = format!("/api/lab/studies/{}", s["id"].as_str().unwrap());
        let runs = c.ok("GET", &format!("{base}/runs"), None).await;
        let runs = runs.as_array().unwrap();
        assert!(runs.iter().all(|r| r["status"] == "done"), "{runs:?}");
        let actions: Vec<&str> = runs.iter().filter(|r| r["action_id"] != "agent").map(|r| r["action_id"].as_str().unwrap()).collect();
        assert!(actions.len() >= 3, "{actions:?}");
        // One profile, and one batch whose comparison has a row per asset of the universe.
        assert_eq!(actions.iter().filter(|a| **a == "profile").count(), 1, "{actions:?}");
        let group = runs.iter().find_map(|r| r["group_id"].as_str()).expect("a batch");
        let cmp = c.ok("GET", &format!("/api/lab/run-groups/{group}"), None).await;
        assert_eq!(cmp["action_id"], "single");
        assert_eq!(cmp["rows"].as_array().unwrap().len(), 2, "{cmp}");
        assert!(cmp["rows"].as_array().unwrap().iter().all(|r| r["values"]["volatility"].is_number()), "{cmp}");
        assert_eq!(c.ok("GET", &format!("{base}/runs?group_id={group}"), None).await, cmp);

        // Every figure of a table is one its run stored.
        let tables = c.ok("GET", &format!("{base}/tables"), None).await;
        let table = tables[0]["id"].as_str().unwrap();
        let data = c.ok("GET", &format!("/api/databases/{table}"), None).await;
        let col = |name: &str| data["columns"].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap()["id"].as_str().unwrap().to_string();
        let (run_col, metric_col, value_col) = (col("Run"), col("Metric"), col("Value"));
        let rows = data["rows"].as_array().unwrap();
        assert!(rows.len() >= 5, "{data}");
        for row in rows {
            let label = row["cells"][&run_col].as_str().unwrap();
            let action = label.split(' ').next().unwrap();
            let run = runs.iter().find(|r| r["action_id"] == action).unwrap();
            let full = c.ok("GET", &format!("/api/lab/runs/{}", run["id"].as_str().unwrap()), None).await;
            let pointer = format!("/{}", row["cells"][&metric_col].as_str().unwrap().replace('.', "/"));
            assert_eq!(full["result"].pointer(&pointer).and_then(Value::as_f64), row["cells"][&value_col].as_f64(), "{label} {pointer}");
        }

        let pieces = c.ok("GET", &format!("{base}/pieces"), None).await;
        let names: Vec<&str> = pieces.as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
        assert!(names.iter().any(|n| n.ends_with(".csv")) && names.iter().any(|n| n.ends_with(".md")), "{names:?}");
        assert!(!c.ok("GET", &format!("{base}/links"), None).await.as_array().unwrap().is_empty());
        let report = c.ok("GET", &format!("{base}/report"), None).await;
        let md = report["markdown"].as_str().unwrap();
        assert!(md.contains("[run:") && md.contains("[table:") && md.contains("[piece:"), "{md}");
        let (status, _, body) = c.raw(&format!("{base}/report/export?format=pdf")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.starts_with(b"%PDF"));
    }

    // Nothing was left out of the equity study: its pair shares a timeframe.
    let runs = c.ok("GET", &format!("/api/lab/studies/{}/runs", equity["id"].as_str().unwrap()), None).await;
    for action in ["pairs", "voltarget", "events", "backtest"] {
        assert!(runs.as_array().unwrap().iter().any(|r| r["action_id"] == action), "no {action} run");
    }

    // The two studies over a common window: ready universes, a batch per asset, a report.
    for (title, n) in [(crate::demo_modules::LAB_STUDIES[2], 5), (crate::demo_modules::LAB_STUDIES[3], 3)] {
        let s = by_title(title);
        let u = c.ok("GET", &format!("/api/lab/universes/{}", s["universe_ids"][0].as_str().unwrap()), None).await;
        assert_eq!((u["ready"].clone(), u["items"].as_array().unwrap().len()), (json!(true), n), "{u}");
        assert!(u["date_from"].is_string() && u["date_until"].is_string(), "{u}");
        let runs = c.ok("GET", &format!("/api/lab/studies/{}/runs", s["id"].as_str().unwrap()), None).await;
        let runs = runs.as_array().unwrap();
        assert_eq!(runs.iter().filter(|r| r["group_id"].is_string()).count(), n);
        let tables = c.ok("GET", &format!("/api/lab/studies/{}/tables", s["id"].as_str().unwrap()), None).await;
        let table = c.ok("GET", &format!("/api/databases/{}", tables[0]["id"].as_str().unwrap()), None).await;
        let rows = table["rows"].as_array().unwrap();
        assert!(rows.len() == n && rows.iter().all(|r| r["cells"].as_object().unwrap().values().filter(|v| v.is_number()).count() == 2), "{table}");
        let report = c.ok("GET", &format!("/api/lab/studies/{}/report", s["id"].as_str().unwrap()), None).await;
        assert!(report["markdown"].as_str().unwrap().contains("## In short"), "{report}");
        assert!(runs.len() > n && runs.iter().all(|r| r["status"] == "done"), "{runs:?}");
    }
    let dips = by_title(crate::demo_modules::LAB_STUDIES[3]);
    assert_eq!(dips["run_scope"]["filters"]["weekdays"], json!([1, 2, 3, 4, 5]));

    // Every report is written, draws all its charts, and cites only what is there.
    for title in crate::demo_modules::LAB_STUDIES {
        let base = format!("/api/lab/studies/{}/report", by_title(title)["id"].as_str().unwrap());
        let md = c.ok("GET", &base, None).await["markdown"].as_str().unwrap().to_string();
        assert!(md.contains("## Method") && md.contains("## Limits") && md.contains("[group:"), "{md}");
        let figures = c.ok("GET", &format!("{base}/figures"), None).await;
        let figures = figures.as_array().unwrap();
        assert!(figures.len() >= 3, "{title}: {figures:?}");
        assert!(figures.iter().all(|f| f["error"].is_null()), "{title}: {figures:?}");
    }

    // The crypto study's agent: one finished main run, one sub-agent, a feed.
    let base = format!("/api/lab/studies/{}", crypto["id"].as_str().unwrap());
    let agent_runs = c.ok("GET", &format!("{base}/agent/runs"), None).await;
    assert_eq!(agent_runs.as_array().unwrap().len(), 1);
    let main = &agent_runs[0];
    assert_eq!(main["status"], "done");
    assert_eq!(main["children"].as_array().unwrap().len(), 1);
    assert_eq!(main["children"][0]["status"], "done");
    let events = c.ok("GET", &format!("/api/lab/agent-runs/{}/events", main["id"].as_str().unwrap()), None).await;
    let kinds: Vec<&str> = events["events"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap_or("")).collect();
    for k in ["status", "turn", "tool", "action_run", "subagent", "table", "piece", "link", "notes"] {
        assert!(kinds.contains(&k), "no {k} event in {kinds:?}");
    }
    let g = c.ok("GET", &format!("{base}/graph"), None).await;
    let types: Vec<&str> = g["nodes"].as_array().unwrap().iter().map(|n| n["type"].as_str().unwrap()).collect();
    for t in ["study", "agent_run", "subagent", "action_run", "table", "piece", "dataset", "report"] {
        assert!(types.contains(&t), "no {t} node in {types:?}");
    }
    assert!(g["edges"].as_array().unwrap().iter().any(|e| e["kind"] == "used" && e["to"].as_str().unwrap().starts_with("piece:")));
    // The equity study has no agent.
    let eq = c.ok("GET", &format!("/api/lab/studies/{}/agent/runs", equity["id"].as_str().unwrap()), None).await;
    assert_eq!(eq, json!([]));
}
