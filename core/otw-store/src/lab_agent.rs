//! Lab, the agent of a study (migration 0223): a study's agent settings and pages, the agent
//! runs (a `lab_runs` row plus its `lab_agent_runs` row), their event feed, and their usage
//! read back from the agent messages of their conversations.
//!
//! How a run is driven lives in `otw-core` (`lab/agent/`); this module only stores rows.

use anyhow::Context;
use serde::Serialize;
use serde_json::Value as JsonValue;
use sqlx::{AssertSqlSafe, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

/// The action id of an agent run in `lab_runs`.
pub const AGENT_ACTION: &str = "agent";

// ── Study settings and pages ─────────────────────────────────────────────────

/// A study's agent settings as stored (`{}` when never set); `None` when no such study.
pub async fn agent_settings(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Option<JsonValue>> {
    let row: Option<(JsonValue,)> = sqlx::query_as("SELECT agent_settings FROM lab_studies WHERE id = $1")
        .bind(study_id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn set_agent_settings(pool: &PgPool, study_id: Uuid, settings: &JsonValue) -> anyhow::Result<bool> {
    let res = sqlx::query("UPDATE lab_studies SET agent_settings = $2, updated_at = now() WHERE id = $1")
        .bind(study_id)
        .bind(settings)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

/// The study's `Notes` and `Report` pages, as recorded.
pub async fn pages(pool: &PgPool, study_id: Uuid) -> anyhow::Result<(Option<Uuid>, Option<Uuid>)> {
    let row: Option<(Option<Uuid>, Option<Uuid>)> =
        sqlx::query_as("SELECT notes_doc_id, report_doc_id FROM lab_studies WHERE id = $1")
            .bind(study_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.unwrap_or((None, None)))
}

pub async fn set_notes_page(pool: &PgPool, study_id: Uuid, doc: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_studies SET notes_doc_id = $2 WHERE id = $1").bind(study_id).bind(doc).execute(pool).await?;
    Ok(())
}

pub async fn set_report_page(pool: &PgPool, study_id: Uuid, doc: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_studies SET report_doc_id = $2 WHERE id = $1").bind(study_id).bind(doc).execute(pool).await?;
    Ok(())
}

// ── Agent runs ───────────────────────────────────────────────────────────────

/// An agent run: its `lab_runs` row joined to its `lab_agent_runs` row.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AgentRun {
    pub id: Uuid,
    pub study_id: Uuid,
    pub actor: String,
    pub status: String,
    pub error: Option<String>,
    pub result: Option<JsonValue>,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
    pub parent_run_id: Option<Uuid>,
    pub root_run_id: Uuid,
    pub role: String,
    pub conversation_id: Uuid,
    pub goal: String,
    pub task: Option<JsonValue>,
    pub settings: JsonValue,
    pub rounds: i32,
    pub model: String,
    pub provider_id: Option<Uuid>,
}

const AGENT_RUN_COLS: &str = "r.id, r.study_id, r.actor, r.status, r.error, r.result, r.started_at, \
     r.finished_at, r.parent_run_id, a.root_run_id, a.role, a.conversation_id, a.goal, a.task, \
     a.settings, a.rounds, a.model, a.provider_id";

/// A new agent run to record.
pub struct NewAgentRun<'a> {
    pub study_id: Uuid,
    /// `agent` or `subagent`.
    pub actor: &'a str,
    /// `main` or `subagent`.
    pub role: &'a str,
    pub goal: &'a str,
    pub conversation_id: Uuid,
    pub settings: &'a JsonValue,
    pub parent_run_id: Option<Uuid>,
    /// The root of the tree; `None` makes the run its own root.
    pub root_run_id: Option<Uuid>,
}

/// Record an agent run as running; returns its id.
pub async fn create_agent_run(pool: &PgPool, r: &NewAgentRun<'_>) -> anyhow::Result<Uuid> {
    let mut tx = pool.begin().await?;
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO lab_runs (study_id, action_id, actor, params, parent_run_id) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(r.study_id)
    .bind(AGENT_ACTION)
    .bind(r.actor)
    .bind(serde_json::json!({ "goal": r.goal }))
    .bind(r.parent_run_id)
    .fetch_one(&mut *tx)
    .await
    .context("recording agent run")?;
    sqlx::query(
        "INSERT INTO lab_agent_runs (run_id, root_run_id, role, conversation_id, goal, settings) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(r.root_run_id.unwrap_or(id))
    .bind(r.role)
    .bind(r.conversation_id)
    .bind(r.goal)
    .bind(r.settings)
    .execute(&mut *tx)
    .await
    .context("recording agent run detail")?;
    tx.commit().await?;
    Ok(id)
}

pub async fn get_agent_run(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<AgentRun>> {
    let sql = format!("SELECT {AGENT_RUN_COLS} FROM lab_runs r JOIN lab_agent_runs a ON a.run_id = r.id WHERE r.id = $1");
    Ok(sqlx::query_as::<_, AgentRun>(AssertSqlSafe(sql)).bind(id).fetch_optional(pool).await?)
}

/// A study's main agent runs, newest first.
pub async fn list_main_runs(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<AgentRun>> {
    let sql = format!(
        "SELECT {AGENT_RUN_COLS} FROM lab_runs r JOIN lab_agent_runs a ON a.run_id = r.id \
         WHERE r.study_id = $1 AND a.role = 'main' ORDER BY r.started_at DESC"
    );
    Ok(sqlx::query_as::<_, AgentRun>(AssertSqlSafe(sql)).bind(study_id).fetch_all(pool).await?)
}

/// The agent runs started by `parent` (sub-agents), oldest first.
pub async fn child_runs(pool: &PgPool, parent: Uuid) -> anyhow::Result<Vec<AgentRun>> {
    let sql = format!(
        "SELECT {AGENT_RUN_COLS} FROM lab_runs r JOIN lab_agent_runs a ON a.run_id = r.id \
         WHERE r.parent_run_id = $1 ORDER BY r.started_at"
    );
    Ok(sqlx::query_as::<_, AgentRun>(AssertSqlSafe(sql)).bind(parent).fetch_all(pool).await?)
}

/// The study's main run that still holds the study's agent: running, paused or interrupted.
pub async fn open_main_run(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Option<Uuid>> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        "SELECT r.id FROM lab_runs r JOIN lab_agent_runs a ON a.run_id = r.id \
         WHERE r.study_id = $1 AND a.role = 'main' AND r.status IN ('running', 'paused', 'interrupted') \
         ORDER BY r.started_at DESC LIMIT 1",
    )
    .bind(study_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| r.0))
}

/// Set a run's status. A terminal status (`done`, `error`, `stopped`) stamps `finished_at`;
/// any other clears it. `result` and `error` are written as given.
pub async fn set_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    error: Option<&str>,
    result: Option<&JsonValue>,
) -> anyhow::Result<()> {
    let terminal = matches!(status, "done" | "error" | "stopped");
    sqlx::query(
        "UPDATE lab_runs SET status = $2, error = $3, result = COALESCE($4, result), \
            finished_at = CASE WHEN $5 THEN now() ELSE NULL END, \
            duration_ms = CASE WHEN $5 THEN (EXTRACT(EPOCH FROM (now() - started_at)) * 1000)::bigint ELSE NULL END \
         WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .bind(error)
    .bind(result)
    .bind(terminal)
    .execute(pool)
    .await
    .context("setting agent run status")?;
    sqlx::query("UPDATE lab_agent_runs SET updated_at = now() WHERE run_id = $1").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn set_rounds(pool: &PgPool, id: Uuid, rounds: i32) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_agent_runs SET rounds = $2, updated_at = now() WHERE run_id = $1")
        .bind(id)
        .bind(rounds)
        .execute(pool)
        .await?;
    Ok(())
}

/// The model and provider a segment resolved to, and the settings it started from.
pub async fn set_resolved(
    pool: &PgPool,
    id: Uuid,
    model: &str,
    provider_id: Option<Uuid>,
    settings: &JsonValue,
) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE lab_agent_runs SET model = $2, provider_id = $3, settings = $4, updated_at = now() \
         WHERE run_id = $1",
    )
    .bind(id)
    .bind(model)
    .bind(provider_id)
    .bind(settings)
    .execute(pool)
    .await?;
    Ok(())
}

/// Mark an action run as started by an agent run.
pub async fn set_parent(pool: &PgPool, run_id: Uuid, parent: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_runs SET parent_run_id = $2 WHERE id = $1").bind(run_id).bind(parent).execute(pool).await?;
    Ok(())
}

/// Record a sub-agent's task and the parent's tool call that spawned it.
pub async fn set_task(pool: &PgPool, id: Uuid, task: &JsonValue, spawn_tool_use_id: &str) -> anyhow::Result<()> {
    sqlx::query("UPDATE lab_agent_runs SET task = $2, spawn_tool_use_id = $3, updated_at = now() WHERE run_id = $1")
        .bind(id)
        .bind(task)
        .bind(spawn_tool_use_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// The sub-agent runs one tool call of `parent` spawned, oldest first.
pub async fn spawned_by(pool: &PgPool, parent: Uuid, spawn_tool_use_id: &str) -> anyhow::Result<Vec<AgentRun>> {
    let sql = format!(
        "SELECT {AGENT_RUN_COLS} FROM lab_runs r JOIN lab_agent_runs a ON a.run_id = r.id \
         WHERE r.parent_run_id = $1 AND a.spawn_tool_use_id = $2 ORDER BY r.started_at"
    );
    Ok(sqlx::query_as::<_, AgentRun>(AssertSqlSafe(sql)).bind(parent).bind(spawn_tool_use_id).fetch_all(pool).await?)
}

/// Stop the sub-agent runs of a root that are not finished (the root was stopped while it
/// had no task); returns their ids.
pub async fn stop_open_children(pool: &PgPool, root: Uuid) -> anyhow::Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "UPDATE lab_runs r SET status = 'stopped', finished_at = now(), \
             duration_ms = (EXTRACT(EPOCH FROM (now() - r.started_at)) * 1000)::bigint \
           FROM lab_agent_runs a \
          WHERE a.run_id = r.id AND a.root_run_id = $1 AND a.role = 'subagent' \
            AND r.status IN ('running', 'paused', 'interrupted') RETURNING r.id",
    )
    .bind(root)
    .fetch_all(pool)
    .await
    .context("stopping sub-agent runs")?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

// ── Code runs ────────────────────────────────────────────────────────────────

/// Close a code run (action `code`): `done` or `error`, with its result either way (the
/// script's output matters most when it failed).
pub async fn finish_code_run(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    error: Option<&str>,
    result: &JsonValue,
) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE lab_runs SET status = $2, error = $3, result = $4, finished_at = now(), \
         duration_ms = (EXTRACT(EPOCH FROM (now() - started_at)) * 1000)::bigint WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .bind(error)
    .bind(result)
    .execute(pool)
    .await
    .context("closing code run")?;
    Ok(())
}

/// After a restart: every agent run still `running` had its process die under it. They
/// become `interrupted`; returns `(run id, root run id)` of each.
pub async fn interrupt_running(pool: &PgPool) -> anyhow::Result<Vec<(Uuid, Uuid)>> {
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "UPDATE lab_runs r SET status = 'interrupted' FROM lab_agent_runs a \
         WHERE a.run_id = r.id AND r.status = 'running' RETURNING r.id, a.root_run_id",
    )
    .fetch_all(pool)
    .await
    .context("interrupting agent runs")?;
    Ok(rows)
}

/// The conversations of a study's agent runs (they are deleted with the study).
pub async fn study_conversations(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT a.conversation_id FROM lab_agent_runs a JOIN lab_runs r ON r.id = a.run_id WHERE r.study_id = $1",
    )
    .bind(study_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

/// Delete conversations by id (the agent runs that point at them go with them).
pub async fn delete_conversations(pool: &PgPool, ids: &[Uuid]) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM agent_conversations WHERE id = ANY($1) AND kind = 'lab'")
        .bind(ids)
        .execute(pool)
        .await?;
    Ok(())
}

// ── Events ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Event {
    pub id: i64,
    pub run_id: Uuid,
    pub kind: String,
    #[serde(rename = "at", with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub data: JsonValue,
}

