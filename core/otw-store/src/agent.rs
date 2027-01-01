//! Storage for the Agent module — a light, provider-agnostic chat agent.
//!
//! Six tables (`agent_*`). v0 (Phases 0–1) uses providers, a single default agent,
//! conversations, and messages; memories/skills tables exist for Phase 3 but their CRUD
//! lands with that phase. No vendor is privileged anywhere — the active provider + model
//! come entirely from user config.
//!
//! Provider API keys are **write-only**: accepted on insert/update, never returned by the
//! read helpers (the [`Provider`] struct has no key field; [`provider_key`] fetches it only
//! for the outbound call path). At rest they are sealed with the app's [`SecretCipher`]
//! (same XChaCha20-Poly1305 + `OTW_SECRET_KEY` scheme as feed secrets), stored as
//! `enc1:<b64 nonce>:<b64 ciphertext>` in the existing TEXT column. Values without the
//! prefix are legacy plaintext: still readable, re-sealed on the next key update.
//!
//! Single-user: no owner scoping.

use anyhow::Context;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use uuid::Uuid;

use crate::crypto::SecretCipher;

mod rfc3339 {
    use serde::Serializer;
    use time::{format_description::well_known::Rfc3339, OffsetDateTime};
    pub fn serialize<S: Serializer>(t: &OffsetDateTime, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&t.format(&Rfc3339).map_err(serde::ser::Error::custom)?)
    }
    pub mod option {
        use serde::Serializer;
        use time::{format_description::well_known::Rfc3339, OffsetDateTime};
        pub fn serialize<S: Serializer>(
            t: &Option<OffsetDateTime>,
            s: S,
        ) -> Result<S::Ok, S::Error> {
            match t {
                Some(t) => s.serialize_str(&t.format(&Rfc3339).map_err(serde::ser::Error::custom)?),
                None => s.serialize_none(),
            }
        }
    }
}

// ── Providers ─────────────────────────────────────────────────────────────────

/// A provider row with the API key omitted (read-safe: never leaks the secret).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Provider {
    pub id: Uuid,
    pub kind: String,
    pub label: String,
    pub base_url: String,
    pub default_model: String,
    pub enabled: bool,
    /// True when a key is stored, without revealing it (drives the "key set" UI badge).
    pub has_key: bool,
    /// Vault item the key resolves from, when plugged from the centralized vault.
    pub api_key_vault_item: Option<Uuid>,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, Default)]
