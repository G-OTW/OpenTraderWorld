//! Chart AI shortcuts: a saved prompt plus a strict output format, run once against an agent
//! provider over the stored bars of a chart pane.
//!
//! - `GET/POST       /api/histviz/ai/shortcuts`       list, create
//! - `PUT/DELETE     /api/histviz/ai/shortcuts/{id}`  replace, delete
//! - `POST           /api/histviz/ai/run`             one provider call, validated items back
//!
//! A run reuses the agent's providers, models, params and skills, but it is not a chat: no
//! conversation, no tools, nothing persisted. The model is asked for one JSON object and the
//! answer is checked against the shortcut's kind before anything reaches the chart, so the
//! client only ever draws typed, finite values.

use std::time::Duration;

use axum::{
    extract::{Path, State},
    routing::{post, put},
    Json, Router,
};
use futures::StreamExt;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::agent::provider::{ChatRequest, Block, Msg, ProviderEvent, Role, StopReason, Usage};
use crate::{ApiError, AppState};
use otw_store::agent as agent_store;
use otw_store::histdata as hist_store;
use otw_store::histviz_ai as store;

const KINDS: &[&str] = &["levels", "points", "ohlc", "drawings"];
/// Every drawing tool a `drawings` shortcut may ask for; the default set when `style.tools`
/// is empty.
const TOOLS: &[&str] = &["trend", "channel", "hline", "hray", "vline", "rect", "fib", "fibext", "text"];
const LEVEL_TOOLS: &[&str] = &["hline", "hray"];
const MIN_BARS: i32 = 10;
const MAX_BARS: i32 = 5000;
/// Item caps: what one answer may draw.
const MAX_ITEMS: usize = 50;
const MAX_CANDLES: usize = 500;
const MAX_LABEL_CHARS: usize = 80;
/// A run's own deadline. The global request ceiling does not apply to this route (see
/// `security::UNBOUNDED_PATHS`): a reasoning model can think for minutes, and the user can
/// cancel from the menu at any time (a dropped request drops the provider call).
pub(crate) const RUN_TIMEOUT: Duration = Duration::from_secs(600);
/// Indicator series ride in the run body next to nothing else; a few long series on 5000 bars
/// stay well under this.
const RUN_BODY_BYTES: usize = 8 << 20;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/histviz/ai/shortcuts", axum::routing::get(list_shortcuts).post(create_shortcut))
        .route("/api/histviz/ai/shortcuts/{id}", put(update_shortcut).delete(delete_shortcut))
        .route(
            "/api/histviz/ai/run",
            post(run_shortcut).layer(axum::extract::DefaultBodyLimit::max(RUN_BODY_BYTES)),
        )
}

// ── Shortcuts ──────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct ShortcutBody {
    name: String,
    prompt: String,
    output_kind: String,
    #[serde(default)]
    style: Value,
    #[serde(default = "default_bars")]
    bars: i32,
    #[serde(default)]
    include_indicators: bool,
    #[serde(default)]
    provider_id: Option<Uuid>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    skill_id: Option<Uuid>,
    #[serde(default)]
    skill_text: Option<String>,
    #[serde(default)]
    params: Value,
}

fn default_bars() -> i32 {
    200
}

/// A null or missing object field reads as `{}`.
fn object_or_empty(v: Value, what: &str) -> Result<Value, ApiError> {
    match v {
        Value::Null => Ok(json!({})),
        Value::Object(_) => Ok(v),
        _ => Err(ApiError::bad_request(&format!("{what} must be an object"))),
    }
}

/// Check the style keys the chart reads; anything else is stored as given.
fn validate_style(style: &Value) -> Result<(), String> {
    let Some(map) = style.as_object() else { return Err("style must be an object".into()) };
    let present = |k: &str| map.get(k).filter(|v| !v.is_null());
    if present("color").is_some_and(|v| !v.is_string()) {
        return Err("style.color must be a string".into());
    }
    for k in ["width", "size"] {
        if present(k).is_some_and(|v| !v.as_f64().is_some_and(f64::is_finite)) {
            return Err(format!("style.{k} must be a number"));
        }
    }
    if let Some(t) = present("tool") {
        if !t.as_str().is_some_and(|s| LEVEL_TOOLS.contains(&s)) {
            return Err("style.tool must be \"hline\" or \"hray\"".into());
        }
    }
    if let Some(t) = present("tools") {
        let Some(list) = t.as_array() else { return Err("style.tools must be an array".into()) };
        for x in list {
            if !x.as_str().is_some_and(|s| TOOLS.contains(&s)) {
                return Err(format!("style.tools: unknown tool {x}, expected one of {}", TOOLS.join(", ")));
            }
        }
    }
    Ok(())
}

struct CleanShortcut {
    name: String,
    prompt: String,
    output_kind: String,
    style: Value,
    bars: i32,
    include_indicators: bool,
    provider_id: Option<Uuid>,
    model: String,
    skill_id: Option<Uuid>,
    skill_text: String,
    params: Value,
}

impl CleanShortcut {
    fn input(&self) -> store::AiShortcutInput<'_> {
        store::AiShortcutInput {
            name: &self.name,
            prompt: &self.prompt,
            output_kind: &self.output_kind,
            style: &self.style,
            bars: self.bars,
            include_indicators: self.include_indicators,
            provider_id: self.provider_id,
            model: &self.model,
            skill_id: self.skill_id,
            skill_text: &self.skill_text,
            params: &self.params,
        }
    }
}

