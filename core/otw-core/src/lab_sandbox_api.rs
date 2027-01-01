//! Lab API, the code sandbox (`crate::lab::sandbox`).
//!
//! - `GET  /api/lab/sandbox/status`              `{available, packages, extra, needs_rebuild, command}`
//! - `PUT  /api/lab/sandbox/packages {extra}`    the same, after rewriting the extra list
//! - `POST /api/lab/studies/{id}/code`           run a script: a Run (action `code`)
//!
//! None of these is in the MCP catalog: code runs are started from the app only (the Lab
//! page, or an agent run the user started there). Demo mode refuses all three.

use axum::{
    extract::{Path, State},
    routing::{get, post, put},
    Extension, Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use otw_store::lab as store;

use crate::internal_call::LabCaller;
use crate::lab::sandbox::{self, CsvTable, Inputs, JobResult};
use crate::{ApiError, AppState};

/// The action id of a code run.
pub const CODE_ACTION: &str = "code";
/// What the run's result keeps of stdout and stderr (the pieces keep all of it).
const STREAM_CAP: usize = 20_000;
/// The longest script.
const MAX_CODE: usize = 500_000;
/// Rows a CSV output may have to become a table; a bigger one stays a piece.
const MAX_TABLE_ROWS: usize = 20_000;
/// Same bars cap as the quant module.
const MAX_BARS: i64 = 200_000;
const BY_USER: &str = "user";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/lab/sandbox/status", get(status))
        .route("/api/lab/sandbox/packages", put(put_packages))
        .route("/api/lab/studies/{id}/code", post(run_code))
}

fn refuse_demo() -> Result<(), ApiError> {
    if crate::demo::enabled() {
        return Err(ApiError::forbidden("the code sandbox is not available in the demo"));
    }
    Ok(())
}

/// Where the sandbox stands: running or not, what its image has, whether the host's package
/// list differs from it, and the host command that (re)builds and starts it.
pub(crate) async fn status_json(state: &AppState) -> Value {
    let health = sandbox::health(state).await.map(|(_, h)| h);
    let file = sandbox::read_extra();
    let image_extra = health.as_ref().map(|h| h.extra.clone()).unwrap_or_default();
    let extra = file.clone().unwrap_or_else(|| image_extra.clone());
    let needs_rebuild = file.as_ref().is_some_and(|f| sandbox::differs(f, &image_extra));
    json!({
        "available": health.is_some(),
        "packages": health.as_ref().map(|h| h.packages.clone()).unwrap_or_default(),
        "extra": extra,
        "needs_rebuild": needs_rebuild,
        "command": sandbox::COMMAND,
    })
}

async fn status(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    refuse_demo()?;
    Ok(Json(status_json(&state).await))
}

#[derive(Deserialize)]
struct PackagesBody {
    extra: Vec<String>,
}

async fn put_packages(State(state): State<AppState>, Json(b): Json<PackagesBody>) -> Result<Json<Value>, ApiError> {
    refuse_demo()?;
    let lines = sandbox::check_packages(&b.extra).map_err(|e| ApiError::bad_request(&e))?;
    sandbox::write_extra(&lines)?;
    Ok(Json(status_json(&state).await))
}

// ── Code runs ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct CodeBody {
    code: String,
    #[serde(default)]
    dataset_ids: Vec<Uuid>,
    #[serde(default)]
    table_ids: Vec<Uuid>,
    #[serde(default)]
    piece_ids: Vec<Uuid>,
    #[serde(default)]
    tables_from_csv: bool,
    timeout_s: Option<u64>,
}

async fn setting_u64(state: &AppState, key: &str) -> Result<Option<u64>, ApiError> {
    Ok(otw_store::settings::get(&state.pool, key).await?.and_then(|v| v.trim().parse::<u64>().ok()).filter(|n| *n > 0))
}

/// Everything the script reads, from where it lives: bars through the Hist Data store as the
/// quant module reads them, tables from the Editor, pieces from the study's files. Each must
/// belong to the study (datasets: exist).
async fn gather(state: &AppState, study: &store::Study, b: &CodeBody) -> Result<Inputs, ApiError> {
    let pool = &state.pool;
    let mut inputs = Inputs::default();
    let found = store::datasets_by_ids(pool, &b.dataset_ids).await?;
    for id in &b.dataset_ids {
        let d = found.iter().find(|d| d.id == *id).ok_or_else(|| ApiError::bad_request(&format!("no dataset {id}")))?;
        let bars = otw_store::histdata::read_bars(pool, *id, None, None, MAX_BARS).await?;
        inputs.dataset(*id, &d.ticker, &d.timeframe, sandbox::bars_csv(&bars));
    }
    for id in &b.table_ids {
        let doc = otw_store::documents::get(pool, *id).await?;
        let title = match doc {
            Some(d) if d.kind == "database" && d.parent_id.is_some() && d.parent_id == study.editor_folder_id => d.title,
            _ => return Err(ApiError::bad_request(&format!("{id} is not a table of this study"))),
        };
        let data = otw_store::databases::load(pool, *id).await?;
        inputs.table(*id, &title, sandbox::table_csv(&data));
    }
    for id in &b.piece_ids {
        let p = match store::get_piece(pool, *id).await? {
            Some(p) if p.study_id == study.id => p,
            _ => return Err(ApiError::bad_request(&format!("no piece {id} in this study"))),
        };
        let bytes = tokio::fs::read(crate::lab_pieces_api::piece_path(state, &p))
            .await
            .map_err(|_| ApiError::bad_request(&format!("the bytes of piece {id} are missing")))?;
        inputs.piece(p.id, &p.name, &p.mime, bytes);
    }
    Ok(inputs)
}