pub struct ProviderInput {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub base_url: String,
    /// Write-only. Empty string on update = leave unchanged; a value replaces it.
    #[serde(default)]
    pub api_key: String,
    /// Reference a centralized vault item instead of pasting a key. Takes precedence
    /// over `api_key` when both are present; setting a direct key clears the reference.
    #[serde(default)]
    pub api_key_vault_item: Option<Uuid>,
    #[serde(default)]
    pub default_model: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

const PROVIDER_COLS: &str = "id, kind, label, base_url, default_model, enabled, \
     (api_key <> '' OR api_key_vault_item IS NOT NULL) AS has_key, api_key_vault_item, \
     created_at, updated_at";

pub async fn list_providers(pool: &PgPool) -> anyhow::Result<Vec<Provider>> {
    let sql = format!("SELECT {PROVIDER_COLS} FROM agent_providers ORDER BY created_at");
    sqlx::query_as::<_, Provider>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing agent providers")
}

pub async fn get_provider(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Provider>> {
    let sql = format!("SELECT {PROVIDER_COLS} FROM agent_providers WHERE id = $1");
    sqlx::query_as::<_, Provider>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching agent provider")
}

// ── Key sealing ───────────────────────────────────────────────────────────────

/// Marker prefix for sealed keys in the `api_key` TEXT column.
const KEY_ENC_PREFIX: &str = "enc1:";

/// Seal a plaintext key for storage. Empty stays empty (no key / leave unchanged).
pub(crate) fn seal_key(cipher: &SecretCipher, plaintext: &str) -> anyhow::Result<String> {
    if plaintext.is_empty() {
        return Ok(String::new());
    }
    let (nonce, ct) = cipher.seal(plaintext)?;
    let b64 = base64::engine::general_purpose::STANDARD;
    Ok(format!("{KEY_ENC_PREFIX}{}:{}", b64.encode(nonce), b64.encode(ct)))
}

/// Open a stored key. Values without the prefix are legacy plaintext.
pub(crate) fn open_key(cipher: &SecretCipher, stored: &str) -> anyhow::Result<String> {
    let Some(rest) = stored.strip_prefix(KEY_ENC_PREFIX) else {
        return Ok(stored.to_string());
    };
    let (n, c) = rest.split_once(':').context("malformed sealed key")?;
    let b64 = base64::engine::general_purpose::STANDARD;
    let nonce = b64.decode(n).context("sealed key nonce b64")?;
    let ct = b64.decode(c).context("sealed key ciphertext b64")?;
    cipher.open(&nonce, &ct)
}

pub async fn add_provider(
    pool: &PgPool,
    cipher: &SecretCipher,
    input: &ProviderInput,
) -> anyhow::Result<Provider> {
    let id = Uuid::new_v4();
    // A vault reference wins over a pasted key: never keep both.
    let sealed = match input.api_key_vault_item {
        Some(_) => String::new(),
        None => seal_key(cipher, &input.api_key)?,
    };
    sqlx::query(
        "INSERT INTO agent_providers (id, kind, label, base_url, api_key, default_model, enabled, api_key_vault_item) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
    )
    .bind(id)
    .bind(&input.kind)
    .bind(&input.label)
    .bind(&input.base_url)
    .bind(sealed)
    .bind(&input.default_model)
    .bind(input.enabled)
    .bind(input.api_key_vault_item)
    .execute(pool)
    .await
    .context("inserting agent provider")?;
    get_provider(pool, id).await?.context("provider vanished after insert")
}

/// Update a provider. An empty `api_key` with no vault reference leaves the stored key
/// unchanged; a vault reference clears any pasted key and vice versa.
pub async fn update_provider(
    pool: &PgPool,
    cipher: &SecretCipher,
    id: Uuid,
    input: &ProviderInput,
) -> anyhow::Result<Option<Provider>> {
    let res = sqlx::query(
        "UPDATE agent_providers SET kind = $2, label = $3, base_url = $4, \
         api_key = CASE WHEN $8::uuid IS NOT NULL THEN '' \
                        WHEN $5 = '' THEN api_key ELSE $5 END, \
         api_key_vault_item = CASE WHEN $8::uuid IS NOT NULL THEN $8 \
                                   WHEN $5 = '' THEN api_key_vault_item ELSE NULL END, \
         default_model = $6, enabled = $7, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&input.kind)
    .bind(&input.label)
    .bind(&input.base_url)
    .bind(seal_key(cipher, &input.api_key)?)
    .bind(&input.default_model)
    .bind(input.enabled)
    .bind(input.api_key_vault_item)
    .execute(pool)
    .await
    .context("updating agent provider")?;
    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_provider(pool, id).await
}

pub async fn delete_provider(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM agent_providers WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .context("deleting agent provider")?;
    Ok(res.rows_affected() > 0)
}

/// Repin a provider and every agent using it onto `model`. Demo-only: the sandbox's
/// seeded model can lose its free tier upstream, so boot resolves a live one and writes
/// it here. Agents that overrode the model with a now-retired slug are moved too —
/// in the demo the override is seeded, not user-chosen.
pub async fn repin_demo_model(pool: &PgPool, provider_id: Uuid, model: &str) -> anyhow::Result<()> {
    let mut tx = pool.begin().await.context("repin: begin")?;
    sqlx::query("UPDATE agent_providers SET default_model = $2, updated_at = now() WHERE id = $1")
        .bind(provider_id)
        .bind(model)
        .execute(&mut *tx)
        .await
        .context("repinning provider default model")?;
    sqlx::query("UPDATE agent_agents SET model = $2 WHERE provider_id = $1 AND model <> ''")
        .bind(provider_id)
        .bind(model)
        .execute(&mut *tx)
        .await
        .context("repinning agent models")?;
    tx.commit().await.context("repin: commit")?;
    Ok(())
}

/// Fetch and unseal the API key for the outbound call path only (never sent to the client).
/// A vault-plugged key resolves through the vault and counts against its vault-wide quota.
pub async fn provider_key(
    pool: &PgPool,
    cipher: &SecretCipher,
    id: Uuid,
) -> anyhow::Result<Option<String>> {
    let row: Option<(String, Option<Uuid>)> =
        sqlx::query_as("SELECT api_key, api_key_vault_item FROM agent_providers WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .context("fetching provider key")?;
    match row {
        None => Ok(None),
        Some((_, Some(item_id))) => Ok(Some(
            crate::vault::open_item(pool, cipher, item_id)
                .await?
                .context("vault item referenced by provider is missing")?,
        )),
        Some((k, None)) => Ok(Some(open_key(cipher, &k)?)),
    }
}

// ── External MCP servers (agent_mcp_servers) ──────────────────────────────────
//
// Remote Streamable-HTTP MCP servers the agent connects OUT to. Auth values are sealed
// with the same cipher as provider keys and are write-only over the API ([`McpServer`]
// exposes only `has_auth`).

/// A server row with the auth value omitted (read-safe).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct McpServer {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub auth_header: String,
    /// True when an auth value is stored, without revealing it.
    pub has_auth: bool,
    /// Vault item the auth value resolves from, when plugged from the centralized vault.
    pub auth_vault_item: Option<Uuid>,
    pub catalog_id: String,
    pub enabled: bool,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, Default)]
pub struct McpServerInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_auth_header")]
    pub auth_header: String,
    /// Write-only. Empty on update = leave unchanged; a value replaces it.
    #[serde(default)]
    pub auth_value: String,
    /// Reference a centralized vault item instead of pasting the auth value. Takes
    /// precedence over `auth_value`; setting a direct value clears the reference.
    #[serde(default)]
    pub auth_vault_item: Option<Uuid>,
    #[serde(default)]
    pub catalog_id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_auth_header() -> String {
    "Authorization".to_string()
}

const MCP_SERVER_COLS: &str = "id, name, url, auth_header, \
    (auth_value <> '' OR auth_vault_item IS NOT NULL) AS has_auth, auth_vault_item, \
    catalog_id, enabled, created_at, updated_at";

pub async fn list_mcp_servers(pool: &PgPool) -> anyhow::Result<Vec<McpServer>> {
    let sql = format!("SELECT {MCP_SERVER_COLS} FROM agent_mcp_servers ORDER BY name");
    sqlx::query_as::<_, McpServer>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing mcp servers")
}

pub async fn get_mcp_server(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<McpServer>> {
    let sql = format!("SELECT {MCP_SERVER_COLS} FROM agent_mcp_servers WHERE id = $1");
    sqlx::query_as::<_, McpServer>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching mcp server")
}

pub async fn add_mcp_server(
    pool: &PgPool,
    cipher: &SecretCipher,
    input: &McpServerInput,
) -> anyhow::Result<McpServer> {
    let id = Uuid::new_v4();
    // A vault reference wins over a pasted value: never keep both.
    let sealed = match input.auth_vault_item {
        Some(_) => String::new(),
        None => seal_key(cipher, &input.auth_value)?,
    };
    sqlx::query(
        "INSERT INTO agent_mcp_servers (id, name, url, auth_header, auth_value, catalog_id, enabled, auth_vault_item) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
    )
    .bind(id)
    .bind(&input.name)
    .bind(&input.url)
    .bind(&input.auth_header)
    .bind(sealed)
    .bind(&input.catalog_id)
    .bind(input.enabled)
    .bind(input.auth_vault_item)
    .execute(pool)
    .await
    .context("inserting mcp server")?;
    get_mcp_server(pool, id).await?.context("mcp server vanished after insert")
}

/// Update a server. An empty `auth_value` with no vault reference leaves the stored
/// value unchanged; a vault reference clears any pasted value and vice versa.
pub async fn update_mcp_server(
    pool: &PgPool,
    cipher: &SecretCipher,
    id: Uuid,
    input: &McpServerInput,
) -> anyhow::Result<Option<McpServer>> {
    let res = sqlx::query(
        "UPDATE agent_mcp_servers SET name = $2, url = $3, auth_header = $4, \
         auth_value = CASE WHEN $8::uuid IS NOT NULL THEN '' \
                           WHEN $5 = '' THEN auth_value ELSE $5 END, \
         auth_vault_item = CASE WHEN $8::uuid IS NOT NULL THEN $8 \
                                WHEN $5 = '' THEN auth_vault_item ELSE NULL END, \
         catalog_id = $6, enabled = $7, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&input.name)
    .bind(&input.url)
    .bind(&input.auth_header)
    .bind(seal_key(cipher, &input.auth_value)?)
    .bind(&input.catalog_id)
    .bind(input.enabled)
    .bind(input.auth_vault_item)
    .execute(pool)
    .await
    .context("updating mcp server")?;
    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_mcp_server(pool, id).await
}

pub async fn delete_mcp_server(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM agent_mcp_servers WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .context("deleting mcp server")?;
    Ok(res.rows_affected() > 0)
}

/// Fetch and unseal a server's auth header + value for the outbound connection only.
/// Returns (header_name, header_value); value is "" when no auth is set. A vault-plugged
/// value resolves through the vault and counts against its vault-wide quota.
pub async fn mcp_server_auth(
    pool: &PgPool,
    cipher: &SecretCipher,
    id: Uuid,
) -> anyhow::Result<Option<(String, String)>> {
    let row: Option<(String, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT auth_header, auth_value, auth_vault_item FROM agent_mcp_servers WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("fetching mcp server auth")?;
    match row {
        None => Ok(None),
        Some((h, _, Some(item_id))) => {
            let v = crate::vault::open_item(pool, cipher, item_id)
                .await?
                .context("vault item referenced by mcp server is missing")?;
            Ok(Some((h, v)))
        }
        Some((h, v, None)) => Ok(Some((h, open_key(cipher, &v)?))),
    }
}

// ── Agents ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Agent {
    pub id: Uuid,
    pub name: String,
    pub system_prompt: String,
    pub provider_id: Option<Uuid>,
    pub model: String,
    pub params: serde_json::Value,
    /// Default MCP token for NEW conversations. The token's per-module permissions
    /// (r/rw/rwd, set in Settings → AI agents) apply directly — no agent-side overlay.
    pub mcp_token_id: Option<Uuid>,
    pub skills: serde_json::Value,
    /// Skip the confirm step on non-destructive writes. Destructive ones (DELETE) always
    /// confirm regardless — see `agent::confirm`.
    pub auto_approve_writes: bool,
    /// Stable identity of a shipped persona ("quant", "pm", …); empty for user-created agents.
    pub slug: String,
    /// True for a row the app seeded — the UI offers "reset to shipped" only for these.
    pub builtin: bool,
    pub is_default: bool,
    /// Output-token cap copied into each NEW conversation (read on the default agent only).
    /// NULL = unlimited.
    pub limit_output_tokens: Option<i32>,
    /// USD cap copied into each NEW conversation. Only enforceable when the provider returns
    /// a price with its usage. NULL = unlimited.
    pub limit_cost_usd: Option<f64>,
    /// Tool rounds one message may spend before the run wraps up. NULL = the built-in default.
    pub max_tool_rounds: Option<i32>,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// What an agent may load. Stored in `agent_agents.skills` as a JSONB array: `["*"]` for
/// [`Shelf::All`], otherwise the skill **ids** on the shelf.
///
/// Ids, not names: the skills pane can rename a skill, and a name-keyed allowlist would drop
/// it from every persona at that moment without a word (migration 0064).
///
/// "All" is a marker rather than the empty array, because an empty shelf is a real thing a
/// user can build in the editor — and the two must not be the same value, or removing the last
/// skill from a persona would silently hand it the entire catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shelf {
    All,
    Only(Vec<Uuid>),
}

/// The marker stored for [`Shelf::All`].
pub const SHELF_ALL: &str = "*";

impl Agent {
    /// The agent's shelf, parsed from the JSONB column. Anything unparseable degrades to
    /// `Only([])` — no skills — rather than to the whole catalog.
    pub fn shelf(&self) -> Shelf {
        let Some(items) = self.skills.as_array() else {
            return Shelf::Only(Vec::new());
        };
        if items.iter().any(|v| v.as_str() == Some(SHELF_ALL)) {
            return Shelf::All;
        }
        Shelf::Only(items.iter().filter_map(|v| v.as_str()?.trim().parse().ok()).collect())
    }
}

const AGENT_COLS: &str = "id, name, system_prompt, provider_id, model, params, mcp_token_id, \
    skills, auto_approve_writes, slug, builtin, is_default, limit_output_tokens, limit_cost_usd, \
    max_tool_rounds, created_at, updated_at";

pub async fn list_agents(pool: &PgPool) -> anyhow::Result<Vec<Agent>> {
    let sql = format!(
        "SELECT {AGENT_COLS} FROM agent_agents ORDER BY is_default DESC, builtin DESC, name"
    );
    sqlx::query_as::<_, Agent>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing agents")
}

/// Insert a shipped persona if its slug is absent. An existing row keeps its name: the seeder
/// runs on every boot, and a user who renamed a persona must not have that reverted under
/// them. Its prompt and skill shelf each follow the shipped one while the user never edited
/// that part (see [`reseed`]), so a new shared rule or a newly declared skill reaches the
/// persona on the next boot. `previous_prompts` are texts an earlier build shipped: a row
/// seeded before the prompt hash existed and still holding one of them was never edited.
/// Restoring shipped content otherwise is [`reset_builtin_agent`], on request only.
pub async fn seed_builtin_agent(
    pool: &PgPool,
    slug: &str,
    name: &str,
    system_prompt: &str,
    previous_prompts: &[String],
    skills: &serde_json::Value,
) -> anyhow::Result<()> {
    let shipped = skills.to_string();
    let hash = shipped_hash(&shipped);
    let prompt_hash = shipped_hash(system_prompt);
    let row: Option<(Uuid, serde_json::Value, Option<String>, String, Option<String>, bool, bool)> =
        sqlx::query_as(
            "SELECT id, skills, shipped_skills_hash, system_prompt, shipped_prompt_hash, \
             created_at = updated_at, builtin FROM agent_agents WHERE slug = $1 AND slug <> ''",
        )
        .bind(slug)
        .fetch_optional(pool)
        .await
        .context("reading builtin agent")?;
    let Some((id, stored, stored_hash, stored_prompt, stored_prompt_hash, untouched, builtin)) = row
    else {
        sqlx::query(
            "INSERT INTO agent_agents (id, name, system_prompt, skills, slug, builtin, \
             shipped_skills_hash, shipped_prompt_hash) VALUES ($1,$2,$3,$4,$5,TRUE,$6,$7) \
             ON CONFLICT (slug) WHERE slug <> '' DO NOTHING",
        )
        .bind(Uuid::new_v4())
        .bind(name)
        .bind(system_prompt)
        .bind(skills)
        .bind(slug)
        .bind(&hash)
        .bind(&prompt_hash)
        .execute(pool)
        .await
        .context("seeding builtin agent")?;
        return Ok(());
    };
    if !builtin {
        return Ok(());
    }
    // Both decisions come from the one read above: refreshing one part bumps updated_at, which
    // would otherwise make the other look edited on a legacy row.
    let shelf = reseed(&stored.to_string(), stored_hash.as_deref(), untouched, &shipped);
    let prompt = reseed_prompt(
        &stored_prompt,
        stored_prompt_hash.as_deref(),
        untouched,
        previous_prompts,
        system_prompt,
    );
    if shelf == Reseed::Edited {
        tracing::debug!("agent seed: {slug} shelf edited, kept");
    }
    if prompt == Reseed::Edited {
        tracing::debug!("agent seed: {slug} prompt edited, kept");
    }
    let (new_shelf, new_prompt) = (shelf == Reseed::Refresh, prompt == Reseed::Refresh);
    if !new_shelf && !new_prompt {
        return Ok(());
    }
    // Guarded on the shelf and prompt just read: an edit landing in between wins.
    sqlx::query(
        "UPDATE agent_agents SET \
           skills = CASE WHEN $2 THEN $3 ELSE skills END, \
           shipped_skills_hash = CASE WHEN $2 THEN $4 ELSE shipped_skills_hash END, \
           system_prompt = CASE WHEN $5 THEN $6 ELSE system_prompt END, \
           shipped_prompt_hash = CASE WHEN $5 THEN $7 ELSE shipped_prompt_hash END, \
           updated_at = now() \
         WHERE id = $1 AND skills = $8 AND system_prompt = $9",
    )
    .bind(id)
    .bind(new_shelf)
    .bind(skills)
    .bind(&hash)
    .bind(new_prompt)
    .bind(system_prompt)
    .bind(&prompt_hash)
    .bind(&stored)
    .bind(&stored_prompt)
    .execute(pool)
    .await
    .context("refreshing builtin agent")?;
    Ok(())
}

/// SHA-256 hex of shipped content, stored next to it by the seeder (migration 0175).
fn shipped_hash(content: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(content.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// What the seeder does with a shipped row that already exists.
#[derive(Debug, PartialEq, Eq)]
enum Reseed {
    /// Already the shipped content, hash recorded: nothing to write.
    Current,
    /// Never edited by the user: bring it up to the shipped content and record its hash.
    Refresh,
    /// The user changed it: leave it, "reset to shipped" is how they opt in.
    Edited,
}

/// `current` is the stored content, `stored_hash` the hash the seeder last wrote with it,
/// `shipped` what this build ships. Content still hashing to `stored_hash` was never edited.
/// A NULL hash predates migration 0175: never edited only if nobody updated the row since it
/// was inserted. Content already equal to the shipped one loses nothing to a refresh.
fn reseed(current: &str, stored_hash: Option<&str>, untouched: bool, shipped: &str) -> Reseed {
    let unedited = match stored_hash {
        Some(h) => shipped_hash(current) == h,
        None => untouched,
    };
    if !unedited && current != shipped {
        return Reseed::Edited;
    }
    if current == shipped && stored_hash == Some(shipped_hash(shipped).as_str()) {
        Reseed::Current
    } else {
        Reseed::Refresh
    }
}

/// [`reseed`] for a prompt. A NULL hash predates the prompt hash: besides an untouched row,
/// a prompt still equal to a text an earlier build shipped was never edited. That case matters
/// because setting a provider or model bumps updated_at without touching the prompt.
fn reseed_prompt(
    current: &str,
    stored_hash: Option<&str>,
    untouched: bool,
    previous: &[String],
    shipped: &str,
) -> Reseed {
    let untouched = untouched || previous.iter().any(|p| p == current);
    reseed(current, stored_hash, untouched, shipped)
}

/// Restore a shipped persona's name, prompt, and skill shelf. Provider, model, params, and
/// token stay as the user set them — those are configuration, not shipped content.
pub async fn reset_builtin_agent(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    system_prompt: &str,
    skills: &serde_json::Value,
) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_agents SET name = $2, system_prompt = $3, skills = $4, \
         shipped_skills_hash = $5, shipped_prompt_hash = $6, updated_at = now() \
         WHERE id = $1 AND builtin",
    )
    .bind(id)
    .bind(name)
    .bind(system_prompt)
    .bind(skills)
    .bind(shipped_hash(&skills.to_string()))
    .bind(shipped_hash(system_prompt))
    .execute(pool)
    .await
    .context("resetting builtin agent")?;
    Ok(res.rows_affected() > 0)
}

/// Resolve skill names to ids, dropping names that do not exist. Used by the seeder, which
/// declares its shelves by name (a `.md` filename is the stable thing in the source tree)
/// while the database stores ids. Declaration order, so the shelf hash is stable across boots.
pub async fn skill_ids_by_name(pool: &PgPool, names: &[&str]) -> anyhow::Result<Vec<Uuid>> {
    let owned: Vec<String> = names.iter().map(|s| s.to_string()).collect();
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM agent_skills WHERE name = ANY($1) ORDER BY array_position($1, name)",
    )
        .bind(&owned)
        .fetch_all(pool)
        .await
        .context("resolving skill names")?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Create a user-owned agent. Never `builtin`, never `is_default`, and its slug stays empty:
/// identity for the seeder belongs to shipped rows only.
pub async fn create_agent(
    pool: &PgPool,
    name: &str,
    system_prompt: &str,
    skills: &serde_json::Value,
) -> anyhow::Result<Agent> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO agent_agents (id, name, system_prompt, skills) VALUES ($1,$2,$3,$4)",
    )
    .bind(id)
    .bind(name)
    .bind(system_prompt)
    .bind(skills)
    .execute(pool)
    .await
    .context("creating agent")?;
    get_agent(pool, id).await?.context("agent vanished after insert")
}

/// Conversations currently held by an agent. Read before a delete so the caller can move them
/// and say how many it moved.
pub async fn conversations_of_agent(pool: &PgPool, agent_id: Uuid) -> anyhow::Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> =
        sqlx::query_as("SELECT id FROM agent_conversations WHERE agent_id = $1 ORDER BY updated_at")
            .bind(agent_id)
            .fetch_all(pool)
            .await
            .context("listing an agent's conversations")?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Move every conversation from one agent to another. The FK is RESTRICT (migration 0064), so
/// this is the step that makes a persona delete possible without destroying its transcripts.
pub async fn reassign_conversations(pool: &PgPool, from: Uuid, to: Uuid) -> anyhow::Result<u64> {
    let res = sqlx::query(
        "UPDATE agent_conversations SET agent_id = $2, updated_at = now() WHERE agent_id = $1",
    )
    .bind(from)
    .bind(to)
    .execute(pool)
    .await
    .context("reassigning conversations")?;
    Ok(res.rows_affected())
}

/// Delete an agent. Refuses the default and any builtin: a builtin would be re-created by the
/// seeder on the next boot, so "deleting" one only looks like it worked until a restart.
/// Callers move the conversations first; the FK refuses otherwise.
pub async fn delete_agent(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM agent_agents WHERE id = $1 AND NOT is_default AND NOT builtin")
        .bind(id)
        .execute(pool)
        .await
        .context("deleting agent")?;
    Ok(res.rows_affected() > 0)
}

/// The single default agent. [`seed_default_agent`] creates it at boot; the insert here only
/// covers a boot whose seeding failed. That row gets an empty prompt recorded as shipped, so
/// it counts as never edited and the next successful seed fills it in.
pub async fn default_agent(pool: &PgPool) -> anyhow::Result<Agent> {
    let sql = format!("SELECT {AGENT_COLS} FROM agent_agents WHERE is_default LIMIT 1");
    if let Some(agent) = sqlx::query_as::<_, Agent>(sqlx::AssertSqlSafe(sql.clone()))
        .fetch_optional(pool)
        .await
        .context("fetching default agent")?
    {
        return Ok(agent);
    }
    insert_default_agent(pool, "").await?;
    sqlx::query_as::<_, Agent>(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .context("fetching default agent after seed")
}

async fn insert_default_agent(pool: &PgPool, system_prompt: &str) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO agent_agents (id, name, system_prompt, skills, is_default, \
         shipped_prompt_hash) VALUES ($1, 'Assistant', $2, $3, TRUE, $4) ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(system_prompt)
    .bind(default_shelf())
    .bind(shipped_hash(system_prompt))
    .execute(pool)
    .await
    .context("seeding default agent")?;
    Ok(())
}

/// Insert the default assistant if absent, or bring its prompt up to `system_prompt` while the
/// user never edited it, by the same rule as a persona prompt (see [`reseed_prompt`]). The
/// prompt is composed by the caller (`agent::builtin::default_prompt` in otw-core) from the
/// same shared rules as the personas. Only the prompt follows the shipped one: name, shelf,
/// provider, and model are the user's.
pub async fn seed_default_agent(
    pool: &PgPool,
    system_prompt: &str,
    previous_prompts: &[String],
) -> anyhow::Result<()> {
    let row: Option<(Uuid, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT id, system_prompt, shipped_prompt_hash, created_at = updated_at \
           FROM agent_agents WHERE is_default LIMIT 1",
    )
    .fetch_optional(pool)
    .await
    .context("reading default agent")?;
    let Some((id, stored, stored_hash, untouched)) = row else {
        return insert_default_agent(pool, system_prompt).await;
    };
    match reseed_prompt(&stored, stored_hash.as_deref(), untouched, previous_prompts, system_prompt)
    {
        Reseed::Current => {}
        Reseed::Edited => tracing::debug!("agent seed: default prompt edited, kept"),
        Reseed::Refresh => {
            // Guarded on the prompt just read: an edit landing in between wins.
            sqlx::query(
                "UPDATE agent_agents SET system_prompt = $2, shipped_prompt_hash = $3, \
                 updated_at = now() WHERE id = $1 AND system_prompt = $4",
            )
            .bind(id)
            .bind(system_prompt)
            .bind(shipped_hash(system_prompt))
            .bind(&stored)
            .execute(pool)
            .await
            .context("refreshing default agent prompt")?;
        }
    }
    Ok(())
}

/// Shelf of the default assistant, as shipped: the whole catalog. With an empty shelf it was
/// never offered `load_skill` and rediscovered the API on every task (migration 0175).
fn default_shelf() -> serde_json::Value {
    serde_json::json!([SHELF_ALL])
}

/// Deserialize a present field (including an explicit `null`) as `Some(...)`. With a plain
/// derive, serde flattens both "absent" and `null` to outer `None`, which made clearing
/// provider_id / mcp_token_id impossible: the UI sends `null` to clear.
pub fn double_option<'de, T, D>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Deserialize::deserialize(d).map(Some)
}

#[derive(Debug, Deserialize, Default)]
pub struct AgentUpdate {
    pub name: Option<String>,
    pub system_prompt: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub provider_id: Option<Option<Uuid>>,
    pub model: Option<String>,
    pub params: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "double_option")]
    pub mcp_token_id: Option<Option<Uuid>>,
    pub skills: Option<serde_json::Value>,
    pub auto_approve_writes: Option<bool>,
    /// New-chat limits: absent = unchanged, null = unlimited.
    #[serde(default, deserialize_with = "double_option")]
    pub limit_output_tokens: Option<Option<i32>>,
    #[serde(default, deserialize_with = "double_option")]
    pub limit_cost_usd: Option<Option<f64>>,
    /// Tool rounds per message: absent = unchanged, null = the built-in default.
    #[serde(default, deserialize_with = "double_option")]
    pub max_tool_rounds: Option<Option<i32>>,
}

