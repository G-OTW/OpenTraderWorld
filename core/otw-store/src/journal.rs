//! Storage + analytics for the Trading Journal module.
//!
//! Trades carry typed reserved columns (side, prices, quantity, fees, leverage,
//! multiplier) so PnL and performance stats can be computed for every trade
//! regardless of which template logged it. Custom template fields live in
//! `journal_trades.fields` (JSONB). Categories group trades; per-category capital
//! events (beginning stack + refills) anchor the equity curve and return metrics.
//!
//! Single-user: no owner scoping (consistent with documents/databases/feeds).

use anyhow::Context;
use serde::{Deserialize, Serialize};
use sqlx::types::JsonValue;
use sqlx::AssertSqlSafe;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

/// Deserialize a present field into `Some(value)` (value may itself be null → `Some(None)`),
/// so a patch can tell "field omitted" (`None`) from "field set to null" (`Some(None)`).
fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

// ── Categories ───────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub color: Option<String>,
    pub description: Option<String>,
    pub position: f64,
    pub is_default: bool,
}

pub async fn list_categories(pool: &PgPool) -> anyhow::Result<Vec<Category>> {
    let rows = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, f64, bool)>(
        "SELECT id, name, color, description, position, is_default \
         FROM journal_categories ORDER BY position, created_at",
    )
    .fetch_all(pool)
    .await
    .context("listing journal categories")?;
    Ok(rows
        .into_iter()
        .map(|(id, name, color, description, position, is_default)| Category {
            id,
            name,
            color,
            description,
            position,
            is_default,
        })
        .collect())
}

pub async fn add_category(pool: &PgPool, name: &str, color: Option<&str>) -> anyhow::Result<Category> {
    let id = Uuid::new_v4();
    // Next position computed inside the INSERT so concurrent adds can't pick the same slot.
    let (position,): (f64,) = sqlx::query_as(
        "INSERT INTO journal_categories (id, name, color, position, is_default) \
         VALUES ($1, $2, $3, \
             (SELECT COALESCE(MAX(position), 0) + 1 FROM journal_categories), FALSE) \
         RETURNING position",
    )
    .bind(id)
    .bind(name)
    .bind(color)
    .fetch_one(pool)
    .await
    .context("inserting journal category")?;
    Ok(Category {
        id,
        name: name.to_string(),
        color: color.map(str::to_string),
        description: None,
        position,
        is_default: false,
    })
}

#[derive(Debug, Deserialize, Default, schemars::JsonSchema)]
pub struct CategoryPatch {
    pub name: Option<String>,
    pub color: Option<String>,
    pub description: Option<String>,
    pub position: Option<f64>,
}

pub async fn update_category(pool: &PgPool, id: Uuid, patch: &CategoryPatch) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE journal_categories SET \
            name = COALESCE($2, name), \
            color = COALESCE($3, color), \
            description = COALESCE($4, description), \
            position = COALESCE($5, position) \
         WHERE id = $1",
    )
    .bind(id)
    .bind(patch.name.as_deref())
    .bind(patch.color.as_deref())
    .bind(patch.description.as_deref())
    .bind(patch.position)
    .execute(pool)
    .await
    .context("updating journal category")?;
    Ok(res.rows_affected() > 0)
}

/// Delete a category. The default category is protected (caller checks `is_default`).
pub async fn delete_category(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_categories WHERE id = $1 AND NOT is_default")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

// ── Capital events ───────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct CapitalEvent {
    pub id: Uuid,
    pub category_id: Uuid,
    pub kind: String,
    pub amount: f64,
    pub currency: String,
    pub note: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
}

pub const CAPITAL_KINDS: [&str; 3] = ["initial", "refill", "withdrawal"];

pub async fn list_capital_events(
    pool: &PgPool,
    category_id: Uuid,
) -> anyhow::Result<Vec<CapitalEvent>> {
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, f64, String, Option<String>, OffsetDateTime)>(
        "SELECT id, category_id, kind, amount, currency, note, occurred_at \
         FROM journal_capital_events WHERE category_id = $1 ORDER BY occurred_at, created_at",
    )
    .bind(category_id)
    .fetch_all(pool)
    .await
    .context("listing capital events")?;
    Ok(rows
        .into_iter()
        .map(|(id, category_id, kind, amount, currency, note, occurred_at)| CapitalEvent {
            id,
            category_id,
            kind,
            amount,
            currency,
            note,
            occurred_at,
        })
        .collect())
}

