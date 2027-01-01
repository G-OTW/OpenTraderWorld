//! Lab API: folders, studies, universes, the action catalog, runs and a study's tables.
//!
//! - `GET/POST           /api/lab/folders`                 `PATCH/DELETE …/{id}`
//! - `GET/POST           /api/lab/studies`                 `GET/PATCH/DELETE …/{id}`
//! - `POST               /api/lab/studies/{id}/duplicate`
//! - `GET                /api/lab/tags`                    tags in use
//! - `GET/POST           /api/lab/universes`               `GET/PATCH/DELETE …/{id}`
//! - `GET                /api/lab/actions`                 the static catalog (`crate::lab::actions`)
//! - `GET                /api/lab/templates`               the study templates (`crate::lab::templates`)
//! - `GET/POST           /api/lab/studies/{id}/runs`       run an action, synchronously;
//!   `GET ?group_id=` answers that batch's comparison
//! - `POST               /api/lab/studies/{id}/runs/batch` one action over several datasets
//! - `GET                /api/lab/run-groups/{group_id}`   a batch's comparison and its table
//! - `POST               /api/lab/run-groups/{group_id}/table`   save it as a study table, once
//! - `GET                /api/lab/run-groups/{group_id}/export`  `?format=csv`, a download
//! - `POST               /api/lab/studies/{id}/universes/from-datasets`  a universe, attached
//! - `GET/DELETE         /api/lab/runs/{id}`
//! - `GET/POST           /api/lab/studies/{id}/tables`     Editor databases in the study's folder
//!
//! Links to other modules' objects are `crate::lab_links_api`, a study's files
//! `crate::lab_pieces_api`.
//!
//! Not the journal's what-if lab (`/api/journal/lab/*`). A quant run computes nothing here: it
//! calls the Quant endpoint its action names through the in-process router, so the Lab
//! answers exactly what the Quant page answers; the other actions are `crate::lab::compute`. A study's tables are Editor databases under the
//! Editor folder `Lab/<code>`; they stay the Editor's.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use otw_store::lab::{self as store, Study, StudyFilter, StudyInput, StudyPatch};

use crate::lab::actions::{self, Action, Exec};
use crate::lab::{self, batch, compute, refs, templates};
use crate::{ApiError, AppState};

/// Setting holding the id of the Editor folder `Lab` that every study folder sits in.
const EDITOR_ROOT_KEY: &str = "lab_editor_root";
const EDITOR_ROOT_TITLE: &str = "Lab";
/// Who started a run. Only the user in this lot.
const ACTOR_USER: &str = "user";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/lab/folders", get(list_folders).post(create_folder))
        .route("/api/lab/folders/{id}", axum::routing::patch(update_folder).delete(delete_folder))
        .route("/api/lab/studies", get(list_studies).post(create_study))
        .route("/api/lab/studies/{id}", get(get_study).patch(update_study).delete(delete_study))
        .route("/api/lab/studies/{id}/duplicate", post(duplicate_study))
        .route("/api/lab/studies/{id}/runs", get(list_runs).post(create_run))
        .route("/api/lab/studies/{id}/runs/batch", post(create_batch))
        .route("/api/lab/run-groups/{group_id}", get(get_group))
        .route("/api/lab/run-groups/{group_id}/table", post(create_group_table))
        .route("/api/lab/run-groups/{group_id}/export", get(export_group))
        .route("/api/lab/studies/{id}/universes/from-datasets", post(universe_from_datasets))
        .route("/api/lab/templates", get(list_templates))
        .route("/api/lab/studies/{id}/tables", get(list_tables).post(create_table))
        .route("/api/lab/tags", get(tags))
        .route("/api/lab/universes", get(list_universes).post(create_universe))
        .route("/api/lab/universes/{id}", get(get_universe).patch(update_universe).delete(delete_universe))
        .route("/api/lab/universes/{id}/duplicate", post(duplicate_universe))
        .route("/api/lab/universes/{id}/prepare", post(prepare_universe))
        .route("/api/lab/actions", get(list_actions))
        .route("/api/lab/runs/{id}", get(get_run).delete(delete_run))
}

fn required<'a>(name: &str, v: &'a str) -> Result<&'a str, ApiError> {
    let v = v.trim();
    if v.is_empty() {
        return Err(ApiError::bad_request(&format!("{name} is required")));
    }
    Ok(v)
}

/// An optional text field, refused when given empty.
fn non_empty<'a>(name: &str, v: Option<&'a str>) -> Result<Option<&'a str>, ApiError> {
    v.map(|s| required(name, s)).transpose()
}

/// Trimmed, non-empty, each once, in the order given.
fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        if !out.iter().any(|o| o == t) {
            out.push(t.to_string());
        }
    }
    out
}

fn no_repeat(what: &str, ids: &[Uuid]) -> Result<(), ApiError> {
    for (i, id) in ids.iter().enumerate() {
        if ids[..i].contains(id) {
            return Err(ApiError::bad_request(&format!("the {what} {id} is listed twice")));
        }
    }
    Ok(())
}

// ── Folders ──────────────────────────────────────────────────────────────────

async fn folder_exists(state: &AppState, id: Option<Uuid>) -> Result<(), ApiError> {
    if let Some(id) = id {
        if store::get_folder(&state.pool, id).await?.is_none() {
            return Err(ApiError::bad_request(&format!("unknown folder {id}")));
        }
    }
    Ok(())
}

