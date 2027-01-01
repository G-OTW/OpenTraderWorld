//! An id that names nothing is a 404, on reads and on deletes, and an existing but empty
//! parent still answers 200: the two must not look alike to an API or MCP client.

use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::{app, request, send, signed_in, state_over};

/// Lists hanging off a parent, and the key that is empty when the parent has nothing yet.
const READS: [(&str, &str); 18] = [
    ("/api/automator/workflows/{id}/versions", "versions"),
    ("/api/backtest/strategies/{id}/versions", "versions"),
    ("/api/databases/{id}", "rows"),
    ("/api/documents/{id}/versions", "versions"),
    ("/api/feed-dashboards/{id}/sources", "feeds"),
    ("/api/feeds/{id}/secrets", "secrets"),
    ("/api/fundamentals/series/{id}/observations", "observations"),
    ("/api/journal/categories/{id}/capital", "events"),
    ("/api/portfolios/{id}/goal", "goal"),
    ("/api/portfolios/{id}/import/batches", "batches"),
    ("/api/portfolios/{id}/plans", "plans"),
    ("/api/portfolios/{id}/targets", "targets"),
    ("/api/prompts/{id}/versions", "versions"),
    ("/api/robots/{id}/trades", "trades"),
    ("/api/time/projects/{id}/entries", "entries"),
    ("/api/wealth/assets/{id}/attachments", "attachments"),
    ("/api/wealth/assets/{id}/revisions", "revisions"),
    ("/api/webhooks/{id}/events", "events"),
];

/// Deletes that remove the row itself, children before their parent: gone means 404 next time.
const DELETES: [&str; 10] = [
    "/api/mindset/prompts/{id}",
    "/api/mindset/templates/{id}",
    "/api/mindset/categories/{id}",
    "/api/trader/tasks/{id}",
    "/api/trader/routines/{id}",
    "/api/trader/categories/{id}",
    "/api/mportfolios/snapshots/by-slug/{id}",
    "/api/portfolios/operations/{id}",
    "/api/portfolios/assets/{id}",
    "/api/portfolios/{id}",
];

/// Deletes that empty something under a parent: repeating them on a live parent is fine.
const CLEARS: [&str; 4] = [
    "/api/backtest/strategies/{id}/versions",
    "/api/documents/{id}/versions",
    "/api/portfolios/{id}/goal",
    "/api/histdata/jobs/batch/{id}",
];

