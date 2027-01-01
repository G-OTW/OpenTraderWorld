//! Lab, round 9: one unit conversion for the page and the agent, verdicts and key figures,
//! names instead of ids, refusals before a run, the condition rule backtested in the Lab,
//! batches over a universe with their table and CSV, the graph's lanes, and the Lab run's
//! own switch for outside writes.

use axum::http::StatusCode;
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

    async fn raw(&self, path: &str) -> (StatusCode, axum::http::HeaderMap, String) {
        let resp = self.app.clone().oneshot(request("GET", path, None, Some(&self.cookie), &[])).await.unwrap();
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = axum::body::to_bytes(resp.into_body(), 16 * 1024 * 1024).await.unwrap();
        (status, headers, String::from_utf8_lossy(&bytes).to_string())
    }

    async fn study(&self, title: &str) -> String {
        self.ok("POST", "/api/lab/studies", Some(json!({ "title": title }))).await["id"].as_str().unwrap().to_string()
    }
}

/// A seeded random walk of `n` daily bars ending two days ago.
async fn walk(pool: &PgPool, ticker: &str, n: usize, seed: u64) -> Uuid {
    let id = otw_store::histdata::upsert_dataset(pool, "binance", "crypto", ticker, "1d").await.unwrap();
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let step = 86_400;
    let end = time::OffsetDateTime::now_utc().unix_timestamp() / step * step - 2 * step;
    let mut close = 100.0;
    let mut bars = Vec::with_capacity(n);
    for i in 0..n {
        let z = (next() + next() + next() - 1.5) * 2.0;
        let open = close * (1.0 + 0.002 * (next() - 0.5));
        close = open * (0.02 * z + 0.0005).exp();
        bars.push(otw_store::histdata::Bar {
            ts: time::OffsetDateTime::from_unix_timestamp(end - (n - 1 - i) as i64 * step).unwrap(),
            open,
            high: open.max(close) * 1.004,
            low: open.min(close) * 0.996,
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

/// An agent run row of a study, for calls made as that run.
async fn agent_run(pool: &PgPool, study: Uuid) -> Uuid {
    let persona = otw_store::agent::default_agent(pool).await.unwrap().id;
    let conv = otw_store::agent::create_lab_conversation(pool, persona, None, "t").await.unwrap();
    otw_store::lab_agent::create_agent_run(
        pool,
        &otw_store::lab_agent::NewAgentRun {
            study_id: study,
            actor: "agent",
            role: "main",
            goal: "g",
            conversation_id: conv.id,
            settings: &json!({}),
            parent_run_id: None,
            root_run_id: None,
        },
    )
    .await
    .unwrap()
}

/// The page types `condition.pct: 2`, the agent `condition: {kind, pct: "2"}`: the same body
/// reaches the event study (a 2 % move), the stored params keep what was typed, the run reads
/// "2 %", and the result carries its key figures and a verdict.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_percent_is_one_unit_for_the_page_and_the_agent(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 500, 1).await;
    let study = c.study("Units").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let ui = c
        .ok("POST", &path, Some(json!({ "action_id": "events", "dataset_ids": [a], "params": { "condition.kind": "big_down", "condition.pct": 2, "key_horizon": 5 } })))
        .await;
    let run = agent_run(&pool, study.parse().unwrap()).await;
    let body = json!({ "action_id": "events", "dataset_ids": [a], "params": { "condition": { "kind": "big_down", "pct": "2" }, "key_horizon": "5" } });
    let (status, text) = call_as(&c.state, "POST", &path, Some(body), LabCaller { actor: "agent", run_id: run }).await.unwrap();
    assert!(status.is_success(), "{text}");
    let agent: Value = serde_json::from_str(&text).unwrap();
    for r in [&ui, &agent] {
        assert_eq!(r["status"], "done", "{r}");
        // Stored as typed: the number, or the text the agent sent.
        assert!(r["params"]["condition.pct"] == json!(2) || r["params"]["condition.pct"] == json!("2"), "{}", r["params"]);
        let pct = r["display"]["params"].as_array().unwrap().iter().find(|p| p["key"] == "condition.pct").unwrap();
        assert_eq!(pct["value_label"], "2 %");
        assert_eq!(pct["unit"], "percent");
        let kind = r["display"]["params"].as_array().unwrap().iter().find(|p| p["key"] == "condition.kind").unwrap();
        assert_eq!(kind["value_label"], "Big down close");
        assert_eq!(r["display"]["datasets"][0]["label"], "AAAUSDT 1d (binance)");
        assert_eq!(r["result"]["key"]["horizon"], 5);
        assert!(["above", "below", "no_edge", "too_few"].contains(&r["result"]["verdict"]["code"].as_str().unwrap()));
        assert_eq!(r["result"]["intraday"], false);
    }
    // The same 2 % move: the same events.
    assert_eq!(ui["result"]["result"]["events"], agent["result"]["result"]["events"]);
    let raw = &ui["result"]["result"]["events_raw"];
    // Against what a 2 % threshold means on these bars, counted here.
    let bars = otw_store::histdata::read_bars(&pool, a, None, None, 100_000).await.unwrap();
    let expect = bars.windows(2).filter(|w| w[1].close / w[0].close - 1.0 <= -0.02).count();
    assert_eq!(raw.as_u64(), Some(expect as u64));
}

/// A refusal before the run: a strategy whose settings lack a field, a measure that is not a
/// clock, a name that resolves to nothing. Nothing is recorded.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_run_that_cannot_start_is_refused_naming_the_field(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 300, 1).await;
    let b = walk(&pool, "BBBUSDT", 300, 2).await;
    let study = c.study("Refusals").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let s = otw_store::backtest::create_strategy(&pool, "Broken", "", &[], &json!({ "sizing": { "kind": "fixed" } })).await.unwrap();
    let (status, v) = c.call("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": { "strategy_id": s, "settings": {} } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains("Broken cannot run"), "{v}");
    // By name, the same strategy.
    let (status, v) = c.call("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": { "strategy": "Broken" } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert!(v["error"].as_str().unwrap().contains("mode"), "{v}");
    let (status, v) = c.call("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": { "strategy": "Nope" } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains("no strategy named \"Nope\""), "{v}");
    assert!(v["error"].as_str().unwrap().contains("\"Broken\""), "the candidates are named: {v}");
    let (status, v) = c.call("POST", &path, Some(json!({ "action_id": "pairs", "dataset_ids": [a, b], "params": { "measure": "weekly" } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().starts_with("measure must be auto, stored, or a timeframe"), "{v}");
    let runs = c.ok("GET", &path, None).await;
    assert_eq!(runs.as_array().unwrap().len(), 0, "nothing recorded");
}

/// The rule "enter after a big down close, hold 5 bars" runs in the Lab, against buy and hold,
/// with a verdict; every asset failing is an error naming the first cause.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_condition_rule_is_backtested_in_the_lab(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 500, 1).await;
    let b = walk(&pool, "BBBUSDT", 500, 2).await;
    let study = c.study("Rule").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let rule = json!({ "source": "condition_hold", "direction": "long", "condition": "big_down", "pct": 2, "hold": 5, "stop_pct": 5 });
    let r = c.ok("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a, b], "params": { "strategy": rule } }))).await;
    assert_eq!(r["status"], "done", "{r}");
    let res = &r["result"];
    assert_eq!(res["engine"], "lab");
    assert!(res["execution"]["entry"].as_str().unwrap().contains("next") || res["execution"]["entry"].as_str().unwrap().contains("after"));
    assert_eq!(res["execution"]["costs"]["source"], "the Backtest module's defaults");
    assert_eq!(res["summary"]["failed"], 0);
    assert!(res["rows"][0]["buy_hold"].is_number());
    assert!(res["rows"][0]["trades"].as_u64().unwrap() > 0);
    assert!(["beats_hold", "trails_hold", "mixed", "too_few"].contains(&res["verdict"]["code"].as_str().unwrap()));
    let strategy = r["display"]["params"].as_array().unwrap().iter().find(|p| p["key"] == "strategy").unwrap();
    let label = strategy["value_label"].as_str().unwrap();
    assert!(label.starts_with("Enter on a condition, hold N bars (") && label.contains("Move (%): 2 %") && label.contains("Stop (%): 5 %"), "{label}");
    // A hold longer than the history: every asset fails, the run says why.
    let long = json!({ "source": "condition_hold", "condition": "big_down", "hold": 500 });
    let short = walk(&pool, "CCCUSDT", 40, 3).await;
    let r = c.ok("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [short], "params": { "strategy": long } }))).await;
    assert_eq!(r["status"], "error");
    assert!(r["error"].as_str().unwrap().contains("too few for a 500 bar hold"), "{r}");
}

/// A batch over a universe attaches it; the comparison has every figure with the key ones by
/// default and per-horizon columns; the table is saved once, rounded and typed; the CSV export
/// holds the same values; the batch answers its table.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_batch_over_a_universe_saves_its_table_once_and_exports_csv(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 400, 1).await;
    let b = walk(&pool, "BBBUSDT", 400, 2).await;
    let study = c.study("Batch").await;
    let u = c.ok("POST", "/api/lab/universes", Some(json!({ "name": "Pair", "dataset_ids": [a, b] }))).await;
    let v = c
        .ok("POST", &format!("/api/lab/studies/{study}/runs/batch"), Some(json!({ "action_id": "events", "universe_id": u["id"], "params": { "condition.kind": "big_down" } })))
        .await;
    let s = c.ok("GET", &format!("/api/lab/studies/{study}"), None).await;
    assert_eq!(s["universe_ids"], json!([u["id"]]), "the universe is attached");
    let cmp = &v["comparison"];
    assert_eq!(cmp["rows"].as_array().unwrap().len(), 2);
    let cols = cmp["columns"].as_array().unwrap();
    assert!(cols.iter().any(|c| c["key"] == "events_raw" && c["default"] == false));
    assert!(cols.iter().any(|c| c["key"] == "mean" && c["default"] == true && c["label"] == "Mean forward return, 20 bars"));
    assert!(cols.iter().any(|c| c["key"] == "h5_mean"));
    let group = v["group_id"].as_str().unwrap();
    assert!(v["table_id"].is_null());
    let t = c.ok("POST", &format!("/api/lab/run-groups/{group}/table"), Some(json!({ "title": "Down days" }))).await;
    let table: Uuid = t["table_id"].as_str().unwrap().parse().unwrap();
    let (status, _) = c.call("POST", &format!("/api/lab/run-groups/{group}/table"), Some(json!({ "title": "Again" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let g = c.ok("GET", &format!("/api/lab/run-groups/{group}"), None).await;
    assert_eq!(g["table_id"], json!(table));
    let data = otw_store::databases::load(&pool, table).await.unwrap();
    let names: Vec<&str> = data.columns.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"Mean forward return, 20 bars (%)"), "{names:?}");
    // Rounded: no long fraction is stored.
    for row in &data.rows {
        for v in row.cells.as_object().unwrap().values() {
            if let Some(x) = v.as_f64() {
                let s = x.to_string();
                let decimals = s.split('.').nth(1).map(str::len).unwrap_or(0);
                assert!(decimals <= 12 && (x.abs() < 1.0 || decimals <= 2), "{s}");
            }
        }
    }
    let (status, headers, csv) = c.raw(&format!("/api/lab/run-groups/{group}/export?format=csv")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers[axum::http::header::CONTENT_DISPOSITION].to_str().unwrap().starts_with("attachment"));
    assert!(csv.starts_with("Asset,Events,"), "{csv}");
    assert_eq!(csv.lines().count(), 3);
    // A universe made from a Similar result's rows, attached.
    let u2 = c.ok("POST", &format!("/api/lab/studies/{study}/universes/from-datasets"), Some(json!({ "name": "Alike", "dataset_ids": [b] }))).await;
    let s = c.ok("GET", &format!("/api/lab/studies/{study}"), None).await;
    assert_eq!(s["universe_ids"], json!([u["id"], u2["id"]]));
}

/// A company that is not stored fails with the one call that adds it.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_company_not_stored_names_its_fix(pool: PgPool) {
    let c = Client::new(&pool).await;
    let study = c.study("Fundamentals").await;
    let r = c
        .ok("POST", &format!("/api/lab/studies/{study}/runs"), Some(json!({ "action_id": "fundamentals_company", "params": { "ticker": "zzzz" } })))
        .await;
    assert_eq!(r["status"], "error");
    assert_eq!(r["fix"]["kind"], "fundamentals_add");
    assert_eq!(r["fix"]["ticker"], "ZZZZ");
    let again = c.ok("GET", &format!("/api/lab/runs/{}", r["id"].as_str().unwrap()), None).await;
    assert_eq!(again["fix"], r["fix"]);
}

/// The graph's lanes: datasets are inputs, a hand run a run, a run an agent started a sub-run,
/// a table an output.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn graph_nodes_carry_their_lane(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 200, 1).await;
    let study = c.study("Graph").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let hand = c.ok("POST", &path, Some(json!({ "action_id": "single", "dataset_ids": [a] }))).await;
    let agent = agent_run(&pool, study.parse().unwrap()).await;
    let body = json!({ "action_id": "single", "dataset_ids": [a] });
    let (_, text) = call_as(&c.state, "POST", &path, Some(body), LabCaller { actor: "agent", run_id: agent }).await.unwrap();
    let by_agent: Value = serde_json::from_str(&text).unwrap();
    c.ok("POST", &format!("/api/lab/studies/{study}/tables"), Some(json!({ "title": "T" }))).await;
    let g = c.ok("GET", &format!("/api/lab/studies/{study}/graph"), None).await;
    let lane = |id: String| g["nodes"].as_array().unwrap().iter().find(|n| n["id"] == id).unwrap_or_else(|| panic!("{id} in {g}"))["lane"].clone();
    assert_eq!(lane(format!("study:{study}")), "study");
    assert_eq!(lane(format!("dataset:{a}")), "input");
    assert_eq!(lane(format!("action_run:{}", hand["id"].as_str().unwrap())), "run");
    assert_eq!(lane(format!("agent_run:{agent}")), "run");
    assert_eq!(lane(format!("action_run:{}", by_agent["id"].as_str().unwrap())), "subrun");
    assert!(g["nodes"].as_array().unwrap().iter().any(|n| n["type"] == "table" && n["lane"] == "output"));
    assert_eq!(g["nodes"].as_array().unwrap().iter().filter(|n| n["type"] == "dataset").count(), 1, "one node per dataset");
}

/// Migration 0225 turns the fractions stored before this round into the percents the
/// catalog now reads: exactly the parameters whose unit changed (checked against the
/// catalog), dotted or nested, numbers only, other actions untouched.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn old_fraction_params_become_percents(pool: PgPool) {
    use crate::lab::actions::{Kind, Unit, ACTIONS};
    let sql = include_str!("../../../otw-store/migrations/0225_lab_round9.sql");
    // The migration names every top-level parameter typed as a percent and sent as a fraction.
    for a in ACTIONS {
        for p in a.params.iter().filter(|p| p.unit == Some(Unit::PercentAsFraction) && !matches!(p.kind, Kind::Form(_))) {
            assert!(sql.contains(&format!("{}: ", a.id)) || sql.contains(&format!("{}, ", a.id)), "{} not in the migration", a.id);
            assert!(sql.contains(&format!("'{{{}}}'", p.key)), "{}.{} not converted by the migration", a.id, p.key);
        }
    }
    let c = Client::new(&pool).await;
    let study: Uuid = c.study("Old runs").await.parse().unwrap();
    let insert = |action: &'static str, params: Value| {
        let pool = pool.clone();
        async move { otw_store::lab::start_run(&pool, study, action, "user", &[], &params, None).await.unwrap() }
    };
    let single = insert("single", json!({ "confidence": 0.95, "from": "2024-01-01" })).await;
    let events = insert("events", json!({ "condition.kind": "big_down", "condition.pct": 0.02 })).await;
    let nested = insert("events", json!({ "condition": { "kind": "gap_up", "pct": 0.015 } })).await;
    let ruin = insert("ruin", json!({ "win_rate": 0.45, "payoff": 2.0, "risk": 0.01, "ruin": 0.5 })).await;
    let text = insert("stats", json!({ "risk_free": "0.03" })).await;
    let other = insert("pairs", json!({ "window": 60 })).await;
    let agent = insert("agent", json!({ "confidence": 0.95 })).await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql)).execute(&pool).await.unwrap();
    let params = |id: Uuid| {
        let pool = pool.clone();
        async move { otw_store::lab::get_run(&pool, id).await.unwrap().unwrap().params }
    };
    let close = |v: &Value, x: f64| (v.as_f64().unwrap() - x).abs() < 1e-9;
    let p = params(single).await;
    assert!(close(&p["confidence"], 95.0), "{p}");
    assert_eq!(p["from"], "2024-01-01");
    assert!(close(&params(events).await["condition.pct"], 2.0));
    assert!(close(&params(nested).await["condition"]["pct"], 1.5));
    let p = params(ruin).await;
    assert!(close(&p["win_rate"], 45.0) && close(&p["risk"], 1.0) && close(&p["ruin"], 50.0), "{p}");
    assert!(close(&p["payoff"], 2.0), "a ratio stays");
    assert_eq!(params(text).await["risk_free"], "0.03", "only numbers are converted");
    assert_eq!(params(other).await["window"], 60);
    assert!(close(&params(agent).await["confidence"], 0.95), "agent runs are untouched");
    // A converted run reads as it ran: 2 %.
    let run = c.ok("GET", &format!("/api/lab/runs/{events}"), None).await;
    let pct = run["display"]["params"].as_array().unwrap().iter().find(|p| p["key"] == "condition.pct").unwrap();
    assert_eq!(pct["value_label"], "2 %");
}

// ── Round 10: fixes found by the end to end test ────────────────────────────────────────

/// A US stock: weekday daily bars stamped at New York's midnight in winter (05:00Z), ending a
/// week ago, with an adjusted close that grows faster than the raw one (dividends paid along
/// the way, back-adjusted).
async fn stock(pool: &PgPool, ticker: &str, n: usize, seed: u64) -> Uuid {
    let id = otw_store::histdata::upsert_dataset(pool, "yahoo", "stock", ticker, "1d").await.unwrap();
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let day = 86_400;
    let mut t = (time::OffsetDateTime::now_utc().unix_timestamp() / day - 7) * day + 5 * 3600;
    let mut stamps = Vec::new();
    while stamps.len() < n {
        let d = time::OffsetDateTime::from_unix_timestamp(t).unwrap();
        if d.weekday().number_days_from_monday() < 5 {
            stamps.push(d);
        }
        t -= day;
    }
    stamps.reverse();
    let mut close = 100.0;
    let bars: Vec<otw_store::histdata::Bar> = stamps
        .into_iter()
        .enumerate()
        .map(|(i, ts)| {
            let z = (next() + next() + next() - 1.5) * 2.0;
            let open = close * (1.0 + 0.002 * (next() - 0.5));
            close = open * (0.02 * z + 0.0003).exp();
            // From 0.8 on the first bar to 1 on the last: the adjusted series gains 25 % more.
            let factor = 0.8 + 0.2 * i as f64 / (n - 1) as f64;
            otw_store::histdata::Bar {
                ts,
                open,
                high: open.max(close) * 1.004,
                low: open.min(close) * 0.996,
                close,
                volume: 1000.0 + 500.0 * next(),
                adj_open: None,
                adj_high: None,
                adj_low: None,
                adj_close: Some(close * factor),
            }
        })
        .collect();
    otw_store::histdata::write_bars(pool, id, &bars).await.unwrap();
    id
}

/// The condition rule and a saved strategy read the same prices: a stock's buy and hold is the
/// same in both engines, on the adjusted closes, and the rule says which prices it traded.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_rule_and_the_engine_hold_the_same_adjusted_prices(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = stock(&pool, "VTX", 400, 7).await;
    let study = c.study("Same prices").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let rule = json!({ "source": "condition_hold", "direction": "long", "condition": "big_down", "pct": 1, "hold": 5 });
    let r = c.ok("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": { "strategy": rule } }))).await;
    assert_eq!(r["status"], "done", "{r}");
    let lab = &r["result"];
    assert!(lab["execution"]["prices"].as_str().unwrap().contains("adjusted"), "{lab}");
    assert_eq!(lab["rows"][0]["adjusted"], true);
    let bars = otw_store::histdata::read_bars_adj(&pool, a, None, None, 10_000).await.unwrap();
    let (first, last) = (bars[0].adj_close.unwrap(), bars.last().unwrap().adj_close.unwrap());
    let lab_hold = lab["rows"][0]["buy_hold"].as_f64().unwrap();
    assert!((lab_hold - (last / first - 1.0)).abs() < 1e-9, "{lab_hold} against {}", last / first - 1.0);
    let raw = bars.last().unwrap().close / bars[0].close - 1.0;
    assert!((lab_hold - raw).abs() > 0.05, "the raw closes would give {raw}");
    let settings = crate::backtest::specs::example_settings();
    let r = c.ok("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": { "settings": settings } }))).await;
    assert_eq!(r["status"], "done", "{r}");
    let engine_hold = r["result"]["rows"][0]["buy_hold"].as_f64().unwrap();
    assert!((engine_hold - lab_hold).abs() < 1e-6, "engine {engine_hold}, lab {lab_hold}");
}

