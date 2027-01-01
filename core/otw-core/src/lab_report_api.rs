//! Lab API, the report of a study: its Editor page `Report`, read and written as markdown.
//!
//! - `GET/PUT            /api/lab/studies/{id}/report`         `{doc_id, markdown, updated_at}`
//! - `POST               /api/lab/studies/{id}/report/build`   `?overwrite=true` replaces a report that has content
//! - `GET                /api/lab/studies/{id}/report/figures` what each `chart` block draws, in order
//! - `GET                /api/lab/studies/{id}/report/export`  `?format=md|pdf|txt`, a download
//!
//! The page is the one the agent's `lab_report_write` writes (`lab::agent::report_page`),
//! through the same markdown bridge, so a manual edit and an agent's edit land in one place.
//! `build` assembles a default report from what the study stores and never computes a
//! figure. The export numbers the citations (`[run:<id>]`, `[piece:<id>]`, `[table:<id>]`,
//! `[group:<id>]` for the runs of one batch)
//! and names what each one points at; the PDF goes through the shared report engine.

use axum::{
    extract::{Path, Query, State},
    http::header,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use otw_store::lab::{self as store, Study};

use crate::files::filename_param;
use crate::lab::agent::{self, notes};
use crate::lab::figure::{self, Figure};
use crate::lab::report::{self as rep, BuildInput, Cite, CiteKind, CodeInput, PieceInput, RunInput, TableInput};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/lab/studies/{id}/report", get(get_report).put(put_report))
        .route("/api/lab/studies/{id}/report/build", post(build))
        .route("/api/lab/studies/{id}/report/figures", get(get_figures))
        .route("/api/lab/studies/{id}/report/export", get(export))
}

async fn study_or_404(state: &AppState, id: Uuid) -> Result<Study, ApiError> {
    store::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))
}

fn ts(t: time::OffsetDateTime) -> String {
    t.format(&Rfc3339).unwrap_or_default()
}

/// The report as it is now: `doc_id` null while the study has no report page (or it was
/// deleted in the Editor), markdown empty then.
pub(crate) async fn current(state: &AppState, study_id: Uuid) -> Result<(Option<Uuid>, String, Option<String>), ApiError> {
    let (_, report) = otw_store::lab_agent::pages(&state.pool, study_id).await?;
    let Some(id) = report else { return Ok((None, String::new(), None)) };
    match otw_store::documents::get(&state.pool, id).await? {
        Some(d) => {
            let md = d.content.as_ref().map(notes::doc_to_md).unwrap_or_default();
            Ok((Some(id), md, Some(ts(d.updated_at))))
        }
        None => Ok((None, String::new(), None)),
    }
}

async fn answer(state: &AppState, study_id: Uuid) -> Result<Json<Value>, ApiError> {
    let (doc_id, markdown, updated_at) = current(state, study_id).await?;
    Ok(Json(json!({ "doc_id": doc_id, "markdown": markdown, "updated_at": updated_at })))
}

/// Write `md` to the study's report page, made when missing.
async fn write(state: &AppState, study: &Study, md: &str) -> Result<(), ApiError> {
    let doc = agent::report_page(state, study).await?;
    otw_store::documents::update(&state.pool, doc, None, Some(&notes::md_to_doc(md)), None).await?;
    otw_store::lab::touch_study(&state.pool, study.id).await?;
    Ok(())
}