/// One bare row per parent table, all under the same id.
async fn seed(pool: &PgPool, id: Uuid) {
    for sql in [
        "INSERT INTO automator_workflows (id, name) VALUES ($1, 'w')",
        "INSERT INTO backtest_strategies (id, name, settings) VALUES ($1, 's', '{}')",
        "INSERT INTO documents (id, kind) VALUES ($1, 'database')",
        "INSERT INTO feed_dashboards (id) VALUES ($1)",
        "INSERT INTO feeds (id, kind) VALUES ($1, 'rss')",
        "INSERT INTO fund_series (id, provider, code, title) VALUES ($1, 'fred', 'X', 'x')",
        "INSERT INTO histdata_jobs (id, batch_id, provider, asset_type, ticker, timeframe, range_from, range_to, status) \
         VALUES ($1, $1, 'yahoo', 'stock', 'X', '1d', now(), now(), 'done')",
        "INSERT INTO journal_categories (id) VALUES ($1)",
        "INSERT INTO manager_snapshots (id, source_slug, name) VALUES ($1, $1::text, 'm')",
        "INSERT INTO mindset_categories (id, name) VALUES ($1, 'c')",
        "INSERT INTO mindset_templates (id, name) VALUES ($1, 't')",
        "INSERT INTO mindset_prompts (id, phase, kind, label, template_id) VALUES ($1, 'pre', 'text', 'p', $1)",
        "INSERT INTO portfolios (id) VALUES ($1)",
        "INSERT INTO portfolio_assets (id, portfolio_id, provider_id, provider, asset_class) VALUES ($1, $1, 'X', 'yahoo', 'stock')",
        "INSERT INTO portfolio_operations (id, portfolio_id, asset_id, side) VALUES ($1, $1, $1, 'buy')",
        "INSERT INTO prompt_store_prompts (id) VALUES ($1)",
        "INSERT INTO robots (id, name, settings) VALUES ($1, 'r', '{}')",
        "INSERT INTO time_projects (id) VALUES ($1)",
        "INSERT INTO trader_routine_categories (id, name) VALUES ($1, 'c')",
        "INSERT INTO trader_routines (id, name) VALUES ($1, 'r')",
        "INSERT INTO trader_tasks (id, title) VALUES ($1, 't')",
        "INSERT INTO wealth_assets (id) VALUES ($1)",
        "INSERT INTO webhook_endpoints (id, name, token_hash, prefix) VALUES ($1, 'h', 'x', 'x')",
    ] {
        sqlx::query(sql).bind(id).execute(pool).await.unwrap_or_else(|e| panic!("{sql}: {e}"));
    }
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn an_unknown_id_is_a_404_and_an_empty_parent_is_not(pool: PgPool) {
    let token = signed_in(&pool).await;
    let app = app(state_over(pool.clone()).await);
    let call = |method: &'static str, path: &str, id: Uuid| {
        let req = request(method, &path.replace("{id}", &id.to_string()), None, Some(&token), &[]);
        let app = app.clone();
        async move { send(&app, req).await }
    };
    let (known, unknown) = (Uuid::new_v4(), Uuid::new_v4());
    seed(&pool, known).await;

    let routes = READS.iter().map(|(p, _)| ("GET", *p)).chain(DELETES.iter().chain(&CLEARS).map(|p| ("DELETE", *p)));
    for (method, path) in routes {
        let (status, err) = call(method, path, unknown).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}: {err}");
        assert!(err["error"].as_str().is_some_and(|s| !s.is_empty()), "{method} {path}: {err}");
    }

    for (path, key) in READS {
        let (status, body) = call("GET", path, known).await;
        assert_eq!(status, StatusCode::OK, "GET {path}: {body}");
        let empty = if key == "goal" { Value::Null } else { json!([]) };
        assert_eq!(body.get(key), Some(&empty), "GET {path}: {body}");
    }
    for path in CLEARS {
        for _ in 0..2 {
            let (status, body) = call("DELETE", path, known).await;
            assert_eq!(status, StatusCode::OK, "DELETE {path}: {body}");
        }
    }
    for path in DELETES {
        let (status, body) = call("DELETE", path, known).await;
        assert_eq!(status, StatusCode::OK, "DELETE {path}: {body}");
        let (status, body) = call("DELETE", path, known).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "DELETE {path} again: {body}");
    }
}

/// The history of a deleted strategy is still read and purged by the strategy's old id.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_history_of_a_deleted_strategy_stays_reachable(pool: PgPool) {
    let token = signed_in(&pool).await;
    let app = app(state_over(pool.clone()).await);
    let gone = Uuid::new_v4();
    sqlx::query("INSERT INTO strategy_versions (id, strategy_id, name, settings) VALUES ($1, $2, 'old', '{}')")
        .bind(Uuid::new_v4())
        .bind(gone)
        .execute(&pool)
        .await
        .unwrap();
    let path = format!("/api/backtest/strategies/{gone}/versions");
    let call = |method: &str| {
        let (app, req) = (app.clone(), request(method, &path, None, Some(&token), &[]));
        async move { send(&app, req).await }
    };

    let (status, body) = call("GET").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["versions"].as_array().map(Vec::len), Some(1), "{body}");
    assert_eq!(call("DELETE").await, (StatusCode::OK, json!({ "deleted": 1 })));
    assert_eq!(call("GET").await.0, StatusCode::NOT_FOUND, "nothing left under that id");
}