/// Record one event under `root`; returns its id and time.
pub async fn insert_event(
    pool: &PgPool,
    root: Uuid,
    run: Uuid,
    kind: &str,
    data: &JsonValue,
) -> anyhow::Result<(i64, OffsetDateTime)> {
    sqlx::query_as(
        "INSERT INTO lab_agent_events (root_run_id, run_id, kind, data) VALUES ($1, $2, $3, $4) \
         RETURNING id, created_at",
    )
    .bind(root)
    .bind(run)
    .bind(kind)
    .bind(data)
    .fetch_one(pool)
    .await
    .context("recording agent event")
}

/// The events of a root run after `after`, oldest first, at most `limit`. `run` narrows them to
/// the events one run of the tree emitted (a sub-agent shown on its own).
pub async fn list_events(pool: &PgPool, root: Uuid, run: Option<Uuid>, after: i64, limit: i64) -> anyhow::Result<Vec<Event>> {
    Ok(sqlx::query_as::<_, Event>(
        "SELECT id, run_id, kind, created_at, data FROM lab_agent_events \
         WHERE root_run_id = $1 AND ($4::uuid IS NULL OR run_id = $4) AND id > $2 ORDER BY id LIMIT $3",
    )
    .bind(root)
    .bind(after)
    .bind(limit)
    .bind(run)
    .fetch_all(pool)
    .await?)
}

