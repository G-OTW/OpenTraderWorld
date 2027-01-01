//! HTTP API for the Agent module — providers, the default agent, conversations/messages, and
//! the streaming run endpoint. Session-authed (mounted behind the auth middleware).
//!
//! Provider API keys are write-only: accepted on POST/PUT, never returned by GET.

use std::time::Duration;

use axum::{
    extract::{Path, Query, State},
    response::sse::{KeepAlive, Sse},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::agent::{self, provider::{Block, ChatRequest, Msg, Role}, run::RunConfig, tools::ToolContext};
use crate::{ApiError, AppState};
use otw_store::agent as store;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/agent/providers", get(list_providers).post(add_provider))
        .route(
            "/api/agent/providers/{id}",
            axum::routing::put(update_provider).delete(delete_provider),
        )
        .route("/api/agent/providers/{id}/models", get(provider_models))
        .route("/api/agent/mcp-servers", get(list_mcp_servers).post(add_mcp_server))
        .route(
            "/api/agent/mcp-servers/{id}",
            axum::routing::put(update_mcp_server).delete(delete_mcp_server),
        )
        .route("/api/agent/mcp-servers/{id}/test", post(test_mcp_server))
        .route("/api/agent/agent", get(get_agent).put(update_agent))
        .route("/api/agent/agents", get(list_agents).post(create_agent))
        .route(
            "/api/agent/agents/{id}",
            axum::routing::put(update_one_agent).delete(delete_one_agent),
        )
        .route("/api/agent/agents/{id}/reset", post(reset_agent))
        .route("/api/agent/agents/{id}/clone", post(clone_agent))
        .route("/api/agent/shelf/export", get(export_shelf))
        .route("/api/agent/shelf/import", post(import_shelf))
        .route("/api/agent/conversations", get(list_conversations).post(create_conversation))
        .route(
            "/api/agent/conversations/{id}",
            get(get_conversation).patch(update_conversation).delete(delete_conversation),
        )
        .route("/api/agent/conversations/{id}/run", post(run))
        .route("/api/agent/conversations/{id}/confirm", post(confirm_write))
        .route("/api/agent/conversations/{id}/export", get(export_conversation))
        .route("/api/agent/conversations/{id}/trace", get(conversation_trace))
        .route("/api/agent/charts/{id}", get(get_chart))
        .route("/api/agent/memories", get(list_memories).post(upsert_memory))
        .route("/api/agent/memories/{slug}", axum::routing::delete(delete_memory))
        .route("/api/agent/skills", get(list_skills).post(add_skill))
        .route("/api/agent/skills/{id}", axum::routing::put(update_skill).delete(delete_skill))
        .route("/api/agent/usage", get(usage))
}

// ── Usage ─────────────────────────────────────────────────────────────────────

/// Query for the usage breakdown. Every field has a sane default so the plain URL works.
#[derive(Deserialize)]
struct UsageQuery {
    /// Window length in days, counted back from now. 1 = the last 24 hours.
    #[serde(default)]
    days: Option<i64>,
    /// `day` (default) or `hour`.
    #[serde(default)]
    bucket: Option<String>,
    /// The client's offset from UTC in minutes, so buckets line up with the user's own days.
    /// JavaScript reports it inverted (`getTimezoneOffset`), so the caller negates it.
    #[serde(default)]
    tz: Option<i32>,
}

/// Token and request usage over a window, cut by day/hour, persona, model and provider.
///
/// Counts assistant turns, not user messages: one assistant row is one provider request, so a
/// message that took nine tool rounds is nine requests — which is the number that explains a
/// bill or a rate limit.
async fn usage(
    State(state): State<AppState>,
    Query(q): Query<UsageQuery>,
) -> Result<Json<Value>, ApiError> {
    let days = q.days.unwrap_or(30).clamp(1, 366);
    let bucket = match q.bucket.as_deref() {
        Some("hour") => "hour",
        _ => "day",
    };
    let from = time::OffsetDateTime::now_utc() - time::Duration::days(days);
    let report = store::usage_breakdown(
        &state.pool,
        from,
        bucket,
        q.tz.unwrap_or(0),
        // Rows written before attribution existed, or whose persona/provider was deleted.
        "unknown",
    )
    .await?;
    Ok(Json(json!({
        "from": store::rfc3339_string(&from),
        "days": days,
        "bucket": bucket,
        "series": report.series,
        "by_persona": report.by_persona,
        "by_model": report.by_model,
        "by_provider": report.by_provider,
    })))
}

// ── Providers ─────────────────────────────────────────────────────────────────

async fn list_providers(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let mut providers = store::list_providers(&state.pool).await?;
    // Demo sandbox: the seeded row has an empty `api_key`, so the store's row-derived
    // `has_key` is false — but the run path resolves the host's shared key, so the agent
    // really is usable. Report that, or the UI blocks the composer on a key the visitor
    // can never supply. Still only a boolean: the key itself never leaves the server.
    if crate::demo::shared_llm_key().is_some() {
        for p in &mut providers {
            p.has_key = true;
        }
    }
    Ok(Json(json!({ "providers": providers })))
}

fn validate_provider(input: &store::ProviderInput) -> Result<(), ApiError> {
    if !matches!(input.kind.as_str(), "anthropic" | "openai_compat") {
        return Err(ApiError::bad_request("kind must be 'anthropic' or 'openai_compat'"));
    }
    if input.label.trim().is_empty() {
        return Err(ApiError::bad_request("provider label required"));
    }
    if input.kind == "openai_compat" && input.base_url.trim().is_empty() {
        return Err(ApiError::bad_request("openai_compat providers need a base_url"));
    }
    Ok(())
}

async fn add_provider(
    State(state): State<AppState>,
    Json(input): Json<store::ProviderInput>,
) -> Result<Json<Value>, ApiError> {
    validate_provider(&input)?;
    let provider = store::add_provider(&state.pool, &state.cipher, &input).await?;
    Ok(Json(json!({ "provider": provider })))
}

async fn update_provider(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<store::ProviderInput>,
) -> Result<Json<Value>, ApiError> {
    validate_provider(&input)?;
    let provider = store::update_provider(&state.pool, &state.cipher, id, &input)
        .await?
        .ok_or_else(|| ApiError::not_found("provider not found"))?;
    Ok(Json(json!({ "provider": provider })))
}

async fn delete_provider(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    if !store::delete_provider(&state.pool, id).await? {
        return Err(ApiError::not_found("provider not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

/// Live model list from the provider (for the in-chat picker). Queried server-side so the
/// API key never reaches the browser. Best-effort: 400 with the provider's message when the
/// upstream doesn't support listing.
async fn provider_models(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "models": models_of(&state, id).await? })))
}

/// The model ids a provider offers, sorted and deduped. Shared with external control,
/// where `/model` has to list the same set the picker shows.
pub(crate) async fn models_of(state: &AppState, id: Uuid) -> Result<Vec<String>, ApiError> {
    let prow = store::get_provider(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("provider not found"))?;
    let stored_key = store::provider_key(&state.pool, &state.cipher, id)
        .await?
        .filter(|k| !k.is_empty());
    let key = match stored_key {
        Some(k) => k,
        // Demo sandbox: same env fallback as `run` — the seeded provider has no key.
        None if crate::demo::enabled() => crate::demo::shared_llm_key()
            .ok_or_else(|| ApiError::bad_request("demo AI is not configured on this host"))?,
        // No key is fine (local servers); a hosted one rejects the call itself.
        None => String::new(),
    };
    let provider = agent::build_provider(&prow.kind, &prow.base_url, key)
        .ok_or_else(|| ApiError::bad_request("unknown provider kind"))?;
    let mut models = provider
        .models()
        .await
        .map_err(|e| ApiError::bad_request(&format!("could not list models: {e}")))?;
    models.sort();
    models.dedup();
    // Demo sandbox: the picker only offers what the run endpoint will accept.
    if crate::demo::enabled() {
        models.retain(|m| m.ends_with(":free"));
    }
    Ok(models)
}

// ── External MCP servers ──────────────────────────────────────────────────────

async fn list_mcp_servers(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let servers = store::list_mcp_servers(&state.pool).await?;
    Ok(Json(json!({ "servers": servers })))
}

fn validate_mcp_server(input: &store::McpServerInput) -> Result<(), ApiError> {
    if input.name.trim().is_empty() {
        return Err(ApiError::bad_request("server name required"));
    }
    let url = input.url.trim();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(ApiError::bad_request("server URL must start with http(s)://"));
    }
    Ok(())
}

async fn add_mcp_server(
    State(state): State<AppState>,
    Json(mut input): Json<store::McpServerInput>,
) -> Result<Json<Value>, ApiError> {
    input.name = input.name.trim().to_string();
    input.url = input.url.trim().to_string();
    validate_mcp_server(&input)?;
    let server = store::add_mcp_server(&state.pool, &state.cipher, &input)
        .await
        .map_err(dup_server_or(&input.name))?;
    Ok(Json(json!({ "server": server })))
}

async fn update_mcp_server(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<store::McpServerInput>,
) -> Result<Json<Value>, ApiError> {
    input.name = input.name.trim().to_string();
    input.url = input.url.trim().to_string();
    validate_mcp_server(&input)?;
    let server = store::update_mcp_server(&state.pool, &state.cipher, id, &input)
        .await
        .map_err(dup_server_or(&input.name))?
        .ok_or_else(|| ApiError::not_found("server not found"))?;
    Ok(Json(json!({ "server": server })))
}

