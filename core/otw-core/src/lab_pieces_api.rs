//! Lab API, pieces: the files a study keeps (uploads, web downloads, later exports).
//!
//! - `GET/POST           /api/lab/studies/{id}/pieces`        multipart field `file`
//! - `POST               /api/lab/studies/{id}/pieces/fetch`  `{url, name?}`, the server downloads it
//! - `GET                /api/lab/pieces/{id}/raw`            the bytes
//! - `DELETE             /api/lab/pieces/{id}`
//!
//! Bytes live under the upload dir in `lab/<study id>/<piece id>`, so a study's files are one
//! folder that goes with it. `mime` is sniffed from the bytes ([`link_preview::classify`]),
//! never taken from the sender. The download goes through the link preview's guarded fetch
//! (no internal address, every redirect re-checked, size and time caps).
//!
//! Security of `raw`: the bytes come back from the app's own origin, so nothing in them may
//! run as the app. Every answer carries `nosniff` and a `sandbox` CSP; only a raster image or
//! a PDF keeps its type, inline; any text (HTML and SVG included) is `text/plain`; anything
//! else is an `application/octet-stream` attachment. Same reasoning as `files.rs`.

use std::path::PathBuf;
use std::time::Duration;

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    Extension,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use otw_store::lab::{self as store, NewPiece, Piece};

use crate::files::{filename_param, safe_filename};
use crate::internal_call::LabCaller;
use crate::{link_preview, ApiError, AppState};

/// Setting: the largest piece, in MB.
const MAX_MB_KEY: &str = "lab_piece_max_mb";
const DEFAULT_MAX_MB: usize = 50;
const FETCH_TIMEOUT: Duration = Duration::from_secs(60);
const BY_USER: &str = "user";
/// The policy every raw answer carries: no script, no subresource, an opaque origin.
const RAW_CSP: &str = "sandbox; default-src 'none'";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/lab/studies/{id}/pieces",
            // The upload enforces the `lab_piece_max_mb` setting itself, while it reads.
            get(list_pieces).post(upload).layer(DefaultBodyLimit::disable()),
        )
        .route("/api/lab/studies/{id}/pieces/fetch", post(fetch))
        .route("/api/lab/studies/{id}/pieces/text", post(save_text))
        .route("/api/lab/pieces/{id}", axum::routing::delete(delete_piece))
        .route("/api/lab/pieces/{id}/raw", get(raw))
}

/// The folder a study's piece bytes live in.
fn study_dir(state: &AppState, study_id: Uuid) -> PathBuf {
    state.upload_dir.join("lab").join(study_id.to_string())
}

pub(crate) fn piece_path(state: &AppState, p: &Piece) -> PathBuf {
    study_dir(state, p.study_id).join(p.id.to_string())
}

/// Remove every piece byte of a study (its rows go with the study row).
pub(crate) async fn remove_study_bytes(state: &AppState, study_id: Uuid) -> Result<(), ApiError> {
    match tokio::fs::remove_dir_all(study_dir(state, study_id)).await {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(anyhow::anyhow!("removing the study's pieces: {e}").into())
        }
        _ => Ok(()),
    }
}

/// The `lab_piece_max_mb` setting in bytes, 50 MB when unset or not a positive number.
async fn max_bytes(state: &AppState) -> Result<usize, ApiError> {
    let mb = otw_store::settings::get(&state.pool, MAX_MB_KEY)
        .await?
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|mb| *mb > 0)
        .unwrap_or(DEFAULT_MAX_MB);
    Ok(mb.saturating_mul(1024 * 1024))
}

async fn study_exists(state: &AppState, id: Uuid) -> Result<(), ApiError> {
    store::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    Ok(())
}