pub async fn last_event_id(pool: &PgPool, root: Uuid) -> anyhow::Result<Option<i64>> {
    let row: (Option<i64>,) = sqlx::query_as("SELECT MAX(id) FROM lab_agent_events WHERE root_run_id = $1")
        .bind(root)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

// ── Usage ────────────────────────────────────────────────────────────────────

/// What a set of billed turns cost. `cost_usd` only when the provider reported a price.
#[derive(Debug, Clone, Copy, Default, Serialize, sqlx::FromRow)]
pub struct Usage {
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub cost_usd: Option<f64>,
    pub requests: i64,
}

impl Usage {
    pub fn add(&mut self, o: &Usage) {
        self.input_tokens += o.input_tokens;
        self.output_tokens += o.output_tokens;
        self.cache_read_tokens += o.cache_read_tokens;
        self.cache_write_tokens += o.cache_write_tokens;
        self.requests += o.requests;
        if let Some(c) = o.cost_usd {
            self.cost_usd = Some(self.cost_usd.unwrap_or(0.0) + c);
        }
    }
}

const USAGE_SUMS: &str = "COALESCE(SUM(m.input_tokens), 0)::bigint AS input_tokens, \
     COALESCE(SUM(m.output_tokens), 0)::bigint AS output_tokens, \
     COALESCE(SUM(m.cache_read_tokens), 0)::bigint AS cache_read_tokens, \
     COALESCE(SUM(m.cache_write_tokens), 0)::bigint AS cache_write_tokens, \
     SUM(m.cost_usd) AS cost_usd, COUNT(m.id) AS requests";

/// One conversation's billed turns.
pub async fn conversation_usage(pool: &PgPool, conversation_id: Uuid) -> anyhow::Result<Usage> {
    let sql = format!("SELECT {USAGE_SUMS} FROM agent_messages m WHERE m.conversation_id = $1 AND m.role = 'assistant'");
    Ok(sqlx::query_as::<_, Usage>(AssertSqlSafe(sql)).bind(conversation_id).fetch_one(pool).await?)
}

/// A study's agent usage per run.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct RunUsage {
    pub run_id: Uuid,
    pub goal: String,
    pub role: String,
    /// A sub-agent's task title (`task.title`), `None` for a main run.
    pub task_title: Option<String>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub usage: Usage,
}

