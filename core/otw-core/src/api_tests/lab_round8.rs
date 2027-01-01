//! Lab, round 8: every action's view read against a real result, batches and their
//! comparison, the new actions through their modules, templates, and what a study delete
//! leaves in the Editor.

use axum::http::StatusCode;
use axum::Router;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::{app, request, send, signed_in, state_over};
use crate::lab::view::{self, Shape};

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

    async fn study(&self, title: &str) -> String {
        self.ok("POST", "/api/lab/studies", Some(json!({ "title": title }))).await["id"].as_str().unwrap().to_string()
    }

    async fn run(&self, study: &str, action: &str, ids: &[Uuid], params: Value) -> Value {
        let body = json!({ "action_id": action, "dataset_ids": ids, "params": params });
        self.ok("POST", &format!("/api/lab/studies/{study}/runs"), Some(body)).await
    }
}

/// A seeded random walk of `n` daily bars ending yesterday.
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
        let open = close;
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

/// Every path of the action's view resolves in `result`: each figure, each chart's series
/// (non-empty, its row keys present) and each table (its columns present in a row).
fn assert_view_resolves(action: &str, result: &Value) {
    let a = crate::lab::actions::find(action).unwrap();
    for m in a.view.metrics {
        assert!(view::resolve(result, m.path).is_some(), "{action}: figure {} missing in {result}", m.path);
    }
    for ch in a.view.charts {
        match ch.shape {
            Shape::Rows => {
                let rows = view::resolve(result, ch.path).and_then(Value::as_array).unwrap_or_else(|| panic!("{action}: chart {} has no array at {}", ch.id, ch.path));
                // The hour chart is empty for daily bars, by design.
                if ch.id == "hour" {
                    continue;
                }
                let first = rows.first().unwrap_or_else(|| panic!("{action}: chart {} is empty", ch.id));
                assert!(view::resolve(first, ch.x).is_some(), "{action}: chart {} x {} not in {first}", ch.id, ch.x);
                for y in ch.y.iter().filter(|y| **y != "*") {
                    assert!(view::resolve(first, y).is_some(), "{action}: chart {} y {y} not in {first}", ch.id);
                }
            }
            Shape::Columns => {
                for p in std::iter::once(&ch.x).chain(ch.y.iter()) {
                    assert!(view::resolve(result, p).and_then(Value::as_array).is_some_and(|a| !a.is_empty()), "{action}: chart {} {p}", ch.id);
                }
            }
        }
    }
    for t in a.view.tables {
        let rows = view::resolve(result, t.path).and_then(Value::as_array).unwrap_or_else(|| panic!("{action}: table {} has no array at {}", t.name, t.path));
        // A table may be empty on this data (no historical stress window in a recent walk,
        // no hour for daily bars); when it has rows, they carry every column.
        let Some(first) = rows.first() else { continue };
        for col in t.columns {
            assert!(first.get(col.key).is_some(), "{action}: table {} column {} not in {first}", t.name, col.key);
        }
    }
}

/// Every action of the catalog run on real data (fundamentals from stored rows) and its view
/// read back from the stored result.
#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn every_view_path_resolves_against_a_real_result(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 600, 1).await;
    let b = walk(&pool, "BBBUSDT", 600, 2).await;
    let d = walk(&pool, "CCCUSDT", 600, 3).await;
    let study = c.study("Views").await;
    let u = c.ok("POST", "/api/lab/universes", Some(json!({ "name": "U", "dataset_ids": [a, b, d] }))).await;
    let universe = u["id"].as_str().unwrap();
    seed_fundamentals(&pool).await;
    let series = otw_store::fundamentals::list_series(&pool).await.unwrap()[0].id;

    let cases: Vec<(&str, Vec<Uuid>, Value)> = vec![
        ("single", vec![a], json!({ "from": "2020-01-01" })),
        ("stats", vec![a], json!({})),
        ("volatility", vec![a], json!({})),
        ("regimes", vec![a], json!({})),
        ("pairs", vec![a, b], json!({})),
        ("basket", vec![a, b, d], json!({})),
        ("portfolio", vec![a, b, d], json!({ "samples": 500 })),
        ("regression", vec![a, b, d], json!({})),
        ("voltarget", vec![a], json!({ "target": 20 })),
        ("events", vec![a], json!({ "condition.kind": "big_down", "condition.pct": 1 })),
        ("kelly", vec![], json!({ "win_rate": 55, "avg_win": 2.0, "avg_loss": 1.0 })),
        ("ruin", vec![], json!({ "win_rate": 50, "payoff": 2.0, "risk": 2, "ruin": 50, "paths": 2000 })),
        ("profile", vec![a], json!({})),
        ("similar", vec![a], json!({ "scope": "universe", "universe_id": universe })),
        ("signal_scan", vec![a, b], json!({ "builder": "event", "config": { "kind": "new_high", "bars": 20 } })),
        ("backtest", vec![a, b], json!({ "settings": crate::backtest::specs::example_settings() })),
        ("fundamentals_company", vec![], json!({ "ticker": "acme" })),
        ("fundamentals_macro", vec![], json!({ "series": series, "from": "2020-01-01" })),
        ("fundamentals_compare", vec![], json!({ "tickers": ["ACME", "NOPE"] })),
    ];
    let catalog: Vec<&str> = crate::lab::actions::ACTIONS.iter().map(|a| a.id).collect();
    assert_eq!(cases.len(), catalog.len(), "every action is exercised");
    for (action, ids, params) in cases {
        let run = c.run(&study, action, &ids, params).await;
        assert_eq!(run["status"], "done", "{action}: {run}");
        let stored = c.ok("GET", &format!("/api/lab/runs/{}", run["id"].as_str().unwrap()), None).await;
        assert_view_resolves(action, &stored["result"]);
    }
}