fn validate_shortcut(b: ShortcutBody) -> Result<CleanShortcut, ApiError> {
    let name = b.name.trim().to_string();
    if name.is_empty() {
        return Err(ApiError::bad_request("name is required"));
    }
    let prompt = b.prompt.trim().to_string();
    if prompt.is_empty() {
        return Err(ApiError::bad_request("prompt is required"));
    }
    let output_kind = b.output_kind.trim().to_string();
    if !KINDS.contains(&output_kind.as_str()) {
        return Err(ApiError::bad_request("output_kind must be levels, points, ohlc or drawings"));
    }
    if !(MIN_BARS..=MAX_BARS).contains(&b.bars) {
        return Err(ApiError::bad_request(&format!("bars must be between {MIN_BARS} and {MAX_BARS}")));
    }
    let style = object_or_empty(b.style, "style")?;
    validate_style(&style).map_err(|e| ApiError::bad_request(&e))?;
    let params = object_or_empty(b.params, "params")?;
    match params.get(REASONING_KEY) {
        None | Some(Value::Null) => {}
        Some(Value::String(l)) if REASONING_LEVELS.contains(&l.as_str()) => {}
        Some(_) => return Err(ApiError::bad_request("reasoning must be none, low, medium or high")),
    }
    Ok(CleanShortcut {
        name,
        prompt,
        output_kind,
        style,
        bars: b.bars,
        include_indicators: b.include_indicators,
        provider_id: b.provider_id,
        model: b.model.unwrap_or_default().trim().to_string(),
        skill_id: b.skill_id,
        skill_text: b.skill_text.unwrap_or_default().trim().to_string(),
        params,
    })
}

async fn list_shortcuts(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let shortcuts = store::list_shortcuts(&state.pool).await?;
    Ok(Json(json!({ "shortcuts": shortcuts })))
}

async fn create_shortcut(
    State(state): State<AppState>,
    Json(body): Json<ShortcutBody>,
) -> Result<Json<Value>, ApiError> {
    let clean = validate_shortcut(body)?;
    let shortcut = store::create_shortcut(&state.pool, clean.input()).await?;
    Ok(Json(json!({ "shortcut": shortcut })))
}

async fn update_shortcut(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<ShortcutBody>,
) -> Result<Json<Value>, ApiError> {
    let clean = validate_shortcut(body)?;
    let shortcut = store::update_shortcut(&state.pool, id, clean.input())
        .await?
        .ok_or_else(|| ApiError::not_found("shortcut not found"))?;
    Ok(Json(json!({ "shortcut": shortcut })))
}

async fn delete_shortcut(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    if !store::delete_shortcut(&state.pool, id).await? {
        return Err(ApiError::not_found("shortcut not found"));
    }
    Ok(Json(json!({ "ok": true })))
}

// ── Run ────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct RunBody {
    shortcut_id: Uuid,
    provider: String,
    asset_type: String,
    ticker: String,
    timeframe: String,
    #[serde(default)]
    indicators: Option<Vec<IndicatorIn>>,
    /// The bars the chart holds, `[t_ms, open, high, low, close, volume]` oldest first: what
    /// the user sees is what the model reads, stored or not. Omitted, the stored bars serve.
    #[serde(default)]
    bars: Option<Vec<[f64; 6]>>,
}

/// One indicator series from the chart: `[t_ms, value | null]` pairs.
#[derive(Deserialize, Clone, Debug, Default)]
pub(crate) struct IndicatorIn {
    pub name: String,
    #[serde(default)]
    pub points: Vec<(f64, Option<f64>)>,
}

/// One bar as the prompt carries it: t in epoch ms, open, high, low, close, volume.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PromptBar {
    pub t: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

/// Everything the prompt is built from.
pub(crate) struct PromptInput<'a> {
    pub kind: &'a str,
    pub prompt: &'a str,
    /// Drawing tools the answer may use (only read for `drawings`).
    pub tools: &'a [String],
    pub provider: &'a str,
    pub asset_type: &'a str,
    pub ticker: &'a str,
    pub timeframe: &'a str,
    /// Ascending, at least one.
    pub bars: &'a [PromptBar],
    pub step_ms: i64,
    pub skill: Option<&'a str>,
    pub indicators: &'a [IndicatorIn],
}

/// What the answer is checked against.
pub(crate) struct ParseCtx {
    pub last_bar_t: i64,
    pub tools: Vec<String>,
}