/// Write a piece's bytes, then its row; the type is sniffed here. `kind` is `upload`, `web`,
/// `export` or `script`. The caller checked the study and the size.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn save_piece(
    state: &AppState,
    study_id: Uuid,
    run_id: Option<Uuid>,
    name: &str,
    kind: &str,
    created_by: &str,
    bytes: &[u8],
    source_url: Option<&str>,
) -> Result<Piece, ApiError> {
    let name = safe_filename(name);
    let mime = link_preview::classify(bytes, &name);
    let id = Uuid::new_v4();
    let dir = study_dir(state, study_id);
    tokio::fs::create_dir_all(&dir).await.map_err(|e| anyhow::anyhow!("creating the study's piece folder: {e}"))?;
    let path = dir.join(id.to_string());
    tokio::fs::write(&path, bytes).await.map_err(|e| anyhow::anyhow!("writing the piece: {e}"))?;
    let row = NewPiece {
        id,
        study_id,
        run_id,
        name: &name,
        kind,
        mime,
        size: bytes.len() as i64,
        source_url,
        created_by,
    };
    match store::create_piece(&state.pool, &row).await {
        Ok(p) => Ok(p),
        Err(e) => {
            let _ = tokio::fs::remove_file(&path).await;
            Err(e.into())
        }
    }
}

async fn list_pieces(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    Ok(Json(json!(store::list_pieces(&state.pool, id).await?)))
}

fn too_large(cap: usize) -> ApiError {
    ApiError::bad_request(&format!("that file is over the {} MB limit", cap / (1024 * 1024)))
}

/// One multipart field `file`, read up to the size setting.
async fn upload(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let cap = max_bytes(&state).await?;
    while let Some(mut field) =
        multipart.next_field().await.map_err(|e| ApiError::bad_request(&format!("malformed upload: {e}")))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let name = field.file_name().unwrap_or("file").to_string();
        let mut bytes = Vec::new();
        while let Some(chunk) =
            field.chunk().await.map_err(|e| ApiError::bad_request(&format!("reading upload: {e}")))?
        {
            if bytes.len() + chunk.len() > cap {
                return Err(too_large(cap));
            }
            bytes.extend_from_slice(&chunk);
        }
        if bytes.is_empty() {
            return Err(ApiError::bad_request("uploaded file is empty"));
        }
        let piece = save_piece(&state, id, None, &name, "upload", BY_USER, &bytes, None).await?;
        return Ok(Json(json!(piece)));
    }
    Err(ApiError::bad_request("no file field in upload"))
}

#[derive(Deserialize)]
struct FetchBody {
    url: String,
    name: Option<String>,
}

/// A name for a downloaded piece: the last segment of its URL's path, else its host.
fn name_from_url(url: &str) -> String {
    let Ok(u) = reqwest::Url::parse(url) else { return "download".to_string() };
    u.path_segments()
        .and_then(|mut s| s.rfind(|seg| !seg.is_empty()).map(str::to_string))
        .or_else(|| u.host_str().map(str::to_string))
        .unwrap_or_else(|| "download".to_string())
}

/// Who saves a piece and for which run: the user, or a Lab agent run calling for itself.
fn author(caller: Option<Extension<LabCaller>>) -> (&'static str, Option<Uuid>) {
    match caller {
        Some(Extension(c)) => (c.actor, Some(c.run_id)),
        None => (BY_USER, None),
    }
}

/// Download a URL into the study. `source_url` is where the bytes came from, after redirects.
async fn fetch(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<Extension<LabCaller>>,
    Json(b): Json<FetchBody>,
) -> Result<Json<Value>, ApiError> {
    let (by, run_id) = author(caller);
    study_exists(&state, id).await?;
    let cap = max_bytes(&state).await?;
    let got = link_preview::fetch(&b.url, cap, FETCH_TIMEOUT).await?;
    if got.bytes.is_empty() {
        return Err(ApiError::bad_gateway("the site answered with nothing"));
    }
    let name = match b.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => n.to_string(),
        None => name_from_url(&got.url),
    };
    let piece = save_piece(&state, id, run_id, &name, "web", by, &got.bytes, Some(&got.url)).await?;
    Ok(Json(json!(piece)))
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct TextBody {
    name: String,
    content: String,
}