async fn delete_mcp_server(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    if !store::delete_mcp_server(&state.pool, id).await? {
        return Err(ApiError::not_found("server not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

/// Connect + list tools, as a validation probe for the UI's Test button.
async fn test_mcp_server(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let server = store::get_mcp_server(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("server not found"))?;
    let (header, value) = store::mcp_server_auth(&state.pool, &state.cipher, id)
        .await?
        .unwrap_or_default();
    let probe = async {
        let client = agent::mcp_client::McpClient::connect(&server.url, &header, &value).await?;
        client.list_tools().await
    };
    let tools = tokio::time::timeout(Duration::from_secs(20), probe)
        .await
        .map_err(|_| ApiError::bad_request("server did not answer within 20s"))?
        .map_err(|e| ApiError::bad_request(&format!("{e:#}")))?;
    let names: Vec<&str> = tools.iter().map(|(n, ..)| n.as_str()).collect();
    Ok(Json(json!({ "ok": true, "tools": names })))
}

/// Map a unique-violation on the server name to a friendly 400, else pass through.
fn dup_server_or(name: &str) -> impl Fn(anyhow::Error) -> ApiError + '_ {
    move |e| {
        if e.to_string().contains("agent_mcp_servers_name_key")
            || e.chain().any(|c| c.to_string().contains("duplicate key"))
        {
            ApiError::bad_request(&format!("a server named \"{name}\" already exists"))
        } else {
            e.into()
        }
    }
}

// ── Agent (single default) ────────────────────────────────────────────────────

async fn get_agent(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let agent = store::default_agent(&state.pool).await?;
    Ok(Json(json!({ "agent": agent })))
}

/// Every agent: the default chat agent plus the shipped personas and anything the user made.
/// Each row carries the skill shelf it will actually get this run (its allowlist intersected
/// with the enabled catalog), so the UI shows the real thing rather than the declared wish.
async fn list_agents(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let agents = store::list_agents(&state.pool).await?;
    let mut out = Vec::with_capacity(agents.len());
    for agent in agents {
        let shelf = store::skill_catalog(&state.pool, &agent.shelf()).await?;
        let names: Vec<&str> = shelf.iter().map(|(n, _)| n.as_str()).collect();
        out.push(json!({ "agent": agent, "effective_skills": names }));
    }
    Ok(Json(json!({ "agents": out })))
}

/// Body of a persona create/update. `skills` is the shelf as stored: `["*"]` for the whole
/// catalog, otherwise skill ids. Provider/model/params and the token are patched through the
/// same shape as the default agent, so one editor drives both.
#[derive(Deserialize, Default)]
struct AgentBody {
    #[serde(default)]
    name: String,
    #[serde(default)]
    system_prompt: String,
    #[serde(default)]
    skills: Option<Value>,
    #[serde(default)]
    auto_approve_writes: Option<bool>,
    #[serde(default, deserialize_with = "otw_store::agent::double_option")]
    provider_id: Option<Option<Uuid>>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    params: Option<Value>,
    /// Tool rounds per message: absent = unchanged, null = the built-in default.
    #[serde(default, deserialize_with = "otw_store::agent::double_option")]
    max_tool_rounds: Option<Option<i32>>,
}

/// An agent's tool-round cap, clamped to the range a run accepts.
fn clamp_tool_rounds(v: Option<Option<i32>>) -> Option<Option<i32>> {
    use crate::agent::run::{TOOL_ROUNDS_MAX, TOOL_ROUNDS_MIN};
    v.map(|n| n.map(|n| n.clamp(TOOL_ROUNDS_MIN, TOOL_ROUNDS_MAX)))
}

/// Validate the shelf value and the ids in it. An id that names no skill is rejected rather
/// than dropped: silently shipping a shorter shelf than the user picked is how a persona ends
/// up quietly less capable than its editor says.
async fn check_shelf(state: &AppState, skills: &Value) -> Result<(), ApiError> {
    let Some(items) = skills.as_array() else {
        return Err(ApiError::bad_request("skills must be an array"));
    };
    for v in items {
        let Some(s) = v.as_str() else {
            return Err(ApiError::bad_request("skills must be strings"));
        };
        if s == otw_store::agent::SHELF_ALL {
            continue;
        }
        let id: Uuid = s
            .parse()
            .map_err(|_| ApiError::bad_request(&format!("\"{s}\" is not a skill id")))?;
        if store::get_skill(&state.pool, id).await?.is_none() {
            return Err(ApiError::bad_request("that skill no longer exists — reload the list"));
        }
    }
    Ok(())
}

fn check_agent_name(name: &str) -> Result<(), ApiError> {
    if name.trim().is_empty() {
        return Err(ApiError::bad_request("persona name required"));
    }
    if name.chars().count() > 60 {
        return Err(ApiError::bad_request("persona name too long (max 60 characters)"));
    }
    Ok(())
}

/// Reject a name another persona already uses (case-insensitively, trimmed). The name is the
/// identity in a shelf bundle — an import matches on it — and it is all the conversation
/// header shows, so two "Quant" rows are two things the user cannot tell apart. Cloning
/// already avoids collisions via [`unique_agent_name`]; this closes the manual path.
async fn check_agent_name_free(
    state: &AppState,
    name: &str,
    except: Option<Uuid>,
) -> Result<(), ApiError> {
    let wanted = name.trim().to_lowercase();
    let taken = store::list_agents(&state.pool)
        .await?
        .into_iter()
        .any(|a| Some(a.id) != except && a.name.trim().to_lowercase() == wanted);
    if taken {
        return Err(ApiError::bad_request(&format!(
            "a persona named \"{}\" already exists — pick another name",
            name.trim()
        )));
    }
    Ok(())
}

/// Create a persona. User-owned: never builtin, never the default, no slug.
async fn create_agent(
    State(state): State<AppState>,
    Json(body): Json<AgentBody>,
) -> Result<Json<Value>, ApiError> {
    check_agent_name(&body.name)?;
    check_agent_name_free(&state, &body.name, None).await?;
    // A new persona with no shelf stated gets none. "Everything" is a choice the user makes
    // explicitly, because a persona IS its shelf — one that can load anything is the generic
    // assistant the module already ships.
    let skills = body.skills.clone().unwrap_or_else(|| json!([]));
    check_shelf(&state, &skills).await?;
    let agent =
        store::create_agent(&state.pool, body.name.trim(), body.system_prompt.trim(), &skills)
            .await?;
    // The rest goes through the shared patch path so create and update cannot drift.
    let agent = apply_agent_patch(&state, agent.id, &body).await?;
    Ok(Json(json!({ "agent": agent })))
}

/// Update any agent — a persona or the default. Builtin rows are editable (that is the
/// point); "reset to shipped" is how a user undoes it.
async fn update_one_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<AgentBody>,
) -> Result<Json<Value>, ApiError> {
    check_agent_name(&body.name)?;
    if store::get_agent(&state.pool, id).await?.is_none() {
        return Err(ApiError::not_found("agent not found"));
    }
    check_agent_name_free(&state, &body.name, Some(id)).await?;
    if let Some(skills) = &body.skills {
        check_shelf(&state, skills).await?;
    }
    let agent = apply_agent_patch(&state, id, &body).await?;
    Ok(Json(json!({ "agent": agent })))
}

/// The one place a persona's fields are written, shared by create and update.
async fn apply_agent_patch(
    state: &AppState,
    id: Uuid,
    body: &AgentBody,
) -> Result<store::Agent, ApiError> {
    if let Some(Some(pid)) = body.provider_id {
        if store::get_provider(&state.pool, pid).await?.is_none() {
            return Err(ApiError::bad_request("provider not found"));
        }
    }
    let upd = store::AgentUpdate {
        name: Some(body.name.trim().to_string()),
        system_prompt: Some(body.system_prompt.trim().to_string()),
        provider_id: body.provider_id,
        model: body.model.clone(),
        params: body.params.clone(),
        mcp_token_id: None,
        skills: body.skills.clone(),
        auto_approve_writes: body.auto_approve_writes,
        // New-chat limits belong to the default agent's settings, not to a persona.
        limit_output_tokens: None,
        limit_cost_usd: None,
        max_tool_rounds: clamp_tool_rounds(body.max_tool_rounds),
    };
    store::update_agent(&state.pool, id, &upd)
        .await?
        .ok_or_else(|| ApiError::not_found("agent not found"))
}

/// Copy a persona into a new user-owned one. The shipped presets are a starting point, and
/// cloning is how a user keeps the original around while gutting the copy.
async fn clone_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let src = store::get_agent(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("agent not found"))?;
    let name = unique_agent_name(&state, &format!("{} copy", src.name)).await?;
    let agent = store::create_agent(&state.pool, &name, &src.system_prompt, &src.skills).await?;
    // Carry the model choice over — a clone that silently falls back to another model is not
    // the same persona. The token is deliberately not copied: access is the conversation's.
    let upd = store::AgentUpdate {
        provider_id: Some(src.provider_id),
        model: Some(src.model.clone()),
        params: Some(src.params.clone()),
        auto_approve_writes: Some(src.auto_approve_writes),
        max_tool_rounds: Some(src.max_tool_rounds),
        ..Default::default()
    };
    let agent = store::update_agent(&state.pool, agent.id, &upd).await?.unwrap_or(agent);
    Ok(Json(json!({ "agent": agent })))
}

/// "X copy", "X copy 2", … — names are how the user tells two personas apart in the picker.
async fn unique_agent_name(state: &AppState, base: &str) -> Result<String, ApiError> {
    let taken: Vec<String> =
        store::list_agents(&state.pool).await?.into_iter().map(|a| a.name).collect();
    if !taken.iter().any(|n| n == base) {
        return Ok(base.to_string());
    }
    for n in 2..100 {
        let candidate = format!("{base} {n}");
        if !taken.iter().any(|t| *t == candidate) {
            return Ok(candidate);
        }
    }
    Ok(base.to_string())
}

/// Delete a persona, keeping every conversation it held.
///
/// The FK is RESTRICT (migration 0064), so the conversations move to the default agent first
/// and each transcript gets a marker saying so. Deleting a persona is deleting a stance, not
/// deleting the work done under it.
///
/// Builtins are refused: the seeder re-creates them on the next boot, so a "delete" that
/// appeared to work would quietly come back. Reset is the way back to shipped.
async fn delete_one_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let agent = store::get_agent(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("agent not found"))?;
    if agent.is_default {
        return Err(ApiError::bad_request(
            "the default assistant cannot be deleted — it is the fallback every conversation \
             lands on",
        ));
    }
    if agent.builtin {
        return Err(ApiError::bad_request(
            "built-in personas cannot be deleted (they would return on the next restart) — \
             reset it to shipped, or disable its skills",
        ));
    }
    let default = store::default_agent(&state.pool).await?;
    let moved = store::conversations_of_agent(&state.pool, id).await?;
    if !moved.is_empty() {
        store::reassign_conversations(&state.pool, id, default.id).await?;
        let content = json!([{
            "type": "text",
            "text": format!(
                "{} was deleted. This conversation continues with {}; everything above was \
                 produced by {}.",
                agent.name, default.name, agent.name
            ),
        }]);
        for conv in &moved {
            store::add_message(&state.pool, *conv, "system", &content, Default::default(), &Default::default())
                .await?;
        }
    }
    if !store::delete_agent(&state.pool, id).await? {
        return Err(ApiError::not_found("agent not found"));
    }
    Ok(Json(json!({ "ok": true, "conversations_moved": moved.len() })))
}

/// Restore a shipped persona's name, prompt, and shelf, plus the bodies of the builtin skills
/// on that shelf. Configuration the user chose (provider, model, params, token) is untouched —
/// resetting content must not silently repoint an agent at a different model.
async fn reset_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let agent = store::get_agent(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("agent not found"))?;
    let persona = crate::agent::builtin::PERSONAS
        .iter()
        .find(|p| p.slug == agent.slug)
        .ok_or_else(|| ApiError::bad_request("not a built-in persona"))?;

    // The shelf is declared by name and stored by id — resolve it the same way the seeder
    // does, or the reset would write names into a column the run path reads as ids.
    let shelf = crate::agent::builtin::seed::shelf_ids(&state.pool, persona.skills).await?;
    store::reset_builtin_agent(&state.pool, agent.id, persona.name, &persona.prompt(), &json!(shelf))
        .await?;

    // Skills are shared, so only the ones on this persona's shelf are restored: resetting the
    // quant must not undo an edit the user made to a skill only the researcher uses.
    let mut restored = Vec::new();
    for skill in store::list_skills(&state.pool).await? {
        if !skill.builtin || !persona.skills.contains(&skill.name.as_str()) {
            continue;
        }
        if let Some(shipped) =
            crate::agent::builtin::SKILLS.iter().find(|s| s.name == skill.name)
        {
            store::reset_builtin_skill(&state.pool, skill.id, shipped.description, shipped.body)
                .await?;
            restored.push(skill.name);
        }
    }
    let agent = store::get_agent(&state.pool, id).await?;
    Ok(Json(json!({ "agent": agent, "skills_restored": restored })))
}

async fn update_agent(
    State(state): State<AppState>,
    Json(mut upd): Json<store::AgentUpdate>,
) -> Result<Json<Value>, ApiError> {
    check_limits(upd.limit_output_tokens.flatten(), upd.limit_cost_usd.flatten())?;
    upd.max_tool_rounds = clamp_tool_rounds(upd.max_tool_rounds);
    // A set (non-null) provider_id must reference an existing provider — fail as a clear
    // 400 instead of bubbling the FK violation up as a 500.
    if let Some(Some(pid)) = upd.provider_id {
        if store::get_provider(&state.pool, pid).await?.is_none() {
            return Err(ApiError::bad_request("provider not found"));
        }
    }
    let agent = store::default_agent(&state.pool).await?;
    let updated = store::update_agent(&state.pool, agent.id, &upd)
        .await?
        .ok_or_else(|| ApiError::not_found("agent not found"))?;
    Ok(Json(json!({ "agent": updated })))
}

// ── Conversations ─────────────────────────────────────────────────────────────

async fn list_conversations(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let conversations = store::list_conversations(&state.pool).await?;
    let out = with_effective_model(&state, conversations).await?;
    Ok(Json(json!({ "conversations": out })))
}

/// Serialize conversations with the provider/model each one will actually run on.
///
/// The chat header needs the *effective* choice, not the override — a conversation with no
/// override of its own still has to show what it inherited. Resolving it here rather than in
/// the browser keeps one implementation of the rule ([`resolve_model`]); a second copy in the
/// UI would drift the moment the fallback order changed.
async fn with_effective_model(
    state: &AppState,
    conversations: Vec<store::Conversation>,
) -> Result<Vec<Value>, ApiError> {
    let agents = store::list_agents(&state.pool).await?;
    let default_agent = store::default_agent(&state.pool).await?;
    let mut out = Vec::with_capacity(conversations.len());
    for conv in conversations {
        let agent = agents.iter().find(|a| a.id == conv.agent_id).unwrap_or(&default_agent);
        let choice = resolve_model(&conv, agent, &default_agent);
        let mut v = serde_json::to_value(&conv).unwrap_or_else(|_| json!({}));
        if let Some(o) = v.as_object_mut() {
            o.insert(
                "effective_provider_id".into(),
                choice.as_ref().map(|c| json!(c.provider_id)).unwrap_or(Value::Null),
            );
            o.insert(
                "effective_model".into(),
                choice.map(|c| json!(c.model)).unwrap_or(Value::Null),
            );
        }
        out.push(v);
    }
    Ok(out)
}