pub async fn update_agent(
    pool: &PgPool,
    id: Uuid,
    upd: &AgentUpdate,
) -> anyhow::Result<Option<Agent>> {
    // COALESCE each field so `None` leaves it unchanged. provider_id / mcp_token_id are
    // Option<Option<_>>: outer None = untouched, inner None = explicitly cleared.
    let res = sqlx::query(
        "UPDATE agent_agents SET \
         name = COALESCE($2, name), \
         system_prompt = COALESCE($3, system_prompt), \
         provider_id = CASE WHEN $4 THEN $5 ELSE provider_id END, \
         model = COALESCE($6, model), \
         params = COALESCE($7, params), \
         mcp_token_id = CASE WHEN $8 THEN $9 ELSE mcp_token_id END, \
         skills = COALESCE($10, skills), \
         auto_approve_writes = COALESCE($11, auto_approve_writes), \
         limit_output_tokens = CASE WHEN $12 THEN $13 ELSE limit_output_tokens END, \
         limit_cost_usd = CASE WHEN $14 THEN $15 ELSE limit_cost_usd END, \
         max_tool_rounds = CASE WHEN $16 THEN $17 ELSE max_tool_rounds END, \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(upd.name.as_deref())
    .bind(upd.system_prompt.as_deref())
    .bind(upd.provider_id.is_some())
    .bind(upd.provider_id.flatten())
    .bind(upd.model.as_deref())
    .bind(upd.params.as_ref())
    .bind(upd.mcp_token_id.is_some())
    .bind(upd.mcp_token_id.flatten())
    .bind(upd.skills.as_ref())
    .bind(upd.auto_approve_writes)
    .bind(upd.limit_output_tokens.is_some())
    .bind(upd.limit_output_tokens.flatten())
    .bind(upd.limit_cost_usd.is_some())
    .bind(upd.limit_cost_usd.flatten())
    .bind(upd.max_tool_rounds.is_some())
    .bind(upd.max_tool_rounds.flatten())
    .execute(pool)
    .await
    .context("updating agent")?;
    if res.rows_affected() == 0 {
        return Ok(None);
    }
    let sql = format!("SELECT {AGENT_COLS} FROM agent_agents WHERE id = $1");
    sqlx::query_as::<_, Agent>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching agent after update")
}

pub async fn get_agent(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Agent>> {
    let sql = format!("SELECT {AGENT_COLS} FROM agent_agents WHERE id = $1");
    sqlx::query_as::<_, Agent>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching agent")
}

// ── Conversations ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Conversation {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub title: String,
    pub summary: String,
    /// How many of the oldest messages are already folded into `summary` (watermark).
    pub summary_covers: i32,
    /// This conversation's tools envelope (NULL = chat only). Prefilled at creation from
    /// the agent's default token, then switchable per conversation.
    pub mcp_token_id: Option<Uuid>,
    /// External MCP servers enabled for this conversation (JSONB array of server UUIDs;
    /// stale ids from deleted servers are ignored at run time).
    pub mcp_servers: serde_json::Value,
    /// Simulations this conversation has spent (see [`BACKTEST_RUN_BUDGET`]).
    pub backtest_runs: i32,
    /// Provider override for this conversation. NULL = inherit (persona → default agent).
    pub provider_id: Option<Uuid>,
    /// Model override for this conversation. Empty = inherit.
    pub model: String,
    /// This chat's output-token cap (NULL = unlimited). Copied from the default agent at
    /// creation, adjustable per chat.
    pub limit_output_tokens: Option<i32>,
    /// This chat's USD cap (NULL = unlimited); counts provider-reported prices only.
    pub limit_cost_usd: Option<f64>,
    /// Long-term memory on for this chat: index in the prompt, memory tools available.
    pub memory_enabled: bool,
    /// `chat`, or `lab` for a Lab agent run's conversation (kept out of the chat list).
    pub kind: String,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "rfc3339")]
    pub updated_at: OffsetDateTime,
    /// When the last message landed; `None` for an empty conversation. Not `updated_at`,
    /// which a rename or a token switch also moves.
    #[serde(with = "rfc3339::option")]
    pub last_message_at: Option<OffsetDateTime>,
}