async fn get_report(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    study_or_404(&state, id).await?;
    answer(&state, id).await
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ReportBody {
    /// The whole report, markdown. Citations: `[run:<id>]`, `[piece:<id>]`, `[table:<id>]`. A
    /// fenced `chart` block draws stored data: `{"run": id, "chart": id}`, `{"group": id, "y"}`,
    /// `{"table"|"piece": id, "kind", "x", "y", "title"}`.
    markdown: String,
}

async fn put_report(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<ReportBody>,
) -> Result<Json<Value>, ApiError> {
    let study = study_or_404(&state, id).await?;
    write(&state, &study, &b.markdown).await?;
    answer(&state, id).await
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct BuildQuery {
    /// Replace a report that already has content (refused without it).
    #[serde(default)]
    overwrite: bool,
}

/// A dataset as a report names it: `TICKER timeframe (provider)`, its label when it has one.
fn dataset_name(d: &store::DatasetRef) -> String {
    let base = format!("{} {} ({})", d.ticker, d.timeframe, d.provider);
    match d.label.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => format!("{l}, {base}"),
        None => base,
    }
}

fn names(ids: &[Uuid], found: &[store::DatasetRef]) -> Vec<String> {
    ids.iter()
        .map(|id| found.iter().find(|d| d.id == *id).map(dataset_name).unwrap_or_else(|| format!("missing dataset {id}")))
        .collect()
}

/// What the default report is made of, read from the study's rows.
async fn build_input(state: &AppState, study: &Study) -> Result<BuildInput, ApiError> {
    let pool = &state.pool;
    let mut universes = Vec::new();
    for uid in &study.universe_ids {
        if let Some(u) = store::get_universe(pool, *uid).await? {
            let found = store::datasets_by_ids(pool, &u.dataset_ids).await?;
            universes.push((u.name.clone(), names(&u.dataset_ids, &found)));
        }
    }
    let mut runs = Vec::new();
    let mut code_runs = Vec::new();
    let mut resolver = crate::lab::refs::Resolver::default();
    let mut listed = store::list_runs(pool, study.id).await?;
    listed.reverse();
    for light in listed {
        // Agent runs are a conversation, not a figure; an unfinished run has no result yet.
        if light.action_id == otw_store::lab_agent::AGENT_ACTION || !matches!(light.status.as_str(), "done" | "error") {
            continue;
        }
        let Some(r) = store::get_run(pool, light.id).await? else { continue };
        let result = r.result.clone().unwrap_or(Value::Null);
        if r.action_id == crate::lab_sandbox_api::CODE_ACTION {
            let ids = |k: &str| -> Vec<Uuid> {
                result[k].as_array().into_iter().flatten().filter_map(|v| v.as_str()?.parse().ok()).collect()
            };
            let mut script = None;
            let mut outputs = Vec::new();
            for id in ids("piece_ids") {
                if let Some(p) = store::get_piece(pool, id).await? {
                    if p.name.ends_with("script.py") {
                        script = Some(p.name);
                    } else if !rep::is_code_noise(&p.name) {
                        outputs.push(p.name);
                    }
                }
            }
            let mut tables = Vec::new();
            for id in ids("table_ids") {
                if let Some(d) = otw_store::documents::get(pool, id).await? {
                    tables.push(d.title);
                }
            }
            code_runs.push(CodeInput {
                id: r.id,
                status: r.status.clone(),
                script,
                exit_code: result["exit_code"].as_i64(),
                timed_out: result["timed_out"].as_bool().unwrap_or(false),
                outputs,
                tables,
            });
            continue;
        }
        let found = store::datasets_by_ids(pool, &r.dataset_ids).await?;
        // As the run reads on the page: its figures completed, its parameters by name.
        let display = crate::lab::refs::display(state, &mut resolver, &r.action_id, &r.params, &r.dataset_ids).await;
        let params_text = display["params"].as_array().map(|ps| {
            let set: Vec<String> = ps
                .iter()
                .filter(|p| p["default"] != json!(true))
                .map(|p| format!("{}: {}", p["label"].as_str().unwrap_or(""), p["value_label"].as_str().unwrap_or("")))
                .collect();
            if set.is_empty() { "defaults".to_string() } else { set.join(", ") }
        });
        let mut result = result;
        if r.status == "done" {
            let params = r.params.as_object().cloned().unwrap_or_default();
            crate::lab::verdict::ensure(&r.action_id, &params, &mut result, resolver.intraday(&r.dataset_ids));
        }
        runs.push(RunInput {
            id: r.id,
            action_id: r.action_id.clone(),
            status: r.status.clone(),
            error: r.error.clone(),
            group_id: r.group_id,
            datasets: names(&r.dataset_ids, &found),
            params: r.params.clone(),
            params_text,
            result,
        });
    }
    let mut tables = Vec::new();
    if let Some(folder) = study.editor_folder_id {
        if store::editor_folder_exists(pool, folder).await? {
            for t in store::tables_in(pool, folder).await? {
                let rows = otw_store::databases::load(pool, t.id).await.map(|d| d.rows.len()).unwrap_or(0);
                tables.push(TableInput { id: t.id, title: t.title, rows });
            }
        }
    }
    let mut pieces: Vec<PieceInput> = store::list_pieces(pool, study.id)
        .await?
        .into_iter()
        .filter(|p| !(p.kind == "script" && rep::is_code_noise(&p.name)))
        .map(|p| PieceInput { id: p.id, name: p.name, source_url: p.source_url })
        .collect();
    pieces.reverse();
    Ok(BuildInput {
        title: study.title.clone(),
        question: study.question.clone(),
        context: study.context.clone(),
        universes,
        runs,
        code_runs,
        tables,
        pieces,
    })
}

async fn build(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<BuildQuery>,
) -> Result<Json<Value>, ApiError> {
    let study = study_or_404(&state, id).await?;
    let (_, existing, _) = current(&state, id).await?;
    if !existing.trim().is_empty() && !q.overwrite {
        return Err(ApiError::conflict("this study already has a report: pass overwrite=true to replace it"));
    }
    let md = rep::build_markdown(&build_input(&state, &study).await?);
    write(&state, &study, &md).await?;
    answer(&state, id).await
}

// ── Figures ──────────────────────────────────────────────────────────────────

/// Largest CSV a chart is read from.
const MAX_SHEET: i64 = 64 * 1024 * 1024;

/// What each `chart` block of `md` draws, in order, read from the study's rows now.
pub(crate) async fn figures(state: &AppState, study_id: Uuid, md: &str) -> Vec<Result<Figure, String>> {
    let mut out = Vec::new();
    for spec in figure::specs(md) {
        out.push(match spec {
            Ok(s) => draw(state, study_id, &s).await,
            Err(e) => Err(e),
        });
    }
    out
}

async fn draw(state: &AppState, study_id: Uuid, spec: &figure::Spec) -> Result<Figure, String> {
    let pool = &state.pool;
    let id = spec.source.id;
    let oops = |e: anyhow::Error| {
        tracing::error!("report figure: {e:#}");
        "its source could not be read".to_string()
    };
    match spec.source.kind {
        CiteKind::Run => {
            let r = store::get_run(pool, id).await.map_err(oops)?.filter(|r| r.study_id == study_id).ok_or_else(|| format!("no run {id} in this study"))?;
            let action = crate::lab::actions::find(&r.action_id).ok_or("this run has no chart: name the table or the CSV it made")?;
            let result = r.result.filter(|_| r.status == "done").ok_or("the run has no result")?;
            let found = store::datasets_by_ids(pool, &r.dataset_ids).await.map_err(oops)?;
            figure::from_run(spec, action, &result, &names(&r.dataset_ids, &found).join(", "))
        }
        CiteKind::Group => {
            let runs: Vec<store::Run> = store::group_runs(pool, id).await.map_err(oops)?.into_iter().filter(|r| r.study_id == study_id).collect();
            let action = runs.first().and_then(|r| crate::lab::actions::find(&r.action_id)).ok_or_else(|| format!("no batch {id} in this study"))?;
            let ids: Vec<Uuid> = runs.iter().flat_map(|r| r.dataset_ids.iter().copied()).collect();
            let named = store::datasets_by_ids(pool, &ids).await.map_err(oops)?.into_iter().map(|d| (d.id, format!("{} {}", d.ticker, d.timeframe))).collect();
            figure::from_group(spec, &crate::lab::batch::comparison(action, &runs, &named))
        }
        CiteKind::Table => {
            crate::lab::agent::tools::study_table(state, study_id, &id.to_string()).await?;
            let data = otw_store::databases::load(pool, id).await.map_err(oops)?;
            sheet(spec, crate::lab::sandbox::table_csv(&data).as_bytes())
        }
        CiteKind::Piece => {
            let p = store::get_piece(pool, id).await.map_err(oops)?.filter(|p| p.study_id == study_id).ok_or_else(|| format!("no piece {id} in this study"))?;
            // SVG is text here: it can carry script, the page never draws it.
            if p.mime.starts_with("image/") && !p.mime.contains("svg") {
                let title = spec.title.clone().unwrap_or_else(|| p.name.clone());
                return Ok(Figure { title, source: spec.source, format: spec.format, intraday: None, drawn: figure::Drawn::Image(p.id) });
            }
            if !p.mime.starts_with("text/csv") && !p.name.to_ascii_lowercase().ends_with(".csv") {
                return Err(format!("{} is neither an image nor a CSV", p.name));
            }
            if p.size > MAX_SHEET {
                return Err(format!("{} is too large to draw from: save the columns it needs in a smaller file", p.name));
            }
            sheet(spec, &piece_bytes(state, &p).await.ok_or_else(|| format!("the file of {} is missing", p.name))?)
        }
    }
}

fn sheet(spec: &figure::Spec, csv: &[u8]) -> Result<Figure, String> {
    let t = crate::lab::sandbox::read_csv(csv).ok_or("the source is not a table with a header")?;
    figure::from_sheet(spec, &t.columns, &t.rows)
}

async fn piece_bytes(state: &AppState, p: &store::Piece) -> Option<Vec<u8>> {
    tokio::fs::read(crate::lab_pieces_api::piece_path(state, p)).await.ok()
}

/// A figure as the PDF holds it, an image read and decoded.
async fn pdf_block(state: &AppState, f: &Figure) -> Option<crate::report::Block> {
    let figure::Drawn::Image(id) = f.drawn else { return f.block() };
    let p = store::get_piece(&state.pool, id).await.ok().flatten()?;
    let bytes = piece_bytes(state, &p).await?;
    let img = tokio::task::spawn_blocking(move || crate::report::image::load(&bytes)).await.ok().flatten();
    Some(img.map(crate::report::Block::Image).unwrap_or_else(|| {
        crate::report::Block::Paragraph(format!("The image {} cannot be printed: open it in the study.", p.name))
    }))
}

async fn get_figures(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    study_or_404(&state, id).await?;
    let (_, md, _) = current(&state, id).await?;
    let all: Vec<Value> = figures(&state, id, &md)
        .await
        .into_iter()
        .map(|f| match f {
            Ok(f) => f.to_json(),
            Err(e) => json!({ "error": e }),
        })
        .collect();
    Ok(Json(json!(all)))
}

/// A moment as the sources list shows it: `YYYY-MM-DD HH:MM UTC`.
pub(crate) fn minute_utc(t: time::OffsetDateTime) -> String {
    let t = t.to_offset(time::UtcOffset::UTC);
    format!("{} {:02}:{:02} UTC", t.date(), t.hour(), t.minute())
}

/// What a run citation reads: the action's name, what it ran on, when it finished.
pub(crate) fn run_label(action_id: &str, on: &[String], at: time::OffsetDateTime) -> String {
    let on = if on.is_empty() { String::new() } else { format!(" on {}", on.join(", ")) };
    format!("{}{on}, {}", crate::lab::actions::label_of(action_id), minute_utc(at))
}

/// What a batch citation reads: the action's name, its assets, when it started.
pub(crate) fn group_label(action_id: &str, on: &[String], at: time::OffsetDateTime) -> String {
    format!(
        "Batch: {} over {} ({}), {}",
        crate::lab::actions::label_of(action_id),
        crate::lab::texts::count(on.len(), "asset", "assets"),
        on.join(", "),
        minute_utc(at)
    )
}

/// One line naming what a citation points at, read where it lives now, as the page's sources
/// list names it: a readable name and a date, never an id.
async fn label(state: &AppState, study_id: Uuid, c: &Cite) -> Result<String, ApiError> {
    let pool = &state.pool;
    Ok(match c.kind {
        CiteKind::Run => match store::get_run(pool, c.id).await?.filter(|r| r.study_id == study_id) {
            Some(r) => {
                let found = store::datasets_by_ids(pool, &r.dataset_ids).await?;
                run_label(&r.action_id, &names(&r.dataset_ids, &found), r.finished_at.unwrap_or(r.started_at))
            }
            None => "A run no longer in the study".to_string(),
        },
        CiteKind::Group => {
            let runs: Vec<store::Run> = store::group_runs(pool, c.id).await?.into_iter().filter(|r| r.study_id == study_id).collect();
            match runs.first() {
                Some(r) => {
                    let ids: Vec<Uuid> = runs.iter().flat_map(|r| r.dataset_ids.iter().copied()).collect();
                    let found = store::datasets_by_ids(pool, &ids).await?;
                    group_label(&r.action_id, &names(&ids, &found), r.started_at)
                }
                None => "A batch no longer in the study".to_string(),
            }
        }
        CiteKind::Piece => match store::get_piece(pool, c.id).await?.filter(|p| p.study_id == study_id) {
            Some(p) => match p.source_url {
                Some(u) => format!("Piece {}, from {u}", p.name),
                None => format!("Piece {}", p.name),
            },
            None => "A piece no longer in the study".to_string(),
        },
        CiteKind::Table => match otw_store::documents::get(pool, c.id).await?.filter(|d| d.kind == "database") {
            Some(d) => format!("Table {}", d.title),
            None => "A deleted table".to_string(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_reads_its_name_and_its_minute_never_an_id() {
        let at = time::macros::datetime!(2026-12-22 14:05:33.25 +01:00);
        assert_eq!(minute_utc(at), "2026-12-22 13:05 UTC");
        assert_eq!(run_label("events", &["AAPL 1d (yahoo)".into()], at), "Event study on AAPL 1d (yahoo), 2026-12-22 13:05 UTC");
        assert_eq!(run_label("code", &[], at), "Code run, 2026-12-22 13:05 UTC");
        assert_eq!(group_label("events", &["A 1d (p)".into()], at), "Batch: Event study over 1 asset (A 1d (p)), 2026-12-22 13:05 UTC");
        assert!(group_label("events", &["A".into(), "B".into()], at).contains("over 2 assets"));
    }
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ExportQuery {
    /// md, pdf or txt.
    format: String,
}

/// The report as a file. Refused while it is empty.
async fn export(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<ExportQuery>,
) -> Result<Response, ApiError> {
    let study = study_or_404(&state, id).await?;
    let format = q.format.trim().to_ascii_lowercase();
    if !matches!(format.as_str(), "md" | "pdf" | "txt") {
        return Err(ApiError::bad_request("format is md, pdf or txt"));
    }
    let (_, md, _) = current(&state, id).await?;
    if md.trim().is_empty() {
        return Err(ApiError::not_found("this study has no report yet: write one or build the default one"));
    }
    let figures = figures(&state, id, &md).await;
    let captions: Vec<String> = figures.iter().map(figure::caption).collect();
    let md = figure::with_captions(&md, &captions, format == "pdf");
    let mut labels = Vec::new();
    for c in rep::citations(&md) {
        labels.push(label(&state, id, &c).await?);
    }
    let file = format!("{}-report.{format}", study.code);
    let (mime, bytes): (&str, Vec<u8>) = match format.as_str() {
        "md" => ("text/markdown; charset=utf-8", rep::footnoted_md(&md, &labels).into_bytes()),
        "txt" => ("text/plain; charset=utf-8", rep::plain_text(&md, &labels).into_bytes()),
        _ => {
            let mut drawn = Vec::new();
            for f in &figures {
                drawn.push(match f {
                    Ok(f) => pdf_block(&state, f).await,
                    Err(_) => None,
                });
            }
            ("application/pdf", crate::report::pdf::render(&rep::to_report(&md, &study.title, &labels, drawn)))
        }
    };
    Ok((
        [
            (header::CONTENT_TYPE, mime.to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; {}", filename_param(&file))),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        bytes,
    )
        .into_response())
}