pub async fn study_usage_by_run(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<RunUsage>> {
    let sql = format!(
        "SELECT a.run_id, a.goal, a.role, a.task->>'title' AS task_title, {USAGE_SUMS} \
           FROM lab_agent_runs a JOIN lab_runs r ON r.id = a.run_id \
           LEFT JOIN agent_messages m ON m.conversation_id = a.conversation_id AND m.role = 'assistant' \
          WHERE r.study_id = $1 \
          GROUP BY a.run_id, a.goal, a.role, a.task->>'title', r.started_at ORDER BY r.started_at DESC"
    );
    Ok(sqlx::query_as::<_, RunUsage>(AssertSqlSafe(sql)).bind(study_id).fetch_all(pool).await?)
}

/// A study's agent usage per model.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ModelUsage {
    pub model: String,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub usage: Usage,
}

pub async fn study_usage_by_model(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Vec<ModelUsage>> {
    let sql = format!(
        "SELECT m.model, {USAGE_SUMS} \
           FROM lab_agent_runs a JOIN lab_runs r ON r.id = a.run_id \
           JOIN agent_messages m ON m.conversation_id = a.conversation_id AND m.role = 'assistant' \
          WHERE r.study_id = $1 GROUP BY m.model ORDER BY 3 DESC"
    );
    Ok(sqlx::query_as::<_, ModelUsage>(AssertSqlSafe(sql)).bind(study_id).fetch_all(pool).await?)
}

/// What the compactions of a study's runs cost, from their `compaction` events (the summary
/// call is not an agent message).
pub async fn study_summary_usage(pool: &PgPool, study_id: Uuid) -> anyhow::Result<Usage> {
    let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>, Option<f64>, i64) = sqlx::query_as(
        "SELECT SUM((e.data->'usage'->>'input_tokens')::bigint), SUM((e.data->'usage'->>'output_tokens')::bigint), \
                SUM((e.data->'usage'->>'cache_read_tokens')::bigint), SUM((e.data->'usage'->>'cache_write_tokens')::bigint), \
                SUM((e.data->'usage'->>'cost_usd')::float8), COUNT(*) \
           FROM lab_agent_events e JOIN lab_runs r ON r.id = e.root_run_id \
          WHERE r.study_id = $1 AND e.kind = 'compaction' AND e.data ? 'usage'",
    )
    .bind(study_id)
    .fetch_one(pool)
    .await?;
    Ok(Usage {
        input_tokens: row.0.unwrap_or(0),
        output_tokens: row.1.unwrap_or(0),
        cache_read_tokens: row.2.unwrap_or(0),
        cache_write_tokens: row.3.unwrap_or(0),
        cost_usd: row.4,
        requests: row.5,
    })
}