impl Conversation {
    /// The conversation's external-server ids, parsed from the JSONB array.
    pub fn server_ids(&self) -> Vec<Uuid> {
        self.mcp_servers
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().and_then(|s| s.parse().ok())).collect())
            .unwrap_or_default()
    }
}

const CONV_COLS: &str = "id, agent_id, title, summary, summary_covers, mcp_token_id, \
    mcp_servers, backtest_runs, provider_id, model, limit_output_tokens, limit_cost_usd, \
    memory_enabled, kind, created_at, updated_at, \
    (SELECT MAX(m.created_at) FROM agent_messages m \
     WHERE m.conversation_id = agent_conversations.id) AS last_message_at";

/// Simulations one conversation may spend (R11). A grid search is N runs and nothing bounded
/// the N: an agent told to "optimise this" would happily burn an afternoon of CPU and hand
/// back the best of 200 trials as if it meant something. Counted per conversation rather than
/// per turn, because that is the unit a p-hacking session actually happens in.
pub const BACKTEST_RUN_BUDGET: i32 = 60;

/// Charge `n` simulations to a conversation, **only if the budget can absorb them**.
/// `Ok(total)` when charged (before the work runs: a simulation that fails still burned the
/// CPU), `Err(remaining)` when it does not fit and nothing was charged.
///
/// The conditional charge is the point: billing a request that the same call then refuses
/// means three oversized sweeps leave a conversation at 116/60 without a single simulation
/// having run. The budget exists to bound CPU, not to punish an over-ambitious first guess —
/// so a refusal costs nothing and reports what is still available.
pub async fn charge_backtest_runs(
    pool: &PgPool,
    id: Uuid,
    n: i32,
) -> anyhow::Result<Result<i32, i32>> {
    let charged: Option<(i32,)> = sqlx::query_as(
        "UPDATE agent_conversations SET backtest_runs = backtest_runs + $2 \
         WHERE id = $1 AND backtest_runs + $2 <= $3 RETURNING backtest_runs",
    )
    .bind(id)
    .bind(n)
    .bind(BACKTEST_RUN_BUDGET)
    .fetch_optional(pool)
    .await
    .context("charging the backtest budget")?;
    if let Some(row) = charged {
        return Ok(Ok(row.0));
    }
    let spent: Option<(i32,)> =
        sqlx::query_as("SELECT backtest_runs FROM agent_conversations WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .context("reading the backtest budget")?;
    let spent = spent.map(|r| r.0).unwrap_or(0);
    Ok(Err((BACKTEST_RUN_BUDGET - spent).max(0)))
}

/// The chat's conversations: a Lab run's own conversation is the Lab's and is not listed.
pub async fn list_conversations(pool: &PgPool) -> anyhow::Result<Vec<Conversation>> {
    let sql = format!(
        "SELECT {CONV_COLS} FROM agent_conversations WHERE kind = 'chat' ORDER BY updated_at DESC"
    );
    sqlx::query_as::<_, Conversation>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing conversations")
}

pub async fn get_conversation(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Conversation>> {
    let sql = format!("SELECT {CONV_COLS} FROM agent_conversations WHERE id = $1");
    sqlx::query_as::<_, Conversation>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching conversation")
}

/// Create a conversation; `mcp_token_id` is the agent's default token, snapshotted here so
/// later default changes don't retroactively rewire existing conversations.
pub async fn create_conversation(
    pool: &PgPool,
    agent_id: Uuid,
    mcp_token_id: Option<Uuid>,
) -> anyhow::Result<Conversation> {
    let id = Uuid::new_v4();
    // The default agent's new-chat limits are snapshotted here, like the token.
    sqlx::query(
        "INSERT INTO agent_conversations \
         (id, agent_id, mcp_token_id, limit_output_tokens, limit_cost_usd) \
         SELECT $1, $2, $3, \
                (SELECT limit_output_tokens FROM agent_agents WHERE is_default), \
                (SELECT limit_cost_usd FROM agent_agents WHERE is_default)",
    )
        .bind(id)
        .bind(agent_id)
        .bind(mcp_token_id)
        .execute(pool)
        .await
        .context("creating conversation")?;
    get_conversation(pool, id).await?.context("conversation vanished after insert")
}

/// A Lab run's conversation: kind `lab`, the token given (none means Lab tools only) and no
/// spend limit unless the caller sets one; nothing is snapshotted from the chat defaults.
pub async fn create_lab_conversation(
    pool: &PgPool,
    agent_id: Uuid,
    mcp_token_id: Option<Uuid>,
    title: &str,
) -> anyhow::Result<Conversation> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO agent_conversations (id, agent_id, mcp_token_id, title, kind) \
         VALUES ($1, $2, $3, $4, 'lab')",
    )
    .bind(id)
    .bind(agent_id)
    .bind(mcp_token_id)
    .bind(title)
    .execute(pool)
    .await
    .context("creating lab conversation")?;
    get_conversation(pool, id).await?.context("conversation vanished after insert")
}