/// The engine settings variant left empty is refused naming the empty settings, by the form and
/// by the older spelling.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn empty_engine_settings_are_named(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 300, 1).await;
    let study = c.study("Empty settings").await;
    let path = format!("/api/lab/studies/{study}/runs");
    for params in [json!({ "strategy": { "source": "settings", "settings": {} } }), json!({ "settings": {} })] {
        let (status, v) = c.call("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": params }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
        let e = v["error"].as_str().unwrap();
        assert!(e.contains("engine settings are empty") && !e.contains("strategy is required"), "{params}: {e}");
    }
    // Nothing at all still asks for a strategy.
    let (_, v) = c.call("POST", &path, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": {} }))).await;
    assert!(v["error"].as_str().unwrap().contains("strategy is required"), "{v}");
}

/// A Monday-only time signal holds on every Monday bar, whether the daily bars are stamped at
/// the exchange's midnight (05:00Z) or at 00:00Z; what the scan creates in the Scanner is
/// listed temporary, its items included.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_weekday_signal_holds_on_that_day_and_its_scanner_objects_are_temporary(pool: PgPool) {
    let c = Client::new(&pool).await;
    let aapl = stock(&pool, "AAPLX", 300, 3).await;
    let sol = walk(&pool, "SOLXUSDT", 300, 4).await;
    let study = c.study("Mondays").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let mondays = |id: Uuid| {
        let pool = pool.clone();
        async move {
            otw_store::histdata::read_bars(&pool, id, None, None, 10_000)
                .await
                .unwrap()
                .iter()
                .filter(|b| b.ts.weekday() == time::Weekday::Monday)
                .count() as u64
        }
    };
    let signal = json!({ "source": "time", "weekdays": [1] });
    let r = c.ok("POST", &path, Some(json!({ "action_id": "signal_scan", "dataset_ids": [aapl, sol], "params": { "signal": signal } }))).await;
    assert_eq!(r["status"], "done", "{r}");
    for (id, n) in [(aapl, mondays(aapl).await), (sol, mondays(sol).await)] {
        let row = r["result"]["rows"].as_array().unwrap().iter().find(|x| x["dataset_id"] == json!(id)).unwrap();
        assert!(n > 40, "{n}");
        assert_eq!(row["hits"].as_u64(), Some(n), "{row}");
    }
    assert_eq!(r["result"]["intraday"], false);

    let r = c
        .ok("POST", &path, Some(json!({ "action_id": "signal_scan", "dataset_ids": [sol], "params": { "signal": signal, "save_as_scanner": true } })))
        .await;
    let objects = r["result"]["scanner"]["objects"].as_array().unwrap();
    assert!(r["result"]["scanner"]["error"].is_null(), "{r}");
    for kind in ["signal", "item", "hive", "alert"] {
        let o = objects.iter().find(|o| o["kind"] == kind).unwrap_or_else(|| panic!("no {kind} in {objects:?}"));
        assert_eq!(o["temporary"], true, "{o}");
    }
}

