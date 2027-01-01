//! Small shared helpers for request types and handlers.

pub mod lenient_bool;
pub mod vocab;

use sqlx::PgPool;
use uuid::Uuid;

use crate::ApiError;

/// Refuse with a 404 when `table` holds no row `id`. For a handler listing what hangs off a
/// parent: an empty list would read as "nothing yet" when the id is simply wrong. `table` is
/// a literal from the handler, never request input.
pub(crate) async fn require_row(pool: &PgPool, table: &'static str, id: Uuid, missing: &str) -> Result<(), ApiError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE id = $1)");
    let found: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(anyhow::Error::from)?;
    if found { Ok(()) } else { Err(ApiError::not_found(missing)) }
}