/// A company with three annual income statements and its metrics, and a macro series with
/// two years of monthly observations, stored as the Fundamentals module stores them.
async fn seed_fundamentals(pool: &PgPool) {
    use otw_store::fundamentals as f;
    let id = f::ensure_company(pool, "ACME", "0000000001", "Acme Corp").await.unwrap();
    let year = |y: i32, revenue: f64, net: f64| f::Statement {
        kind: "income".into(),
        fiscal_period: "FY".into(),
        fiscal_year: y,
        period_start: time::Date::from_calendar_date(y, time::Month::January, 1).unwrap(),
        period_end: time::Date::from_calendar_date(y, time::Month::December, 31).unwrap(),
        source: "edgar".into(),
        lines: json!({ "revenue": revenue, "net_income": net, "gross_profit": revenue * 0.4, "operating_income": revenue * 0.2 }),
        tags: json!({}),
    };
    f::replace_statements(pool, id, "edgar", &[year(2022, 100.0, 10.0), year(2023, 120.0, 15.0), year(2024, 150.0, 21.0)]).await.unwrap();
    let meta = f::SeriesMeta {
        provider: "fred".into(),
        code: "TEST".into(),
        title: "Test index".into(),
        category: "other".into(),
        country: "US".into(),
        unit: "Index".into(),
        frequency: "M".into(),
        seasonal_adj: false,
        notes: String::new(),
    };
    let sid = f::ensure_series(pool, &meta).await.unwrap();
    let obs: Vec<(time::Date, f64)> = (0..24)
        .map(|i| (time::Date::from_calendar_date(2023 + i / 12, time::Month::try_from((i % 12 + 1) as u8).unwrap(), 1).unwrap(), 100.0 + i as f64))
        .collect();
    f::replace_observations(pool, sid, &obs).await.unwrap();
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_new_actions_read_what_their_modules_store(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 400, 1).await;
    let twin = walk(&pool, "TWINUSDT", 400, 1).await;
    let other = walk(&pool, "OTHERUSDT", 400, 9).await;
    let short = walk(&pool, "SHORTUSDT", 10, 4).await;
    seed_fundamentals(&pool).await;
    let study = c.study("New actions").await;

    // Similar over the catalog: the twin (same walk) ranks first with a correlation of one;
    // a dataset with too few common periods is reported, never dropped.
    let r = c.run(&study, "similar", &[a], json!({ "scope": "catalog", "method": "both" })).await;
    let res = &r["result"];
    assert_eq!(res["candidates"], 3);
    assert_eq!(res["best"]["dataset_id"], json!(twin), "{res}");
    assert!((res["best"]["correlation"].as_f64().unwrap() - 1.0).abs() < 1e-9);
    assert!(res["best"]["feature_distance"].as_f64().unwrap() < 1e-9);
    let short_row = res["rows"].as_array().unwrap().iter().find(|r| r["dataset_id"] == json!(short)).expect("the short one is listed");
    assert!(short_row["score"].is_null() && short_row["note"].as_str().unwrap().contains("common periods"), "{short_row}");
    assert!(res["rows"].as_array().unwrap().iter().any(|r| r["dataset_id"] == json!(other)));
    // Scope universe needs its universe.
    let r = c.run(&study, "similar", &[a], json!({ "scope": "universe" })).await;
    assert_eq!(r["status"], "error");
    assert!(r["error"].as_str().unwrap().contains("universe_id"), "{r}");

    // A profile reads its figures from the bars.
    let r = c.run(&study, "profile", &[a], json!({ "from": "2000-01-01" })).await;
    let p = &r["result"];
    assert_eq!(p["bars"], 400);
    assert!(p["returns"]["volatility"].as_f64().unwrap() > 0.0);
    assert!(matches!(p["trend"]["state"].as_str(), Some("up" | "down" | "range")));
    let r = c.run(&study, "profile", &[short], json!({})).await;
    assert_eq!(r["status"], "error");
    assert!(r["error"].as_str().unwrap().contains("at least 30 bars"), "{r}");

    // A signal scan: an unknown saved signal is refused before the run, naming the fix; an
    // inline one runs.
    let body = json!({ "action_id": "signal_scan", "dataset_ids": [a], "params": { "signal_id": Uuid::new_v4() } });
    let (status, r) = c.call("POST", &format!("/api/lab/studies/{study}/runs"), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(r["error"].as_str().unwrap().contains("unknown Scanner signal"), "{r}");
    let r = c.run(&study, "signal_scan", &[a, short], json!({ "builder": "event", "config": { "kind": "new_high", "bars": 20 }, "horizons": ["1", "5"] })).await;
    let s = &r["result"];
    assert_eq!(s["horizons"], json!([1, 5]));
    let row = s["rows"].as_array().unwrap().iter().find(|r| r["dataset_id"] == json!(a)).unwrap();
    assert!(row["hits"].as_u64().unwrap() > 0, "{row}");
    assert!(row["first_hit"].is_string() && row["last_hit"].is_string());
    assert_eq!(s["summary"]["assets"], 2);

    // With save_as_scanner: a hive of the assets and an alert on it, every new object linked
    // as temporary, then cleaned away with the study's cleanup.
    let r = c.run(&study, "signal_scan", &[a, twin], json!({ "builder": "event", "config": { "kind": "new_high", "bars": 20 }, "save_as_scanner": true })).await;
    let saved = &r["result"]["scanner"];
    assert!(saved["error"].is_null(), "{saved}");
    let hive = saved["hive_id"].as_str().unwrap();
    let h = otw_store::scanner::get_hive(&pool, hive.parse().unwrap()).await.unwrap().unwrap();
    assert_eq!(h.item_ids.len(), 2);
    assert!(h.name.starts_with("lab:new-actions/"), "{}", h.name);
    let links = c.ok("GET", &format!("/api/lab/studies/{study}/links?temporary=true"), None).await;
    let kinds: Vec<String> = links.as_array().unwrap().iter().map(|l| format!("{}/{}", l["kind"].as_str().unwrap(), l["run_id"].as_str().unwrap() == r["id"].as_str().unwrap())).collect();
    for k in ["alert/true", "hive/true", "signal/true", "item/true"] {
        assert!(kinds.iter().any(|x| x == k), "{k} not in {kinds:?}");
    }
    let done = c.ok("POST", &format!("/api/lab/studies/{study}/cleanup"), Some(json!({}))).await;
    assert_eq!(done["failed"], json!([]), "{done}");
    assert!(otw_store::scanner::get_hive(&pool, hive.parse().unwrap()).await.unwrap().is_none());

    // A backtest per asset through the Backtest route: nothing kept unless asked; a saved
    // run is linked as temporary.
    let settings = crate::backtest::specs::example_settings();
    let before = otw_store::backtest::list_runs(&pool, false).await.unwrap().len();
    let r = c.run(&study, "backtest", &[a, other], json!({ "settings": settings })).await;
    assert_eq!(r["status"], "done", "{r}");
    assert_eq!(r["result"]["rows"].as_array().unwrap().len(), 2);
    assert!(!r["result"]["equity"].as_array().unwrap().is_empty());
    assert_eq!(otw_store::backtest::list_runs(&pool, false).await.unwrap().len(), before);
    let r = c.run(&study, "backtest", &[a], json!({ "settings": settings, "save": true })).await;
    let run_id = r["result"]["rows"][0]["run_id"].as_str().expect("a saved run").to_string();
    let links = c.ok("GET", &format!("/api/lab/studies/{study}/links?temporary=true"), None).await;
    assert!(links.as_array().unwrap().iter().any(|l| l["kind"] == "run" && l["object_id"] == run_id.as_str()));
    // Refused before the run: an unknown strategy, none at all.
    let runs = format!("/api/lab/studies/{study}/runs");
    let (status, r) = c.call("POST", &runs, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": { "strategy_id": Uuid::new_v4() } }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(r["error"].as_str().unwrap().contains("unknown Backtest strategy"), "{r}");
    let (status, r) = c.call("POST", &runs, Some(json!({ "action_id": "backtest", "dataset_ids": [a], "params": {} }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(r["error"].as_str().unwrap().contains("strategy is required"), "{r}");

    // Fundamentals: figures as fractions, a ticker that is not stored names the fix.
    let r = c.run(&study, "fundamentals_company", &[], json!({ "ticker": "ACME" })).await;
    let f = &r["result"];
    assert_eq!(f["history"].as_array().unwrap().len(), 3);
    assert_eq!(f["latest"]["revenue"], 150.0);
    assert!((f["latest"]["revenue_growth"].as_f64().unwrap() - 0.25).abs() < 1e-12);
    assert!((f["history"][2]["net_margin"].as_f64().unwrap() - 0.14).abs() < 1e-12);
    assert!((f["ratios"]["net_margin"].as_f64().unwrap() - 0.14).abs() < 1e-9, "{f}");
    let r = c.run(&study, "fundamentals_company", &[], json!({ "ticker": "NOPE" })).await;
    assert_eq!(r["status"], "error");
    assert!(r["error"].as_str().unwrap().contains("add it there"), "{r}");
    let r = c.run(&study, "fundamentals_compare", &[], json!({ "tickers": ["NOPE"] })).await;
    assert_eq!(r["status"], "error");
    let series = otw_store::fundamentals::list_series(&pool).await.unwrap()[0].id;
    let r = c.run(&study, "fundamentals_macro", &[], json!({ "series": series, "until": "2024-06-30" })).await;
    let m = &r["result"];
    assert_eq!((m["latest"]["period"].clone(), m["latest"]["value"].clone()), (json!("2024-06-01"), json!(117.0)));
    assert_eq!(m["change"], 1.0);
    assert!((m["year_change_pct"].as_f64().unwrap() - (117.0 / 105.0 - 1.0)).abs() < 1e-12);
    let r = c.run(&study, "fundamentals_macro", &[], json!({ "series": Uuid::new_v4() })).await;
    assert!(r["error"].as_str().unwrap().contains("unknown series"), "{r}");
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn a_batch_runs_each_asset_and_compares_them(pool: PgPool) {
    let c = Client::new(&pool).await;
    let a = walk(&pool, "AAAUSDT", 300, 1).await;
    let b = walk(&pool, "BBBUSDT", 300, 2).await;
    let empty = otw_store::histdata::upsert_dataset(&pool, "binance", "crypto", "EMPTYUSDT", "1d").await.unwrap();
    let study = c.study("Batch").await;
    let path = format!("/api/lab/studies/{study}/runs/batch");

    // Refusals record nothing.
    for body in [
        json!({ "action_id": "basket", "dataset_ids": [a, b] }),
        json!({ "action_id": "single", "dataset_ids": [] }),
        json!({ "action_id": "single", "dataset_ids": [Uuid::new_v4()] }),
        json!({ "action_id": "single", "dataset_ids": [a], "params": { "confidence": "x" } }),
        json!({ "action_id": "single", "dataset_ids": [a], "table_title": " " }),
    ] {
        let (status, v) = c.call("POST", &path, Some(body.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {v}");
    }
    assert_eq!(c.ok("GET", &format!("/api/lab/studies/{study}/runs"), None).await, json!([]));

    let v = c.ok("POST", &path, Some(json!({ "action_id": "single", "dataset_ids": [a, b, empty], "table_title": "Risk by asset" }))).await;
    let group = v["group_id"].as_str().unwrap();
    let runs = v["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 3);
    assert!(runs.iter().all(|r| r["group_id"] == group && r.get("result").is_none()));
    let cmp = &v["comparison"];
    assert_eq!(cmp["action_id"], "single");
    assert_eq!(cmp["columns"].as_array().unwrap().len(), crate::lab::view::SINGLE.metrics.len());
    let rows = cmp["rows"].as_array().unwrap();
    assert_eq!(rows.iter().map(|r| r["dataset_id"].clone()).collect::<Vec<_>>(), vec![json!(a), json!(b), json!(empty)]);
    assert_eq!(rows[0]["label"], "AAAUSDT 1d (binance)");
    assert!(rows[0]["values"]["volatility"].as_f64().unwrap() > 0.0);
    assert_eq!(rows[2]["status"], "error");
    assert!(rows[2]["values"]["volatility"].is_null());

    // The same comparison, read back two ways.
    let again = c.ok("GET", &format!("/api/lab/run-groups/{group}"), None).await;
    assert_eq!(&again["rows"], &cmp["rows"]);
    assert_eq!(c.ok("GET", &format!("/api/lab/studies/{study}/runs?group_id={group}"), None).await, again);
    let other = c.study("Other").await;
    let (status, _) = c.call("GET", &format!("/api/lab/studies/{other}/runs?group_id={group}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Saved as a study table: an asset column and one per key figure, one row per run.
    let table: Uuid = v["table_id"].as_str().unwrap().parse().unwrap();
    let data = otw_store::databases::load(&pool, table).await.unwrap();
    assert_eq!(data.columns[0].name, "Asset");
    assert_eq!(data.columns.len(), 1 + crate::lab::view::SINGLE.metrics.len());
    assert_eq!(data.rows.len(), 3);
    let links = otw_store::lab::list_links(&pool, study.parse().unwrap(), None, None).await.unwrap();
    assert!(links.iter().any(|l| l.object_id == table.to_string() && l.created_by == "user"));

    // The built report: one comparison table for the batch, cited once, the failed run listed.
    let md = c.ok("POST", &format!("/api/lab/studies/{study}/report/build"), None).await["markdown"].as_str().unwrap().to_string();
    assert_eq!(md.matches(&format!("[group:{group}]")).count(), 1, "{md}");
    assert!(md.contains("| AAAUSDT 1d (binance) |"), "{md}");
    assert!(md.contains("## Failed runs\n\n- Risk of one asset on EMPTYUSDT 1d (binance)"), "{md}");
    let (status, _) = c.call("GET", &format!("/api/lab/studies/{study}/report/export?format=md"), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn templates_start_studies_and_an_empty_editor_folder_goes_with_its_study(pool: PgPool) {
    let c = Client::new(&pool).await;
    let t = c.ok("GET", "/api/lab/templates", None).await;
    let ids: Vec<&str> = t.as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["idea", "profile", "similar", "fundamentals", "scan"]);
    assert_eq!(t[3]["needs"], "ticker");
    let s = c.ok("POST", "/api/lab/studies", Some(json!({ "title": "From a template", "template_id": "profile" }))).await;
    assert_eq!(s["template_id"], "profile");
    let (status, v) = c.call("POST", "/api/lab/studies", Some(json!({ "title": "x", "template_id": "nope" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains("templates"), "{v}");
    let d = c.ok("POST", &format!("/api/lab/studies/{}/duplicate", s["id"].as_str().unwrap()), None).await;
    assert_eq!(d["template_id"], "profile");
    assert_eq!(c.ok("POST", "/api/lab/studies", Some(json!({ "title": "Blank" }))).await["template_id"], Value::Null);

    // Only the Lab's own pages in the folder: the folder goes with the study.
    let id = s["id"].as_str().unwrap();
    c.ok("PUT", &format!("/api/lab/studies/{id}/report"), Some(json!({ "markdown": "# R" }))).await;
    let folder: Uuid = s["editor_folder_id"].as_str().unwrap().parse().unwrap();
    let (status, _) = c.call("DELETE", &format!("/api/lab/studies/{id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(otw_store::documents::get(&pool, folder).await.unwrap().is_none(), "the empty folder is gone");

    // A table in it: the folder stays.
    let kept = d["id"].as_str().unwrap();
    c.ok("POST", &format!("/api/lab/studies/{kept}/tables"), Some(json!({ "title": "Mine" }))).await;
    let folder: Uuid = d["editor_folder_id"].as_str().unwrap().parse().unwrap();
    let (status, _) = c.call("DELETE", &format!("/api/lab/studies/{kept}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(otw_store::documents::get(&pool, folder).await.unwrap().is_some(), "a folder with a table stays");
}