pub async fn add_capital_event(
    pool: &PgPool,
    category_id: Uuid,
    kind: &str,
    amount: f64,
    currency: &str,
    note: Option<&str>,
    occurred_at: Option<OffsetDateTime>,
) -> anyhow::Result<CapitalEvent> {
    let id = Uuid::new_v4();
    let occurred_at = occurred_at.unwrap_or_else(OffsetDateTime::now_utc);
    sqlx::query(
        "INSERT INTO journal_capital_events (id, category_id, kind, amount, currency, note, occurred_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(category_id)
    .bind(kind)
    .bind(amount)
    .bind(currency)
    .bind(note)
    .bind(occurred_at)
    .execute(pool)
    .await
    .context("inserting capital event")?;
    Ok(CapitalEvent {
        id,
        category_id,
        kind: kind.to_string(),
        amount,
        currency: currency.to_string(),
        note: note.map(str::to_string),
        occurred_at,
    })
}

pub async fn delete_capital_event(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_capital_events WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

// ── Account costs ────────────────────────────────────────────────────────────

/// A cost or credit booked on the account rather than on a trade (margin interest,
/// currency conversion, financing). Signed: negative = cost, positive = credit.
#[derive(Debug, Serialize)]
pub struct AccountCost {
    pub id: Uuid,
    pub category_id: Uuid,
    pub kind: String,
    pub amount: f64,
    pub currency: String,
    pub note: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
}

pub const ACCOUNT_COST_KINDS: [&str; 4] = ["interest", "fx_conversion", "financing", "other"];

pub async fn list_account_costs(pool: &PgPool, category_id: Uuid) -> anyhow::Result<Vec<AccountCost>> {
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, f64, String, Option<String>, OffsetDateTime)>(
        "SELECT id, category_id, kind, amount, currency, note, occurred_at \
         FROM journal_account_costs WHERE category_id = $1 ORDER BY occurred_at, created_at",
    )
    .bind(category_id)
    .fetch_all(pool)
    .await
    .context("listing account costs")?;
    Ok(rows
        .into_iter()
        .map(|(id, category_id, kind, amount, currency, note, occurred_at)| AccountCost {
            id,
            category_id,
            kind,
            amount,
            currency,
            note,
            occurred_at,
        })
        .collect())
}

pub async fn add_account_cost(
    pool: &PgPool,
    category_id: Uuid,
    kind: &str,
    amount: f64,
    currency: &str,
    note: Option<&str>,
    occurred_at: Option<OffsetDateTime>,
) -> anyhow::Result<AccountCost> {
    let id = Uuid::new_v4();
    let occurred_at = occurred_at.unwrap_or_else(OffsetDateTime::now_utc);
    sqlx::query(
        "INSERT INTO journal_account_costs (id, category_id, kind, amount, currency, note, occurred_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(category_id)
    .bind(kind)
    .bind(amount)
    .bind(currency)
    .bind(note)
    .bind(occurred_at)
    .execute(pool)
    .await
    .context("inserting account cost")?;
    Ok(AccountCost {
        id,
        category_id,
        kind: kind.to_string(),
        amount,
        currency: currency.to_string(),
        note: note.map(str::to_string),
        occurred_at,
    })
}

pub async fn delete_account_cost(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_account_costs WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

// ── Strategies ───────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Strategy {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub signals: JsonValue,
    pub position: f64,
}

pub async fn list_strategies(pool: &PgPool) -> anyhow::Result<Vec<Strategy>> {
    let rows = sqlx::query_as::<_, (Uuid, String, Option<String>, JsonValue, f64)>(
        "SELECT id, name, description, signals, position \
         FROM journal_strategies ORDER BY position, created_at",
    )
    .fetch_all(pool)
    .await
    .context("listing strategies")?;
    Ok(rows
        .into_iter()
        .map(|(id, name, description, signals, position)| Strategy {
            id,
            name,
            description,
            signals,
            position,
        })
        .collect())
}

pub async fn add_strategy(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
    signals: &JsonValue,
) -> anyhow::Result<Strategy> {
    let id = Uuid::new_v4();
    let (position,): (f64,) = sqlx::query_as(
        "INSERT INTO journal_strategies (id, name, description, signals, position) \
         VALUES ($1, $2, $3, $4, \
             (SELECT COALESCE(MAX(position), 0) + 1 FROM journal_strategies)) \
         RETURNING position",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(signals)
    .fetch_one(pool)
    .await
    .context("inserting strategy")?;
    Ok(Strategy {
        id,
        name: name.to_string(),
        description: description.map(str::to_string),
        signals: signals.clone(),
        position,
    })
}

#[derive(Debug, Deserialize, Default, schemars::JsonSchema)]
pub struct StrategyPatch {
    pub name: Option<String>,
    pub description: Option<String>,
    pub signals: Option<JsonValue>,
    pub position: Option<f64>,
}

pub async fn update_strategy(pool: &PgPool, id: Uuid, patch: &StrategyPatch) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE journal_strategies SET \
            name = COALESCE($2, name), \
            description = COALESCE($3, description), \
            signals = COALESCE($4, signals), \
            position = COALESCE($5, position) \
         WHERE id = $1",
    )
    .bind(id)
    .bind(patch.name.as_deref())
    .bind(patch.description.as_deref())
    .bind(patch.signals.as_ref())
    .bind(patch.position)
    .execute(pool)
    .await
    .context("updating strategy")?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_strategy(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_strategies WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

// ── Templates ────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Template {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub fields: JsonValue,
    pub is_builtin: bool,
    pub position: f64,
    /// Pre-selected fee schedule when logging a trade from this template (overridable).
    pub default_fee_schedule_id: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

pub async fn list_templates(pool: &PgPool) -> anyhow::Result<Vec<Template>> {
    let rows = sqlx::query_as::<
        _,
        (Uuid, String, Option<String>, JsonValue, bool, f64, Option<Uuid>, OffsetDateTime),
    >(
        "SELECT id, name, description, fields, is_builtin, position, default_fee_schedule_id, \
            updated_at \
         FROM journal_templates ORDER BY position, created_at",
    )
    .fetch_all(pool)
    .await
    .context("listing templates")?;
    Ok(rows
        .into_iter()
        .map(
            |(id, name, description, fields, is_builtin, position, default_fee_schedule_id, updated_at)| {
                Template {
                    id,
                    name,
                    description,
                    fields,
                    is_builtin,
                    position,
                    default_fee_schedule_id,
                    updated_at,
                }
            },
        )
        .collect())
}

pub async fn add_template(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
    fields: &JsonValue,
    default_fee_schedule_id: Option<Uuid>,
) -> anyhow::Result<Template> {
    let id = Uuid::new_v4();
    let (position,): (f64,) = sqlx::query_as(
        "INSERT INTO journal_templates (id, name, description, fields, position, default_fee_schedule_id) \
         VALUES ($1, $2, $3, $4, \
             (SELECT COALESCE(MAX(position), 0) + 1 FROM journal_templates), $5) \
         RETURNING position",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(fields)
    .bind(default_fee_schedule_id)
    .fetch_one(pool)
    .await
    .context("inserting template")?;
    Ok(Template {
        id,
        name: name.to_string(),
        description: description.map(str::to_string),
        fields: fields.clone(),
        is_builtin: false,
        position,
        default_fee_schedule_id,
        updated_at: OffsetDateTime::now_utc(),
    })
}

#[derive(Debug, Deserialize, Default, schemars::JsonSchema)]
pub struct TemplatePatch {
    pub name: Option<String>,
    pub description: Option<String>,
    pub fields: Option<JsonValue>,
    pub position: Option<f64>,
    /// Present (even as null) clears/sets the default; absent leaves it unchanged.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub default_fee_schedule_id: Option<Option<Uuid>>,
}

pub async fn update_template(pool: &PgPool, id: Uuid, patch: &TemplatePatch) -> anyhow::Result<bool> {
    // default_fee_schedule_id uses a double-Option so the caller can distinguish "leave
    // unchanged" (None) from "set to NULL" (Some(None)).
    let (set_default, default_val) = match patch.default_fee_schedule_id {
        Some(v) => (true, v),
        None => (false, None),
    };
    let res = sqlx::query(
        "UPDATE journal_templates SET \
            name = COALESCE($2, name), \
            description = COALESCE($3, description), \
            fields = COALESCE($4, fields), \
            position = COALESCE($5, position), \
            default_fee_schedule_id = CASE WHEN $6 THEN $7 ELSE default_fee_schedule_id END, \
            updated_at = now() \
         WHERE id = $1 AND NOT is_builtin",
    )
    .bind(id)
    .bind(patch.name.as_deref())
    .bind(patch.description.as_deref())
    .bind(patch.fields.as_ref())
    .bind(patch.position)
    .bind(set_default)
    .bind(default_val)
    .execute(pool)
    .await
    .context("updating template")?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_template(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_templates WHERE id = $1 AND NOT is_builtin")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

// ── Fee schedules ────────────────────────────────────────────────────────────

/// A reusable fee template applied to a trade as a shortcut. `amount_kind` is "fixed"
/// (a currency amount) or "pct" (a percentage of notional). `per` is "lot"|"unit"|
/// "contract"|"trade". Applying it auto-computes the trade's fee (see `compute_fee`).
#[derive(Debug, Clone, Serialize)]
pub struct FeeSchedule {
    pub id: Uuid,
    pub name: String,
    pub amount: f64,
    pub amount_kind: String,
    pub per: String,
    pub currency: String,
    pub position: f64,
}

pub const FEE_AMOUNT_KINDS: [&str; 2] = ["fixed", "pct"];
pub const FEE_PER: [&str; 4] = ["lot", "unit", "contract", "trade"];

pub async fn list_fee_schedules(pool: &PgPool) -> anyhow::Result<Vec<FeeSchedule>> {
    let rows = sqlx::query_as::<_, (Uuid, String, f64, String, String, String, f64)>(
        "SELECT id, name, amount, amount_kind, per, currency, position \
         FROM journal_fee_schedules ORDER BY position, created_at",
    )
    .fetch_all(pool)
    .await
    .context("listing fee schedules")?;
    Ok(rows
        .into_iter()
        .map(|(id, name, amount, amount_kind, per, currency, position)| FeeSchedule {
            id,
            name,
            amount,
            amount_kind,
            per,
            currency,
            position,
        })
        .collect())
}

/// Fetch a single fee schedule by id (used to auto-fee triggered SL/TP brackets).
pub async fn get_fee_schedule(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<FeeSchedule>> {
    let row = sqlx::query_as::<_, (Uuid, String, f64, String, String, String, f64)>(
        "SELECT id, name, amount, amount_kind, per, currency, position \
         FROM journal_fee_schedules WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("fetching fee schedule")?;
    Ok(row.map(
        |(id, name, amount, amount_kind, per, currency, position)| FeeSchedule {
            id,
            name,
            amount,
            amount_kind,
            per,
            currency,
            position,
        },
    ))
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FeeScheduleInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub amount: f64,
    #[serde(default = "default_fee_kind")]
    pub amount_kind: String,
    #[serde(default = "default_fee_per")]
    pub per: String,
    #[serde(default = "default_currency")]
    pub currency: String,
}
fn default_fee_kind() -> String {
    "fixed".to_string()
}
fn default_fee_per() -> String {
    "trade".to_string()
}

pub async fn add_fee_schedule(pool: &PgPool, input: &FeeScheduleInput) -> anyhow::Result<FeeSchedule> {
    let id = Uuid::new_v4();
    let (position,): (f64,) = sqlx::query_as(
        "INSERT INTO journal_fee_schedules (id, name, amount, amount_kind, per, currency, position) \
         VALUES ($1, $2, $3, $4, $5, $6, \
             (SELECT COALESCE(MAX(position), 0) + 1 FROM journal_fee_schedules)) \
         RETURNING position",
    )
    .bind(id)
    .bind(&input.name)
    .bind(input.amount)
    .bind(&input.amount_kind)
    .bind(&input.per)
    .bind(&input.currency)
    .fetch_one(pool)
    .await
    .context("inserting fee schedule")?;
    Ok(FeeSchedule {
        id,
        name: input.name.clone(),
        amount: input.amount,
        amount_kind: input.amount_kind.clone(),
        per: input.per.clone(),
        currency: input.currency.clone(),
        position,
    })
}

#[derive(Debug, Deserialize, Default, schemars::JsonSchema)]
pub struct FeeSchedulePatch {
    pub name: Option<String>,
    pub amount: Option<f64>,
    pub amount_kind: Option<String>,
    pub per: Option<String>,
    pub currency: Option<String>,
    pub position: Option<f64>,
}

pub async fn update_fee_schedule(
    pool: &PgPool,
    id: Uuid,
    patch: &FeeSchedulePatch,
) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE journal_fee_schedules SET \
            name = COALESCE($2, name), \
            amount = COALESCE($3, amount), \
            amount_kind = COALESCE($4, amount_kind), \
            per = COALESCE($5, per), \
            currency = COALESCE($6, currency), \
            position = COALESCE($7, position), \
            updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(patch.name.as_deref())
    .bind(patch.amount)
    .bind(patch.amount_kind.as_deref())
    .bind(patch.per.as_deref())
    .bind(patch.currency.as_deref())
    .bind(patch.position)
    .execute(pool)
    .await
    .context("updating fee schedule")?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_fee_schedule(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_fee_schedules WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

/// Fee charged by a schedule for a trade of `qty` units at `avg_price`.
///
/// - `per == "trade"`: the amount is charged once (flat), regardless of size.
/// - otherwise (per lot/unit/contract): fixed → amount × qty; pct → amount% of notional
///   (avg_price × qty).
///
/// This is the single definition of the schedule math; the client mirrors it for the
/// live fee preview, and the user-entered `fees` on the trade is the stored value (so a
/// manual override always wins). Returns 0 when inputs are missing.
pub fn compute_fee(s: &FeeSchedule, qty: f64, avg_price: f64) -> f64 {
    let qty = qty.abs();
    let raw = match (s.per.as_str(), s.amount_kind.as_str()) {
        ("trade", "pct") => avg_price.abs() * qty * s.amount / 100.0,
        ("trade", _) => s.amount,
        (_, "pct") => avg_price.abs() * qty * s.amount / 100.0,
        (_, _) => s.amount * qty,
    };
    // Percentage fees keep 6 decimals; currency-amount fees keep 4. Both trim the
    // floating-point noise (e.g. 2.0000000000000004 → 2.0) so stored/shown fees match.
    let dp = if s.amount_kind == "pct" { 6 } else { 4 };
    round_dp(raw, dp)
}

/// Round `v` to `dp` decimal places (half-away-from-zero), stripping float noise.
pub fn round_dp(v: f64, dp: u32) -> f64 {
    if !v.is_finite() {
        return v;
    }
    let f = 10f64.powi(dp as i32);
    (v * f).round() / f
}

// ── Journal settings ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Settings {
    pub display_currency: String,
}

pub async fn get_settings(pool: &PgPool) -> anyhow::Result<Settings> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT display_currency FROM journal_settings WHERE id = TRUE")
            .fetch_optional(pool)
            .await
            .context("loading journal settings")?;
    Ok(Settings {
        display_currency: row.map(|r| r.0).unwrap_or_else(|| "USD".to_string()),
    })
}

pub async fn set_display_currency(pool: &PgPool, currency: &str) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO journal_settings (id, display_currency, updated_at) \
         VALUES (TRUE, $1, now()) \
         ON CONFLICT (id) DO UPDATE SET display_currency = $1, updated_at = now()",
    )
    .bind(currency)
    .execute(pool)
    .await
    .context("setting display currency")?;
    Ok(())
}

// ── Trades ───────────────────────────────────────────────────────────────────

pub const ASSET_CLASSES: [&str; 7] =
    ["stock", "option", "crypto", "etf", "future", "forex", "other"];

/// Supported currencies (12 majors). Stored as ISO-4217 codes; "couronne" maps to the
/// Nordic crowns (SEK/NOK/DKK). A future daily FX feed will convert between these.
pub const CURRENCIES: [&str; 12] = [
    "USD", "EUR", "GBP", "JPY", "CNY", "CHF", "CAD", "AUD", "HKD", "SEK", "NOK", "DKK",
];

/// What `quantity` counts on a trade; also selects which fee-schedule rates apply.
pub const UNIT_TYPES: [&str; 4] = ["lot", "unit", "contract", "share"];

/// A trade row. `net_pnl`/`gross_pnl` are computed on read (not stored) so edits to
/// price/qty/fees stay consistent. `None` when the trade is still open (no exit).
#[derive(Debug, Serialize)]
pub struct Trade {
    pub id: Uuid,
    pub category_id: Uuid,
    pub template_id: Option<Uuid>,
    pub strategy_id: Option<Uuid>,

    pub ticker: String,
    pub asset_class: String,
    pub exchange: Option<String>,
    pub side: String,
    pub currency: String,
    pub unit_type: String,
    pub fee_schedule_id: Option<Uuid>,

    #[serde(with = "time::serde::rfc3339::option")]
    pub entry_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub exit_at: Option<OffsetDateTime>,
    pub entry_price: Option<f64>,
    pub exit_price: Option<f64>,
    pub quantity: Option<f64>,
    pub fees: f64,
    pub leverage: f64,
    pub multiplier: f64,

    pub signal_name: Option<String>,
    pub feedback: Option<String>,
    pub images: JsonValue,
    pub fields: JsonValue,

    // Multi-leg position (when `advanced`). Legs carry their own price/qty/date/fees so
    // a FIFO tax report is derivable; `cost_basis_method` selects journal display.
    pub advanced: bool,
    pub cost_basis_method: String,
    pub entries: JsonValue,
    pub exits: JsonValue,
    pub brackets: JsonValue,

    /// Planned stop for a simple trade (advanced trades carry SL brackets instead).
    /// Feeds the risk-per-trade figure and the R-multiple.
    pub stop_price: Option<f64>,
    /// Ids of the tags attached to this trade. Filled by the list/get read path.
    pub tags: Vec<Uuid>,

    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Last write to the row. The market-data enrichment compares it against its own
    /// `computed_at` to know which measurements a re-run actually has to redo.
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,

    // Computed:
    pub gross_pnl: Option<f64>,
    pub net_pnl: Option<f64>,
    /// Average entry price across entry legs (or the flat entry in simple mode).
    pub avg_entry: Option<f64>,
    /// Total quantity still open (entry qty − exit qty); > 0 means partially open.
    pub open_qty: f64,
}

/// One entry or exit fill. `at`/`fees`/`signal` optional; `qty` is positive size.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Leg {
    #[serde(default)]
    pub id: String,
    pub price: f64,
    pub qty: f64,
    /// RFC3339 timestamp.
    #[serde(default, with = "time::serde::rfc3339::option")]
    #[schemars(with = "Option<String>")]
    pub at: Option<OffsetDateTime>,
    #[serde(default)]
    pub fees: f64,
    #[serde(default)]
    pub signal: Option<String>,
}

/// A planned stop-loss / take-profit. No signal (not signal-driven). When `triggered`
/// the API folds it into an exit leg so PnL has a single source of truth.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Bracket {
    #[serde(default)]
    pub id: String,
    /// "sl" | "tp"
    pub kind: String,
    pub price: f64,
    #[serde(default)]
    pub qty: Option<f64>,
    /// RFC3339 timestamp.
    #[serde(default, with = "time::serde::rfc3339::option")]
    #[schemars(with = "Option<String>")]
    pub at: Option<OffsetDateTime>,
    #[serde(default)]
    pub triggered: bool,
    #[serde(default)]
    pub note: Option<String>,
}

/// The stored trade columns. sqlx tuples cap at 16 elements (we have more), so we
/// derive `FromRow` on a struct and convert into the `Trade` API type, computing PnL.
#[derive(sqlx::FromRow)]
struct TradeRow {
    id: Uuid,
    category_id: Uuid,
    template_id: Option<Uuid>,
    strategy_id: Option<Uuid>,
    ticker: String,
    asset_class: String,
    exchange: Option<String>,
    side: String,
    currency: String,
    unit_type: String,
    fee_schedule_id: Option<Uuid>,
    entry_at: Option<OffsetDateTime>,
    exit_at: Option<OffsetDateTime>,
    entry_price: Option<f64>,
    exit_price: Option<f64>,
    quantity: Option<f64>,
    fees: f64,
    leverage: f64,
    multiplier: f64,
    signal_name: Option<String>,
    feedback: Option<String>,
    images: JsonValue,
    fields: JsonValue,
    advanced: bool,
    cost_basis_method: String,
    entries: JsonValue,
    exits: JsonValue,
    brackets: JsonValue,
    stop_price: Option<f64>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

const TRADE_COLUMNS: &str = "id, category_id, template_id, strategy_id, ticker, asset_class, \
    exchange, side, currency, unit_type, fee_schedule_id, entry_at, exit_at, entry_price, \
    exit_price, quantity, fees, leverage, multiplier, signal_name, feedback, images, fields, \
    advanced, cost_basis_method, entries, exits, brackets, stop_price, created_at, updated_at";

fn row_to_trade(r: TradeRow) -> Trade {
    // Normalize to entry/exit legs: advanced trades use the JSON arrays; simple trades
    // synthesize one leg each from the flat fields, so PnL has a single code path.
    let (entries, exits) = if r.advanced {
        (
            serde_json::from_value::<Vec<Leg>>(r.entries.clone()).unwrap_or_default(),
            serde_json::from_value::<Vec<Leg>>(r.exits.clone()).unwrap_or_default(),
        )
    } else {
        let entry = match (r.entry_price, r.quantity) {
            (Some(price), Some(qty)) => vec![Leg {
                id: String::new(),
                price,
                qty,
                at: r.entry_at,
                fees: 0.0,
                signal: None,
            }],
            _ => vec![],
        };
        let exit = match (r.exit_price, r.quantity) {
            (Some(price), Some(qty)) => vec![Leg {
                id: String::new(),
                price,
                qty,
                at: r.exit_at,
                fees: 0.0,
                signal: None,
            }],
            _ => vec![],
        };
        (entry, exit)
    };

    let pnl = compute_pnl(&r.side, &r.cost_basis_method, &entries, &exits, r.multiplier, r.fees);

    Trade {
        id: r.id,
        category_id: r.category_id,
        template_id: r.template_id,
        strategy_id: r.strategy_id,
        ticker: r.ticker,
        asset_class: r.asset_class,
        exchange: r.exchange,
        side: r.side,
        currency: r.currency,
        unit_type: r.unit_type,
        fee_schedule_id: r.fee_schedule_id,
        entry_at: r.entry_at,
        exit_at: r.exit_at,
        entry_price: r.entry_price,
        exit_price: r.exit_price,
        quantity: r.quantity,
        fees: r.fees,
        leverage: r.leverage,
        multiplier: r.multiplier,
        signal_name: r.signal_name,
        feedback: r.feedback,
        images: r.images,
        fields: r.fields,
        advanced: r.advanced,
        cost_basis_method: r.cost_basis_method,
        entries: r.entries,
        exits: r.exits,
        brackets: r.brackets,
        stop_price: r.stop_price,
        tags: Vec::new(),
        created_at: r.created_at,
        updated_at: r.updated_at,
        gross_pnl: pnl.gross,
        net_pnl: pnl.net,
        avg_entry: pnl.avg_entry,
        open_qty: pnl.open_qty,
    }
}

struct PnlResult {
    gross: Option<f64>,
    net: Option<f64>,
    avg_entry: Option<f64>,
    open_qty: f64,
}

/// PnL of a trade that is not stored yet (import preview). Runs the same leg synthesis
/// and math as the read path, so what the preview shows is exactly what the journal
/// will compute once the trade is committed.
#[derive(Debug, Serialize)]
pub struct PnlPreview {
    pub gross_pnl: Option<f64>,
    pub net_pnl: Option<f64>,
    pub avg_entry: Option<f64>,
    pub avg_exit: Option<f64>,
    pub open_qty: f64,
    pub entry_qty: f64,
}

pub fn preview_pnl(input: &TradeInput) -> PnlPreview {
    // Mirror row_to_trade: advanced trades use their legs, simple trades synthesize one
    // leg per side from the flat price/quantity fields.
    let (entries, exits) = if input.advanced {
        (input.entries.clone(), input.exits.clone())
    } else {
        let leg = |price: Option<f64>, at: Option<OffsetDateTime>| match (price, input.quantity) {
            (Some(price), Some(qty)) => vec![Leg {
                id: String::new(),
                price,
                qty,
                at,
                fees: 0.0,
                signal: None,
            }],
            _ => vec![],
        };
        (
            leg(input.entry_price, input.entry_at),
            leg(input.exit_price, input.exit_at),
        )
    };
    let pnl = compute_pnl(
        &input.side,
        &input.cost_basis_method,
        &entries,
        &exits,
        input.multiplier,
        input.fees,
    );
    let exit_qty: f64 = exits.iter().map(|l| l.qty).sum();
    let avg_exit = if exit_qty > 0.0 {
        Some(exits.iter().map(|l| l.price * l.qty).sum::<f64>() / exit_qty)
    } else {
        None
    };
    PnlPreview {
        gross_pnl: pnl.gross,
        net_pnl: pnl.net,
        avg_entry: pnl.avg_entry,
        avg_exit,
        open_qty: pnl.open_qty,
        entry_qty: entries.iter().map(|l| l.qty).sum(),
    }
}

/// Realized PnL over entry/exit legs, using the trade's cost-basis method.
///
/// - `avg` (default): avg_entry = Σ(price·qty)/Σ(qty); each exit realizes
///   (exit−avg_entry)·qty·mult·dir.
/// - `fifo`: each exit consumes the oldest remaining entry quantity in leg order;
///   each matched slice realizes (exit−entry)·qty·mult·dir. `avg_entry` is still
///   reported as the weighted average (it labels the position, not the basis).
///
/// Net subtracts every leg's fees plus the trade-level `fees`. PnL is realized on the
/// closed portion immediately (partial scale-outs count now); `open_qty` flags any
/// remaining open size. Returns `None` PnL when there are no entries or no exits yet.
/// Simple (single-leg) trades produce identical results under both methods.
fn compute_pnl(
    side: &str,
    method: &str,
    entries: &[Leg],
    exits: &[Leg],
    multiplier: f64,
    trade_fees: f64,
) -> PnlResult {
    let entry_qty: f64 = entries.iter().map(|l| l.qty).sum();
    let exit_qty: f64 = exits.iter().map(|l| l.qty).sum();
    let open_qty = entry_qty - exit_qty;

    if entry_qty <= 0.0 {
        return PnlResult { gross: None, net: None, avg_entry: None, open_qty: 0.0 };
    }
    let avg_entry = entries.iter().map(|l| l.price * l.qty).sum::<f64>() / entry_qty;

    if exits.is_empty() {
        // Position open, nothing realized yet.
        return PnlResult { gross: None, net: None, avg_entry: Some(avg_entry), open_qty };
    }

    let dir = if side == "short" { -1.0 } else { 1.0 };
    let gross: f64 = if method == "fifo" {
        fifo_gross(entries, exits, multiplier, dir)
    } else {
        exits
            .iter()
            .map(|l| (l.price - avg_entry) * l.qty * multiplier * dir)
            .sum()
    };
    let leg_fees: f64 = entries.iter().map(|l| l.fees).sum::<f64>()
        + exits.iter().map(|l| l.fees).sum::<f64>();
    let net = gross - leg_fees - trade_fees;

    PnlResult {
        gross: Some(gross),
        net: Some(net),
        avg_entry: Some(avg_entry),
        open_qty: open_qty.max(0.0),
    }
}

/// FIFO-matched gross PnL: exits consume entry lots oldest-first (leg array order — the
/// order the fills were logged). An exit remainder with no entry left to match is ignored
/// (validation already forbids closing more than was opened).
fn fifo_gross(entries: &[Leg], exits: &[Leg], multiplier: f64, dir: f64) -> f64 {
    let mut lots: Vec<(f64, f64)> = entries.iter().map(|l| (l.price, l.qty)).collect();
    let mut i = 0;
    let mut gross = 0.0;
    for x in exits {
        let mut need = x.qty;
        while need > 1e-12 && i < lots.len() {
            let take = need.min(lots[i].1);
            gross += (x.price - lots[i].0) * take * multiplier * dir;
            lots[i].1 -= take;
            need -= take;
            if lots[i].1 <= 1e-12 {
                i += 1;
            }
        }
    }
    gross
}

#[cfg(test)]
mod pnl_tests {
    use super::*;

    fn leg(price: f64, qty: f64) -> Leg {
        Leg { id: String::new(), price, qty, at: None, fees: 0.0, signal: None }
    }

    /// Two entries at different prices, partial exit: FIFO realizes against the first
    /// lot only; avg realizes against the blended basis.
    #[test]
    fn fifo_differs_from_avg_on_partial_exit() {
        let entries = [leg(100.0, 1.0), leg(200.0, 1.0)];
        let exits = [leg(150.0, 1.0)];
        let avg = compute_pnl("long", "avg", &entries, &exits, 1.0, 0.0);
        let fifo = compute_pnl("long", "fifo", &entries, &exits, 1.0, 0.0);
        assert_eq!(avg.gross, Some(0.0)); // 150 − avg(150)
        assert_eq!(fifo.gross, Some(50.0)); // 150 − first-in 100
        // avg_entry stays the weighted average under both methods.
        assert_eq!(avg.avg_entry, Some(150.0));
        assert_eq!(fifo.avg_entry, Some(150.0));
        assert_eq!(fifo.open_qty, 1.0);
    }

    /// Fully closed, single-price legs: both methods agree.
    #[test]
    fn fifo_matches_avg_when_fully_closed_single_lot() {
        let entries = [leg(100.0, 2.0)];
        let exits = [leg(110.0, 2.0)];
        let avg = compute_pnl("short", "avg", &entries, &exits, 1.0, 0.0);
        let fifo = compute_pnl("short", "fifo", &entries, &exits, 1.0, 0.0);
        assert_eq!(avg.gross, fifo.gross);
        assert_eq!(avg.gross, Some(-20.0)); // short loses on a rise
    }

    /// One exit spanning two entry lots consumes them oldest-first.
    #[test]
    fn fifo_exit_spans_lots() {
        let entries = [leg(100.0, 1.0), leg(200.0, 1.0)];
        let exits = [leg(250.0, 2.0)];
        let fifo = compute_pnl("long", "fifo", &entries, &exits, 1.0, 0.0);
        assert_eq!(fifo.gross, Some(150.0 + 50.0));
    }

    /// Un-triggering a bracket on edit removes its previously folded synthetic exit leg.
    #[test]
    fn normalize_drops_stale_bracket_exits() {
        let mut input = TradeInput {
            advanced: true,
            entries: vec![leg(100.0, 2.0)],
            brackets: vec![Bracket {
                id: "b1".into(),
                kind: "tp".into(),
                price: 120.0,
                qty: None,
                at: None,
                triggered: true,
                note: None,
            }],
            ..Default::default()
        };
        input.normalize(None);
        assert_eq!(input.exits.len(), 1);
        assert_eq!(input.exits[0].id, "bracket:b1");

        // Edit: bracket back to untriggered — the synthetic exit must disappear.
        input.brackets[0].triggered = false;
        input.normalize(None);
        assert!(input.exits.is_empty());

        // Re-trigger: folds again exactly once (idempotent).
        input.brackets[0].triggered = true;
        input.normalize(None);
        input.normalize(None);
        assert_eq!(input.exits.len(), 1);
    }
}

/// Full editable trade payload from the client. Also serialized back out by the import
/// preview, which shows an unsaved trade exactly as it would be stored.
#[derive(Debug, Deserialize, Serialize, Default, schemars::JsonSchema)]
pub struct TradeInput {
    pub category_id: Uuid,
    pub template_id: Option<Uuid>,
    pub strategy_id: Option<Uuid>,
    #[serde(default)]
    pub ticker: String,
    #[serde(default = "default_asset")]
    pub asset_class: String,
    pub exchange: Option<String>,
    #[serde(default = "default_side")]
    pub side: String,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default = "default_unit")]
    pub unit_type: String,
    pub fee_schedule_id: Option<Uuid>,
    /// RFC3339 timestamp.
    #[serde(default, with = "time::serde::rfc3339::option")]
    #[schemars(with = "Option<String>")]
    pub entry_at: Option<OffsetDateTime>,
    /// RFC3339 timestamp.
    #[serde(default, with = "time::serde::rfc3339::option")]
    #[schemars(with = "Option<String>")]
    pub exit_at: Option<OffsetDateTime>,
    pub entry_price: Option<f64>,
    pub exit_price: Option<f64>,
    pub quantity: Option<f64>,
    #[serde(default)]
    pub fees: f64,
    #[serde(default = "default_one")]
    pub leverage: f64,
    #[serde(default = "default_one")]
    pub multiplier: f64,
    pub signal_name: Option<String>,
    pub feedback: Option<String>,
    #[serde(default = "empty_array")]
    pub images: JsonValue,
    #[serde(default = "empty_object")]
    pub fields: JsonValue,

    // Multi-leg (advanced) fields.
    #[serde(default)]
    pub advanced: bool,
    #[serde(default = "default_cost_basis")]
    pub cost_basis_method: String,
    #[serde(default)]
    pub entries: Vec<Leg>,
    #[serde(default)]
    pub exits: Vec<Leg>,
    #[serde(default)]
    pub brackets: Vec<Bracket>,
    /// Planned stop for a simple trade; advanced trades take theirs from an SL bracket.
    pub stop_price: Option<f64>,
    /// Tag ids to attach to the trade (replaces the existing set on update).
    #[serde(default)]
    pub tags: Vec<Uuid>,
}

fn default_cost_basis() -> String {
    "avg".to_string()
}
fn default_currency() -> String {
    "USD".to_string()
}
fn default_unit() -> String {
    "unit".to_string()
}

impl TradeInput {
    /// Fold triggered SL/TP brackets into exit legs so PnL has a single source of
    /// truth. A triggered bracket without an explicit qty closes the remaining open
    /// quantity. Only runs for advanced trades; simple trades are untouched. Idempotent
    /// in spirit: a bracket already represented as an exit just adds its qty.
    ///
    /// When a `schedule` is given, each folded exit's fee is auto-computed from it
    /// (qty × bracket price), so the SL/TP fill carries its own fee into the realized
    /// PnL instead of silently costing nothing. Mirrors the client preview.
    pub fn normalize(&mut self, schedule: Option<&FeeSchedule>) {
        if !self.advanced {
            return;
        }
        // Drop previously folded exits whose bracket was edited back to untriggered (or
        // removed) — otherwise an edit that un-triggers a bracket would leave its synthetic
        // exit leg behind and the fold would no longer be idempotent.
        let triggered: std::collections::HashSet<String> = self
            .brackets
            .iter()
            .filter(|b| b.triggered)
            .map(|b| format!("bracket:{}", b.id))
            .collect();
        self.exits.retain(|e| !e.id.starts_with("bracket:") || triggered.contains(&e.id));

        let entry_qty: f64 = self.entries.iter().map(|l| l.qty).sum();
        let mut exit_qty: f64 = self.exits.iter().map(|l| l.qty).sum();
        for b in &self.brackets {
            if !b.triggered {
                continue;
            }
            // Skip if an exit at this bracket's id was already materialized.
            let synthetic_id = format!("bracket:{}", b.id);
            if self.exits.iter().any(|e| e.id == synthetic_id) {
                continue;
            }
            let remaining = (entry_qty - exit_qty).max(0.0);
            let qty = b.qty.unwrap_or(remaining).min(remaining);
            if qty <= 0.0 {
                continue;
            }
            exit_qty += qty;
            let fees = schedule.map(|s| compute_fee(s, qty, b.price)).unwrap_or(0.0);
            self.exits.push(Leg {
                id: synthetic_id,
                price: b.price,
                qty,
                at: b.at,
                fees,
                signal: None,
            });
        }
    }
}

fn default_asset() -> String {
    "stock".to_string()
}
fn default_side() -> String {
    "long".to_string()
}
fn default_one() -> f64 {
    1.0
}
fn empty_array() -> JsonValue {
    JsonValue::Array(vec![])
}
fn empty_object() -> JsonValue {
    JsonValue::Object(Default::default())
}

#[derive(Debug, Default, Deserialize)]
pub struct TradeFilter {
    pub category_id: Option<Uuid>,
    pub strategy_id: Option<Uuid>,
    pub asset_class: Option<String>,
    pub side: Option<String>,
    /// Case-insensitive exact ticker match (trimmed).
    pub ticker: Option<String>,
    /// Case-insensitive exact signal-name match (trimmed).
    pub signal_name: Option<String>,
    /// Only trades carrying this tag.
    pub tag_id: Option<Uuid>,
    /// Date range on the trade's effective date (exit_at, else entry_at, else created_at).
    pub since: Option<OffsetDateTime>,
    pub until: Option<OffsetDateTime>,
}

pub async fn list_trades(pool: &PgPool, filter: &TradeFilter) -> anyhow::Result<Vec<Trade>> {
    // Effective date for ranking/filtering: exit, else entry, else creation.
    let sql = format!(
        "SELECT {TRADE_COLUMNS} FROM journal_trades \
         WHERE ($1::uuid IS NULL OR category_id = $1) \
           AND ($2::uuid IS NULL OR strategy_id = $2) \
           AND ($3::text IS NULL OR asset_class = $3) \
           AND ($4::text IS NULL OR side = $4) \
           AND ($5::text IS NULL OR lower(ticker) = lower($5)) \
           AND ($6::text IS NULL OR lower(signal_name) = lower($6)) \
           AND ($7::uuid IS NULL OR EXISTS ( \
                 SELECT 1 FROM journal_trade_tags tt \
                 WHERE tt.trade_id = journal_trades.id AND tt.tag_id = $7)) \
           AND ($8::timestamptz IS NULL OR COALESCE(exit_at, entry_at, created_at) >= $8) \
           AND ($9::timestamptz IS NULL OR COALESCE(exit_at, entry_at, created_at) <= $9) \
         ORDER BY COALESCE(exit_at, entry_at, created_at) DESC, created_at DESC"
    );
    let rows = sqlx::query_as::<_, TradeRow>(AssertSqlSafe(sql))
        .bind(filter.category_id)
        .bind(filter.strategy_id)
        .bind(filter.asset_class.as_deref())
        .bind(filter.side.as_deref())
        .bind(filter.ticker.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .bind(
            filter
                .signal_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
        )
        .bind(filter.tag_id)
        .bind(filter.since)
        .bind(filter.until)
        .fetch_all(pool)
        .await
        .context("listing trades")?;
    let mut trades: Vec<Trade> = rows.into_iter().map(row_to_trade).collect();
    crate::journal_analytics::hydrate_tags(pool, &mut trades).await?;
    Ok(trades)
}

pub async fn get_trade(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Trade>> {
    let sql = format!("SELECT {TRADE_COLUMNS} FROM journal_trades WHERE id = $1");
    let row = sqlx::query_as::<_, TradeRow>(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching trade")?;
    let mut trades: Vec<Trade> = row.map(row_to_trade).into_iter().collect();
    crate::journal_analytics::hydrate_tags(pool, &mut trades).await?;
    Ok(trades.pop())
}

/// Serialize the typed leg vectors to JSONB for storage (infallible for these types).
pub(crate) fn legs_json<T: Serialize>(legs: &[T]) -> JsonValue {
    serde_json::to_value(legs).unwrap_or_else(|_| JsonValue::Array(vec![]))
}

pub async fn add_trade(pool: &PgPool, input: &TradeInput) -> anyhow::Result<Trade> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO journal_trades \
            (id, category_id, template_id, strategy_id, ticker, asset_class, exchange, side, \
             currency, unit_type, fee_schedule_id, entry_at, exit_at, entry_price, exit_price, \
             quantity, fees, leverage, multiplier, signal_name, feedback, images, fields, \
             advanced, cost_basis_method, entries, exits, brackets, stop_price) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,\
             $21,$22,$23,$24,$25,$26,$27,$28,$29)",
    )
    .bind(id)
    .bind(input.category_id)
    .bind(input.template_id)
    .bind(input.strategy_id)
    .bind(&input.ticker)
    .bind(&input.asset_class)
    .bind(input.exchange.as_deref())
    .bind(&input.side)
    .bind(&input.currency)
    .bind(&input.unit_type)
    .bind(input.fee_schedule_id)
    .bind(input.entry_at)
    .bind(input.exit_at)
    .bind(input.entry_price)
    .bind(input.exit_price)
    .bind(input.quantity)
    .bind(input.fees)
    .bind(input.leverage)
    .bind(input.multiplier)
    .bind(input.signal_name.as_deref())
    .bind(input.feedback.as_deref())
    .bind(&input.images)
    .bind(&input.fields)
    .bind(input.advanced)
    .bind(&input.cost_basis_method)
    .bind(legs_json(&input.entries))
    .bind(legs_json(&input.exits))
    .bind(legs_json(&input.brackets))
    .bind(input.stop_price)
    .execute(pool)
    .await
    .context("inserting trade")?;
    crate::journal_analytics::set_trade_tags(pool, id, &input.tags).await?;
    get_trade(pool, id)
        .await?
        .context("trade vanished after insert")
}

pub async fn update_trade(pool: &PgPool, id: Uuid, input: &TradeInput) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE journal_trades SET \
            category_id = $2, template_id = $3, strategy_id = $4, ticker = $5, asset_class = $6, \
            exchange = $7, side = $8, currency = $9, unit_type = $10, fee_schedule_id = $11, \
            entry_at = $12, exit_at = $13, entry_price = $14, exit_price = $15, quantity = $16, \
            fees = $17, leverage = $18, multiplier = $19, signal_name = $20, feedback = $21, \
            images = $22, fields = $23, advanced = $24, cost_basis_method = $25, entries = $26, \
            exits = $27, brackets = $28, stop_price = $29, updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(input.category_id)
    .bind(input.template_id)
    .bind(input.strategy_id)
    .bind(&input.ticker)
    .bind(&input.asset_class)
    .bind(input.exchange.as_deref())
    .bind(&input.side)
    .bind(&input.currency)
    .bind(&input.unit_type)
    .bind(input.fee_schedule_id)
    .bind(input.entry_at)
    .bind(input.exit_at)
    .bind(input.entry_price)
    .bind(input.exit_price)
    .bind(input.quantity)
    .bind(input.fees)
    .bind(input.leverage)
    .bind(input.multiplier)
    .bind(input.signal_name.as_deref())
    .bind(input.feedback.as_deref())
    .bind(&input.images)
    .bind(&input.fields)
    .bind(input.advanced)
    .bind(&input.cost_basis_method)
    .bind(legs_json(&input.entries))
    .bind(legs_json(&input.exits))
    .bind(legs_json(&input.brackets))
    .bind(input.stop_price)
    .execute(pool)
    .await
    .context("updating trade")?;
    if res.rows_affected() == 0 {
        return Ok(false);
    }
    crate::journal_analytics::set_trade_tags(pool, id, &input.tags).await?;
    Ok(true)
}

pub async fn delete_trade(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM journal_trades WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

// ── Autocomplete suggestions ─────────────────────────────────────────────────

/// Distinct, previously-used free-text values to offer as autocomplete when logging a
/// new trade (tickers, exchanges, signal names). Most recent first.
#[derive(Debug, Serialize)]
pub struct TradeSuggestions {
    pub tickers: Vec<String>,
    pub exchanges: Vec<String>,
    pub signals: Vec<String>,
}

/// Pull distinct non-empty values for one column, newest-used first.
async fn distinct_values(pool: &PgPool, column: &str) -> anyhow::Result<Vec<String>> {
    // `column` is a fixed internal identifier (never user input), so interpolation is safe.
    let sql = format!(
        "SELECT val FROM ( \
            SELECT {column} AS val, MAX(created_at) AS last_used \
            FROM journal_trades \
            WHERE {column} IS NOT NULL AND {column} <> '' \
            GROUP BY {column} \
         ) s ORDER BY last_used DESC LIMIT 500"
    );
    let rows: Vec<(String,)> = sqlx::query_as(AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .with_context(|| format!("listing distinct {column}"))?;
    Ok(rows.into_iter().map(|(v,)| v).collect())
}

pub async fn trade_suggestions(pool: &PgPool) -> anyhow::Result<TradeSuggestions> {
    Ok(TradeSuggestions {
        tickers: distinct_values(pool, "ticker").await?,
        exchanges: distinct_values(pool, "exchange").await?,
        signals: distinct_values(pool, "signal_name").await?,
    })
}

// ── Name lookups (report/export) ─────────────────────────────────────────────

/// id → name map for strategies (used to label exports and report groupings).
pub async fn strategy_names(pool: &PgPool) -> anyhow::Result<std::collections::HashMap<Uuid, String>> {
    let rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM journal_strategies")
        .fetch_all(pool)
        .await
        .context("loading strategy names")?;
    Ok(rows.into_iter().collect())
}

/// id → name map for categories.
pub async fn category_names(pool: &PgPool) -> anyhow::Result<std::collections::HashMap<Uuid, String>> {
    let rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM journal_categories")
        .fetch_all(pool)
        .await
        .context("loading category names")?;
    Ok(rows.into_iter().collect())
}

// ── Performance breakdown ────────────────────────────────────────────────────

/// A point on the cumulative equity curve (realized PnL added to invested capital).
#[derive(Debug, Serialize)]
pub struct EquityPoint {
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// Equity after this event = invested capital so far + cumulative realized PnL.
    pub equity: f64,
    /// Cumulative realized net PnL up to this point.
    pub cum_pnl: f64,
    /// `equity` after the account costs booked up to this point (interest, conversion
    /// fees). Equal to `equity` when none apply.
    pub equity_adjusted: f64,
}

/// Aggregate stats for a category (or all categories when `category_id` is None).
#[derive(Debug, Serialize)]
pub struct Breakdown {
    pub invested_capital: f64,
    pub realized_pnl: f64,
    pub total_fees: f64,
    pub current_equity: f64,
    pub return_pct: Option<f64>,
    pub trade_count: i64,
    pub closed_count: i64,
    pub open_count: i64,
    pub win_count: i64,
    pub loss_count: i64,
    pub win_rate: Option<f64>,
    pub avg_win: Option<f64>,
    pub avg_loss: Option<f64>,
    pub profit_factor: Option<f64>,
    pub expectancy: Option<f64>,
    /// Sharpe over daily returns, annualized. Same definition as the analytics view
    /// (`daily_ratios`), so the two screens never disagree.
    pub sharpe: Option<f64>,
    /// Sortino over the same daily returns, annualized.
    pub sortino: Option<f64>,
    pub max_drawdown: Option<f64>,
    pub best_trade: Option<f64>,
    pub worst_trade: Option<f64>,
    /// Largest margin tied up at any one moment: the peak of the running sum of every
    /// trade's notional / leverage over its holding window. A stock, not a flow — adding
    /// up 91 round trips would say how much margin passed through the account over the
    /// year, which is not comparable to capital or to a PnL.
    pub peak_margin: f64,
    /// Realized PnL as a percentage of `peak_margin` (leverage-aware return).
    pub return_on_margin: Option<f64>,
    /// Account costs and credits in scope (signed, negative = cost), kept out of every
    /// trade figure above.
    pub account_costs: f64,
    /// The same, per kind (`interest`, `fx_conversion`, `financing`, `other`).
    pub account_costs_by_kind: std::collections::BTreeMap<String, f64>,
    /// `realized_pnl + account_costs`.
    pub adjusted_pnl: f64,
    /// False when a trade-level filter (ticker, strategy, side…) is active: an account
    /// cost belongs to no trade, so it is not charged to a slice of them.
    pub account_costs_applied: bool,
    pub equity_curve: Vec<EquityPoint>,

    /// Currency all monetary figures above are expressed in (after FX conversion).
    pub display_currency: String,
    /// Closed trades excluded from the totals because their FX rate was unavailable for
    /// the trade's date. Their dates are queued as pending tasks for the user to fill in.
    pub unconverted_trades: i64,
}

/// Sharpe and Sortino over **daily** returns, annualized (x sqrt(252)).
///
/// One definition for the whole journal: the breakdown and the analytics view must not
/// disagree about what "Sharpe" means. Days are the unit (a per-trade ratio is not
/// annualizable without inventing a trade frequency), and each day's return is measured
/// against the equity the account actually carried into that day, so an early good day on
/// a small account is not flattened by a larger account later.
///
/// `days` is the per-day net PnL in date order. Sortino divides by the RMS of the negative
/// days over *all* days, so a run of flat days does not flatter the ratio.
pub fn daily_ratios(days: &[(time::Date, f64)], invested_capital: f64) -> (Option<f64>, Option<f64>) {
    const ANNUAL: f64 = 252.0;

    let mut returns: Vec<f64> = Vec::with_capacity(days.len());
    let mut equity = invested_capital;
    for (_, net) in days {
        if equity > 0.0 {
            returns.push(net / equity);
        }
        equity += net;
    }
    if returns.len() < 2 {
        return (None, None);
    }

    let mean = returns.iter().sum::<f64>() / returns.len() as f64;
    let var =
        returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (returns.len() as f64 - 1.0);
    let sd = var.sqrt();
    let sharpe = (sd > 0.0).then(|| mean / sd * ANNUAL.sqrt());

    let downside = (returns.iter().map(|r| r.min(0.0).powi(2)).sum::<f64>()
        / returns.len() as f64)
        .sqrt();
    let sortino = (downside > 0.0).then(|| mean / downside * ANNUAL.sqrt());

    (sharpe, sortino)
}

/// Margin tied up by a trade while it is held: notional (|entry| * qty * multiplier)
/// divided by leverage. Returns 0 when the trade lacks the inputs needed to size it.
fn trade_margin(t: &Trade) -> f64 {
    // Notional = avg entry price × total entry quantity × multiplier; margin divides by
    // leverage. Works for both simple and advanced trades via the computed avg_entry.
    let entry_qty = if t.advanced {
        serde_json::from_value::<Vec<Leg>>(t.entries.clone())
            .unwrap_or_default()
            .iter()
            .map(|l| l.qty)
            .sum::<f64>()
    } else {
        t.quantity.unwrap_or(0.0)
    };
    match t.avg_entry {
        Some(avg) if entry_qty > 0.0 => {
            let lev = if t.leverage > 0.0 { t.leverage } else { 1.0 };
            (avg.abs() * entry_qty.abs() * t.multiplier) / lev
        }
        _ => 0.0,
    }
}

/// The date used to price a trade's FX conversion: its exit, else entry, else creation.
fn trade_effective_date(t: &Trade) -> time::Date {
    t.exit_at.or(t.entry_at).unwrap_or(t.created_at).date()
}

/// Invested capital (deposits minus withdrawals) in `display_currency`, the base the
/// breakdown and the calendar measure returns against.
pub async fn invested_capital(
    pool: &PgPool,
    category_id: Option<Uuid>,
    display_currency: &str,
) -> anyhow::Result<f64> {
    let mut fx = crate::journal_fx::FxCache::new();
    sum_capital(pool, category_id, display_currency, &mut fx).await
}

/// Invested capital is a property of the category (its deposits), independent of the
/// trade-level filters. Each event is converted into the display currency by its date.
async fn sum_capital(
    pool: &PgPool,
    category_id: Option<Uuid>,
    display_currency: &str,
    fx: &mut crate::journal_fx::FxCache,
) -> anyhow::Result<f64> {
    let cap_events = sqlx::query_as::<_, (f64, String, OffsetDateTime, String)>(
        "SELECT amount, currency, occurred_at, kind FROM journal_capital_events \
         WHERE ($1::uuid IS NULL OR category_id = $1)",
    )
    .bind(category_id)
    .fetch_all(pool)
    .await
    .context("loading capital events")?;
    let mut invested_capital = 0.0;
    for (amount, currency, occurred_at, kind) in &cap_events {
        let signed = if kind == "withdrawal" { -amount } else { *amount };
        // No rate: the event is omitted from invested capital (which skews return %).
        // The cache remembers the (date, currency) that failed; the caller queues it.
        if let Some(v) = fx
            .convert(pool, signed, currency, display_currency, occurred_at.date())
            .await?
        {
            invested_capital += v;
        }
    }
    Ok(invested_capital)
}

/// Compute the full performance breakdown, expressed in `display_currency`. Combines
/// invested capital (sum of capital events) with realized PnL from closed trades, ordered
/// by exit time, to build an equity curve and the derived risk/return metrics.
///
/// Monetary values are FX-converted into `display_currency` using each trade's / capital
/// event's effective-date rate (carry-forward). A closed trade whose rate is unavailable is
/// excluded from the totals and its date queued as a pending task.
pub async fn breakdown(
    pool: &PgPool,
    filter: &TradeFilter,
    display_currency: &str,
) -> anyhow::Result<Breakdown> {
    // One rate cache for the whole breakdown: capital events + every trade's conversions.
    let mut fx = crate::journal_fx::FxCache::new();
    let invested_capital =
        sum_capital(pool, filter.category_id, display_currency, &mut fx).await?;

    let mut trades = list_trades(pool, filter).await?;

    // Account costs: scoped by category and date only. Any other filter narrows the
    // trades to a slice that an account-level charge cannot be split across.
    let account_costs_applied = filter.strategy_id.is_none()
        && filter.asset_class.is_none()
        && filter.side.is_none()
        && filter.ticker.as_deref().is_none_or(|s| s.trim().is_empty())
        && filter.signal_name.as_deref().is_none_or(|s| s.trim().is_empty())
        && filter.tag_id.is_none();
    let mut costs: Vec<(OffsetDateTime, f64)> = Vec::new();
    let mut account_costs_by_kind: std::collections::BTreeMap<String, f64> =
        std::collections::BTreeMap::new();
    if account_costs_applied {
        let rows = sqlx::query_as::<_, (String, f64, String, OffsetDateTime)>(
            "SELECT kind, amount, currency, occurred_at FROM journal_account_costs \
             WHERE ($1::uuid IS NULL OR category_id = $1) \
               AND ($2::timestamptz IS NULL OR occurred_at >= $2) \
               AND ($3::timestamptz IS NULL OR occurred_at <= $3) \
             ORDER BY occurred_at, created_at",
        )
        .bind(filter.category_id)
        .bind(filter.since)
        .bind(filter.until)
        .fetch_all(pool)
        .await
        .context("loading account costs")?;
        for (kind, amount, currency, at) in rows {
            // No rate: left out like an unconvertible trade; the date is queued below.
            if let Some(v) = fx.convert(pool, amount, &currency, display_currency, at.date()).await? {
                costs.push((at, v));
                *account_costs_by_kind.entry(kind).or_insert(0.0) += v;
            }
        }
    }
    let account_costs: f64 = costs.iter().fold(0.0, |a, c| a + c.1);

    // Order closed trades chronologically by exit for the equity curve.
    trades.sort_by_key(|t| t.exit_at.or(t.entry_at).unwrap_or(t.created_at));

    let trade_count = trades.len() as i64;

    // Convert each trade's PnL/fees/margin into the display currency. Closed trades whose
    // rate is missing are excluded and their date flagged as a pending task.
    struct Conv<'a> {
        t: &'a Trade,
        net: f64,
    }
    let mut closed: Vec<Conv> = Vec::new();
    let mut total_fees = 0.0;
    let mut unconverted_trades = 0i64;
    // Margin is measured over time, not summed: each trade contributes +margin while it
    // is held and −margin once it is out. Open trades never give theirs back.
    let mut margin_events: Vec<(OffsetDateTime, f64)> = Vec::new();
    for t in &trades {
        let date = trade_effective_date(t);
        // Fees apply to every trade (open or closed) that has any.
        if let Some(f) = fx
            .convert(pool, trade_total_fees(t), &t.currency, display_currency, date)
            .await?
        {
            total_fees += f;
        }
        match fx.convert(pool, trade_margin(t), &t.currency, display_currency, date).await? {
            Some(m) if m > 0.0 => {
                margin_events.push((t.entry_at.unwrap_or(t.created_at), m));
                if let Some(exit) = t.exit_at {
                    margin_events.push((exit, -m));
                }
            }
            _ => {}
        }
        let Some(native_net) = t.net_pnl else {
            continue; // still open
        };
        let net = fx.convert(pool, native_net, &t.currency, display_currency, date).await?;
        match net {
            Some(net) => closed.push(Conv { t, net }),
            None => unconverted_trades += 1,
        }
    }

    // Every currency/date the pass could not price becomes a pending task, once, whatever
    // it was needed for. Queuing here rather than at each failure means a book with a
    // thousand USDT trades files one task per date, not a thousand writes.
    fx.queue_misses(pool, "needed to convert the breakdown").await?;

    // Sweep the events in time order, releases first at an equal timestamp so a position
    // closed the moment another opens is not counted as held twice.
    margin_events.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut running = 0.0;
    let mut peak_margin: f64 = 0.0;
    for (_, delta) in &margin_events {
        running += delta;
        peak_margin = peak_margin.max(running);
    }

    let closed_count = closed.len() as i64;
    let open_count = trade_count - closed_count - unconverted_trades;

    let pnls: Vec<f64> = closed.iter().map(|c| c.net).collect();
    // fold from +0.0: `Iterator::sum` folds from −0.0, so an empty book would report a
    // realized PnL of "−0.00".
    let realized_pnl: f64 = pnls.iter().fold(0.0, |a, b| a + b);

    let wins: Vec<f64> = pnls.iter().copied().filter(|p| *p > 0.0).collect();
    let losses: Vec<f64> = pnls.iter().copied().filter(|p| *p < 0.0).collect();
    let win_count = wins.len() as i64;
    let loss_count = losses.len() as i64;

    let win_rate = (closed_count > 0).then(|| win_count as f64 / closed_count as f64);
    let avg_win = (!wins.is_empty()).then(|| wins.iter().sum::<f64>() / wins.len() as f64);
    let avg_loss = (!losses.is_empty()).then(|| losses.iter().sum::<f64>() / losses.len() as f64);

    let gross_win: f64 = wins.iter().sum();
    let gross_loss: f64 = losses.iter().map(|l| l.abs()).sum();
    let profit_factor = (gross_loss > 0.0).then(|| gross_win / gross_loss);

    let expectancy = (closed_count > 0).then(|| realized_pnl / closed_count as f64);

    // Sharpe / Sortino over daily returns, annualized. Grouped by the trade's effective
    // local date, exactly like the analytics view.
    let (sharpe, sortino) = if invested_capital > 0.0 {
        let mut by_day: std::collections::BTreeMap<time::Date, f64> =
            std::collections::BTreeMap::new();
        for c in &closed {
            *by_day.entry(trade_effective_date(c.t)).or_insert(0.0) += c.net;
        }
        let days: Vec<(time::Date, f64)> = by_day.into_iter().collect();
        daily_ratios(&days, invested_capital)
    } else {
        (None, None)
    };

    // Equity curve + max drawdown over cumulative realized PnL (in display currency).
    let mut equity_curve = Vec::with_capacity(closed.len() + 1);
    // Origin: flat equity when the first closed trade was opened, so the curve starts
    // at zero PnL instead of at that trade's result.
    if let Some(first) = closed.first() {
        let exit = first.t.exit_at.or(first.t.entry_at).unwrap_or(first.t.created_at);
        let start = closed
            .iter()
            .filter_map(|c| c.t.entry_at)
            .min()
            .map_or(exit, |e| e.min(exit));
        equity_curve.push(EquityPoint {
            at: start,
            equity: invested_capital,
            cum_pnl: 0.0,
            equity_adjusted: invested_capital,
        });
    }
    let mut cum = 0.0;
    let mut peak = invested_capital;
    let mut max_dd = 0.0_f64;
    for c in &closed {
        cum += c.net;
        let equity = invested_capital + cum;
        peak = peak.max(equity);
        if peak > 0.0 {
            max_dd = max_dd.max((peak - equity) / peak);
        }
        equity_curve.push(EquityPoint {
            at: c.t.exit_at.or(c.t.entry_at).unwrap_or(c.t.created_at),
            equity,
            cum_pnl: cum,
            equity_adjusted: equity,
        });
    }
    let equity_curve = merge_costs(equity_curve, &costs, invested_capital);

    let current_equity = invested_capital + realized_pnl;
    let return_pct = (invested_capital > 0.0).then(|| realized_pnl / invested_capital * 100.0);
    let max_drawdown = (!closed.is_empty()).then_some(max_dd * 100.0);
    let best_trade = pnls.iter().copied().reduce(f64::max);
    let worst_trade = pnls.iter().copied().reduce(f64::min);

    // Leverage-aware return: PnL against the margin actually deployed (already converted).
    let return_on_margin = (peak_margin > 0.0).then(|| realized_pnl / peak_margin * 100.0);

    Ok(Breakdown {
        invested_capital,
        realized_pnl,
        total_fees,
        current_equity,
        return_pct,
        trade_count,
        closed_count,
        open_count,
        win_count,
        loss_count,
        win_rate,
        avg_win,
        avg_loss,
        profit_factor,
        expectancy,
        sharpe,
        sortino,
        max_drawdown,
        best_trade,
        worst_trade,
        peak_margin,
        return_on_margin,
        account_costs,
        account_costs_by_kind,
        adjusted_pnl: realized_pnl + account_costs,
        account_costs_applied,
        equity_curve,
        display_currency: display_currency.to_string(),
        unconverted_trades,
    })
}

/// Lay the account costs (time-ordered, display currency) over the trade equity curve:
/// every point gains `equity_adjusted`, and each cost adds a point where only the
/// adjusted line moves.
fn merge_costs(
    trade_points: Vec<EquityPoint>,
    costs: &[(OffsetDateTime, f64)],
    invested_capital: f64,
) -> Vec<EquityPoint> {
    if costs.is_empty() {
        return trade_points;
    }
    let mut out = Vec::with_capacity(trade_points.len() + costs.len());
    let (mut equity, mut cum_pnl, mut cum_cost) = (invested_capital, 0.0, 0.0);
    let mut costs = costs.iter().peekable();
    for p in trade_points {
        while let Some((at, amount)) = costs.next_if(|(at, _)| *at < p.at) {
            cum_cost += amount;
            out.push(EquityPoint { at: *at, equity, cum_pnl, equity_adjusted: equity + cum_cost });
        }
        equity = p.equity;
        cum_pnl = p.cum_pnl;
        out.push(EquityPoint { equity_adjusted: p.equity + cum_cost, ..p });
    }
    for (at, amount) in costs {
        cum_cost += amount;
        out.push(EquityPoint { at: *at, equity, cum_pnl, equity_adjusted: equity + cum_cost });
    }
    out
}

// ── Report data (periodic Markdown/PDF report) ───────────────────────────────

/// Per-group aggregate for the report's "by strategy" / "by category" tables.
/// Monetary figures are FX-converted into the display currency; unconvertible
/// closed trades are counted in `trades` but excluded from `closed`/`net`/`fees`.
#[derive(Debug)]
pub struct GroupStat {
    pub name: String,
    pub trades: i64,
    pub closed: i64,
    pub wins: i64,
    pub net: f64,
    pub fees: f64,
}

impl GroupStat {
    pub fn win_rate(&self) -> Option<f64> {
        (self.closed > 0).then(|| self.wins as f64 / self.closed as f64)
    }
    pub fn expectancy(&self) -> Option<f64> {
        (self.closed > 0).then(|| self.net / self.closed as f64)
    }
}

/// One row of the report's trade log (converted into the display currency).
#[derive(Debug)]
pub struct ReportTradeRow {
    pub date: Option<OffsetDateTime>,
    pub ticker: String,
    pub side: String,
    pub qty: f64,
    pub avg_entry: Option<f64>,
    pub avg_exit: Option<f64>,
    pub currency: String,
    /// Trade-level fees, converted. `None` when the FX rate is missing.
    pub fees: Option<f64>,
    /// Net PnL, converted. `None` when still open or the FX rate is missing.
    pub net: Option<f64>,
    pub open: bool,
    pub strategy: Option<String>,
    pub category: String,
}

/// Everything the periodic report needs: overall breakdown (stats + equity
/// curve), per-strategy and per-category aggregates, and the trade log.
#[derive(Debug)]
pub struct ReportData {
    pub breakdown: Breakdown,
    pub by_strategy: Vec<GroupStat>,
    pub by_category: Vec<GroupStat>,
    pub trades: Vec<ReportTradeRow>,
}

/// Total entry quantity of a trade (legs for advanced, flat qty otherwise).
pub fn trade_entry_qty(t: &Trade) -> f64 {
    if t.advanced {
        serde_json::from_value::<Vec<Leg>>(t.entries.clone())
            .unwrap_or_default()
            .iter()
            .map(|l| l.qty)
            .sum()
    } else {
        t.quantity.unwrap_or(0.0)
    }
}

/// Every fee the trade carries: the trade-level `fees` column plus each leg's own.
///
/// An advanced trade puts the fee on the fill that paid it (an import does this for
/// every execution and leaves the trade-level column at 0), so reading `t.fees` alone
/// reports nothing for those. `compute_pnl` already nets both — this is the same sum,
/// for the places that show fees on their own.
pub fn trade_total_fees(t: &Trade) -> f64 {
    if !t.advanced {
        // Simple mode ignores the leg columns entirely (they may still hold rows from a
        // trade that was advanced once) — exactly like the PnL path.
        return t.fees;
    }
    let leg_fees = |v: &serde_json::Value| {
        serde_json::from_value::<Vec<Leg>>(v.clone())
            .unwrap_or_default()
            .iter()
            .map(|l| l.fees)
            .sum::<f64>()
    };
    t.fees + leg_fees(&t.entries) + leg_fees(&t.exits)
}

/// Weighted-average exit price across exit legs (flat exit in simple mode).
pub fn trade_avg_exit(t: &Trade) -> Option<f64> {
    if t.advanced {
        let exits = serde_json::from_value::<Vec<Leg>>(t.exits.clone()).unwrap_or_default();
        let qty: f64 = exits.iter().map(|l| l.qty).sum();
        (qty > 0.0).then(|| exits.iter().map(|l| l.price * l.qty).sum::<f64>() / qty)
    } else {
        t.exit_price
    }
}

/// Build the report dataset for a filter, in `display_currency`. Reuses
/// `breakdown` for the headline stats and equity curve, then groups the same
/// trades by strategy and category (FX-converted per trade, like the breakdown).
pub async fn report_data(
    pool: &PgPool,
    filter: &TradeFilter,
    display_currency: &str,
) -> anyhow::Result<ReportData> {
    use std::collections::HashMap;

    let breakdown = breakdown(pool, filter, display_currency).await?;
    let strategies = strategy_names(pool).await?;
    let categories = category_names(pool).await?;

    let mut trades = list_trades(pool, filter).await?;
    trades.sort_by_key(|t| t.exit_at.or(t.entry_at).unwrap_or(t.created_at));

    // Group accumulators keyed by the optional owning id (None = "no strategy").
    let mut by_strategy: HashMap<Option<Uuid>, GroupStat> = HashMap::new();
    let mut by_category: HashMap<Option<Uuid>, GroupStat> = HashMap::new();
    let mut rows: Vec<ReportTradeRow> = Vec::with_capacity(trades.len());

    let mut fx = crate::journal_fx::FxCache::new();
    for t in &trades {
        let date = trade_effective_date(t);
        let fees = fx
            .convert(pool, trade_total_fees(t), &t.currency, display_currency, date)
            .await?;
        let net = match t.net_pnl {
            Some(native) => {
                fx.convert(pool, native, &t.currency, display_currency, date).await?
            }
            None => None,
        };

        let strategy_name = t.strategy_id.and_then(|id| strategies.get(&id).cloned());
        let category_name = categories
            .get(&t.category_id)
            .cloned()
            .unwrap_or_else(|| "—".to_string());

        for (map, key, name) in [
            (&mut by_strategy, t.strategy_id, strategy_name.clone()),
            (&mut by_category, Some(t.category_id), Some(category_name.clone())),
        ] {
            let g = map.entry(key).or_insert_with(|| GroupStat {
                name: name.unwrap_or_else(|| "—".to_string()),
                trades: 0,
                closed: 0,
                wins: 0,
                net: 0.0,
                fees: 0.0,
            });
            g.trades += 1;
            if let Some(f) = fees {
                g.fees += f;
            }
            if let Some(n) = net {
                g.closed += 1;
                g.net += n;
                if n > 0.0 {
                    g.wins += 1;
                }
            }
        }

        rows.push(ReportTradeRow {
            date: t.exit_at.or(t.entry_at),
            ticker: t.ticker.clone(),
            side: t.side.clone(),
            qty: trade_entry_qty(t),
            avg_entry: t.avg_entry,
            avg_exit: trade_avg_exit(t),
            currency: t.currency.clone(),
            fees,
            net,
            open: t.net_pnl.is_none(),
            strategy: strategy_name,
            category: category_name,
        });
    }

    // Sort groups by net PnL, best first.
    let sort = |m: HashMap<Option<Uuid>, GroupStat>| -> Vec<GroupStat> {
        let mut v: Vec<GroupStat> = m.into_values().collect();
        v.sort_by(|a, b| b.net.partial_cmp(&a.net).unwrap_or(std::cmp::Ordering::Equal));
        v
    };

    Ok(ReportData {
        breakdown,
        by_strategy: sort(by_strategy),
        by_category: sort(by_category),
        trades: rows,
    })
}

// ── Calendar (daily PnL heatmap) ─────────────────────────────────────────────

/// One calendar cell: realized net PnL (display currency) and trade tallies for a
/// single day, keyed by the trade's effective date (exit, else entry, else creation).
#[derive(Debug, Serialize)]
pub struct CalendarDay {
    /// Local calendar date, "YYYY-MM-DD".
    pub date: String,
    /// Realized net PnL for the day (converted). Excludes still-open trades and
    /// closed trades whose FX rate was unavailable.
    pub net_pnl: f64,
    /// Trades whose effective date falls on this day (open + closed + unconverted).
    pub trades: i64,
    pub wins: i64,
    pub losses: i64,
}

/// The date used to price a trade's FX conversion, and the full effective timestamp
/// used to bucket it into a calendar day: its exit, else entry, else creation.
fn trade_effective_at(t: &Trade) -> OffsetDateTime {
    t.exit_at.or(t.entry_at).unwrap_or(t.created_at)
}

/// Per-day realized-PnL buckets over the filtered trades, expressed in
/// `display_currency`. Read-only aggregation for the PnL calendar heatmap; shares
/// the FX-conversion and effective-date rules with `breakdown`. Days with no trade
/// are simply absent (the frontend fills the month grid). Closed trades whose rate
/// is missing count toward `trades` but not `net_pnl`/`wins`/`losses`.
///
/// `tz_offset_min` is the viewer's UTC offset in minutes as JS `getTimezoneOffset()`
/// reports it — i.e. minutes to add to local time to get UTC (New York DST = 240).
/// Trades are bucketed by their *local* effective day (UTC minus this offset), so the
/// grid matches what the Trades list shows when filtered by the same local date. FX
/// still prices on the UTC effective date (rates are daily; the shift is immaterial).
pub async fn calendar(
    pool: &PgPool,
    filter: &TradeFilter,
    display_currency: &str,
    tz_offset_min: i32,
) -> anyhow::Result<Vec<CalendarDay>> {
    use std::collections::BTreeMap;

    let trades = list_trades(pool, filter).await?;
    let offset = time::Duration::minutes(tz_offset_min as i64);
    let mut fx = crate::journal_fx::FxCache::new();

    struct Bucket {
        net: f64,
        trades: i64,
        wins: i64,
        losses: i64,
    }
    let mut days: BTreeMap<time::Date, Bucket> = BTreeMap::new();

    for t in &trades {
        // Bucket by the viewer's local calendar day; price FX on the UTC date.
        let local_date = (trade_effective_at(t) - offset).date();
        let fx_date = trade_effective_date(t);
        let b = days.entry(local_date).or_insert(Bucket {
            net: 0.0,
            trades: 0,
            wins: 0,
            losses: 0,
        });
        b.trades += 1;
        let Some(native_net) = t.net_pnl else {
            continue; // still open — counts in `trades` only
        };
        // Closed: convert; a missing rate leaves it out of net/wins/losses.
        if let Some(net) =
            fx.convert(pool, native_net, &t.currency, display_currency, fx_date).await?
        {
            b.net += net;
            if net > 0.0 {
                b.wins += 1;
            } else if net < 0.0 {
                b.losses += 1;
            }
        }
    }

    let fmt = time::macros::format_description!("[year]-[month]-[day]");
    Ok(days
        .into_iter()
        .map(|(date, b)| CalendarDay {
            date: date.format(fmt).unwrap_or_default(),
            net_pnl: round_dp(b.net, 6),
            trades: b.trades,
            wins: b.wins,
            losses: b.losses,
        })
        .collect())
}

#[cfg(test)]
mod account_cost_tests {
    use super::*;

    fn at(day: i64) -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH + time::Duration::days(day)
    }

    fn pt(day: i64, cum: f64) -> EquityPoint {
        EquityPoint { at: at(day), equity: 1000.0 + cum, cum_pnl: cum, equity_adjusted: 1000.0 + cum }
    }

    /// Costs before, between and after trades each add a point; the trade line never moves.
    #[test]
    fn costs_shift_only_the_adjusted_line() {
        let curve = vec![pt(1, 0.0), pt(3, 50.0), pt(5, 80.0)];
        let costs = [(at(0), -2.0), (at(4), -3.0), (at(9), 1.0)];
        let out = merge_costs(curve, &costs, 1000.0);
        let got: Vec<(i64, f64, f64)> = out
            .iter()
            .map(|p| ((p.at - OffsetDateTime::UNIX_EPOCH).whole_days(), p.equity, p.equity_adjusted))
            .collect();
        assert_eq!(
            got,
            vec![
                (0, 1000.0, 998.0),
                (1, 1000.0, 998.0),
                (3, 1050.0, 1048.0),
                (4, 1050.0, 1045.0),
                (5, 1080.0, 1075.0),
                (9, 1080.0, 1076.0),
            ]
        );
    }

    #[test]
    fn no_costs_keeps_the_curve() {
        let out = merge_costs(vec![pt(1, 0.0), pt(2, 10.0)], &[], 1000.0);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|p| p.equity == p.equity_adjusted));
    }
}