/// Run a script in the sandbox and keep what it made: the script, stdout and stderr and
/// every file under `out/` as pieces of the run, `out/*.csv` as study tables on request.
async fn run_code(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<Extension<LabCaller>>,
    Json(b): Json<CodeBody>,
) -> Result<Json<Value>, ApiError> {
    refuse_demo()?;
    let (actor, parent) = match caller {
        Some(Extension(c)) => (c.actor, Some(c.run_id)),
        None => (BY_USER, None),
    };
    let study = store::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    if study.status == "archived" {
        return Err(ApiError::conflict("this study is archived: unarchive it to run code"));
    }
    if b.code.trim().is_empty() {
        return Err(ApiError::bad_request("code is required"));
    }
    if b.code.len() > MAX_CODE {
        return Err(ApiError::bad_request("the script is over 500 KB"));
    }
    let Some((url, _)) = sandbox::health(&state).await else {
        return Err(sandbox::not_running());
    };
    let default_timeout = setting_u64(&state, sandbox::TIMEOUT_KEY).await?.unwrap_or(sandbox::DEFAULT_TIMEOUT_S);
    let timeout_s = b.timeout_s.unwrap_or(default_timeout).clamp(1, sandbox::MAX_TIMEOUT_S);
    let output_mb = setting_u64(&state, sandbox::OUTPUT_MAX_KEY).await?.unwrap_or(sandbox::DEFAULT_OUTPUT_MAX_MB);
    let inputs = gather(&state, &study, &b).await?;
    let params = json!({
        "dataset_ids": b.dataset_ids, "table_ids": b.table_ids, "piece_ids": b.piece_ids,
        "tables_from_csv": b.tables_from_csv, "timeout_s": timeout_s,
    });
    let run_id = store::start_run(&state.pool, id, CODE_ACTION, actor, &b.dataset_ids, &params, None).await?;
    if let Some(parent) = parent {
        otw_store::lab_agent::set_parent(&state.pool, run_id, parent).await?;
    }
    store::touch_study(&state.pool, id).await?;
    let body = sandbox::job_body(&b.code, &inputs.into_files(), timeout_s, output_mb.saturating_mul(1024 * 1024));
    // Its own task, like an action run: the run is closed even when the request is dropped.
    let task_state = state.clone();
    let code = b.code.clone();
    let tables = b.tables_from_csv;
    let task = tokio::spawn(async move {
        let st = &task_state;
        let mut pieces: Vec<Uuid> = Vec::new();
        let script = crate::lab_pieces_api::save_piece(st, id, Some(run_id), &piece_name(run_id, "script.py"), "script", actor, code.as_bytes(), None).await;
        if let Ok(p) = script {
            pieces.push(p.id);
        }
        match sandbox::run(st, &url, &body, timeout_s).await {
            Ok(job) => keep(st, id, run_id, actor, job, tables, timeout_s, pieces).await,
            Err(e) => {
                let result = json!({ "exit_code": null, "stdout": "", "stderr": "", "duration_ms": 0, "piece_ids": pieces, "table_ids": [], "truncated": false, "timed_out": false });
                otw_store::lab_agent::finish_code_run(&st.pool, run_id, "error", Some(e.message()), &result).await.map_err(ApiError::from)
            }
        }
    });
    match task.await {
        Ok(done) => done?,
        Err(e) => {
            let result = json!({ "exit_code": null, "stdout": "", "stderr": "", "duration_ms": 0, "piece_ids": [], "table_ids": [], "truncated": false, "timed_out": false });
            otw_store::lab_agent::finish_code_run(&state.pool, run_id, "error", Some(&format!("the code run stopped: {e}")), &result).await?;
        }
    }
    let run = store::get_run(&state.pool, run_id).await?.ok_or_else(|| ApiError::not_found("run not found"))?;
    Ok(Json(json!(run)))
}

