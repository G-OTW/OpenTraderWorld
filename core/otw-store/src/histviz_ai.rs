//! Chart AI shortcuts: a saved prompt plus a strict output format, run from the chart against
//! an agent provider. Only the shortcut is stored here; a run persists nothing.

use anyhow::Context;
use serde::Serialize;
use sqlx::types::JsonValue;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AiShortcut {
    pub id: Uuid,
    pub name: String,
    pub prompt: String,
    /// `levels` | `points` | `ohlc` | `drawings`, mirrored by the table's check constraint.
    pub output_kind: String,
    /// Client drawing style (color, width, size, tool, tools), round tripped as given.
    pub style: JsonValue,
    /// How many of the newest stored bars a run sends.
    pub bars: i32,
    pub include_indicators: bool,
    /// None: the default agent's provider.
    pub provider_id: Option<Uuid>,
    /// Empty: the provider's default model.
    pub model: String,
    pub skill_id: Option<Uuid>,
    /// Inline instructions, used when no skill is linked.
    pub skill_text: String,
    /// Provider params merged over the default agent's.
    pub params: JsonValue,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

const COLS: &str = "id, name, prompt, output_kind, style, bars, include_indicators, provider_id, \
                    model, skill_id, skill_text, params, created_at, updated_at";

/// Everything a shortcut row holds, for a create or a full replace.
pub struct AiShortcutInput<'a> {
    pub name: &'a str,
    pub prompt: &'a str,
    pub output_kind: &'a str,
    pub style: &'a JsonValue,
    pub bars: i32,
    pub include_indicators: bool,
    pub provider_id: Option<Uuid>,
    pub model: &'a str,
    pub skill_id: Option<Uuid>,
    pub skill_text: &'a str,
    pub params: &'a JsonValue,
}

pub async fn list_shortcuts(pool: &PgPool) -> anyhow::Result<Vec<AiShortcut>> {
    let sql = format!("SELECT {COLS} FROM histviz_ai_shortcuts ORDER BY lower(name), created_at");
    sqlx::query_as::<_, AiShortcut>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing chart AI shortcuts")
}

pub async fn get_shortcut(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<AiShortcut>> {
    let sql = format!("SELECT {COLS} FROM histviz_ai_shortcuts WHERE id = $1");
    sqlx::query_as::<_, AiShortcut>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching chart AI shortcut")
}

pub async fn create_shortcut(pool: &PgPool, s: AiShortcutInput<'_>) -> anyhow::Result<AiShortcut> {
    let sql = format!(
        "INSERT INTO histviz_ai_shortcuts \
         (name, prompt, output_kind, style, bars, include_indicators, provider_id, model, \
          skill_id, skill_text, params) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING {COLS}"
    );
    sqlx::query_as::<_, AiShortcut>(sqlx::AssertSqlSafe(sql))
        .bind(s.name)
        .bind(s.prompt)
        .bind(s.output_kind)
        .bind(s.style)
        .bind(s.bars)
        .bind(s.include_indicators)
        .bind(s.provider_id)
        .bind(s.model)
        .bind(s.skill_id)
        .bind(s.skill_text)
        .bind(s.params)
        .fetch_one(pool)
        .await
        .context("creating chart AI shortcut")
}

/// Replace a shortcut. None when the id is unknown.
pub async fn update_shortcut(
    pool: &PgPool,
    id: Uuid,
    s: AiShortcutInput<'_>,
) -> anyhow::Result<Option<AiShortcut>> {
    let sql = format!(
        "UPDATE histviz_ai_shortcuts \
         SET name = $2, prompt = $3, output_kind = $4, style = $5, bars = $6, \
             include_indicators = $7, provider_id = $8, model = $9, skill_id = $10, \
             skill_text = $11, params = $12, updated_at = now() \
         WHERE id = $1 RETURNING {COLS}"
    );
    sqlx::query_as::<_, AiShortcut>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(s.name)
        .bind(s.prompt)
        .bind(s.output_kind)
        .bind(s.style)
        .bind(s.bars)
        .bind(s.include_indicators)
        .bind(s.provider_id)
        .bind(s.model)
        .bind(s.skill_id)
        .bind(s.skill_text)
        .bind(s.params)
        .fetch_optional(pool)
        .await
        .context("saving chart AI shortcut")
}

/// `false` when there was none.
pub async fn delete_shortcut(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM histviz_ai_shortcuts WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .context("deleting chart AI shortcut")?;
    Ok(res.rows_affected() > 0)
}