/// Replace a conversation's external-server selection.
pub async fn set_conversation_servers(
    pool: &PgPool,
    id: Uuid,
    servers: &[Uuid],
) -> anyhow::Result<bool> {
    let arr = serde_json::json!(servers.iter().map(|u| u.to_string()).collect::<Vec<_>>());
    let res = sqlx::query(
        "UPDATE agent_conversations SET mcp_servers = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(arr)
    .execute(pool)
    .await
    .context("setting conversation servers")?;
    Ok(res.rows_affected() > 0)
}

/// Switch a conversation's tools envelope (None = chat only).
/// Repoint a conversation at another agent. The switch applies to later turns only — the
/// caller records a marker in the transcript so the earlier ones stay attributable.
pub async fn set_conversation_agent(pool: &PgPool, id: Uuid, agent_id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_conversations SET agent_id = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(agent_id)
    .execute(pool)
    .await
    .context("setting conversation agent")?;
    Ok(res.rows_affected() > 0)
}

/// Set this conversation's provider and/or model override. `None` leaves a field alone;
/// `Some(None)` / an empty model clears the override back to "inherit".
pub async fn set_conversation_model(
    pool: &PgPool,
    id: Uuid,
    provider_id: Option<Option<Uuid>>,
    model: Option<&str>,
) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_conversations SET \
         provider_id = CASE WHEN $2 THEN $3 ELSE provider_id END, \
         model = COALESCE($4, model), \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(provider_id.is_some())
    .bind(provider_id.flatten())
    .bind(model)
    .execute(pool)
    .await
    .context("setting conversation model")?;
    Ok(res.rows_affected() > 0)
}

pub async fn set_conversation_token(
    pool: &PgPool,
    id: Uuid,
    token: Option<Uuid>,
) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_conversations SET mcp_token_id = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(token)
    .execute(pool)
    .await
    .context("setting conversation token")?;
    Ok(res.rows_affected() > 0)
}

/// Set this chat's spend limits (`None` = unlimited). Both are written together: the chat
/// edits them as one pair.
pub async fn set_conversation_limits(
    pool: &PgPool,
    id: Uuid,
    output_tokens: Option<i32>,
    cost_usd: Option<f64>,
) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_conversations SET limit_output_tokens = $2, limit_cost_usd = $3 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(output_tokens)
    .bind(cost_usd)
    .execute(pool)
    .await
    .context("setting conversation limits")?;
    Ok(res.rows_affected() > 0)
}

/// Turn long-term memory on or off for one chat.
pub async fn set_conversation_memory(pool: &PgPool, id: Uuid, enabled: bool) -> anyhow::Result<bool> {
    let res = sqlx::query("UPDATE agent_conversations SET memory_enabled = $2 WHERE id = $1")
        .bind(id)
        .bind(enabled)
        .execute(pool)
        .await
        .context("setting conversation memory")?;
    Ok(res.rows_affected() > 0)
}

pub async fn rename_conversation(pool: &PgPool, id: Uuid, title: &str) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_conversations SET title = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(title)
    .execute(pool)
    .await
    .context("renaming conversation")?;
    Ok(res.rows_affected() > 0)
}

/// Set the title only if it is still blank (auto-title from the first user message).
pub async fn set_title_if_empty(pool: &PgPool, id: Uuid, title: &str) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE agent_conversations SET title = $2 WHERE id = $1 AND title = ''",
    )
    .bind(id)
    .bind(title)
    .execute(pool)
    .await
    .context("auto-titling conversation")?;
    Ok(())
}

pub async fn touch_conversation(pool: &PgPool, id: Uuid) -> anyhow::Result<()> {
    sqlx::query("UPDATE agent_conversations SET updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .context("touching conversation")?;
    Ok(())
}

pub async fn delete_conversation(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM agent_conversations WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .context("deleting conversation")?;
    Ok(res.rows_affected() > 0)
}

/// Store the rolling summary of older turns plus the watermark of how many of the oldest
/// messages it now covers.
pub async fn set_summary(
    pool: &PgPool,
    id: Uuid,
    summary: &str,
    covers: i32,
) -> anyhow::Result<()> {
    sqlx::query("UPDATE agent_conversations SET summary = $2, summary_covers = $3 WHERE id = $1")
        .bind(id)
        .bind(summary)
        .bind(covers)
        .execute(pool)
        .await
        .context("setting conversation summary")?;
    Ok(())
}

// ── Messages ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub role: String,
    pub content: serde_json::Value,
    pub input_tokens: i32,
    pub output_tokens: i32,
    /// Prompt tokens written to the provider's cache this turn (billed above input rate).
    #[serde(default)]
    pub cache_write_tokens: i32,
    /// Prompt tokens served from that cache (billed at a fraction of the input rate).
    #[serde(default)]
    pub cache_read_tokens: i32,
    /// Model that produced this turn (empty on unbilled rows and rows predating the stamp).
    #[serde(default)]
    pub model: String,
    /// Persona that produced this turn; None when unstamped or the persona was deleted.
    #[serde(default)]
    pub agent_id: Option<Uuid>,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
}

const MSG_COLS: &str = "id, conversation_id, role, content, input_tokens, output_tokens, \
    cache_write_tokens, cache_read_tokens, model, agent_id, created_at";

/// What produced a billed turn, stamped on the row. Model, provider and persona are all
/// switchable on the conversation, so reading them back through it would re-attribute the
/// whole history to the latest choice. Empty/None on every row that costs nothing.
#[derive(Debug, Clone, Default)]
pub struct MsgOrigin {
    pub model: String,
    pub provider_id: Option<Uuid>,
    pub agent_id: Option<Uuid>,
    /// What the turn was spent on: `None` is the chat, `Some("lab")` a Lab agent run.
    pub source: Option<String>,
}

/// What one turn cost, as the provider reported it. A struct rather than four positional
/// arguments: the cache pair is meaningless without the other two, and three of the four
/// call sites record a message that cost nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct MsgTokens {
    pub input: i32,
    pub output: i32,
    pub cache_write: i32,
    pub cache_read: i32,
    /// USD as reported by the provider; `None` when it sent no price.
    pub cost_usd: Option<f64>,
}

pub async fn list_messages(pool: &PgPool, conversation_id: Uuid) -> anyhow::Result<Vec<Message>> {
    let sql = format!(
        "SELECT {MSG_COLS} FROM agent_messages WHERE conversation_id = $1 ORDER BY created_at"
    );
    sqlx::query_as::<_, Message>(sqlx::AssertSqlSafe(sql))
        .bind(conversation_id)
        .fetch_all(pool)
        .await
        .context("listing messages")
}

/// Append a message; returns the stored row. Also bumps the conversation's updated_at.
pub async fn add_message(
    pool: &PgPool,
    conversation_id: Uuid,
    role: &str,
    content: &serde_json::Value,
    tokens: MsgTokens,
    origin: &MsgOrigin,
) -> anyhow::Result<Message> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO agent_messages \
         (id, conversation_id, role, content, input_tokens, output_tokens, \
          cache_write_tokens, cache_read_tokens, model, provider_id, agent_id, cost_usd, source) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)",
    )
    .bind(id)
    .bind(conversation_id)
    .bind(role)
    .bind(content)
    .bind(tokens.input)
    .bind(tokens.output)
    .bind(tokens.cache_write)
    .bind(tokens.cache_read)
    .bind(&origin.model)
    .bind(origin.provider_id)
    .bind(origin.agent_id)
    .bind(tokens.cost_usd)
    .bind(origin.source.as_deref().unwrap_or("chat"))
    .execute(pool)
    .await
    .context("inserting message")?;
    touch_conversation(pool, conversation_id).await?;
    let sql = format!("SELECT {MSG_COLS} FROM agent_messages WHERE id = $1");
    sqlx::query_as::<_, Message>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(pool)
        .await
        .context("fetching message after insert")
}

/// Sum of tokens used across a conversation (for the usage badge). Cache reads are counted
/// apart: they are prompt tokens the provider did not re-process, so folding them into the
/// input total would report a cost that was never paid.
pub async fn conversation_tokens(pool: &PgPool, conversation_id: Uuid) -> anyhow::Result<MsgTokens> {
    let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>, Option<f64>) = sqlx::query_as(
        "SELECT SUM(input_tokens), SUM(output_tokens), SUM(cache_write_tokens), \
                SUM(cache_read_tokens), SUM(cost_usd) \
           FROM agent_messages WHERE conversation_id = $1",
    )
    .bind(conversation_id)
    .fetch_one(pool)
    .await
    .context("summing conversation tokens")?;
    Ok(MsgTokens {
        input: row.0.unwrap_or(0) as i32,
        output: row.1.unwrap_or(0) as i32,
        cache_write: row.2.unwrap_or(0) as i32,
        cache_read: row.3.unwrap_or(0) as i32,
        cost_usd: row.4,
    })
}