/// The weekly notice of a similarity ranking shows only when every correlation was measured
/// weekly; each row names its own clock.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_weekly_notice_shows_only_when_every_row_is_weekly(pool: PgPool) {
    let c = Client::new(&pool).await;
    let target = walk(&pool, "TGTUSDT", 400, 1).await;
    let twin = walk(&pool, "TWNUSDT", 400, 2).await;
    let s1 = stock(&pool, "STKA", 300, 3).await;
    let s2 = stock(&pool, "STKB", 300, 4).await;
    let study = c.study("Alike").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let run = |ids: Vec<Uuid>| {
        let c = &c;
        let path = path.clone();
        async move {
            let u = c.ok("POST", "/api/lab/universes", Some(json!({ "name": format!("U{}", ids.len()), "dataset_ids": ids }))).await;
            let r = c
                .ok("POST", &path, Some(json!({ "action_id": "similar", "dataset_ids": [target], "params": { "scope": "universe", "universe_id": u["id"], "method": "correlation" } })))
                .await;
            assert_eq!(r["status"], "done", "{r}");
            r["result"].clone()
        }
    };
    let clock = |res: &Value, id: Uuid| res["rows"].as_array().unwrap().iter().find(|x| x["dataset_id"] == json!(id)).unwrap()["measured_on"].clone();
    // One calendar: no notice, every row on the daily clock.
    let res = run(vec![twin]).await;
    assert!(res["measured_on"].is_null() && res["measured_note"].is_null(), "{res}");
    assert_eq!(clock(&res, twin), "1d");
    // Mixed: the stock row weekly, the crypto one daily, no notice.
    let res = run(vec![twin, s1]).await;
    assert!(res["measured_on"].is_null(), "{res}");
    assert_eq!((clock(&res, twin), clock(&res, s1)), (json!("1d"), json!("1w")));
    // Every row weekly: the notice.
    let res = run(vec![s1, s2]).await;
    assert_eq!(res["measured_on"], "1w", "{res}");
    assert!(res["measured_note"].as_str().unwrap().contains("1w"));
    let tile = crate::lab::view::SIMILAR.metrics.iter().find(|m| m.name == "measured_on").unwrap();
    assert!(tile.hide_empty, "the tile shows only with the notice");
}