async fn list_folders(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!(store::list_folders(&state.pool).await?)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct FolderBody {
    name: String,
    parent_id: Option<Uuid>,
}

async fn create_folder(State(state): State<AppState>, Json(b): Json<FolderBody>) -> Result<Json<Value>, ApiError> {
    let name = required("name", &b.name)?;
    folder_exists(&state, b.parent_id).await?;
    Ok(Json(json!(store::create_folder(&state.pool, name, b.parent_id).await?)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct FolderPatch {
    name: Option<String>,
    /// `null` moves the folder to the root; absent leaves it.
    #[serde(default, deserialize_with = "otw_store::agent::double_option")]
    #[schemars(with = "Option<Uuid>")]
    parent_id: Option<Option<Uuid>>,
    sort: Option<i32>,
}

async fn update_folder(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<FolderPatch>,
) -> Result<Json<Value>, ApiError> {
    let name = non_empty("name", b.name.as_deref())?;
    if let Some(Some(parent)) = b.parent_id {
        folder_exists(&state, Some(parent)).await?;
        if store::folder_is_within(&state.pool, parent, id).await? {
            return Err(ApiError::bad_request("a folder cannot move inside itself"));
        }
    }
    let f = store::update_folder(&state.pool, id, name, b.parent_id, b.sort)
        .await?
        .ok_or_else(|| ApiError::not_found("folder not found"))?;
    Ok(Json(json!(f)))
}

async fn delete_folder(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    if !store::delete_folder(&state.pool, id).await? {
        return Err(ApiError::not_found("folder not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── Editor folders ───────────────────────────────────────────────────────────

/// The Editor folder `Lab`, created on first need and again if the user deleted it.
async fn editor_root(state: &AppState) -> Result<Uuid, ApiError> {
    let saved = otw_store::settings::get(&state.pool, EDITOR_ROOT_KEY).await?;
    if let Some(id) = saved.and_then(|s| s.parse::<Uuid>().ok()) {
        if store::editor_folder_exists(&state.pool, id).await? {
            return Ok(id);
        }
    }
    let doc = otw_store::documents::create(&state.pool, None, "folder", EDITOR_ROOT_TITLE).await?;
    otw_store::settings::set(&state.pool, EDITOR_ROOT_KEY, &doc.id.to_string()).await?;
    Ok(doc.id)
}

/// The study's Editor folder `Lab/<code>`, made again if it is gone.
pub(crate) async fn study_folder(state: &AppState, s: &Study) -> Result<Uuid, ApiError> {
    if let Some(id) = s.editor_folder_id {
        if store::editor_folder_exists(&state.pool, id).await? {
            return Ok(id);
        }
    }
    let root = editor_root(state).await?;
    let doc = otw_store::documents::create(&state.pool, Some(root), "folder", &s.code).await?;
    store::set_editor_folder(&state.pool, s.id, doc.id).await?;
    Ok(doc.id)
}

// ── Studies ──────────────────────────────────────────────────────────────────

async fn study_or_404(state: &AppState, id: Uuid) -> Result<Study, ApiError> {
    store::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))
}

async fn universes_exist(state: &AppState, ids: &[Uuid]) -> Result<(), ApiError> {
    no_repeat("universe", ids)?;
    if let Some(id) = store::unknown_universes(&state.pool, ids).await?.first() {
        return Err(ApiError::bad_request(&format!("unknown universe {id}")));
    }
    Ok(())
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct StudyQuery {
    status: Option<String>,
    folder_id: Option<Uuid>,
    tag: Option<String>,
    q: Option<String>,
}

async fn list_studies(State(state): State<AppState>, Query(q): Query<StudyQuery>) -> Result<Json<Value>, ApiError> {
    let status = match q.status.as_deref().unwrap_or("active") {
        "all" => None,
        s @ ("active" | "archived") => Some(s),
        _ => return Err(ApiError::bad_request("status is active, archived or all")),
    };
    let filter = StudyFilter {
        status,
        folder_id: q.folder_id,
        tag: q.tag.as_deref().map(str::trim).filter(|t| !t.is_empty()),
        q: q.q.as_deref().map(str::trim).filter(|t| !t.is_empty()),
    };
    let mut out = Vec::new();
    for s in store::list_studies(&state.pool, &filter).await? {
        let mut v = json!(s);
        // The status of the study's latest agent run, `waiting` while it asks for approval.
        v["agent_status"] = json!(lab::agent::study_status(&state, s.id).await?);
        out.push(v);
    }
    Ok(Json(json!(out)))
}

/// Insert a study under a fresh code and give it its Editor folder.
async fn insert_study(state: &AppState, input: StudyInput<'_>, universe_ids: &[Uuid]) -> Result<Study, ApiError> {
    let base = lab::code_base(input.title);
    let taken = store::codes_with_prefix(&state.pool, &base).await?;
    let code = lab::free_code(&base, &taken);
    let id = store::create_study(&state.pool, &StudyInput { code: &code, ..input }, universe_ids).await?;
    let s = study_or_404(state, id).await?;
    study_folder(state, &s).await?;
    study_or_404(state, id).await
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct StudyBody {
    title: String,
    #[serde(default)]
    question: String,
    #[serde(default)]
    context: String,
    folder_id: Option<Uuid>,
    #[serde(default)]
    tags: Vec<String>,
    /// The study template it starts from (`GET /api/lab/templates`), kept on the study.
    template_id: Option<String>,
}

async fn create_study(State(state): State<AppState>, Json(b): Json<StudyBody>) -> Result<Json<Value>, ApiError> {
    let title = required("title", &b.title)?;
    folder_exists(&state, b.folder_id).await?;
    let template = b.template_id.as_deref().map(str::trim).filter(|t| !t.is_empty());
    if let Some(t) = template {
        if templates::find(t).is_none() {
            return Err(ApiError::bad_request(&format!("unknown template {t}: pick one from GET /api/lab/templates")));
        }
    }
    let tags = clean_tags(&b.tags);
    let input = StudyInput {
        code: "",
        title,
        question: b.question.trim(),
        context: b.context.trim(),
        folder_id: b.folder_id,
        tags: &tags,
        template_id: template,
    };
    Ok(Json(json!(insert_study(&state, input, &[]).await?)))
}

async fn get_study(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!(study_or_404(&state, id).await?)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct StudyPatchBody {
    title: Option<String>,
    question: Option<String>,
    context: Option<String>,
    /// `null` files the study at the root; absent leaves it.
    #[serde(default, deserialize_with = "otw_store::agent::double_option")]
    #[schemars(with = "Option<Uuid>")]
    folder_id: Option<Option<Uuid>>,
    tags: Option<Vec<String>>,
    status: Option<String>,
    universe_ids: Option<Vec<Uuid>>,
    /// What every run of the study is narrowed to: `{ from, until, filters }`, the bounds a
    /// day or an RFC 3339 instant, `filters` the Backtest filters (tz_offset_min, timezone,
    /// weekdays, sessions, include_dates, exclude_dates). `{}` removes it.
    run_scope: Option<Value>,
}

async fn update_study(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<StudyPatchBody>,
) -> Result<Json<Value>, ApiError> {
    let title = non_empty("title", b.title.as_deref())?;
    if let Some(s) = b.status.as_deref() {
        if !matches!(s, "active" | "archived") {
            return Err(ApiError::bad_request("status is active or archived"));
        }
    }
    if let Some(folder) = b.folder_id {
        folder_exists(&state, folder).await?;
    }
    if let Some(ids) = &b.universe_ids {
        universes_exist(&state, ids).await?;
    }
    let tags = b.tags.as_deref().map(clean_tags);
    let run_scope = b.run_scope.as_ref().map(lab::scope::clean).transpose().map_err(|e| ApiError::bad_request(&e))?;
    let patch = StudyPatch {
        title,
        question: b.question.as_deref().map(str::trim),
        context: b.context.as_deref().map(str::trim),
        folder_id: b.folder_id,
        tags: tags.as_deref(),
        status: b.status.as_deref(),
        universe_ids: b.universe_ids.as_deref(),
        run_scope: run_scope.as_ref(),
    };
    if !store::update_study(&state.pool, id, &patch).await? {
        return Err(ApiError::not_found("study not found"));
    }
    Ok(Json(json!(study_or_404(&state, id).await?)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct DeleteQuery {
    #[serde(default)]
    delete_tables: bool,
    #[serde(default)]
    delete_temporary: bool,
}

/// Runs, universe links, object links and pieces (rows and bytes) go with the study. Its
/// temporary objects, and its Editor folder with the tables in it, go only when asked. A
/// temporary object its module refuses to delete stays in that module.
async fn delete_study(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<DeleteQuery>,
) -> Result<StatusCode, ApiError> {
    let s = study_or_404(&state, id).await?;
    // A live agent run of the study is stopped first; its conversations go with the study.
    if let Some(h) = lab::agent::live_in_study(id) {
        h.cancel.cancel();
    }
    if q.delete_temporary {
        lab::links::cleanup(&state, id, None).await?;
    }
    let conversations = otw_store::lab_agent::study_conversations(&state.pool, id).await?;
    if let Some(folder) = s.editor_folder_id {
        if q.delete_tables {
            otw_store::versions::delete_doc(&state.pool, folder).await?;
        } else {
            // A folder holding only the pages the Lab made itself (Notes, Report) goes with
            // the study; anything else in it, a table or a page of the user's, keeps it.
            let (notes, report) = otw_store::lab_agent::pages(&state.pool, id).await?;
            let children = store::editor_children(&state.pool, folder).await?;
            if children.iter().all(|c| Some(*c) == notes || Some(*c) == report) {
                otw_store::versions::delete_doc(&state.pool, folder).await?;
            }
        }
    }
    store::delete_study(&state.pool, id).await?;
    otw_store::lab_agent::delete_conversations(&state.pool, &conversations).await?;
    crate::lab_pieces_api::remove_study_bytes(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Same question, context, tags, folder, universes, run scope and template; the title with a ` (copy)`
/// suffix (` (copy 2)` and on when taken); no runs, a new Editor folder.
async fn duplicate_study(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let s = study_or_404(&state, id).await?;
    let base = lab::copy_base(&s.title);
    let taken = store::titles_with_prefix(&state.pool, base).await?;
    let title = lab::copy_title(base, &taken);
    let input = StudyInput {
        code: "",
        title: &title,
        question: &s.question,
        context: &s.context,
        folder_id: s.folder_id,
        tags: &s.tags,
        template_id: s.template_id.as_deref(),
    };
    let copy = insert_study(&state, input, &s.universe_ids).await?;
    store::update_study(&state.pool, copy.id, &StudyPatch { run_scope: Some(&s.run_scope), ..Default::default() }).await?;
    Ok(Json(json!(study_or_404(&state, copy.id).await?)))
}

async fn tags(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!(store::tags(&state.pool).await?)))
}

// ── Universes ────────────────────────────────────────────────────────────────

/// Most instruments one universe holds.
const UNIVERSE_MAX: usize = 500;

/// Refuse a list naming a dataset twice or one the Hist Data catalog does not hold.
async fn datasets_exist(state: &AppState, ids: &[Uuid]) -> Result<(), ApiError> {
    no_repeat("dataset", ids)?;
    let found = store::datasets_by_ids(&state.pool, ids).await?;
    if let Some(id) = ids.iter().find(|id| !found.iter().any(|d| d.id == **id)) {
        return Err(ApiError::bad_request(&format!("unknown dataset {id}: pick one from the Hist Data catalog")));
    }
    Ok(())
}

/// One instrument of a universe: where it is downloaded from and at which timeframe.
#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ItemBody {
    /// The connector the download spends (GET /api/connectors). Or `provider`.
    connector_id: Option<Uuid>,
    /// Provider id, e.g. "binance": its default connector downloads.
    provider: Option<String>,
    /// One of the provider's asset types, e.g. "crypto".
    asset_type: String,
    /// The symbol in the provider's format, exactly as its search lists it.
    ticker: String,
    /// One of the provider's timeframes, e.g. "1h".
    timeframe: String,
}

/// A universe bound: a day (`YYYY-MM-DD`) or an RFC 3339 instant, empty for none.
fn bound(key: &str, v: Option<&str>) -> Result<Option<time::OffsetDateTime>, ApiError> {
    let Some(s) = v.map(str::trim).filter(|s| !s.is_empty()) else { return Ok(None) };
    let text = actions::normalize_date(key, s).ok_or_else(|| ApiError::bad_request(&format!("{key} is a day (YYYY-MM-DD) or an RFC 3339 instant")))?;
    time::OffsetDateTime::parse(&text, &time::format_description::well_known::Rfc3339)
        .map(Some)
        .map_err(|_| ApiError::bad_request(&format!("{key} is not a date")))
}

fn window_ok(w: (Option<time::OffsetDateTime>, Option<time::OffsetDateTime>)) -> Result<(), ApiError> {
    match w {
        (Some(a), Some(b)) if a >= b => Err(ApiError::bad_request("date_from must be before date_until")),
        _ => Ok(()),
    }
}

/// The instruments a body names: `items` as given, then the coordinates of `dataset_ids`.
/// Each is checked against what its provider serves; a symbol is never corrected.
async fn resolve_items(state: &AppState, items: &[ItemBody], dataset_ids: &[Uuid]) -> Result<Vec<store::ItemInput>, ApiError> {
    let mut out: Vec<store::ItemInput> = Vec::new();
    for it in items {
        let ticker = required("ticker", &it.ticker)?.to_string();
        let (connector_id, provider) = match (it.connector_id, it.provider.as_deref().map(str::trim).filter(|p| !p.is_empty())) {
            (Some(id), _) => {
                let c = otw_store::connectors::get(&state.pool, id).await?.ok_or_else(|| ApiError::bad_request(&format!("unknown connector {id}: pick one from GET /api/connectors")))?;
                (Some(id), c.provider)
            }
            (None, Some(p)) => (None, p.to_string()),
            (None, None) => return Err(ApiError::bad_request(&format!("{ticker}: connector_id or provider is required"))),
        };
        if provider == lab::prepare::IMPORT {
            // An imported file cannot be downloaded: it must be in the catalog.
            if otw_store::histdata::find_dataset(&state.pool, &provider, &it.asset_type, &ticker, &it.timeframe).await?.is_none() {
                return Err(ApiError::bad_request(&format!("{ticker} {}: no imported series of that name in Hist Data", it.timeframe)));
            }
        } else {
            crate::histdata::validate_request(&provider, &it.asset_type, &it.timeframe)
                .map_err(|e| ApiError::bad_request(&format!("{ticker} {}: {e}", it.timeframe)))?;
        }
        out.push(store::ItemInput { provider, asset_type: it.asset_type.clone(), ticker, timeframe: it.timeframe.clone(), connector_id });
    }
    datasets_exist(state, dataset_ids).await?;
    let found = store::datasets_by_ids(&state.pool, dataset_ids).await?;
    for id in dataset_ids {
        if let Some(d) = found.iter().find(|d| d.id == *id) {
            out.push(store::ItemInput { provider: d.provider.clone(), asset_type: d.asset_type.clone(), ticker: d.ticker.clone(), timeframe: d.timeframe.clone(), connector_id: None });
        }
    }
    let same = |a: &store::ItemInput, b: &store::ItemInput| (&a.provider, &a.asset_type, &a.ticker, &a.timeframe) == (&b.provider, &b.asset_type, &b.ticker, &b.timeframe);
    if let Some(d) = out.iter().enumerate().find(|(i, a)| out[..*i].iter().any(|b| same(a, b))).map(|(_, a)| a) {
        return Err(ApiError::bad_request(&format!("{} {} ({}) is listed twice", d.ticker, d.timeframe, d.provider)));
    }
    if out.len() > UNIVERSE_MAX {
        return Err(ApiError::bad_request(&format!("at most {UNIVERSE_MAX} instruments per universe")));
    }
    Ok(out)
}

/// A timeframe's length for the download plan; a month has no fixed one.
fn tf_secs(timeframe: &str) -> i64 {
    crate::histdata::timeframe_secs(timeframe).unwrap_or(30 * 86_400)
}

/// A universe's instruments with their plan (state, reason, windows to download), read now.
async fn universe_plans(state: &AppState, u: &store::Universe) -> Result<Vec<(store::UniverseItem, lab::prepare::Plan, Vec<store::ItemJob>)>, ApiError> {
    let items = store::universe_items(&state.pool, &[u.id]).await?;
    let ids: Vec<Uuid> = items.iter().flat_map(|i| i.job_ids.iter().copied()).collect();
    let jobs = store::item_jobs(&state.pool, &ids).await?;
    let now = time::OffsetDateTime::now_utc();
    Ok(items
        .into_iter()
        .map(|it| {
            let mine: Vec<store::ItemJob> = jobs.iter().filter(|j| it.job_ids.contains(&j.id)).cloned().collect();
            let plan = lab::prepare::of(&it, &mine, (u.date_from, u.date_until), tf_secs(&it.timeframe), now);
            (it, plan, mine)
        })
        .collect())
}

/// A universe as the API answers it: its window, its instruments with what Hist Data stores
/// for each and its `state` (`ready`, `to_download`, `downloading`, `error`), and `ready`
/// when every instrument is.
async fn universe_json(state: &AppState, u: store::Universe) -> Result<Value, ApiError> {
    let plans = universe_plans(state, &u).await?;
    let ready = plans.iter().all(|(_, p, _)| p.state == lab::prepare::State::Ready);
    let items: Vec<Value> = plans
        .into_iter()
        .map(|(it, plan, jobs)| {
            let mut v = json!(it);
            if let Some(o) = v.as_object_mut() {
                for k in ["universe_id", "job_ids", "fetched_from", "fetched_until"] {
                    o.remove(k);
                }
                o.insert("state".into(), json!(plan.state.as_str()));
                o.insert("error".into(), json!(plan.error));
                if plan.state == lab::prepare::State::Downloading {
                    let done: i32 = jobs.iter().map(|j| j.chunks_done).sum();
                    let total: i32 = jobs.iter().map(|j| j.chunks_total).sum();
                    o.insert("progress".into(), json!({ "done": done, "total": total }));
                }
            }
            v
        })
        .collect();
    let mut v = json!(u);
    if let Some(o) = v.as_object_mut() {
        o.remove("dataset_ids");
        o.insert("items".into(), json!(items));
        o.insert("ready".into(), json!(ready));
    }
    Ok(v)
}

async fn universe_or_404(state: &AppState, id: Uuid) -> Result<Value, ApiError> {
    let u = store::get_universe(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("universe not found"))?;
    universe_json(state, u).await
}

async fn list_universes(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let mut out = Vec::new();
    for u in store::list_universes(&state.pool).await? {
        out.push(universe_json(&state, u).await?);
    }
    Ok(Json(json!(out)))
}

async fn get_universe(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(universe_or_404(&state, id).await?))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct UniverseBody {
    name: String,
    #[serde(default)]
    description: String,
    /// The instruments, in order, each once.
    #[serde(default)]
    items: Vec<ItemBody>,
    /// Stored Hist Data datasets to add after `items`, by id.
    #[serde(default)]
    dataset_ids: Vec<Uuid>,
    /// The widest window the universe holds: a day or an RFC 3339 instant. No start = what is
    /// stored; no end = up to now.
    date_from: Option<String>,
    date_until: Option<String>,
}

async fn create_universe(State(state): State<AppState>, Json(b): Json<UniverseBody>) -> Result<Json<Value>, ApiError> {
    let name = required("name", &b.name)?;
    let window = (bound("date_from", b.date_from.as_deref())?, bound("date_until", b.date_until.as_deref())?);
    window_ok(window)?;
    let items = resolve_items(&state, &b.items, &b.dataset_ids).await?;
    let id = store::create_universe(&state.pool, name, b.description.trim(), window, &items).await?;
    Ok(Json(universe_or_404(&state, id).await?))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct UniversePatch {
    name: Option<String>,
    description: Option<String>,
    /// The whole ordered list of instruments (with `dataset_ids` after it, when given).
    items: Option<Vec<ItemBody>>,
    /// Stored Hist Data datasets, by id. Alone, it is the whole list.
    dataset_ids: Option<Vec<Uuid>>,
    /// A day or an RFC 3339 instant; an empty text removes the bound.
    date_from: Option<String>,
    date_until: Option<String>,
}

async fn update_universe(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<UniversePatch>,
) -> Result<Json<Value>, ApiError> {
    let name = non_empty("name", b.name.as_deref())?;
    let current = store::get_universe(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("universe not found"))?;
    let window = if b.date_from.is_some() || b.date_until.is_some() {
        let from = match b.date_from.as_deref() {
            Some(s) => bound("date_from", Some(s))?,
            None => current.date_from,
        };
        let until = match b.date_until.as_deref() {
            Some(s) => bound("date_until", Some(s))?,
            None => current.date_until,
        };
        window_ok((from, until))?;
        Some((from, until))
    } else {
        None
    };
    let items = if b.items.is_some() || b.dataset_ids.is_some() {
        Some(resolve_items(&state, b.items.as_deref().unwrap_or(&[]), b.dataset_ids.as_deref().unwrap_or(&[])).await?)
    } else {
        None
    };
    let patch = store::UniversePatch { name, description: b.description.as_deref().map(str::trim), window, items: items.as_deref() };
    if !store::update_universe(&state.pool, id, &patch).await? {
        return Err(ApiError::not_found("universe not found"));
    }
    Ok(Json(universe_or_404(&state, id).await?))
}

/// The same instruments and window under the name with a ` (copy)` suffix; attached to no study.
async fn duplicate_universe(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let u = store::get_universe(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("universe not found"))?;
    let base = lab::copy_base(&u.name);
    let taken: Vec<String> = store::list_universes(&state.pool).await?.into_iter().map(|x| x.name).collect();
    let name = lab::copy_title(base, &taken);
    let items: Vec<store::ItemInput> = store::universe_items(&state.pool, &[id])
        .await?
        .into_iter()
        .map(|i| store::ItemInput { provider: i.provider, asset_type: i.asset_type, ticker: i.ticker, timeframe: i.timeframe, connector_id: i.connector_id })
        .collect();
    let copy = store::create_universe(&state.pool, &name, &u.description, (u.date_from, u.date_until), &items).await?;
    Ok(Json(universe_or_404(&state, copy).await?))
}

/// Queue the Hist Data downloads a universe still needs: for each instrument, the part of the
/// universe's window its dataset does not hold. An instrument already downloading is left
/// alone; one whose last download failed is asked again. Answers the universe, `queued` (jobs)
/// and `errors` (instruments no download could be queued for).
async fn prepare_universe(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    use otw_store::histdata as hd;
    let u = store::get_universe(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("universe not found"))?;
    let now = time::OffsetDateTime::now_utc();
    let batch_id = Uuid::new_v4();
    let mut queued = 0usize;
    let mut errors: Vec<Value> = Vec::new();
    for (it, plan, _) in universe_plans(&state, &u).await? {
        let name = format!("{} {} ({})", it.ticker, it.timeframe, it.provider);
        let Some(from) = u.date_from.filter(|_| !plan.fetch.is_empty()) else {
            // Nothing to download. A reason without a window is one the user must act on.
            if let Some(e) = plan.error.filter(|_| plan.state != lab::prepare::State::Ready) {
                errors.push(json!({ "item_id": it.id, "name": name, "error": e }));
            }
            continue;
        };
        if let Err(e) = crate::histdata::validate_request(&it.provider, &it.asset_type, &it.timeframe) {
            errors.push(json!({ "item_id": it.id, "name": name, "error": e.to_string() }));
            continue;
        }
        // The item's own connector while it exists, else the provider's default one.
        let own = match it.connector_id {
            Some(c) => otw_store::connectors::get(&state.pool, c).await?.map(|c| c.id),
            None => None,
        };
        let connector_id = match own {
            Some(c) => Some(c),
            None => otw_store::connectors::default_for(&state.pool, &it.provider).await?.map(|c| c.id),
        };
        let dataset_id = hd::upsert_dataset(&state.pool, &it.provider, &it.asset_type, &it.ticker, &it.timeframe).await?;
        let mut jobs = Vec::new();
        for (a, b) in &plan.fetch {
            let job = hd::NewJob {
                dataset_id,
                connector_id,
                provider: &it.provider,
                asset_type: &it.asset_type,
                ticker: &it.ticker,
                timeframe: &it.timeframe,
                range_from: *a,
                range_to: *b,
                kind: "download",
                batch_id: Some(batch_id),
            };
            jobs.push(hd::enqueue_job(&state.pool, &job).await?);
        }
        queued += jobs.len();
        store::mark_fetch(&state.pool, it.id, from, u.date_until.map_or(now, |x| x.min(now)), &jobs).await?;
    }
    let mut v = universe_or_404(&state, id).await?;
    v["queued"] = json!(queued);
    v["errors"] = json!(errors);
    Ok(Json(v))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct FromDatasetsBody {
    name: String,
    /// Hist Data catalog ids, in order, each once.
    dataset_ids: Vec<Uuid>,
}

/// A universe made of these datasets, attached to the study (the Similar result's "add to a
/// universe").
async fn universe_from_datasets(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(b): Json<FromDatasetsBody>,
) -> Result<Json<Value>, ApiError> {
    let study = study_or_404(&state, id).await?;
    let name = required("name", &b.name)?;
    if b.dataset_ids.is_empty() {
        return Err(ApiError::bad_request("dataset_ids: pick at least one dataset"));
    }
    let items = resolve_items(&state, &[], &b.dataset_ids).await?;
    let uid = store::create_universe(&state.pool, name, "", (None, None), &items).await?;
    let mut ids = study.universe_ids.clone();
    ids.push(uid);
    let patch = StudyPatch { universe_ids: Some(&ids), ..Default::default() };
    store::update_study(&state.pool, study.id, &patch).await?;
    Ok(Json(universe_or_404(&state, uid).await?))
}

async fn delete_universe(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    if !store::delete_universe(&state.pool, id).await? {
        return Err(ApiError::not_found("universe not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── Actions and runs ─────────────────────────────────────────────────────────

async fn list_actions() -> Json<Value> {
    Json(json!(actions::catalog()))
}

async fn list_templates() -> Json<Value> {
    Json(json!(templates::list()))
}

/// A run as the API answers it: the row, `display` (its parameters and datasets by name), and
/// for a failed run what would fix it (`fix`). A finished result is completed as on write
/// (`lab::verdict::ensure`), so a run stored earlier reads the same. `light` drops the result.
pub(crate) async fn run_json(state: &AppState, r: &mut refs::Resolver, run: store::Run, light: bool) -> Value {
    let display = refs::display(state, r, &run.action_id, &run.params, &run.dataset_ids).await;
    let fix = run.result.as_ref().filter(|_| run.status == "error").and_then(|v| v.get("fix")).cloned();
    let intraday = r.intraday(&run.dataset_ids);
    let mut v = json!(run);
    if let Some(o) = v.as_object_mut() {
        if light {
            o.remove("result");
        } else if run.status == "done" {
            if let Some(result) = o.get_mut("result") {
                let params = run.params.as_object().cloned().unwrap_or_default();
                lab::verdict::ensure(&run.action_id, &params, result, intraday);
            }
        }
        o.insert("display".into(), display);
        o.insert("fix".into(), fix.unwrap_or(Value::Null));
    }
    v
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct RunsQuery {
    /// A batch of this study: answers its comparison instead of the run list.
    group_id: Option<Uuid>,
}

async fn list_runs(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<RunsQuery>,
) -> Result<Json<Value>, ApiError> {
    study_or_404(&state, id).await?;
    if let Some(group) = q.group_id {
        return Ok(Json(group_comparison(&state, group, Some(id)).await?));
    }
    let mut r = refs::Resolver::default();
    let mut out = Vec::new();
    for run in store::list_runs(&state.pool, id).await? {
        out.push(run_json(&state, &mut r, run, true).await);
    }
    Ok(Json(json!(out)))
}

/// Each dataset's name, `TICKER timeframe (provider)`.
async fn dataset_names(state: &AppState, ids: &[Uuid]) -> Result<std::collections::HashMap<Uuid, String>, ApiError> {
    Ok(store::datasets_by_ids(&state.pool, ids)
        .await?
        .into_iter()
        .map(|d| (d.id, format!("{} {} ({})", d.ticker, d.timeframe, d.provider)))
        .collect())
}

/// The table saved from a batch that still exists in the Editor.
async fn group_table(state: &AppState, group: Uuid) -> Result<Option<Uuid>, ApiError> {
    for l in store::group_links(&state.pool, group).await? {
        if let Ok(id) = l.object_id.parse::<Uuid>() {
            if otw_store::documents::get(&state.pool, id).await?.is_some_and(|d| d.kind == "database") {
                return Ok(Some(id));
            }
        }
    }
    Ok(None)
}

/// A batch's runs, its action, and its comparison, from its stored results. `study` narrows it
/// to one study.
async fn group_parts(state: &AppState, group: Uuid, study: Option<Uuid>) -> Result<(Vec<store::Run>, &'static Action, Value), ApiError> {
    let runs = store::group_runs(&state.pool, group).await?;
    let first = runs.first().filter(|r| study.is_none_or(|s| r.study_id == s)).ok_or_else(|| ApiError::not_found("run group not found"))?;
    let action = actions::find(&first.action_id).ok_or_else(|| ApiError::not_found("this group's action is no longer in the catalog"))?;
    let ids: Vec<Uuid> = runs.iter().flat_map(|r| r.dataset_ids.iter().copied()).collect();
    let names = dataset_names(state, &ids).await?;
    let mut c = batch::comparison(action, &runs, &names);
    c["study_id"] = json!(first.study_id);
    if c["intraday"].is_null() {
        let mut r = refs::Resolver::default();
        r.load_datasets(state, &ids).await;
        c["intraday"] = json!(r.intraday(&ids));
    }
    Ok((runs, action, c))
}

/// A batch's comparison with the table saved from it (`table_id`, null when none).
async fn group_comparison(state: &AppState, group: Uuid, study: Option<Uuid>) -> Result<Value, ApiError> {
    let (_, _, mut c) = group_parts(state, group, study).await?;
    c["table_id"] = json!(group_table(state, group).await?);
    Ok(c)
}

async fn get_group(State(state): State<AppState>, Path(group): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(group_comparison(&state, group, None).await?))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct GroupTableBody {
    /// The table's title.
    title: String,
}

/// Save a batch's comparison as a study table, once: the same writer as the batch's
/// `table_title`. A batch that already has its table is a 409 naming it.
async fn create_group_table(
    State(state): State<AppState>,
    Path(group): Path<Uuid>,
    caller: Option<axum::Extension<crate::internal_call::LabCaller>>,
    Json(b): Json<GroupTableBody>,
) -> Result<Json<Value>, ApiError> {
    let (actor, parent) = who(caller);
    let title = required("title", &b.title)?;
    let (runs, _, comparison) = group_parts(&state, group, None).await?;
    if let Some(t) = group_table(&state, group).await? {
        return Err(ApiError::conflict(&format!("this batch already has its table {t}: open it, or delete it in the Editor first")));
    }
    let study = runnable_study(&state, runs[0].study_id).await?;
    let table_id = comparison_table(&state, &study, group, &comparison, title, actor, parent).await?;
    Ok(Json(json!({ "table_id": table_id })))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ExportQuery {
    /// csv (the only format).
    format: Option<String>,
    /// all: every column; else the default ones.
    columns: Option<String>,
}

/// A batch's comparison as a CSV file, the values as a saved table holds them.
async fn export_group(
    State(state): State<AppState>,
    Path(group): Path<Uuid>,
    Query(q): Query<ExportQuery>,
) -> Result<axum::response::Response, ApiError> {
    use axum::response::IntoResponse;
    if !matches!(q.format.as_deref(), None | Some("csv")) {
        return Err(ApiError::bad_request("format is csv"));
    }
    let (runs, action, comparison) = group_parts(&state, group, None).await?;
    let all = q.columns.as_deref() == Some("all");
    let (headers, rows) = batch::sheet(&comparison, all);
    let text = batch::csv(&headers, &rows);
    let study = store::get_study(&state.pool, runs[0].study_id).await?.map(|s| s.code).unwrap_or_else(|| "lab".into());
    let name = format!("{study}-{}-{}.csv", action.id, &group.to_string()[..8]);
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (axum::http::header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\"")),
        ],
        text,
    )
        .into_response())
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct RunBody {
    action_id: String,
    #[serde(default)]
    dataset_ids: Vec<Uuid>,
    #[serde(default)]
    params: Map<String, Value>,
}

/// What the endpoint answered: its JSON on success, its error text otherwise.
fn outcome(answer: anyhow::Result<(StatusCode, String)>) -> Result<Value, String> {
    let (status, text) = answer.map_err(|e| format!("the action could not run: {e}"))?;
    let parsed = serde_json::from_str::<Value>(&text);
    if status.is_success() {
        return parsed.map_err(|_| "the action answered with something that is not JSON".to_string());
    }
    let message = parsed.ok().and_then(|v| v.get("error").and_then(Value::as_str).map(str::to_string));
    Err(message.unwrap_or_else(|| {
        let t = text.trim();
        if t.is_empty() { format!("the action failed ({status})") } else { t.chars().take(2000).collect() }
    }))
}

/// Record one run as started (with its parent and its batch). The run is not executed yet.
#[allow(clippy::too_many_arguments)]
async fn start(
    state: &AppState,
    study: &Study,
    action: &Action,
    dataset_ids: &[Uuid],
    params: &Map<String, Value>,
    actor: &'static str,
    parent: Option<Uuid>,
    group: Option<Uuid>,
) -> Result<Uuid, ApiError> {
    let run_id = store::start_run(&state.pool, study.id, action.id, actor, dataset_ids, &Value::Object(params.clone()), group).await?;
    if let Some(parent) = parent {
        otw_store::lab_agent::set_parent(&state.pool, run_id, parent).await?;
    }
    store::touch_study(&state.pool, study.id).await?;
    Ok(run_id)
}

/// A run ready to execute: its body, its parameters as stored, whether its bars are intraday.
struct Job {
    run_id: Uuid,
    body: Value,
    params: Map<String, Value>,
    intraday: Option<bool>,
    /// What the run is narrowed to, `None` when nothing.
    scope: RunScope,
}

/// Run a started run now, in its own task so it is closed even when the request is dropped
/// (timeout, tab closed): a row left `running` forever would be a lie. Returns once it is
/// closed. A finished result is completed (`lab::verdict::ensure`) before it is stored.
async fn execute(state: &AppState, study: &Study, action: &'static Action, job: Job, actor: &'static str) -> Result<(), ApiError> {
    let task_state = state.clone();
    let run_id = job.run_id;
    let cx = compute::RunCx { study_id: study.id, code: study.code.clone(), run_id, actor };
    let scope = job.scope.clone();
    let task = tokio::spawn(lab::scope::within(scope.clone(), async move {
        let result = match action.exec {
            Exec::Quant { endpoint, .. } => {
                outcome(crate::internal_call::call(&task_state, "POST", endpoint, Some(job.body)).await).map_err(|e| (e, None))
            }
            Exec::Lab => compute::run(&task_state, &cx, action.id, &job.body)
                .await
                .map_err(|e| (e.message, e.fix.map(|f| json!({ "fix": f })))),
        };
        let result = result.map(|mut v| {
            lab::verdict::ensure(action.id, &job.params, &mut v, job.intraday);
            // What the run was narrowed to, kept with its figures.
            if let (Some(s), Some(o)) = (&scope, v.as_object_mut()) {
                o.insert("scope".into(), s.record(action.id == "backtest"));
            }
            v
        });
        store::finish_run_with(&task_state.pool, run_id, result).await
    }));
    match task.await {
        Ok(done) => done?,
        Err(e) => {
            store::finish_run(&state.pool, run_id, Err(format!("the action stopped: {e}"))).await?;
        }
    }
    Ok(())
}

/// Who asks: an agent run calling for itself is the actor and the run's parent.
fn who(caller: Option<axum::Extension<crate::internal_call::LabCaller>>) -> (&'static str, Option<Uuid>) {
    match caller {
        Some(axum::Extension(c)) => (c.actor, Some(c.run_id)),
        None => (ACTOR_USER, None),
    }
}

async fn runnable_study(state: &AppState, id: Uuid) -> Result<Study, ApiError> {
    let study = study_or_404(state, id).await?;
    if study.status == "archived" {
        return Err(ApiError::conflict("this study is archived: unarchive it to run actions"));
    }
    Ok(study)
}

fn action_or_400(id: &str) -> Result<&'static Action, ApiError> {
    actions::find(id.trim()).ok_or_else(|| ApiError::bad_request(&format!("unknown action {}: pick one from GET /api/lab/actions", id.trim())))
}

/// The parameters as they are stored: normalised, names resolved to ids. A 400 names the
/// parameter.
async fn stored_params(state: &AppState, action: &Action, params: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut p = actions::normalize(action, params).map_err(|e| ApiError::bad_request(&e))?;
    refs::resolve_names(state, action, &mut p).await.map_err(|e| ApiError::bad_request(&e))?;
    Ok(p)
}

type RunScope = Option<std::sync::Arc<lab::scope::Scope>>;

/// A body and the checks a run passes before it is recorded, its window narrowed to the
/// study's run scope, or to the window of its universes where no date is set. Answers the
/// scope it runs under too, `None` when it narrows nothing.
async fn checked_body(
    state: &AppState,
    action: &Action,
    ids: &[Uuid],
    params: &Map<String, Value>,
    scope: &lab::scope::Scope,
    universes: &[store::Universe],
) -> Result<(Value, RunScope), ApiError> {
    let mut body = actions::build_body(action, ids, params).map_err(|e| ApiError::bad_request(&e))?;
    compute::precheck(state, action.id, &body).await.map_err(|e| ApiError::bad_request(&e))?;
    let scope = scope.clone().or_window(action, &body, window_of(universes, ids));
    scope.narrow(action, &mut body);
    Ok((body, (!scope.is_empty()).then(|| std::sync::Arc::new(scope))))
}

/// The study's run scope.
fn scope_of(study: &Study) -> Result<lab::scope::Scope, ApiError> {
    lab::scope::parse(&study.run_scope).map_err(|e| ApiError::bad_request(&e))
}

async fn universes_by_ids(state: &AppState, ids: &[Uuid]) -> Result<Vec<store::Universe>, ApiError> {
    let mut out = Vec::new();
    for id in ids {
        out.extend(store::get_universe(&state.pool, *id).await?);
    }
    Ok(out)
}

/// The window of the universes that hold any of these datasets: the widest one when several
/// do, a bound left open by one of them stays open.
fn window_of(universes: &[store::Universe], ids: &[Uuid]) -> (Option<time::OffsetDateTime>, Option<time::OffsetDateTime>) {
    let held: Vec<_> = universes.iter().filter(|u| u.dataset_ids.iter().any(|d| ids.contains(d))).collect();
    let from = held.iter().map(|u| u.date_from).collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().min());
    let until = held.iter().map(|u| u.date_until).collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().max());
    (from, until)
}

/// Whether the datasets' bars are intraday (`None` without a dataset).
async fn intraday_of(state: &AppState, ids: &[Uuid]) -> Option<bool> {
    let mut r = refs::Resolver::default();
    r.load_datasets(state, ids).await;
    r.intraday(ids)
}

/// Run one catalog action now and answer the finished run, done or error. A refusal before
/// the run starts (unknown action, wrong datasets, bad parameters, a strategy or a signal
/// that cannot run) records nothing.
async fn create_run(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<axum::Extension<crate::internal_call::LabCaller>>,
    Json(b): Json<RunBody>,
) -> Result<Json<Value>, ApiError> {
    let (actor, parent) = who(caller);
    let study = runnable_study(&state, id).await?;
    let action = action_or_400(&b.action_id)?;
    datasets_exist(&state, &b.dataset_ids).await?;
    let params = stored_params(&state, action, &b.params).await?;
    let scope = scope_of(&study)?;
    let universes = universes_by_ids(&state, &study.universe_ids).await?;
    let (body, scope) = checked_body(&state, action, &b.dataset_ids, &params, &scope, &universes).await?;
    let run_id = start(&state, &study, action, &b.dataset_ids, &params, actor, parent, None).await?;
    let intraday = intraday_of(&state, &b.dataset_ids).await;
    execute(&state, &study, action, Job { run_id, body, params, intraday, scope }, actor).await?;
    let run = store::get_run(&state.pool, run_id).await?.ok_or_else(|| ApiError::not_found("run not found"))?;
    Ok(Json(run_json(&state, &mut refs::Resolver::default(), run, false).await))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct BatchBody {
    /// An action of arity `one` (GET /api/lab/actions).
    action_id: String,
    /// The datasets, one run each, in this order. Or `universe_id`.
    #[serde(default)]
    dataset_ids: Vec<Uuid>,
    /// Any library universe in place of `dataset_ids`: its datasets, in its order. It is
    /// attached to the study when it is not already.
    universe_id: Option<Uuid>,
    /// The action's params, the same for every run.
    #[serde(default)]
    params: Map<String, Value>,
    /// When set, the comparison is also saved as a study table under this title.
    table_title: Option<String>,
}

/// One action of arity one over several datasets (or a universe's): one run each, at most a
/// few at once, all in one group. A dataset that fails gives an error run; the batch still
/// answers. A refusal before any run starts records nothing.
async fn create_batch(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<axum::Extension<crate::internal_call::LabCaller>>,
    Json(b): Json<BatchBody>,
) -> Result<Json<Value>, ApiError> {
    use futures::stream::{self, StreamExt};
    let (actor, parent) = who(caller);
    let study = runnable_study(&state, id).await?;
    let action = action_or_400(&b.action_id)?;
    if action.arity != actions::Arity::One {
        return Err(ApiError::bad_request(&format!(
            "a batch runs an action that takes one dataset; {} takes {} (run it once instead)",
            action.id,
            action.arity.as_str()
        )));
    }
    let dataset_ids = match (b.universe_id, b.dataset_ids.is_empty()) {
        (Some(_), false) => return Err(ApiError::bad_request("give dataset_ids or universe_id, not both")),
        (Some(u), true) => {
            let uni = store::get_universe(&state.pool, u).await?.ok_or_else(|| ApiError::bad_request(&format!("universe_id: no universe {u}")))?;
            // Every instrument must hold the universe's window: nothing runs on half of it.
            let plans = universe_plans(&state, &uni).await?;
            let late: Vec<String> = plans
                .iter()
                .filter(|(_, p, _)| p.state != lab::prepare::State::Ready)
                .map(|(i, p, _)| format!("{} {} ({})", i.ticker, i.timeframe, p.state.as_str()))
                .collect();
            if !late.is_empty() {
                return Err(ApiError::bad_request(&format!(
                    "universe {}: {} of {} instruments are not downloaded ({}): POST /api/lab/universes/{u}/prepare, wait for its downloads, then run again",
                    uni.name,
                    late.len(),
                    plans.len(),
                    late.iter().take(8).cloned().collect::<Vec<_>>().join(", ")
                )));
            }
            plans.iter().filter_map(|(i, _, _)| i.dataset_id).collect::<Vec<_>>()
        }
        (None, _) => b.dataset_ids.clone(),
    };
    if dataset_ids.is_empty() {
        return Err(ApiError::bad_request("dataset_ids: pick at least one dataset (or a universe_id that holds some)"));
    }
    if dataset_ids.len() > batch::MAX_DATASETS {
        return Err(ApiError::bad_request(&format!("dataset_ids: at most {} datasets per batch", batch::MAX_DATASETS)));
    }
    datasets_exist(&state, &dataset_ids).await?;
    let title = non_empty("table_title", b.table_title.as_deref())?.map(str::to_string);
    let params = stored_params(&state, action, &b.params).await?;
    let mut jobs = Vec::new();
    let scope = scope_of(&study)?;
    // Run on one universe: its window. On datasets: those of the study's universes.
    let universes = match b.universe_id {
        Some(u) => universes_by_ids(&state, &[u]).await?,
        None => universes_by_ids(&state, &study.universe_ids).await?,
    };
    for ds in &dataset_ids {
        jobs.push((*ds, checked_body(&state, action, &[*ds], &params, &scope, &universes).await?));
    }
    if let Some(u) = b.universe_id.filter(|u| !study.universe_ids.contains(u)) {
        let mut ids = study.universe_ids.clone();
        ids.push(u);
        let patch = store::StudyPatch { universe_ids: Some(&ids), ..Default::default() };
        store::update_study(&state.pool, study.id, &patch).await?;
    }
    // Every run recorded first, in the order asked (the comparison reads them back in it),
    // then run a few at a time.
    let group = Uuid::new_v4();
    let mut started = Vec::new();
    for (ds, (body, scope)) in jobs {
        let run_id = start(&state, &study, action, &[ds], &params, actor, parent, Some(group)).await?;
        let intraday = intraday_of(&state, &[ds]).await;
        started.push(Job { run_id, body, params: params.clone(), intraday, scope });
    }
    // In its own task, like a single run: a dropped request still closes every run.
    let (task_state, task_study) = (state.clone(), study.clone());
    let task = tokio::spawn(async move {
        let (state, study) = (&task_state, &task_study);
        stream::iter(started)
            .map(|job| async move { execute(state, study, action, job, actor).await })
            .buffer_unordered(batch::CONCURRENCY)
            .collect::<Vec<Result<(), ApiError>>>()
            .await
    });
    let results = task.await.map_err(|e| ApiError::internal(&format!("the batch stopped: {e}")))?;
    for r in results {
        r?;
    }
    let runs = store::group_runs(&state.pool, group).await?;
    let names = dataset_names(&state, &dataset_ids).await?;
    let mut comparison = batch::comparison(action, &runs, &names);
    if comparison["intraday"].is_null() {
        comparison["intraday"] = json!(intraday_of(&state, &dataset_ids).await);
    }
    let table_id = match title {
        Some(t) => Some(comparison_table(&state, &study, group, &comparison, &t, actor, parent).await?),
        None => None,
    };
    let mut r = refs::Resolver::default();
    let mut light = Vec::new();
    for run in runs {
        light.push(run_json(&state, &mut r, run, true).await);
    }
    comparison["table_id"] = json!(table_id);
    Ok(Json(json!({ "group_id": group, "runs": light, "comparison": comparison, "table_id": table_id, "universe_id": b.universe_id })))
}

/// A comparison saved as a study table: an asset column, then the comparison's default
/// columns, values rounded and typed (`batch::sheet`). Linked to the study and to its batch.
#[allow(clippy::too_many_arguments)]
async fn comparison_table(
    state: &AppState,
    study: &Study,
    group: Uuid,
    comparison: &Value,
    title: &str,
    by: &'static str,
    run_id: Option<Uuid>,
) -> Result<Uuid, ApiError> {
    let (table, link) = new_table(state, study, title, by, run_id).await?;
    store::set_link_group(&state.pool, link, group).await?;
    let pool = &state.pool;
    let (headers, rows) = batch::sheet(comparison, false);
    let mut cols = Vec::new();
    for (name, kind) in &headers {
        cols.push(otw_store::databases::add_column(pool, table, name, kind, &json!({})).await?.id);
    }
    for row in rows {
        let mut cells = Map::new();
        for (col, v) in cols.iter().zip(row) {
            if !v.is_null() {
                cells.insert(col.to_string(), v);
            }
        }
        otw_store::databases::add_row(pool, table, &Value::Object(cells)).await?;
    }
    Ok(table)
}

async fn get_run(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let run = store::get_run(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("run not found"))?;
    Ok(Json(run_json(&state, &mut refs::Resolver::default(), run, false).await))
}

async fn delete_run(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    if !store::delete_run(&state.pool, id).await? {
        return Err(ApiError::not_found("run not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── Tables ───────────────────────────────────────────────────────────────────

async fn list_tables(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let s = study_or_404(&state, id).await?;
    let tables = match s.editor_folder_id {
        Some(folder) if store::editor_folder_exists(&state.pool, folder).await? => {
            store::tables_in(&state.pool, folder).await?
        }
        _ => Vec::new(),
    };
    Ok(Json(json!(tables)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct TableBody {
    title: String,
}

/// An empty Editor database in the study's Editor folder, linked to the study.
async fn create_table(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<axum::Extension<crate::internal_call::LabCaller>>,
    Json(b): Json<TableBody>,
) -> Result<Json<Value>, ApiError> {
    let (by, run_id) = match caller {
        Some(axum::Extension(c)) => (c.actor, Some(c.run_id)),
        None => (ACTOR_USER, None),
    };
    let title = required("title", &b.title)?;
    let s = study_or_404(&state, id).await?;
    let (table, _) = new_table(&state, &s, title, by, run_id).await?;
    let doc = otw_store::documents::get(&state.pool, table).await?.ok_or_else(|| ApiError::not_found("table not found"))?;
    Ok(Json(json!({ "id": doc.id, "title": doc.title, "updated_at": json!(doc)["updated_at"] })))
}

/// An empty Editor database in the study's Editor folder, linked to the study with its
/// author and the run that made it: `(table id, link id)`.
async fn new_table(state: &AppState, s: &Study, title: &str, by: &str, run_id: Option<Uuid>) -> Result<(Uuid, Uuid), ApiError> {
    let folder = study_folder(state, s).await?;
    let doc = otw_store::documents::create(&state.pool, Some(folder), "database", title).await?;
    let link = store::NewLink {
        study_id: s.id,
        module: "editor",
        kind: "database",
        object_id: &doc.id.to_string(),
        label: title,
        temporary: false,
        created_by: by,
        run_id,
    };
    let l = store::register_link(&state.pool, &link).await?;
    Ok((doc.id, l.id))
}