/// The prompt size the provider actually billed on the most recent assistant turn, cache
/// reads included (they are prompt tokens: cheap, but they still occupy the window).
///
/// This is what the summarizer trips on. A chars/4 estimate over the stored messages misses
/// the system prompt, the tool schemas and the module catalog entirely, and mis-measures JSON
/// on top — it can be off by 3x on exactly the conversations that need compacting.
pub async fn last_prompt_tokens(
    pool: &PgPool,
    conversation_id: Uuid,
) -> anyhow::Result<Option<i32>> {
    let row: Option<(i32, i32)> = sqlx::query_as(
        "SELECT input_tokens, cache_read_tokens FROM agent_messages \
          WHERE conversation_id = $1 AND role = 'assistant' AND input_tokens > 0 \
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(conversation_id)
    .fetch_optional(pool)
    .await
    .context("reading last prompt size")?;
    Ok(row.map(|(input, cached)| input + cached))
}

// ── Usage breakdown ───────────────────────────────────────────────────────────
//
// Reads back what the agent actually spent, from the stamps `add_message` writes. Only
// assistant rows are billed: one row per provider turn, tool rounds included, which is why
// "requests" is their count and not the number of user messages.

/// One bucket or one dimension value of the breakdown. `key` identifies the row for the
/// client (a date, a model id, a uuid); `label` is what to print.
#[derive(Debug, Clone, Serialize)]
pub struct UsageRow {
    pub key: String,
    pub label: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_write_tokens: i64,
    pub cache_read_tokens: i64,
    pub requests: i64,
}

/// The whole report: a time series plus the same totals cut three ways.
#[derive(Debug, Clone, Serialize)]
pub struct UsageReport {
    pub series: Vec<UsageRow>,
    pub by_persona: Vec<UsageRow>,
    pub by_model: Vec<UsageRow>,
    pub by_provider: Vec<UsageRow>,
    /// The same totals by what they were spent on: `chat` or `lab`.
    pub by_source: Vec<UsageRow>,
}

/// Raw aggregate shape shared by every grouping: (key, label, in, out, cache_write,
/// cache_read, requests).
type AggRow = (Option<String>, Option<String>, Option<i64>, Option<i64>, Option<i64>, Option<i64>, i64);

fn to_rows(rows: Vec<AggRow>, unknown: &str) -> Vec<UsageRow> {
    rows.into_iter()
        .map(|(key, label, i, o, cw, cr, n)| {
            let key = key.unwrap_or_default();
            let label = label
                .filter(|l| !l.trim().is_empty())
                .unwrap_or_else(|| unknown.to_string());
            UsageRow {
                key,
                label,
                input_tokens: i.unwrap_or(0),
                output_tokens: o.unwrap_or(0),
                cache_write_tokens: cw.unwrap_or(0),
                cache_read_tokens: cr.unwrap_or(0),
                requests: n,
            }
        })
        .collect()
}

/// The four sums, written once: every grouping totals the same columns.
const USAGE_SUMS: &str = "SUM(m.input_tokens), SUM(m.output_tokens), \
    SUM(m.cache_write_tokens), SUM(m.cache_read_tokens), COUNT(*)";

/// Usage since `from`, bucketed by day or hour in the caller's timezone.
///
/// `bucket` is an identifier interpolated into the SQL, so it is matched against a closed set
/// rather than passed through; `tz_minutes` is the client's offset from UTC, applied to the
/// timestamp before truncation so "today" means the user's today and not the server's.
pub async fn usage_breakdown(
    pool: &PgPool,
    from: OffsetDateTime,
    bucket: &str,
    tz_minutes: i32,
    unknown: &str,
) -> anyhow::Result<UsageReport> {
    let unit = match bucket {
        "hour" => "hour",
        _ => "day",
    };
    // Offsets beyond a day are not a timezone, they are a typo.
    let tz = tz_minutes.clamp(-14 * 60, 14 * 60);

    let series_sql = format!(
        "SELECT to_char(date_trunc('{unit}', m.created_at + make_interval(mins => $2)), \
                        'YYYY-MM-DD\"T\"HH24:MI'), \
                NULL::text, {USAGE_SUMS} \
           FROM agent_messages m \
          WHERE m.role = 'assistant' AND m.created_at >= $1 \
          GROUP BY 1 ORDER BY 1"
    );
    let series: Vec<AggRow> = sqlx::query_as(sqlx::AssertSqlSafe(series_sql))
        .bind(from)
        .bind(tz)
        .fetch_all(pool)
        .await
        .context("usage series")?;

    let persona_sql = format!(
        "SELECT COALESCE(m.agent_id::text, ''), a.name, {USAGE_SUMS} \
           FROM agent_messages m LEFT JOIN agent_agents a ON a.id = m.agent_id \
          WHERE m.role = 'assistant' AND m.created_at >= $1 \
          GROUP BY m.agent_id, a.name ORDER BY 7 DESC"
    );
    let by_persona: Vec<AggRow> = sqlx::query_as(sqlx::AssertSqlSafe(persona_sql))
        .bind(from)
        .fetch_all(pool)
        .await
        .context("usage by persona")?;

    // The model is a plain string: it is the id the provider was called with, and it stays
    // meaningful even for a model that has since been removed from the account.
    let model_sql = format!(
        "SELECT m.model, NULLIF(m.model, ''), {USAGE_SUMS} \
           FROM agent_messages m \
          WHERE m.role = 'assistant' AND m.created_at >= $1 \
          GROUP BY m.model ORDER BY 7 DESC"
    );
    let by_model: Vec<AggRow> = sqlx::query_as(sqlx::AssertSqlSafe(model_sql))
        .bind(from)
        .fetch_all(pool)
        .await
        .context("usage by model")?;

    let provider_sql = format!(
        "SELECT COALESCE(m.provider_id::text, ''), p.label, {USAGE_SUMS} \
           FROM agent_messages m LEFT JOIN agent_providers p ON p.id = m.provider_id \
          WHERE m.role = 'assistant' AND m.created_at >= $1 \
          GROUP BY m.provider_id, p.label ORDER BY 7 DESC"
    );
    let by_provider: Vec<AggRow> = sqlx::query_as(sqlx::AssertSqlSafe(provider_sql))
        .bind(from)
        .fetch_all(pool)
        .await
        .context("usage by provider")?;

    let source_sql = format!(
        "SELECT m.source, m.source, {USAGE_SUMS} \
           FROM agent_messages m \
          WHERE m.role = 'assistant' AND m.created_at >= $1 \
          GROUP BY m.source ORDER BY 7 DESC"
    );
    let by_source: Vec<AggRow> = sqlx::query_as(sqlx::AssertSqlSafe(source_sql))
        .bind(from)
        .fetch_all(pool)
        .await
        .context("usage by source")?;

    Ok(UsageReport {
        series: to_rows(series, ""),
        by_persona: to_rows(by_persona, unknown),
        by_model: to_rows(by_model, unknown),
        by_provider: to_rows(by_provider, unknown),
        by_source: to_rows(by_source, unknown),
    })
}

/// Format an OffsetDateTime as RFC3339 (used by the md export).
pub fn rfc3339_string(t: &OffsetDateTime) -> String {
    t.format(&Rfc3339).unwrap_or_default()
}

// ── Long-term memory (agent_memories) ─────────────────────────────────────────
//
// Small md facts the agent writes via `memory_write`. The index (slug + description) is
// injected into the system prompt each run; the full body is fetched with `memory_read`.
// Hard caps keep it light (count + per-memory size), enforced by the API/tool layer.

/// Max stored memories; a new write past this is rejected (the agent must prune first).
pub const MEMORY_MAX_COUNT: i64 = 200;
/// Max characters per memory body.
pub const MEMORY_MAX_LEN: usize = 4000;
/// Max characters per slug. Slugs appear in every system prompt (the memory index).
pub const MEMORY_MAX_SLUG: usize = 64;
/// Max characters per description — ALL descriptions ride in every system prompt, and
/// `memory_write` is model-callable, so an uncapped field is a prompt-bloat vector.
pub const MEMORY_MAX_DESC: usize = 200;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Memory {
    pub id: Uuid,
    pub slug: String,
    pub description: String,
    pub content: String,
    pub kind: String,
    /// Which persona wrote it (NULL = the user, or an agent since deleted).
    pub agent_id: Option<Uuid>,
    /// That persona's name, resolved for display. Not a column.
    #[sqlx(default)]
    pub agent_name: Option<String>,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Last time the agent read it. NULL = written and never recalled since.
    #[serde(with = "rfc3339::option")]
    pub last_used_at: Option<OffsetDateTime>,
}

/// Columns + the persona name, joined for display. `m.` prefixes are required: `id` and `name`
/// exist on both sides of the join.
const MEMORY_COLS: &str = "m.id, m.slug, m.description, m.content, m.kind, m.agent_id, \
    a.name AS agent_name, m.created_at, m.updated_at, m.last_used_at";
const MEMORY_FROM: &str = "FROM agent_memories m LEFT JOIN agent_agents a ON a.id = m.agent_id";

pub async fn list_memories(pool: &PgPool) -> anyhow::Result<Vec<Memory>> {
    let sql = format!("SELECT {MEMORY_COLS} {MEMORY_FROM} ORDER BY m.updated_at DESC");
    sqlx::query_as::<_, Memory>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing memories")
}

pub async fn get_memory(pool: &PgPool, slug: &str) -> anyhow::Result<Option<Memory>> {
    let sql = format!("SELECT {MEMORY_COLS} {MEMORY_FROM} WHERE m.slug = $1");
    sqlx::query_as::<_, Memory>(sqlx::AssertSqlSafe(sql))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .context("fetching memory")
}

pub async fn count_memories(pool: &PgPool) -> anyhow::Result<i64> {
    let row: (i64,) = sqlx::query_as("SELECT count(*) FROM agent_memories")
        .fetch_one(pool)
        .await
        .context("counting memories")?;
    Ok(row.0)
}

/// The compact index (slug + description + writing persona) injected into the system prompt.
/// The persona rides along because memory is one shared store: without it, a preference the
/// day trader recorded about one session reads to the PM as a standing fact about the book.
///
/// Ordered newest-first and capped by the caller. The order is deliberately independent of
/// reads: it is the head of the cached prompt prefix, so ranking it by recency of USE would
/// reshuffle it on every run and throw away the cache it sits in.
pub async fn memory_index(pool: &PgPool) -> anyhow::Result<Vec<(String, String, Option<String>)>> {
    let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT m.slug, m.description, a.name FROM agent_memories m \
           LEFT JOIN agent_agents a ON a.id = m.agent_id ORDER BY m.updated_at DESC",
    )
    .fetch_all(pool)
    .await
    .context("loading memory index")?;
    Ok(rows)
}

