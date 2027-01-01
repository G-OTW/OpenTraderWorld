//! Goals fed by the Trading Journal: a KPI's figure is the journal page's own, it follows
//! every change to the trades, and nothing computed is ever stored.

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

    async fn book(&self, name: &str, capital: f64) -> String {
        let v = self.ok("POST", "/api/journal/categories", Some(json!({ "name": name }))).await;
        let id = v["category"]["id"].as_str().unwrap().to_string();
        let body = json!({ "kind": "initial", "amount": capital, "currency": "USD", "occurred_at": "2026-01-01T00:00:00Z" });
        self.ok("POST", &format!("/api/journal/categories/{id}/capital"), Some(body)).await;
        id
    }

    /// A closed long of one share bought at 100: it makes `pnl`.
    async fn trade(&self, book: &str, strategy: Option<&str>, exit_at: &str, pnl: f64) -> String {
        let body = json!({
            "category_id": book, "strategy_id": strategy, "ticker": "ACME", "currency": "USD",
            "entry_at": "2026-01-02T10:00:00Z", "exit_at": exit_at,
            "entry_price": 100.0, "exit_price": 100.0 + pnl, "quantity": 1.0, "fees": 0.0,
        });
        let v = self.ok("POST", "/api/journal/trades", Some(body)).await;
        v["trade"]["id"].as_str().unwrap().to_string()
    }

    async fn goal(&self, deadline: Option<&str>, kpis: Value) -> Value {
        let body = json!({ "name": "G", "deadline": deadline, "kpis": kpis });
        self.ok("POST", "/api/goals", Some(body)).await["goal"].clone()
    }

    /// The first KPI of a goal, read back.
    async fn kpi(&self, goal: &Value) -> Value {
        let path = format!("/api/goals/{}", goal["id"].as_str().unwrap());
        self.ok("GET", &path, None).await["goal"]["kpis"][0].clone()
    }
}

