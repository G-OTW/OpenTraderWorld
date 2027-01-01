//! Lab: folders, studies, universes and the runs of catalog actions (migration 0221), the
//! links to other modules' objects and the pieces a study keeps (migration 0222).
//!
//! What an action *is* and how it runs lives in `otw-core` (`lab/`), which calls the existing
//! Quant endpoints. This module only stores rows. A study's Editor folder and a universe's
//! datasets belong to the Editor and Hist Data: they are referenced by id, never copied.

use anyhow::Context;
use serde::Serialize;
use serde_json::Value as JsonValue;
use sqlx::{AssertSqlSafe, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

// ── Folders ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Folder {
    pub id: Uuid,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub sort: i32,
}

pub async fn list_folders(pool: &PgPool) -> anyhow::Result<Vec<Folder>> {
    Ok(sqlx::query_as::<_, Folder>(
        "SELECT id, name, parent_id, sort FROM lab_folders ORDER BY sort, lower(name), created_at",
    )
    .fetch_all(pool)
    .await?)
}

pub async fn get_folder(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Folder>> {
    Ok(sqlx::query_as::<_, Folder>("SELECT id, name, parent_id, sort FROM lab_folders WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

/// A new folder goes last among its siblings.
pub async fn create_folder(pool: &PgPool, name: &str, parent_id: Option<Uuid>) -> anyhow::Result<Folder> {
    sqlx::query_as::<_, Folder>(
        "INSERT INTO lab_folders (name, parent_id, sort) \
         VALUES ($1, $2, (SELECT COALESCE(MAX(sort), -1) + 1 FROM lab_folders \
                          WHERE parent_id IS NOT DISTINCT FROM $2)) \
         RETURNING id, name, parent_id, sort",
    )
    .bind(name)
    .bind(parent_id)
    .fetch_one(pool)
    .await
    .context("creating lab folder")
}

/// `parent_id`: `None` leaves it, `Some(None)` moves the folder to the root.
pub async fn update_folder(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    parent_id: Option<Option<Uuid>>,
    sort: Option<i32>,
) -> anyhow::Result<Option<Folder>> {
    Ok(sqlx::query_as::<_, Folder>(
        "UPDATE lab_folders SET \
            name = COALESCE($2, name), \
            parent_id = CASE WHEN $3 THEN $4 ELSE parent_id END, \
            sort = COALESCE($5, sort), \
            updated_at = now() \
         WHERE id = $1 RETURNING id, name, parent_id, sort",
    )
    .bind(id)
    .bind(name)
    .bind(parent_id.is_some())
    .bind(parent_id.flatten())
    .bind(sort)
    .fetch_optional(pool)
    .await?)
}

/// True when `candidate` is `id` itself or sits anywhere under it: moving `id` there would
/// make a cycle.
pub async fn folder_is_within(pool: &PgPool, candidate: Uuid, id: Uuid) -> anyhow::Result<bool> {
    let row: (bool,) = sqlx::query_as(
        "WITH RECURSIVE up AS ( \
            SELECT id, parent_id FROM lab_folders WHERE id = $1 \
            UNION SELECT f.id, f.parent_id FROM lab_folders f JOIN up ON f.id = up.parent_id) \
         SELECT EXISTS (SELECT 1 FROM up WHERE id = $2)",
    )
    .bind(candidate)
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

/// Delete a folder; its sub-folders and studies move up to its parent. Nothing else goes.
pub async fn delete_folder(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let mut tx = pool.begin().await?;
    let parent: Option<(Option<Uuid>,)> = sqlx::query_as("SELECT parent_id FROM lab_folders WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((parent,)) = parent else {
        return Ok(false);
    };
    sqlx::query("UPDATE lab_folders SET parent_id = $2, updated_at = now() WHERE parent_id = $1")
        .bind(id)
        .bind(parent)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE lab_studies SET folder_id = $2 WHERE folder_id = $1")
        .bind(id)
        .bind(parent)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM lab_folders WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

// ── Studies ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Study {
    pub id: Uuid,
    pub code: String,
    pub title: String,
    pub question: String,
    pub context: String,
    pub folder_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub status: String,
    pub editor_folder_id: Option<Uuid>,
    pub universe_ids: Vec<Uuid>,
    /// The study's `Notes` page in its Editor folder, once its agent made it (migration 0223).
    pub notes_doc_id: Option<Uuid>,
    /// The study template it was started from, `None` for a blank study (migration 0224).
    pub template_id: Option<String>,
    /// What every run of the study is narrowed to (migration 0226): a window, sessions,
    /// weekdays, excluded dates. `{}` = nothing.
    pub run_scope: JsonValue,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

const STUDY_COLS: &str = "s.id, s.code, s.title, s.question, s.context, s.folder_id, s.tags, \
     s.status, s.editor_folder_id, \
     COALESCE((SELECT array_agg(u.universe_id ORDER BY u.position) FROM lab_study_universes u \
               WHERE u.study_id = s.id), '{}') AS universe_ids, \
     s.notes_doc_id, s.template_id, s.run_scope, s.created_at, s.updated_at";

/// List filter. `status` is `active`, `archived` or `None` for both.
#[derive(Default)]
pub struct StudyFilter<'a> {
    pub status: Option<&'a str>,
    pub folder_id: Option<Uuid>,
    pub tag: Option<&'a str>,
    pub q: Option<&'a str>,
}

/// Studies, last activity first.
pub async fn list_studies(pool: &PgPool, f: &StudyFilter<'_>) -> anyhow::Result<Vec<Study>> {
    let sql = format!(
        "SELECT {STUDY_COLS} FROM lab_studies s \
         WHERE ($1::text IS NULL OR s.status = $1) \
           AND ($2::uuid IS NULL OR s.folder_id = $2) \
           AND ($3::text IS NULL OR $3 = ANY(s.tags)) \
           AND ($4::text IS NULL OR strpos(lower(s.title || ' ' || s.code || ' ' || s.question), lower($4)) > 0) \
         ORDER BY s.updated_at DESC"
    );
    Ok(sqlx::query_as::<_, Study>(AssertSqlSafe(sql))
        .bind(f.status)
        .bind(f.folder_id)
        .bind(f.tag)
        .bind(f.q)
        .fetch_all(pool)
        .await?)
}

pub async fn get_study(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Study>> {
    let sql = format!("SELECT {STUDY_COLS} FROM lab_studies s WHERE s.id = $1");
    Ok(sqlx::query_as::<_, Study>(AssertSqlSafe(sql)).bind(id).fetch_optional(pool).await?)
}

/// Codes already taken that start with `prefix`, for picking a free suffix.
pub async fn codes_with_prefix(pool: &PgPool, prefix: &str) -> anyhow::Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT code FROM lab_studies WHERE starts_with(code, $1)")
        .bind(prefix)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

/// Titles already taken that start with `prefix`, for naming a copy.
pub async fn titles_with_prefix(pool: &PgPool, prefix: &str) -> anyhow::Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT title FROM lab_studies WHERE starts_with(title, $1)")
        .bind(prefix)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

pub struct StudyInput<'a> {
    pub code: &'a str,
    pub title: &'a str,
    pub question: &'a str,
    pub context: &'a str,
    pub folder_id: Option<Uuid>,
    pub tags: &'a [String],
    pub template_id: Option<&'a str>,
}

/// Insert a study and attach `universe_ids` in order.
pub async fn create_study(pool: &PgPool, s: &StudyInput<'_>, universe_ids: &[Uuid]) -> anyhow::Result<Uuid> {
    let mut tx = pool.begin().await?;
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO lab_studies (code, title, question, context, folder_id, tags, template_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(s.code)
    .bind(s.title)
    .bind(s.question)
    .bind(s.context)
    .bind(s.folder_id)
    .bind(s.tags)
    .bind(s.template_id)
    .fetch_one(&mut *tx)
    .await
    .context("creating lab study")?;
    write_study_universes(&mut tx, id, universe_ids).await?;
    tx.commit().await?;
    Ok(id)
}

async fn write_study_universes(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    study_id: Uuid,
    universe_ids: &[Uuid],
) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM lab_study_universes WHERE study_id = $1").bind(study_id).execute(&mut **tx).await?;
    sqlx::query(
        "INSERT INTO lab_study_universes (study_id, universe_id, position) \
         SELECT $1, u, (o - 1)::int FROM unnest($2::uuid[]) WITH ORDINALITY AS t(u, o)",
    )
    .bind(study_id)
    .bind(universe_ids)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[derive(Default)]
pub struct StudyPatch<'a> {
    pub title: Option<&'a str>,
    pub question: Option<&'a str>,
    pub context: Option<&'a str>,
    /// `Some(None)` files the study at the root.
    pub folder_id: Option<Option<Uuid>>,
    pub tags: Option<&'a [String]>,
    pub status: Option<&'a str>,
    pub universe_ids: Option<&'a [Uuid]>,
    pub run_scope: Option<&'a JsonValue>,
}

/// Apply a patch; `false` when no such study.
pub async fn update_study(pool: &PgPool, id: Uuid, p: &StudyPatch<'_>) -> anyhow::Result<bool> {
    let mut tx = pool.begin().await?;
    let res = sqlx::query(
        "UPDATE lab_studies SET \
            title = COALESCE($2, title), \
            question = COALESCE($3, question), \
            context = COALESCE($4, context), \
            folder_id = CASE WHEN $5 THEN $6 ELSE folder_id END, \
            tags = COALESCE($7, tags), \
            status = COALESCE($8, status), \
            run_scope = COALESCE($9, run_scope), \
            updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(p.title)
    .bind(p.question)
    .bind(p.context)
    .bind(p.folder_id.is_some())
    .bind(p.folder_id.flatten())
    .bind(p.tags)
    .bind(p.status)
    .bind(p.run_scope)
    .execute(&mut *tx)
    .await?;
    if res.rows_affected() == 0 {
        return Ok(false);
    }
    if let Some(ids) = p.universe_ids {
        write_study_universes(&mut tx, id, ids).await?;
    }
    tx.commit().await?;
    Ok(true)
}

pub async fn set_editor_folder(pool: &PgPool, id: Uuid, folder: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_studies SET editor_folder_id = $2 WHERE id = $1")
        .bind(id)
        .bind(folder)
        .execute(pool)
        .await?;
    Ok(())
}

/// Mark activity on a study (a run), so the list's "last activity" order follows it.
pub async fn touch_study(pool: &PgPool, id: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_studies SET updated_at = now() WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

/// Delete a study with its runs, universe links, object links and piece rows. Its Editor
/// folder, its temporary objects and its piece bytes are the caller's call.
pub async fn delete_study(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM lab_studies WHERE id = $1").bind(id).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

/// Distinct tags in use, sorted.
pub async fn tags(pool: &PgPool) -> anyhow::Result<Vec<String>> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT DISTINCT t FROM lab_studies, unnest(tags) AS t ORDER BY t").fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

// ── Universes ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Universe {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    /// The widest window the universe holds (migration 0226). No start = whatever is stored;
    /// no end = up to now.
    #[serde(with = "time::serde::rfc3339::option")]
    pub date_from: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub date_until: Option<OffsetDateTime>,
    /// The Hist Data datasets its instruments have today, in the user's order. An instrument
    /// never downloaded has none.
    pub dataset_ids: Vec<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// An item's dataset is found by its coordinates, never stored: a dataset deleted and
/// downloaded again is the same instrument.
const ITEM_DATASET: &str = "d.provider = i.provider AND d.asset_type = i.asset_type \
     AND d.ticker = i.ticker AND d.timeframe = i.timeframe";

fn universe_cols() -> String {
    format!(
        "u.id, u.name, u.description, u.date_from, u.date_until, \
         COALESCE((SELECT array_agg(d.id ORDER BY i.position) FROM lab_universe_items i \
                   JOIN histdata_datasets d ON {ITEM_DATASET} \
                   WHERE i.universe_id = u.id), '{{}}') AS dataset_ids, \
         u.created_at, u.updated_at"
    )
}

pub async fn list_universes(pool: &PgPool) -> anyhow::Result<Vec<Universe>> {
    let sql = format!("SELECT {} FROM lab_universes u ORDER BY lower(u.name), u.created_at", universe_cols());
    Ok(sqlx::query_as::<_, Universe>(AssertSqlSafe(sql)).fetch_all(pool).await?)
}

pub async fn get_universe(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Universe>> {
    let sql = format!("SELECT {} FROM lab_universes u WHERE u.id = $1", universe_cols());
    Ok(sqlx::query_as::<_, Universe>(AssertSqlSafe(sql)).bind(id).fetch_optional(pool).await?)
}

/// The ids among `ids` that name no universe.
pub async fn unknown_universes(pool: &PgPool, ids: &[Uuid]) -> anyhow::Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT x FROM unnest($1::uuid[]) AS x WHERE NOT EXISTS (SELECT 1 FROM lab_universes WHERE id = x)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

/// One instrument of a universe, with what Hist Data stores for it today.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct UniverseItem {
    pub id: Uuid,
    pub universe_id: Uuid,
    pub provider: String,
    pub asset_type: String,
    pub ticker: String,
    pub timeframe: String,
    pub connector_id: Option<Uuid>,
    /// The window the last download was asked for, and its jobs.
    #[serde(with = "time::serde::rfc3339::option")]
    pub fetched_from: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub fetched_until: Option<OffsetDateTime>,
    pub job_ids: Vec<Uuid>,
    pub dataset_id: Option<Uuid>,
    pub label: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub range_from: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub range_to: Option<OffsetDateTime>,
    pub bar_count: Option<i64>,
}

/// The items of these universes, each universe's in its order.
pub async fn universe_items(pool: &PgPool, universe_ids: &[Uuid]) -> anyhow::Result<Vec<UniverseItem>> {
    let sql = format!(
        "SELECT i.id, i.universe_id, i.provider, i.asset_type, i.ticker, i.timeframe, i.connector_id, \
                i.fetched_from, i.fetched_until, i.job_ids, d.id AS dataset_id, d.label, \
                d.range_from, d.range_to, d.bar_count \
         FROM lab_universe_items i LEFT JOIN histdata_datasets d ON {ITEM_DATASET} \
         WHERE i.universe_id = ANY($1) ORDER BY i.universe_id, i.position"
    );
    Ok(sqlx::query_as::<_, UniverseItem>(AssertSqlSafe(sql)).bind(universe_ids).fetch_all(pool).await?)
}

/// A download job as a universe reads it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ItemJob {
    pub id: Uuid,
    pub status: String,
    pub error: Option<String>,
    pub chunks_done: i32,
    pub chunks_total: i32,
}

pub async fn item_jobs(pool: &PgPool, ids: &[Uuid]) -> anyhow::Result<Vec<ItemJob>> {
    Ok(sqlx::query_as::<_, ItemJob>(
        "SELECT id, status, error, chunks_done, chunks_total FROM histdata_jobs WHERE id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?)
}

/// Record the window an item's download was queued for, and its jobs.
pub async fn mark_fetch(pool: &PgPool, item: Uuid, from: OffsetDateTime, until: OffsetDateTime, jobs: &[Uuid]) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_universe_items SET fetched_from = $2, fetched_until = $3, job_ids = $4 WHERE id = $1")
        .bind(item)
        .bind(from)
        .bind(until)
        .bind(jobs)
        .execute(pool)
        .await?;
    Ok(())
}

/// An instrument to put in a universe.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemInput {
    pub provider: String,
    pub asset_type: String,
    pub ticker: String,
    pub timeframe: String,
    pub connector_id: Option<Uuid>,
}

pub async fn create_universe(
    pool: &PgPool,
    name: &str,
    description: &str,
    window: (Option<OffsetDateTime>, Option<OffsetDateTime>),
    items: &[ItemInput],
) -> anyhow::Result<Uuid> {
    let mut tx = pool.begin().await?;
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO lab_universes (name, description, date_from, date_until) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(name)
    .bind(description)
    .bind(window.0)
    .bind(window.1)
    .fetch_one(&mut *tx)
    .await
    .context("creating lab universe")?;
    write_universe_items(&mut tx, id, items).await?;
    tx.commit().await?;
    Ok(id)
}

/// Replace a universe's list, order kept. An instrument that stays keeps what is known of its
/// last download.
async fn write_universe_items(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    universe_id: Uuid,
    items: &[ItemInput],
) -> anyhow::Result<()> {
    let col = |f: fn(&ItemInput) -> &String| items.iter().map(|i| f(i).clone()).collect::<Vec<String>>();
    let (providers, assets, tickers, tfs) = (col(|i| &i.provider), col(|i| &i.asset_type), col(|i| &i.ticker), col(|i| &i.timeframe));
    let connectors: Vec<Option<Uuid>> = items.iter().map(|i| i.connector_id).collect();
    sqlx::query(
        "DELETE FROM lab_universe_items i WHERE i.universe_id = $1 AND NOT EXISTS ( \
            SELECT 1 FROM unnest($2::text[], $3::text[], $4::text[], $5::text[]) AS t(p, a, k, f) \
            WHERE t.p = i.provider AND t.a = i.asset_type AND t.k = i.ticker AND t.f = i.timeframe)",
    )
    .bind(universe_id)
    .bind(&providers)
    .bind(&assets)
    .bind(&tickers)
    .bind(&tfs)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO lab_universe_items (universe_id, provider, asset_type, ticker, timeframe, connector_id, position) \
         SELECT $1, p, a, k, f, c, (o - 1)::int \
         FROM unnest($2::text[], $3::text[], $4::text[], $5::text[], $6::uuid[]) WITH ORDINALITY AS t(p, a, k, f, c, o) \
         ON CONFLICT (universe_id, provider, asset_type, ticker, timeframe) \
         DO UPDATE SET position = EXCLUDED.position, connector_id = EXCLUDED.connector_id",
    )
    .bind(universe_id)
    .bind(&providers)
    .bind(&assets)
    .bind(&tickers)
    .bind(&tfs)
    .bind(&connectors)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// A universe's changes. `window` replaces both bounds; `items` replaces the list.
#[derive(Default)]
pub struct UniversePatch<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub window: Option<(Option<OffsetDateTime>, Option<OffsetDateTime>)>,
    pub items: Option<&'a [ItemInput]>,
}

/// Patch a universe. `false` when no such universe.
pub async fn update_universe(pool: &PgPool, id: Uuid, p: &UniversePatch<'_>) -> anyhow::Result<bool> {
    let mut tx = pool.begin().await?;
    let res = sqlx::query(
        "UPDATE lab_universes SET name = COALESCE($2, name), description = COALESCE($3, description), \
            date_from = CASE WHEN $4 THEN $5 ELSE date_from END, \
            date_until = CASE WHEN $4 THEN $6 ELSE date_until END, \
            updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(p.name)
    .bind(p.description)
    .bind(p.window.is_some())
    .bind(p.window.and_then(|w| w.0))
    .bind(p.window.and_then(|w| w.1))
    .execute(&mut *tx)
    .await?;
    if res.rows_affected() == 0 {
        return Ok(false);
    }
    if let Some(items) = p.items {
        write_universe_items(&mut tx, id, items).await?;
    }
    tx.commit().await?;
    Ok(true)
}

/// Delete a universe; the studies it was attached to lose it.
pub async fn delete_universe(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM lab_universes WHERE id = $1").bind(id).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

/// What a universe shows of a Hist Data dataset, read where it lives.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct DatasetRef {
    pub id: Uuid,
    pub provider: String,
    pub asset_type: String,
    pub ticker: String,
    pub timeframe: String,
    pub label: Option<String>,
}

/// The datasets among `ids` that exist, in no particular order.
pub async fn datasets_by_ids(pool: &PgPool, ids: &[Uuid]) -> anyhow::Result<Vec<DatasetRef>> {
    Ok(sqlx::query_as::<_, DatasetRef>(
        "SELECT id, provider, asset_type, ticker, timeframe, label FROM histdata_datasets WHERE id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?)
}

// ── Runs ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Run {
    pub id: Uuid,
    pub study_id: Uuid,
    pub action_id: String,
    pub actor: String,
    pub dataset_ids: Vec<Uuid>,
    pub params: JsonValue,
    pub status: String,
    pub error: Option<String>,
    pub result: Option<JsonValue>,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
    pub duration_ms: Option<i64>,
    /// The batch the run belongs to (migration 0224), `None` for a run made alone.
    pub group_id: Option<Uuid>,
}

const RUN_COLS: &str = "id, study_id, action_id, actor, dataset_ids, params, status, error, result, \
     started_at, finished_at, duration_ms, group_id";
/// Same columns without the result, for lists.
const RUN_COLS_LIGHT: &str = "id, study_id, action_id, actor, dataset_ids, params, status, error, \
     NULL::jsonb AS result, started_at, finished_at, duration_ms, group_id";

/// Record a run as started, in a batch when `group_id` is given.
pub async fn start_run(
    pool: &PgPool,
    study_id: Uuid,
    action_id: &str,
    actor: &str,
    dataset_ids: &[Uuid],
    params: &JsonValue,
    group_id: Option<Uuid>,
) -> anyhow::Result<Uuid> {
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO lab_runs (study_id, action_id, actor, dataset_ids, params, group_id) \
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(study_id)
    .bind(action_id)
    .bind(actor)
    .bind(dataset_ids)
    .bind(params)
    .bind(group_id)
    .fetch_one(pool)
    .await
    .context("recording lab run")?;
    Ok(id)
}

/// Close a run: `Ok(result)` is done, `Err(message)` is an error.
pub async fn finish_run(pool: &PgPool, id: Uuid, outcome: Result<JsonValue, String>) -> anyhow::Result<()> {
    finish_run_with(pool, id, outcome.map_err(|e| (e, None))).await
}

/// Close a run; an error may keep a result of its own (what would fix it, `{"fix": ...}`).
pub async fn finish_run_with(pool: &PgPool, id: Uuid, outcome: Result<JsonValue, (String, Option<JsonValue>)>) -> anyhow::Result<()> {
    let (status, result, error) = match outcome {
        Ok(v) => ("done", Some(v), None),
        Err((e, detail)) => ("error", detail, Some(e)),
    };
    sqlx::query(
        "UPDATE lab_runs SET status = $2, result = $3, error = $4, finished_at = now(), \
         duration_ms = (EXTRACT(EPOCH FROM (now() - started_at)) * 1000)::bigint WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .bind(result)
    .bind(error)
    .execute(pool)
    .await
    .context("closing lab run")?;
    Ok(())
}

/// A study's runs, newest first, without their results.
pub async fn list_runs(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<Run>> {
    let sql = format!("SELECT {RUN_COLS_LIGHT} FROM lab_runs WHERE study_id = $1 ORDER BY started_at DESC");
    Ok(sqlx::query_as::<_, Run>(AssertSqlSafe(sql)).bind(study_id).fetch_all(pool).await?)
}

/// The runs of one batch, with their results, in the order they were started.
pub async fn group_runs(pool: &PgPool, group_id: Uuid) -> anyhow::Result<Vec<Run>> {
    let sql = format!("SELECT {RUN_COLS} FROM lab_runs WHERE group_id = $1 ORDER BY started_at, id");
    Ok(sqlx::query_as::<_, Run>(AssertSqlSafe(sql)).bind(group_id).fetch_all(pool).await?)
}

/// The ids of what sits directly in an Editor folder.
pub async fn editor_children(pool: &PgPool, folder: Uuid) -> anyhow::Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as("SELECT id FROM documents WHERE parent_id = $1").bind(folder).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

pub async fn get_run(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Run>> {
    let sql = format!("SELECT {RUN_COLS} FROM lab_runs WHERE id = $1");
    Ok(sqlx::query_as::<_, Run>(AssertSqlSafe(sql)).bind(id).fetch_optional(pool).await?)
}

pub async fn delete_run(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM lab_runs WHERE id = $1").bind(id).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

// ── Tables (Editor databases in a study's Editor folder) ─────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Table {
    pub id: Uuid,
    pub title: String,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// The Editor databases directly inside `folder`, in the Editor's own order.
pub async fn tables_in(pool: &PgPool, folder: Uuid) -> anyhow::Result<Vec<Table>> {
    Ok(sqlx::query_as::<_, Table>(
        "SELECT id, title, updated_at FROM documents \
         WHERE parent_id = $1 AND kind = 'database' ORDER BY position, created_at",
    )
    .bind(folder)
    .fetch_all(pool)
    .await?)
}

/// True when `id` is an Editor folder that still exists.
pub async fn editor_folder_exists(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let row: (bool,) = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM documents WHERE id = $1 AND kind = 'folder')")
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

// ── Links (migration 0222) ───────────────────────────────────────────────────

/// One object of another module a study created or consulted. What the object is called now,
/// whether it still exists and which page opens it are read from its module (`otw-core`,
/// `lab/links.rs`); `label` is only the name it had when linked.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Link {
    pub id: Uuid,
    pub study_id: Uuid,
    pub module: String,
    pub kind: String,
    pub object_id: String,
    pub label: String,
    pub temporary: bool,
    pub created_by: String,
    pub run_id: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

const LINK_COLS: &str = "id, study_id, module, kind, object_id, label, temporary, created_by, run_id, created_at";

/// A link to record. `created_by` is `user`, `agent` or `subagent`.
pub struct NewLink<'a> {
    pub study_id: Uuid,
    pub module: &'a str,
    pub kind: &'a str,
    pub object_id: &'a str,
    pub label: &'a str,
    pub temporary: bool,
    pub created_by: &'a str,
    pub run_id: Option<Uuid>,
}

/// Record that a study uses an object. Idempotent on (study, module, kind, object): linking the
/// same object again answers the link already there, unchanged but for a newer non-empty
/// label. An object first linked as consulted never becomes temporary this way.
pub async fn register_link(pool: &PgPool, l: &NewLink<'_>) -> anyhow::Result<Link> {
    let sql = format!(
        "INSERT INTO lab_links (study_id, module, kind, object_id, label, temporary, created_by, run_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         ON CONFLICT (study_id, module, kind, object_id) DO UPDATE SET \
            label = CASE WHEN EXCLUDED.label <> '' THEN EXCLUDED.label ELSE lab_links.label END \
         RETURNING {LINK_COLS}"
    );
    sqlx::query_as::<_, Link>(AssertSqlSafe(sql))
        .bind(l.study_id)
        .bind(l.module)
        .bind(l.kind)
        .bind(l.object_id)
        .bind(l.label)
        .bind(l.temporary)
        .bind(l.created_by)
        .bind(l.run_id)
        .fetch_one(pool)
        .await
        .context("recording lab link")
}

/// A study's links, oldest first. `temporary` narrows to one side; `run_id` to one run.
pub async fn list_links(
    pool: &PgPool,
    study_id: Uuid,
    temporary: Option<bool>,
    run_id: Option<Uuid>,
) -> anyhow::Result<Vec<Link>> {
    let sql = format!(
        "SELECT {LINK_COLS} FROM lab_links WHERE study_id = $1 \
           AND ($2::bool IS NULL OR temporary = $2) AND ($3::uuid IS NULL OR run_id = $3) \
         ORDER BY created_at, id"
    );
    Ok(sqlx::query_as::<_, Link>(AssertSqlSafe(sql))
        .bind(study_id)
        .bind(temporary)
        .bind(run_id)
        .fetch_all(pool)
        .await?)
}

/// Mark a link as the table saved from a batch (migration 0225).
pub async fn set_link_group(pool: &PgPool, link_id: Uuid, group_id: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_links SET group_id = $2 WHERE id = $1").bind(link_id).bind(group_id).execute(pool).await?;
    Ok(())
}

/// The table links saved from a batch, oldest first.
pub async fn group_links(pool: &PgPool, group_id: Uuid) -> anyhow::Result<Vec<Link>> {
    let sql = format!("SELECT {LINK_COLS} FROM lab_links WHERE group_id = $1 ORDER BY created_at, id");
    Ok(sqlx::query_as::<_, Link>(AssertSqlSafe(sql)).bind(group_id).fetch_all(pool).await?)
}

pub async fn get_link(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Link>> {
    let sql = format!("SELECT {LINK_COLS} FROM lab_links WHERE id = $1");
    Ok(sqlx::query_as::<_, Link>(AssertSqlSafe(sql)).bind(id).fetch_optional(pool).await?)
}

pub async fn delete_link(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM lab_links WHERE id = $1").bind(id).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

/// Promote: the object is the user's now. `label` is its name after the rename, when there was one.
pub async fn make_link_permanent(pool: &PgPool, id: Uuid, label: Option<&str>) -> anyhow::Result<Option<Link>> {
    let sql = format!(
        "UPDATE lab_links SET temporary = false, label = COALESCE($2, label) WHERE id = $1 RETURNING {LINK_COLS}"
    );
    Ok(sqlx::query_as::<_, Link>(AssertSqlSafe(sql)).bind(id).bind(label).fetch_optional(pool).await?)
}

// ── Pieces (migration 0222) ──────────────────────────────────────────────────

/// A file a study keeps. Its bytes are on disk (`lab/<study id>/<piece id>` under the upload
/// dir); `mime` is what the server sniffed from them.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Piece {
    pub id: Uuid,
    pub study_id: Uuid,
    pub run_id: Option<Uuid>,
    pub name: String,
    pub kind: String,
    pub mime: String,
    pub size: i64,
    pub source_url: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub fetched_at: Option<OffsetDateTime>,
    pub created_by: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

const PIECE_COLS: &str =
    "id, study_id, run_id, name, kind, mime, size, source_url, fetched_at, created_by, created_at";

/// A piece to record. The caller picks `id`, because the bytes are written under it first.
/// `kind` is `upload`, `web`, `export` or `script`; a `source_url` sets `fetched_at` to now.
pub struct NewPiece<'a> {
    pub id: Uuid,
    pub study_id: Uuid,
    pub run_id: Option<Uuid>,
    pub name: &'a str,
    pub kind: &'a str,
    pub mime: &'a str,
    pub size: i64,
    pub source_url: Option<&'a str>,
    pub created_by: &'a str,
}

pub async fn create_piece(pool: &PgPool, p: &NewPiece<'_>) -> anyhow::Result<Piece> {
    let sql = format!(
        "INSERT INTO lab_pieces (id, study_id, run_id, name, kind, mime, size, source_url, fetched_at, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CASE WHEN $8::text IS NULL THEN NULL ELSE now() END, $9) \
         RETURNING {PIECE_COLS}"
    );
    sqlx::query_as::<_, Piece>(AssertSqlSafe(sql))
        .bind(p.id)
        .bind(p.study_id)
        .bind(p.run_id)
        .bind(p.name)
        .bind(p.kind)
        .bind(p.mime)
        .bind(p.size)
        .bind(p.source_url)
        .bind(p.created_by)
        .fetch_one(pool)
        .await
        .context("recording lab piece")
}

/// A study's pieces, newest first.
pub async fn list_pieces(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<Piece>> {
    let sql = format!("SELECT {PIECE_COLS} FROM lab_pieces WHERE study_id = $1 ORDER BY created_at DESC, id");
    Ok(sqlx::query_as::<_, Piece>(AssertSqlSafe(sql)).bind(study_id).fetch_all(pool).await?)
}

pub async fn get_piece(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Piece>> {
    let sql = format!("SELECT {PIECE_COLS} FROM lab_pieces WHERE id = $1");
    Ok(sqlx::query_as::<_, Piece>(AssertSqlSafe(sql)).bind(id).fetch_optional(pool).await?)
}

pub async fn delete_piece(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM lab_pieces WHERE id = $1").bind(id).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

// ── Graph (read only, lot 4) ─────────────────────────────────────────────────

/// A run as the study graph reads it: the `lab_runs` row, its parent, and for an agent run
/// its role and what it was asked (`goal`, a sub-agent's `task`).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GraphRun {
    pub id: Uuid,
    pub action_id: String,
    pub actor: String,
    pub dataset_ids: Vec<Uuid>,
    pub status: String,
    pub started_at: OffsetDateTime,
    pub parent_run_id: Option<Uuid>,
    pub role: Option<String>,
    pub goal: Option<String>,
    pub task: Option<JsonValue>,
}

/// Every run of a study, oldest first.
pub async fn graph_runs(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<GraphRun>> {
    Ok(sqlx::query_as::<_, GraphRun>(
        "SELECT r.id, r.action_id, r.actor, r.dataset_ids, r.status, r.started_at, r.parent_run_id, \
                a.role, a.goal, a.task \
           FROM lab_runs r LEFT JOIN lab_agent_runs a ON a.run_id = r.id \
          WHERE r.study_id = $1 ORDER BY r.started_at, r.id",
    )
    .bind(study_id)
    .fetch_all(pool)
    .await?)
}

/// The stored agent events of a study that say a run read a piece or a table (a `tool`
/// event of `lab_piece_read` / `lab_table_read` that did not fail) or wrote the report (a
/// `notes` event of section `report`), oldest first: (run id, kind, data).
pub async fn graph_events(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<(Uuid, String, JsonValue)>> {
    Ok(sqlx::query_as(
        "SELECT e.run_id, e.kind, e.data FROM lab_agent_events e JOIN lab_runs r ON r.id = e.root_run_id \
          WHERE r.study_id = $1 \
            AND ((e.kind = 'tool' AND e.data->>'name' IN ('lab_piece_read', 'lab_table_read') \
                  AND NOT COALESCE((e.data->>'is_error')::boolean, false)) \
              OR (e.kind = 'notes' AND e.data->>'section' = 'report')) \
          ORDER BY e.id",
    )
    .bind(study_id)
    .fetch_all(pool)
    .await?)
}