/// Substring search over slug, description and body — what makes an index that no longer
/// lists every description still usable: the agent can find a memory it cannot see.
/// Case-insensitive, newest-first, caller-capped.
pub async fn search_memories(
    pool: &PgPool,
    query: &str,
    limit: i64,
) -> anyhow::Result<Vec<(String, String, Option<String>)>> {
    let pattern = format!("%{}%", query.trim().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
    let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT m.slug, m.description, a.name FROM agent_memories m \
           LEFT JOIN agent_agents a ON a.id = m.agent_id \
          WHERE m.slug ILIKE $1 OR m.description ILIKE $1 OR m.content ILIKE $1 \
          ORDER BY m.updated_at DESC LIMIT $2",
    )
    .bind(&pattern)
    .bind(limit)
    .fetch_all(pool)
    .await
    .context("searching memories")?;
    Ok(rows)
}

/// Stamp a memory as read. Feeds the prune suggestion, nothing else: it must never reorder
/// the injected index (see [`memory_index`]).
pub async fn touch_memory(pool: &PgPool, slug: &str) -> anyhow::Result<()> {
    sqlx::query("UPDATE agent_memories SET last_used_at = now() WHERE slug = $1")
        .bind(slug)
        .execute(pool)
        .await
        .context("stamping memory use")?;
    Ok(())
}

/// The least recently useful memories: never read first, then longest unread. Named in the
/// "memory is full" error so the answer is a shortlist to confirm, not a dead end.
pub async fn stale_memories(pool: &PgPool, limit: i64) -> anyhow::Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT slug FROM agent_memories \
          ORDER BY last_used_at ASC NULLS FIRST, updated_at ASC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
    .context("listing stale memories")?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

/// Upsert a memory by slug (create or replace). Returns the stored row.
///
/// `agent_id` is the persona that wrote it; `None` means the user did (a UI edit clears the
/// stamp, which is correct — the fact is now the user's, whoever first wrote it).
pub async fn upsert_memory(
    pool: &PgPool,
    slug: &str,
    description: &str,
    content: &str,
    kind: &str,
    agent_id: Option<Uuid>,
) -> anyhow::Result<Memory> {
    sqlx::query(
        "INSERT INTO agent_memories (slug, description, content, kind, agent_id) \
         VALUES ($1,$2,$3,$4,$5) \
         ON CONFLICT (slug) DO UPDATE SET description = $2, content = $3, kind = $4, \
         agent_id = $5, updated_at = now()",
    )
    .bind(slug)
    .bind(description)
    .bind(content)
    .bind(kind)
    .bind(agent_id)
    .execute(pool)
    .await
    .context("upserting memory")?;
    get_memory(pool, slug).await?.context("memory vanished after upsert")
}

pub async fn delete_memory(pool: &PgPool, slug: &str) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM agent_memories WHERE slug = $1")
        .bind(slug)
        .execute(pool)
        .await
        .context("deleting memory")?;
    Ok(res.rows_affected() > 0)
}

// ── Skills (agent_skills) ─────────────────────────────────────────────────────
//
// SKILL.md-like md instructions. The catalog (name + description of enabled skills) is
// injected into the system prompt; the full body is loaded on demand via `load_skill`.

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Skill {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub body: String,
    pub enabled: bool,
    pub builtin: bool,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "rfc3339")]
    pub updated_at: OffsetDateTime,
}

const SKILL_COLS: &str = "id, name, description, body, enabled, builtin, created_at, updated_at";

/// Where a skill body stops being a procedure. Only a warning in the editor — a long body is
/// a design smell (the skill should point at a document), not an error.
pub const SKILL_BODY_WARN_CHARS: usize = 8_000;
/// Hard cap. A loaded skill lands whole in the context window, so an unbounded body is a way
/// to spend the entire budget on instructions and leave none for the task.
pub const SKILL_BODY_MAX_CHARS: usize = 40_000;

pub async fn list_skills(pool: &PgPool) -> anyhow::Result<Vec<Skill>> {
    let sql = format!("SELECT {SKILL_COLS} FROM agent_skills ORDER BY name");
    sqlx::query_as::<_, Skill>(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .context("listing skills")
}

pub async fn get_skill(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Skill>> {
    let sql = format!("SELECT {SKILL_COLS} FROM agent_skills WHERE id = $1");
    sqlx::query_as::<_, Skill>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("fetching skill")
}

/// Fetch an enabled skill's body by name (for `load_skill`).
pub async fn skill_body(pool: &PgPool, name: &str) -> anyhow::Result<Option<String>> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT body FROM agent_skills WHERE name = $1 AND enabled")
            .bind(name)
            .fetch_optional(pool)
            .await
            .context("fetching skill body")?;
    Ok(row.map(|(b,)| b))
}

/// The skill catalog (name + description) one agent can see: enabled skills, narrowed to the
/// agent's allowlist. An empty `allow` means no narrowing — every enabled skill, which is what
/// an agent without a curated shelf gets.
///
/// This is the single source of truth for "which skills exist for this run": the caller feeds
/// it to both the system prompt and the `load_skill` tool, so the advertised catalog and the
/// loadable set can never drift apart.
pub async fn skill_catalog(
    pool: &PgPool,
    shelf: &Shelf,
) -> anyhow::Result<Vec<(String, String)>> {
    let rows: Vec<(String, String)> = match shelf {
        Shelf::All => {
            sqlx::query_as("SELECT name, description FROM agent_skills WHERE enabled ORDER BY name")
                .fetch_all(pool)
                .await
        }
        Shelf::Only(ids) if ids.is_empty() => return Ok(Vec::new()),
        Shelf::Only(ids) => {
            sqlx::query_as(
                "SELECT name, description FROM agent_skills WHERE enabled AND id = ANY($1) \
                 ORDER BY name",
            )
            .bind(ids)
            .fetch_all(pool)
            .await
        }
    }
    .context("loading skill catalog")?;
    Ok(rows)
}

/// How many agents hold each skill on their shelf, by skill id. The skills pane shows this
/// next to every row: a body edit lands in every persona that declared it, and a delete takes
/// it out of all of them, so neither should be done blind.
pub async fn skill_usage(pool: &PgPool) -> anyhow::Result<Vec<(Uuid, i64)>> {
    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT (s.id) AS id, count(a.id) AS uses \
           FROM agent_skills s \
           LEFT JOIN agent_agents a ON a.skills @> to_jsonb(s.id::text) \
          GROUP BY s.id",
    )
    .fetch_all(pool)
    .await
    .context("counting skill usage")?;
    Ok(rows)
}

/// Drop a skill id from every agent's shelf. Called when the skill row goes: a stale id just
/// vanishes from the catalog join, but leaving it turns a shelf into a list of things that no
/// longer exist, and the editor would show the persona holding a skill it cannot load.
pub async fn purge_skill_from_shelves(pool: &PgPool, skill_id: Uuid) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE agent_agents SET skills = skills - $1, updated_at = now() \
         WHERE skills @> to_jsonb($1::text)",
    )
    .bind(skill_id.to_string())
    .execute(pool)
    .await
    .context("purging skill from shelves")?;
    Ok(())
}

/// Insert a shipped skill if its name is absent, or bring it up to the shipped body and
/// description if the user never edited its body (see [`reseed`]). An edited skill is left as
/// it is, so a user's rewrite survives every boot.
pub async fn seed_builtin_skill(
    pool: &PgPool,
    name: &str,
    description: &str,
    body: &str,
) -> anyhow::Result<()> {
    let hash = shipped_hash(body);
    let row: Option<(Uuid, String, String, Option<String>, bool, bool)> = sqlx::query_as(
        "SELECT id, description, body, shipped_hash, created_at = updated_at, builtin \
           FROM agent_skills WHERE name = $1",
    )
    .bind(name)
    .fetch_optional(pool)
    .await
    .context("reading builtin skill")?;
    let Some((id, stored_desc, stored_body, stored_hash, untouched, builtin)) = row else {
        sqlx::query(
            "INSERT INTO agent_skills (id, name, description, body, enabled, builtin, \
             shipped_hash) VALUES ($1,$2,$3,$4,TRUE,TRUE,$5) ON CONFLICT (name) DO NOTHING",
        )
        .bind(Uuid::new_v4())
        .bind(name)
        .bind(description)
        .bind(body)
        .bind(&hash)
        .execute(pool)
        .await
        .context("seeding builtin skill")?;
        return Ok(());
    };
    // A user skill that happens to share a shipped name is theirs, never reseeded.
    if !builtin {
        return Ok(());
    }
    match reseed(&stored_body, stored_hash.as_deref(), untouched, body) {
        Reseed::Current if stored_desc == description => {}
        Reseed::Edited => tracing::debug!("skill seed: {name} edited, kept"),
        Reseed::Current | Reseed::Refresh => {
            // Guarded on the body just read: an edit landing in between wins.
            sqlx::query(
                "UPDATE agent_skills SET description = $2, body = $3, shipped_hash = $4, \
                 updated_at = now() WHERE id = $1 AND body = $5",
            )
            .bind(id)
            .bind(description)
            .bind(body)
            .bind(&hash)
            .bind(&stored_body)
            .execute(pool)
            .await
            .context("refreshing builtin skill")?;
        }
    }
    Ok(())
}