/// A text piece written in place (kind `export`): the JSON twin of an upload, for the agent's
/// `lab_piece_save` and the page's "new text piece". The type is sniffed like any piece's.
async fn save_text(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    caller: Option<Extension<LabCaller>>,
    Json(b): Json<TextBody>,
) -> Result<Json<Value>, ApiError> {
    study_exists(&state, id).await?;
    let name = b.name.trim();
    if name.is_empty() {
        return Err(ApiError::bad_request("name is required"));
    }
    if b.content.is_empty() {
        return Err(ApiError::bad_request("content is empty"));
    }
    let cap = max_bytes(&state).await?;
    if b.content.len() > cap {
        return Err(too_large(cap));
    }
    let (by, run_id) = author(caller);
    let piece = save_piece(&state, id, run_id, name, "export", by, b.content.as_bytes(), None).await?;
    Ok(Json(json!(piece)))
}

/// Content type and disposition a piece is served with. Only a raster image or a PDF keeps its
/// type, inline. Text of any kind is plain text, so markup is shown, never rendered; the rest
/// is a download.
fn raw_headers(mime: &str, name: &str) -> (String, String) {
    const INLINE: [&str; 8] = [
        "image/png",
        "image/jpeg",
        "image/gif",
        "image/webp",
        "image/x-icon",
        "image/bmp",
        "image/avif",
        "application/pdf",
    ];
    if INLINE.contains(&mime) {
        (mime.to_string(), format!("inline; {}", filename_param(name)))
    } else if mime.starts_with("text/") || mime == "application/json" {
        ("text/plain; charset=utf-8".to_string(), format!("inline; {}", filename_param(name)))
    } else {
        ("application/octet-stream".to_string(), format!("attachment; {}", filename_param(name)))
    }
}

async fn raw(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Response, ApiError> {
    let piece = store::get_piece(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("piece not found"))?;
    let file = tokio::fs::File::open(piece_path(&state, &piece))
        .await
        .map_err(|_| ApiError::not_found("piece bytes missing"))?;
    let (content_type, disposition) = raw_headers(&piece.mime, &piece.name);
    let body = Body::from_stream(tokio_util::io::ReaderStream::new(file));
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CONTENT_DISPOSITION, disposition),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
            (header::CONTENT_SECURITY_POLICY, RAW_CSP.to_string()),
            (header::CACHE_CONTROL, "private, max-age=31536000, immutable".to_string()),
        ],
        body,
    )
        .into_response())
}

async fn delete_piece(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    let piece = store::get_piece(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("piece not found"))?;
    store::delete_piece(&state.pool, id).await?;
    match tokio::fs::remove_file(piece_path(&state, &piece)).await {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(anyhow::anyhow!("removing the piece's bytes: {e}").into());
        }
        _ => {}
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_images_and_pdf_keep_their_type() {
        let (t, d) = raw_headers("image/png", "chart.png");
        assert_eq!(t, "image/png");
        assert!(d.starts_with("inline; "));
        let (t, d) = raw_headers("application/pdf", "report.pdf");
        assert_eq!(t, "application/pdf");
        assert!(d.starts_with("inline; "));
        for mime in ["text/html", "text/xml", "text/markdown", "text/csv", "text/tab-separated-values", "text/plain", "application/json"] {
            let (t, d) = raw_headers(mime, "page.html");
            assert_eq!(t, "text/plain; charset=utf-8", "{mime}");
            assert!(d.starts_with("inline; "), "{mime}");
        }
        for mime in ["application/octet-stream", "image/svg+xml", "application/javascript"] {
            let (t, d) = raw_headers(mime, "x");
            assert_eq!(t, "application/octet-stream", "{mime}");
            assert!(d.starts_with("attachment; "), "{mime}");
        }
        assert!(!raw_headers("text/plain", "a\r\nb.txt").1.contains('\r'));
    }

    #[test]
    fn a_downloaded_piece_is_named_after_its_url() {
        assert_eq!(name_from_url("https://example.com/papers/vol.pdf"), "vol.pdf");
        assert_eq!(name_from_url("https://example.com/papers/"), "papers");
        assert_eq!(name_from_url("https://example.com/"), "example.com");
    }
}
