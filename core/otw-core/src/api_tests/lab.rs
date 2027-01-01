//! Lab: study codes, folder deletes, universes that only take catalog datasets, the run
//! refusals, and what a study delete takes with it.
//!
//! No test here sets the in-process router (the MCP test owns it, see `mcp.rs`): a run that
//! reaches dispatch is only checked to be recorded and closed, not for its figures.

use axum::http::StatusCode;
use axum::Router;
use serde_json::{json, Value};
use sqlx::PgPool;

use super::{app, request, send, signed_in, state_over};

struct Client {
    app: Router,
    cookie: String,
}

impl Client {
    async fn new(pool: &PgPool) -> Self {
        let cookie = signed_in(pool).await;
        Client { app: app(state_over(pool.clone()).await), cookie }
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

    async fn study(&self, title: &str) -> Value {
        self.ok("POST", "/api/lab/studies", Some(json!({ "title": title }))).await
    }

    async fn folder(&self, name: &str, parent: Option<&str>) -> String {
        let v = self.ok("POST", "/api/lab/folders", Some(json!({ "name": name, "parent_id": parent }))).await;
        v["id"].as_str().unwrap().to_string()
    }
}

fn id(v: &Value) -> &str {
    v["id"].as_str().unwrap()
}

async fn document_exists(pool: &PgPool, id: &str) -> bool {
    otw_store::documents::get(pool, id.parse().unwrap()).await.unwrap().is_some()
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_study_gets_a_unique_code_and_its_editor_folder(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = c.study("Étude volatilité BTC").await;
    assert_eq!(a["code"], "etude-volatilite-btc");
    assert_eq!(a["status"], "active");
    assert_eq!(a["tags"], json!([]));
    assert_eq!(a["universe_ids"], json!([]));
    let b = c.study("Étude volatilité BTC").await;
    assert_eq!(b["code"], "etude-volatilite-btc-2");

    // Both folders sit in one Editor folder `Lab`, each named after its study's code.
    let fa = otw_store::documents::get(&pool, a["editor_folder_id"].as_str().unwrap().parse().unwrap()).await.unwrap().unwrap();
    let fb = otw_store::documents::get(&pool, b["editor_folder_id"].as_str().unwrap().parse().unwrap()).await.unwrap().unwrap();
    assert_eq!((fa.kind.as_str(), fa.title.as_str()), ("folder", "etude-volatilite-btc"));
    assert_eq!(fa.parent_id, fb.parent_id);
    let root = otw_store::documents::get(&pool, fa.parent_id.unwrap()).await.unwrap().unwrap();
    assert_eq!(root.title, "Lab");

    // The code never follows the title.
    let path = format!("/api/lab/studies/{}", id(&a));
    let v = c.ok("PATCH", &path, Some(json!({ "title": "Renamed", "tags": [" crypto ", "vol", "crypto", ""] }))).await;
    assert_eq!(v["code"], "etude-volatilite-btc");
    assert_eq!(v["title"], "Renamed");
    assert_eq!(v["tags"], json!(["crypto", "vol"]));
    assert_eq!(c.ok("GET", "/api/lab/tags", None).await, json!(["crypto", "vol"]));
    let (status, _) = c.call("PATCH", &path, Some(json!({ "title": "  " }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = c.call("PATCH", &path, Some(json!({ "status": "deleted" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Archived studies leave the default list and stay in `archived` and `all`.
    c.ok("PATCH", &path, Some(json!({ "status": "archived" }))).await;
    let active = c.ok("GET", "/api/lab/studies", None).await;
    assert_eq!(active.as_array().unwrap().len(), 1);
    assert_eq!(c.ok("GET", "/api/lab/studies?status=archived", None).await[0]["id"], a["id"]);
    assert_eq!(c.ok("GET", "/api/lab/studies?status=all", None).await.as_array().unwrap().len(), 2);
    assert_eq!(c.ok("GET", "/api/lab/studies?status=all&tag=vol", None).await.as_array().unwrap().len(), 1);
    assert_eq!(c.ok("GET", "/api/lab/studies?status=all&q=renam", None).await.as_array().unwrap().len(), 1);

    // A duplicate keeps the content and gets its own code and Editor folder.
    let d = c.ok("POST", &format!("{path}/duplicate"), None).await;
    assert_eq!(d["title"], "Renamed (copy)");
    assert_eq!(d["code"], "renamed-copy");
    let d2 = c.ok("POST", &format!("{path}/duplicate"), None).await;
    assert_eq!(d2["title"], "Renamed (copy 2)");
    let d3 = c.ok("POST", &format!("/api/lab/studies/{}/duplicate", id(&d)), None).await;
    assert_eq!(d3["title"], "Renamed (copy 3)", "a copy of a copy counts on");
    assert_eq!(d["tags"], json!(["crypto", "vol"]));
    assert_eq!(d["status"], "active");
    assert_ne!(d["editor_folder_id"], a["editor_folder_id"]);

    let (status, _) = c.call("GET", "/api/lab/studies/00000000-0000-0000-0000-000000000000", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn deleting_a_folder_moves_its_content_up(pool: PgPool) {
    let c = Client::new(&pool).await;
    let top = c.folder("Top", None).await;
    let mid = c.folder("Mid", Some(&top)).await;
    let low = c.folder("Low", Some(&mid)).await;
    let s = c.study("Filed").await;
    let path = format!("/api/lab/studies/{}", id(&s));
    c.ok("PATCH", &path, Some(json!({ "folder_id": mid }))).await;

    // A folder cannot go inside itself or its own descendant.
    let (status, _) = c.call("PATCH", &format!("/api/lab/folders/{top}"), Some(json!({ "parent_id": low }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = c.call("DELETE", &format!("/api/lab/folders/{mid}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let folders = c.ok("GET", "/api/lab/folders", None).await;
    let low_now = folders.as_array().unwrap().iter().find(|f| f["id"] == low.as_str()).unwrap();
    assert_eq!(low_now["parent_id"], top.as_str());
    assert_eq!(c.ok("GET", &path, None).await["folder_id"], top.as_str());

    // `null` files the study at the root again.
    assert_eq!(c.ok("PATCH", &path, Some(json!({ "folder_id": null }))).await["folder_id"], Value::Null);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_universe_names_instruments_and_downloads_what_is_missing(pool: PgPool) {
    let c = Client::new(&pool).await;
    let unknown = "00000000-0000-0000-0000-0000000000aa";
    let (status, v) = c.call("POST", "/api/lab/universes", Some(json!({ "name": "U", "dataset_ids": [unknown] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains(unknown), "{v}");

    let btc = otw_store::histdata::upsert_dataset(&pool, "binance", "crypto", "BTCUSDT", "1d").await.unwrap();
    let eth = otw_store::histdata::upsert_dataset(&pool, "binance", "crypto", "ETHUSDT", "1d").await.unwrap();
    let (status, _) = c.call("POST", "/api/lab/universes", Some(json!({ "name": "U", "dataset_ids": [btc, btc] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // A timeframe the provider does not serve is refused, never swapped for another.
    let sol = |tf: &str| json!({ "provider": "binance", "asset_type": "crypto", "ticker": "SOLUSDT", "timeframe": tf });
    let (status, _) = c.call("POST", "/api/lab/universes", Some(json!({ "name": "U", "items": [sol("7m")] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // Instruments by coordinates (nothing stored yet) and stored datasets, in one universe.
    let body = json!({ "name": "Majors", "items": [sol("1d")], "dataset_ids": [eth, btc], "date_from": "2024-01-01" });
    let u = c.ok("POST", "/api/lab/universes", Some(body)).await;
    assert_eq!(u["items"][0]["ticker"], "SOLUSDT");
    assert_eq!(u["items"][0]["dataset_id"], Value::Null);
    assert_eq!(u["items"][0]["state"], "to_download");
    assert_eq!(u["items"][1]["dataset_id"], eth.to_string());
    assert_eq!(u["date_from"], "2024-01-01T00:00:00Z");
    assert_eq!(u["ready"], false);
    let upath = format!("/api/lab/universes/{}", id(&u));

    // A dataset deleted since: the instrument stays, to download again.
    sqlx::query("DELETE FROM histdata_datasets WHERE id = $1").bind(eth).execute(&pool).await.unwrap();
    let v = c.ok("GET", &upath, None).await;
    assert_eq!(v["items"][1]["ticker"], "ETHUSDT");
    assert_eq!(v["items"][1]["dataset_id"], Value::Null);

    // A batch over it is refused until its bars are there, naming the fix.
    let s = c.study("Uses majors").await;
    let batch = json!({ "action_id": "single", "universe_id": id(&u), "params": {} });
    let (status, v) = c.call("POST", &format!("/api/lab/studies/{}/runs/batch", id(&s)), Some(batch)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains("/prepare"), "{v}");

    // Preparing queues one download per instrument, once.
    let p = c.ok("POST", &format!("{upath}/prepare"), None).await;
    assert_eq!(p["queued"], 3);
    assert!(p["items"].as_array().unwrap().iter().all(|i| i["state"] == "downloading" && !i["dataset_id"].is_null()), "{p}");
    assert_eq!(c.ok("POST", &format!("{upath}/prepare"), None).await["queued"], 0);

    // A copy: same instruments and window, its own name.
    let d = c.ok("POST", &format!("{upath}/duplicate"), None).await;
    assert_eq!(d["name"], "Majors (copy)");
    assert_eq!(d["items"].as_array().unwrap().len(), 3);
    assert_eq!(d["date_from"], u["date_from"]);

    // A study's run scope is checked when it is saved.
    let spath = format!("/api/lab/studies/{}", id(&s));
    let (status, _) = c.call("PATCH", &spath, Some(json!({ "run_scope": { "filters": { "weekdays": [8] } } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let v = c.ok("PATCH", &spath, Some(json!({ "run_scope": { "from": "2024-03-01", "filters": { "weekdays": [1, 2, 3, 4, 5] } } }))).await;
    assert_eq!(v["run_scope"]["from"], "2024-03-01");
    assert_eq!(v["run_scope"]["filters"]["weekdays"], json!([1, 2, 3, 4, 5]));

    // Attached to a study, then deleted: the study loses it.
    let path = format!("/api/lab/studies/{}", id(&s));
    let v = c.ok("PATCH", &path, Some(json!({ "universe_ids": [id(&u)] }))).await;
    assert_eq!(v["universe_ids"], json!([id(&u)]));
    let (status, _) = c.call("PATCH", &path, Some(json!({ "universe_ids": [unknown] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = c.call("DELETE", &format!("/api/lab/universes/{}", id(&u)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(c.ok("GET", &path, None).await["universe_ids"], json!([]));
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_run_is_refused_before_it_starts(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Runs").await;
    let runs = format!("/api/lab/studies/{}/runs", id(&s));

    let (status, v) = c.call("POST", &runs, Some(json!({ "action_id": "astrology", "dataset_ids": [] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains("astrology"), "{v}");
    let (status, _) = c.call("POST", &runs, Some(json!({ "action_id": "kelly", "params": { "win_rate": 50 } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = c.call("POST", &runs, Some(json!({ "action_id": "single", "dataset_ids": [] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(c.ok("GET", &runs, None).await, json!([]));

    c.ok("PATCH", &format!("/api/lab/studies/{}", id(&s)), Some(json!({ "status": "archived" }))).await;
    let kelly = json!({ "action_id": "kelly", "params": { "win_rate": 50, "avg_win": 2.0, "avg_loss": 1.0 } });
    let (status, _) = c.call("POST", &runs, Some(kelly)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(c.ok("GET", &runs, None).await, json!([]));
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn deleting_a_study_keeps_its_tables_unless_asked(pool: PgPool) {
    let c = Client::new(&pool).await;

    let kept = c.study("Kept tables").await;
    let t = c.ok("POST", &format!("/api/lab/studies/{}/tables", id(&kept)), Some(json!({ "title": "Results" }))).await;
    let listed = c.ok("GET", &format!("/api/lab/studies/{}/tables", id(&kept)), None).await;
    assert_eq!(listed[0]["id"], t["id"]);
    assert_eq!(listed[0]["title"], "Results");
    // A run is recorded and closed whatever the dispatch answers here.
    let kelly = json!({ "action_id": "kelly", "params": { "win_rate": 50, "avg_win": 2.0, "avg_loss": 1.0 } });
    let run = c.ok("POST", &format!("/api/lab/studies/{}/runs", id(&kept)), Some(kelly)).await;
    assert!(["done", "error"].contains(&run["status"].as_str().unwrap()), "{run}");
    assert!(run["finished_at"].is_string());
    let listed = c.ok("GET", &format!("/api/lab/studies/{}/runs", id(&kept)), None).await;
    assert!(listed[0].get("result").is_none());

    let (status, _) = c.call("DELETE", &format!("/api/lab/studies/{}", id(&kept)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(document_exists(&pool, id(&t)).await);
    assert!(document_exists(&pool, kept["editor_folder_id"].as_str().unwrap()).await);
    let (status, _) = c.call("GET", &format!("/api/lab/runs/{}", id(&run)), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let gone = c.study("Gone tables").await;
    let t = c.ok("POST", &format!("/api/lab/studies/{}/tables", id(&gone)), Some(json!({ "title": "Scratch" }))).await;
    let (status, _) = c.call("DELETE", &format!("/api/lab/studies/{}?delete_tables=true", id(&gone)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!document_exists(&pool, id(&t)).await);
    assert!(!document_exists(&pool, gone["editor_folder_id"].as_str().unwrap()).await);
}

// ── Links and pieces ─────────────────────────────────────────────────────────

impl Client {
    async fn link(&self, study: &Value, body: Value) -> (StatusCode, Value) {
        self.call("POST", &format!("/api/lab/studies/{}/links", id(study)), Some(body)).await
    }

    async fn links(&self, study: &Value, query: &str) -> Vec<Value> {
        let v = self.ok("GET", &format!("/api/lab/studies/{}/links{query}", id(study)), None).await;
        v.as_array().unwrap().clone()
    }

    /// The raw response, for its headers and bytes.
    async fn raw(&self, req: axum::http::Request<axum::body::Body>) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        use tower::ServiceExt;
        let resp = self.app.clone().oneshot(req).await.unwrap();
        let (parts, body) = resp.into_parts();
        let bytes = axum::body::to_bytes(body, 64 * 1024 * 1024).await.unwrap().to_vec();
        (parts.status, parts.headers, bytes)
    }

    async fn upload(&self, study: &Value, name: &str, bytes: &[u8]) -> (StatusCode, Value) {
        let boundary = "lab-test-boundary";
        let mut body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\n\
             Content-Type: image/png\r\n\r\n"
        )
        .into_bytes();
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let req = axum::http::Request::builder()
            .method("POST")
            .uri(format!("/api/lab/studies/{}/pieces", id(study)))
            .header(axum::http::header::HOST, "otw.test")
            .header(axum::http::header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
            .header(axum::http::header::COOKIE, format!("{}={}", crate::SESSION_COOKIE, self.cookie))
            .body(axum::body::Body::from(body))
            .unwrap();
        let (status, _, bytes) = self.raw(req).await;
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    async fn get_raw(&self, piece: &Value) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        let path = format!("/api/lab/pieces/{}/raw", id(piece));
        self.raw(request("GET", &path, None, Some(&self.cookie), &[])).await
    }
}

async fn page(pool: &PgPool, title: &str) -> String {
    otw_store::documents::create(pool, None, "page", title).await.unwrap().id.to_string()
}

fn piece_file(study: &Value, piece: &Value) -> std::path::PathBuf {
    std::env::temp_dir().join("lab").join(id(study)).join(id(piece))
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn an_existing_object_links_once_and_a_missing_one_is_refused(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Links").await;
    let doc = page(&pool, "Notes").await;

    let kinds = c.ok("GET", "/api/lab/link-kinds", None).await;
    assert!(kinds.as_array().unwrap().iter().any(|k| k["module"] == "editor" && k["kind"] == "document"));

    let body = json!({ "module": "editor", "kind": "document", "object_id": doc });
    let (status, l) = c.link(&s, body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!((l["label"].as_str(), l["broken"].as_bool(), l["temporary"].as_bool()), (Some("Notes"), Some(false), Some(false)));
    assert_eq!(l["url"], format!("/editor?doc={doc}"));
    assert_eq!(l["created_by"], "user");
    assert_eq!(l["run_id"], Value::Null);
    // Linking it again answers the same link.
    let (_, again) = c.link(&s, json!({ "module": "editor", "kind": "document", "object_id": doc, "temporary": true })).await;
    assert_eq!(again["id"], l["id"]);
    assert_eq!(again["temporary"], false);
    assert_eq!(c.links(&s, "").await.len(), 1);
    // Linking never renames.
    assert_eq!(otw_store::documents::get(&pool, doc.parse().unwrap()).await.unwrap().unwrap().title, "Notes");

    let missing = "00000000-0000-0000-0000-0000000000ab";
    let (status, v) = c.link(&s, json!({ "module": "editor", "kind": "document", "object_id": missing })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains(missing), "{v}");
    // A page is not a database.
    let (status, _) = c.link(&s, json!({ "module": "editor", "kind": "database", "object_id": doc })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = c.link(&s, json!({ "module": "trading", "kind": "order", "object_id": doc })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // A dataset is never temporary.
    let ds = otw_store::histdata::upsert_dataset(&pool, "binance", "crypto", "BTCUSDT", "1d").await.unwrap();
    let (status, _) = c.link(&s, json!({ "module": "histdata", "kind": "dataset", "object_id": ds, "temporary": true })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, v) = c.link(&s, json!({ "module": "histdata", "kind": "dataset", "object_id": ds })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["url"], format!("/histviz?dataset={ds}"));
    assert_eq!(v["label"], "BTCUSDT 1d (binance)");

    // A table made from the Lab is linked as the user's own.
    let t = c.ok("POST", &format!("/api/lab/studies/{}/tables", id(&s)), Some(json!({ "title": "Results" }))).await;
    let tables: Vec<Value> = c.links(&s, "?temporary=false").await.into_iter().filter(|l| l["kind"] == "database").collect();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0]["object_id"], t["id"]);
    assert_eq!(tables[0]["module"], "editor");
    assert!(c.links(&s, "?temporary=true").await.is_empty());
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn register_link_is_idempotent(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Register").await;
    let study_id = id(&s).parse().unwrap();
    let run = otw_store::lab::start_run(&pool, study_id, "kelly", "agent", &[], &json!({}), None).await.unwrap();
    let new = |label: &'static str, temporary: bool| otw_store::lab::NewLink {
        study_id,
        module: "scanner",
        kind: "hive",
        object_id: "6f1c1d7e-1111-4222-8333-944455556666",
        label,
        temporary,
        created_by: "agent",
        run_id: Some(run),
    };
    let a = otw_store::lab::register_link(&pool, &new("lab:register/H", true)).await.unwrap();
    let b = otw_store::lab::register_link(&pool, &new("", false)).await.unwrap();
    assert_eq!(a.id, b.id);
    assert!(b.temporary);
    assert_eq!(b.label, "lab:register/H");
    assert_eq!(b.run_id, Some(run));
    let c2 = otw_store::lab::register_link(&pool, &new("renamed", false)).await.unwrap();
    assert_eq!((c2.id, c2.label.as_str()), (a.id, "renamed"));
    // The run goes, the link stays without it.
    otw_store::lab::delete_run(&pool, run).await.unwrap();
    assert_eq!(otw_store::lab::get_link(&pool, a.id).await.unwrap().unwrap().run_id, None);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn an_object_deleted_in_its_module_reads_as_broken(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Broken").await;
    let hive = otw_store::scanner::create_hive(&pool, "Majors", "chart-1").await.unwrap();
    let (_, l) = c.link(&s, json!({ "module": "scanner", "kind": "hive", "object_id": hive.id })).await;
    assert_eq!(l["broken"], false);
    assert_eq!(l["url"], "/scanner");
    otw_store::scanner::update_hive(&pool, hive.id, "Majors 2", "chart-1", None).await.unwrap();
    assert_eq!(c.links(&s, "").await[0]["label"], "Majors 2");

    otw_store::scanner::delete_hive(&pool, hive.id).await.unwrap();
    let listed = c.links(&s, "").await;
    assert_eq!(listed[0]["broken"], true);
    // The name it had when linked.
    assert_eq!(listed[0]["label"], "Majors");
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn promote_drops_the_prefix_and_the_flag(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Promote me").await;
    let code = s["code"].as_str().unwrap();
    let doc = page(&pool, &crate::lab::links::temp_name(code, "Draft")).await;
    let hive = otw_store::scanner::create_hive(&pool, &crate::lab::links::temp_name(code, "Picks"), "chart-2").await.unwrap();
    let (_, ld) = c.link(&s, json!({ "module": "editor", "kind": "document", "object_id": doc, "temporary": true })).await;
    let (_, lh) = c.link(&s, json!({ "module": "scanner", "kind": "hive", "object_id": hive.id, "temporary": true })).await;
    assert_eq!(ld["label"], "lab:promote-me/Draft");
    assert_eq!(c.links(&s, "?temporary=true").await.len(), 2);

    let p = c.ok("POST", &format!("/api/lab/links/{}/promote", id(&ld)), None).await;
    assert_eq!((p["temporary"].as_bool(), p["label"].as_str()), (Some(false), Some("Draft")));
    assert_eq!(otw_store::documents::get(&pool, doc.parse().unwrap()).await.unwrap().unwrap().title, "Draft");
    let p = c.ok("POST", &format!("/api/lab/links/{}/promote", id(&lh)), None).await;
    assert_eq!(p["label"], "Picks");
    let h = otw_store::scanner::get_hive(&pool, hive.id).await.unwrap().unwrap();
    assert_eq!((h.name.as_str(), h.color.as_str()), ("Picks", "chart-2"));
    assert!(c.links(&s, "?temporary=true").await.is_empty());
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn only_a_temporary_object_is_deleted_with_its_link(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Unlink").await;
    let kept = page(&pool, "Consulted").await;
    let temp = page(&pool, "lab:unlink/Scratch").await;
    let (_, lk) = c.link(&s, json!({ "module": "editor", "kind": "document", "object_id": kept })).await;
    let (_, lt) = c.link(&s, json!({ "module": "editor", "kind": "document", "object_id": temp, "temporary": true })).await;

    let (status, _) = c.call("DELETE", &format!("/api/lab/links/{}?delete_object=true", id(&lk)), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(document_exists(&pool, &kept).await);
    assert_eq!(c.links(&s, "").await.len(), 2);
    let (status, _) = c.call("DELETE", &format!("/api/lab/links/{}", id(&lk)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(document_exists(&pool, &kept).await);

    let (status, _) = c.call("DELETE", &format!("/api/lab/links/{}?delete_object=true", id(&lt)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!document_exists(&pool, &temp).await);
    assert!(c.links(&s, "").await.is_empty());
    let (status, _) = c.call("DELETE", &format!("/api/lab/links/{}", id(&lt)), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn cleanup_deletes_the_temporary_objects_only(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Cleanup").await;
    let study_id: uuid::Uuid = id(&s).parse().unwrap();
    let kept = page(&pool, "Consulted").await;
    let temp = page(&pool, "lab:cleanup/Scratch").await;
    let hive = otw_store::scanner::create_hive(&pool, "lab:cleanup/H", "chart-1").await.unwrap();
    let signal = otw_store::scanner::create_signal(&pool, "lab:cleanup/S", "event", &json!({}), "chart-1").await.unwrap();
    let alert = otw_store::scanner::create_alert(
        &pool,
        otw_store::scanner::AlertInput {
            name: "lab:cleanup/A",
            enabled: false,
            target_kind: "hive",
            target_id: hive.id,
            signal_ids: &[signal.id],
            notify: "digest",
            channels: &json!([]),
            cooldown_secs: 0,
        },
    )
    .await
    .unwrap();
    c.link(&s, json!({ "module": "editor", "kind": "document", "object_id": kept })).await;
    // The signal is linked first: the alert that uses it must still go before it.
    for (kind, oid) in [("signal", signal.id), ("alert", alert.id), ("hive", hive.id)] {
        let (status, v) = c.link(&s, json!({ "module": "scanner", "kind": kind, "object_id": oid, "temporary": true })).await;
        assert_eq!(status, StatusCode::OK, "{v}");
    }
    // One temporary object belongs to a run.
    let run = otw_store::lab::start_run(&pool, study_id, "kelly", "agent", &[], &json!({}), None).await.unwrap();
    let by_run = otw_store::lab::NewLink {
        study_id,
        module: "editor",
        kind: "document",
        object_id: &temp,
        label: "lab:cleanup/Scratch",
        temporary: true,
        created_by: "agent",
        run_id: Some(run),
    };
    otw_store::lab::register_link(&pool, &by_run).await.unwrap();

    let path = format!("/api/lab/studies/{}/cleanup", id(&s));
    let v = c.ok("POST", &path, Some(json!({ "run_id": run }))).await;
    assert_eq!(v, json!({ "deleted": 1, "failed": [] }));
    assert!(!document_exists(&pool, &temp).await);
    assert!(otw_store::scanner::get_hive(&pool, hive.id).await.unwrap().is_some());

    let (status, _) = c.call("POST", &path, Some(json!({ "run_id": "00000000-0000-0000-0000-0000000000ac" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let v = c.ok("POST", &path, None).await;
    assert_eq!(v, json!({ "deleted": 3, "failed": [] }));
    assert!(otw_store::scanner::get_signal(&pool, signal.id).await.unwrap().is_none());
    assert!(otw_store::scanner::get_alert(&pool, alert.id).await.unwrap().is_none());
    assert!(otw_store::scanner::get_hive(&pool, hive.id).await.unwrap().is_none());
    assert!(document_exists(&pool, &kept).await);
    let left = c.links(&s, "").await;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["object_id"], kept.as_str());
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn deleting_a_study_takes_its_pieces_and_temporary_objects_only_when_asked(pool: PgPool) {
    let c = Client::new(&pool).await;

    let keep = c.study("Keeps temps").await;
    let t1 = page(&pool, "lab:keeps-temps/T").await;
    c.link(&keep, json!({ "module": "editor", "kind": "document", "object_id": t1, "temporary": true })).await;
    let (_, p1) = c.upload(&keep, "notes.txt", b"hello").await;
    assert!(piece_file(&keep, &p1).exists());
    let (status, _) = c.call("DELETE", &format!("/api/lab/studies/{}", id(&keep)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(document_exists(&pool, &t1).await);
    assert!(!piece_file(&keep, &p1).exists());
    assert!(!std::env::temp_dir().join("lab").join(id(&keep)).exists());

    let drop = c.study("Drops temps").await;
    let t2 = page(&pool, "lab:drops-temps/T").await;
    let consulted = page(&pool, "Consulted").await;
    c.link(&drop, json!({ "module": "editor", "kind": "document", "object_id": t2, "temporary": true })).await;
    c.link(&drop, json!({ "module": "editor", "kind": "document", "object_id": consulted })).await;
    let path = format!("/api/lab/studies/{}?delete_temporary=true", id(&drop));
    let (status, _) = c.call("DELETE", &path, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!document_exists(&pool, &t2).await);
    assert!(document_exists(&pool, &consulted).await);
    let left: (i64,) = sqlx::query_as("SELECT count(*) FROM lab_links").fetch_one(&pool).await.unwrap();
    assert_eq!(left.0, 0);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_piece_is_typed_from_its_bytes_and_never_runs_in_the_app(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Pieces").await;
    let csp = "sandbox; default-src 'none'";

    // Declared as a PNG, named .png: HTML all the same.
    let html = b"<!DOCTYPE html><html><script>alert(1)</script></html>";
    let (status, p) = c.upload(&s, "evil.png", html).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!((p["kind"].as_str(), p["mime"].as_str(), p["size"].as_i64()), (Some("upload"), Some("text/html"), Some(html.len() as i64)));
    assert_eq!(p["name"], "evil.png");
    assert_eq!((p["source_url"].clone(), p["fetched_at"].clone(), p["run_id"].clone()), (Value::Null, Value::Null, Value::Null));
    let (status, h, bytes) = c.get_raw(&p).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(h["content-type"], "text/plain; charset=utf-8");
    assert_eq!(h["content-security-policy"], csp);
    assert_eq!(h["x-content-type-options"], "nosniff");
    assert_eq!(bytes, html);

    let png = [[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a].as_slice(), &[0u8; 64]].concat();
    let (_, img) = c.upload(&s, "chart", &png).await;
    assert_eq!(img["mime"], "image/png");
    let (_, h, _) = c.get_raw(&img).await;
    assert_eq!(h["content-type"], "image/png");
    assert!(h["content-disposition"].to_str().unwrap().starts_with("inline"));
    assert_eq!(h["content-security-policy"], csp);

    let (_, bin) = c.upload(&s, "blob.txt", &[0xff, 0x00, 0x13, 0x37]).await;
    assert_eq!(bin["mime"], "application/octet-stream");
    let (_, h, _) = c.get_raw(&bin).await;
    assert_eq!(h["content-type"], "application/octet-stream");
    assert!(h["content-disposition"].to_str().unwrap().starts_with("attachment"));
    assert_eq!(h["x-content-type-options"], "nosniff");

    let listed = c.ok("GET", &format!("/api/lab/studies/{}/pieces", id(&s)), None).await;
    assert_eq!(listed.as_array().unwrap().len(), 3);

    // Deleting a piece takes its bytes.
    assert!(piece_file(&s, &bin).exists());
    let (status, _) = c.call("DELETE", &format!("/api/lab/pieces/{}", id(&bin)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!piece_file(&s, &bin).exists());
    let (status, _, _) = c.get_raw(&bin).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The size setting holds.
    otw_store::settings::set(&pool, "lab_piece_max_mb", "1").await.unwrap();
    let (status, v) = c.upload(&s, "big.bin", &vec![b'a'; 1024 * 1024 + 1]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    let (status, _) = c.upload(&s, "empty.txt", b"").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(c.ok("GET", &format!("/api/lab/studies/{}/pieces", id(&s)), None).await.as_array().unwrap().len(), 2);

    c.call("DELETE", &format!("/api/lab/studies/{}", id(&s)), None).await;
    assert!(!piece_file(&s, &p).exists());
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn fetching_a_piece_never_reaches_an_internal_address(pool: PgPool) {
    let c = Client::new(&pool).await;
    let s = c.study("Fetch").await;
    let path = format!("/api/lab/studies/{}/pieces/fetch", id(&s));
    for url in ["http://127.0.0.1:8080/api/health", "http://localhost/", "http://169.254.169.254/latest/meta-data", "http://10.0.0.1/x"] {
        let (status, v) = c.call("POST", &path, Some(json!({ "url": url }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{url}: {v}");
        assert!(v["error"].as_str().unwrap().contains("private network"), "{url}: {v}");
    }
    // A bracketed IPv6 host does not resolve through the guard: refused all the same.
    let (status, _) = c.call("POST", &path, Some(json!({ "url": "http://[::1]/" }))).await;
    assert!(!status.is_success());
    let (status, _) = c.call("POST", &path, Some(json!({ "url": "file:///etc/passwd" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(c.ok("GET", &format!("/api/lab/studies/{}/pieces", id(&s)), None).await, json!([]));
}