/// `model` when set, else the provider's default model.
async fn concrete_model(state: &AppState, provider_id: Uuid, model: &str) -> Result<String, ApiError> {
    let model = model.trim();
    if !model.is_empty() {
        return Ok(model.to_string());
    }
    let prow = store::get_provider(&state.pool, provider_id)
        .await?
        .ok_or_else(|| ApiError::bad_request("provider not found"))?;
    Ok(prow.default_model.trim().to_string())
}

#[derive(Deserialize, Default)]
struct NewConversation {
    /// Persona to open the conversation with. Absent → the default agent, which is what a
    /// client that predates personas sends.
    #[serde(default)]
    agent_id: Option<Uuid>,
}

async fn create_conversation(
    State(state): State<AppState>,
    body: Option<Json<NewConversation>>,
) -> Result<Json<Value>, ApiError> {
    let Json(body) = body.unwrap_or_default();
    let agent = match body.agent_id {
        Some(id) => store::get_agent(&state.pool, id)
            .await?
            .ok_or_else(|| ApiError::bad_request("agent not found"))?,
        None => store::default_agent(&state.pool).await?,
    };
    // New conversations start with the agent's default token; switchable per conversation.
    //
    // A persona carries no token of its own — access is one envelope, the user's, the same
    // whichever persona speaks. So when the chosen agent has none, inherit the default
    // agent's: otherwise picking a persona would silently drop every tool and the agent
    // would answer from nothing, which is the one failure mode the whole design is meant to
    // avoid. Falling back keeps the envelope the user actually configured.
    let token = match agent.mcp_token_id {
        Some(t) => Some(t),
        None => store::default_agent(&state.pool).await?.mcp_token_id,
    };
    let mut conversation = store::create_conversation(&state.pool, agent.id, token).await?;
    // Snapshot the provider + model in force right now: changing the default later must not
    // move conversations that already exist. Only the chat's own picker changes them.
    let default_agent = store::default_agent(&state.pool).await?;
    if let Some(choice) = resolve_model(&conversation, &agent, &default_agent) {
        let model = concrete_model(&state, choice.provider_id, &choice.model).await?;
        store::set_conversation_model(
            &state.pool,
            conversation.id,
            Some(Some(choice.provider_id)),
            Some(model.as_str()),
        )
        .await?;
        if let Some(c) = store::get_conversation(&state.pool, conversation.id).await? {
            conversation = c;
        }
    }
    let conversation = with_effective_model(&state, vec![conversation]).await?.remove(0);
    Ok(Json(json!({ "conversation": conversation })))
}

async fn get_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let conversation = store::get_conversation(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("conversation not found"))?;
    let conversation = with_effective_model(&state, vec![conversation]).await?.remove(0);
    let messages = store::list_messages(&state.pool, id).await?;
    let used = store::conversation_tokens(&state.pool, id).await?;
    Ok(Json(json!({
        "conversation": conversation,
        "messages": messages,
        "usage": {
            "input_tokens": used.input,
            "output_tokens": used.output,
            "cache_write_tokens": used.cache_write,
            "cache_read_tokens": used.cache_read,
            "cost_usd": used.cost_usd,
        },
    })))
}

#[derive(Deserialize)]
struct ConversationPatch {
    /// New title (absent = unchanged).
    title: Option<String>,
    /// Tools envelope: absent = unchanged, null = chat only, id = switch to that token.
    #[serde(default, deserialize_with = "otw_store::agent::double_option")]
    mcp_token_id: Option<Option<Uuid>>,
    /// External MCP servers: absent = unchanged, [] = none, ids = replace the selection.
    mcp_servers: Option<Vec<Uuid>>,
    /// Switch the conversation to another persona. Takes effect from the next message: the
    /// turns already in the transcript were produced under the previous one, and a marker row
    /// records where the handover happened so the history stays attributable.
    agent_id: Option<Uuid>,
    /// Provider for THIS conversation: absent = unchanged, null = back to inheriting,
    /// id = use that provider here only.
    #[serde(default, deserialize_with = "otw_store::agent::double_option")]
    provider_id: Option<Option<Uuid>>,
    /// Model for this conversation; empty string = back to inheriting.
    model: Option<String>,
    /// Spend limits for this chat, sent as a pair: `{ output_tokens, cost_usd }`, each null
    /// for unlimited. Absent = unchanged.
    limits: Option<LimitsBody>,
    /// Long-term memory for this chat: absent = unchanged.
    memory_enabled: Option<bool>,
}

#[derive(Deserialize)]
struct LimitsBody {
    output_tokens: Option<i32>,
    cost_usd: Option<f64>,
}

/// A limit is a positive number or nothing: zero would lock the chat before its first word.
fn check_limits(output_tokens: Option<i32>, cost_usd: Option<f64>) -> Result<(), ApiError> {
    if output_tokens.is_some_and(|n| n <= 0) {
        return Err(ApiError::bad_request("the output-token limit must be a positive number"));
    }
    if cost_usd.is_some_and(|c| !c.is_finite() || c <= 0.0) {
        return Err(ApiError::bad_request("the $ limit must be a positive amount"));
    }
    Ok(())
}

async fn update_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<ConversationPatch>,
) -> Result<Json<Value>, ApiError> {
    if let Some(on) = body.memory_enabled {
        if !store::set_conversation_memory(&state.pool, id, on).await? {
            return Err(ApiError::not_found("conversation not found"));
        }
    }
    if let Some(l) = &body.limits {
        check_limits(l.output_tokens, l.cost_usd)?;
        if !store::set_conversation_limits(&state.pool, id, l.output_tokens, l.cost_usd).await? {
            return Err(ApiError::not_found("conversation not found"));
        }
    }
    if let Some(title) = &body.title {
        if !store::rename_conversation(&state.pool, id, title.trim()).await? {
            return Err(ApiError::not_found("conversation not found"));
        }
    }
    if let Some(token) = body.mcp_token_id {
        // A set (non-null) token must exist — clear 400 instead of an FK 500.
        if let Some(tid) = token {
            match otw_store::mcp::get_token(&state.pool, tid).await? {
                None => return Err(ApiError::bad_request("MCP token not found")),
                Some(tok) if tok.is_expired() => {
                    return Err(ApiError::bad_request("that MCP token has expired"))
                }
                Some(_) => {}
            }
        }
        if !store::set_conversation_token(&state.pool, id, token).await? {
            return Err(ApiError::not_found("conversation not found"));
        }
    }
    if let Some(servers) = &body.mcp_servers {
        for sid in servers {
            if store::get_mcp_server(&state.pool, *sid).await?.is_none() {
                return Err(ApiError::bad_request("MCP server not found"));
            }
        }
        if !store::set_conversation_servers(&state.pool, id, servers).await? {
            return Err(ApiError::not_found("conversation not found"));
        }
    }
    if body.provider_id.is_some() || body.model.is_some() {
        // A set provider must exist — a clear 400 rather than an FK 500.
        if let Some(Some(pid)) = body.provider_id {
            if store::get_provider(&state.pool, pid).await?.is_none() {
                return Err(ApiError::bad_request("provider not found"));
            }
        }
        // Switching provider drops a model id that belonged to the old one: the two are a
        // pair, and keeping the id would send an Anthropic model to an OpenAI endpoint.
        // A provider with no explicit model gets that provider's default model, stored on the
        // conversation so a later edit of the provider does not move it.
        let model = match (&body.model, body.provider_id) {
            (Some(m), Some(Some(pid))) => Some(concrete_model(&state, pid, m).await?),
            (Some(m), _) => Some(m.trim().to_string()),
            (None, Some(Some(pid))) => Some(concrete_model(&state, pid, "").await?),
            (None, Some(None)) => Some(String::new()),
            (None, None) => None,
        };
        if !store::set_conversation_model(&state.pool, id, body.provider_id, model.as_deref())
            .await?
        {
            return Err(ApiError::not_found("conversation not found"));
        }
    }
    if let Some(agent_id) = body.agent_id {
        let conv = store::get_conversation(&state.pool, id)
            .await?
            .ok_or_else(|| ApiError::not_found("conversation not found"))?;
        if conv.agent_id != agent_id {
            let next = store::get_agent(&state.pool, agent_id)
                .await?
                .ok_or_else(|| ApiError::bad_request("agent not found"))?;
            let previous = store::get_agent(&state.pool, conv.agent_id).await?;
            store::set_conversation_agent(&state.pool, id, agent_id).await?;
            // Drop a marker into the transcript. Stored with role "system", which
            // `build_messages` skips, so it is shown to the user and never sent to a
            // provider — a note about the conversation, not a turn in it.
            let from = previous.map(|p| p.name).unwrap_or_else(|| "a removed agent".into());
            let content = json!([{
                "type": "text",
                "text": format!("Switched from {from} to {}. Everything above was produced by {from}.", next.name),
            }]);
            store::add_message(&state.pool, id, "system", &content, Default::default(), &Default::default())
                .await?;
        }
    }
    let conversation = store::get_conversation(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("conversation not found"))?;
    let conversation = with_effective_model(&state, vec![conversation]).await?.remove(0);
    Ok(Json(json!({ "ok": true, "conversation": conversation })))
}

#[derive(Deserialize)]
struct ConfirmBody {
    /// The `tool_use` id from the `confirm` SSE frame.
    tool_use_id: String,
    approve: bool,
}