fn kpi(metric: &str, op: &str, target: f64, book: Option<&str>, strategy: Option<&str>) -> Value {
    json!({ "name": metric, "target": target, "points": 1, "source": {
        "kind": "journal", "metric": metric, "op": op, "currency": "USD",
        "category_id": book, "strategy_id": strategy } })
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn every_metric_reads_what_the_journal_page_shows(pool: PgPool) {
    let c = Client::new(&pool).await;
    let book = c.book("Swing", 1000.0).await;
    let other = c.book("Other", 5000.0).await;
    for (day, pnl) in [("05", 60.0), ("06", -30.0), ("07", 45.0), ("08", -10.0)] {
        c.trade(&book, None, &format!("2026-01-{day}T15:00:00Z"), pnl).await;
    }
    c.trade(&other, None, "2026-01-09T15:00:00Z", 80.0).await;

    for scope in [Some(book.as_str()), None] {
        let query = scope.map(|b| format!("?category_id={b}")).unwrap_or_default();
        let bd = c.ok("GET", &format!("/api/journal/breakdown{query}"), None).await["breakdown"].clone();
        let page = |metric: &str| -> Option<f64> {
            let n = |k: &str| bd[k].as_f64();
            match metric {
                "win_rate" => n("win_rate").map(|r| r * 100.0),
                "adjusted_equity" => Some(n("current_equity")? + n("account_costs")?),
                "all_in_costs" => Some(n("total_fees")? - n("account_costs")?),
                m => n(m),
            }
        };
        let kpis: Vec<Value> =
            crate::goals_journal::METRICS.iter().map(|m| kpi(m, "gte", 1.0, scope, None)).collect();
        let goal = c.goal(None, json!(kpis)).await;
        for k in goal["kpis"].as_array().unwrap() {
            let metric = k["source"]["metric"].as_str().unwrap();
            assert_eq!(k["live"]["state"], "ok", "{metric}");
            assert_eq!(k["live"]["value"].as_f64(), page(metric), "{metric}");
        }
    }
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_goal_moves_with_the_trades_and_stores_nothing(pool: PgPool) {
    let c = Client::new(&pool).await;
    let book = c.book("Swing", 1000.0).await;
    let goal = c.goal(None, json!([kpi("realized_pnl", "gte", 100.0, Some(&book), None)])).await;
    assert_eq!(c.kpi(&goal).await["live"]["progress"], 0.0);

    let first = c.trade(&book, None, "2026-01-05T15:00:00Z", 50.0).await;
    let k = c.kpi(&goal).await;
    assert_eq!((k["current"].as_f64(), &k["reached"], k["live"]["progress"].as_f64()), (Some(50.0), &json!(false), Some(0.5)));
    assert_eq!(k["live"]["category"], "Swing");

    c.trade(&book, None, "2026-01-06T15:00:00Z", 60.0).await;
    let k = c.kpi(&goal).await;
    assert_eq!((k["current"].as_f64(), &k["reached"]), (Some(110.0), &json!(true)));

    c.ok("DELETE", &format!("/api/journal/trades/{first}"), None).await;
    let k = c.kpi(&goal).await;
    assert_eq!((k["current"].as_f64(), &k["reached"]), (Some(60.0), &json!(false)));

    // A client that writes back what it read stores no figure.
    let path = format!("/api/goals/{}", goal["id"].as_str().unwrap());
    let read = c.ok("GET", &path, None).await["goal"].clone();
    c.ok("PATCH", &path, Some(read)).await;
    let stored: Value = sqlx::query_scalar("SELECT kpis FROM goals").fetch_one(&pool).await.unwrap();
    assert!(stored[0].get("live").is_none(), "{stored}");
    assert_eq!((&stored[0]["current"], &stored[0]["reached"]), (&json!(0), &json!(false)));
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_deadline_counts_its_whole_day_in_the_app_timezone(pool: PgPool) {
    let c = Client::new(&pool).await;
    otw_store::settings::set(&pool, "default_timezone", "America/New_York").await.unwrap();
    let book = c.book("Swing", 1000.0).await;
    // 31 January 23:30 and 1 February 00:30, New York.
    c.trade(&book, None, "2026-02-01T04:30:00Z", 10.0).await;
    c.trade(&book, None, "2026-02-01T05:30:00Z", 7.0).await;
    let kpis = json!([kpi("realized_pnl", "gte", 100.0, Some(&book), None)]);
    let before = c.goal(Some("2026-01-31"), kpis.clone()).await;
    let no_limit = c.goal(None, kpis).await;
    assert_eq!(c.kpi(&before).await["current"], 10.0);
    assert_eq!(c.kpi(&no_limit).await["current"], 17.0);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_scope_is_one_journal_and_one_strategy(pool: PgPool) {
    let c = Client::new(&pool).await;
    let (a, b) = (c.book("A", 1000.0).await, c.book("B", 1000.0).await);
    let v = c.ok("POST", "/api/journal/strategies", Some(json!({ "name": "Breakout" }))).await;
    let strat = v["strategy"]["id"].as_str().unwrap().to_string();
    c.trade(&a, Some(&strat), "2026-01-05T15:00:00Z", 10.0).await;
    c.trade(&a, None, "2026-01-05T15:00:00Z", 20.0).await;
    c.trade(&b, Some(&strat), "2026-01-05T15:00:00Z", 40.0).await;
    let goal = c
        .goal(None, json!([
            kpi("realized_pnl", "gte", 100.0, None, None),
            kpi("realized_pnl", "gte", 100.0, Some(&a), None),
            kpi("realized_pnl", "gte", 100.0, None, Some(&strat)),
            kpi("realized_pnl", "gte", 100.0, Some(&a), Some(&strat)),
            kpi("adjusted_pnl", "gte", 100.0, None, Some(&strat)),
        ]))
        .await;
    let got: Vec<_> = goal["kpis"].as_array().unwrap().iter().map(|k| k["current"].as_f64()).collect();
    assert_eq!(got, [Some(70.0), Some(30.0), Some(50.0), Some(10.0), None]);
    assert_eq!(goal["kpis"][4]["live"]["state"], "no_data", "account costs belong to no strategy");

    // A deleted journal is said, never widened to every trade.
    c.ok("DELETE", &format!("/api/journal/categories/{a}"), None).await;
    let path = format!("/api/goals/{}", goal["id"].as_str().unwrap());
    let read = c.ok("GET", &path, None).await["goal"]["kpis"].clone();
    assert_eq!(read[1]["live"]["state"], "unavailable");
    assert_eq!((&read[1]["current"], &read[1]["reached"]), (&Value::Null, &json!(false)));
    assert_eq!(read[2]["live"]["state"], "ok");
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn an_empty_journal_has_no_data_and_manual_goals_are_unchanged(pool: PgPool) {
    let c = Client::new(&pool).await;
    let book = c.book("Empty", 1000.0).await;
    let goal = c
        .goal(None, json!([
            kpi("max_drawdown", "lte", 10.0, Some(&book), None),
            { "name": "Books", "target": 5, "current": 2, "reached": true, "points": 3 },
        ]))
        .await;
    assert_eq!(goal["kpis"][0]["live"]["state"], "no_data");
    assert_eq!(goal["kpis"][0]["reached"], false, "a drawdown limit is not kept by not trading");
    assert_eq!(goal["kpis"][1], json!({ "name": "Books", "target": 5, "current": 2, "reached": true, "points": 3 }));

    let bad = json!({ "name": "G", "kpis": [kpi("luck", "gte", 1.0, None, None)] });
    let (status, v) = c.call("POST", "/api/goals", Some(bad)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
}
