//! Lab API, links: the objects of other modules a study created or consulted.
//!
//! - `GET                /api/lab/link-kinds`                 the static registry (`crate::lab::links`)
//! - `GET/POST           /api/lab/studies/{id}/links`         `?temporary=true|false`
//! - `DELETE             /api/lab/links/{id}`                 `?delete_object=true` deletes a temporary object too
//! - `POST               /api/lab/links/{id}/promote`         temporary to normal, prefix dropped
//! - `POST               /api/lab/studies/{id}/cleanup`       every temporary object of the study, or of one run
//!
//! A link's name, `broken` flag and `url` are read from the object's module on every answer,
//! never stored. Nothing is deleted unless asked, and never an object the Lab only consulted.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use otw_store::lab as store;

use crate::lab::links;
use crate::{ApiError, AppState};

/// Who links an object through these routes.
const BY_USER: &str = "user";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/lab/link-kinds", get(link_kinds))
        .route("/api/lab/studies/{id}/links", get(list_links).post(create_link))
        .route("/api/lab/studies/{id}/cleanup", post(cleanup))
        .route("/api/lab/links/{id}", axum::routing::delete(delete_link))
        .route("/api/lab/links/{id}/promote", post(promote))
}

async fn study_exists(state: &AppState, id: Uuid) -> Result<(), ApiError> {
    store::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    Ok(())
}

async fn link_or_404(state: &AppState, id: Uuid) -> Result<store::Link, ApiError> {
    store::get_link(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("link not found"))
}

async fn link_kinds() -> Json<Value> {
    Json(json!(links::KINDS))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct LinksQuery {
    temporary: Option<bool>,
}

async fn list_links(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<LinksQuery>,
) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let mut out = Vec::new();
    for l in store::list_links(&state.pool, id, q.temporary, None).await? {
        out.push(links::resolve(&state, &l).await?);
    }
    Ok(Json(json!(out)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct LinkBody {
    module: String,
    kind: String,
    object_id: String,
    #[serde(default)]
    temporary: bool,
}

/// Link an existing object. Never renames it, whatever `temporary` says.
async fn create_link(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<axum::Extension<crate::internal_call::LabCaller>>,
    Json(b): Json<LinkBody>,
) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    // A Lab agent run linking for itself is the author, with its run.
    let (by, run_id) = match caller {
        Some(axum::Extension(c)) => (c.actor, Some(c.run_id)),
        None => (BY_USER, None),
    };
    let link =
        links::link_object(&state, id, b.module.trim(), b.kind.trim(), &b.object_id, b.temporary, by, run_id)
            .await?;
    Ok(Json(links::resolve(&state, &link).await?))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct DeleteLinkQuery {
    #[serde(default)]
    delete_object: bool,
}

async fn delete_link(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<DeleteLinkQuery>,
) -> Result<StatusCode, ApiError> {
    let link = link_or_404(&state, id).await?;
    if q.delete_object {
        links::delete_object(&state, &link).await?;
    } else {
        store::delete_link(&state.pool, id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// The object becomes the user's: no longer temporary, its `lab:<code>/` prefix dropped in its
/// module. A gone object or a kind the Lab cannot rename only loses the flag; a link already
/// normal is answered as is, its object untouched.
async fn promote(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let link = link_or_404(&state, id).await?;
    let mut label = None;
    if let Some(k) = links::find(&link.module, &link.kind).filter(|k| k.can_rename && link.temporary) {
        if let Some(name) = k.name(&state, &link.object_id).await? {
            let plain = links::strip_temp_prefix(&name).trim();
            if plain != name && !plain.is_empty() {
                k.rename(&state, &link.object_id, plain).await?;
                label = Some(plain.to_string());
            }
        }
    }
    let link = store::make_link_permanent(&state.pool, id, label.as_deref())
        .await?
        .ok_or_else(|| ApiError::not_found("link not found"))?;
    Ok(Json(links::resolve(&state, &link).await?))
}

#[derive(Deserialize, Default, schemars::JsonSchema)]
pub(crate) struct CleanupBody {
    run_id: Option<Uuid>,
}

async fn cleanup(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    body: Option<Json<CleanupBody>>,
) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let run_id = body.map(|Json(b)| b).unwrap_or_default().run_id;
    if let Some(run) = run_id {
        match store::get_run(&state.pool, run).await? {
            Some(r) if r.study_id == id => {}
            _ => return Err(ApiError::bad_request(&format!("run {run} is not a run of this study"))),
        }
    }
    Ok(Json(json!(links::cleanup(&state, id, run_id).await?)))
}