/// Restore a shipped skill's description and body. `enabled` is left alone — turning a skill
/// off is a user decision, not damage to be repaired.
pub async fn reset_builtin_skill(
    pool: &PgPool,
    id: Uuid,
    description: &str,
    body: &str,
) -> anyhow::Result<bool> {
    let res = sqlx::query(
        "UPDATE agent_skills SET description = $2, body = $3, shipped_hash = $4, \
         updated_at = now() WHERE id = $1 AND builtin",
    )
    .bind(id)
    .bind(description)
    .bind(body)
    .bind(shipped_hash(body))
    .execute(pool)
    .await
    .context("resetting builtin skill")?;
    Ok(res.rows_affected() > 0)
}

#[derive(Debug, Deserialize, Default)]
pub struct SkillInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub body: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

pub async fn add_skill(pool: &PgPool, input: &SkillInput) -> anyhow::Result<Skill> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO agent_skills (id, name, description, body, enabled) VALUES ($1,$2,$3,$4,$5)",
    )
    .bind(id)
    .bind(&input.name)
    .bind(&input.description)
    .bind(&input.body)
    .bind(input.enabled)
    .execute(pool)
    .await
    .context("inserting skill")?;
    get_skill(pool, id).await?.context("skill vanished after insert")
}

pub async fn update_skill(
    pool: &PgPool,
    id: Uuid,
    input: &SkillInput,
) -> anyhow::Result<Option<Skill>> {
    let res = sqlx::query(
        "UPDATE agent_skills SET name = $2, description = $3, body = $4, enabled = $5, \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&input.name)
    .bind(&input.description)
    .bind(&input.body)
    .bind(input.enabled)
    .execute(pool)
    .await
    .context("updating skill")?;
    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_skill(pool, id).await
}

pub async fn delete_skill(pool: &PgPool, id: Uuid) -> anyhow::Result<bool> {
    let res = sqlx::query("DELETE FROM agent_skills WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .context("deleting skill")?;
    Ok(res.rows_affected() > 0)
}

// ── Charts (agent_charts) ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Chart {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub spec: serde_json::Value,
    pub data: serde_json::Value,
    pub points_raw: i32,
    pub points_shown: i32,
    #[serde(with = "rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Store a reduced chart; returns its id.
pub async fn insert_chart(
    pool: &PgPool,
    conversation_id: Uuid,
    spec: &serde_json::Value,
    data: &serde_json::Value,
    points_raw: i32,
    points_shown: i32,
) -> anyhow::Result<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO agent_charts (conversation_id, spec, data, points_raw, points_shown) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(conversation_id)
    .bind(spec)
    .bind(data)
    .bind(points_raw)
    .bind(points_shown)
    .fetch_one(pool)
    .await
    .context("inserting chart")
}

pub async fn get_chart(pool: &PgPool, id: Uuid) -> anyhow::Result<Option<Chart>> {
    sqlx::query_as::<_, Chart>(
        "SELECT id, conversation_id, spec, data, points_raw, points_shown, created_at \
         FROM agent_charts WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("fetching chart")
}

#[cfg(test)]
mod skill_allowlist_tests {
    use super::*;
    use time::OffsetDateTime;

    fn agent_with(skills: serde_json::Value) -> Agent {
        Agent {
            id: Uuid::nil(),
            name: "t".into(),
            system_prompt: String::new(),
            provider_id: None,
            model: String::new(),
            params: serde_json::json!({}),
            mcp_token_id: None,
            skills,
            auto_approve_writes: false,
            slug: String::new(),
            builtin: false,
            is_default: false,
            limit_output_tokens: None,
            limit_cost_usd: None,
            max_tool_rounds: None,
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    /// The explicit marker is the ONLY way to get the whole catalog.
    #[test]
    fn star_marker_is_the_whole_catalog() {
        assert_eq!(agent_with(serde_json::json!(["*"])).shelf(), Shelf::All);
        // Mixed with ids, the marker still wins — it is a statement about the shelf.
        let id = Uuid::new_v4();
        assert_eq!(agent_with(serde_json::json!([id.to_string(), "*"])).shelf(), Shelf::All);
    }

    /// The trap this replaced: an empty shelf used to mean "everything", so emptying a
    /// persona in the editor would have widened it to the full catalog.
    #[test]
    fn empty_shelf_is_empty_not_everything() {
        assert_eq!(agent_with(serde_json::json!([])).shelf(), Shelf::Only(vec![]));
        assert_eq!(agent_with(serde_json::json!(null)).shelf(), Shelf::Only(vec![]));
        // Garbage in the column degrades to "no skills", never to a panic or to All.
        assert_eq!(agent_with(serde_json::json!({"nope": 1})).shelf(), Shelf::Only(vec![]));
    }

    /// Ids are trimmed; blanks, non-strings and non-uuids are dropped rather than matched on.
    #[test]
    fn parses_ids_and_drops_junk() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let agent = agent_with(serde_json::json!([
            a.to_string(),
            format!("  {b}  "),
            "",
            "not-a-uuid",
            42,
            null
        ]));
        assert_eq!(agent.shelf(), Shelf::Only(vec![a, b]));
    }

    /// The default assistant ships with the whole catalog, so `load_skill` is offered to it.
    #[test]
    fn default_agent_sees_every_skill() {
        assert_eq!(agent_with(default_shelf()).shelf(), Shelf::All);
    }
}

#[cfg(test)]
mod reseed_tests {
    use super::*;

    /// Lowercase hex, same encoding as every other hash the store keeps.
    #[test]
    fn hash_is_lowercase_sha256_hex() {
        assert_eq!(
            shipped_hash(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    /// Seed v1, then boot on a build shipping v2: refreshed while the user never touched it,
    /// kept once they edited it.
    #[test]
    fn seed_twice_refreshes_only_unedited() {
        let h1 = shipped_hash("v1");
        assert_eq!(reseed("v1", Some(&h1), false, "v1"), Reseed::Current);
        assert_eq!(reseed("v1", Some(&h1), false, "v2"), Reseed::Refresh);
        assert_eq!(reseed("mine", Some(&h1), false, "v2"), Reseed::Edited);
        // After the refresh the row carries v2 and its hash: the next boot writes nothing.
        let h2 = shipped_hash("v2");
        assert_eq!(reseed("v2", Some(&h2), false, "v2"), Reseed::Current);
    }

    /// Rows seeded before the hash existed: trusted only while nobody updated them.
    #[test]
    fn legacy_rows_without_hash() {
        assert_eq!(reseed("old", None, true, "new"), Reseed::Refresh);
        assert_eq!(reseed("old", None, false, "new"), Reseed::Edited);
        // Already the shipped content: recording the hash loses nothing.
        assert_eq!(reseed("new", None, false, "new"), Reseed::Refresh);
    }

    /// A persona shelf follows the shipped one (a newly declared skill appears) only while
    /// the user never edited it; removing a skill in the editor counts as an edit.
    #[test]
    fn shelf_gains_new_skills_only_when_unedited() {
        let old = serde_json::json!(["a", "b"]).to_string();
        let new = serde_json::json!(["a", "b", "c"]).to_string();
        let h = shipped_hash(&old);
        assert_eq!(reseed(&old, Some(&h), false, &new), Reseed::Refresh);
        let trimmed = serde_json::json!(["a"]).to_string();
        assert_eq!(reseed(&trimmed, Some(&h), false, &new), Reseed::Edited);
    }

    /// Reseed of a prompt: an unedited one follows the shipped text, an edited one is kept.
    #[test]
    fn reseed_updates_unedited_prompt_and_keeps_edited() {
        let h1 = shipped_hash("p1");
        assert_eq!(reseed_prompt("p1", Some(&h1), false, &[], "p2"), Reseed::Refresh);
        assert_eq!(reseed_prompt("mine", Some(&h1), false, &[], "p2"), Reseed::Edited);
        let h2 = shipped_hash("p2");
        assert_eq!(reseed_prompt("p2", Some(&h2), false, &[], "p2"), Reseed::Current);
        // A hash is authoritative: matching a previous text does not override an edit.
        let mine = shipped_hash("mine");
        let prev = vec!["p1".to_string()];
        assert_eq!(reseed_prompt("p1", Some(&mine), false, &prev, "p2"), Reseed::Edited);
    }

    /// Rows seeded before the prompt hash: unedited when untouched, or when the text is one an
    /// earlier build shipped (a provider change bumps updated_at without editing the prompt).
    #[test]
    fn legacy_prompt_rows_without_hash() {
        let prev = vec!["p0".to_string(), "p1".to_string()];
        assert_eq!(reseed_prompt("p1", None, false, &prev, "p2"), Reseed::Refresh);
        assert_eq!(reseed_prompt("other", None, true, &prev, "p2"), Reseed::Refresh);
        assert_eq!(reseed_prompt("other", None, false, &prev, "p2"), Reseed::Edited);
    }

    /// The fallback insert in `default_agent` records the hash of its empty prompt, so the
    /// next seed treats it as never edited and fills it in.
    #[test]
    fn empty_fallback_default_prompt_gets_filled() {
        let h = shipped_hash("");
        assert_eq!(reseed_prompt("", Some(&h), false, &[], "shipped"), Reseed::Refresh);
    }

    /// The hash is taken over the JSON as read back from JSONB, so it must not depend on how
    /// the value was built.
    #[test]
    fn shelf_text_is_stable() {
        let built = serde_json::json!(["x", "y"]);
        let parsed: serde_json::Value = serde_json::from_str(r#"[ "x" ,  "y" ]"#).unwrap();
        assert_eq!(shipped_hash(&built.to_string()), shipped_hash(&parsed.to_string()));
    }
}