async fn run_shortcut(
    State(state): State<AppState>,
    Json(body): Json<RunBody>,
) -> Result<Json<Value>, ApiError> {
    // a. The shortcut.
    let sc = store::get_shortcut(&state.pool, body.shortcut_id)
        .await?
        .ok_or_else(|| ApiError::not_found("shortcut not found"))?;
    if crate::demo::enabled() {
        return Err(ApiError::bad_request("demo: chart AI is disabled"));
    }

    // b. Provider, model, key, params: the shortcut's own choice, then the default agent's.
    let default_agent = agent_store::default_agent(&state.pool).await?;
    let provider_id = sc
        .provider_id
        .or(default_agent.provider_id)
        .ok_or_else(|| ApiError::bad_request("no provider configured: add one in agent settings"))?;
    let prow = agent_store::get_provider(&state.pool, provider_id)
        .await?
        .ok_or_else(|| ApiError::bad_request("configured provider was deleted"))?;
    if !prow.enabled {
        return Err(ApiError::bad_request("the configured provider is disabled"));
    }
    let model = match sc.model.trim() {
        "" => prow.default_model.trim().to_string(),
        m => m.to_string(),
    };
    if model.is_empty() {
        return Err(ApiError::bad_request("no model set: choose one in the shortcut or in agent settings"));
    }
    // No key is fine (local servers); a hosted one rejects the call itself.
    let key = agent_store::provider_key(&state.pool, &state.cipher, provider_id)
        .await?
        .unwrap_or_default();
    let dyn_provider = crate::agent::build_provider(&prow.kind, &prow.base_url, key)
        .ok_or_else(|| ApiError::bad_request("unknown provider kind"))?;
    let params = merge_params(&default_agent.params, &sc.params);
    let params = apply_reasoning(params, &prow.kind, &prow.base_url);

    // c. The bars: the chart's own first (they may be live, never stored), the stored ones
    //    behind them when the chart holds fewer than the shortcut asks for.
    let (provider, asset_type, ticker, timeframe) =
        (body.provider.trim(), body.asset_type.trim(), body.ticker.trim(), body.timeframe.trim());
    let want = sc.bars.clamp(MIN_BARS, MAX_BARS) as usize;
    let mut bars = chart_bars(body.bars.as_deref().unwrap_or(&[]), want);
    if bars.len() < want {
        if let Some(ds) = hist_store::find_dataset(&state.pool, provider, asset_type, ticker, timeframe).await? {
            let before = bars.first().map(|b| {
                time::OffsetDateTime::from_unix_timestamp_nanos(b.t as i128 * 1_000_000)
                    .unwrap_or(time::OffsetDateTime::UNIX_EPOCH)
            });
            let missing = (want - bars.len()) as i64;
            let rows = hist_store::read_bars(&state.pool, ds.id, None, before, missing + 1).await?;
            let first_t = bars.first().map(|b| b.t).unwrap_or(i64::MAX);
            let older: Vec<PromptBar> = rows
                .iter()
                .map(|b| PromptBar {
                    t: (b.ts.unix_timestamp_nanos() / 1_000_000) as i64,
                    open: b.open,
                    high: b.high,
                    low: b.low,
                    close: b.close,
                    volume: b.volume,
                })
                .filter(|b| b.t < first_t)
                .collect();
            bars.splice(0..0, older);
            if bars.len() > want {
                bars.drain(0..bars.len() - want);
            }
        }
    }
    let Some(last) = bars.last().copied() else {
        return Err(ApiError::bad_request(&format!("no bars for {ticker} {timeframe}: load the chart or download it first")));
    };
    let step_ms = step_ms(&bars, timeframe);

    // d. The prompt.
    let skill = match sc.skill_id {
        Some(id) => agent_store::get_skill(&state.pool, id).await?.filter(|s| s.enabled).map(|s| s.body),
        None => None,
    }
    .filter(|b| !b.trim().is_empty())
    .or_else(|| Some(sc.skill_text.clone()).filter(|t| !t.trim().is_empty()));
    let tools = drawing_tools(&sc.style);
    let indicators = if sc.include_indicators { body.indicators.unwrap_or_default() } else { Vec::new() };
    let (system, system_tail, user) = build_messages(&PromptInput {
        kind: &sc.output_kind,
        prompt: &sc.prompt,
        tools: &tools,
        provider,
        asset_type,
        ticker,
        timeframe,
        bars: &bars,
        step_ms,
        skill: skill.as_deref(),
        indicators: &indicators,
    });
    let req = ChatRequest {
        model: model.clone(),
        system,
        system_tail,
        messages: vec![Msg { role: Role::User, blocks: vec![Block::Text { text: user }] }],
        tools: Vec::new(),
        params,
    };

    // e. One call, text collected. The adapters record the call on the rate dashboard; the
    //    log keeps what the model answered, so a wrong drawing can be audited afterwards.
    let started = std::time::Instant::now();
    let mut log = RunLog::new(&sc.name, &model, started);
    let (text, usage, stop) = tokio::time::timeout(RUN_TIMEOUT, collect(dyn_provider.as_ref(), req))
        .await
        .map_err(|_| log.fail(&format!("no answer within {}s", RUN_TIMEOUT.as_secs())))?
        .map_err(|e| log.fail(&e))?;
    let input_tokens = usage.input_tokens + usage.cache_read_tokens + usage.cache_write_tokens;
    log.answered(stop, input_tokens, usage.output_tokens, usage.cost_usd, &text);
    let spent = json!({
        "input_tokens": input_tokens,
        "output_tokens": usage.output_tokens,
        "cost_usd": usage.cost_usd,
    });
    // An answer that cannot be drawn was billed all the same: its error carries the usage.
    let unusable = |msg: &str| ApiError::bad_request(msg).with_details(json!({ "usage": &spent }));
    match stop {
        StopReason::MaxTokens => {
            return Err(unusable(&format!(
                "answer cut at max tokens after {} output tokens (reasoning included): raise Max \
                 tokens or lower Reasoning in the shortcut",
                usage.output_tokens
            )))
        }
        StopReason::Refusal => return Err(unusable("the model declined")),
        _ => {}
    }

    // f. Parse and validate.
    let ctx = ParseCtx { last_bar_t: last.t, tools };
    let items = parse_items(&sc.output_kind, &text, &ctx).map_err(|e| unusable(&e))?;

    Ok(Json(json!({
        "kind": sc.output_kind,
        "items": items,
        "model": model,
        "usage": spent,
        "elapsed_ms": started.elapsed().as_millis() as u64,
        "last_bar_t": last.t,
        "step_ms": step_ms,
    })))
}

/// One run in the log: how it ended, what it cost, and the model's raw answer. A run the
/// user cancels is dropped mid-call; the guard still writes that line.
struct RunLog {
    shortcut: String,
    model: String,
    started: std::time::Instant,
    done: bool,
}

impl RunLog {
    fn new(shortcut: &str, model: &str, started: std::time::Instant) -> Self {
        Self { shortcut: shortcut.to_string(), model: model.to_string(), started, done: false }
    }

    fn ms(&self) -> u128 {
        self.started.elapsed().as_millis()
    }