/// Answer a pending write (R5). The run is parked inside its tool loop waiting for this; a
/// 404 means the wait already ended — the user took longer than the window, or the run was
/// stopped — and nothing was written either way.
async fn confirm_write(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<ConfirmBody>,
) -> Result<Json<Value>, ApiError> {
    if !crate::agent::confirm::resolve(id, &body.tool_use_id, body.approve) {
        return Err(ApiError::not_found(
            "that write is no longer pending — it timed out or the run was stopped, and nothing \
             was changed",
        ));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn delete_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    if !store::delete_conversation(&state.pool, id).await? {
        return Err(ApiError::not_found("conversation not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

// ── Run (SSE) ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct RunBody {
    /// The user's new message text.
    message: String,
    /// Module id of the page the user is looking at (sent by the floating assistant).
    /// When the token grants it, that module's endpoints are preloaded into the prompt.
    #[serde(default)]
    page: Option<String>,
}

// Demo sandbox: keep the shared free-tier OpenRouter key alive for everyone. The free
// tier is ~50 requests/day per key and one run can spend several (tool loops), so both a
// burst cap and a daily budget apply. Each is enforced per-IP *and* globally: the global
// half caps total spend on the shared account, the per-IP half stops one visitor from
// eating that budget and locking every other visitor out.
static DEMO_RUN_BURST: crate::demo::WindowQuota =
    crate::demo::WindowQuota::new(8, 3, std::time::Duration::from_secs(600));
static DEMO_RUN_DAILY: crate::demo::WindowQuota =
    crate::demo::WindowQuota::new(40, 10, std::time::Duration::from_secs(24 * 3600));

/// Append the user message, then stream one provider turn over SSE.
async fn run(
    State(state): State<AppState>,
    Path(conversation_id): Path<Uuid>,
    ip: Option<axum::Extension<crate::demo::ClientIp>>,
    Json(body): Json<RunBody>,
) -> Result<impl IntoResponse, ApiError> {
    let text = body.message.trim();
    if text.is_empty() {
        return Err(ApiError::bad_request("message is empty"));
    }
    if crate::demo::enabled() {
        if text.len() > 2000 {
            return Err(ApiError::bad_request("demo: messages are capped at 2000 characters"));
        }
        // Requests that bypassed the gate (in-process MCP dispatch) share one bucket.
        let ip = ip.map(|e| e.0 .0).unwrap_or_else(|| "internal".to_string());
        // Both must be charged, so evaluate eagerly — `||` would skip the daily counter
        // whenever the burst window is already exhausted.
        let burst_ok = DEMO_RUN_BURST.allow(&ip);
        let daily_ok = DEMO_RUN_DAILY.allow(&ip);
        if !burst_ok || !daily_ok {
            return Err(ApiError::too_many(
                "the shared demo AI budget is used up for now — try again later",
            ));
        }
    }

    let guard = crate::agent::run::RunGuard::acquire(conversation_id).ok_or_else(|| {
        ApiError::conflict("a reply is already streaming for this conversation — stop it or wait")
    })?;
    let cfg = prepare_run(&state, conversation_id, text, body.page.as_deref(), true, guard).await?;
    Ok(Sse::new(agent::run::run(cfg))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

/// Everything between "a message arrived" and "the loop can start": resolve provider,
/// model and key, persist the user turn, build the tool context, roll up the history and
/// assemble the prompt.
///
/// Extracted from the HTTP handler because the run loop has a second caller that is not a
/// browser: an external control channel answers in a chat client, with no SSE stream to
/// write to. Both must get the identical run — same permissions, same summarisation, same
/// prompt — so there is exactly one place that builds it.
pub(crate) async fn prepare_run(
    state: &AppState,
    conversation_id: Uuid,
    text: &str,
    page: Option<&str>,
    // The reply is shown where a chart can be drawn (the in-app chat, not a chat channel).
    charts: bool,
    guard: crate::agent::run::RunGuard,
) -> Result<RunConfig, ApiError> {
    let input = RunInput {
        text: Some(text),
        page,
        charts,
        guard,
        profile: RunProfile::chat(),
        ext: None,
    };
    prepare_run_with(state, conversation_id, input).await
}

/// The clock a run's prompt carries.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Clock {
    /// Now, rounded to the hour (chat).
    Hour,
    /// A fixed moment, for a run that lasts hours: a moving clock would drop the cached
    /// messages every hour, since the tail sits before them.
    Fixed(time::OffsetDateTime),
}

/// How a run's context is assembled. [`RunProfile::chat`] is the chat's, byte for byte.
pub(crate) struct RunProfile {
    /// Messages sent verbatim at most (`None`: every row after the summary watermark).
    pub history_window: Option<usize>,
    /// Roll older turns into the summary before the run (the chat's short-term memory).
    pub summarize_before: bool,
    pub clock: Clock,
    /// Preload a matched intent's slots, endpoints and skill.
    pub intents: bool,
    /// Appended at the end of the stable half of the system prompt.
    pub extra_stable: String,
    /// Heading of the summary section in the tail.
    pub summary_title: &'static str,
    /// Stamped on every message the run persists (`agent_messages.source`).
    pub source: &'static str,
}

impl RunProfile {
    pub(crate) fn chat() -> Self {
        Self {
            history_window: Some(HISTORY_WINDOW),
            summarize_before: true,
            clock: Clock::Hour,
            intents: true,
            extra_stable: String::new(),
            summary_title: CHAT_SUMMARY_TITLE,
            source: "chat",
        }
    }
}

/// What a caller hands [`prepare_run_with`].
pub(crate) struct RunInput<'a> {
    /// The user's new message, persisted first. `None`: the caller already stored what the
    /// run starts from (a resumed Lab run), nothing is added.
    pub text: Option<&'a str>,
    pub page: Option<&'a str>,
    pub charts: bool,
    pub guard: crate::agent::run::RunGuard,
    pub profile: RunProfile,
    pub ext: Option<std::sync::Arc<dyn agent::tools::ToolExtension>>,
}

/// [`prepare_run`] for any caller: the same resolution of provider, model, key, tools and
/// prompt, with the differences a [`RunProfile`] names.
pub(crate) async fn prepare_run_with(
    state: &AppState,
    conversation_id: Uuid,
    input: RunInput<'_>,
) -> Result<RunConfig, ApiError> {
    let RunInput { text, page, charts, guard, profile, ext } = input;
    let conv = store::get_conversation(&state.pool, conversation_id)
        .await?
        .ok_or_else(|| ApiError::not_found("conversation not found"))?;
    let agent = store::get_agent(&state.pool, conv.agent_id)
        .await?
        .ok_or_else(|| ApiError::not_found("agent not found"))?;

    // Resolve the provider + model for this run: the conversation's own choice, then the
    // persona's, then the default agent's.
    let default_agent = store::default_agent(&state.pool).await?;
    let choice = resolve_model(&conv, &agent, &default_agent).ok_or_else(|| {
        ApiError::bad_request("no provider configured — add one in agent settings")
    })?;
    let (provider_id, agent_model, agent_params) = (choice.provider_id, choice.model, choice.params);
    let prow = store::get_provider(&state.pool, provider_id)
        .await?
        .ok_or_else(|| ApiError::bad_request("configured provider was deleted"))?;
    if !prow.enabled {
        return Err(ApiError::bad_request("the configured provider is disabled"));
    }
    let model = if agent_model.trim().is_empty() { prow.default_model.clone() } else { agent_model };
    if model.trim().is_empty() {
        return Err(ApiError::bad_request("no model set — choose one in agent settings"));
    }
    // Demo sandbox: only OpenRouter `:free` models — the shared key holds zero credits,
    // so a paid model id would just 402; refuse it up front with a clear message.
    if crate::demo::enabled() && !model.trim().ends_with(":free") {
        return Err(ApiError::bad_request("demo: only OpenRouter ':free' models are available"));
    }
    let stored_key = store::provider_key(&state.pool, &state.cipher, provider_id)
        .await?
        .filter(|k| !k.is_empty());
    let key = match stored_key {
        Some(k) => k,
        // Demo sandbox: the seeded provider row carries no key (the seed is a public
        // artifact); the shared free-tier key comes from the host environment.
        None if crate::demo::enabled() => crate::demo::shared_llm_key()
            .ok_or_else(|| ApiError::bad_request("demo AI is not configured on this host"))?,
        // No key is fine (local servers); a hosted one rejects the call itself.
        None => String::new(),
    };
    let dyn_provider = agent::build_provider(&prow.kind, &prow.base_url, key)
        .ok_or_else(|| ApiError::bad_request("unknown provider kind"))?;

    // A chat at its spend limit takes no new message: refused before anything is stored.
    let spent = store::conversation_tokens(&state.pool, conversation_id).await?;
    let limits = crate::agent::run::ChatLimits {
        output_tokens: conv.limit_output_tokens,
        cost_usd: conv.limit_cost_usd,
        spent_output: spent.output as i64,
        spent_cost: spent.cost_usd.unwrap_or(0.0),
    };
    if let Some(notice) = limits.exceeded(&Default::default()) {
        return Err(ApiError::bad_request(&notice));
    }

    // Persist the user message, auto-title from it if the conversation is untitled.
    if let Some(text) = text {
        let user_content = json!([{ "type": "text", "text": text }]);
        let stamp = store::MsgOrigin {
            source: (profile.source != "chat").then(|| profile.source.to_string()),
            ..Default::default()
        };
        store::add_message(
            &state.pool,
            conversation_id,
            "user",
            &user_content,
            Default::default(),
            &stamp,
        )
        .await?;
        if conv.title.is_empty() {
            store::set_title_if_empty(&state.pool, conversation_id, &auto_title(text)).await?;
        }
    }

    // Resolve the tool context from THIS CONVERSATION's MCP token — per-conversation,
    // prefilled from the agent default at creation. The token's per-module permissions
    // (set in Settings → AI agents) apply directly; no token → pure chat.
    let mut tools = match conv.mcp_token_id {
        Some(token_id) => match otw_store::mcp::get_token(&state.pool, token_id).await? {
            // An expired token degrades to chat exactly like a deleted one: the expiry is
            // the user's own dead-man switch, and honouring it only on the network path
            // would leave the in-app agent holding the access it was meant to end.
            Some(tok) if tok.is_expired() => ToolContext::none(),
            Some(tok) => ToolContext {
                permissions: tok.permissions,
                token_name: tok.name,
                external: Vec::new(),
                skills: Vec::new(),
                conversation_id,
                agent_id: Some(agent.id),
                auto_approve_writes: agent.auto_approve_writes,
                memory: true,
                charts: true,
                ext: None,
            },
            None => ToolContext::none(), // token was deleted; degrade to chat
        },
        None => ToolContext::none(),
    };
    // Memory is written without a token, so the persona stamp has to be set on every path.
    tools.conversation_id = conversation_id;
    tools.agent_id = Some(agent.id);
    tools.memory = conv.memory_enabled;
    tools.charts = charts;
    // A run with an extension (a Lab run) decides its own writes: its hook is the only switch
    // (`ToolExtension::auto_approves`), the persona's chat auto-approve does not reach it. A
    // chat run (no extension) is unchanged.
    if ext.is_some() {
        tools.auto_approve_writes = false;
    }
    tools.ext = ext;
    // Connect this conversation's external MCP servers (parallel, best-effort): a server
    // that fails to answer yields a warning frame instead of blocking the run. Demo
    // sandbox: external MCP is an SSRF primitive — only the built-in gateway runs.
    let (external, warnings) = if crate::demo::enabled() {
        (Vec::new(), Vec::new())
    } else {
        connect_external(&state, &conv.server_ids()).await
    };
    tools.external = external;

    // Resolve this agent's skill shelf once: the prompt advertises exactly this catalog and
    // `load_skill` accepts exactly these names, so the two can never disagree.
    let skill_catalog = if crate::demo::enabled() {
        Vec::new()
    } else {
        store::skill_catalog(&state.pool, &agent.shelf()).await?
    };
    tools.skills = skill_catalog.iter().map(|(name, _)| name.clone()).collect();

    // Roll up older turns into a summary when the history grows past the threshold, so long
    // conversations stay cheap (short-term memory). Best-effort: a failure just means we send
    // more history this run.
    if profile.summarize_before {
        if let Err(e) = agent::summary::maybe_summarize(
            &state,
            conversation_id,
            &conv,
            &prow,
            &model,
            &agent_params,
        )
        .await
        {
            tracing::warn!("agent: rolling summary failed: {e:#}");
        }
    }
    // Re-read the conversation to pick up a fresh summary, if one was just written.
    let conv = store::get_conversation(&state.pool, conversation_id)
        .await?
        .unwrap_or(conv);

    // Assemble the prompt: the stable half (identity, module catalog, memory index, skills)
    // then the volatile tail (clock, current page, rolling summary), then the messages the
    // summary does not cover (capped at HISTORY_WINDOW).
    let system = build_system_prompt(
        &state,
        &agent.system_prompt,
        &conv.summary,
        &skill_catalog,
        &tools,
        page,
        text.unwrap_or(""),
        &profile,
    )
    .await?;
    let stored = store::list_messages(&state.pool, conversation_id).await?;
    let covers = (conv.summary_covers.max(0) as usize).min(stored.len());
    let messages = build_messages_within(&stored[covers..], profile.history_window);

    let model_for_origin = model.clone();
    let req = ChatRequest {
        model,
        system: system.stable,
        system_tail: system.tail,
        messages,
        tools: tools.tool_defs(),
        params: agent_params.clone(),
    };

    Ok(RunConfig {
        state: state.clone(),
        conversation_id,
        provider: dyn_provider,
        req,
        tools,
        warnings,
        guard,
        // Stamped on every turn this run persists: the conversation can be moved to another
        // model, provider or persona afterwards without rewriting what this one cost.
        origin: otw_store::agent::MsgOrigin {
            model: model_for_origin,
            provider_id: Some(provider_id),
            agent_id: Some(agent.id),
            source: (profile.source != "chat").then(|| profile.source.to_string()),
        },
        limits,
        max_tool_rounds: crate::agent::run::tool_rounds(agent.max_tool_rounds),
        start_round: 0,
        idle_timeout: crate::agent::run::CHAT_IDLE_TIMEOUT,
    })
}

/// Which provider, model and params a run will actually use.
pub(crate) struct ModelChoice {
    pub provider_id: Uuid,
    /// Empty means "the provider's own default model".
    pub model: String,
    pub params: Value,
}

/// Resolve provider + model + params for a conversation: **its own override, then the
/// persona's, then the default agent's**.
///
/// The rule that makes this more than a chain of `or_else`: the model follows whoever
/// supplied the provider. A persona configured for Anthropic carries an Anthropic model id,
/// so a conversation that switches to an OpenAI-compatible provider must NOT keep it — that
/// pairing produces a 404 from the new endpoint and reads to the user as "the switch broke
/// the chat". Overriding only the model, with no provider of its own, is still allowed:
/// that is picking another model from the same vendor, which is the common case.
///
/// Params (max_tokens, temperature…) are generic knobs rather than vendor ids, so they follow
/// the persona and fall back to the default agent — an inherited provider without them would
/// silently truncate replies at a default the user never chose.
pub(crate) fn resolve_model(
    conv: &store::Conversation,
    agent: &store::Agent,
    default_agent: &store::Agent,
) -> Option<ModelChoice> {
    let params = {
        let own_empty = agent.params.as_object().is_none_or(|o| o.is_empty());
        if own_empty { default_agent.params.clone() } else { agent.params.clone() }
    };
    let conv_model = conv.model.trim();

    // The conversation names a provider: it owns the model too. An empty model here means
    // "that provider's default", never the persona's model id for a different vendor.
    if let Some(p) = conv.provider_id {
        return Some(ModelChoice { provider_id: p, model: conv_model.to_string(), params });
    }
    // Otherwise the provider comes from the persona, or from the default agent. The
    // conversation may still override just the model on top of it.
    let (provider_id, inherited_model) = match agent.provider_id {
        Some(p) => (p, agent.model.clone()),
        None => {
            let p = default_agent.provider_id?;
            let m = if agent.model.trim().is_empty() {
                default_agent.model.clone()
            } else {
                agent.model.clone()
            };
            (p, m)
        }
    };
    let model = if conv_model.is_empty() { inherited_model } else { conv_model.to_string() };
    Some(ModelChoice { provider_id, model, params })
}

/// Per-server connect+list budget (runs before the model turn starts streaming).
const EXT_CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// Connect the conversation's external MCP servers in parallel. Disabled/deleted ids are
/// skipped silently; reachable servers come back ready, failures become user-visible
/// warning strings. Auth values are unsealed here and never leave the process.
async fn connect_external(
    state: &AppState,
    ids: &[Uuid],
) -> (Vec<agent::tools::ExternalServer>, Vec<String>) {
    let mut ready = Vec::new();
    let mut warnings = Vec::new();
    let mut seen_slugs: Vec<String> = Vec::new();

    let futures = ids.iter().map(|id| {
        let state = state.clone();
        let id = *id;
        async move {
            let server = match store::get_mcp_server(&state.pool, id).await {
                Ok(Some(s)) if s.enabled => s,
                _ => return None, // deleted or disabled: skip silently
            };
            let (header, value) =
                match store::mcp_server_auth(&state.pool, &state.cipher, id).await {
                    Ok(Some(a)) => a,
                    Ok(None) => return None,
                    Err(e) => return Some(Err((server.name, format!("{e:#}")))),
                };
            let connect = async {
                let client =
                    agent::mcp_client::McpClient::connect(&server.url, &header, &value).await?;
                let tools = client.list_tools().await?;
                Ok::<_, anyhow::Error>((client, tools))
            };
            match tokio::time::timeout(EXT_CONNECT_TIMEOUT, connect).await {
                Ok(Ok((client, tools))) => Some(Ok((server.name, client, tools))),
                Ok(Err(e)) => Some(Err((server.name, format!("{e:#}")))),
                Err(_) => Some(Err((
                    server.name,
                    format!("no answer within {}s", EXT_CONNECT_TIMEOUT.as_secs()),
                ))),
            }
        }
    });

    for outcome in futures::future::join_all(futures).await.into_iter().flatten() {
        match outcome {
            Ok((name, client, tools)) => {
                // Slugs namespace tool names — keep them unique across servers.
                let mut slug = agent::truncate_plain(&agent::slugify(&name), 24);
                if slug.is_empty() {
                    slug = "srv".into();
                }
                while seen_slugs.contains(&slug) {
                    slug.push('x');
                }
                seen_slugs.push(slug.clone());
                ready.push(agent::tools::ExternalServer::assemble(&name, slug, client, tools));
            }
            Err((name, msg)) => {
                warnings.push(format!("MCP server \"{name}\" unavailable: {msg}"));
            }
        }
    }
    (ready, warnings)
}

/// How many memories carry their description in the injected index. Beyond this, the newest-
/// first index lists slug + author only, so a large store's descriptions stop being re-sent on
/// every turn of every run. Every memory stays listed (discoverable) and readable by slug.
const MEMORY_INDEX_DESCRIBED: usize = 40;
/// How many memories are listed at all. Past this the index would be a page of bare slugs on
/// every turn, which buys nothing the `memory_search` tool does not do better on demand.
const MEMORY_INDEX_LISTED: usize = 120;

/// Without it most models answer a series with a markdown table. Stable text, so it stays in
/// the cached prefix.
const CHART_GUIDANCE: &str = "\nWhen numbers form a series over time, a breakdown into shares \
    or a distribution, call the chart tool instead of writing a table: the server reads the \
    data and the user sees the chart. Its description lists ready calls for the common series.\n";

/// The system prompt, in two halves.
///
/// Order is the whole point. The first half is byte-identical from one turn to the next (and
/// usually from one run to the next), so a provider can serve it from cache instead of
/// re-reading it; the second holds everything that moves. Put the clock first, as this used
/// to, and every section below it changes with the minute: the catalog, the skills and the
/// memory index — the long, stable, expensive part — are re-billed in full on every single
/// request of every tool round.
struct SystemPrompt {
    /// Identity, module catalog, skills, memory index.
    stable: String,
    /// Clock, current page, rolling summary.
    tail: String,
}

/// Compose it. Bodies are never injected: only the memory index and the skill catalog are,
/// and `memory_read` / `load_skill` pull the rest on demand.
#[allow(clippy::too_many_arguments)]
async fn build_system_prompt(
    state: &AppState,
    base: &str,
    summary: &str,
    skills: &[(String, String)],
    tools: &ToolContext,
    page: Option<&str>,
    user_text: &str,
    profile: &RunProfile,
) -> Result<SystemPrompt, ApiError> {
    let mut out = base.trim().to_string();

    // The module index, verbatim from the catalog the tools serve. Every conversation used to
    // spend its first tool round asking for exactly this, and the answer is short and stable
    // for the whole run — so it rides in the prompt and the round is saved. Drilling into a
    // module (the part that is long) still goes through otw_catalog.
    if tools.has_mcp_tools() {
        out.push_str("\n\n## Data modules you can reach\n");
        out.push_str(&crate::mcp::agent_catalog(&tools.permissions, None));
        out.push('\n');
        if tools.charts {
            out.push_str(CHART_GUIDANCE);
        }
    }

    // Demo mode ships neither section: the tools that act on them are withheld (see
    // `tools::builtin_defs`), so listing the index would only invite calls that fail.
    let memories = if crate::demo::enabled() || !tools.memory {
        Vec::new()
    } else {
        store::memory_index(&state.pool).await?
    };
    if !memories.is_empty() {
        // The writer is part of the index, not decoration: memory is one shared store, so a
        // constraint the day trader recorded about one session must not read to another
        // persona as a standing fact about the whole book.
        out.push_str(
            "\n\n## Long-term memory\nFacts you've saved. Use memory_read(slug) for full content, \
             memory_search(query) to find one that is not listed here, memory_write to add or \
             update one. The name in brackets is the persona that wrote the entry — treat one \
             written by another persona as its observation, not as an established fact.\n",
        );
        // This index rides in every prompt, on every turn of every run. Descriptions are the
        // heavy part, so only the most recent MEMORY_INDEX_DESCRIBED carry theirs, and the
        // list itself stops at MEMORY_INDEX_LISTED. Nothing becomes unreachable: what falls
        // off the end is found with memory_search and read by slug. `memory_index` is ordered
        // newest-first, and deliberately NOT by recency of use — this block is the head of
        // the cached prefix, and reordering it on every read would throw that cache away.
        for (i, (slug, desc, author)) in memories.iter().take(MEMORY_INDEX_LISTED).enumerate() {
            let by = author.as_ref().map(|a| format!(" [{a}]")).unwrap_or_default();
            if i < MEMORY_INDEX_DESCRIBED && !desc.trim().is_empty() {
                out.push_str(&format!("- {slug}{by}: {desc}\n"));
            } else {
                out.push_str(&format!("- {slug}{by}\n"));
            }
        }
        if memories.len() > MEMORY_INDEX_DESCRIBED {
            out.push_str(
                "(Descriptions are shown for the most recent memories only. ",
            );
            if memories.len() > MEMORY_INDEX_LISTED {
                out.push_str(&format!(
                    "{} older memories are not listed at all — find them with memory_search.",
                    memories.len() - MEMORY_INDEX_LISTED
                ));
            } else {
                out.push_str("Read a slug with memory_read when it looks relevant.");
            }
            out.push_str(")\n");
        }
    }

    // The shelf was resolved by the caller (agent allowlist ∩ enabled skills).
    if !skills.is_empty() {
        out.push_str(
            "\n\n## Skills\nSpecialised instructions available on demand. Call load_skill(name) \
             before doing a task a skill covers.\n",
        );
        for (name, desc) in skills {
            if desc.trim().is_empty() {
                out.push_str(&format!("- {name}\n"));
            } else {
                out.push_str(&format!("- {name}: {desc}\n"));
            }
        }
    }

    // A caller's own stable sections (the Lab's rules and study brief), last in the stable half.
    out.push_str(&profile.extra_stable);

    // ── Everything below moves; it goes in the tail, after the cache breakpoint. ──
    let mut tail = String::new();

    // The clock. Nothing else gives the model one: it has no time tool, and "prepare today's
    // session" / "last week's trades" / "remind me tomorrow" all need a date. Rounded to the
    // hour on purpose — printing the minute would invalidate the cached prefix on every
    // single request, which costs far more than the minute is worth.
    tail.push_str(&now_section(profile.clock));

    // The floating assistant names the page the user is looking at. That module's endpoints
    // ride in the prompt so the first tool round isn't spent discovering them; every other
    // module stays one otw_catalog call away. Ungranted or unknown pages inject nothing.
    if let Some(page) = page.map(|p| p.trim().to_ascii_lowercase()).filter(|p| !p.is_empty()) {
        if crate::mcp::can_read(&tools.permissions, &page) {
            tail.push_str(&format!(
                "\n\n## Current page\nThe user is on the \"{page}\" page right now — \
                 unqualified requests refer to it. Its endpoints:\n"
            ));
            tail.push_str(&crate::mcp::agent_catalog(&tools.permissions, Some(&page)));
            tail.push('\n');
        }
    }

    // A request that matches an intent gets its slots, its module's endpoints and its first
    // skill up front, so the first tool round goes to the task and not to discovery.
    if let Some(intent) = agent::builtin::intents::match_intent(user_text).filter(|_| profile.intents) {
        let page_module = page.map(|p| p.trim().to_ascii_lowercase());
        tail.push_str(&intent_preload(state, intent, tools, page_module.as_deref()).await);
    }

    tail.push_str(&summary_section(profile.summary_title, summary));

    Ok(SystemPrompt { stable: out, tail })
}

/// Heading of the chat's summary section.
const CHAT_SUMMARY_TITLE: &str = "Summary of earlier conversation";

/// The `## Now` section of the tail for `clock`.
pub(crate) fn now_section(clock: Clock) -> String {
    let now = match clock {
        Clock::Hour => time::OffsetDateTime::now_utc(),
        Clock::Fixed(t) => t.to_offset(time::UtcOffset::UTC),
    };
    format!(
        "\n\n## Now\n{}-{:02}-{:02}, around {:02}:00 UTC ({}). Dates you compute come from \
         this, never from training.\n",
        now.year(),
        now.month() as u8,
        now.day(),
        now.hour(),
        now.weekday(),
    )
}

/// The summary section of the tail, empty when there is no summary.
pub(crate) fn summary_section(title: &str, summary: &str) -> String {
    if summary.trim().is_empty() {
        return String::new();
    }
    format!("\n\n## {title}\n{}", summary.trim())
}

/// Ceiling on the intent preload. It rides in the uncached tail on every request of the run,
/// so it stays bounded whatever the skill and the module listing grow to.
const INTENT_PRELOAD_MAX: usize = 18_000;

/// The preload for a matched intent: the slot table, the module's endpoint listing (the same
/// text `otw_catalog {module}` returns, skipped when the current page already carries it or
/// the token cannot read the module) and the body of the first intent skill on the agent's
/// shelf. Capped at [`INTENT_PRELOAD_MAX`] characters.
async fn intent_preload(
    state: &AppState,
    intent: &agent::builtin::intents::Intent,
    tools: &ToolContext,
    page_module: Option<&str>,
) -> String {
    let mut out = format!(
        "\n\n## Task: {}\nRequired: {}. Fill these from the user's message. Ask only for one \
         the message leaves empty and that has no default.\n",
        intent.name,
        intent.required.join(", ")
    );
    if !intent.defaults.is_empty() {
        out.push_str("Defaults when the message is silent (state the ones you used):\n");
        for (slot, value) in intent.defaults {
            out.push_str(&format!("- {slot}: {value}\n"));
        }
    }
    if tools.has_mcp_tools()
        && page_module != Some(intent.module)
        && crate::mcp::can_read(&tools.permissions, intent.module)
    {
        out.push_str(&format!(
            "\n### {} endpoints\nOne schema: otw_catalog {{\"endpoint\":\"METHOD /path\"}}. \
             Descriptions: otw_catalog {{\"module\":\"{}\"}}.\n",
            intent.module, intent.module
        ));
        // A quarter of what is left at most: the skill body is worth more than the listing.
        let room = INTENT_PRELOAD_MAX.saturating_sub(out.len() + 1) / 4;
        let listing = crate::mcp::agent_catalog(&tools.permissions, Some(intent.module));
        out.push_str(&cap_text(&endpoint_lines(&listing), room, None));
        out.push('\n');
    }
    // The shelf resolved for this run, the same list `load_skill` enforces.
    if let Some(name) = intent.skills.iter().find(|s| tools.skills.iter().any(|t| t == *s)) {
        match store::skill_body(&state.pool, name).await {
            Ok(Some(body)) => {
                out.push_str(&format!(
                    "\n### Skill {name} (preloaded: call load_skill for it only if it is cut below)\n"
                ));
                let room = INTENT_PRELOAD_MAX.saturating_sub(out.len() + 1);
                out.push_str(&cap_text(&body, room, Some(name)));
                out.push('\n');
            }
            Ok(None) => {}
            Err(e) => tracing::warn!("agent: intent preload could not read skill {name}: {e:#}"),
        }
    }
    cap_text(&out, INTENT_PRELOAD_MAX, None)
}

/// The `METHOD /path` lines of a module listing, without descriptions or field lists: the
/// full listing of a large module (backtest: about 20k characters) would crowd the skill out.
fn endpoint_lines(listing: &str) -> String {
    const METHODS: [&str; 5] = ["GET ", "POST ", "PUT ", "PATCH ", "DELETE "];
    let mut out = String::new();
    for line in listing.lines().filter(|l| METHODS.iter().any(|m| l.starts_with(m))) {
        let head = line.split(" \u{2014} ").next().unwrap_or(line);
        out.push_str(head.trim_end());
        out.push('\n');
    }
    out
}

/// `text` cut to at most `max` bytes on a line boundary, with a note saying so. A cut skill
/// names the load_skill call that returns the rest.
fn cap_text(text: &str, max: usize, skill: Option<&str>) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let note = match skill {
        Some(name) => format!("\n[cut here: load_skill(\"{name}\") returns the rest]"),
        None => "\n[cut here]".to_string(),
    };
    let budget = max.saturating_sub(note.len());
    let mut end = budget.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind('\n').unwrap_or(end);
    format!("{}{note}", &text[..end])
}

/// Hard cap on messages sent verbatim. The summarizer normally keeps the unsummarized span
/// well below this; the cap only bites when summarization keeps failing.
const HISTORY_WINDOW: usize = 40;

/// Turn stored messages into the normalized provider model, keeping only the last
/// `HISTORY_WINDOW`. Tool-result rows (stored with role "tool") are delivered on a user-role
/// turn — both wire formats expect tool_result blocks in a user message.
///
/// The window must start on a plain user message: starting on a "tool" row would send a
/// tool_result whose tool_use fell outside the window (both providers 400 on that), and
/// Anthropic wants the first message to be user-role.
/// `window` is `Some(HISTORY_WINDOW)` for chat; `None` keeps every row (the Lab, which
/// compacts instead). The "start on a plain user row" rule holds either way.
pub(crate) fn build_messages_within(stored: &[store::Message], window: Option<usize>) -> Vec<Msg> {
    let mut start = window.map_or(0, |w| stored.len().saturating_sub(w));
    while start < stored.len() && stored[start].role != "user" {
        start += 1;
    }
    if start >= stored.len() {
        // Degenerate (no user row in the window — shouldn't happen: every run appends one).
        // Send nothing rather than a window starting on a tool row, which providers 400 on.
        return Vec::new();
    }
    // Ids of the catalog calls seen so far: a call always precedes its result.
    let mut catalog = std::collections::HashSet::new();
    stored[start..]
        .iter()
        .filter_map(|m| {
            let role = match m.role.as_str() {
                "assistant" => Role::Assistant,
                "user" | "tool" => Role::User,
                _ => return None,
            };
            let blocks: Vec<Block> = serde_json::from_value(m.content.clone()).unwrap_or_default();
            if blocks.is_empty() {
                return None;
            }
            // Same ceiling a fresh result gets on its way to the model, so reloading a
            // conversation cannot re-inflate a payload the run had already capped.
            agent::run::note_catalog_calls(&blocks, &mut catalog);
            Some(Msg { role, blocks: agent::run::cap_blocks(blocks, &catalog) })
        })
        .collect()
}

/// First line of the user's message, trimmed to a short title.
/// First line of the user's message as a short title. Short on purpose: this is a sidebar
/// label, not a summary — 60 characters overflowed the list and pushed the useful part of the
/// title out of view. Cuts on a word boundary when there is a reasonable one, so a title reads
/// as words rather than a chopped fragment.
fn auto_title(text: &str) -> String {
    const MAX: usize = 38;
    let first = text.lines().next().unwrap_or(text).trim();
    if first.chars().count() <= MAX {
        return first.to_string();
    }
    // Cut by characters, not bytes — a byte slice would split a multi-byte character.
    let head: String = first.chars().take(MAX).collect();
    // Back off to the last space, unless that throws away most of the title (one very long
    // word, e.g. a URL), in which case the hard cut is the better answer.
    let cut = match head.rfind(' ') {
        Some(i) if i >= MAX * 2 / 3 => i,
        _ => head.len(),
    };
    format!("{}…", head[..cut].trim_end())
}

// ── Export ────────────────────────────────────────────────────────────────────

async fn export_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let conv = store::get_conversation(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("conversation not found"))?;
    let messages = store::list_messages(&state.pool, id).await?;

    let title = if conv.title.is_empty() { "Conversation" } else { &conv.title };
    let mut md = format!("# {title}\n\n");
    for m in &messages {
        let who = match m.role.as_str() {
            "user" => "You",
            "assistant" => "Assistant",
            other => other,
        };
        let blocks: Vec<Block> = serde_json::from_value(m.content.clone()).unwrap_or_default();
        let text: String = blocks
            .iter()
            .filter_map(|b| match b {
                Block::Text { text } => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        if text.trim().is_empty() {
            continue;
        }
        md.push_str(&format!("**{who}** — {}\n\n{}\n\n", store::rfc3339_string(&m.created_at), text));
    }

    let filename = format!("conversation-{}.md", &id.to_string()[..8]);
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, "text/markdown; charset=utf-8".to_string()),
            (
                axum::http::header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        md,
    ))
}

// ── Trace ─────────────────────────────────────────────────────────────────────

/// How a conversation went, read back from its stored messages: the numbers the release gate
/// (testbook/agent) puts ceilings on, and the diagnostics card shows per conversation.
#[derive(Debug, Default, PartialEq, serde::Serialize)]
struct Trace {
    /// Assistant turns that called at least one tool. A turn is one provider request.
    rounds: usize,
    /// Tool calls in each of those turns, in order.
    calls_per_round: Vec<usize>,
    tool_calls: usize,
    /// Tool results flagged `is_error`.
    errors: usize,
    /// Characters the agent read back from `otw_catalog`.
    catalog_chars: usize,
    /// Tool results that carried a gateway warning line.
    warnings_seen: usize,
    /// The last assistant turn called no tool and asks the user for something (a question mark
    /// or one of [`ASKS_FOR_INPUT`]): the run ended on the user.
    stopped_to_ask: bool,
    input_tokens: i64,
    output_tokens: i64,
    cost_usd: f64,
}

/// Phrasings of a request for input that carry no question mark. The audit's stored run ended
/// on "What I need from you" and "Say the word", with no `?` anywhere.
const ASKS_FOR_INPUT: &[&str] =
    &["what i need from you", "say the word", "let me know", "please confirm", "please provide"];

fn asks_for_input(text: &str) -> bool {
    let lower = text.to_lowercase();
    text.contains('?') || ASKS_FOR_INPUT.iter().any(|p| lower.contains(p))
}

/// The structural half of [`Trace`], from `(role, content)` rows in stored order. Tokens and
/// cost come from the store's own sum. A row whose content is not a block list is skipped, the
/// way the export skips it.
fn trace_of(rows: &[(&str, &Value)]) -> Trace {
    let mut t = Trace::default();
    let mut catalog_ids = std::collections::HashSet::new();
    let mut last_assistant: Option<Vec<Block>> = None;
    for (role, content) in rows {
        let blocks: Vec<Block> = serde_json::from_value((*content).clone()).unwrap_or_default();
        let mut calls = 0;
        for b in &blocks {
            match b {
                Block::ToolUse { id, name, .. } => {
                    calls += 1;
                    if name == "otw_catalog" {
                        catalog_ids.insert(id.clone());
                    }
                }
                Block::ToolResult { tool_use_id, content, is_error } => {
                    t.errors += usize::from(*is_error);
                    if catalog_ids.contains(tool_use_id) {
                        t.catalog_chars += content.chars().count();
                    }
                    if content.contains("server warnings:") || content.contains("warning:") {
                        t.warnings_seen += 1;
                    }
                }
                _ => {}
            }
        }
        if calls > 0 {
            t.rounds += 1;
            t.calls_per_round.push(calls);
            t.tool_calls += calls;
        }
        if *role == "assistant" {
            last_assistant = Some(blocks);
        }
    }
    t.stopped_to_ask = last_assistant.is_some_and(|blocks| {
        !blocks.iter().any(|b| matches!(b, Block::ToolUse { .. }))
            && blocks.iter().any(|b| matches!(b, Block::Text { text } if asks_for_input(text)))
    });
    t
}

async fn conversation_trace(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    store::get_conversation(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("conversation not found"))?;
    let messages = store::list_messages(&state.pool, id).await?;
    let rows: Vec<(&str, &Value)> = messages.iter().map(|m| (m.role.as_str(), &m.content)).collect();
    let used = store::conversation_tokens(&state.pool, id).await?;
    let trace = Trace {
        input_tokens: i64::from(used.input),
        output_tokens: i64::from(used.output),
        cost_usd: used.cost_usd.unwrap_or(0.0),
        ..trace_of(&rows)
    };
    Ok(Json(serde_json::to_value(trace).unwrap_or_default()))
}

/// One chart the agent drew: the stored, already-reduced series.
async fn get_chart(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let chart = store::get_chart(&state.pool, id)
        .await?
        .ok_or_else(|| ApiError::not_found("chart not found"))?;
    Ok(Json(serde_json::to_value(chart).unwrap_or_default()))
}

// ── Memories ──────────────────────────────────────────────────────────────────

async fn list_memories(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let memories = store::list_memories(&state.pool).await?;
    Ok(Json(json!({ "memories": memories, "max": store::MEMORY_MAX_COUNT })))
}

#[derive(Deserialize)]
struct MemoryInput {
    #[serde(default)]
    slug: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    kind: String,
}

/// Upsert a memory by slug (create or replace). Enforces the count + size caps — slug and
/// description are capped too, since the whole index rides in every system prompt.
async fn upsert_memory(
    State(state): State<AppState>,
    Json(input): Json<MemoryInput>,
) -> Result<Json<Value>, ApiError> {
    let slug = agent::slugify(&input.slug);
    if slug.is_empty() {
        return Err(ApiError::bad_request("a slug (letters/digits/hyphens) is required"));
    }
    if slug.chars().count() > store::MEMORY_MAX_SLUG {
        return Err(ApiError::bad_request(&format!(
            "slug too long (max {} characters)",
            store::MEMORY_MAX_SLUG
        )));
    }
    if input.description.trim().chars().count() > store::MEMORY_MAX_DESC {
        return Err(ApiError::bad_request(&format!(
            "description too long (max {} characters)",
            store::MEMORY_MAX_DESC
        )));
    }
    if input.content.chars().count() > store::MEMORY_MAX_LEN {
        return Err(ApiError::bad_request(&format!(
            "memory too long (max {} characters)",
            store::MEMORY_MAX_LEN
        )));
    }
    // Count cap applies only to NEW slugs (updates don't grow the store).
    if store::get_memory(&state.pool, &slug).await?.is_none()
        && store::count_memories(&state.pool).await? >= store::MEMORY_MAX_COUNT
    {
        return Err(ApiError::bad_request(&format!(
            "memory limit reached ({}); delete some first",
            store::MEMORY_MAX_COUNT
        )));
    }
    // Provenance: UI writes are "manual"; the agent's memory_write tool stamps "agent".
    // Editing a memory here clears the persona stamp — once the user has rewritten it, the
    // fact is theirs, whichever persona first wrote it down.
    let kind = if input.kind.trim().is_empty() { "manual" } else { input.kind.trim() };
    let memory =
        store::upsert_memory(&state.pool, &slug, input.description.trim(), &input.content, kind, None)
            .await?;
    Ok(Json(json!({ "memory": memory })))
}

async fn delete_memory(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Value>, ApiError> {
    if !store::delete_memory(&state.pool, &slug).await? {
        return Err(ApiError::not_found("memory not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

// ── Skills ────────────────────────────────────────────────────────────────────

/// Skills, each with how many personas hold it. Editing a body changes it for every one of
/// them and deleting takes it off all their shelves, so the count travels with the row.
async fn list_skills(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let skills = store::list_skills(&state.pool).await?;
    let usage = store::skill_usage(&state.pool).await?;
    let out: Vec<Value> = skills
        .into_iter()
        .map(|s| {
            let used_by = usage.iter().find(|(id, _)| *id == s.id).map(|(_, n)| *n).unwrap_or(0);
            json!({ "skill": s, "used_by": used_by })
        })
        .collect();
    Ok(Json(json!({ "skills": out, "body_warn_chars": store::SKILL_BODY_WARN_CHARS })))
}

/// Shortest body that can plausibly be a procedure. A skill saved near-empty stays on every
/// persona's shelf, is advertised in their prompts, and `load_skill` serves the stub without a
/// word of warning — the agent then works with no instructions where it believes it has some.
const SKILL_BODY_MIN_CHARS: usize = 40;

fn validate_skill(input: &store::SkillInput) -> Result<(), ApiError> {
    if input.name.trim().is_empty() {
        return Err(ApiError::bad_request("skill name required"));
    }
    let len = input.body.trim().chars().count();
    if len < SKILL_BODY_MIN_CHARS {
        return Err(ApiError::bad_request(&format!(
            "skill body too short ({len} characters, min {SKILL_BODY_MIN_CHARS}) — a skill is \
             loaded verbatim as instructions; to take one out of service, disable it instead"
        )));
    }
    if input.body.chars().count() > store::SKILL_BODY_MAX_CHARS {
        return Err(ApiError::bad_request(&format!(
            "skill body too long ({} characters, max {}) — a skill is a procedure, not a manual; \
             split it or point at a document",
            input.body.chars().count(),
            store::SKILL_BODY_MAX_CHARS
        )));
    }
    Ok(())
}

async fn add_skill(
    State(state): State<AppState>,
    Json(mut input): Json<store::SkillInput>,
) -> Result<Json<Value>, ApiError> {
    input.name = input.name.trim().to_string();
    validate_skill(&input)?;
    let skill = store::add_skill(&state.pool, &input).await.map_err(dup_or(&input.name))?;
    Ok(Json(json!({ "skill": skill })))
}

async fn update_skill(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<store::SkillInput>,
) -> Result<Json<Value>, ApiError> {
    input.name = input.name.trim().to_string();
    validate_skill(&input)?;
    let skill = store::update_skill(&state.pool, id, &input)
        .await
        .map_err(dup_or(&input.name))?
        .ok_or_else(|| ApiError::not_found("skill not found"))?;
    Ok(Json(json!({ "skill": skill })))
}

async fn delete_skill(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    // Take it off every shelf first: a persona holding an id that no longer resolves shows an
    // editor listing a skill it can never load.
    store::purge_skill_from_shelves(&state.pool, id).await?;
    if !store::delete_skill(&state.pool, id).await? {
        return Err(ApiError::not_found("skill not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

// ── Personas + skills: export / import ────────────────────────────────────────
//
// A self-hosted box, so this is a plain feature: no review gate, no signing. What the
// operator loads into their own agent is their call (spec §9). The one fixed point is that
// none of it is in the MCP catalog — injected content can never make the agent widen its own
// shelf, because the agent has no route that touches personas or skills at all.

/// A skill as it travels: name, description, body, enabled. No ids — an import has to resolve
/// against the target box's own rows, and carrying ids would invite collisions with unrelated
/// skills that happen to share a uuid.
fn skill_export(s: &store::Skill) -> Value {
    json!({
        "name": s.name,
        "description": s.description,
        "body": s.body,
        "enabled": s.enabled,
    })
}

/// A persona plus the bodies of the skills on its shelf, so one file is enough to reproduce
/// it somewhere else. Shelves travel as skill NAMES for the same reason: names are what a
/// human reads in the file, and the importer re-resolves them to local ids.
async fn agent_export(state: &AppState, agent: &store::Agent) -> Result<Value, ApiError> {
    let all = store::list_skills(&state.pool).await?;
    let shelf = agent.shelf();
    let on_shelf: Vec<&store::Skill> = match &shelf {
        otw_store::agent::Shelf::All => all.iter().collect(),
        otw_store::agent::Shelf::Only(ids) => all.iter().filter(|s| ids.contains(&s.id)).collect(),
    };
    Ok(json!({
        "name": agent.name,
        "system_prompt": agent.system_prompt,
        "auto_approve_writes": agent.auto_approve_writes,
        // "*" survives the trip, so exporting the default assistant re-imports as itself.
        "skills": match &shelf {
            otw_store::agent::Shelf::All => json!([otw_store::agent::SHELF_ALL]),
            otw_store::agent::Shelf::Only(_) =>
                json!(on_shelf.iter().map(|s| s.name.clone()).collect::<Vec<_>>()),
        },
        "skill_bodies": on_shelf.iter().map(|s| skill_export(s)).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
struct ExportQuery {
    /// One persona by id. Omit for the whole shelf (every persona + every skill).
    #[serde(default)]
    agent: Option<Uuid>,
    /// One skill by id.
    #[serde(default)]
    skill: Option<Uuid>,
}

/// Export a persona, a skill, or everything, as a JSON bundle with the markdown inline.
async fn export_shelf(
    State(state): State<AppState>,
    Query(q): Query<ExportQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let (payload, name) = if let Some(id) = q.agent {
        let agent = store::get_agent(&state.pool, id)
            .await?
            .ok_or_else(|| ApiError::not_found("agent not found"))?;
        let file = format!("otw-persona-{}.json", crate::agent::slugify(&agent.name));
        (json!({ "version": 1, "personas": [agent_export(&state, &agent).await?] }), file)
    } else if let Some(id) = q.skill {
        let skill = store::get_skill(&state.pool, id)
            .await?
            .ok_or_else(|| ApiError::not_found("skill not found"))?;
        let file = format!("otw-skill-{}.json", crate::agent::slugify(&skill.name));
        (json!({ "version": 1, "skills": [skill_export(&skill)] }), file)
    } else {
        let agents = store::list_agents(&state.pool).await?;
        let mut personas = Vec::with_capacity(agents.len());
        for a in &agents {
            personas.push(agent_export(&state, a).await?);
        }
        let skills: Vec<Value> =
            store::list_skills(&state.pool).await?.iter().map(skill_export).collect();
        (json!({ "version": 1, "personas": personas, "skills": skills }), "otw-agent-shelf.json".to_string())
    };
    let body = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into());
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, "application/json; charset=utf-8".to_string()),
            (
                axum::http::header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
        ],
        body,
    ))
}

#[derive(Deserialize, Default)]
struct ImportBundle {
    #[serde(default)]
    personas: Vec<Value>,
    #[serde(default)]
    skills: Vec<Value>,
    /// Overwrite a skill body / persona prompt when the name already exists. Off by default:
    /// an import should not silently rewrite work that is already on the box.
    #[serde(default)]
    overwrite: bool,
}

/// Import a bundle produced by [`export_shelf`]. Names are the identity: an existing name is
/// skipped, or replaced when `overwrite` is set. Imported personas are user-owned — never
/// builtin, so the seeder never touches them and "reset to shipped" is not offered.
async fn import_shelf(
    State(state): State<AppState>,
    Json(bundle): Json<ImportBundle>,
) -> Result<Json<Value>, ApiError> {
    let mut skills_added = 0usize;
    let mut skills_updated = 0usize;
    let mut skills_skipped = 0usize;
    let mut personas_added = 0usize;
    let mut personas_updated = 0usize;
    let mut personas_skipped = 0usize;

    // Skills first: a persona's shelf is resolved against what exists after this step, so a
    // bundle carrying both lands complete in one pass.
    let mut loose: Vec<Value> = bundle.skills.clone();
    for p in &bundle.personas {
        if let Some(bodies) = p.get("skill_bodies").and_then(|v| v.as_array()) {
            loose.extend(bodies.iter().cloned());
        }
    }
    for raw in &loose {
        let input = store::SkillInput {
            name: raw.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string(),
            description: raw
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            body: raw.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            enabled: raw.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true),
        };
        if input.name.is_empty() {
            continue;
        }
        validate_skill(&input)?;
        let existing = store::list_skills(&state.pool)
            .await?
            .into_iter()
            .find(|s| s.name == input.name);
        match existing {
            None => {
                store::add_skill(&state.pool, &input).await.map_err(dup_or(&input.name))?;
                skills_added += 1;
            }
            Some(s) if bundle.overwrite => {
                store::update_skill(&state.pool, s.id, &input).await.map_err(dup_or(&input.name))?;
                skills_updated += 1;
            }
            Some(_) => skills_skipped += 1,
        }
    }

    for raw in &bundle.personas {
        let name = raw.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if name.is_empty() {
            continue;
        }
        check_agent_name(&name)?;
        let existing = store::list_agents(&state.pool)
            .await?
            .into_iter()
            .find(|a| a.name.trim().to_lowercase() == name.to_lowercase());
        match (&existing, bundle.overwrite) {
            // Same name, no overwrite: leave what is on the box alone.
            (Some(_), false) => {
                personas_skipped += 1;
                continue;
            }
            // Same name with overwrite: the flag says the bundle wins, for the prompt and the
            // shelf exactly as it does for a skill body. Provider, model and token stay local
            // — they are this install's wiring, not the persona's content.
            _ => {}
        }
        // Shelf by name → local ids. A name that did not come with a body and is not already
        // here simply is not on the shelf: better a narrower persona than one that claims a
        // skill it cannot load.
        let declared: Vec<String> = raw
            .get("skills")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        let skills = if declared.iter().any(|s| s == otw_store::agent::SHELF_ALL) {
            json!([otw_store::agent::SHELF_ALL])
        } else {
            let refs: Vec<&str> = declared.iter().map(String::as_str).collect();
            let ids = crate::agent::builtin::seed::shelf_ids(&state.pool, &refs).await?;
            json!(ids)
        };
        let prompt = raw.get("system_prompt").and_then(|v| v.as_str()).unwrap_or("").trim();
        let auto = raw.get("auto_approve_writes").and_then(|v| v.as_bool());
        match existing {
            Some(a) => {
                let upd = store::AgentUpdate {
                    name: Some(name.clone()),
                    system_prompt: Some(prompt.to_string()),
                    skills: Some(skills),
                    auto_approve_writes: auto,
                    ..Default::default()
                };
                store::update_agent(&state.pool, a.id, &upd).await?;
                personas_updated += 1;
            }
            None => {
                let agent = store::create_agent(&state.pool, &name, prompt, &skills).await?;
                if let Some(flag) = auto {
                    let upd =
                        store::AgentUpdate { auto_approve_writes: Some(flag), ..Default::default() };
                    store::update_agent(&state.pool, agent.id, &upd).await?;
                }
                personas_added += 1;
            }
        }
    }

    Ok(Json(json!({
        "personas_added": personas_added,
        "personas_updated": personas_updated,
        "personas_skipped": personas_skipped,
        "skills_added": skills_added,
        "skills_updated": skills_updated,
        "skills_skipped": skills_skipped,
    })))
}

/// Map a unique-violation on the skill name to a friendly 400, else pass through.
fn dup_or(name: &str) -> impl Fn(anyhow::Error) -> ApiError + '_ {
    move |e| {
        if e.to_string().contains("agent_skills_name_key") || e.chain().any(|c| c.to_string().contains("duplicate key")) {
            ApiError::bad_request(&format!("a skill named \"{name}\" already exists"))
        } else {
            e.into()
        }
    }
}

#[cfg(test)]
mod model_resolution_tests {
    use super::*;
    use time::OffsetDateTime;

    fn agent(provider: Option<Uuid>, model: &str, params: Value) -> store::Agent {
        store::Agent {
            id: Uuid::new_v4(),
            name: "a".into(),
            system_prompt: String::new(),
            provider_id: provider,
            model: model.into(),
            params,
            mcp_token_id: None,
            skills: json!(["*"]),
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

    fn conv(provider: Option<Uuid>, model: &str) -> store::Conversation {
        store::Conversation {
            id: Uuid::new_v4(),
            agent_id: Uuid::new_v4(),
            title: String::new(),
            summary: String::new(),
            summary_covers: 0,
            mcp_token_id: None,
            mcp_servers: json!([]),
            backtest_runs: 0,
            provider_id: provider,
            model: model.into(),
            limit_output_tokens: None,
            limit_cost_usd: None,
            memory_enabled: true,
            kind: "chat".into(),
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
            last_message_at: None,
        }
    }

    /// Nothing overridden anywhere: the default agent supplies everything, exactly as before
    /// per-conversation models existed.
    #[test]
    fn inherits_from_the_default_agent() {
        let p = Uuid::new_v4();
        let def = agent(Some(p), "sonnet", json!({ "max_tokens": 4096 }));
        let c = resolve_model(&conv(None, ""), &agent(None, "", json!({})), &def).unwrap();
        assert_eq!(c.provider_id, p);
        assert_eq!(c.model, "sonnet");
        assert_eq!(c.params, json!({ "max_tokens": 4096 }));
    }

    /// A persona with its own provider wins over the default agent.
    #[test]
    fn the_persona_beats_the_default_agent() {
        let (p1, p2) = (Uuid::new_v4(), Uuid::new_v4());
        let def = agent(Some(p1), "cheap", json!({}));
        let persona = agent(Some(p2), "strong", json!({}));
        let c = resolve_model(&conv(None, ""), &persona, &def).unwrap();
        assert_eq!(c.provider_id, p2);
        assert_eq!(c.model, "strong");
    }

    /// The point of the feature: two chats on the same persona, different models.
    #[test]
    fn the_conversation_beats_the_persona() {
        let (p1, p2) = (Uuid::new_v4(), Uuid::new_v4());
        let def = agent(Some(p1), "cheap", json!({}));
        let persona = agent(Some(p1), "strong", json!({}));
        let here = resolve_model(&conv(Some(p2), "local-llama"), &persona, &def).unwrap();
        assert_eq!(here.provider_id, p2);
        assert_eq!(here.model, "local-llama");
        // …while a sibling conversation with no override still gets the persona's.
        let there = resolve_model(&conv(None, ""), &persona, &def).unwrap();
        assert_eq!((there.provider_id, there.model.as_str()), (p1, "strong"));
    }

    /// The trap: switching provider must drop the old vendor's model id, or the new endpoint
    /// gets asked for a model it has never heard of.
    #[test]
    fn switching_provider_does_not_carry_the_old_model_id() {
        let (anthropic, openai) = (Uuid::new_v4(), Uuid::new_v4());
        let persona = agent(Some(anthropic), "claude-opus-4-8", json!({}));
        let def = agent(Some(anthropic), "claude-opus-4-8", json!({}));
        let c = resolve_model(&conv(Some(openai), ""), &persona, &def).unwrap();
        assert_eq!(c.provider_id, openai);
        assert_eq!(c.model, "", "must fall back to the new provider's own default");
    }

    /// Overriding only the model is picking another model from the same vendor — allowed.
    #[test]
    fn model_only_override_keeps_the_inherited_provider() {
        let p = Uuid::new_v4();
        let persona = agent(Some(p), "strong", json!({}));
        let c = resolve_model(&conv(None, "  fast  "), &persona, &persona).unwrap();
        assert_eq!(c.provider_id, p);
        assert_eq!(c.model, "fast", "trimmed");
    }

    /// Params are generic knobs, so an empty set on the persona falls back rather than
    /// silently sending a provider default the user never chose.
    #[test]
    fn params_fall_back_when_the_persona_sets_none() {
        let p = Uuid::new_v4();
        let def = agent(Some(p), "m", json!({ "max_tokens": 8192 }));
        let persona = agent(Some(p), "m", json!({}));
        assert_eq!(
            resolve_model(&conv(None, ""), &persona, &def).unwrap().params,
            json!({ "max_tokens": 8192 })
        );
        let persona = agent(Some(p), "m", json!({ "max_tokens": 1024 }));
        assert_eq!(
            resolve_model(&conv(None, ""), &persona, &def).unwrap().params,
            json!({ "max_tokens": 1024 })
        );
    }

    /// No provider anywhere is a configuration error, reported rather than guessed at.
    #[test]
    fn no_provider_anywhere_resolves_to_nothing() {
        let none = agent(None, "", json!({}));
        assert!(resolve_model(&conv(None, ""), &none, &none).is_none());
    }
}

#[cfg(test)]
mod title_tests {
    use super::auto_title;

    #[test]
    fn short_titles_are_untouched() {
        assert_eq!(auto_title("Prep my session"), "Prep my session");
    }

    /// The case that prompted this: a long first line must not fill the sidebar.
    #[test]
    fn long_titles_cut_on_a_word_boundary() {
        let t = auto_title("Backtest a 20/50 EMA crossover long-only on my BTCUSDT data with realistic costs");
        assert!(t.chars().count() <= 39, "too long: {t:?} ({})", t.chars().count());
        assert!(t.ends_with('…'));
        // No half-word before the ellipsis.
        assert!(!t.trim_end_matches('…').ends_with("cross"), "cut mid-word: {t:?}");
    }

    /// One unbroken token (a URL) has no usable space — a hard cut beats returning almost
    /// nothing.
    #[test]
    fn unbreakable_titles_still_get_cut() {
        let t = auto_title("https://example.com/a/very/long/path/that/never/breaks/anywhere/at/all");
        assert!(t.chars().count() <= 39);
        assert!(t.ends_with('…'));
    }

    /// Multi-byte characters must not be split (a byte slice would panic or corrupt).
    #[test]
    fn multibyte_titles_are_safe() {
        let t = auto_title("Analyse le marché des crypto­monnaies européennes en détail aujourd'hui");
        assert!(t.chars().count() <= 39);
        let t2 = auto_title("请详细分析一下比特币在过去五年的价格走势以及波动率的变化情况和风险");
        assert!(t2.chars().count() <= 39);
    }

    #[test]
    fn only_the_first_line_is_used() {
        assert_eq!(auto_title("Line one\nLine two"), "Line one");
    }
}

#[cfg(test)]
mod intent_preload_tests {
    use super::{cap_text, endpoint_lines, INTENT_PRELOAD_MAX};

    #[test]
    fn short_text_is_untouched() {
        assert_eq!(cap_text("a\nb", 10, None), "a\nb");
    }

    #[test]
    fn long_text_is_cut_on_a_line_and_says_so() {
        let text = "line one\nline two\nline three\n".repeat(50);
        let out = cap_text(&text, 100, Some("backtest-run"));
        assert!(out.len() <= 100, "{} > 100", out.len());
        assert!(out.ends_with("[cut here: load_skill(\"backtest-run\") returns the rest]"));
        let kept = out.split("\n[cut here").next().unwrap();
        assert!(kept.ends_with("line one") || kept.ends_with("line two") || kept.ends_with("line three"));
    }

    #[test]
    fn multibyte_text_is_cut_on_a_char_boundary() {
        let text = "é".repeat(200);
        let out = cap_text(&text, 51, None);
        assert!(out.len() <= 51);
    }

    /// The compact backtest listing keeps every endpoint and fits the quarter of the budget it
    /// is given, so it is never cut.
    #[test]
    fn backtest_endpoint_lines_fit_a_quarter_of_the_budget() {
        let perms = serde_json::json!({ "backtest": "rw" });
        let listing = crate::mcp::agent_catalog(&perms, Some("backtest"));
        let lines = endpoint_lines(&listing);
        assert!(lines.contains("POST /api/backtest/run"), "{lines}");
        assert!(!lines.contains('\u{2014}'), "descriptions leaked: {lines}");
        assert!(lines.len() < INTENT_PRELOAD_MAX / 4 - 600, "{} chars", lines.len());
    }
}

#[cfg(test)]
mod trace_tests {
    use super::trace_of;
    use serde_json::{json, Value};

    fn call(id: &str, name: &str) -> Value {
        json!({ "type": "tool_use", "id": id, "name": name, "input": {} })
    }
    fn result(id: &str, content: &str, is_error: bool) -> Value {
        json!({ "type": "tool_result", "tool_use_id": id, "content": content, "is_error": is_error })
    }
    fn text(t: &str) -> Value {
        json!({ "type": "text", "text": t })
    }

    /// Modelled on the stored run behind the robustness audit (conversation
    /// 0b3582fb-9f57-4dd6-af77-ce170656cda4, AAPL 1h MACD, deepseek-v4-flash). Read-only from
    /// the live DB, its trace is rounds 7, calls_per_round [3, 3, 2, 2, 1, 1, 1], tool_calls 13,
    /// errors 0, catalog_chars 121841 and stopped_to_ask true: it ended asking for Alpaca keys
    /// ("What I need from you", "Say the word", no question mark) with no backtest run.
    /// The shape here is the same, so a change in how a round is counted shows up on both.
    #[test]
    fn the_audit_run_shape_counts_seven_rounds_and_a_stop_to_ask() {
        let mut rows: Vec<(&str, Value)> = vec![("user", json!([text("Backtest MACD on AAPL 1h")]))];
        let mut n = 0;
        for (round, names) in [
            vec!["otw_catalog", "otw_catalog", "otw_catalog"],
            vec!["otw_read", "otw_catalog", "otw_catalog"],
            vec!["otw_catalog", "otw_read"],
            vec!["otw_read", "otw_catalog"],
            vec!["otw_read"],
            vec!["otw_read"],
            vec!["otw_read"],
        ]
        .into_iter()
        .enumerate()
        {
            let mut asst = vec![json!({ "type": "thinking", "text": "why?" }), text(&format!("round {round}"))];
            let mut res = Vec::new();
            for name in names {
                n += 1;
                let id = format!("c{n}");
                asst.push(call(&id, name));
                let body = if name == "otw_catalog" { "x".repeat(100) } else { "server warnings: 0 trades\n{}".into() };
                res.push(result(&id, &body, false));
            }
            rows.push(("assistant", Value::Array(asst)));
            rows.push(("tool", Value::Array(res)));
        }
        rows.push(("assistant", json!([text("## What I need from you\n\nAlpaca keys. Say the word and I start.")])));
        let refs: Vec<(&str, &Value)> = rows.iter().map(|(r, c)| (*r, c)).collect();
        let t = trace_of(&refs);
        assert_eq!(t.rounds, 7);
        assert_eq!(t.calls_per_round, vec![3, 3, 2, 2, 1, 1, 1]);
        assert_eq!(t.tool_calls, 13);
        assert_eq!(t.errors, 0);
        assert_eq!(t.catalog_chars, 700, "seven otw_catalog results of 100 chars");
        assert_eq!(t.warnings_seen, 6, "the six otw_read results");
        assert!(t.stopped_to_ask);
    }

    #[test]
    fn errors_count_and_a_final_answer_is_no_stop() {
        let rows = [
            ("user", json!([text("run it")])),
            ("assistant", json!([call("a", "otw_compute"), call("b", "otw_read")])),
            ("tool", json!([result("a", "400: unknown indicator `SMA`, valid: sma, ema", true), result("b", "ok", false)])),
            ("assistant", json!([text("Done: total return 12%. Sharpe 0.9.")])),
        ];
        let refs: Vec<(&str, &Value)> = rows.iter().map(|(r, c)| (*r, c)).collect();
        let t = trace_of(&refs);
        assert_eq!((t.rounds, t.tool_calls, t.errors, t.catalog_chars, t.warnings_seen), (1, 2, 1, 0, 0));
        assert!(!t.stopped_to_ask);
    }

    /// A question asked in thinking, or in a turn that still calls a tool, is not a stop.
    #[test]
    fn only_a_question_in_a_final_text_is_a_stop() {
        let rows = [
            ("assistant", json!([text("Which one?"), call("a", "otw_read")])),
            ("tool", json!([result("a", "ok", false)])),
            ("assistant", json!([{ "type": "thinking", "text": "ask?" }, text("Here it is.")])),
        ];
        let refs: Vec<(&str, &Value)> = rows.iter().map(|(r, c)| (*r, c)).collect();
        assert!(!trace_of(&refs).stopped_to_ask);
        assert!(!trace_of(&[]).stopped_to_ask);
        let asked = [("assistant", json!([text("Do you want the 1d series instead?")]))];
        let refs: Vec<(&str, &Value)> = asked.iter().map(|(r, c)| (*r, c)).collect();
        assert!(trace_of(&refs).stopped_to_ask);
        let junk = json!("not blocks");
        assert_eq!(trace_of(&[("assistant", &junk)]).rounds, 0);
    }
}