/// An unknown ticker's row note is a plain sentence; the button keeps its machine field.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn an_unknown_ticker_reads_a_sentence_and_keeps_its_fix(pool: PgPool) {
    let c = Client::new(&pool).await;
    let study = c.study("Compare").await;
    let path = format!("/api/lab/studies/{study}/runs");
    let r = c.ok("POST", &path, Some(json!({ "action_id": "fundamentals_compare", "params": { "tickers": ["zzzz"] } }))).await;
    assert_eq!(r["status"], "error");
    let e = r["error"].as_str().unwrap();
    assert!(!e.contains("/api/") && !e.contains("POST"), "{e}");
    assert_eq!(r["fix"]["kind"], "fundamentals_add");
    let r = c.ok("POST", &path, Some(json!({ "action_id": "fundamentals_company", "params": { "ticker": "zzzz" } }))).await;
    let e = r["error"].as_str().unwrap();
    assert!(!e.contains("/api/") && !e.contains("POST") && e.contains("ZZZZ"), "{e}");
    assert_eq!(r["fix"]["path"], "/api/fundamentals/companies");
}

/// A run with no date set anywhere reads the universe's window, not all that is stored.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_run_without_dates_takes_the_universe_window(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 400, 1).await;
    let (first,): (time::OffsetDateTime,) = sqlx::query_as("SELECT MIN(ts) FROM histdata_bars WHERE dataset_id = $1").bind(a).fetch_one(&pool).await.unwrap();
    let from = (first + time::Duration::days(100)).date().to_string();
    let study = c.study("Window").await;
    let u = c.ok("POST", "/api/lab/universes", Some(json!({ "name": "Late", "dataset_ids": [a], "date_from": from }))).await;
    c.ok("PATCH", &format!("/api/lab/studies/{study}"), Some(json!({ "universe_ids": [u["id"]] }))).await;
    let r = c.ok("POST", &format!("/api/lab/studies/{study}/runs"), Some(json!({ "action_id": "single", "dataset_ids": [a] }))).await;
    assert_eq!(r["status"], "done", "{r}");
    assert_eq!(r["result"]["scope"]["from"], format!("{from}T00:00:00Z"));
}