    fn fail(&mut self, msg: &str) -> ApiError {
        self.done = true;
        tracing::warn!(shortcut = %self.shortcut, model = %self.model, elapsed_ms = self.ms(), "chart ai run failed: {msg}");
        ApiError::bad_request(msg)
    }

    fn answered(&mut self, stop: StopReason, input: i32, output: i32, cost: Option<f64>, raw: &str) {
        self.done = true;
        tracing::info!(
            shortcut = %self.shortcut,
            model = %self.model,
            elapsed_ms = self.ms(),
            stop = ?stop,
            input_tokens = input,
            output_tokens = output,
            cost_usd = ?cost,
            "chart ai run answered: {raw}"
        );
    }
}

impl Drop for RunLog {
    fn drop(&mut self) {
        if !self.done {
            tracing::info!(shortcut = %self.shortcut, model = %self.model, elapsed_ms = self.ms(), "chart ai run cancelled");
        }
    }
}

/// Stream one provider turn: its visible text, its usage and why it stopped. The caller
/// decides what a stop means, after logging what came back.
async fn collect(
    provider: &dyn crate::agent::provider::Provider,
    req: ChatRequest,
) -> Result<(String, Usage, StopReason), String> {
    let mut stream = provider.stream(req).await.map_err(|e| format!("{e:#}"))?;
    let mut text = String::new();
    while let Some(ev) = stream.next().await {
        match ev {
            ProviderEvent::TextDelta(t) => text.push_str(&t),
            ProviderEvent::ThinkingDelta(_)
            | ProviderEvent::ThinkingSignature(_)
            | ProviderEvent::ToolUse { .. } => {}
            ProviderEvent::Error(msg) => return Err(msg),
            ProviderEvent::Done { stop, usage } => return Ok((text, usage, stop)),
        }
    }
    Ok((text, Usage::default(), StopReason::Other))
}

/// Params key holding the shortcut's reasoning effort, chosen by the user. Never sent as is:
/// [`apply_reasoning`] turns it into the provider's own knob.
use crate::agent::provider::DEFAULT_MAX_TOKENS;
const REASONING_KEY: &str = "reasoning_level";
const REASONING_LEVELS: &[&str] = &["none", "low", "medium", "high"];

/// Translate the user's reasoning level into the wire key of the provider; absent, the model's
/// own default applies and nothing is added. Anthropic: `thinking` with a token budget (the
/// reply budget raised above it when needed). OpenRouter: `reasoning.effort` (`enabled:false`
/// for none). Other OpenAI-compatible servers: `reasoning_effort`.
fn apply_reasoning(mut params: Value, kind: &str, base_url: &str) -> Value {
    let Some(map) = params.as_object_mut() else { return params };
    let Some(level) = map.remove(REASONING_KEY).and_then(|v| v.as_str().map(String::from)) else {
        return params;
    };
    if !REASONING_LEVELS.contains(&level.as_str()) {
        return params;
    }
    if kind == "anthropic" {
        let budget: u64 = match level.as_str() {
            "low" => 2048,
            "medium" => 8192,
            "high" => 16384,
            _ => {
                map.insert("thinking".into(), json!({ "type": "disabled" }));
                return params;
            }
        };
        map.insert("thinking".into(), json!({ "type": "enabled", "budget_tokens": budget }));
        let reply = map.get("max_tokens").and_then(Value::as_u64).unwrap_or(DEFAULT_MAX_TOKENS as u64);
        if reply <= budget {
            map.insert("max_tokens".into(), json!(budget + 4096));
        }
    } else if base_url.contains("openrouter.ai") {
        let r = if level == "none" { json!({ "enabled": false }) } else { json!({ "effort": level }) };
        map.insert("reasoning".into(), r);
    } else {
        map.insert("reasoning_effort".into(), json!(level));
    }
    params
}

/// The default agent's params with the shortcut's merged on top; a null removes the key.
fn merge_params(base: &Value, over: &Value) -> Value {
    let mut out: Map<String, Value> = base.as_object().cloned().unwrap_or_default();
    for (k, v) in over.as_object().into_iter().flatten() {
        if v.is_null() {
            out.remove(k);
        } else {
            out.insert(k.clone(), v.clone());
        }
    }
    Value::Object(out)
}

/// The tools a `drawings` answer may use: `style.tools` when it names any, every tool otherwise.
fn drawing_tools(style: &Value) -> Vec<String> {
    let picked: Vec<String> = style
        .get("tools")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|s| TOOLS.contains(s))
        .map(str::to_string)
        .collect();
    if picked.is_empty() {
        TOOLS.iter().map(|s| s.to_string()).collect()
    } else {
        picked
    }
}

/// The bar spacing: the median gap between consecutive bars, else the timeframe's length.
/// The chart's bars as prompt bars: finite rows only, sorted, deduplicated on t, the newest
/// `want` kept.
pub(crate) fn chart_bars(rows: &[[f64; 6]], want: usize) -> Vec<PromptBar> {
    let mut bars: Vec<PromptBar> = rows
        .iter()
        .filter(|r| r.iter().all(|v| v.is_finite()) && r[0] >= 0.0)
        .map(|r| PromptBar { t: r[0].round() as i64, open: r[1], high: r[2], low: r[3], close: r[4], volume: r[5] })
        .collect();
    bars.sort_by_key(|b| b.t);
    bars.dedup_by_key(|b| b.t);
    if bars.len() > want {
        bars.drain(0..bars.len() - want);
    }
    bars
}

fn step_ms(bars: &[PromptBar], timeframe: &str) -> i64 {
    let mut gaps: Vec<i64> = bars.windows(2).map(|w| w[1].t - w[0].t).filter(|d| *d > 0).collect();
    if !gaps.is_empty() {
        gaps.sort_unstable();
        return gaps[gaps.len() / 2];
    }
    crate::timeframe::Timeframe::parse(timeframe)
        .ok()
        .and_then(|tf| tf.secs())
        .map(|s| s * 1000)
        .unwrap_or(0)
}