/// A piece of a code run, named after the run so the files of two runs tell apart:
/// `<first 8 characters of the run id>-<name>`.
pub(crate) fn piece_name(run_id: Uuid, name: &str) -> String {
    let short: String = run_id.simple().to_string().chars().take(8).collect();
    format!("{short}-{name}")
}

/// Store what a finished job gave and close its run.
#[allow(clippy::too_many_arguments)]
async fn keep(
    st: &AppState,
    study_id: Uuid,
    run_id: Uuid,
    actor: &'static str,
    job: JobResult,
    tables_from_csv: bool,
    timeout_s: u64,
    mut pieces: Vec<Uuid>,
) -> Result<(), ApiError> {
    let mut table_ids: Vec<Uuid> = Vec::new();
    let save = |name: String, bytes: Vec<u8>| async move {
        crate::lab_pieces_api::save_piece(st, study_id, Some(run_id), &name, "script", actor, &bytes, None).await
    };
    if !job.stdout.is_empty() {
        pieces.push(save(piece_name(run_id, "stdout.txt"), job.stdout.clone().into_bytes()).await?.id);
    }
    if !job.stderr.is_empty() {
        pieces.push(save(piece_name(run_id, "stderr.txt"), job.stderr.clone().into_bytes()).await?.id);
    }
    for f in &job.files {
        let is_csv = f.path.to_ascii_lowercase().ends_with(".csv");
        if tables_from_csv && is_csv {
            if let Some(t) = sandbox::read_csv(&f.bytes).filter(|t| t.rows.len() <= MAX_TABLE_ROWS) {
                let title = f.path.trim_end_matches(".csv").trim_end_matches(".CSV").replace('/', " ");
                match make_table(st, study_id, actor, run_id, &title, &t).await {
                    Ok(tid) => {
                        table_ids.push(tid);
                        continue;
                    }
                    Err(e) => tracing::warn!("lab code run: {} could not become a table: {}", f.path, e.message()),
                }
            }
        }
        let name = piece_name(run_id, &f.path.replace('/', "_"));
        pieces.push(save(name, f.bytes.clone()).await?.id);
    }
    let (stdout, cut_out) = sandbox::cap_text(&job.stdout, STREAM_CAP);
    let (stderr, cut_err) = sandbox::cap_text(&job.stderr, STREAM_CAP);
    let result = json!({
        "exit_code": job.exit_code,
        "stdout": stdout,
        "stderr": stderr,
        "duration_ms": job.duration_ms,
        "piece_ids": pieces,
        "table_ids": table_ids,
        "truncated": job.truncated || cut_out || cut_err,
        "timed_out": job.timed_out,
    });
    let error = if job.timed_out {
        Some(format!("the script was killed at its {timeout_s} s timeout"))
    } else if job.exit_code != Some(0) {
        Some(format!("the script exited with code {}", job.exit_code.map(|c| c.to_string()).unwrap_or_else(|| "none".into())))
    } else {
        None
    };
    let status = if error.is_some() { "error" } else { "done" };
    otw_store::lab_agent::finish_code_run(&st.pool, run_id, status, error.as_deref(), &result).await?;
    Ok(())
}

/// A study table from a CSV output, through the same route the page uses (so it is filed in
/// the study's folder and linked), then its columns and rows. The link names the code run
/// as its maker and the run's actor as its author, so the graph draws code run to table.
async fn make_table(
    st: &AppState,
    study_id: Uuid,
    actor: &'static str,
    code_run: Uuid,
    title: &str,
    t: &CsvTable,
) -> Result<Uuid, ApiError> {
    let path = format!("/api/lab/studies/{study_id}/tables");
    let body = Some(json!({ "title": title }));
    let answer = crate::internal_call::call_as(st, "POST", &path, body, LabCaller { actor, run_id: code_run }).await?;
    let (code, text) = answer;
    if !code.is_success() {
        return Err(ApiError::bad_gateway(&format!("creating the table failed: {text}")));
    }
    let v: Value = serde_json::from_str(&text).map_err(|_| ApiError::internal("the table answer is not JSON"))?;
    let table: Uuid = v["id"].as_str().and_then(|s| s.parse().ok()).ok_or_else(|| ApiError::internal("the table has no id"))?;
    let pool = &st.pool;
    let mut cols = Vec::new();
    for (name, kind) in &t.columns {
        cols.push(otw_store::databases::add_column(pool, table, name, kind, &json!({})).await?);
    }
    for row in &t.rows {
        let mut cells = serde_json::Map::new();
        for (c, v) in cols.iter().zip(row) {
            let v = v.trim();
            if v.is_empty() {
                continue;
            }
            let cell = if c.kind == "number" { v.parse::<f64>().map(|n| json!(n)).unwrap_or(json!(v)) } else { json!(v) };
            cells.insert(c.id.to_string(), cell);
        }
        otw_store::databases::add_row(pool, table, &Value::Object(cells)).await?;
    }
    Ok(table)
}