fn iso(ms: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp_nanos(ms as i128 * 1_000_000)
        .ok()
        .and_then(|t| t.format(&Rfc3339).ok())
        .unwrap_or_else(|| ms.to_string())
}

/// Anchors a drawing tool needs: `a`, then `b`, then `c`.
fn anchors_for(tool: &str) -> usize {
    match tool {
        "trend" | "rect" | "fib" => 2,
        "channel" | "fibext" => 3,
        _ => 1,
    }
}

/// The answer format for one kind: a literal example plus its rules.
fn schema_text(kind: &str, tools: &[String], last_bar_t: i64, step_ms: i64) -> String {
    let next = last_bar_t + step_ms.max(1);
    match kind {
        "levels" => format!(
            "Answer schema:\n{{\"items\":[{{\"price\":123.45,\"label\":\"support\"}}]}}\n\
             Rules: price is a number in the instrument's price units; label is a short string \
             (at most {MAX_LABEL_CHARS} characters); at most {MAX_ITEMS} items."
        ),
        "points" => format!(
            "Answer schema:\n{{\"items\":[{{\"t\":{last_bar_t},\"price\":123.45,\"label\":\"swing high\"}}]}}\n\
             Rules: t is a time in epoch milliseconds: the t of the bar the point belongs to, or \
             a future bar's t for a projection; \
             price is a number; label is a short string (at most {MAX_LABEL_CHARS} characters); \
             at most {MAX_ITEMS} items."
        ),
        "ohlc" => format!(
            "Answer schema:\n{{\"items\":[{{\"t\":{next},\"o\":100.0,\"h\":101.5,\"l\":99.2,\"c\":100.8}}]}}\n\
             Rules: candles in ascending time; every t is in epoch milliseconds and strictly after \
             the last bar t ({last_bar_t}), one step ({step_ms} ms) apart; o, h, l, c are numbers \
             with l <= min(o, c) and h >= max(o, c); at most {MAX_CANDLES} items."
        ),
        _ => {
            let one: Vec<&str> = tools.iter().map(String::as_str).filter(|t| anchors_for(t) == 1).collect();
            let two: Vec<&str> = tools.iter().map(String::as_str).filter(|t| anchors_for(t) == 2).collect();
            let three: Vec<&str> = tools.iter().map(String::as_str).filter(|t| anchors_for(t) == 3).collect();
            let mut anchors = Vec::new();
            if !one.is_empty() {
                anchors.push(format!("{}: a", one.join(", ")));
            }
            if !two.is_empty() {
                anchors.push(format!("{}: a, b", two.join(", ")));
            }
            if !three.is_empty() {
                anchors.push(format!("{}: a, b, c", three.join(", ")));
            }
            let text_rule = if tools.iter().any(|t| t == "text") {
                format!(" The text tool requires \"text\" (at most {MAX_LABEL_CHARS} characters).")
            } else {
                String::new()
            };
            format!(
                "Answer schema:\n{{\"items\":[{{\"tool\":\"trend\",\"a\":{{\"t\":{last_bar_t},\"price\":100.0}},\
                 \"b\":{{\"t\":{next},\"price\":101.0}}}},{{\"tool\":\"text\",\"a\":{{\"t\":{last_bar_t},\
                 \"price\":102.0}},\"text\":\"note\"}}]}}\n\
                 Rules: tool is one of: {}. Anchors per tool: {}. Each anchor is {{\"t\": epoch \
                 milliseconds, \"price\": number}}. \"text\" is an optional short label.{text_rule} \
                 At most {MAX_ITEMS} items.",
                tools.join(", "),
                anchors.join("; "),
            )
        }
    }
}

/// The prompt for one run: (system, system_tail, user). The stable instructions and schema
/// go in `system`; the instrument and the skill in `system_tail`.
pub(crate) fn build_messages(p: &PromptInput<'_>) -> (String, String, String) {
    let first_t = p.bars.first().map(|b| b.t).unwrap_or(0);
    let last_t = p.bars.last().map(|b| b.t).unwrap_or(0);
    let system = format!(
        "You analyse market data for a chart. Answer with ONE JSON object only: no prose, no \
         markdown fence, nothing before or after it. Times are epoch milliseconds, prices are \
         JSON numbers, never strings.\n\nBars are numbered by i, relative to the last bar: \
         i = 0 is the last bar, i = -1 the one before it. A future bar i = +k has \
         t = {last_t} + k * {step} (i = +1: t = {next}). Answer with t, never with i.\n\n{}",
        schema_text(p.kind, p.tools, last_t, p.step_ms),
        step = p.step_ms.max(1),
        next = last_t + p.step_ms.max(1),
    );
    let mut tail = format!(
        "\n\nInstrument: {} {} {} {}, bars from {} to {}, step {}ms",
        p.provider,
        p.asset_type,
        p.ticker,
        p.timeframe,
        iso(first_t),
        iso(last_t),
        p.step_ms
    );
    if let Some(skill) = p.skill.map(str::trim).filter(|s| !s.is_empty()) {
        tail.push_str("\n\n# Skill\n");
        tail.push_str(skill);
    }

    let mut user = String::with_capacity(p.prompt.len() + p.bars.len() * 64);
    user.push_str(p.prompt.trim());
    user.push_str("\n\nBars (i,t_ms,open,high,low,close,volume), oldest first:\n");
    let n = p.bars.len() as i64;
    for (k, b) in p.bars.iter().enumerate() {
        let i = k as i64 - (n - 1);
        user.push_str(&format!("{i},{},{},{},{},{},{}\n", b.t, b.open, b.high, b.low, b.close, b.volume));
    }
    for ind in p.indicators {
        let name: String = ind.name.split_whitespace().collect::<Vec<_>>().join(" ");
        let name = truncate_chars(&name, MAX_LABEL_CHARS);
        let lines: Vec<String> = ind
            .points
            .iter()
            .filter_map(|(t, v)| {
                let v = (*v)?;
                if !t.is_finite() || !v.is_finite() {
                    return None;
                }
                let t = t.round() as i64;
                (first_t..=last_t).contains(&t).then(|| format!("{t},{v}"))
            })
            .collect();
        if lines.is_empty() {
            continue;
        }
        user.push_str(&format!("\nIndicator {name} (t_ms,value):\n"));
        for l in lines {
            user.push_str(&l);
            user.push('\n');
        }
    }
    (system, tail, user)
}

fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Lift the JSON out of a model answer: fences stripped, else the outermost object or array.
fn extract_json(text: &str) -> Option<Value> {
    let mut s = text.trim();
    if let Some(rest) = s.strip_prefix("```") {
        s = rest.split_once('\n').map(|(_, body)| body).unwrap_or("");
        if let Some(end) = s.rfind("```") {
            s = &s[..end];
        }
        s = s.trim();
    }
    if let Ok(v) = serde_json::from_str::<Value>(s) {
        return Some(v);
    }
    for (open, close) in [('{', '}'), ('[', ']')] {
        if let (Some(a), Some(b)) = (s.find(open), s.rfind(close)) {
            if a < b {
                if let Ok(v) = serde_json::from_str::<Value>(&s[a..=b]) {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn num(item: &Value, key: &str, at: &str) -> Result<f64, String> {
    item.get(key)
        .and_then(Value::as_f64)
        .filter(|f| f.is_finite())
        .ok_or_else(|| format!("{at}: \"{key}\" must be a finite number"))
}

fn time_ms(item: &Value, key: &str, at: &str) -> Result<i64, String> {
    let t = num(item, key, at)?;
    if t < 0.0 {
        return Err(format!("{at}: \"{key}\" must be epoch milliseconds"));
    }
    Ok(t.round() as i64)
}

/// An optional label or text: trimmed and capped, absent or null reads as empty.
fn label(item: &Value, key: &str, at: &str) -> Result<String, String> {
    match item.get(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) => Ok(truncate_chars(s.trim(), MAX_LABEL_CHARS)),
        Some(_) => Err(format!("{at}: \"{key}\" must be a string")),
    }
}

/// Parse and validate a model answer for one kind. The error is the user-facing message.
pub(crate) fn parse_items(kind: &str, text: &str, ctx: &ParseCtx) -> Result<Vec<Value>, String> {
    let schema_err = |what: String| format!("answer does not match the {kind} schema: {what}");
    let Some(v) = extract_json(text) else {
        let snippet = truncate_chars(text.trim(), 200);
        return Err(format!("the model did not return valid JSON: {snippet}"));
    };
    let raw = match v {
        Value::Array(a) => a,
        Value::Object(mut o) => match o.remove("items") {
            Some(Value::Array(a)) => a,
            _ => return Err(schema_err("expected {\"items\": [...]}".into())),
        },
        _ => return Err(schema_err("expected {\"items\": [...]}".into())),
    };
    let cap = if kind == "ohlc" { MAX_CANDLES } else { MAX_ITEMS };
    let mut out = Vec::with_capacity(raw.len().min(cap));
    let mut prev_t = ctx.last_bar_t;
    for (i, item) in raw.iter().take(cap).enumerate() {
        let at = format!("item {i}");
        if !item.is_object() {
            return Err(schema_err(format!("{at} is not an object")));
        }
        let one = match kind {
            "levels" => json!({
                "price": num(item, "price", &at).map_err(schema_err)?,
                "label": label(item, "label", &at).map_err(schema_err)?,
            }),
            "points" => json!({
                "t": time_ms(item, "t", &at).map_err(schema_err)?,
                "price": num(item, "price", &at).map_err(schema_err)?,
                "label": label(item, "label", &at).map_err(schema_err)?,
            }),
            "ohlc" => {
                let t = time_ms(item, "t", &at).map_err(schema_err)?;
                let [o, h, l, c] = ["o", "h", "l", "c"].map(|k| num(item, k, &at));
                let (o, h, l, c) = (o.map_err(schema_err)?, h.map_err(schema_err)?, l.map_err(schema_err)?, c.map_err(schema_err)?);
                if t <= ctx.last_bar_t {
                    return Err(schema_err(format!("{at}: t {t} is not after the last bar ({})", ctx.last_bar_t)));
                }
                if t <= prev_t {
                    return Err(schema_err(format!("{at}: t {t} is not in ascending order")));
                }
                if l > o.min(c) || h < o.max(c) || l > h {
                    return Err(schema_err(format!("{at}: needs l <= min(o, c) and h >= max(o, c)")));
                }
                prev_t = t;
                json!({ "t": t, "o": o, "h": h, "l": l, "c": c })
            }
            "drawings" => {
                let tool = item.get("tool").and_then(Value::as_str).unwrap_or_default();
                if !ctx.tools.iter().any(|t| t == tool) {
                    return Err(schema_err(format!(
                        "{at}: tool \"{tool}\" is not one of {}",
                        ctx.tools.join(", ")
                    )));
                }
                let mut d = Map::new();
                d.insert("tool".into(), json!(tool));
                for key in ["a", "b", "c"].into_iter().take(anchors_for(tool)) {
                    let Some(anchor) = item.get(key).filter(|a| a.is_object()) else {
                        return Err(schema_err(format!("{at}: tool {tool} needs anchor \"{key}\"")));
                    };
                    let where_ = format!("{at}.{key}");
                    d.insert(
                        key.into(),
                        json!({
                            "t": time_ms(anchor, "t", &where_).map_err(schema_err)?,
                            "price": num(anchor, "price", &where_).map_err(schema_err)?,
                        }),
                    );
                }
                let text = label(item, "text", &at).map_err(schema_err)?;
                if tool == "text" && text.is_empty() {
                    return Err(schema_err(format!("{at}: the text tool needs \"text\"")));
                }
                if !text.is_empty() {
                    d.insert("text".into(), json!(text));
                }
                Value::Object(d)
            }
            _ => return Err(format!("unknown output kind {kind}")),
        };
        out.push(one);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> ParseCtx {
        ParseCtx { last_bar_t: 1_000_000, tools: TOOLS.iter().map(|s| s.to_string()).collect() }
    }


    #[test]
    fn chart_bars_are_cleaned_sorted_and_capped() {
        let rows = [
            [3.0, 1.0, 2.0, 0.5, 1.5, 1.0],
            [1.0, 1.0, 2.0, 0.5, 1.5, 1.0],
            [2.0, 1.0, 2.0, 0.5, 1.5, 1.0],
            [2.0, 9.0, 9.0, 9.0, 9.0, 9.0],
            [4.0, f64::NAN, 2.0, 0.5, 1.5, 1.0],
        ];
        let b = chart_bars(&rows, 10);
        assert_eq!(b.iter().map(|b| b.t).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(chart_bars(&rows, 2).iter().map(|b| b.t).collect::<Vec<_>>(), vec![2, 3]);
    }

    #[test]
    fn fenced_and_bare_answers_parse() {
        let fenced = "```json\n{\"items\":[{\"price\":10.5,\"label\":\" R1 \"}]}\n```";
        let items = parse_items("levels", fenced, &ctx()).unwrap();
        assert_eq!(items, vec![json!({"price": 10.5, "label": "R1"})]);

        let bare = "[{\"price\": 3}]";
        assert_eq!(parse_items("levels", bare, &ctx()).unwrap(), vec![json!({"price": 3.0, "label": ""})]);

        let prose = "Here you go: {\"items\":[{\"t\":5,\"price\":1}]} hope it helps";
        assert_eq!(parse_items("points", prose, &ctx()).unwrap().len(), 1);
    }

    #[test]
    fn invalid_json_is_named() {
        let e = parse_items("levels", "no idea", &ctx()).unwrap_err();
        assert!(e.starts_with("the model did not return valid JSON: no idea"), "{e}");
    }

    #[test]
    fn a_price_must_be_a_number() {
        let e = parse_items("levels", "{\"items\":[{\"price\":\"12\"}]}", &ctx()).unwrap_err();
        assert!(e.contains("levels schema") && e.contains("price"), "{e}");
        let e = parse_items("points", "{\"items\":[{\"t\":1,\"price\":null}]}", &ctx()).unwrap_err();
        assert!(e.contains("price"), "{e}");
    }

    #[test]
    fn candles_must_follow_the_last_bar_and_be_consistent() {
        let before = "{\"items\":[{\"t\":1000000,\"o\":1,\"h\":2,\"l\":0.5,\"c\":1.5}]}";
        let e = parse_items("ohlc", before, &ctx()).unwrap_err();
        assert!(e.contains("not after the last bar"), "{e}");

        let unordered = "{\"items\":[{\"t\":1000002,\"o\":1,\"h\":2,\"l\":0.5,\"c\":1.5},\
                         {\"t\":1000001,\"o\":1,\"h\":2,\"l\":0.5,\"c\":1.5}]}";
        assert!(parse_items("ohlc", unordered, &ctx()).unwrap_err().contains("ascending"));

        let bad_hl = "{\"items\":[{\"t\":1000001,\"o\":1,\"h\":1.2,\"l\":1.1,\"c\":1.5}]}";
        assert!(parse_items("ohlc", bad_hl, &ctx()).is_err());

        let ok = "{\"items\":[{\"t\":1000001,\"o\":1,\"h\":2,\"l\":0.5,\"c\":1.5}]}";
        assert_eq!(
            parse_items("ohlc", ok, &ctx()).unwrap(),
            vec![json!({"t": 1000001, "o": 1.0, "h": 2.0, "l": 0.5, "c": 1.5})]
        );
    }

    #[test]
    fn drawings_check_tool_and_anchors() {
        let limited = ParseCtx { last_bar_t: 0, tools: vec!["trend".into()] };
        let e = parse_items("drawings", "{\"items\":[{\"tool\":\"fib\",\"a\":{\"t\":1,\"price\":1},\"b\":{\"t\":2,\"price\":2}}]}", &limited)
            .unwrap_err();
        assert!(e.contains("tool \"fib\" is not one of trend"), "{e}");

        let e = parse_items("drawings", "{\"items\":[{\"tool\":\"channel\",\"a\":{\"t\":1,\"price\":1},\"b\":{\"t\":2,\"price\":2}}]}", &ctx())
            .unwrap_err();
        assert!(e.contains("needs anchor \"c\""), "{e}");

        let ok = "{\"items\":[{\"tool\":\"hline\",\"a\":{\"t\":1,\"price\":5},\"b\":{\"t\":9,\"price\":9}},\
                  {\"tool\":\"text\",\"a\":{\"t\":2,\"price\":3},\"text\":\" hi \"}]}";
        let items = parse_items("drawings", ok, &ctx()).unwrap();
        assert_eq!(items[0], json!({"tool": "hline", "a": {"t": 1, "price": 5.0}}));
        assert_eq!(items[1], json!({"tool": "text", "a": {"t": 2, "price": 3.0}, "text": "hi"}));

        let e = parse_items("drawings", "{\"items\":[{\"tool\":\"text\",\"a\":{\"t\":2,\"price\":3}}]}", &ctx()).unwrap_err();
        assert!(e.contains("needs \"text\""), "{e}");
    }

    #[test]
    fn items_and_labels_are_capped() {
        let many: Vec<Value> = (0..80).map(|i| json!({"price": i, "label": "x".repeat(200)})).collect();
        let items = parse_items("levels", &json!({"items": many}).to_string(), &ctx()).unwrap();
        assert_eq!(items.len(), MAX_ITEMS);
        assert_eq!(items[0]["label"].as_str().unwrap().chars().count(), MAX_LABEL_CHARS);

        let candles: Vec<Value> =
            (1..=600).map(|i| json!({"t": 1_000_000 + i, "o": 1, "h": 1, "l": 1, "c": 1})).collect();
        let items = parse_items("ohlc", &json!({"items": candles}).to_string(), &ctx()).unwrap();
        assert_eq!(items.len(), MAX_CANDLES);
    }

    #[test]
    fn messages_carry_schema_instrument_bars_and_indicators() {
        let bars = [
            PromptBar { t: 86_400_000, open: 1.0, high: 2.0, low: 0.5, close: 1.5, volume: 10.0 },
            PromptBar { t: 172_800_000, open: 1.5, high: 2.5, low: 1.0, close: 2.0, volume: 0.0 },
        ];
        let tools = vec!["trend".to_string(), "channel".to_string()];
        let indicators = vec![IndicatorIn {
            name: "SMA\n20".into(),
            points: vec![(86_400_000.0, None), (172_800_000.0, Some(1.75)), (999_999_999_999.0, Some(3.0))],
        }];
        let (system, tail, user) = build_messages(&PromptInput {
            kind: "drawings",
            prompt: "Draw the trend",
            tools: &tools,
            provider: "binance",
            asset_type: "crypto",
            ticker: "BTCUSDT",
            timeframe: "1d",
            bars: &bars,
            step_ms: 86_400_000,
            skill: Some("Be careful."),
            indicators: &indicators,
        });
        assert!(system.contains("ONE JSON object"));
        assert!(system.contains("tool is one of: trend, channel"));
        assert!(system.contains("trend: a, b; channel: a, b, c"));
        assert!(!system.contains("fibext"));
        assert!(tail.contains("Instrument: binance crypto BTCUSDT 1d, bars from 1970-01-02T00:00:00Z to 1970-01-03T00:00:00Z, step 86400000ms"));
        assert!(tail.contains("# Skill\nBe careful."));
        assert!(user.starts_with("Draw the trend\n\nBars (i,t_ms,open,high,low,close,volume), oldest first:\n-1,86400000,1,2,0.5,1.5,10\n0,172800000,1.5,2.5,1,2,0\n"));
        assert!(user.contains("Indicator SMA 20 (t_ms,value):\n172800000,1.75\n"));
        assert!(!user.contains("999999999999"));
    }

    #[test]
    fn style_types_are_checked() {
        assert!(validate_style(&json!({"color": "#fff", "width": 2, "size": 1.5, "tool": "hray", "tools": ["fib", "text"]})).is_ok());
        assert!(validate_style(&json!({"color": 3})).is_err());
        assert!(validate_style(&json!({"width": "2"})).is_err());
        assert!(validate_style(&json!({"tool": "trend"})).is_err());
        assert!(validate_style(&json!({"tools": ["laser"]})).is_err());
        assert!(validate_style(&json!({"extra": {"anything": true}})).is_ok());
    }

    #[test]
    fn reasoning_maps_to_each_provider() {
        let p = |l: &str| json!({ "reasoning_level": l, "max_tokens": 1000 });
        let a = apply_reasoning(p("high"), "anthropic", "https://api.anthropic.com");
        assert_eq!(a["thinking"], json!({ "type": "enabled", "budget_tokens": 16384 }));
        assert_eq!(a["max_tokens"], json!(16384 + 4096));
        assert!(a.get("reasoning_level").is_none());
        let a = apply_reasoning(p("none"), "anthropic", "");
        assert_eq!(a["thinking"], json!({ "type": "disabled" }));
        let o = apply_reasoning(p("low"), "openai_compat", "https://openrouter.ai/api/v1");
        assert_eq!(o["reasoning"], json!({ "effort": "low" }));
        let o = apply_reasoning(p("none"), "openai_compat", "https://openrouter.ai/api/v1");
        assert_eq!(o["reasoning"], json!({ "enabled": false }));
        let c = apply_reasoning(p("medium"), "openai_compat", "https://api.openai.com/v1");
        assert_eq!(c["reasoning_effort"], json!("medium"));
        let d = apply_reasoning(json!({ "max_tokens": 1000 }), "openai_compat", "https://openrouter.ai");
        assert_eq!(d, json!({ "max_tokens": 1000 }));
    }

    #[test]
    fn params_merge_and_step() {
        let m = merge_params(&json!({"max_tokens": 1000, "temperature": 0.2}), &json!({"max_tokens": 4000, "temperature": null}));
        assert_eq!(m, json!({"max_tokens": 4000}));
        let bars: Vec<PromptBar> = [0, 60_000, 120_000, 600_000]
            .iter()
            .map(|&t| PromptBar { t, open: 1.0, high: 1.0, low: 1.0, close: 1.0, volume: 0.0 })
            .collect();
        assert_eq!(step_ms(&bars, "1m"), 60_000);
        assert_eq!(step_ms(&bars[..1], "1h"), 3_600_000);
    }
}
