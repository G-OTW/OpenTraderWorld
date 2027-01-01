//! MCP endpoint allowlist — the only REST routes reachable through the gateway tools.
//!
//! Security model: explicit allowlist, not passthrough. Anything absent here is
//! unreachable via MCP regardless of token permissions. Deliberately excluded:
//! account/session/settings/network admin (the versioning switches excepted, without
//! their purge), secret management (feed + provider API
//! keys, notification channels), data wipe, module install/detach, logs, binary
//! file upload/download, SSE streams, the FinanceDatabase bulk import, the
//! community-docs external submission relay, the in-app agent (it holds provider
//! keys and would reach this gateway back), inbound-webhook management (it mints
//! secrets), and the two bulk importers (journal, portfolios). Also out, each for a
//! reason stated where it belongs: the mailbox account and OAuth admin, deleting a mail
//! sender (its messages cascade with it), the chart's layout and settings blobs
//! (client-owned, no schema to publish) and the link-preview fetcher (it fetches a URL
//! of the caller's choosing). The Lab is in for research and out for code execution,
//! driving its in-app agent, fetching a URL and binary files: see its section.
//!
//! The Automator is here whole except `/nodes/test` (one block under any workflow's
//! envelope) and the binary blob download. A workflow executes under its own `mcp_tokens`
//! envelope, can read vault secrets and can reach the local network, and a caller that
//! could both write a graph and set it running would inherit those, whatever its own token
//! says. So `automator_api` refuses an automated caller the run, adoption, rollback or
//! active schedule of a graph holding any of the three: that one its owner arms by hand.
//!
//! Binary responses stay out for a mechanical reason: the gateway stringifies a
//! response body with `from_utf8_lossy`, so a PDF arrives as mojibake. That is why
//! a run report is reachable as `report.md` and not as `report.pdf`.
//!
//! `module` is the permission key tokens are scoped by (aligned with the frontend
//! module ids). GET needs `"r"`; other methods need `"rw"`.
//!
//! Some responses carry text nobody here wrote: feed articles, incoming mail. Those
//! paths are listed in [`UNTRUSTED_PATHS`] and the gateway fences their body before the
//! model sees it.
//!
//! One key is not a module: `search` reads titles across every module at once, so
//! granting it is granting title-level read everywhere, whatever the other keys say.
//! It is separate precisely so that decision is taken on purpose.
//!
//! Request-body contract: every POST/PUT/PATCH entry carries a JSON Schema generated
//! (via schemars) from the exact struct its Axum handler deserializes, so what the
//! catalog advertises is what serde accepts — the schema cannot drift from the code.
//! The constructors enforce this at compile time: `post`/`put`/`patch` require a
//! schema, and a write endpoint that genuinely takes no body must say so with
//! `post_empty`. A GET never takes a body; a DELETE only does through
//! `delete_body`, for the handful of handlers that identify their target by payload
//! rather than by path.

use std::sync::LazyLock;

use serde_json::Value;

/// Generator for an endpoint's request-body JSON Schema.
pub type BodySchema = fn() -> Value;

#[derive(Clone)]
pub struct Endpoint {
    pub module: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    pub desc: &'static str,
    /// JSON Schema of the request body; `None` = the endpoint takes no body.
    pub body: Option<BodySchema>,
    /// JSON Schema of the query string: the `Query<T>` structs the handler extracts, merged.
    /// `None` = the handler reads no query param, so any param sent is ignored. A test scans
    /// the handler signatures to keep this honest: serde drops an unknown param without a
    /// word, so a wrong name here is a filter the agent believes it applied.
    pub query: Option<BodySchema>,
    /// A POST that computes rather than mutates: it answers a question and changes nothing
    /// the user would miss. These skip the write-confirmation step — asking someone to
    /// approve a Sharpe ratio trains them to click through the prompt that matters. Remote
    /// clients reach them through the `otw_compute` tool, the in-app agent reads this flag
    /// directly; both consult the same list.
    ///
    /// `/backtest/run` and `/backtest/sweep` count as compute even though they append to the
    /// run history: that history is the agent's own audit trail, prunable in one click, and
    /// confirming every simulation would make the quant persona unusable.
    pub compute: bool,
    /// A request body that works, printed by `otw_catalog {"endpoint"}` before the field table:
    /// one runnable payload teaches the shape faster than a schema. Set through
    /// [`Endpoint::with_example`], which also sets [`Endpoint::check`] and the body schema from
    /// the same type, so the three cannot disagree.
    pub example: Option<fn() -> Value>,
    /// Deserializes a value into the handler's body type. The gateway runs it before dispatch
    /// (a body serde refuses never reaches the handler), and a test runs every example through it.
    pub check: Option<BodyCheck>,
    /// Schema findings block the call too (by default only a body [`Endpoint::check`] refuses
    /// does). Flipped per route through [`Endpoint::strict`] once its `schema_drift` count
    /// has stayed at 0 for a release.
    pub strict: bool,
    /// A ready `chart` call on this series endpoint (the tool's JSON arguments), shown to the
    /// in-app agent in the `chart` tool description and next to the endpoint in `otw_catalog`,
    /// so it copies the column paths instead of probing the response first. A test runs every
    /// hint through the chart tool's own argument check.
    pub chart: Option<&'static str>,
}

/// Deserializes a request body into the handler's type; `Err` is serde's message.
pub type BodyCheck = fn(&Value) -> Result<(), String>;

fn check_as<T: serde::de::DeserializeOwned>(v: &Value) -> Result<(), String> {
    serde_json::from_value::<T>(v.clone()).map(|_| ()).map_err(|e| e.to_string())
}

/// JSON Schema for a handler's request-body struct; `$schema`/`title` noise is stripped.
///
/// Named subschemas stay under `definitions` and are referenced by `$ref` rather than
/// inlined: the engine `Settings` embeds the same operand/signal types dozens of times and
/// appears on four endpoints of one module, so inlining turns a module listing into hundreds
/// of kilobytes. A module listing prints none of it; `otw_catalog {"endpoint"}` serves
/// one schema with its own definitions.
pub fn schema<T: schemars::JsonSchema>() -> Value {
    let settings = schemars::generate::SchemaSettings::draft07();
    let root = settings.into_generator().into_root_schema_for::<T>();
    let mut v = serde_json::to_value(root).expect("schema serializes");
    if let Some(o) = v.as_object_mut() {
        o.remove("$schema");
        o.remove("title");
    }
    v
}

const fn get(module: &'static str, path: &'static str, desc: &'static str) -> Endpoint {
    Endpoint { module, method: "GET", path, desc, body: None, query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

const fn delete(module: &'static str, path: &'static str, desc: &'static str) -> Endpoint {
    Endpoint { module, method: "DELETE", path, desc, body: None, query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

/// A DELETE whose target is named by the request body, not by the path.
const fn delete_body(
    module: &'static str,
    path: &'static str,
    desc: &'static str,
    body: BodySchema,
) -> Endpoint {
    Endpoint { module, method: "DELETE", path, desc, body: Some(body), query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

const fn post(
    module: &'static str,
    path: &'static str,
    desc: &'static str,
    body: BodySchema,
) -> Endpoint {
    Endpoint { module, method: "POST", path, desc, body: Some(body), query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

/// A POST that answers a question instead of storing something — see [`Endpoint::compute`].
const fn compute_post(
    module: &'static str,
    path: &'static str,
    desc: &'static str,
    body: BodySchema,
) -> Endpoint {
    Endpoint { module, method: "POST", path, desc, body: Some(body), query: None, compute: true, example: None, check: None, strict: false, chart: None }
}

/// A POST that deliberately takes no request body (action is fully named by the path).
const fn post_empty(module: &'static str, path: &'static str, desc: &'static str) -> Endpoint {
    Endpoint { module, method: "POST", path, desc, body: None, query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

/// A no-body POST that computes — see [`Endpoint::compute`].
const fn compute_post_empty(
    module: &'static str,
    path: &'static str,
    desc: &'static str,
) -> Endpoint {
    Endpoint { module, method: "POST", path, desc, body: None, query: None, compute: true, example: None, check: None, strict: false, chart: None }
}

const fn put(
    module: &'static str,
    path: &'static str,
    desc: &'static str,
    body: BodySchema,
) -> Endpoint {
    Endpoint { module, method: "PUT", path, desc, body: Some(body), query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

const fn patch(
    module: &'static str,
    path: &'static str,
    desc: &'static str,
    body: BodySchema,
) -> Endpoint {
    Endpoint { module, method: "PATCH", path, desc, body: Some(body), query: None, compute: false, example: None, check: None, strict: false, chart: None }
}

impl Endpoint {
    /// Declare the query params the handler reads (see [`Endpoint::query`]).
    const fn with_query(self, query: BodySchema) -> Self {
        Endpoint { query: Some(query), ..self }
    }

    /// Attach a ready `chart` call (see [`Endpoint::chart`]).
    const fn with_chart(self, args: &'static str) -> Self {
        Endpoint { chart: Some(args), ..self }
    }

    /// Attach a working body. The body schema and [`Endpoint::check`] are both taken from `T`,
    /// the type the handler deserializes, so the example, the check and the published schema
    /// describe one contract.
    const fn with_example<T: schemars::JsonSchema + serde::de::DeserializeOwned>(self, example: fn() -> Value) -> Self {
        Endpoint { body: Some(schema::<T>), example: Some(example), check: Some(check_as::<T>), ..self }
    }

    /// Run `T`, the type the handler deserializes, on the body before dispatch (see
    /// [`Endpoint::check`]). The body schema is taken from the same `T`, so the check and the
    /// published contract cannot disagree; a test reads each handler's `Json<T>` to keep the
    /// type honest.
    const fn checked<T: schemars::JsonSchema + serde::de::DeserializeOwned>(self) -> Self {
        Endpoint { body: Some(schema::<T>), check: Some(check_as::<T>), ..self }
    }

    /// Run `T` on the body before dispatch without replacing the published schema: for a
    /// body schema assembled by hand around the type the handler deserializes. No route needs
    /// it since the robot session body left the gateway; kept for the next hand-built schema.
    #[allow(dead_code)]
    const fn check_only<T: serde::de::DeserializeOwned>(self) -> Self {
        Endpoint { check: Some(check_as::<T>), ..self }
    }

    /// Make schema findings blocking for this route (see [`Endpoint::strict`]).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) const fn strict(self) -> Self {
        Endpoint { strict: true, ..self }
    }
}

/// Query schema of a handler that stacks several `Query<T>` extractors: each one reads
/// the same query string, so the accepted params are the union of their fields.
fn queries<A: schemars::JsonSchema, B: schemars::JsonSchema>() -> Value {
    merge_objects(schema::<A>(), schema::<B>())
}

fn queries3<A: schemars::JsonSchema, B: schemars::JsonSchema, C: schemars::JsonSchema>() -> Value {
    merge_objects(queries::<A, B>(), schema::<C>())
}

fn merge_objects(mut a: Value, b: Value) -> Value {
    for key in ["properties", "definitions"] {
        if let Some(Value::Object(extra)) = b.get(key).cloned() {
            let host = a
                .as_object_mut()
                .expect("object schema")
                .entry(key)
                .or_insert_with(|| Value::Object(serde_json::Map::new()));
            if let Some(host) = host.as_object_mut() {
                host.extend(extra);
            }
        }
    }
    if let Some(Value::Array(req)) = b.get("required").cloned() {
        let host = a
            .as_object_mut()
            .expect("object schema")
            .entry("required")
            .or_insert_with(|| Value::Array(Vec::new()));
        if let Some(host) = host.as_array_mut() {
            host.extend(req);
        }
    }
    a
}

/// Human labels for the permission UI, in display order.
pub const MODULES: &[(&str, &str)] = &[
    ("journal", "Trading Journal"),
    ("portfolios", "Portfolio Tracker"),
    ("watchlists", "Watchlists"),
    ("backtest", "Backtest"),
    ("robots", "Trading Bots"),
    ("quant", "Quant Tools"),
    ("histdata", "Historical Data"),
    ("histviz", "Charts: workspaces, chart lists, alerts"),
    ("scanner", "Scanner: items, hives, signals, alerts, hits"),
    ("options", "Options: chain, strategies, volatility"),
    ("connectors", "Data connectors"),
    ("findb", "Product Search"),
    ("mportfolios", "Managers' Portfolios"),
    ("fundamentals", "Fundamentals"),
    ("wealth", "MyWealth"),
    ("subscriptions", "Subscriptions"),
    ("taxcalc", "Tax Calculator"),
    ("editor", "Editor"),
    ("todos", "ToDo List"),
    ("goals", "Goals"),
    ("remindme", "RemindMe"),
    ("calendar", "Calendar"),
    ("time", "Time Tracker"),
    ("routines", "Trader Routines"),
    ("mindset", "Mindset"),
    ("news", "News Feeds"),
    ("resources", "Resources"),
    ("prompt-store", "Prompt Store"),
    ("community-docs", "Community Docs"),
    ("mailbox", "Mailbox"),
    ("automator", "Automator"),
    ("lab", "Lab: studies, runs, tables, links, pieces, graph, report"),
    ("dashboard", "Dashboard"),
    ("search", "Global search"),
];

/// A description assembled from the code it documents, leaked once (the catalog is built once).
fn generated(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// `POST /api/backtest/run`: the unit lists come from the optimizer's own unit tags.
fn run_desc() -> &'static str {
    generated(format!("{RUN_HEAD}{}{RUN_TAIL}", crate::backtest_manifest_api::units_paragraph()))
}

const RUN_HEAD: &str = "Run a backtest (strategy config + one or more datasets). Pass view=\"summary\": the default \"full\" also returns every trade and the whole equity curve, which overflows the response budget on a long dataset. Summary returns stats, per-asset breakdown, alignment and run_id. Every run is recorded in the history automatically; name it via POST /api/backtest/runs with that run_id to keep it permanently. GET /api/backtest/runs/{id} returns the exact settings a run used. `dry_run: true` validates, counts bars and warmup_bars, returns settings_effective and warnings, runs nothing, costs no simulation budget.\n\nUNITS inside `settings`: the two families do NOT share a scale, and the `_pct` suffix does not tell them apart. This endpoint's example is a runnable settings object; GET /api/backtest/manifest lists every indicator, enum, unit and limit.\n";

const RUN_TAIL: &str = "\nA realistic crypto slippage is 0.0005 (=0.05%); 0.05 here means 5% per fill and will wipe the account. fees.amount and execution.maker_fee may be negative for a rebate.\nPRICES: instrument.tick_size is a price increment (0 = none); every fill and level is rounded onto it against the trader. sizing.fraction 0.5 = half Kelly; equity_tiers value follows its `metric`.\n\nEXITS: `exit_on_reverse` means \"close as soon as the entry group stops holding\". With a crossover entry (crosses_above / crosses_below / cross) the group holds only on the bar of the cross, so the position is closed on the next bar and EVERY trade lasts one bar. Pair a crossover entry with an explicit `exit` group instead, and check `avg_bars_held` and `exit_reasons` in the result before believing any figure. The response carries a `warnings` array for exactly this kind of configuration: read it.\n\nDCA MODE: `kind`:\"dca\" is a savings plan, not a strategy, and it reads a `dca` object instead of `long`/`short`: `weights` (one row per ticker, any scale, normalised), `contribution` ({amount, period bar|day|week|month|quarter|year, every, invest}), `buys` and `sells`. `sizing`, `pyramiding`, `leverage`, `risk` and `oos_split_pct` are NOT read in this mode (a non-zero split is refused). A buy rule's `amount_kind` is fixed|pct_cash|pct_equity|pct_invested, a sell rule's is pct_position|all|units|amount, and an unknown value is refused rather than defaulted. `starting_capital` is bought at each asset's first bar; contributions and conditional tranches are new money on top, so `contributed` (not `starting_capital`) is the denominator of `return_pct`. The `position` operand (portfolio state) exists only here; its fields and the `metric` operand are in GET /api/backtest/manifest. Read the `dca` block of the result, not the trade statistics: a plan that only sells at a profit has a 100% win rate by construction. Judge it on `twr_pct` (deposit-proof) and `irr_pct`, against `lump_sum_return_pct`.\n\nGRID MODE: `kind`:\"grid\" reads a `grid` object instead of the signal groups: a ladder of `levels` lines between `lower` and `upper` (or centred on an `anchor` moving average with `width_kind`/`width_value`), `direction` long|short|neutral, sized by `qty_per_level` or a `total_budget` split across the cells, with optional `stop_below`/`stop_above`. A neutral grid is long in the cells below its centre line and short above it, so it needs an odd number of levels.\n\nREFUSED, not simulated: settings with no meaning (no capital, a size or leverage of zero or below, a contract worth nothing, a grid that cannot be traded) and a dataset holding a malformed candle (the error names the bar). An unknown indicator, field, metric or enum value is refused with the valid list and a suggestion. Fix the input; there is no lenient mode.\n\nDATA: `data_gaps` lists holes in the candles (trades across one are excluded, see `excluded_trades`); POST /api/backtest/data-gaps/fill downloads them. `data_fetch` (non-null) counts bars settled by the worst case for want of lower-timeframe candles, with the cost of fetching them through POST /api/backtest/run/intrabar.\n\nWINDOWING: `from`/`to` restrict the simulated span (\"YYYY-MM-DD\" or RFC3339; a plain end date covers that whole day). This is how you do walk-forward and regime slices: run the same settings over consecutive windows and compare. The window is recorded with the run, so a later report or Monte-Carlo replays the same span. Note `limit` keeps the MOST RECENT bars of the window, so leave it alone unless you mean to truncate.";

/// `GET /api/connectors`: the module list is the one connectors are granted to.
fn connectors_desc() -> &'static str {
    generated(format!(
        "Configured connectors (named provider accounts) with the modules they are granted to, which credentials are set (names only, never values) and their request-quota usage. Query: module={} to see only what that module may use.",
        crate::connectors_api::DATA_MODULES.join("|")
    ))
}

/// `GET /api/search`: the scopes are the store's own list.
fn search_desc() -> &'static str {
    generated(format!(
        "Title-level search across the modules that store text. Query: q (REQUIRED), scopes (comma-separated: {}; empty = all; an unknown scope is a 400). Returns titles and ids, never bodies: read the hit through its own module endpoint. NOTE for whoever grants this: it does not check the token's other module keys, so it reads titles everywhere.",
        otw_store::search::known_scopes().collect::<Vec<_>>().join(", ")
    ))
}

/// Placeholder ids in the examples: a caller replaces them with its own.
const EXAMPLE_DATASET: &str = "00000000-0000-0000-0000-000000000001";
const EXAMPLE_ITEM: &str = "00000000-0000-0000-0000-000000000002";

fn example_run() -> Value {
    serde_json::json!({
        "dataset_id": EXAMPLE_DATASET,
        "settings": crate::backtest::specs::example_settings(),
        "view": "summary"
    })
}

fn example_sweep() -> Value {
    serde_json::json!({
        "dataset_id": EXAMPLE_DATASET,
        "settings": crate::backtest::specs::example_settings(),
        "grid": {
            "long.stop_loss_pct": [0.05, 0.07, 0.1],
            "long.entry.conditions.0.left.fast|long.entry.conditions.0.right.fast|long.exit.conditions.0.left.fast|long.exit.conditions.0.right.fast": [8, 12, 16]
        }
    })
}

fn example_optimize() -> Value {
    serde_json::json!({
        "dataset_ids": [EXAMPLE_DATASET],
        "settings": crate::backtest::specs::example_settings(),
        "axes": [{"path": "long.stop_loss_pct", "values": [0.05, 0.07, 0.1]}],
        "metric": "sharpe"
    })
}

fn example_strategy() -> Value {
    serde_json::json!({
        "name": "AAPL MACD 12/26/9",
        "description": "MACD crosses its signal line; 7% stop.",
        "tags": ["macd"],
        "settings": crate::backtest::specs::example_settings()
    })
}

fn example_resolve() -> Value {
    serde_json::json!({"ticker": "AAPL", "asset_type": "equity", "timeframe": "1d", "from": "2016-09-01", "to": "2026-09-01"})
}

fn example_download() -> Value {
    serde_json::json!({
        "provider": "yahoo", "asset_type": "equity", "ticker": "AAPL", "timeframe": "1d",
        "from": "2016-09-01T00:00:00Z", "to": "2026-09-01T00:00:00Z"
    })
}

fn example_scanner_hive() -> Value {
    serde_json::json!({"name": "US large caps", "color": "chart-2"})
}

fn example_scanner_signal() -> Value {
    serde_json::json!({"name": "Bullish pin bar", "builder": "pattern", "config": {"kind": "pin_bar", "direction": "up"}, "color": "chart-3"})
}

fn example_scanner_signal_test() -> Value {
    serde_json::json!({"item_id": EXAMPLE_ITEM, "builder": "event", "config": {"kind": "move_from_open", "pct": 1.5, "direction": "up", "timezone": "America/New_York"}})
}

/// The allowlist. Built on first use: a few descriptions are generated from the code they
/// describe (the unit lists, the data modules, the search scopes), and those are leaked once.
pub static CATALOG: LazyLock<Vec<Endpoint>> = LazyLock::new(|| vec![
    // ── journal ──────────────────────────────────────────────────────────────
    get("journal", "/api/journal/trades", "List trades, filtered by the query params listed with it (since/until are RFC3339 on the trade's effective date). `total` counts the filtered set; page with limit/offset. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(queries::<crate::journal_api::TradeQuery, crate::journal_api::PageQuery>),
    post("journal", "/api/journal/trades", "Create a trade (template fields + typed cols: symbol, side, qty, prices, fees…).", schema::<otw_store::journal::TradeInput>).checked::<otw_store::journal::TradeInput>(),
    get("journal", "/api/journal/trades/{id}", "Get one trade with legs/brackets and computed PnL."),
    patch("journal", "/api/journal/trades/{id}", "Update a trade (full payload, same shape as create).", schema::<otw_store::journal::TradeInput>).checked::<otw_store::journal::TradeInput>(),
    delete("journal", "/api/journal/trades/{id}", "Delete a trade."),
    get("journal", "/api/journal/trade-suggestions", "Autocomplete values seen in past trades (symbols…)."),
    get("journal", "/api/journal/breakdown", "Stats/PnL breakdown over the trades matching the same filters as /trades. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(schema::<crate::journal_api::TradeQuery>),
    get("journal", "/api/journal/calendar", "Daily realized-PnL buckets for the month-grid heatmap. Same filters as breakdown. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(queries::<crate::journal_api::TradeQuery, crate::journal_api::CalendarQuery>).with_chart(r#"{"type":"bar","title":"Daily net PnL","path":"/api/journal/calendar?since=2026-01-01T00:00:00Z","x":"days.date","y":["days.net_pnl"],"names":["net PnL"]}"#),
    get("journal", "/api/journal/analytics", "R-multiples, streaks, Sharpe/Sortino, hold-time / hour / weekday / size distributions, per-strategy-symbol-tag tables and the cost of tagged mistakes. Same filters as breakdown, plus tz_offset. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(queries::<crate::journal_api::TradeQuery, crate::journal_api::CalendarQuery>),
    get("journal", "/api/journal/exposure", "Open-position risk right now: every open position with its size and what it risks if the planned stop is hit, concentration by instrument/asset class/side/strategy, and the correlation between the open instruments. Read-only, same filters as breakdown. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(schema::<crate::journal_api::TradeQuery>),
    get("journal", "/api/journal/exits/catalog", "Exit-signal lab catalog: every rule (sl_*, tp_*, x_*) with its role and the range each parameter may take, plus the 30 default presets."),
    compute_post("journal", "/api/journal/exits/simulate", "Replay closed journal trades under exit rules (stop, target, indicator exit) and compare each to the real exits: net, delta, win rate, avg R, profit factor, max drawdown, trades improved/worsened. Entry, size and fees stay the trader's own; only the exit moves. Reads only, needs the trades' candles in store. Body: trade_ids, optional signals [{id, rule, params}] (omitted = presets), mode overlay|replace, extend_bars, objective net|drawdown|win_rate|avg_r|profit_factor, combo, view=\"summary\" (use it: full adds per-trade rows). Parameters out of range are refused, never clamped. With few trades a best result is mostly noise: report the trade count with any figure.", schema::<crate::journal_exits::SimulateBody>).checked::<crate::journal_exits::SimulateBody>(),
    get("journal", "/api/journal/exits/ready", "The closed trades the exit lab can replay (their candles are in store), filtered by the query params listed with it, the same filters as /trades. Reads no bar.").with_query(schema::<crate::journal_api::TradeQuery>),
    get("journal", "/api/journal/exits/bars/{id}", "The candles of one closed trade as the exit lab charts them: the warm-up, the position and `extend` bars past the exit, as far as the store holds them. Query: extend (default 0).").with_query(schema::<crate::journal_api::BarsQuery>),
    // What-if lab: read-only compute over the trader's own closed trades, like the exit lab.
    get("journal", "/api/journal/lab/catalog", "What-if lab catalog: scenario kinds (exits, size, filter, reverse, fees), size factor bounds, contract families (micro/full-size roots and their ratio, no fees) and the sample floor below which no statement is made."),
    compute_post("journal", "/api/journal/lab/simulate", "Run one what-if scenario over closed journal trades and compare it to what happened: size (factor 0.5 to 50, optional daily loss cap, optional cut_at_cap closing the trade that crosses it at the cap), filter (a backtest signal group read on the last candle closed at the entry, and/or an entry hour/weekday window), reverse (sides flipped, fees unchanged), fees (one of the user's fee schedules, optionally on the other contract of a family) or exits (the exit lab). Body: scenario {kind, ...}, optional trade_ids (omitted = the query filters). Trades it cannot read are listed in `unmeasured` with the reason, never guessed. Reads only. Report `before.n` with any figure. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.", schema::<crate::journal_lab_api::LabBody>).checked::<crate::journal_lab_api::LabBody>().with_query(queries::<crate::journal_api::TradeQuery, crate::journal_api::CalendarQuery>),
    get("journal", "/api/journal/strategies/{id}/report", "One strategy's report card: expectancy, R distribution, results by entry hour, weekday, regime and instrument, and four standard what-if scenarios run on its trades (stop at the winners' median MAE, target at the 75th percentile MFE, worst hour dropped, size x1.5 under loss_cap). Reads only.").with_query(schema::<crate::journal_lab_api::ReportQuery>),
    // Insights: read-only compute, deliberately exposed. One route for the three sources.
    compute_post("journal", "/api/insights", "Predefined researchers over closed trades, each statement with its evidence: best and worst entry hour and weekday, winners cut short or losers held, stops against the winners' adverse move, ticker/class/sector concentration (sector only from a stored EDGAR SIC code), the user's own fee schedules on the same or the other contract of a micro/full-size family, size after losing runs (runs and paper only), long against short. Body: source {journal: {filters}} | {backtest: {run_id}} | {paper: {session_id}}, optional researchers [...], tz_offset (journal). Returns keys and raw numbers (`insights`, plus the journal's own `behavior` and `exposure` statements unchanged), `evidence` {n, delta_pnl, delta_dd, delta_risk} and `apply` (a lab scenario, or a strategy filter on a run). Nothing fires under `min_sample` trades. Reads only. NOTE for whoever grants this: scoped to journal, a backtest or paper source also reads that module's runs.", schema::<crate::insights_api::InsightsBody>).checked::<crate::insights_api::InsightsBody>(),
    get("journal", "/api/journal/compare", "One period against the previous one plus a 12-period strip. Query: period (day|week|month|quarter|year|custom), anchor, tz_offset, same filters as breakdown. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(queries3::<crate::journal_api::TradeQuery, crate::journal_api::CalendarQuery, crate::journal_api::CompareQuery>),
    get("journal", "/api/journal/tags", "List discipline tags (kind: mistake | rule | setup) with their trade counts."),
    post("journal", "/api/journal/tags", "Create a discipline tag.", schema::<otw_store::journal_analytics::TagInput>).checked::<otw_store::journal_analytics::TagInput>(),
    patch("journal", "/api/journal/tags/{id}", "Update a discipline tag.", schema::<otw_store::journal_analytics::TagPatch>).checked::<otw_store::journal_analytics::TagPatch>(),
    delete("journal", "/api/journal/tags/{id}", "Delete a discipline tag."),
    get("journal", "/api/journal/categories", "List trade categories (accounts/books)."),
    post("journal", "/api/journal/categories", "Create a category.", schema::<crate::journal_api::CategoryBody>).checked::<crate::journal_api::CategoryBody>(),
    patch("journal", "/api/journal/categories/{id}", "Update a category.", schema::<otw_store::journal::CategoryPatch>).checked::<otw_store::journal::CategoryPatch>(),
    delete("journal", "/api/journal/categories/{id}", "Delete a category."),
    get("journal", "/api/journal/categories/{id}/capital", "List capital events (deposits/withdrawals) for a category."),
    post("journal", "/api/journal/categories/{id}/capital", "Add a capital event.", schema::<crate::journal_api::CapitalBody>).checked::<crate::journal_api::CapitalBody>(),
    delete("journal", "/api/journal/capital/{id}", "Delete a capital event."),
    get("journal", "/api/journal/strategies", "List strategies."),
    post("journal", "/api/journal/strategies", "Create a strategy.", schema::<crate::journal_api::StrategyBody>).checked::<crate::journal_api::StrategyBody>(),
    patch("journal", "/api/journal/strategies/{id}", "Update a strategy.", schema::<otw_store::journal::StrategyPatch>).checked::<otw_store::journal::StrategyPatch>(),
    delete("journal", "/api/journal/strategies/{id}", "Delete a strategy."),
    get("journal", "/api/journal/templates", "List trade-form templates."),
    post("journal", "/api/journal/templates", "Create a template.", schema::<crate::journal_api::TemplateBody>).checked::<crate::journal_api::TemplateBody>(),
    patch("journal", "/api/journal/templates/{id}", "Update a template.", schema::<otw_store::journal::TemplatePatch>).checked::<otw_store::journal::TemplatePatch>(),
    delete("journal", "/api/journal/templates/{id}", "Delete a template."),
    get("journal", "/api/journal/fee-schedules", "List fee schedules."),
    post("journal", "/api/journal/fee-schedules", "Create a fee schedule.", schema::<otw_store::journal::FeeScheduleInput>).checked::<otw_store::journal::FeeScheduleInput>(),
    patch("journal", "/api/journal/fee-schedules/{id}", "Update a fee schedule.", schema::<otw_store::journal::FeeSchedulePatch>).checked::<otw_store::journal::FeeSchedulePatch>(),
    delete("journal", "/api/journal/fee-schedules/{id}", "Delete a fee schedule."),
    get("journal", "/api/journal/settings", "Journal settings (display currency…)."),
    patch("journal", "/api/journal/settings", "Update journal settings.", schema::<crate::journal_api::SettingsBody>).checked::<crate::journal_api::SettingsBody>(),
    get("journal", "/api/journal/export/trades.csv", "Every trade of the filtered set as CSV text (same filters as /trades). Large: prefer /breakdown or /report unless the raw rows are the point. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(schema::<crate::journal_api::TradeQuery>),
    get("journal", "/api/journal/fx/pending", "FX pairs (date + currency) awaiting a rate, with what can still resolve each."),
    get("journal", "/api/journal/fx/quotes", "Currencies that can hold a rate (USD-based): what the journal is booked in, plus the majors."),
    get("journal", "/api/journal/fx/rates/{date}", "FX rates on a date (YYYY-MM-DD).").with_query(schema::<crate::fx_api::RatesQuery>),
    post("journal", "/api/journal/fx/rates/{date}", "Resolve pending currencies on a date with manual rates.", schema::<crate::fx_api::ResolveBody>).checked::<crate::fx_api::ResolveBody>(),
    // The other two rungs of the resolution chain. Both are single-pair writes, so they
    // are in for the same reason the manual rate is: an agent that can see a breakdown is
    // short a currency should be able to close the gap it just reported.
    post_empty("journal", "/api/journal/fx/pending/{date}/{quote}/histdata", "Resolve one pending pair from a histdata series already in store (USD<ccy>, <ccy>USD, or a stablecoin pair, which assumes the peg held). Stores the derived rate; 404 when no stored market prices that currency, which means only a manual rate will do."),
    post_empty("journal", "/api/journal/fx/pending/{date}/{quote}/download", "Queue the download of a series that could price this currency, as an ordinary histdata job (follow it on /api/histdata/jobs); spends the connector's quota. Refused, naming the currency, when no granted connector serves a market for it."),
    get("journal", "/api/journal/fx/sources", "Every currency pointed at a market, with that market (connector or provider, asset_type, ticker, invert)."),
    get("journal", "/api/journal/fx/sources/{quote}", "What one currency can be pointed at: its current mapping, the connectors granted to the journal that could fetch a pair, and the daily series already in store whose ticker names the currency."),
    put("journal", "/api/journal/fx/sources/{quote}", "Point a currency at one market: every date of that currency is then read from it and downloaded from it. Body: connector_id (or provider, for a series already in store that no connector covers), asset_type fx|crypto, ticker exactly as the venue writes it, invert (true when the ticker quotes USD per the currency, as USDTUSD does). Last write wins.", schema::<crate::fx_api::SourceBody>).checked::<crate::fx_api::SourceBody>(),
    delete("journal", "/api/journal/fx/sources/{quote}", "Forget a currency's market and fall back to the conventional tickers. Rates already stored stay."),
    // Market-data enrichment: the journal borrows the chart's connectors to measure its own
    // trades. `sync` queues real downloads and `compute` writes the measurements onto the
    // trades, so neither is `compute` in this catalog's sense.
    get("journal", "/api/journal/market/settings", "Where the journal draws candles from: the connector per asset class, the timeframe, the sync mode and the per-symbol overrides, plus the vocabularies: `asset_classes` maps each journal asset class (the word trade filters take: stock, forex...) to the histdata asset type that keys `connectors` (equity, fx...), and the sync modes and timeframes."),
    patch("journal", "/api/journal/market/settings", "Update the market block. `connectors` is {histdata asset_type (equity, etf, crypto, fx, future): connector_id} and `symbols` is {\"<journal asset_class>:<ticker>\": \"provider symbol\"}; using the other vocabulary in either is a 400 that names the right word (a futures root becomes the contract the source uses, e.g. \"future:MNQ\": \"MNQU6\"). A connector that cannot serve the asked timeframe is refused, not stored and ignored.", schema::<otw_store::journal_market::MarketPatch>).checked::<otw_store::journal_market::MarketPatch>(),
    get("journal", "/api/journal/market/coverage", "What the filtered trades need in candles, what the catalog already holds, and what a download would still have to fetch. Reads only. Same filters as /trades. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(schema::<crate::journal_api::TradeQuery>),
    post_empty("journal", "/api/journal/market/sync", "Queue the missing candle windows as ordinary histdata downloads (follow them on /api/histdata/jobs); spends the connector's quota. Refused when the sync mode is off. Filters are query params, same as /trades. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(schema::<crate::journal_api::TradeQuery>),
    post_empty("journal", "/api/journal/market/compute", "Measure the filtered trades against the bars already in store (MAE/MFE, stop distance in noise, share of the move kept) and store the result on each trade. A trade that cannot be measured is reported by reason instead of written as zeros. Query: full=true re-measures everything instead of what changed, plus the /trades filters. asset_class is stock|option|crypto|etf|future|forex|other (equity and fx accepted) and side is long|short, case-insensitive; anything else is a 400.").with_query(queries::<crate::journal_api::TradeQuery, crate::journal_api::ComputeQuery>),
    get("journal", "/api/journal/report", "Weekly or monthly performance report over the filtered trades. Query: period (week|month), anchor (YYYY-MM-DD), format (ask for md: the pdf is binary and arrives as mojibake through this gateway), plus the /trades filters category_id, strategy_id, asset_class, side, ticker, signal_name (not tag_id, since or until: the period sets the window).").with_query(schema::<crate::journal_api::ReportQuery>),
    // Routines on the PnL calendar. The link names a Trader Routines row, so this is a
    // deliberate crossing: a journal-scoped token reads which routines exist through it.
    get("journal", "/api/journal/routines/links", "Which Trader Routines this book runs, and over what period. Query: category_id.").with_query(schema::<crate::journal_api::RoutineQuery>),
    post("journal", "/api/journal/routines/links", "Attach one or several routines to a book's calendar over the same period.", schema::<crate::journal_api::AttachBody>).checked::<crate::journal_api::AttachBody>(),
    patch("journal", "/api/journal/routines/links/{id}", "Move a link's period. An explicit null end_date makes the routine unlimited.", schema::<crate::journal_api::LinkPatchBody>).checked::<crate::journal_api::LinkPatchBody>(),
    delete("journal", "/api/journal/routines/links/{id}", "Take a routine off this calendar. The routine itself stays in its module."),
    get("journal", "/api/journal/routines/status", "Per-day routine completion, for the calendar's dots. Query: category_id (REQUIRED), from and to (REQUIRED, YYYY-MM-DD, at most 400 days apart).").with_query(schema::<crate::journal_api::RoutineQuery>),
    // ── portfolios ───────────────────────────────────────────────────────────
    get("portfolios", "/api/portfolios", "List portfolios with valuation summary."),
    post("portfolios", "/api/portfolios", "Create a portfolio.", schema::<crate::portfolios_api::CreateBody>).checked::<crate::portfolios_api::CreateBody>(),
    get("portfolios", "/api/portfolios/search", "Search priceable assets. Query: q (REQUIRED), kind (REQUIRED, crypto|stock — \"stock\" also returns ETFs).").with_query(schema::<crate::portfolios_api::SearchQuery>),
    get("portfolios", "/api/portfolios/{id}", "Portfolio detail: positions, valuation, history. Can be large — use pick (e.g. [\"portfolio.value\",\"positions.symbol\"]) or head to cap the position list."),
    patch("portfolios", "/api/portfolios/{id}", "Update portfolio settings.", schema::<crate::portfolios_api::UpdateBody>).checked::<crate::portfolios_api::UpdateBody>(),
    delete("portfolios", "/api/portfolios/{id}", "Delete a portfolio."),
    post_empty("portfolios", "/api/portfolios/{id}/refresh", "Re-price the portfolio now."),
    post_empty("portfolios", "/api/portfolios/{id}/reconcile", "Reconcile positions against a broker statement."),
    post("portfolios", "/api/portfolios/{id}/assets", "Add an asset/position. provider (coingecko|yahoo), provider_id, symbol and asset_class exactly as GET /api/portfolios/search returned them; an id the provider does not price is a 400 (CoinGecko ids are names like bitcoin, not BTC).", schema::<crate::portfolios_api::AddAssetBody>).checked::<crate::portfolios_api::AddAssetBody>(),
    get("portfolios", "/api/portfolios/assets/{asset_id}", "Asset detail with operations."),
    patch("portfolios", "/api/portfolios/assets/{asset_id}", "Update an asset.", schema::<crate::portfolios_api::PatchAssetBody>).checked::<crate::portfolios_api::PatchAssetBody>(),
    delete("portfolios", "/api/portfolios/assets/{asset_id}", "Remove an asset."),
    post("portfolios", "/api/portfolios/assets/{asset_id}/operations", "Record a buy/sell/dividend operation.", schema::<crate::portfolios_api::AddOpBody>).checked::<crate::portfolios_api::AddOpBody>(),
    post("portfolios", "/api/portfolios/{id}/operations", "Book a row against the portfolio itself: a deposit, a withdrawal, a fee, a tax, or income (dividend/interest/coupon) naming the asset that paid it. This is what gives a book a cash balance. A buy or a sell belongs to /assets/{asset_id}/operations instead.", schema::<crate::portfolios_api::AddOpBody>).checked::<crate::portfolios_api::AddOpBody>(),
    delete("portfolios", "/api/portfolios/operations/{op_id}", "Delete an operation."),
    // Analytics, and the daily history the measures are computed on. `sync` queues provider
    // downloads like /api/histdata/downloads already does, and `rebuild` rewrites the stored
    // curve: both are ordinary writes here, so both are confirmed before they run.
    get("portfolios", "/api/portfolios/blocks", "The analytics blocks this build serves, and the named windows."),
    get("portfolios", "/api/portfolios/factors", "Stress factors and the instruments that proxy them."),
    get("portfolios", "/api/portfolios/{id}/analytics", "Portfolio analytics. Query: blocks (comma-separated: book, costs, performance, risk, benchmark, drift, stress), window (1m|3m|6m|ytd|1y|3y|5y|inception), from, to. A block that cannot answer returns status \"unavailable\" with its reasons. Both are case-insensitive (max = inception); an unknown block or window is a 400 listing the valid ones.").with_query(schema::<crate::portfolios_analytics_api::AnalyticsQuery>),
    get("portfolios", "/api/portfolios/{id}/targets", "Target allocation of a portfolio."),
    put("portfolios", "/api/portfolios/{id}/targets", "Replace a portfolio's target allocation (must add up to 100%).", schema::<crate::portfolios_analytics_api::TargetsBody>).checked::<crate::portfolios_analytics_api::TargetsBody>(),
    get("portfolios", "/api/portfolios/{id}/history/coverage", "What the daily curve can be built from: the days already stored, the instruments whose candles are missing, and the day the book went stale. Reads only."),
    post_empty("portfolios", "/api/portfolios/{id}/history/sync", "Download the candles the daily curve is missing, as ordinary histdata jobs (spends the connector's quota)."),
    post("portfolios", "/api/portfolios/{id}/history/rebuild", "Rebuild the daily value curve from the ledger and the stored candles, so a book kept for years gets its whole history. Body: from (YYYY-MM-DD); absent uses the portfolio's own staleness watermark.", schema::<crate::portfolios_analytics_api::RebuildBody>).checked::<crate::portfolios_analytics_api::RebuildBody>(),
    get("portfolios", "/api/portfolios/scenarios", "Stress scenarios, shipped and user-made."),
    post("portfolios", "/api/portfolios/scenarios", "Create a stress scenario. kind=factor: legs = [{factor, shock_pct}] (a rates leg is quoted shock_bps + duration instead); factor ids come from GET /api/portfolios/factors. kind=historical: legs = {from, to}.", schema::<crate::portfolios_analytics_api::ScenarioBody>).checked::<crate::portfolios_analytics_api::ScenarioBody>(),
    put("portfolios", "/api/portfolios/scenarios/{id}", "Update a scenario, shipped ones included (full payload, same shape as create).", schema::<crate::portfolios_analytics_api::ScenarioBody>).checked::<crate::portfolios_analytics_api::ScenarioBody>(),
    delete("portfolios", "/api/portfolios/scenarios/{id}", "Delete a user-made scenario. A shipped one is refused: it would come back on the next migration."),
    post("portfolios", "/api/portfolios/{id}/stress", "Run a stress scenario against a portfolio. Writes nothing. Reports coverage: the impact only describes the share of the book it could measure.", schema::<crate::portfolios_analytics_api::StressBody>).checked::<crate::portfolios_analytics_api::StressBody>(),
    get("portfolios", "/api/portfolios/overview", "Every portfolio summed in one currency: value, cost, P/L, cash, symbols held in several books, currency exposure, largest lines. Query: currency (default the first portfolio's).").with_query(schema::<crate::portfolios_api::OverviewQuery>),
    get("portfolios", "/api/portfolios/reviews/due", "Assets whose thesis review date is due, soonest first. Query: days ahead (default 7).").with_query(schema::<crate::portfolios_api::ReviewsQuery>),
    get("portfolios", "/api/portfolios/{id}/income/calendar", "Dividend calendar from the user's per-asset dividend data: forecast annual income per holding, yield on cost, next ex and pay dates, and income booked over 12 months. Holdings without data are listed under no_estimate."),
    get("portfolios", "/api/portfolios/{id}/assets/{asset_id}/lots", "Open tax lots of one asset under the Tax Calculator profile's cost method (FIFO when no profile), with holding days and short or long term."),
    get("portfolios", "/api/portfolios/{id}/plans", "Planned trades of a portfolio: side, price level, quantity, and when the level was reached."),
    post("portfolios", "/api/portfolios/{id}/plans", "Plan a buy or a sell at a price: asset_id (an asset of this portfolio), side buy|sell, price (in the asset's own currency), qty (optional), note, notify (default true). The quote is checked every hour and the plan is marked reached once.", schema::<crate::portfolios_api::PlanBody>).checked::<crate::portfolios_api::PlanBody>(),
    delete("portfolios", "/api/portfolios/{id}/plans/{plan_id}", "Delete a planned trade."),
    post("portfolios", "/api/portfolios/{id}/assets/{asset_id}/transfer", "Move units of an asset to another portfolio with their lots and cost, realizing nothing: to_portfolio_id, qty, op_date (YYYY-MM-DD, default today), note. The destination asset is the same instrument, created when missing.", schema::<crate::portfolios_api::TransferBody>).checked::<crate::portfolios_api::TransferBody>(),
    get("portfolios", "/api/portfolios/{id}/analytics/harvest", "Loss-harvesting candidates: lots under water, worst first, with the regime's wash window and a flag on lots bought inside it."),
    get("portfolios", "/api/portfolios/{id}/analytics/compare", "Two portfolios' time-weighted curves rebased to 100 on their first common day. Query: other (REQUIRED, portfolio id), window.").with_query(schema::<crate::portfolios_analytics_api::CompareQuery>),
    get("portfolios", "/api/portfolios/{id}/goal", "The portfolio's goal: target value, date, monthly contribution."),
    put("portfolios", "/api/portfolios/{id}/goal", "Set the portfolio's goal: target_value and monthly_contribution in the portfolio currency, target_date (YYYY-MM-DD, in the future).", schema::<crate::portfolios_analytics_api::GoalBody>).checked::<crate::portfolios_analytics_api::GoalBody>(),
    delete("portfolios", "/api/portfolios/{id}/goal", "Remove the portfolio's goal."),
    get("portfolios", "/api/portfolios/{id}/analytics/projection", "Goal progress, the monthly contribution needed at the measured return, and a 1000-path Monte Carlo cone (p10, p50, p90 per month). Unavailable when the curve is too short to annualize."),
    // ── backtest ─────────────────────────────────────────────────────────────
    // Read/run + strategy & custom-indicator authoring (creator surface).
    compute_post("backtest", "/api/backtest/run", run_desc(), schema::<crate::backtest_api::RunBody>).with_example::<crate::backtest_api::RunBody>(example_run),
    get("backtest", "/api/backtest/manifest", "Everything needed to compose run settings, as JSON: operands with their params and defaults, the closed vocabularies, units, engine limits and one runnable example."),
    compute_post("backtest", "/api/backtest/sweep", "Run a parameter grid server-side and get EVERY trial back. Body: the same dataset/settings/from/to as /run, plus `grid` = {\"<dot.path.into.settings>\": [values…]}, e.g. {\"long.stop_loss_pct\": [0.01,0.02,0.03], \"sizing.percent\": [10,25]} is 6 trials. A key may also be `\"a|b|c\"` (several paths written from one value, how a MACD cross keeps its 4 operands in sync), or a value `{\"paths\":[...],\"values\":[...]}`. Every combination is checked for dead paths before any data loads, and `warnings` carries a note when an axis changed nothing. Max 4 axes, 64 trials. Units follow /api/backtest/run exactly; a grid value is written into settings verbatim, so a fraction stays a fraction.\n\nUse this instead of looping /run yourself. It is one tool round instead of N, and it makes the trial count part of the result rather than something you have to remember to mention.\n\nThe response is the trial table (params + stats + oos per trial, plus run_id when record=true), the spread of trial Sharpes, and `deflated_sharpe`: the Sharpe the BEST of N worthless strategies would be expected to reach, given how much these trials varied. When `selection_explains_it` is true the winner is inside the noise of having tried N times: report that as no evidence of an edge. Never present the best trial as expected performance; report the spread with it. `pbo` is the probability of backtest overfitting (CSCV over 16 blocks of the shared timeline): the share of in-sample/out-of-sample splits where the in-sample best trial ranked in the bottom half out of sample. Above 0.5, picking the best trial is worse than picking at random.", schema::<crate::backtest_api::SweepBody>).with_example::<crate::backtest_api::SweepBody>(example_sweep),
    compute_post("backtest", "/api/backtest/align", "Multi-asset alignment preview (no simulation): merged-clock length, overlap window, warm-up bars, per-asset inactive bars. Takes the same from/to window as /run: pass it, or the preview describes a different span than the run it is warning you about.", schema::<crate::backtest_api::AlignBody>).checked::<crate::backtest_api::AlignBody>(),
    get("backtest", "/api/backtest/execution-data", "What the execution options can use on these datasets, before a run: whether the provider serves bid/ask (`quotes_supported`, `quote_kind`) and how many stored bars carry it, whether it streams live, and which lower timeframes of the same instrument are stored (`lower`) or could be read (`lower_possible`) for `settings.execution.intrabar`.").with_query(schema::<crate::backtest_api::ExecutionDataQuery>),
    post("backtest", "/api/backtest/data-gaps/fill", "Queue a download for each hole a run reported in `data_gaps` (copy dataset_id, from, to). A hole already filling or confirmed empty by the provider is not asked again. Spends the connector's quota; the downloads are ordinary histdata jobs (follow them on /api/histdata/jobs). Returns each hole with its new status.", schema::<crate::backtest_api::FillGapsBody>).checked::<crate::backtest_api::FillGapsBody>(),
    post("backtest", "/api/backtest/run/intrabar", "The same run as /api/backtest/run, in the background, downloading the lower-timeframe candles it needs and does not hold (`data_fetch` in a /run result says how many and what it would cost). Spends the connector's quota and can take minutes: tell the user the cost first. Pass view=\"summary\". Returns job_id; poll /api/backtest/run/intrabar/{id}.", schema::<crate::backtest_api::RunBody>).checked::<crate::backtest_api::RunBody>(),
    get("backtest", "/api/backtest/run/intrabar/{id}", "Progress of a download run: fetched, failed, requests, cancelled, last_error, then done with `result` (the run, as /run returns it) or `error`. Jobs live in memory only."),
    post_empty("backtest", "/api/backtest/run/intrabar/{id}/cancel", "Stop a download run. Candles already downloaded are kept."),
    get("backtest", "/api/backtest/runs", "Run history, newest first (every run lands here automatically). Query: filter=saved for the named/pinned runs only.").with_query(schema::<crate::backtest_api::RunsQuery>),
    post("backtest", "/api/backtest/runs", "Name a run so it is kept permanently (pins it; never pruned by the history cap). Body: run_id (from /run) + name.", schema::<crate::backtest_api::SaveBody>).checked::<crate::backtest_api::SaveBody>(),
    delete("backtest", "/api/backtest/runs", "Clear the auto history. Named/pinned runs are kept."),
    get("backtest", "/api/backtest/runs/{id}", "One recorded run: the exact settings it was simulated with plus its stats. Read it back to check what a run actually used (echoed costs, sizing, window) instead of trusting what you meant to send; the history list is the way to find the id. It holds no curve: the equity series and the trades are GET /api/backtest/runs/{id}/series."),
    get("backtest", "/api/backtest/runs/{id}/series", "A recorded run's equity curve ({ts, equity} per bar) and its closed trades (ticker, direction, pnl, return_pct, mae, mfe, bars_held), rebuilt by replaying the stored run: nothing is re-simulated into the history. The way to chart a run (equity line, or a histogram of trades.pnl) without re-running it in view full.").with_chart(r#"{"type":"line","title":"Equity","path":"/api/backtest/runs/{id}/series","x":"equity.ts","y":["equity.equity"],"names":["equity"]}"#),
    delete("backtest", "/api/backtest/runs/{id}", "Delete one run from the history."),
    compute_post("backtest", "/api/backtest/runs/{id}/montecarlo", "Monte-Carlo resampling of a saved run's realized per-trade P&L: many equity paths drawn from the trades the run actually made, giving percentile bands for final equity and max drawdown, plus risk of ruin and probability of loss. Pass view=\"summary\": the default \"full\" also returns the per-step equity fan, two histograms and the realized curve, which exist to draw a chart and will overflow the response budget.\n\nIt answers \"how else could this sequence of trades have gone\", NOT \"is the edge real\": it resamples the trades you already have, so a fitted strategy yields confident-looking bands around a fitted result. Needs at least 2 trades. Useful for sizing and ruin risk; not evidence of an edge.", schema::<crate::backtest_api::MonteCarloBody>).checked::<crate::backtest_api::MonteCarloBody>(),
    get("backtest", "/api/backtest/runs/{id}/report.md", "Markdown report for a saved run (front matter, stats table, human-readable settings, exit reasons)."),
    get("backtest", "/api/backtest/strategies", "List saved strategies (named Settings)."),
    post("backtest", "/api/backtest/strategies", "Create a strategy (named engine Settings; validated). Returns id.", schema::<crate::backtest_api::StrategyBody>).with_example::<crate::backtest_api::StrategyBody>(example_strategy),
    get("backtest", "/api/backtest/strategies/{id}", "Get one strategy with its full settings. Returns {strategy:{id,name,settings,...}}; pick strategy.settings to feed /run."),
    put("backtest", "/api/backtest/strategies/{id}", "Update a strategy.", schema::<crate::backtest_api::StrategyBody>).checked::<crate::backtest_api::StrategyBody>(),
    delete("backtest", "/api/backtest/strategies/{id}", "Delete a strategy. Query: versions=keep leaves its version history behind (listed by /api/backtest/strategies/deleted-versions, restorable); by default the versions are deleted with it.").with_query(schema::<crate::versioning_api::DeleteQuery>),
    // Versions: a snapshot taken on purpose, like a commit. Needs strategy versioning on in
    // Settings (refused with a message saying so) and on the strategy (`versioned`).
    // The area switch is here without its purge: wiping every version stays in Settings.
    get("backtest", "/api/settings/versioning/strategies", "Whether strategy versioning is on globally (enabled), and usage: versions stored and their size in bytes."),
    post("backtest", "/api/settings/versioning/strategies", "Switch strategy versioning on or off globally. Off keeps every version, hidden until it is switched back on. Each strategy also needs its own switch (/versioning).", schema::<crate::versioning_api::AreaBody>).checked::<crate::versioning_api::AreaBody>(),
    post("backtest", "/api/backtest/strategies/{id}/versioning", "Switch versioning on or off for one saved strategy. Body: enabled; when switching off, purge=true also deletes its versions (default keeps them). Refused while strategy versioning is off in Settings.", schema::<crate::versioning_api::ToggleBody>).checked::<crate::versioning_api::ToggleBody>(),
    get("backtest", "/api/backtest/strategies/{id}/versions", "A strategy's versions, newest first: id, name, note, created_at (no settings), plus current: the latest version id when the strategy still matches it, else null."),
    post("backtest", "/api/backtest/strategies/{id}/versions", "Save a version of the strategy as it is saved now, like a commit: PUT the strategy first, then call this with a note saying what changed. Returns the version (id, created_at). Refused unless versioning is on for the strategy.", schema::<crate::versioning_api::NoteBody>).checked::<crate::versioning_api::NoteBody>(),
    delete("backtest", "/api/backtest/strategies/{id}/versions", "Delete every version of one strategy (live or deleted). The strategy itself is untouched."),
    get("backtest", "/api/backtest/strategies/{id}/versions/{vid}", "One version in full: name, description, tags, settings (feed straight to /run), note, created_at."),
    delete("backtest", "/api/backtest/strategies/{id}/versions/{vid}", "Delete one version."),
    post("backtest", "/api/backtest/strategies/{id}/versions/{vid}/restore", "Put a version back, then save the restored state as a new version (under note). A live strategy keeps its current name; a deleted one is recreated under its old id.", schema::<crate::versioning_api::RestoreBody>).checked::<crate::versioning_api::RestoreBody>(),
    get("backtest", "/api/backtest/strategies/deleted-versions", "Deleted strategies whose versions were kept: id, title (latest name), versions, last_at. Restore one through its versions/{vid}/restore."),
    // Optimizer: the grid as a job. `/sweep` (64 trials, one response) is still the right
    // tool for a quick question; this is for the five-figure grids the screen runs.
    compute_post("backtest", "/api/backtest/optimize/params", "Which parameters of a strategy a grid can vary: every settings path that exists, the value it holds today, its unit and a suggested sweep. Body: strategy_id (from /api/backtest/strategies) or settings. START HERE. Axis paths are validated: a path the engine does not read is a 400 `dead path \"<p>\": the engine does not read it` with the closest real path, and `long.stop_loss_pct` as an axis while `long.stop_loss` is set is a 400 `dead axis`.", schema::<crate::backtest_optimize_api::ParamsBody>).checked::<crate::backtest_optimize_api::ParamsBody>(),
    compute_post("backtest", "/api/backtest/optimize/estimate", "Count the variants and time one of them, for real: it loads the bars and runs variant 0, so \"43 minutes\" comes from this machine and this strategy. Writes nothing, starts nothing. Same body as /optimize. Call it before /optimize and tell the user the number.", schema::<crate::backtest_optimize_api::GridBody>).checked::<crate::backtest_optimize_api::GridBody>(),
    post("backtest", "/api/backtest/optimize", "Start the grid; returns a job id. This takes every core for minutes: run /optimize/estimate first and let the user approve the wait. One job at a time (a second call is refused while one runs). Body: dataset_ids + settings + axes (paths from /optimize/params, values in engine units) + optional from/to/limit/metric.", schema::<crate::backtest_optimize_api::GridBody>).with_example::<crate::backtest_optimize_api::GridBody>(example_optimize),
    get("backtest", "/api/backtest/optimize", "Optimizer jobs held in memory (id, state, progress). Nothing is persisted: a finished job is gone at the next restart, so keep a result by re-running its variant through /api/backtest/run and naming it."),
    get("backtest", "/api/backtest/optimize/{id}", "Progress plus one page of the ranking. Query: sort (metric), dir, offset, limit (max 500), analysis=true for the per-axis sensitivity (1/0/yes/no also accepted). The full grid is never serialized: page it.").with_query(schema::<crate::backtest_optimize_api::StatusQuery>),
    get("backtest", "/api/backtest/optimize/{id}/cloud", "Every finished trial on three dimensions (x, y, z: a metric or p<k>, the k-th axis), optionally filtered by `filter` (id:min:max,…) and thinned to `max` points keeping the best by `sort`. For a picture of the response surface; the ranking itself is GET /optimize/{id}.").with_query(schema::<crate::backtest_optimize_api::CloudQuery>),
    post_empty("backtest", "/api/backtest/optimize/{id}/cancel", "Stop a running job. What it already computed stays readable."),
    delete("backtest", "/api/backtest/optimize/{id}", "Forget a job and its rows."),
    get("backtest", "/api/backtest/indicators", "List saved custom indicators: node graphs (`definition`) and scripts (`kind` \"script\", `source`). Query kind=dag|script filters.").with_query(schema::<crate::backtest_api::IndicatorListQuery>),
    post("backtest", "/api/backtest/indicators", "Create a custom indicator: a node graph (kind \"dag\", `definition`; validated: bounded, no forward/self refs) or a Pine Script v5/v6 compatible script (kind \"script\", `source`). Returns id. A script that does not compile is a 422 whose details.diagnostics lists each error (code, line, args).", schema::<crate::backtest_api::IndicatorBody>).checked::<crate::backtest_api::IndicatorBody>(),
    compute_post("backtest", "/api/backtest/indicators/compile", "Check a Pine Script v5/v6 compatible indicator without saving it: ok + meta (inputs, plots, causal) + warnings, or ok:false + diagnostics (code, line, args).", schema::<crate::backtest_api::CompileBody>).checked::<crate::backtest_api::CompileBody>(),
    get("backtest", "/api/backtest/indicators/{id}", "Get one custom-indicator definition."),
    put("backtest", "/api/backtest/indicators/{id}", "Update a custom indicator (same body as create; a script that does not compile is a 422 with details.diagnostics).", schema::<crate::backtest_api::IndicatorBody>).checked::<crate::backtest_api::IndicatorBody>(),
    delete("backtest", "/api/backtest/indicators/{id}", "Delete a custom indicator."),
    // ── robots ───────────────────────────────────────────────────────────────
    // Trading robots: reads only. Creating, editing, running, pausing, arming, flattening,
    // adopting and resuming a robot either moves money, arms a sender or schedules something
    // that runs by itself afterwards: all done by the user, from the app.
    get("robots", "/api/robots/fleet", "Every bot in one read: name, status, environment (simulated, paper, testnet, live), account, instruments, equity from its starting capital, unrealized P&L (open positions at the last stored close), each closed trade as [exit, pnl], today's realized P&L and orders, open positions, closed trades, guard badge (pause, halt, x0.5) and why it holds entries, next and last tick, last error."),
    get("robots", "/api/robots", "Bots (stored as paper sessions) with their counters: active, errored, unseen events."),
    get("robots", "/api/robots/{id}", "One bot with its open positions and its last events. `capital` is its capital policy, `guards` its rules, `guard_state` what they hold now (scale 1 is normal)."),
    get("robots", "/api/robots/{id}/dashboard", "A bot's page in one read: the bot, its whole book (each trade with `robot_qty`, the size it took, and `scale`), events, live fills, per instrument the last stored close, and `robot`: equity curve, stats (net P&L, win rate, profit factor, expectancy, max drawdown, average hold, streaks, fees), calendar by day, breakdown by instrument and direction, positions at its own size, pending orders, guards and today. Prices are stored closes; reading this calls no provider."),
    get("robots", "/api/robots/{id}/trades", "The bot's book: the engine's trades with the size the bot took (`robot_qty`, 0 when it did not take one, `robot_note` says why) and the guard `scale` at entry. Query: open=true for what is still held.").with_query(schema::<crate::robots::api::TradeQuery>),
    get("robots", "/api/robots/{id}/guards/events", "The guard timeline, newest first: each trigger (pause, halt, scale) with the rule and what made it fire, each restoration and resume, and what the guards hold now. Query: limit (default 100, at most 500).").with_query(schema::<crate::robots::api::GuardQuery>),
    get("robots", "/api/robots/{id}/execution", "A broker bot's execution panel from stored state (no broker call): target, armed or not, last sync (intended book, broker book, drift, note), the account's level and limits, an active halt, the orders and fills it sent, and per position the engine's price beside the broker's. A simulated bot answers target \"simulate\"."),
    get("robots", "/api/robots/events", "The bot inbox: what was sent, what could not be delivered, what is still pending. Query: session (a bot id), unseen=true.").with_query(schema::<crate::robots::api::EventQuery>),
    get("robots", "/api/robots/variables", "The message vocabulary: every path a bot's message template may read, plus the filters. Query: session (a bot id; unknown is a 404), kind (open|close|digest, default close: each resolves a different context).").with_query(schema::<crate::robots::api::VarQuery>),
    // ── quant ────────────────────────────────────────────────────────────────
    compute_post("quant", "/api/quant/single", "Risk/return metrics for one asset's series (VaR, CVaR, vol, drawdown). Response includes per-bar drawdown_curve + histogram for charting; pass pick (e.g. [\"result.var_hist\",\"result.cvar\"]) when the user only needs figures.", schema::<crate::quant_api::SingleBody>).checked::<crate::quant_api::SingleBody>(),
    compute_post("quant", "/api/quant/kelly", "Kelly criterion sizing.", schema::<crate::quant_api::KellyBody>).checked::<crate::quant_api::KellyBody>(),
    compute_post("quant", "/api/quant/size", "Position sizing calculator.", schema::<crate::quant_api::SizeBody>).checked::<crate::quant_api::SizeBody>(),
    compute_post("quant", "/api/quant/asset-signals", "Technical signals for an asset.", schema::<crate::quant_api::AssetSignalsBody>).checked::<crate::quant_api::AssetSignalsBody>(),
    compute_post("quant", "/api/quant/seasonality", "Calendar breakdown of an asset's returns (by month, weekday and hour where the timeframe allows), with the sample size behind each bucket. Read the counts before the averages: a \"best month\" drawn from four observations is noise. metric: return (default) | volatility (vol) | volume | range; the response echoes `metric`.", schema::<crate::quant_api::SeasonalityBody>).checked::<crate::quant_api::SeasonalityBody>(),
    compute_post("quant", "/api/quant/portfolio", "Portfolio-level metrics (correlations, vol, drawdown…). Large response: pick the metric fields the user asked for.", schema::<crate::quant_api::PortfolioBody>).checked::<crate::quant_api::PortfolioBody>(),
    compute_post("quant", "/api/quant/stats", "Statistical profile of one asset's log returns: moments and Jarque-Bera, ACF/PACF and Ljung-Box (returns and absolute returns), Hurst (R/S and DFA), variance ratios, ADF and KPSS on price and returns, AR(1) half-life, and Sharpe significance (t-test, PSR, minimum track record). Returns QQ points and a histogram for charting: pick the fields you need.", schema::<crate::quant_api::StatsBody>).checked::<crate::quant_api::StatsBody>(),
    compute_post("quant", "/api/quant/volatility", "Volatility of one asset from its OHLC bars: close-to-close, Parkinson, Garman-Klass, Rogers-Satchell and Yang-Zhang (annualized), rolling series, volatility cones by window, and a GARCH(1,1) fit with a forecast term structure.", schema::<crate::quant_api::VolatilityBody>).checked::<crate::quant_api::VolatilityBody>(),
    compute_post("quant", "/api/quant/regimes", "Hidden Markov regimes (2 to 4 Gaussian states, calmest first) of one asset's returns: per-state mean and volatility, transition matrix, expected durations, current state probabilities and the decoded segments.", schema::<crate::quant_api::RegimesBody>).checked::<crate::quant_api::RegimesBody>(),
    compute_post("quant", "/api/quant/events", "Event study on one asset: bars where a condition fires (gap, big move, SMA or RSI cross, new high or low, streak, volume spike), forward returns per horizon with t-test, confidence intervals and the unconditional baseline, and the average path around the event.", schema::<crate::quant_api::EventsBody>).checked::<crate::quant_api::EventsBody>(),
    compute_post("quant", "/api/quant/pairs", "Pair analysis of two datasets aligned by period: Engle-Granger both ways and Johansen cointegration, hedge ratio and spread z-score (full and rolling) with half-life, rolling correlation and beta, lead-lag correlation and Granger causality. Large response (spread and rolling series): pick the fields you need.", schema::<crate::quant_api::PairsBody>).checked::<crate::quant_api::PairsBody>(),
    compute_post("quant", "/api/quant/basket", "Basket analysis of 2+ datasets aligned by period: PCA of the correlation matrix, hierarchical clustering, HRP weights, relative-strength ranking over 1/3/6/12 months, and a replay of a weighting through historical crisis windows.", schema::<crate::quant_api::BasketBody>).checked::<crate::quant_api::BasketBody>(),
    compute_post("quant", "/api/quant/regression", "Factor regression of one dataset's returns on one or more factor datasets: alpha (annualized) and betas with t-stats and p-values, R², tracking error, information ratio, up/down capture against the first factor, rolling beta.", schema::<crate::quant_api::RegressionBody>).checked::<crate::quant_api::RegressionBody>(),
    compute_post("quant", "/api/quant/trades", "Trade-list analytics of a saved backtest run (replayed over its own data): win rate, payoff, expectancy in currency and in R, R-multiple distribution, SQN (and SQN capped at 100 trades), edge ratio, the heat winners sat through, and the MAE/MFE points per trade. 1R is the initial stop risk when the run used a fixed percentage stop, else the average loss (`r_basis` says which).", schema::<crate::quant_api::TradesBody>).checked::<crate::quant_api::TradesBody>(),
    compute_post("quant", "/api/quant/compare", "Compare 2 to 20 saved backtest runs on their common timestamps: rebased equity curves, return correlation, per-run return, vol, Sharpe, max drawdown, the deflated Sharpe of the best run treating the others as trials, and the probability of backtest overfitting (CSCV). A PBO above 0.5 means the in-sample winner tends to rank in the bottom half out of sample.", schema::<crate::quant_api::CompareBody>).checked::<crate::quant_api::CompareBody>(),
    compute_post("quant", "/api/quant/ruin", "Risk of ruin from win rate, payoff (average win in R), risk per trade and the drawdown that counts as ruin, for fixed or fractional sizing: Vince's closed form (fixed), the Cramer-Lundberg bound, and a simulation over a horizon of trades.", schema::<crate::quant_api::RuinBody>).checked::<crate::quant_api::RuinBody>(),
    compute_post("quant", "/api/quant/options", "Option pricer: Black-Scholes-Merton price and greeks (vega and rho per 1.00, theta per year), a Cox-Ross-Rubinstein binomial price for European or American exercise, and value and delta across spot. style: european (default) | american; anything else is a 400.", schema::<crate::quant_api::OptionBody>).checked::<crate::quant_api::OptionBody>(),
    compute_post("quant", "/api/quant/iv", "Implied volatility of a European option price under Black-Scholes-Merton, with the greeks at that volatility.", schema::<crate::quant_api::IvBody>).checked::<crate::quant_api::IvBody>(),
    compute_post("quant", "/api/quant/basis", "Futures basis and carry from spot, futures price and days to expiry: basis, annualized carry (simple and continuous), fair value and mispricing at a given rate, implied repo, and the roll yield to a next contract.", schema::<crate::quant_api::BasisBody>).checked::<crate::quant_api::BasisBody>(),
    compute_post("quant", "/api/quant/compound", "Compounding: future value with periodic contributions, the rate needed to reach a target, periods to the target, and the gain needed to recover from drawdowns.", schema::<crate::quant_api::CompoundBody>).checked::<crate::quant_api::CompoundBody>(),
    compute_post("quant", "/api/quant/voltarget", "Volatility-targeted sizing on one dataset: exposure = target vol / estimated vol (rolling or EWMA, capped by max leverage, sized on the previous bar's estimate), the units to hold now for a given equity, and the scaled track against the unscaled asset.", schema::<crate::quant_api::VolTargetBody>).checked::<crate::quant_api::VolTargetBody>(),
    compute_post("quant", "/api/quant/sharpe", "Sharpe significance from summary numbers (annualized Sharpe, observations, periods per year, skew, kurtosis): t-stat, p-value, standard errors, confidence interval, probabilistic Sharpe, minimum track record length, and the deflated Sharpe when the number of trials and the spread of their Sharpes are given.", schema::<crate::quant_api::SharpeBody>).checked::<crate::quant_api::SharpeBody>(),
    compute_post("quant", "/api/quant/market/futures", "Futures curve from the dated contracts of one product, read live from an Interactive Brokers or Massive connector granted to Quant: term structure on the last finished session, roll yield next vs front, a calendar-rule roll (front = nearest contract with more than roll_days left), the ratio back-adjusted continuous series, and with a spot ticker the basis, carry ln(F/S) per year, implied repo, fair value and mispricing at the given rate and yield (fractions, 0.04 = 4%). Root is ES@CME at IB, ES at Massive. Starts a task and returns {task}: poll GET /api/quant/market/tasks/{id}?view=summary until status is done or error. Takes seconds at IB, minutes on a free Massive key.", schema::<crate::quant_market_api::FuturesBody>).checked::<crate::quant_market_api::FuturesBody>(),
    compute_post("quant", "/api/quant/market/options", "Implied-volatility surface of an underlying's option chain, read live from an Interactive Brokers (last hourly midpoint) or Massive (previous close) connector granted to Quant: a few expiries spread between min_days and max_days, out-of-the-money strikes on each side, each inverted with Black-Scholes-Merton at the given rate and dividend (fractions). Returns per expiry the forward, ATM IV, 25-delta put/call IV, risk reversal, butterfly and every quote with IV and delta, plus calendar-arbitrage flags. Starts a task and returns {task}: poll GET /api/quant/market/tasks/{id} until done. About expiries x strikes x 2 provider requests.", schema::<crate::quant_market_api::OptionsBody>).checked::<crate::quant_market_api::OptionsBody>(),
    compute_post("quant", "/api/quant/market/ivhistory", "Implied against realized volatility of an underlying from an Interactive Brokers connector granted to Quant: IB's 30-day implied volatility, IB historical volatility and closes, trailing and forward close-to-close realized volatility over `window` days, the volatility premium (IV minus the realized volatility that followed), IV rank and percentile over `lookback` days, IV as a forecast (OLS of forward realized on IV) and the correlation of IV changes with returns. Starts a task and returns {task}: poll GET /api/quant/market/tasks/{id}?view=summary until done.", schema::<crate::quant_market_api::IvHistoryBody>).checked::<crate::quant_market_api::IvHistoryBody>(),
    get("quant", "/api/quant/market/tasks/{id}", "Progress and result of a quant market task (futures curve, IV surface, IV history): status running|done|error, done/total provider requests, the current step, then result or error. view=summary drops the per-day rows and keeps row_count and last_row. Tasks and fetched data are kept 6 hours; the same request again reuses the fetched data.").with_query(schema::<crate::market_task::TaskQuery>),
    // ── histdata ─────────────────────────────────────────────────────────────
    get("histdata", "/api/histdata/datasets", "List downloaded datasets."),
    compute_post("histdata", "/api/histdata/resolve", "Call this first when a task needs market data: one read answers \"is it stored, and if not, who can download it\". Body: ticker (as the provider spells it), asset_type (optional, pass it), timeframe (exact lowercase), from/to (YYYY-MM-DD or RFC3339). The journal's words are read as histdata's (stock as equity, forex as fx), said in `notes`. Returns `stored` (datasets of that ticker at that timeframe with coverage_pct of the window), `connectors` granted to histdata (ready, pick, missing_secrets, unsupported, history_limit_days, requests, quota; use a connector with ready: true; one marked unsupported or missing_secrets is refused by downloads), `alternatives` (the same ticker stored at other timeframes, with coverage_pct) and a one-line `recommendation`. Downloads nothing; coverage is first bar to last bar, interior holes are counted by /datasets/{id}/check.", schema::<crate::histdata_api::ResolveBody>).with_example::<crate::histdata_api::ResolveBody>(example_resolve),
    get("histdata", "/api/histdata/datasets/{id}/check", "Integrity check of a stored dataset: missing candles by kind, expected against actual bar count, the holes found (first ones listed) and what filling them would cost in provider requests. Reads only."),
    post("histdata", "/api/histdata/datasets/{id}/check/fill", "Queue downloads for the open holes the integrity check found. Body: kinds, any of missing|holiday|quiet. Neighbouring holes share one download when that costs nothing more.", schema::<crate::histdata_api::CheckFillBody>).checked::<crate::histdata_api::CheckFillBody>(),
    patch("histdata", "/api/histdata/datasets/{id}/refresh", "Set the dataset's scheduled refresh: every_secs (null turns it off), window_bars (bars pulled again each time, counted back from now), and for an imported dataset source_url or source_path (under the import folder). Turning it on is refused, with the reason, for a dataset nothing can refresh.", schema::<crate::histdata_api::RefreshBody>).checked::<crate::histdata_api::RefreshBody>(),
    get("histdata", "/api/histdata/instrument-meta", "An instrument's facts as scripts and paper accounts read them: mintick, pointvalue, timezone, session, kind, currency, basecurrency, description, margin. `filled` names the fields taken from the futures specification rather than stored, `spec_error` says why a future's could not be. Query: provider, asset_type, ticker.").with_query(schema::<crate::instrument_meta_api::Coords>),
    put("histdata", "/api/histdata/instrument-meta", "Replace an instrument's facts: the whole record keyed by provider, asset_type and ticker; a null field means unknown.", schema::<otw_store::instrument_meta::InstrumentMeta>).checked::<otw_store::instrument_meta::InstrumentMeta>(),
    get("histdata", "/api/histdata/datasets/{id}/bars", "OHLCV bars. Query: from, to, limit.").with_query(schema::<crate::histdata_api::BarsQuery>).with_chart(r#"{"type":"line","title":"Close","path":"/api/histdata/datasets/{id}/bars?limit=50000","x":"ts","y":["c"],"names":["close"]}"#),
    post("histdata", "/api/histdata/downloads", "Queue a new dataset download. Check /api/connectors/providers for valid provider/asset_type/timeframe combos first, or read /api/histdata/resolve: use a connector with ready: true; one marked unsupported or missing_secrets is refused by downloads. A connector that does not serve the asset type is a 400 naming the ready ones.", schema::<crate::histdata_api::DownloadBody>).with_example::<crate::histdata_api::DownloadBody>(example_download),
    compute_post("histdata", "/api/histdata/preview", "Fetch a trailing window of bars straight from a provider WITHOUT storing anything (default 500 bars, max 5000). Use it to look at an instrument that was never downloaded: a quick quote, a chart, a check that a symbol is spelled the way the provider wants. The response also reports whether a dataset for these coordinates already exists. To keep the data, call /api/histdata/preview/save.", schema::<crate::histdata_api::PreviewBody>).checked::<crate::histdata_api::PreviewBody>(),
    post("histdata", "/api/histdata/preview/save", "Store the window a preview showed: queues the normal download job for those coordinates, consolidating with any bars already stored. Either an explicit from/to window or a trailing `bars` count.", schema::<crate::histdata_api::SavePreviewBody>).checked::<crate::histdata_api::SavePreviewBody>(),
    get("histdata", "/api/histdata/symbols", "Look instruments up across the connectors granted to the chart. Query: q, asset_type (histdata vocabulary: equity, etf, crypto, fx, future...; the journal's stock/forex is a 400 naming the right word, a type no provider serves is a 400), connectors (comma-separated ids; a malformed id is a 400, an ungranted one a `not_granted` note), limit, module. Returns each hit's provider-native symbol plus `notes` for connectors that could not answer (no search endpoint, missing key, rate limit).").with_query(schema::<crate::histdata_api::SymbolsQuery>),
    compute_post("histdata", "/api/histviz/series", "One window of an instrument for charting: bars already stored are read from the catalog and only the missing edges are fetched through the connector. Holes inside a stored dataset are asked of the provider once: bars found are stored, an empty answer is remembered so it is never asked again, and unchecked holes come back in `holes`. Body: coordinates + `to` (RFC3339 exclusive upper bound, default now) + `bars` (slice size, default 1500). Walk backwards through history by passing the previous slice's oldest timestamp as `to`. `history_start` means the provider serves nothing older; `notice` carries the reason when a window came back short (auth, quota, rate_limit, depth, symbol). A dated future read back past its roll is extended with the product's continuous series shifted onto the contract's level, reported under `continuous` (ticker, until, offset, count).", schema::<crate::histdata_api::SeriesBody>).checked::<crate::histdata_api::SeriesBody>(),
    compute_post("histdata", "/api/histviz/series/batch", "Several instruments in one round trip (at most 12), read one at a time because they usually share a connector, whose quota and rate limiter are counted per account. Body: `items` = a list of /api/histviz/series bodies, plus `align` (answer on one shared clock) and `clock` (align onto bars you already hold). A failure is per instrument: that slot carries `error`, the others carry their bars.", schema::<crate::histdata_api::SeriesBatchBody>).checked::<crate::histdata_api::SeriesBatchBody>(),
    post_empty("histdata", "/api/histdata/datasets/{id}/append", "Extend a dataset with newer bars (from its last bar to now)."),
    get("histdata", "/api/histdata/jobs", "Download queue/job status."),
    delete("histdata", "/api/histdata/jobs/{id}", "Cancel one queued or running download."),
    delete("histdata", "/api/histdata/jobs/batch/{id}", "Cancel every job of a batch (one row per symbol of a multi-symbol download)."),
    post_empty("histdata", "/api/histdata/jobs/{id}/retry", "Queue a failed, cancelled or partial download again, from where it stopped."),
    get("histdata", "/api/histdata/datasets/{id}/export", "The dataset's bars as CSV text. Large: /datasets/{id}/bars with from/to/limit is the normal read.").with_query(schema::<crate::histdata_api::ExportQuery>),
    delete("histdata", "/api/histdata/datasets/{id}", "Delete a dataset."),
    // ── histviz (the chart page) ─────────────────────────────────────────────
    // The chart's own objects: the grid, the instrument rail, and the levels the server
    // watches. Reading candles is a histdata grant (/api/histviz/series and its batch), so
    // the market-data reads are not repeated here. Deliberately out: the per-instrument
    // layout and the chart settings (opaque client-owned blobs with no schema to publish,
    // and an agent writing one corrupts a pane it cannot see) and the SSE streams.
    get("histviz", "/api/histviz/workspaces", "Chart workspaces: the grid (rows x cols), the panes in it, the splitter fractions and the link-group colors."),
    post("histviz", "/api/histviz/workspaces", "Create a workspace. The grid is between 1x1 and 3x4: a bigger one is that many live feeds. `panes` is one entry per pane (cell, coordinates, layout override, link group) and `settings` holds the splitter fractions and link colors: both are the chart client's own shapes, so read an existing workspace before writing one.", schema::<crate::histviz_api::WorkspaceBody>).checked::<crate::histviz_api::WorkspaceBody>(),
    get("histviz", "/api/histviz/workspaces/{id}", "One workspace."),
    put("histviz", "/api/histviz/workspaces/{id}", "Replace a workspace (full payload, same shape as create).", schema::<crate::histviz_api::WorkspaceBody>).checked::<crate::histviz_api::WorkspaceBody>(),
    delete("histviz", "/api/histviz/workspaces/{id}", "Delete a workspace."),
    get("histviz", "/api/histviz/lists", "The chart's own instrument lists (the rail beside the panes)."),
    post("histviz", "/api/histviz/lists", "Create a chart list. `items` is [{provider, asset_type, ticker, timeframe, connector_id, name}] in the user's order.", schema::<crate::histviz_api::ListBody>).checked::<crate::histviz_api::ListBody>(),
    get("histviz", "/api/histviz/lists/{id}", "One chart list."),
    put("histviz", "/api/histviz/lists/{id}", "Replace a chart list (full payload, same shape as create).", schema::<crate::histviz_api::ListBody>).checked::<crate::histviz_api::ListBody>(),
    delete("histviz", "/api/histviz/lists/{id}", "Delete a chart list."),
    post("histviz", "/api/histviz/lists/{id}/promote", "Copy a chart list into a NEW watchlist; the chart list is left alone, so promoting twice is not destructive. NOTE for whoever grants this: it writes into the Watchlists module, which this key does not otherwise reach.", schema::<crate::histviz_api::PromoteBody>).checked::<crate::histviz_api::PromoteBody>(),
    get("histviz", "/api/histviz/alerts", "Chart alerts (one series crossing another or a level), watched by the server. Query: provider, asset_type, ticker, timeframe, each narrowing on its own (ticker, provider and asset_type case-insensitive).").with_query(schema::<crate::histviz_api::AlertQuery>),
    post("histviz", "/api/histviz/alerts", "Create an alert: lhs (the series watched) and rhs (a series or {kind:const, value}) as backtest operands (price field open|high|low|close|volume, built-in indicator, custom_indicator id with a script plot, metric change_pct|rel_volume with a period), op above|below|crosses (crossings, not states) or close_above|close_below (states: every closed bar that ends past rhs fires, subject to frequency), or at_time (no lhs/rhs: fires once when the clock reaches fire_at, RFC 3339), or fires (no rhs: lhs is a script custom_indicator whose plot is the title of an alertcondition() or alert(), fires on each bar it holds, subject to frequency), optional inputs for scripts and expires_at (RFC 3339, absent = never), the channels to notify (\"all\", the default: every channel the chart is granted; a list of ids; [] = in-app only), mode app|background|background_live (live modes need a streaming provider) and frequency once|every|bar_close|cooldown|session.", schema::<crate::histviz_api::AlertBody>).checked::<crate::histviz_api::AlertBody>(),
    get("histviz", "/api/histviz/alerts/{id}", "One alert, with what it last saw and when it last fired."),
    put("histviz", "/api/histviz/alerts/{id}", "Replace an alert (full payload, same shape as create). The bookkeeping columns are never writable.", schema::<crate::histviz_api::AlertBody>).checked::<crate::histviz_api::AlertBody>(),
    delete("histviz", "/api/histviz/alerts/{id}", "Delete an alert."),
    post_empty("histviz", "/api/histviz/alerts/pause-all", "Disable every armed chart alert at once."),
    get("histviz", "/api/histviz/journal-link", "The journal (category) an instrument's chart trades book into, if any. Query: ticker, asset_type.").with_query(schema::<crate::histviz_api::JournalLinkQuery>),
    put("histviz", "/api/histviz/journal-link", "Book an instrument's next chart positions into a journal: ticker, asset_type, category_id (null stops booking). A position open now finishes in the journal it opened in.", schema::<crate::histviz_api::JournalLinkBody>).checked::<crate::histviz_api::JournalLinkBody>(),
    compute_post("histviz", "/api/histviz/scripts/run", "Run chart scripts (Pine v5/v6) on the server over the stored warmup and the bars given: provider, asset_type, ticker, timeframe, the bars oldest first (time in epoch ms, open, high, low, close, volume; an empty volume means the instrument has none) and scripts [{key, source, ctx}], ctx being the JSON run context {syminfo, timeframe, inputs}. Returns {results: [{key, answer}]}, each answer cut to the bars given. Answers are cached.", schema::<crate::histviz_api::ScriptRunBody>).checked::<crate::histviz_api::ScriptRunBody>(),
    get("histviz", "/api/market-sessions", "Market sessions (name, timezone, local start/end minutes, weekdays with Monday = bit 0), the ids a once-per-session alert takes."),
    post("histviz", "/api/market-sessions", "Create a market session: name, timezone (IANA, see /api/automator/timezones), start_minute and end_minute (local minutes after midnight, 0 to 1439, never equal), weekdays (bit mask, Monday = bit 0, at least one day).", schema::<crate::market_sessions_api::Body>).checked::<crate::market_sessions_api::Body>(),
    put("histviz", "/api/market-sessions/{id}", "Replace a market session (full payload, same shape as create).", schema::<crate::market_sessions_api::Body>).checked::<crate::market_sessions_api::Body>(),
    delete("histviz", "/api/market-sessions/{id}", "Delete a market session."),
    // ── scanner ──────────────────────────────────────────────────────────────
    // Enough to set up and test a scan end to end: create items, create a hive, PUT its
    // members, create a signal, test it on an item's stored bars, create an alert, run it now
    // (a preview: no hit recorded, nobody notified). Membership PUT replaces one hive's list,
    // not a write across the module. Out: deleting items, signals and alerts (a hive delete is
    // in: its items stay, its board views go with it), the live stream, boards and views (UI layout: tabs and tiles the
    // user arranges, nothing a scan reads) and the settings (the hive cap is a module setting
    // the user owns). There is no GET of one hive: GET /hives lists them with their item ids,
    // GET /hives/{id}/board reads one with its items.
    get("scanner", "/api/scanner/items", "Scanner items: one instrument on a data connector at one timeframe, with the board cache (last close, open, volume, average volume, day open, sparkline closes, each signal's state on the last closed bar) and the hives holding it."),
    post("scanner", "/api/scanner/items", "Create an item. provider, asset_type, ticker and timeframe exactly as GET /api/histdata/symbols?module=scanner returned them (never a guessed symbol), optional connector_id granted to the scanner, label, color (hex) and hive_ids to join. A hive over its cap is refused with the count named.", schema::<crate::scanner_api::ItemBody>).checked::<crate::scanner_api::ItemBody>(),
    put("scanner", "/api/scanner/items/{id}", "Replace an item (full payload, same shape as create; hive_ids is ignored). A different instrument drops its cache.", schema::<crate::scanner_api::ItemBody>).checked::<crate::scanner_api::ItemBody>(),
    get("scanner", "/api/scanner/hives", "Hives (groups of items) with their item ids, plus the cap on items per hive."),
    post("scanner", "/api/scanner/hives", "Create a hive, empty: name (required), color (palette slot chart-1 to chart-8, or hex like #3b82f6; empty = none; items without a color of their own inherit it). sort is ignored on create. Next: PUT /api/scanner/hives/{id}/items with the item ids, then POST /api/scanner/signals and an alert with target_kind hive.", schema::<crate::scanner_api::HiveBody>).with_example::<crate::scanner_api::HiveBody>(example_scanner_hive),
    put("scanner", "/api/scanner/hives/{id}", "Rename or recolor a hive: name (required), color, sort (its place in the list, ascending). Membership is PUT /api/scanner/hives/{id}/items.", schema::<crate::scanner_api::HiveBody>).checked::<crate::scanner_api::HiveBody>(),
    delete("scanner", "/api/scanner/hives/{id}", "Delete a hive and the board views drawn over it. Its items stay; an alert targeting it stops and reports the deleted hive as its last error."),
    put("scanner", "/api/scanner/hives/{id}/items", "Set a hive's members: item_ids is the WHOLE list and replaces the current one (send the existing ids plus the new ones to add; [] empties the hive). Duplicates are dropped, an id that names no item is refused, and a list over the cap (GET /api/scanner/hives returns cap, default 200) is refused with the count named. Returns the hive with its item_ids.", schema::<crate::scanner_api::HiveItemsBody>).checked::<crate::scanner_api::HiveItemsBody>(),
    get("scanner", "/api/scanner/hives/{id}/board", "One hive and its items as the board draws them: per item the coordinates, the cache from the last scan (last close, open, volume, average volume, previous close, day open, sparkline closes, each signal's state by id on the last closed bar, last_error) and last_hit_at. The read for one hive's membership and state."),
    get("scanner", "/api/scanner/signals", "Reusable signals with their builder (signal, event, pattern, time), config, color and a one-line summary, or the reason one cannot be judged."),
    post("scanner", "/api/scanner/signals", "Create a signal. builder signal: config is a backtest signal group {logic: all|any, conditions: [{left, op, right}]} with the same operands and ops as a strategy (node graph indicators, and script indicators run with their default inputs). builder event: {kind: move_from_open (pct, direction up|down|either, optional session_id or timezone) | move (pct, bars, direction) | new_high (bars) | new_low (bars) | gap (pct, direction) | volume_spike (factor, period) | range_expansion (factor, period)}. builder pattern: {kind: engulfing|pin_bar|three_bar_reversal (direction) | inside_bar | outside_bar | doji | hammer | shooting_star | breakout (bars, direction) | consolidation (bars, max_range_pct) | hh_hl (count) | lh_ll (count)}. builder time: {sessions: [market session ids], weekdays (Monday = bit 0), from and to (HH:MM), timezone, at (HH:MM)}. pct and max_range_pct are percents (1.5 = 1.5%), factor a multiple of the mean of the period bars before, bars a count of closed bars (at most 500). A config that cannot be judged is refused with the reason (event kind calendar is refused: no stored dates). Test it first with POST /api/scanner/signals/test, then use its id in POST /api/scanner/alerts.", schema::<crate::scanner_api::SignalBody>).with_example::<crate::scanner_api::SignalBody>(example_scanner_signal),
    put("scanner", "/api/scanner/signals/{id}", "Replace a signal (full payload, same shape as create). Every alert using it judges the new version from the next bar.", schema::<crate::scanner_api::SignalBody>).checked::<crate::scanner_api::SignalBody>(),
    compute_post("scanner", "/api/scanner/signals/test", "Judge a draft signal on one item's stored bars, saving nothing: item_id plus builder and config exactly as POST /api/scanner/signals takes them (an unjudgeable config is a 400 with the reason). Reads the newest 2000 stored closed bars and answers bars, from, to, held_count and held (the bar timestamps where it held, newest 300, RFC 3339). An item with no stored dataset is a 400: download it in Historical Data first. One item per call: test a hive item by item.", schema::<crate::scanner_api::DraftTestBody>).with_example::<crate::scanner_api::DraftTestBody>(example_scanner_signal_test),
    compute_post("scanner", "/api/scanner/signals/{id}/test", "The same test for a saved signal: item_id only. Answers bars, from, to, held_count and held (newest 300 timestamps).", schema::<crate::scanner_api::TestBody>).checked::<crate::scanner_api::TestBody>(),
    get("scanner", "/api/scanner/alerts", "Scanner alerts: target (an item or a hive), the signal ids that must all hold on the same closed bar, notify digest|per_hit, channels, cooldown, when it last ran and why it could not."),
    post("scanner", "/api/scanner/alerts", "Create a scanner alert: target_kind item|hive and target_id, signal_ids (all must hold on the same closed bar; OR is two alerts), notify digest (one notification per run, default) or per_hit, channels (empty = every channel the scanner is granted), cooldown_secs per item, enabled. It only notifies: no order, no action.", schema::<crate::scanner_api::AlertBody>).checked::<crate::scanner_api::AlertBody>(),
    put("scanner", "/api/scanner/alerts/{id}", "Replace a scanner alert (full payload, same shape as create). The bookkeeping (last run, last error) is never writable.", schema::<crate::scanner_api::AlertBody>).checked::<crate::scanner_api::AlertBody>(),
    post_empty("scanner", "/api/scanner/alerts/{id}/run-now", "Scan an alert's target now, for real: a new hit is recorded and sent to the alert's channels, even when the alert is disabled. Same rules as the scheduled scan: newest closed bar, cooldown, one hit per item and bar (the scheduled scan does not repeat it). To try a signal without sending anything, use POST /api/scanner/signals/test. Returns hits (items where every signal held), new_hits (recorded and notified by this call) and rows, one per item: held, outcome (new, recorded = already was, cooldown = silenced, empty = no hit), states (each signal's state by id on the newest closed bar), values, bar_ts, error. Each item reads its stored bars when they reach the present, else its connector (counts against that provider's quota); 6 items at once, 45 s in all, an item not read by then says so. Off in the demo."),
    get("scanner", "/api/scanner/hits", "The hit log, newest first: alert, item coordinates, the closed bar, the values recorded (close and each signal's reading). Query: alert_id, item_id, hive_id, limit (max 500).").with_query(schema::<crate::scanner_api::HitsQuery>),
    // ── options ──────────────────────────────────────────────────────────────
    // The strategy evaluation (pure, no provider) and the saved strategies. The chain and the
    // expiry listing stay out: each is a provider read that spends the connector's quota
    // and market-data lines, like the Fundamentals lookups.
    compute_post("options", "/api/options/strategy/evaluate", "Evaluate a multi-leg option strategy across spot, reading no provider. Body: spot, rate and dividend (continuous fractions, rate default 0.04), dividends [{ex_date, amount}] (cash dividends, replace the yield, which must then be 0), style (american, default, or european for index options), legs [{kind call|put|stock, strike and expiry YYYY-MM-DD (options only, null on stock), qty signed (+ long, - short; contracts of 100 shares for options, shares for stock), price (premium per share), iv (fraction, needed while the leg is still open on the day read)}], at (expiry, default, or YYYY-MM-DD for the dashed curve), iv_shift (absolute fraction, 0.05 = five points), atm_iv (POP volatility, default the nearest-expiry leg closest to the money), vol_regime (sticky_strike, default, or sticky_delta), smile [{expiry, points [[moneyness, iv]]}] (sticky delta and POP skew), range {lo, hi, steps} (default spot x 0.7 to x 1.3, 121 points). Returns payoff [{spot, at_expiry, at_date}] in currency, path [{date, pnl}] (curves between today and the nearest expiry, on the same spots), breakevens, max_profit and max_loss (null = unbounded), net_premium (options only, negative = debit), position greeks (qty x multiplier: delta in shares, vega per vol point, theta per calendar day, rho per rate point), pop (model estimate, pop_basis smile or atm), margin {requirement, buying_power} (Reg T strategy-based estimate), warnings [{code, message}] (early_assignment, assignable). Commissions and slippage are not counted.", schema::<crate::options_api::EvaluateBody>).checked::<crate::options_api::EvaluateBody>(),
    get("options", "/api/options/strategies", "Saved option strategies, newest first, as a bare array: id, name, underlying, asset_type, provider, legs (the evaluate leg shape), notes, created_at, updated_at."),
    post("options", "/api/options/strategies", "Save an option strategy: name (required, at most 200 characters), underlying, asset_type equity|etf|index, provider ibkr|massive|alpaca or null, legs (1 to 12, the shape POST /api/options/strategy/evaluate takes), notes. Returns the row.", schema::<crate::options_api::StrategyBody>).checked::<crate::options_api::StrategyBody>(),
    put("options", "/api/options/strategies/{id}", "Replace a saved option strategy (full payload, same shape as create).", schema::<crate::options_api::StrategyBody>).checked::<crate::options_api::StrategyBody>(),
    delete("options", "/api/options/strategies/{id}", "Delete a saved option strategy."),
    // ── connectors (data broker) ─────────────────────────────────────────────
    // Creating a connector, editing one and setting its credentials is credential
    // provisioning, which never goes through MCP. What is here reads the broker and asks a
    // configured account whether it still works.
    get("connectors", "/api/connectors/modules", "The modules a connector can be granted to."),
    post_empty("connectors", "/api/connectors/{id}/test", "Ask the provider whether this connector's credentials work. Answers ok plus a detail line naming what to fix; stores nothing. Refused on a provider that has no connection test."),
    get("connectors", "/api/connectors/providers", "Available market-data providers and their capabilities (valid asset_type/timeframe combos per provider, which need an API key, which can stream live)."),
    get("connectors", "/api/connectors", connectors_desc()).with_query(schema::<crate::connectors_api::ListQuery>),
    // ── findb ────────────────────────────────────────────────────────────────
    get("findb", "/api/findb/status", "FinanceDatabase install status."),
    get("findb", "/api/findb/search", "Search financial products. Query: q, type (asset type), exchange, currency, country, sector, industry, category, family, sort, limit, offset.").with_query(schema::<crate::findb_api::SearchQuery>),
    get("findb", "/api/findb/facets", "Distinct values of ONE column, for building a filter. Query: column (REQUIRED, one of asset_type|exchange|currency|country|sector|industry|category|family), type (optional asset_type filter).").with_query(schema::<crate::findb_api::FacetQuery>),
    get("findb", "/api/findb/folders", "List favorite folders."),
    post("findb", "/api/findb/folders", "Create a folder.", schema::<otw_store::findb::FolderInput>).checked::<otw_store::findb::FolderInput>(),
    patch("findb", "/api/findb/folders/{id}", "Rename a folder.", schema::<otw_store::findb::FolderInput>).checked::<otw_store::findb::FolderInput>(),
    delete("findb", "/api/findb/folders/{id}", "Delete a folder."),
    get("findb", "/api/findb/favorites", "List favorite products."),
    post("findb", "/api/findb/favorites", "Add a favorite.", schema::<otw_store::findb::FavoriteInput>).checked::<otw_store::findb::FavoriteInput>(),
    patch("findb", "/api/findb/favorites/{id}", "Move/annotate a favorite.", schema::<otw_store::findb::FavoriteInput>).checked::<otw_store::findb::FavoriteInput>(),
    delete("findb", "/api/findb/favorites/{id}", "Remove a favorite."),
    // ── watchlists ───────────────────────────────────────────────────────────
    get("watchlists", "/api/watchlists", "List watchlists with item counts."),
    get("watchlists", "/api/watchlists/{id}", "One watchlist with its items and cached quotes (price, 24h/3d/7d/30d changes)."),
    get("watchlists", "/api/watchlists/search", "Resolve a symbol to add. Query: q, kind (crypto|stock).").with_query(schema::<crate::watchlists_api::SearchQuery>),
    get("watchlists", "/api/watchlists/templates", "Starter templates (id, name, symbols) usable when creating a watchlist."),
    post("watchlists", "/api/watchlists", "Create a watchlist (optionally from a starter template).", schema::<crate::watchlists_api::CreateBody>).checked::<crate::watchlists_api::CreateBody>(),
    patch("watchlists", "/api/watchlists/{id}", "Update a watchlist (name, description, sync, refresh cadence, quote source).", schema::<crate::watchlists_api::UpdateBody>).checked::<crate::watchlists_api::UpdateBody>(),
    delete("watchlists", "/api/watchlists/{id}", "Delete a watchlist and its items."),
    post("watchlists", "/api/watchlists/{id}/items", "Add a symbol.", schema::<crate::watchlists_api::AddItemBody>).checked::<crate::watchlists_api::AddItemBody>(),
    patch("watchlists", "/api/watchlists/items/{item_id}", "Update an item (notes, position, quote overrides).", schema::<crate::watchlists_api::PatchItemBody>).checked::<crate::watchlists_api::PatchItemBody>(),
    delete("watchlists", "/api/watchlists/items/{item_id}", "Remove an item."),
    post_empty("watchlists", "/api/watchlists/{id}/refresh", "Re-quote every item now."),
    post("watchlists", "/api/watchlists/{id}/import", "Copy a Portfolio Tracker portfolio's assets onto the watchlist. Upserts: symbols already there are refreshed, not duplicated.", schema::<crate::watchlists_api::ImportBody>).checked::<crate::watchlists_api::ImportBody>(),
    post("watchlists", "/api/watchlists/items/{item_id}/alerts", "Create a price alert on an item: metric + direction + threshold, optional basis/window/repeat/cooldown, and the notification channels to push to. A channel the Watchlists module is not granted is refused, so read /api/notif-channels first (that endpoint is not on this gateway: ask the user for the channel ids).", schema::<otw_store::watchlist_alerts::AlertInput>).checked::<otw_store::watchlist_alerts::AlertInput>(),
    patch("watchlists", "/api/watchlists/alerts/{alert_id}", "Update an alert (same full payload as create).", schema::<otw_store::watchlist_alerts::AlertInput>).checked::<otw_store::watchlist_alerts::AlertInput>(),
    delete("watchlists", "/api/watchlists/alerts/{alert_id}", "Delete an alert."),
    get("watchlists", "/api/watchlists/{id}/series", "Daily closes of every symbol of a watchlist over a window (1m from cached quotes, 3m and 1y from stored candles), with the symbols not covered and why. Query: window (1m|3m|1y).").with_query(schema::<crate::watchlists_api::WindowQuery>),
    get("watchlists", "/api/watchlists/{id}/correlation", "Pairwise correlation of a watchlist's daily returns over a window; a pair with too few overlapping days is null. Query: window (1m|3m|1y).").with_query(schema::<crate::watchlists_api::WindowQuery>),
    get("watchlists", "/api/watchlists/{id}/events", "Upcoming earnings, ex-dividend and split dates of a watchlist's symbols, from stored Fundamentals data, with a per-symbol status (events, none_upcoming, no_data)."),
    get("watchlists", "/api/watchlists/{id}/news-counts", "Per-symbol count of News & Research items since the list's last 'mark read'."),
    post_empty("watchlists", "/api/watchlists/{id}/news-seen", "Mark the list's news read: news-counts count again from now."),
    post("watchlists", "/api/watchlists/{id}/reorder", "Set the display order: items = every item of the list in the new order, each {id, section} (section null = ungrouped).", schema::<crate::watchlists_api::ReorderBody>).checked::<crate::watchlists_api::ReorderBody>(),
    post("watchlists", "/api/watchlists/{id}/sections/rename", "Rename a section on every row that carries it: from, to (\"\" ungroups the rows).", schema::<crate::watchlists_api::RenameSectionBody>).checked::<crate::watchlists_api::RenameSectionBody>(),
    compute_post("watchlists", "/api/watchlists/{id}/resolve-batch", "Resolve a pasted list of tickers without adding anything: text (the paste), kind crypto|stock (stock also resolves ETFs). Returns the resolved instruments apart from the unresolved tokens, each with the fix. Add the ones to keep with POST /api/watchlists/{id}/items/batch.", schema::<crate::watchlists_api::ResolveBatchBody>).checked::<crate::watchlists_api::ResolveBatchBody>(),
    post("watchlists", "/api/watchlists/{id}/items/batch", "Add several resolved instruments at once, then quote the list: items [{asset_class, provider, provider_id, symbol, name}] as resolve-batch returned them.", schema::<crate::watchlists_api::AddBatchBody>).checked::<crate::watchlists_api::AddBatchBody>(),
    // ── mportfolios ──────────────────────────────────────────────────────────
    get("mportfolios", "/api/mportfolios", "List famous managers' portfolios (Dataroma cache).").with_query(schema::<crate::mportfolios_api::ListQuery>),
    get("mportfolios", "/api/mportfolios/{slug}", "One manager's holdings."),
    post_empty("mportfolios", "/api/mportfolios/refresh", "Refresh the cache from source."),
    get("mportfolios", "/api/mportfolios/snapshots", "List saved snapshots.").with_query(schema::<crate::mportfolios_api::SnapshotQuery>),
    post("mportfolios", "/api/mportfolios/snapshots", "Snapshot current holdings for comparison.", schema::<crate::mportfolios_api::SnapshotBody>).checked::<crate::mportfolios_api::SnapshotBody>(),
    get("mportfolios", "/api/mportfolios/snapshots/{id}", "Snapshot detail."),
    delete("mportfolios", "/api/mportfolios/snapshots/{id}", "Delete a snapshot."),
    delete("mportfolios", "/api/mportfolios/snapshots/by-slug/{slug}", "Delete every snapshot of one manager."),
    // ── wealth ───────────────────────────────────────────────────────────────
    get("wealth", "/api/wealth/assets", "List wealth assets (accounts, property, holdings…).").with_query(schema::<crate::wealth_api::AssetQuery>),
    post("wealth", "/api/wealth/assets", "Add an asset.", schema::<otw_store::wealth::AssetInput>).checked::<otw_store::wealth::AssetInput>(),
    patch("wealth", "/api/wealth/assets/{id}", "Update an asset.", schema::<otw_store::wealth::AssetInput>).checked::<otw_store::wealth::AssetInput>(),
    delete("wealth", "/api/wealth/assets/{id}", "Delete an asset."),
    get("wealth", "/api/wealth/assets/{id}/revisions", "Value history of an asset."),
    post("wealth", "/api/wealth/assets/{id}/revisions", "Record a new valuation.", schema::<otw_store::wealth::RevisionInput>).checked::<otw_store::wealth::RevisionInput>(),
    patch("wealth", "/api/wealth/revisions/{id}", "Update a valuation.", schema::<otw_store::wealth::RevisionInput>).checked::<otw_store::wealth::RevisionInput>(),
    delete("wealth", "/api/wealth/revisions/{id}", "Delete a valuation."),
    get("wealth", "/api/wealth/breakdown", "Net-worth breakdown over time.").with_query(schema::<crate::wealth_api::BreakdownQuery>),
    get("wealth", "/api/wealth/templates", "List asset templates."),
    post("wealth", "/api/wealth/templates", "Create an asset template.", schema::<otw_store::wealth::TemplateInput>).checked::<otw_store::wealth::TemplateInput>(),
    patch("wealth", "/api/wealth/templates/{id}", "Update a template.", schema::<otw_store::wealth::TemplatePatch>).checked::<otw_store::wealth::TemplatePatch>(),
    delete("wealth", "/api/wealth/templates/{id}", "Delete a template."),
    get("wealth", "/api/wealth/settings", "Wealth settings."),
    patch("wealth", "/api/wealth/settings", "Update wealth settings.", schema::<crate::wealth_api::SettingsBody>).checked::<crate::wealth_api::SettingsBody>(),
    // Views, the category targets and the preferences. Uploads, attachment downloads and the
    // CSV export stay out on purpose.
    get("wealth", "/api/wealth/assets/{id}/schedule", "A loan asset's remaining amortization schedule: payment, balance, interest left, one row per payment."),
    get("wealth", "/api/wealth/goals", "Goals and FIRE: measured yearly growth (needs 12 months of history), projected date to the goal, 12-month savings and savings rate, FIRE number."),
    get("wealth", "/api/wealth/movers", "Net worth attribution between two dates: change per category split into revaluation, added and removed, plus the market effect.").with_query(schema::<crate::wealth_api::MoversQuery>),
    get("wealth", "/api/wealth/snapshot", "Every asset and category valued at a date (latest revision on or before it), in the display currency.").with_query(schema::<crate::wealth_api::SnapshotQuery>),
    get("wealth", "/api/wealth/targets", "Category targets with bands and the current drift against them."),
    get("wealth", "/api/wealth/categories", "Categories in use with their liquid flag."),
    put("wealth", "/api/wealth/targets", "Replace the category targets: targets [{category (\"\" = uncategorized), target_pct, band_pct}].", schema::<crate::wealth_api::TargetsBody>).checked::<crate::wealth_api::TargetsBody>(),
    put("wealth", "/api/wealth/categories", "Set one category's liquid flag: name, liquid. Returns the categories.", schema::<otw_store::wealth::Category>).checked::<otw_store::wealth::Category>(),
    put("wealth", "/api/wealth/preferences", "Save the MyWealth preferences, every field at once: goal_value, goal_date (YYYY-MM-DD), monthly_expenses, stale_notify off|weekly, stale_channels (ids from GET /api/wealth/channels), cpi_series_id (the Fundamentals series deflating the curve).", schema::<crate::wealth_api::PreferencesBody>).checked::<crate::wealth_api::PreferencesBody>(),
    get("wealth", "/api/wealth/real", "Inputs of the inflation-adjusted curve: the CPI series loaded in Fundamentals that can deflate it, and the chosen one's observations. Query: series_id (default the saved choice, else US CPI).").with_query(schema::<crate::wealth_api::RealQuery>),
    get("wealth", "/api/wealth/channels", "Notification channels the stale-value notice can go to: those granted to MyWealth."),
    // ── subscriptions ────────────────────────────────────────────────────────
    get("subscriptions", "/api/subscriptions", "List recurring subscriptions.").with_query(schema::<crate::subscriptions_api::ListQuery>),
    post("subscriptions", "/api/subscriptions", "Add a subscription.", schema::<otw_store::subscriptions::SubscriptionInput>).checked::<otw_store::subscriptions::SubscriptionInput>(),
    get("subscriptions", "/api/subscriptions/{id}", "Subscription detail."),
    patch("subscriptions", "/api/subscriptions/{id}", "Update a subscription.", schema::<otw_store::subscriptions::SubscriptionInput>).checked::<otw_store::subscriptions::SubscriptionInput>(),
    delete("subscriptions", "/api/subscriptions/{id}", "Delete a subscription."),
    get("subscriptions", "/api/subscriptions/breakdown", "Cost breakdown (monthly/yearly, by category).").with_query(schema::<crate::subscriptions_api::BreakdownQuery>),
    get("subscriptions", "/api/subscriptions/suggestions", "Known services the user could be paying for, to seed a subscription."),
    get("subscriptions", "/api/subscriptions/settings", "Subscription settings."),
    get("subscriptions", "/api/subscriptions/forecast", "Next 12 months of subscription outflows, per month in the display currency and per billing currency."),
    get("subscriptions", "/api/subscriptions/{id}/prices", "Price history of a subscription, oldest first."),
    post("subscriptions", "/api/subscriptions/{id}/ratings", "Rate how much a subscription is worth: score 1 (not worth it) to 5 (essential).", schema::<crate::subscriptions_api::RatingBody>).checked::<crate::subscriptions_api::RatingBody>(),
    patch("subscriptions", "/api/subscriptions/settings", "Update settings.", schema::<crate::subscriptions_api::SettingsBody>).checked::<crate::subscriptions_api::SettingsBody>(),
    // ── taxcalc ──────────────────────────────────────────────────────────────
    get("taxcalc", "/api/taxcalc/templates", "Available country tax templates."),
    get("taxcalc", "/api/taxcalc/profiles", "List tax profiles."),
    post("taxcalc", "/api/taxcalc/profiles", "Create a profile.", schema::<crate::taxcalc_api::ProfileBody>).checked::<crate::taxcalc_api::ProfileBody>(),
    get("taxcalc", "/api/taxcalc/profiles/{id}", "Profile detail."),
    put("taxcalc", "/api/taxcalc/profiles/{id}", "Update a profile.", schema::<crate::taxcalc_api::ProfileBody>).checked::<crate::taxcalc_api::ProfileBody>(),
    delete("taxcalc", "/api/taxcalc/profiles/{id}", "Delete a profile."),
    compute_post("taxcalc", "/api/taxcalc/compute", "Stateless tax computation from inputs.", schema::<crate::taxcalc_api::ScenarioBody>).checked::<crate::taxcalc_api::ScenarioBody>(),
    get("taxcalc", "/api/taxcalc/scenarios", "List saved scenarios."),
    post("taxcalc", "/api/taxcalc/scenarios", "Create a scenario.", schema::<crate::taxcalc_api::ScenarioBody>).checked::<crate::taxcalc_api::ScenarioBody>(),
    get("taxcalc", "/api/taxcalc/scenarios/{id}", "Scenario detail."),
    put("taxcalc", "/api/taxcalc/scenarios/{id}", "Update a scenario.", schema::<crate::taxcalc_api::ScenarioBody>).checked::<crate::taxcalc_api::ScenarioBody>(),
    delete("taxcalc", "/api/taxcalc/scenarios/{id}", "Delete a scenario."),
    compute_post_empty("taxcalc", "/api/taxcalc/scenarios/{id}/compute", "Compute a saved scenario."),
    get("taxcalc", "/api/taxcalc/profiles/{id}/losses", "The carried-loss registry of a profile: its rows, the regime's pools, and what each pool carries into the year asked. Query: year (default the current year).").with_query(schema::<crate::taxcalc_api::LossQuery>),
    put("taxcalc", "/api/taxcalc/profiles/{id}/losses/{year}/{pool}", "Record one year's net result in one pool (a pool key from GET /api/taxcalc/profiles/{id}/losses): net (negative for a loss), note. Once a profile has registry rows, compute reads them instead of the hand-typed prior_losses_carried.", schema::<crate::taxcalc_api::LossBody>).checked::<crate::taxcalc_api::LossBody>(),
    delete("taxcalc", "/api/taxcalc/profiles/{id}/losses/{year}/{pool}", "Remove one year's row from a pool."),
    // ── editor ───────────────────────────────────────────────────────────────
    get("editor", "/api/documents", "List documents (tree)."),
    post("editor", "/api/documents", "Create a document.", schema::<crate::documents::CreateBody>).checked::<crate::documents::CreateBody>(),
    get("editor", "/api/documents/{id}", "Document content (rich-text blocks JSON)."),
    patch("editor", "/api/documents/{id}", "Update title/content.", schema::<crate::documents::UpdateBody>).checked::<crate::documents::UpdateBody>(),
    delete("editor", "/api/documents/{id}", "Delete a document."),
    post("editor", "/api/documents/{id}/move", "Move in the tree.", schema::<crate::documents::MoveBody>).checked::<crate::documents::MoveBody>(),
    post("editor", "/api/documents/{id}/flag", "Set or clear a document's colour flag in the tree.", schema::<crate::documents::FlagBody>).checked::<crate::documents::FlagBody>(),
    // Versions: a snapshot taken on purpose, like a commit. Needs versioning on in Settings
    // (refused with a message saying so) and on the document (`versioned` in its GET).
    // The area switch is here without its purge: wiping every version stays in Settings.
    get("editor", "/api/settings/versioning/editor", "Whether editor versioning is on globally (enabled), and usage: versions stored and their size in bytes."),
    post("editor", "/api/settings/versioning/editor", "Switch editor versioning on or off globally. Off keeps every version, hidden until it is switched back on. Each page or database also needs its own switch (/versioning).", schema::<crate::versioning_api::AreaBody>).checked::<crate::versioning_api::AreaBody>(),
    post("editor", "/api/documents/{id}/versioning", "Switch versioning on or off for one page or database. Body: enabled; when switching off, purge=true also deletes its versions (default keeps them). Refused while editor versioning is off in Settings.", schema::<crate::versioning_api::ToggleBody>).checked::<crate::versioning_api::ToggleBody>(),
    get("editor", "/api/documents/{id}/versions", "A page's or database's versions, newest first: id, title, note, created_at (no content), plus current: the latest version id when the document still matches it, else null."),
    post("editor", "/api/documents/{id}/versions", "Save a version of the document as it stands now, like a commit: write the content first with PATCH, then call this with a note saying what changed. Returns the version (id, created_at). A database version includes its columns and rows. Refused unless versioning is on for the document.", schema::<crate::versioning_api::NoteBody>).checked::<crate::versioning_api::NoteBody>(),
    delete("editor", "/api/documents/{id}/versions", "Delete every version of one document. The document itself is untouched."),
    get("editor", "/api/documents/{id}/versions/{vid}", "One version in full: title, content (page JSON or database view config), data (database columns and rows), note, created_at."),
    delete("editor", "/api/documents/{id}/versions/{vid}", "Delete one version."),
    post("editor", "/api/documents/{id}/versions/{vid}/restore", "Put a version back into the document, then save the restored state as a new version (under note).", schema::<crate::versioning_api::RestoreBody>).checked::<crate::versioning_api::RestoreBody>(),
    get("editor", "/api/databases/{id}", "Load an editor database (columns + rows)."),
    post("editor", "/api/databases/{id}/columns", "Add a column.", schema::<crate::databases::AddColumnBody>).checked::<crate::databases::AddColumnBody>(),
    patch("editor", "/api/databases/columns/{col_id}", "Update a column.", schema::<otw_store::databases::ColumnPatch>).checked::<otw_store::databases::ColumnPatch>(),
    delete("editor", "/api/databases/columns/{col_id}", "Delete a column."),
    post("editor", "/api/databases/{id}/rows", "Add a row.", schema::<crate::databases::AddRowBody>).checked::<crate::databases::AddRowBody>(),
    patch("editor", "/api/databases/rows/{row_id}", "Update a row.", schema::<crate::databases::UpdateRowBody>).checked::<crate::databases::UpdateRowBody>(),
    delete("editor", "/api/databases/rows/{row_id}", "Delete a row."),
    post("editor", "/api/databases/rows/{row_id}/move", "Reorder a row.", schema::<crate::databases::MoveRowBody>).checked::<crate::databases::MoveRowBody>(),
    // ── todos ────────────────────────────────────────────────────────────────
    get("todos", "/api/todos", "List todos."),
    post("todos", "/api/todos", "Add a todo.", schema::<otw_store::todos::TodoInput>).checked::<otw_store::todos::TodoInput>(),
    get("todos", "/api/todos/{id}", "Todo detail."),
    patch("todos", "/api/todos/{id}", "Update a todo.", schema::<otw_store::todos::TodoInput>).checked::<otw_store::todos::TodoInput>(),
    delete("todos", "/api/todos/{id}", "Delete a todo."),
    patch("todos", "/api/todos/{id}/done", "Toggle done.", schema::<crate::todos_api::DoneBody>).checked::<crate::todos_api::DoneBody>(),
    // ── goals ────────────────────────────────────────────────────────────────
    get("goals", "/api/goals", "List goals with progress."),
    post("goals", "/api/goals", "Create a goal.", schema::<otw_store::goals::GoalInput>).checked::<otw_store::goals::GoalInput>(),
    get("goals", "/api/goals/{id}", "Goal detail."),
    patch("goals", "/api/goals/{id}", "Update a goal / progress.", schema::<otw_store::goals::GoalInput>).checked::<otw_store::goals::GoalInput>(),
    delete("goals", "/api/goals/{id}", "Delete a goal."),
    post("goals", "/api/goals/{id}/position", "Reorder a goal in the list.", schema::<crate::goals_api::PositionBody>).checked::<crate::goals_api::PositionBody>(),
    // ── remindme ─────────────────────────────────────────────────────────────
    get("remindme", "/api/reminders", "List reminders."),
    post("remindme", "/api/reminders", "Create a reminder (one-shot or recurring).", schema::<otw_store::reminders::ReminderInput>).checked::<otw_store::reminders::ReminderInput>(),
    get("remindme", "/api/reminders/{id}", "Reminder detail."),
    patch("remindme", "/api/reminders/{id}", "Update a reminder.", schema::<otw_store::reminders::ReminderInput>).checked::<otw_store::reminders::ReminderInput>(),
    delete("remindme", "/api/reminders/{id}", "Delete a reminder."),
    get("remindme", "/api/notifications", "In-app notifications.").with_query(schema::<crate::reminders_api::ListNotifQuery>),
    get("remindme", "/api/notifications/unread", "Unread count.").with_query(schema::<crate::reminders_api::UnreadQuery>),
    post_empty("remindme", "/api/notifications/ack-all", "Mark all read."),
    post_empty("remindme", "/api/notifications/{id}/read", "Mark one read."),
    delete("remindme", "/api/notifications/{id}", "Delete one notification."),
    // ── calendar ─────────────────────────────────────────────────────────────
    get("calendar", "/api/calendar/events", "List events. Query: from, to.").with_query(schema::<crate::calendar_api::ListQuery>),
    post("calendar", "/api/calendar/events", "Create an event.", schema::<otw_store::calendar::CalendarEventInput>).checked::<otw_store::calendar::CalendarEventInput>(),
    get("calendar", "/api/calendar/events/{id}", "Event detail."),
    patch("calendar", "/api/calendar/events/{id}", "Update an event.", schema::<otw_store::calendar::CalendarEventInput>).checked::<otw_store::calendar::CalendarEventInput>(),
    delete("calendar", "/api/calendar/events/{id}", "Delete an event."),
    // ── time ─────────────────────────────────────────────────────────────────
    get("time", "/api/time/projects", "List time-tracking projects.").with_query(schema::<crate::time_api::ListQuery>),
    post("time", "/api/time/projects", "Create a project.", schema::<otw_store::time_tracker::ProjectInput>).checked::<otw_store::time_tracker::ProjectInput>(),
    get("time", "/api/time/projects/{id}", "Project detail."),
    patch("time", "/api/time/projects/{id}", "Update a project.", schema::<otw_store::time_tracker::ProjectInput>).checked::<otw_store::time_tracker::ProjectInput>(),
    delete("time", "/api/time/projects/{id}", "Delete a project."),
    post_empty("time", "/api/time/projects/{id}/start", "Start the timer on a project."),
    post_empty("time", "/api/time/projects/{id}/stop", "Stop the timer."),
    get("time", "/api/time/projects/{id}/entries", "List entries for a project.").with_query(schema::<crate::time_api::EntriesQuery>),
    post("time", "/api/time/projects/{id}/entries", "Add a manual entry.", schema::<crate::time_api::CreateEntryBody>).checked::<crate::time_api::CreateEntryBody>(),
    delete("time", "/api/time/entries/{id}", "Delete an entry."),
    post("time", "/api/time/projects/{id}/position", "Reorder a project.", schema::<crate::time_api::PositionBody>).checked::<crate::time_api::PositionBody>(),
    post_empty("time", "/api/time/heartbeat", "Keep the running timer alive (the UI beats while the tab is open)."),
    post_empty("time", "/api/time/revert", "Undo the last start/stop."),
    patch("time", "/api/time/settings", "Update time-tracker settings (hourly cost, rounding…).", schema::<crate::time_api::SettingsBody>).checked::<crate::time_api::SettingsBody>(),
    get("time", "/api/time/state", "Current running timer, if any."),
    get("time", "/api/time/breakdown", "Tracked-time breakdown.").with_query(schema::<otw_store::time_tracker::BreakdownQuery>),
    // ── routines (trader board) ──────────────────────────────────────────────
    get("routines", "/api/trader/board", "Today's trader board: routines + tasks with check state.").with_query(schema::<crate::trader_tasks_api::BoardQuery>),
    get("routines", "/api/trader/routines", "List routine templates with their checklist items."),
    get("routines", "/api/trader/categories", "List routine categories."),
    post("routines", "/api/trader/routines", "Create a routine template.", schema::<crate::trader_tasks_api::CreateRoutineBody>).checked::<crate::trader_tasks_api::CreateRoutineBody>(),
    get("routines", "/api/trader/routines/{id}", "One routine template with its items and schedule."),
    patch("routines", "/api/trader/routines/{id}", "Update a routine. `items` is a full replacement list when present; existing items keep their id so past checks stay attached.", schema::<crate::trader_tasks_api::UpdateRoutineBody>).checked::<crate::trader_tasks_api::UpdateRoutineBody>(),
    delete("routines", "/api/trader/routines/{id}", "Delete a routine and its items."),
    post("routines", "/api/trader/routines/{id}/duplicate", "Copy a routine (optionally under a new name).", schema::<crate::trader_tasks_api::DuplicateBody>).checked::<crate::trader_tasks_api::DuplicateBody>(),
    post("routines", "/api/trader/routines/reorder", "Reorder the routine list.", schema::<crate::trader_tasks_api::ReorderBody>).checked::<crate::trader_tasks_api::ReorderBody>(),
    post("routines", "/api/trader/categories", "Create a routine category.", schema::<crate::trader_tasks_api::CategoryBody>).checked::<crate::trader_tasks_api::CategoryBody>(),
    patch("routines", "/api/trader/categories/{id}", "Update a category.", schema::<crate::trader_tasks_api::CategoryPatch>).checked::<crate::trader_tasks_api::CategoryPatch>(),
    delete("routines", "/api/trader/categories/{id}", "Delete a category (its routines stay, uncategorized)."),
    post("routines", "/api/trader/items/{id}/check", "Check/uncheck a routine item today.", schema::<crate::trader_tasks_api::CheckBody>).checked::<crate::trader_tasks_api::CheckBody>(),
    get("routines", "/api/trader/marks", "Consistency day marks. Query: from, to.").with_query(schema::<crate::trader_tasks_api::MarksQuery>),
    put("routines", "/api/trader/marks", "Mark a day full|action, or null to clear.", schema::<crate::trader_tasks_api::SetMarkBody>).checked::<crate::trader_tasks_api::SetMarkBody>(),
    post("routines", "/api/trader/tasks", "Add a one-off task.", schema::<crate::trader_tasks_api::AddTaskBody>).checked::<crate::trader_tasks_api::AddTaskBody>(),
    patch("routines", "/api/trader/tasks/{id}", "Update a task.", schema::<crate::trader_tasks_api::UpdateTaskBody>).checked::<crate::trader_tasks_api::UpdateTaskBody>(),
    delete("routines", "/api/trader/tasks/{id}", "Delete a task."),
    // ── mindset ──────────────────────────────────────────────────────────────
    get("mindset", "/api/mindset/day", "Today's check-in templates, prompts + entries. Query: date.").with_query(schema::<crate::mindset_api::DayQuery>),
    put("mindset", "/api/mindset/entries", "Save a check-in for a template/date.", schema::<crate::mindset_api::SaveEntryBody>).checked::<crate::mindset_api::SaveEntryBody>(),
    get("mindset", "/api/mindset/history", "Past entries. Query: from/to (YYYY-MM-DD) or limit.").with_query(schema::<crate::mindset_api::HistoryQuery>),
    get("mindset", "/api/mindset/marks", "Consistency day marks. Query: from, to.").with_query(schema::<crate::mindset_api::MarksQuery>),
    put("mindset", "/api/mindset/marks", "Mark a day full|action, or null to clear.", schema::<crate::mindset_api::SetMarkBody>).checked::<crate::mindset_api::SetMarkBody>(),
    put("mindset", "/api/mindset/notes", "Save the day's free note (ProseMirror JSON doc), or null to delete it.", schema::<crate::mindset_api::SaveNoteBody>).checked::<crate::mindset_api::SaveNoteBody>(),
    delete_body("mindset", "/api/mindset/entries", "Delete a saved check-in. Body names the target: date, plus template_id or phase.", schema::<crate::mindset_api::DeleteEntryBody>).checked::<crate::mindset_api::DeleteEntryBody>(),
    get("mindset", "/api/mindset/templates", "List check-in templates with their prompts."),
    post("mindset", "/api/mindset/templates", "Create a check-in template.", schema::<crate::mindset_api::CreateTemplateBody>).checked::<crate::mindset_api::CreateTemplateBody>(),
    delete("mindset", "/api/mindset/templates", "Delete EVERY template (and with them their prompts). Destructive: confirm with the user first."),
    post_empty("mindset", "/api/mindset/templates/reset", "Restore the built-in starter templates."),
    get("mindset", "/api/mindset/templates/{id}", "One template with its prompts."),
    patch("mindset", "/api/mindset/templates/{id}", "Update a template. `prompts` is a full replacement list when present; entries keep their id so past answers stay attached.", schema::<crate::mindset_api::UpdateTemplateBody>).checked::<crate::mindset_api::UpdateTemplateBody>(),
    delete("mindset", "/api/mindset/templates/{id}", "Delete one template."),
    post("mindset", "/api/mindset/templates/{id}/duplicate", "Copy a template (optionally under a new name).", schema::<crate::mindset_api::DuplicateBody>).checked::<crate::mindset_api::DuplicateBody>(),
    get("mindset", "/api/mindset/categories", "List check-in categories."),
    post("mindset", "/api/mindset/categories", "Create a check-in category.", schema::<crate::mindset_api::CategoryBody>).checked::<crate::mindset_api::CategoryBody>(),
    patch("mindset", "/api/mindset/categories/{id}", "Update a category.", schema::<crate::mindset_api::CategoryPatch>).checked::<crate::mindset_api::CategoryPatch>(),
    delete("mindset", "/api/mindset/categories/{id}", "Delete a category (its templates stay, uncategorized)."),
    get("mindset", "/api/mindset/prompts", "List prompts."),
    post("mindset", "/api/mindset/prompts", "Add a prompt.", schema::<crate::mindset_api::AddPromptBody>).checked::<crate::mindset_api::AddPromptBody>(),
    patch("mindset", "/api/mindset/prompts/{id}", "Update a prompt.", schema::<crate::mindset_api::UpdatePromptBody>).checked::<crate::mindset_api::UpdatePromptBody>(),
    delete("mindset", "/api/mindset/prompts/{id}", "Delete a prompt."),
    // ── news ─────────────────────────────────────────────────────────────────
    get("news", "/api/feeds", "List configured feeds."),
    post("news", "/api/feeds", "Add a feed.", schema::<crate::feeds_api::CreateFeed>).checked::<crate::feeds_api::CreateFeed>(),
    get("news", "/api/feeds/{id}", "Feed detail."),
    patch("news", "/api/feeds/{id}", "Update a feed.", schema::<otw_store::feeds::FeedPatch>).checked::<otw_store::feeds::FeedPatch>(),
    delete("news", "/api/feeds/{id}", "Delete a feed."),
    post_empty("news", "/api/feeds/{id}/refresh", "Poll one feed now."),
    post_empty("news", "/api/feeds/refresh-all", "Poll all feeds now."),
    get("news", "/api/feed-items", "Aggregated items. Query: q (text search), feed_id, dashboard_id, source_names (comma-separated), source_type, since, until, limit; page with before_key + before_id echoed from the last item. source_names and source_type compare case-insensitively; their values come from GET /api/feed-sources.").with_query(schema::<crate::feeds_api::ItemQuery>),
    get("news", "/api/feed-sources", "The source names and source types seen in stored items: the values feed-items filters on."),
    get("news", "/api/feeds/quotas", "Per-feed request quota usage."),
    get("news", "/api/feed-dashboards", "List feed dashboards (named subsets of the feeds, one of them the default)."),
    post("news", "/api/feed-dashboards", "Create a dashboard.", schema::<crate::feeds_api::CreateDashboard>).checked::<crate::feeds_api::CreateDashboard>(),
    get("news", "/api/feed-dashboards/{id}", "One dashboard with its items."),
    patch("news", "/api/feed-dashboards/{id}", "Update a dashboard (name, favorite, position, started).", schema::<otw_store::feeds::DashboardPatch>).checked::<otw_store::feeds::DashboardPatch>(),
    delete("news", "/api/feed-dashboards/{id}", "Delete a dashboard (its feeds stay)."),
    post_empty("news", "/api/feed-dashboards/{id}/default", "Make it the dashboard the module opens on."),
    post_empty("news", "/api/feed-dashboards/{id}/refresh", "Poll every feed of this dashboard now."),
    get("news", "/api/feed-dashboards/{id}/sources", "Feeds on this dashboard."),
    post("news", "/api/feed-dashboards/{id}/sources", "Add a feed to the dashboard.", schema::<crate::feeds_api::AddSource>).checked::<crate::feeds_api::AddSource>(),
    delete("news", "/api/feed-dashboards/{id}/sources/{feed_id}", "Remove a feed from the dashboard."),
    // ── resources ────────────────────────────────────────────────────────────
    get("resources", "/api/resources", "List saved resources (links/notes)."),
    post("resources", "/api/resources", "Add a resource.", schema::<otw_store::resources::ResourceInput>).checked::<otw_store::resources::ResourceInput>(),
    patch("resources", "/api/resources/{id}", "Update a resource.", schema::<otw_store::resources::ResourceInput>).checked::<otw_store::resources::ResourceInput>(),
    delete("resources", "/api/resources/{id}", "Delete a resource."),
    get("resources", "/api/resources/categories", "List resource categories."),
    post("resources", "/api/resources/categories", "Add a category.", schema::<otw_store::resources::CategoryInput>).checked::<otw_store::resources::CategoryInput>(),
    patch("resources", "/api/resources/categories/{id}", "Update a category.", schema::<otw_store::resources::CategoryInput>).checked::<otw_store::resources::CategoryInput>(),
    delete("resources", "/api/resources/categories/{id}", "Delete a category."),
    // ── prompt-store ─────────────────────────────────────────────────────────
    get("prompt-store", "/api/prompts", "List saved prompts (name, body, tags)."),
    post("prompt-store", "/api/prompts", "Create a prompt.", schema::<otw_store::prompts::PromptInput>).checked::<otw_store::prompts::PromptInput>(),
    get("prompt-store", "/api/prompts/{id}", "Get one prompt."),
    patch("prompt-store", "/api/prompts/{id}", "Edit a prompt. Every save appends a version; nothing is overwritten in place.", schema::<otw_store::prompts::PromptInput>).checked::<otw_store::prompts::PromptInput>(),
    delete("prompt-store", "/api/prompts/{id}", "Delete a prompt and its version history."),
    get("prompt-store", "/api/prompts/tags", "Every tag in use, for filtering."),
    get("prompt-store", "/api/prompts/{id}/versions", "Version history of a prompt, newest first."),
    post("prompt-store", "/api/prompts/{id}/rollback", "Restore an old version. It is appended as a new version, so the history stays append-only.", schema::<crate::prompts_api::RollbackBody>).checked::<crate::prompts_api::RollbackBody>(),
    post_empty("prompt-store", "/api/prompts/{id}/duplicate", "Copy a prompt."),
    patch("prompt-store", "/api/prompts/{id}/vote", "Set the thumbs up/down flag the quick filter reads.", schema::<crate::prompts_api::VoteBody>).checked::<crate::prompts_api::VoteBody>(),
    // ── mailbox ──────────────────────────────────────────────────────────────
    // Read-only over stored mail, plus the curated newsletter store. Account
    // management, settings, attachments and unsubscribe stay out: they handle
    // credentials or reach the network on the user's behalf.
    get("mailbox", "/api/mailbox/senders", "List mail senders with category, status and unread counts."),
    get("mailbox", "/api/mailbox/messages", "List stored mail. Query: sender_id, account_id, category (news|newsletter|broker|other|all, case-insensitive), q, unread, starred, archived, limit, offset.").with_query(schema::<otw_store::mailbox::MessageQuery>),
    get("mailbox", "/api/mailbox/messages/{id}", "Read one message (sanitised body + attachment list).").with_query(schema::<crate::mailbox_api::ImagesQuery>),
    patch("mailbox", "/api/mailbox/senders/{id}", "Rename, re-categorize, mute or unmute a sender. Deleting one is not exposed: the messages cascade with it. category: news|newsletter|broker|other.", schema::<otw_store::mailbox::SenderPatch>).checked::<otw_store::mailbox::SenderPatch>(),
    patch("mailbox", "/api/mailbox/messages/{id}", "Set read / starred / archived on one message. Local state only: no IMAP flag is ever written (the connection is read-only).", schema::<otw_store::mailbox::MessagePatch>).checked::<otw_store::mailbox::MessagePatch>(),
    delete("mailbox", "/api/mailbox/messages/{id}", "Delete a stored message locally (the mail stays on the server)."),
    post("mailbox", "/api/mailbox/messages/read-all", "Mark every stored message read, or just one sender's with sender_id.", schema::<crate::mailbox_api::ReadAllBody>).checked::<crate::mailbox_api::ReadAllBody>(),
    post("mailbox", "/api/mailbox/messages/{id}/remind", "Raise a reminder about this message at a given time.", schema::<crate::mailbox_api::RemindBody>).checked::<crate::mailbox_api::RemindBody>(),
    get("mailbox", "/api/mailbox/links", "List the curated newsletter store."),
    post("mailbox", "/api/mailbox/links", "Add a newsletter to the store.", schema::<otw_store::mailbox::StoreLinkInput>).checked::<otw_store::mailbox::StoreLinkInput>(),
    patch("mailbox", "/api/mailbox/links/{id}", "Edit a store entry.", schema::<otw_store::mailbox::StoreLinkPatch>).checked::<otw_store::mailbox::StoreLinkPatch>(),
    delete("mailbox", "/api/mailbox/links/{id}", "Remove a store entry."),

    // ── automator ────────────────────────────────────────────────────────────
    // A graph written here is a PROPOSAL: it is stored as the workflow's draft and the editor
    // shows it until `/adopt`. Run, adopt, rollback and an active schedule are refused by
    // `automator_api` on a workflow that carries an access token, reads a vault secret or
    // reaches the local network; attaching a token stays out of reach (PATCH refuses it).
    get("automator", "/api/automator/workflows", "List workflows with their schedules and last run."),
    get("automator", "/api/automator/workflows/{id}", "One workflow: its graph, its draft (an unadopted proposal), its schedules and recent runs. Read this before editing: the graph you save replaces the draft wholesale."),
    get("automator", "/api/automator/workflows/{id}/versions", "Revision history of a workflow's graph."),
    post("automator", "/api/automator/workflows", "Create an empty workflow, then fill it with PUT /api/automator/workflows/{id}. The reply's `editor` is the page that opens it: give it to the user as a link.", schema::<crate::automator_api::CreateInput>).checked::<crate::automator_api::CreateInput>(),
    patch("automator", "/api/automator/workflows/{id}", "Rename a workflow or edit its description, favorite, enabled flag and run limit. `mcp_token_id` is refused here: a workflow's access token is attached by its owner, in the editor.", schema::<crate::automator_api::PatchInput>).checked::<crate::automator_api::PatchInput>(),
    put("automator", "/api/automator/workflows/{id}", "Save a graph as the workflow's DRAFT (it does not become the running graph until POST /api/automator/workflows/{id}/adopt or the user saves it in the editor). The reply's `editor` is the page that opens the draft: give it to the user as a link. An invalid graph is refused with the reason, so fix and re-save. Read GET /api/automator/catalog first for the block kinds and the endpoints an `api` block may call. `repoint_schedules` and `draft` in the body are ignored here.", schema::<crate::automator_api::SaveInput>).checked::<crate::automator_api::SaveInput>(),
    post("automator", "/api/automator/workflows/{id}/adopt", "Make the workflow's draft the graph that runs (a new revision). Body optional: repoint_schedules also moves pinned schedules to it. Refused when the draft is not a valid graph, and when the workflow carries an access token, reads a vault secret or reaches the local network: the user adopts that one from the editor link.", schema::<crate::automator_api::AdoptInput>).checked::<crate::automator_api::AdoptInput>(),
    post("automator", "/api/automator/workflows/{id}/run", "Start a live run of the workflow's current graph (not its draft: adopt it first). Body optional: input, readable from a block as {{input.<key>}}. Returns the run; follow it with GET /api/automator/runs/{id}. Refused (409) while a run is in flight, and refused (403) on a workflow that carries an access token, reads a vault secret or reaches the local network.", schema::<crate::automator_api::RunInput>).checked::<crate::automator_api::RunInput>(),
    post_empty("automator", "/api/automator/runs/{id}/cancel", "Stop a run in flight; the engine stops between blocks."),
    post("automator", "/api/automator/workflows/{id}/rollback", "Restore an earlier revision as a new revision (history is kept). version_id from GET /api/automator/workflows/{id}/versions. Same refusal as run when the restored graph or the workflow is privileged.", schema::<crate::automator_api::RollbackInput>).checked::<crate::automator_api::RollbackInput>(),
    delete("automator", "/api/automator/workflows/{id}", "Delete a workflow with its schedules, revisions and run history."),
    get("automator", "/api/automator/schedules", "List schedules, all or one workflow's (query workflow), with next_run_at.").with_query(schema::<crate::automator_api::ScheduleQuery>),
    post("automator", "/api/automator/schedules", "Create a schedule. kind: interval (every_minutes) | daily (at_hour, at_minute) | weekly (weekdays mask Mon=1..Sun=64, at_hour, at_minute) | monthly (day_of_month, at_hour, at_minute) | once (run_at). A rule with no next occurrence is refused. An active schedule is refused on a workflow that carries an access token, reads a vault secret or reaches the local network.", schema::<crate::automator_api::ScheduleBody>).checked::<crate::automator_api::ScheduleBody>(),
    patch("automator", "/api/automator/schedules/{id}", "Edit a schedule: absent keeps a field, null clears it. active:false pauses it (always allowed); keeping it active follows the same refusal as create.", schema::<crate::automator_api::ScheduleBody>).checked::<crate::automator_api::ScheduleBody>(),
    delete("automator", "/api/automator/schedules/{id}", "Delete a schedule."),
    get("automator", "/api/automator/agenda", "Upcoming occurrences of the active schedules in a window. Query: from, to (RFC3339, at most 400 days apart), workflow.").with_query(schema::<crate::automator_api::AgendaQuery>),
    compute_post("automator", "/api/automator/workflows/{id}/test", "Test-run the workflow's draft (its graph if there is no draft) and return the whole trace, block by block. Notifications and external calls are forced off and an `api` block has no envelope, so nothing leaves the machine and nothing is written: this checks the topology, the expressions and the transforms. Refused on a workflow that already carries an access token, which its owner tests from its own page.", schema::<crate::automator_api::TestInput>).checked::<crate::automator_api::TestInput>(),
    get("automator", "/api/automator/catalog", "The block palette: the block kinds, the operations a `transform` and an `if` accept, and every app endpoint an `api` block may call. Read it before composing a graph."),
    get("automator", "/api/automator/catalog/schema", "Request-body JSON Schema of ONE endpoint an `api` block would call. Query: method and path, both REQUIRED (e.g. method=POST&path=/api/reminders).").with_query(schema::<crate::automator_api::SchemaQuery>),
    get("automator", "/api/automator/timezones", "IANA time zone names a schedule accepts."),
    get("automator", "/api/automator/runs", "Run history. Query: workflow (id), status (queued|running|ok|failed|cancelled|timeout), limit.").with_query(schema::<crate::automator_api::RunsQuery>),
    get("automator", "/api/automator/runs/{id}", "One run with its per-block trace: request, output, status and timing."),

    // ── fundamentals ─────────────────────────────────────────────────────────
    // Reads only what is stored. Lookups, refreshes, follows and opening a company all
    // spend the user's provider quota and stay out.
    get("fundamentals", "/api/fundamentals/series", "Stored macro series: id, provider, code, title, category, unit, frequency, last value, previous value, last period start (ms) and refresh status."),
    get("fundamentals", "/api/fundamentals/series/{id}", "One stored series (same fields as the list)."),
    get("fundamentals", "/api/fundamentals/series/{id}/observations", "A series' observations as [[period_start_ms, value]], oldest first. A row is a period, keyed by its start. Query: from, to (YYYY-MM-DD, to exclusive). Transforms (YoY, index) are yours to compute.").with_query(schema::<crate::fundamentals_api::ObsQuery>).with_chart(r#"{"type":"line","path":"/api/fundamentals/series/{id}/observations","x":"observations.0","y":["observations.1"],"x_type":"time"}"#),
    get("fundamentals", "/api/fundamentals/sources", "Every fundamentals provider, the data families it serves and whether a connector for it is granted to the module."),
    get("fundamentals", "/api/fundamentals/companies", "Stored companies (ticker, name, sector, followed, status, opened: last opened in ms)."),
    get("fundamentals", "/api/fundamentals/etfs", "ETFs the user opened: ticker, fund name, followed, opened (last opened in ms). Their data is GET /api/fundamentals/data/etf?subject=TICKER."),
    get("fundamentals", "/api/fundamentals/companies/{ticker}", "A stored company's profile and key metrics (market cap, P/E, margins, growth...) computed from its statements and the latest close."),
    get("fundamentals", "/api/fundamentals/companies/{ticker}/statements", "Income, balance sheet or cash flow statements from SEC XBRL filings, standardised line keys with the as-reported tag of each. Query: kind (REQUIRED: income|balance|cashflow), freq (annual|quarterly).").with_query(schema::<crate::fundamentals_api::StatementsQuery>),
    get("fundamentals", "/api/fundamentals/companies/{ticker}/documents", "A company's stored filings and transcripts, newest first. Query: form (10-K, 10-Q, 8-K, 4, transcript...; case-insensitive, dash optional: 10k = 10-K), limit.").with_query(schema::<crate::fundamentals_api::DocQuery>),
    get("fundamentals", "/api/fundamentals/companies/{ticker}/insiders", "Form 4 insider transactions: date, insider, role, SEC code and type, shares, price, value, shares owned after."),
    get("fundamentals", "/api/fundamentals/companies/{ticker}/view/{view}", "Stored datasets joined with the statements for one Company tab. view: earnings | capital | ownership | peers | ratings."),
    get("fundamentals", "/api/fundamentals/documents", "Stored filings and transcripts across companies. Query: q (full-text search over titles and fetched bodies), form (case-insensitive, dash optional: 10k = 10-K), limit.").with_query(schema::<crate::fundamentals_api::DocQuery>),
    get("fundamentals", "/api/fundamentals/documents/{id}", "One document with its transcript turns (speaker, role, prepared remarks or Q&A, text) when fetched."),
    get("fundamentals", "/api/fundamentals/datasets", "Every snapshot dataset (estimates, earnings, holders, congress, lobbying...) with the providers that can fill it and which are connected."),
    get("fundamentals", "/api/fundamentals/data/{dataset}", "The stored snapshot of one dataset for one subject, or null: provider, fetch time, whether it is stale, and the data. Query: subject (a ticker; `_` for calendar, central_banks and the latest congress trades). provider and force belong to the refresh route; this read ignores them. `status` says stored, never_fetched, or unknown_subject (nothing was ever stored about it, often a typo), with a `hint`.").with_query(schema::<crate::fundamentals_api::DataQuery>),
    get("fundamentals", "/api/fundamentals/calendar", "Stored market calendar: upcoming earnings, IPOs, corporate actions and central-bank decisions."),

    // ── dashboard ────────────────────────────────────────────────────────────
    // The saved document, read only: it is client-owned with no schema to publish, like the
    // chart's layout, and an agent writing one would rewrite the sidebar with it.
    get("dashboard", "/api/dashboard/layout", "The dashboard document: pages [{id, name, description, tag, layout {cols, items}}], favoriteIds (the favourites bar, the first opens by default), rail (the sidebar's arrangement), activePageId. null while the user never customized it."),
    // ── search ───────────────────────────────────────────────────────────────
    get("search", "/api/search", search_desc()).with_query(schema::<crate::search_api::Params>),
    get("search", "/api/vocab", "Every closed vocabulary the API enforces: field name, canonical values, and the aliases accepted for them. Values are read case-insensitively; anything else is a 400 listing them."),
    get("search", "/api/vocab/{field}", "The valid values (and accepted aliases) of one enum-like field, e.g. /api/vocab/asset_class. 404 lists the known fields."),

    // ── community-docs ───────────────────────────────────────────────────────
    get("community-docs", "/api/community-docs", "List community docs."),
    get("community-docs", "/api/community-docs/{slug}", "Read one doc."),
    get("community-docs", "/api/community-docs/favorites", "List favorites."),
    put("community-docs", "/api/community-docs/{slug}/favorite", "Set/unset favorite.", schema::<crate::community_docs_api::FavoriteBody>).checked::<crate::community_docs_api::FavoriteBody>(),
    post_empty("community-docs", "/api/community-docs/refresh", "Refresh the catalog from the website."),

    // ── lab ──────────────────────────────────────────────────────────────────
    // An external agent connected here can drive a study end to end: file it, attach
    // universes, run catalog actions (each one an existing Quant endpoint), make tables,
    // link objects, keep text pieces, read the graph and write the report. Deliberately out:
    // - every `/api/lab/sandbox/*` route and `POST /api/lab/studies/{id}/code`: code
    //   execution is started from the app only, never by a caller of this gateway;
    // - starting, pausing, resuming, stopping and messaging an in-app agent run, and the
    //   study's agent settings: same reason the in-app agent is out, it holds provider keys
    //   and would reach this gateway back. Its runs are readable here (list, one, events,
    //   usage), never driven;
    // - `POST /api/lab/studies/{id}/pieces/fetch`: it fetches a URL of the caller's choosing,
    //   same reason as the link-preview fetcher;
    // - the piece upload (multipart), `GET /api/lab/pieces/{id}/raw`,
    //   `GET /api/lab/studies/{id}/report/figures` (the points the page draws),
    //   `GET /api/lab/studies/{id}/report/export` and `GET /api/lab/run-groups/{group_id}/export`
    //   (a CSV download): binary bodies or files (see the module note);
    // - `GET /api/lab/agent/stream`: an SSE stream.
    // Deleting an agent run is out with the rest of the agent's driving. Piece names, web
    // sources, graph labels and agent events carry outside text: see [`UNTRUSTED_PATHS`].
    get("lab", "/api/lab/folders", "Study folders (tree by parent_id), each with name and sort."),
    post("lab", "/api/lab/folders", "Create a folder: name (required), parent_id (null = root).", schema::<crate::lab_api::FolderBody>).checked::<crate::lab_api::FolderBody>(),
    patch("lab", "/api/lab/folders/{id}", "Rename, move (parent_id, null = root, never inside itself) or reorder (sort) a folder.", schema::<crate::lab_api::FolderPatch>).checked::<crate::lab_api::FolderPatch>(),
    delete("lab", "/api/lab/folders/{id}", "Delete a folder: its sub-folders and studies move up to its parent, nothing else goes."),
    get("lab", "/api/lab/studies", "Studies, last activity first, each with code, question, context, folder, tags, status, universe_ids and agent_status. Query: status (active by default, archived or all), folder_id, tag, q (text in title, code or question).").with_query(schema::<crate::lab_api::StudyQuery>),
    post("lab", "/api/lab/studies", "Create a study: title (required), question, context, folder_id, tags, template_id (GET /api/lab/templates). It gets a unique code and its Editor folder Lab/<code>; attach universes with PATCH.", schema::<crate::lab_api::StudyBody>).checked::<crate::lab_api::StudyBody>(),
    get("lab", "/api/lab/studies/{id}", "One study."),
    patch("lab", "/api/lab/studies/{id}", "Edit a study: title, question, context, folder_id (null = root), tags (whole list), status active|archived, universe_ids (whole ordered list, each must exist), run_scope ({from, until, filters {timezone, tz_offset_min, weekdays, sessions, include_dates, exclude_dates}}: every run is narrowed to that window, a bound left empty is the universe's; the rules gate a backtest's entries and remove the other bars from every other action; {} removes it). The code never changes.", schema::<crate::lab_api::StudyPatchBody>).checked::<crate::lab_api::StudyPatchBody>(),
    delete("lab", "/api/lab/studies/{id}", "Delete a study with its runs, links and pieces. Query: delete_tables (true also deletes its Editor folder and the tables in it), delete_temporary (true also deletes the objects it created in other modules).").with_query(schema::<crate::lab_api::DeleteQuery>),
    post_empty("lab", "/api/lab/studies/{id}/duplicate", "Copy a study's question, context, tags, folder, universes and template into a new study titled with a (copy) suffix (no runs, its own code and Editor folder)."),
    get("lab", "/api/lab/tags", "The tags in use across studies, sorted."),
    get("lab", "/api/lab/universes", "Universes: ordered sets of instruments (provider, asset_type, ticker, timeframe) with the widest window they hold (date_from, date_until). Each item carries dataset_id (null until downloaded), what Hist Data stores (range_from, range_to, bar_count) and state ready|to_download|downloading|error (with error); ready is true when every item is."),
    post("lab", "/api/lab/universes", "Create a universe: name (required), description, items ({connector_id or provider, asset_type, ticker, timeframe}, the symbol exactly as the provider lists it), dataset_ids (stored Hist Data datasets added after items), date_from and date_until (a day or RFC 3339; no end = up to now). Nothing is downloaded until it is prepared.", schema::<crate::lab_api::UniverseBody>).checked::<crate::lab_api::UniverseBody>(),
    get("lab", "/api/lab/universes/{id}", "One universe with its items and their state."),
    patch("lab", "/api/lab/universes/{id}", "Edit a universe: name, description, items and dataset_ids (together the whole ordered list), date_from, date_until (an empty text removes the bound).", schema::<crate::lab_api::UniversePatch>).checked::<crate::lab_api::UniversePatch>(),
    post_empty("lab", "/api/lab/universes/{id}/duplicate", "Copy a universe (instruments and window) under its name with a (copy) suffix, attached to no study."),
    post_empty("lab", "/api/lab/universes/{id}/prepare", "Queue the Hist Data downloads a universe still needs (only the part of its window each dataset does not hold) and answer the universe with queued (jobs) and errors. Read the universe again until no item is downloading before running on it."),
    delete("lab", "/api/lab/universes/{id}", "Delete a universe; the studies it was attached to lose it."),
    post("lab", "/api/lab/studies/{id}/universes/from-datasets", "Make a universe of these datasets and attach it to the study: name, dataset_ids (Hist Data catalog ids, in order). Answers the universe.", schema::<crate::lab_api::FromDatasetsBody>).checked::<crate::lab_api::FromDatasetsBody>(),
    get("lab", "/api/lab/actions", "The action catalog: id, family (quant, proba, discover, signals, ideas, fundamentals), arity (none, one, two, many datasets; min_datasets), params (key, label, help, type number|integer|string|bool|enum|list|int_list|date|ref|object|form, unit percent|bars|periods (a percent is typed as a percent: 2 = 2 %), required, default, options with option_labels, ref strategy|signal|universe|series|ticker (an id or the exact name), max_items for an int_list, when {key, in}, and for a form its discriminator and variants {id, label, fields}) and view (the figures, charts and tables of the result, as paths into it; key marks the key figures). Quant and proba actions run one Quant endpoint; the others are computed by the Lab over the Quant functions and the Scanner, Backtest and Fundamentals modules."),
    get("lab", "/api/lab/templates", "Study templates: id, title, question, suggested_actions, agent goal, and what a study from it needs (one dataset, a universe, a ticker or none)."),
    get("lab", "/api/lab/studies/{id}/runs", "A study's runs, newest first, without their results: action_id, actor (user, agent, subagent), dataset_ids, params, status, error, timings, group_id (a batch). Query: group_id answers that batch's comparison instead.").with_query(schema::<crate::lab_api::RunsQuery>),
    post("lab", "/api/lab/studies/{id}/runs", "Run one catalog action now and get the finished run with its result: action_id (GET /api/lab/actions), dataset_ids (as many as its arity), params (keys of the action, a dotted key names a nested field, dates YYYY-MM-DD or RFC 3339). A refusal before the start records nothing; an archived study is refused.", schema::<crate::lab_api::RunBody>).checked::<crate::lab_api::RunBody>(),
    post("lab", "/api/lab/studies/{id}/runs/batch", "Run one action of arity one over several datasets, or over a universe's (universe_id, attached to the study; refused until every instrument is downloaded, see its prepare route), one run each, same params, all in one group, and get {group_id, runs (without results), comparison {action_id, intraday, columns (every figure of the action, default marks the key ones; an event study adds columns per horizon), rows {dataset_id, label, run_id, status, verdict, values}}, table_id}. A dataset that fails gives an error run; the batch still answers. table_title also saves the comparison as a study table.", schema::<crate::lab_api::BatchBody>).checked::<crate::lab_api::BatchBody>(),
    get("lab", "/api/lab/run-groups/{group_id}", "A batch's comparison, recomputed from its stored results: columns and one row per run, and table_id, the study table saved from it (null when none)."),
    post("lab", "/api/lab/run-groups/{group_id}/table", "Save a batch's comparison as a study table, once (a batch that has its table is a 409): title. Values rounded, a percent column in percent with (%) in its title. Answers {table_id}.", schema::<crate::lab_api::GroupTableBody>).checked::<crate::lab_api::GroupTableBody>(),
    get("lab", "/api/lab/runs/{id}", "One run with its stored result (a Quant endpoint's answer as it was, or the Lab's own computation)."),
    delete("lab", "/api/lab/runs/{id}", "Delete a run row. What it created stays; clean temporary objects first with POST /api/lab/studies/{id}/cleanup."),
    get("lab", "/api/lab/studies/{id}/tables", "The study's tables: Editor databases in its Editor folder (id, title, updated_at). Rows and columns are read and written through the Editor's database routes."),
    post("lab", "/api/lab/studies/{id}/tables", "Create an empty table (an Editor database in the study's folder), linked to the study: title (required). Add columns and rows through the Editor's database routes.", schema::<crate::lab_api::TableBody>).checked::<crate::lab_api::TableBody>(),
    get("lab", "/api/lab/link-kinds", "The object types a study can link: module, kind, and whether the Lab may delete or rename one."),
    get("lab", "/api/lab/studies/{id}/links", "Objects of other modules the study created (temporary) or consulted, each with its current name, broken when it no longer exists, and the page that opens it. Query: temporary (true or false narrows to one side).").with_query(schema::<crate::lab_links_api::LinksQuery>),
    post("lab", "/api/lab/studies/{id}/links", "Link an existing object: module, kind (GET /api/lab/link-kinds), object_id, temporary (only a kind the Lab may delete). Idempotent; never renames the object.", schema::<crate::lab_links_api::LinkBody>).checked::<crate::lab_links_api::LinkBody>(),
    delete("lab", "/api/lab/links/{id}", "Remove a link. Query: delete_object (true also deletes a temporary object in its module; refused for an object the study only consulted).").with_query(schema::<crate::lab_links_api::DeleteLinkQuery>),
    post_empty("lab", "/api/lab/links/{id}/promote", "Make a temporary object the user's: no longer temporary, its lab:<code>/ name prefix dropped in its module."),
    post("lab", "/api/lab/studies/{id}/cleanup", "Delete every temporary object of the study (or of one run: run_id) with its link. Answers deleted and the ones a module refused. Objects the study only consulted are never touched.", schema::<crate::lab_links_api::CleanupBody>).checked::<crate::lab_links_api::CleanupBody>(),
    get("lab", "/api/lab/studies/{id}/pieces", "The study's files, newest first: name, kind (upload, web, export, script), sniffed mime, size, source_url for a download. The bytes are not served here."),
    post("lab", "/api/lab/studies/{id}/pieces/text", "Save text as a piece of the study: name (with its extension: csv, json, md, txt), content.", schema::<crate::lab_pieces_api::TextBody>).checked::<crate::lab_pieces_api::TextBody>(),
    delete("lab", "/api/lab/pieces/{id}", "Delete a piece and its bytes."),
    get("lab", "/api/lab/studies/{id}/graph", "The study as a graph, computed on read: nodes {id, type study|agent_run|subagent|action_run|code_run|table|piece|web_source|object|dataset|report, lane input|study|run|subrun|output|report, label, status, at, ref {kind, id}, url, temporary, broken} ordered by at, edges {from, to, kind spawned|produced|used}, truncated when only the newest 1000 nodes are kept."),
    get("lab", "/api/lab/studies/{id}/report", "The study's report (its Editor page Report) as markdown: doc_id (null while there is none), markdown, updated_at. Citations in it: [run:<id>], [piece:<id>], [table:<id>], [group:<id>] (a batch). A fenced block of language chart is a figure read from a run, a batch, a table or a piece."),
    put("lab", "/api/lab/studies/{id}/report", "Replace the study's report with markdown (the page is made when missing). Cite each figure's source as [run:<id>], [piece:<id>] or [table:<id>]. A fenced block of language chart holding JSON draws stored data: {run, chart}, {group, y}, {table or piece, kind, x, y, title}.", schema::<crate::lab_report_api::ReportBody>).checked::<crate::lab_report_api::ReportBody>(),
    post_empty("lab", "/api/lab/studies/{id}/report/build", "Write the default report from what the study stores: question, context, universes, one section per finished run with its action's key figures and one citation, a comparison table per batch ([group:<id>]), the failed runs in one list, code runs summarised, tables and pieces. Computes nothing. A report with content is a 409. Query: overwrite (true replaces it).").with_query(schema::<crate::lab_report_api::BuildQuery>),
    get("lab", "/api/lab/studies/{id}/agent/runs", "The study's in-app agent runs (main runs, newest first): goal, status, rounds, model, usage (the run's own), usage_total (with its sub-agents), children (sub-agents), result, error. Read only on this gateway."),
    get("lab", "/api/lab/agent-runs/{id}", "One in-app agent run (a main run or a sub-agent) with its sub-agents, usage and usage_total."),
    get("lab", "/api/lab/agent-runs/{id}/events", "The stored events of a run's whole tree, oldest first: turns, tool calls with their results, tables, pieces, links, notes, status. Query: after (an event id), limit (at most 500), run (only the events of one run of the tree, a sub-agent on its own).").with_query(schema::<crate::lab_agent_api::EventsQuery>),
    get("lab", "/api/lab/studies/{id}/agent/usage", "What the study's agent runs cost: total, by_run, by_model, by_role (main, subagent, summary)."),
]);

/// True when `path` (no query string) matches the `/`-segmented template, where a
/// `{param}` segment matches any single non-empty segment.
pub fn path_matches(template: &str, path: &str) -> bool {
    let t: Vec<&str> = template.split('/').collect();
    let p: Vec<&str> = path.split('/').collect();
    t.len() == p.len()
        && t.iter().zip(&p).all(|(ts, ps)| {
            (ts.starts_with('{') && ts.ends_with('}') && !ps.is_empty()) || ts == ps
        })
}

/// Find the allowlist entry for a concrete request, if any.
///
/// A literal segment beats a `{param}` one, the way Axum itself routes: `/api/watchlists/{id}`
/// is declared before `/api/watchlists/search` and matches it, so a first-match scan would hand
/// back the wrong entry. Today every such pair shares a module and a `compute` flag, so nothing
/// observable changes — but the entry returned here decides the permission check and whether a
/// write asks the user first, and neither may hinge on catalog ordering.
pub fn lookup(method: &str, path: &str) -> Option<&'static Endpoint> {
    let of_method = || CATALOG.iter().filter(move |e| e.method == method);
    of_method()
        .find(|e| e.path == path)
        .or_else(|| of_method().find(|e| path_matches(e.path, path)))
}

/// Methods allowed on `path`, whatever the method asked for. Used to turn a
/// right-path/wrong-method miss into a message that names the fix instead of claiming
/// the endpoint does not exist.
pub fn methods_for(path: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for e in CATALOG.iter().filter(|e| path_matches(e.path, path)) {
        if !out.contains(&e.method) {
            out.push(e.method);
        }
    }
    out
}

/// Closest catalog entries to a path nothing matches, as `METHOD /template` lines, best
/// first. Computed from the catalog itself, so it follows every entry added or renamed.
/// Concrete ids and `{param}` segments compare as equal, so `/api/journal/trade/<uuid>`
/// lands on `/api/journal/trades/{id}` and not on some other `{id}` route.
pub fn suggest(path: &str, visible: impl Fn(&Endpoint) -> bool) -> Vec<String> {
    let wanted = template_shape(path);
    let mut scored: Vec<(usize, &Endpoint)> = CATALOG
        .iter()
        .filter(|e| visible(e))
        .map(|e| (edit_distance(&wanted, &template_shape(e.path)), e))
        .collect();
    scored.sort_by_key(|(d, e)| (*d, e.path.len()));
    let budget = (wanted.len() / 4).max(3);
    let mut out: Vec<String> = Vec::new();
    for (d, e) in scored {
        if d > budget || out.len() == 3 {
            break;
        }
        let line = format!("{} {}", e.method, e.path);
        if !out.contains(&line) {
            out.push(line);
        }
    }
    out
}

/// `/api/x/<uuid>/y` and `/api/x/{id}/y` both become `/api/x/{}/y`.
fn template_shape(path: &str) -> String {
    path.trim_end_matches('/')
        .split('/')
        .map(|seg| {
            let is_param = seg.starts_with('{') && seg.ends_with('}');
            let is_id = seg.len() >= 8
                && seg.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
                && seg.chars().any(|c| c.is_ascii_digit());
            let is_num = !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit());
            if is_param || is_id || is_num { "{}" } else { seg }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// Endpoints whose response carries text written by someone other than the user: feed
/// articles pulled from the open web, mail sent in by third parties, and the search index
/// that mixes both into its hits.
///
/// The gateway hands a tool result straight to a model, which has no way to tell a
/// newsletter's prose from its own operator's instructions. So these bodies are fenced and
/// labelled on the way out (see `mcp::fence_untrusted`) instead of arriving as plain data.
/// Matched as a path prefix, so `/api/mailbox/messages/{id}` inherits the mark from
/// `/api/mailbox/messages`.
///
/// Add a path here whenever an endpoint starts returning text the user did not type.
pub const UNTRUSTED_PATHS: &[&str] = &[
    "/api/feeds",
    "/api/feed-items",
    "/api/feed-dashboards",
    "/api/mailbox/messages",
    "/api/mailbox/senders",
    "/api/mailbox/links",
    "/api/search",
    // Provider text: company descriptions, filing titles, transcripts, contract and
    // lobbying descriptions, calendar event names.
    "/api/fundamentals/companies",
    "/api/fundamentals/etfs",
    "/api/fundamentals/documents",
    "/api/fundamentals/data",
    "/api/fundamentals/calendar",
    // Lab: piece names and source URLs of web downloads, the graph labels drawn from them,
    // and the in-app agent's runs and events (tool results quote fetched pages).
    "/api/lab/studies/{id}/pieces",
    "/api/lab/studies/{id}/graph",
    "/api/lab/studies/{id}/agent/runs",
    "/api/lab/agent-runs",
];

/// Whether a concrete path serves content from outside — see [`UNTRUSTED_PATHS`]. A
/// `{param}` segment of a listed path matches any one segment.
pub fn is_untrusted(path: &str) -> bool {
    UNTRUSTED_PATHS.iter().any(|p| {
        if !p.contains('{') {
            return path == *p || path.strip_prefix(*p).is_some_and(|rest| rest.starts_with('/'));
        }
        let want: Vec<&str> = p.split('/').collect();
        let got: Vec<&str> = path.split('/').collect();
        got.len() >= want.len() && path_matches(p, &got[..want.len()].join("/"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::validate;

    #[test]
    fn backtest_strategy_and_indicator_writes_are_reachable() {
        let id = "11111111-1111-1111-1111-111111111111";
        for (method, path) in [
            ("POST", "/api/backtest/strategies".to_string()),
            ("PUT", format!("/api/backtest/strategies/{id}")),
            ("DELETE", format!("/api/backtest/strategies/{id}")),
            ("POST", "/api/backtest/indicators".to_string()),
            ("PUT", format!("/api/backtest/indicators/{id}")),
            ("DELETE", format!("/api/backtest/indicators/{id}")),
        ] {
            let e = lookup(method, &path)
                .unwrap_or_else(|| panic!("expected catalog entry for {method} {path}"));
            assert_eq!(e.module, "backtest");
        }
    }

    #[test]
    fn watchlist_level_writes_are_reachable() {
        let id = "22222222-2222-2222-2222-222222222222";
        for (method, path) in [
            ("GET", "/api/watchlists/templates".to_string()),
            ("PATCH", format!("/api/watchlists/{id}")),
            ("DELETE", format!("/api/watchlists/{id}")),
        ] {
            let e = lookup(method, &path)
                .unwrap_or_else(|| panic!("expected catalog entry for {method} {path}"));
            assert_eq!(e.module, "watchlists");
        }
    }

    /// The portfolio import crosses a module boundary: a watchlists-scoped token reaches a
    /// portfolio's asset list through it. It is exposed anyway (the module is unusable without
    /// its own import), so this pins the crossing as a decision rather than an accident: it is
    /// the one watchlists entry whose effect depends on data another key normally guards.
    #[test]
    fn watchlist_portfolio_import_is_a_deliberate_module_crossing() {
        let id = "22222222-2222-2222-2222-222222222222";
        let e = lookup("POST", &format!("/api/watchlists/{id}/import")).expect("exposed");
        assert_eq!(e.module, "watchlists");
    }

    /// The insights route reads three sources behind one key: a journal-scoped token reaches a
    /// backtest run's or a paper session's trades through it. Exposed anyway (it only computes
    /// over what it reads, and splitting it would split the page), so the crossing is pinned
    /// as a decision. It stays compute: it writes nothing.
    #[test]
    fn insights_are_a_deliberate_module_crossing_and_compute() {
        let e = lookup("POST", "/api/insights").expect("exposed");
        assert_eq!(e.module, "journal");
        assert!(e.compute);
        assert!(e.body.is_some());
    }

    /// The optimizer is only usable as a chain: ask which parameters exist, price the grid,
    /// then start it. `params` and `estimate` compute (they write nothing), `optimize` does not:
    /// it takes every core for minutes, which is exactly the kind of thing a user should be
    /// asked about before it happens.
    #[test]
    fn the_optimizer_chain_is_reachable_and_only_its_reads_are_compute() {
        for (path, compute) in [
            ("/api/backtest/optimize/params", true),
            ("/api/backtest/optimize/estimate", true),
            ("/api/backtest/optimize", false),
        ] {
            let e = lookup("POST", path).unwrap_or_else(|| panic!("missing {path}"));
            assert_eq!(e.compute, compute, "{path} compute flag");
            assert!(e.body.is_some(), "{path} must publish its body schema");
        }
        assert!(lookup("GET", "/api/backtest/optimize/11111111-1111-1111-1111-111111111111").is_some());
    }

    /// Every declared body schema must actually generate: an object schema with
    /// `properties` (catches a struct whose schema derivation panics or degenerates).
    #[test]
    fn every_body_schema_generates_an_object_schema() {
        for e in CATALOG.iter() {
            let Some(body) = e.body else { continue };
            let s = body();
            assert!(
                s.get("properties").is_some_and(|p| p.is_object()),
                "{} {} has a degenerate body schema: {s}",
                e.method,
                e.path,
            );
        }
    }

    /// Every backtest payload field is backed by a static Rust type, so none of them may be
    /// advertised as "any JSON" (`true`, or a bare description with no type/$ref/enum).
    /// `settings` and `definition` used to be exactly that, and an agent handed an untyped
    /// field invents plausible-looking names — the observed 400s were `mode: "percent_equity"`,
    /// `sizing.kind: "percent"`, an operand `kind: "value"` and a missing `nodes`. A schema
    /// that says nothing is worse than none here: the catalog instructs the model to follow it
    /// exactly.
    ///
    /// Scoped to backtest on purpose. Elsewhere a handful of fields are genuinely free-form
    /// (template-driven `fields`/`cells`, editor block `content`) and have no static shape to
    /// publish; `SaveBody`'s `settings`/`stats` are legacy echo blobs.
    #[test]
    fn backtest_body_properties_are_never_untyped() {
        for e in CATALOG.iter().filter(|e| e.module == "backtest") {
            let Some(body) = e.body else { continue };
            let s = body();
            let Some(props) = s.get("properties").and_then(|p| p.as_object()) else { continue };
            for (name, p) in props {
                if e.path == "/api/backtest/runs" && matches!(name.as_str(), "settings" | "stats") {
                    continue; // legacy echo fields on SaveBody, deliberately opaque
                }
                let described = p.is_object()
                    && ["type", "$ref", "enum", "const", "oneOf", "anyOf", "allOf", "items"]
                        .iter()
                        .any(|k| p.get(*k).is_some());
                assert!(
                    described,
                    "{} {}: property `{name}` is advertised as untyped ({p})",
                    e.method,
                    e.path,
                );
            }
        }
    }

    /// Every `$ref` a body schema emits must resolve inside that same schema's own
    /// `definitions`. Guards the switch away from inlined subschemas: a dangling ref would
    /// leave the agent with a payload shape it cannot see.
    #[test]
    fn every_ref_resolves_within_its_schema() {
        fn refs(v: &Value, out: &mut Vec<String>) {
            match v {
                Value::Object(m) => {
                    for (k, c) in m {
                        if k == "$ref" {
                            if let Some(r) = c.as_str() {
                                out.push(r.to_string());
                            }
                        }
                        refs(c, out);
                    }
                }
                Value::Array(a) => a.iter().for_each(|c| refs(c, out)),
                _ => {}
            }
        }
        for e in CATALOG.iter() {
            let Some(body) = e.body else { continue };
            let s = body();
            let mut found = Vec::new();
            refs(&s, &mut found);
            for r in found {
                let name = r
                    .strip_prefix("#/definitions/")
                    .unwrap_or_else(|| panic!("{} {}: unexpected $ref form {r}", e.method, e.path));
                assert!(
                    s.pointer(&format!("/definitions/{name}")).is_some(),
                    "{} {}: $ref {r} does not resolve",
                    e.method,
                    e.path,
                );
            }
        }
    }

    /// A module page hoists every endpoint's `definitions` into one shared block, so two
    /// endpoints of the same module must never define the same name differently — the second
    /// would silently overwrite the first and misdescribe one of the payloads.
    #[test]
    fn hoisted_definitions_do_not_collide_within_a_module() {
        for (module, _) in MODULES {
            let mut seen: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
            for e in CATALOG.iter().filter(|e| e.module == *module) {
                let Some(body) = e.body else { continue };
                let Some(Value::Object(defs)) = body().as_object_mut().and_then(|o| o.remove("definitions"))
                else {
                    continue;
                };
                for (k, v) in defs {
                    if let Some(prev) = seen.get(&k) {
                        assert_eq!(
                            *prev, v,
                            "module {module}: definition `{k}` differs between endpoints \
                             (hoisting would drop one)"
                        );
                    } else {
                        seen.insert(k, v);
                    }
                }
            }
        }
    }

    /// The backtest settings contract, pinned against the exact guesses that failed in
    /// production: `mode` is the side selector (not a sizing mode), `sizing` is discriminated
    /// by `mode` (not `kind`), and an operand is discriminated by `kind` (with no `value`
    /// variant). All four were 400s before the engine types carried a schema.
    /// Follow a schema node to the definition it points at. schemars wraps a `$ref` in
    /// `allOf` whenever the field also carries a doc comment, so both forms occur.
    fn deref<'a>(root: &'a Value, node: &'a Value) -> &'a Value {
        let r = node
            .get("$ref")
            .or_else(|| node.get("allOf").and_then(|a| a.get(0)).and_then(|f| f.get("$ref")))
            .and_then(|r| r.as_str());
        match r {
            Some(r) => root
                .pointer(&r.replace("#/definitions/", "/definitions/"))
                .unwrap_or_else(|| panic!("$ref {r} does not resolve")),
            None => node,
        }
    }

    #[test]
    fn backtest_run_schema_pins_the_engine_discriminators() {
        let e = lookup("POST", "/api/backtest/run").expect("run endpoint");
        let s = (e.body.expect("has body schema"))();
        let settings = deref(&s, &s["properties"]["settings"]);
        assert!(settings.get("properties").is_some(), "settings must resolve to a real schema");

        let required: Vec<&str> =
            settings["required"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
        assert!(required.contains(&"mode") && required.contains(&"sizing"));

        // `mode` is long|short|both — the run that sent "percent_equity" here got a 400.
        let modes: Vec<&str> = deref(&s, &settings["properties"]["mode"])["enum"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(modes, ["long", "short", "both"]);

        // `sizing` is tagged by `mode`, and percent_equity carries `percent`.
        let sizing = deref(&s, &settings["properties"]["sizing"]);
        let tags: Vec<&str> = sizing["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v["properties"]["mode"]["const"].as_str())
            .collect();
        assert_eq!(tags, ["percent_equity", "fixed_qty", "risk", "equity_tiers", "kelly"]);
        let pe = sizing["oneOf"][0]["required"].as_array().unwrap();
        assert!(pe.iter().any(|v| v == "percent"));

        // Operands are tagged by `kind`; there is no `value` variant (another observed 400).
        let operand = s
            .pointer("/definitions/Operand")
            .expect("Operand definition is hoisted with the rest");
        let kinds: Vec<&str> = operand["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v["properties"]["kind"]["const"].as_str())
            .collect();
        assert_eq!(
            kinds,
            ["price", "const", "indicator", "custom_indicator", "metric", "position"]
        );
    }

    /// The custom-indicator DAG advertises `nodes` as required — a run once failed with
    /// `missing field nodes` because `definition` was published as untyped.
    #[test]
    fn indicator_schema_requires_the_node_list() {
        let e = lookup("POST", "/api/backtest/indicators").expect("indicator endpoint");
        let s = (e.body.expect("has body schema"))();
        let def = deref(&s, &s["properties"]["definition"]);
        assert!(def["required"].as_array().unwrap().iter().any(|v| v == "nodes"));
        assert!(def["properties"]["nodes"]["items"].get("$ref").is_some());
    }

    /// Script indicators are authored over MCP like node graphs: the body offers `kind` and
    /// `source`, and `definition` is required only for a node graph.
    #[test]
    fn indicator_schema_offers_scripts() {
        for method in ["POST", "PUT"] {
            let path = if method == "POST" { "/api/backtest/indicators" } else { "/api/backtest/indicators/{id}" };
            let e = lookup(method, path).expect("indicator endpoint");
            let s = (e.body.expect("has body schema"))();
            let props = s["properties"].as_object().expect("properties");
            assert!(props.contains_key("source") && props.contains_key("kind"), "{method}: {props:?}");
            let required = s["required"].as_array().cloned().unwrap_or_default();
            assert!(!required.iter().any(|v| v == "definition"), "{method}: {s}");
        }
    }

    #[test]
    fn compile_entry_is_compute() {
        let e = lookup("POST", "/api/backtest/indicators/compile").expect("compile endpoint");
        let s = (e.body.expect("has body schema"))();
        assert!(s["required"].as_array().unwrap().iter().any(|v| v == "source"), "{s}");
    }

    #[test]
    fn run_schema_has_scripts() {
        let e = lookup("POST", "/api/backtest/run").expect("run endpoint");
        let s = (e.body.expect("has body schema"))();
        let settings = deref(&s, &s["properties"]["settings"]);
        assert!(settings["properties"].get("scripts").is_some(), "{settings}");
        let operand = s.pointer("/definitions/Operand").expect("Operand definition");
        let custom = operand["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["properties"]["kind"]["const"] == "custom_indicator")
            .expect("custom_indicator variant");
        assert!(custom["properties"].get("plot").is_some(), "{custom}");
    }

    /// A GET never takes a body, and a DELETE only where the handler genuinely identifies its
    /// target by payload. The constructors make this structural; this test guards against
    /// someone bypassing them with a literal `Endpoint { .. }`, and keeps the payload-addressed
    /// deletes down to a list short enough to read.
    #[test]
    fn reads_and_deletes_have_no_body_schema() {
        const DELETE_BY_BODY: &[&str] = &["/api/mindset/entries"];
        for e in CATALOG.iter() {
            if e.method == "GET" {
                assert!(e.body.is_none(), "GET {} must not declare a body", e.path);
            }
            if e.method == "DELETE" && e.body.is_some() {
                assert!(
                    DELETE_BY_BODY.contains(&e.path),
                    "DELETE {} declares a body but is not a payload-addressed delete",
                    e.path
                );
            }
        }
    }

    /// A literal path declared *after* a `{param}` sibling must still resolve to itself.
    /// `/api/watchlists/{id}` precedes `/api/watchlists/search` in the catalog and matches it,
    /// so a plain first-match scan returned the `{id}` entry — harmless while the two agree on
    /// module and `compute`, silently wrong the day they do not.
    #[test]
    fn a_literal_path_wins_over_an_earlier_param_template() {
        for path in [
            "/api/watchlists/search",
            "/api/watchlists/templates",
            "/api/mportfolios/snapshots",
            "/api/subscriptions/breakdown",
            "/api/subscriptions/settings",
            "/api/subscriptions/forecast",
            "/api/community-docs/favorites",
            "/api/robots/fleet",
            "/api/robots/events",
            "/api/robots/variables",
        ] {
            let e = lookup("GET", path).unwrap_or_else(|| panic!("no entry for {path}"));
            assert_eq!(e.path, path, "GET {path} resolved to the wrong catalog entry");
        }
        assert_eq!(lookup("PATCH", "/api/subscriptions/settings").unwrap().path, "/api/subscriptions/settings");
        // Templates still match concrete ids.
        assert_eq!(
            lookup("GET", "/api/watchlists/11111111-1111-1111-1111-111111111111").unwrap().path,
            "/api/watchlists/{id}"
        );
    }

    /// A GET carries no body schema, so its REQUIRED query parameters exist only in the
    /// description — and an agent cannot guess one it was never told about. `/findb/facets`
    /// was described as "Facet values for filtering" with no mention of `column`, and the
    /// live run failed with `missing field \`column\``. Every handler below takes a `Query<T>`
    /// with a non-`Option`, no-`default` field; the description must name it.
    #[test]
    fn required_query_params_are_named_in_the_description() {
        for (path, params) in [
            ("/api/automator/catalog/schema", &["method", "path"][..]),
            ("/api/findb/facets", &["column"][..]),
            ("/api/findb/search", &["q", "type"][..]),
            ("/api/portfolios/search", &["q", "kind"][..]),
            ("/api/watchlists/search", &["q", "kind"][..]),
            ("/api/journal/routines/status", &["category_id", "from", "to"][..]),
        ] {
            let e = lookup("GET", path).unwrap_or_else(|| panic!("no catalog entry for {path}"));
            for p in params {
                assert!(
                    e.desc.contains(p),
                    "GET {path}: required query param `{p}` is not named in the description",
                );
            }
        }
    }

    /// The top-level items of a `Query:` clause: up to the first ". " or line end outside
    /// parentheses, split on commas outside parentheses.
    fn query_clause_items(desc: &str) -> Vec<Vec<String>> {
        let mut out = Vec::new();
        let mut rest = desc;
        while let Some(at) = rest.find("Query:") {
            let clause = &rest[at + "Query:".len()..];
            let mut depth = 0i32;
            let mut items = Vec::new();
            let mut cur = String::new();
            let chars: Vec<char> = clause.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                let c = chars[i];
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                let end = depth <= 0
                    && (c == '\n' || (c == '.' && chars.get(i + 1).is_none_or(|n| n.is_whitespace())));
                if end {
                    break;
                }
                if c == ',' && depth == 0 {
                    items.push(std::mem::take(&mut cur));
                } else {
                    cur.push(c);
                }
                i += 1;
            }
            items.push(cur);
            out.push(items.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect());
            rest = clause;
        }
        out
    }

    /// The parameter an item names, when the item is a parameter (`q`, `q (REQUIRED)`,
    /// `filter=saved for ...`) rather than prose (`same filters as breakdown`).
    fn item_param(item: &str) -> Option<&str> {
        let end = item.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(item.len());
        let (name, tail) = item.split_at(end);
        let named = tail.is_empty() || tail.starts_with(" (") || tail.starts_with('=') || tail.starts_with(" =");
        (named && !name.is_empty() && name.starts_with(|c: char| c.is_ascii_lowercase())).then_some(name)
    }

    /// Every `x=v` in a description, skipping dotted paths (`fees.amount_kind=fixed`), which
    /// name a settings field, not a query parameter.
    fn assignments(desc: &str) -> Vec<(String, String)> {
        let b = desc.as_bytes();
        let mut out = Vec::new();
        for (i, _) in desc.match_indices('=') {
            let mut s = i;
            while s > 0 && (b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_') {
                s -= 1;
            }
            if s == i || (s > 0 && matches!(b[s - 1], b'.' | b'?' | b'&' | b'/')) || !b[s].is_ascii_lowercase() {
                continue;
            }
            let mut e = i + 1;
            while e < b.len() && (b[e].is_ascii_alphanumeric() || matches!(b[e], b'_' | b'|' | b'-' | b'"' | b'\\')) {
                e += 1;
            }
            let v = desc[i + 1..e].trim_matches(|c| c == '"' || c == '\\').to_string();
            if !v.is_empty() {
                out.push((desc[s..i].to_string(), v));
            }
        }
        out
    }

    /// A description that names a query parameter the handler does not read sends the agent
    /// off with a filter that is silently dropped (`analysis=1` on a bool, `tag_id` on the
    /// report). Every `Query:` item and every `x=v` of a body-less entry must name a property
    /// of the published query schema, and a boolean one must be shown as true or false.
    #[test]
    fn query_params_named_in_descriptions_exist() {
        // (path, token) the parser misreads, each with its reason. Empty: a `?x=` belongs to
        // another path and is skipped, and a parenthesis is read as part of its item, which
        // covers the misreads seen so far (`?subject=`, "transcript").
        const ALLOW: &[(&str, &str)] = &[];
        let mut found = Vec::new();
        let (mut named, mut assigned) = (0, 0);
        for e in CATALOG.iter() {
            let schema = e.query.map(|q| q()).unwrap_or(Value::Null);
            let props = schema.get("properties").and_then(Value::as_object);
            let has = |name: &str| props.is_some_and(|p| p.contains_key(name));
            let allowed = |tok: &str| ALLOW.contains(&(e.path, tok));
            for items in query_clause_items(e.desc) {
                for item in items {
                    if let Some(name) = item_param(&item) {
                        named += 1;
                        if !has(name) && !allowed(name) {
                            found.push(format!("{} {}: Query names `{name}`", e.method, e.path));
                        }
                    }
                }
            }
            if e.body.is_some() {
                continue;
            }
            for (name, value) in assignments(e.desc) {
                assigned += 1;
                if allowed(&name) {
                    continue;
                }
                if !has(&name) {
                    found.push(format!("{} {}: `{name}={value}` is not a query param", e.method, e.path));
                    continue;
                }
                let p = validate::resolve(&schema, &schema["properties"][&name]);
                let is_bool = p.get("type") == Some(&Value::String("boolean".into()))
                    || p.get("type").and_then(Value::as_array).is_some_and(|t| t.contains(&Value::String("boolean".into())));
                if is_bool && !matches!(value.as_str(), "true" | "false") {
                    found.push(format!("{} {}: boolean `{name}` shown as `{value}`", e.method, e.path));
                }
            }
        }
        assert!(found.is_empty(), "{} finding(s):\n{}", found.len(), found.join("\n"));
        assert!(named > 100 && assigned >= 8, "the lint read too little: {named} items, {assigned} assignments");
    }

    #[test]
    fn the_description_lint_reads_clauses_and_assignments() {
        let items = query_clause_items("x. Query: q (REQUIRED, a; b), form (10-K, 4), same filters as breakdown. Then y");
        assert_eq!(items, vec![vec!["q (REQUIRED, a; b)", "form (10-K, 4)", "same filters as breakdown"]]);
        assert_eq!(item_param("q (REQUIRED, a; b)"), Some("q"));
        assert_eq!(item_param("analysis=true for it"), Some("analysis"));
        assert_eq!(item_param("same filters as breakdown"), None);
        let a = assignments("use analysis=1 or fees.amount_kind=fixed, see /x?subject=AAPL, view=\\\"summary\\\"");
        assert_eq!(a, vec![("analysis".to_string(), "1".to_string()), ("view".to_string(), "summary".to_string())]);
    }

    /// Every example deserializes into the type its handler reads and passes the published
    /// schema without an `invalid` or `ignored` finding.
    #[test]
    fn every_catalog_example_is_a_valid_body() {
        let mut n = 0;
        for e in CATALOG.iter() {
            let Some(example) = e.example else { continue };
            n += 1;
            let body = example();
            let check = e.check.expect("an example comes with its check");
            check(&body).unwrap_or_else(|err| panic!("{} {}: example does not deserialize: {err}", e.method, e.path));
            let f = validate::check_body(&(e.body.expect("an example comes with a body schema"))(), &body);
            assert!(f.invalid.is_empty(), "{} {}: {:?}", e.method, e.path, f.invalid);
            assert!(f.ignored.is_empty(), "{} {}: {:?}", e.method, e.path, f.ignored);
        }
        assert!(n >= 6, "only {n} examples");
        let run = lookup("POST", "/api/backtest/run").and_then(|e| e.example).expect("run example")();
        let settings: crate::backtest::Settings = serde_json::from_value(run["settings"].clone()).unwrap();
        assert_eq!(settings.validate(), None);
    }

    /// The generated pieces of the descriptions are in place.
    #[test]
    fn generated_descriptions_follow_the_code() {
        let run = lookup("POST", "/api/backtest/run").unwrap().desc;
        assert!(run.contains(&crate::backtest_manifest_api::units_paragraph()));
        assert!(!run.contains("echoes the settings"));
        let conn = lookup("GET", "/api/connectors").unwrap().desc;
        assert!(conn.contains(&crate::connectors_api::DATA_MODULES.join("|")));
        let search = lookup("GET", "/api/search").unwrap().desc;
        for scope in otw_store::search::known_scopes() {
            assert!(search.contains(scope), "search description misses scope {scope}");
        }
        for e in CATALOG.iter().filter(|e| e.example.is_some()) {
            assert!(!e.desc.contains('\u{2014}'), "{} {} carries an em dash", e.method, e.path);
        }
    }

    /// The incident that motivated body schemas: agents guessed `symbol`/`interval`
    /// and omitted `asset_type` on the download endpoint. Pin its real contract.
    #[test]
    fn histdata_download_schema_names_the_real_fields() {
        let e = lookup("POST", "/api/histdata/downloads").expect("download endpoint");
        let s = (e.body.expect("has body schema"))();
        let props = s["properties"].as_object().expect("object schema");
        for field in ["asset_type", "ticker", "timeframe", "from", "to", "provider"] {
            assert!(props.contains_key(field), "missing property {field}: {s}");
        }
        let required: Vec<&str> = s["required"]
            .as_array()
            .expect("required list")
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        for field in ["asset_type", "ticker", "timeframe", "from", "to"] {
            assert!(required.contains(&field), "{field} should be required");
        }
    }

    /// The Automator is exposed whole, minus two routes. The privilege split (an agent never
    /// sets running a graph that carries a token, reads a vault secret or reaches the local
    /// network) lives in `automator_api`, because it depends on the workflow, not the route.
    ///
    /// This pins what stays off: `/nodes/test` runs an arbitrary block under an arbitrary
    /// workflow's envelope, which is the whole escalation in one call, and the blob
    /// download is binary.
    #[test]
    fn the_automator_is_reachable_except_the_single_block_test() {
        const ID: &str = "11111111-1111-1111-1111-111111111111";
        for (method, path) in [
            ("GET", "/api/automator/workflows".to_string()),
            ("GET", format!("/api/automator/workflows/{ID}")),
            ("GET", format!("/api/automator/workflows/{ID}/versions")),
            ("GET", "/api/automator/catalog".to_string()),
            ("GET", "/api/automator/catalog/schema".to_string()),
            ("GET", "/api/automator/runs".to_string()),
            ("GET", format!("/api/automator/runs/{ID}")),
            ("POST", "/api/automator/workflows".to_string()),
            ("PUT", format!("/api/automator/workflows/{ID}")),
            ("PATCH", format!("/api/automator/workflows/{ID}")),
            ("DELETE", format!("/api/automator/workflows/{ID}")),
            ("POST", format!("/api/automator/workflows/{ID}/test")),
            ("POST", format!("/api/automator/workflows/{ID}/adopt")),
            ("POST", format!("/api/automator/workflows/{ID}/run")),
            ("POST", format!("/api/automator/workflows/{ID}/rollback")),
            ("POST", format!("/api/automator/runs/{ID}/cancel")),
            ("GET", "/api/automator/schedules".to_string()),
            ("POST", "/api/automator/schedules".to_string()),
            ("PATCH", format!("/api/automator/schedules/{ID}")),
            ("DELETE", format!("/api/automator/schedules/{ID}")),
            ("GET", "/api/automator/agenda".to_string()),
        ] {
            let e = lookup(method, &path)
                .unwrap_or_else(|| panic!("{method} {path} should be reachable"));
            assert_eq!(e.module, "automator", "{method} {path} is scoped to the wrong module");
        }

        for (method, path) in [
            ("POST", "/api/automator/nodes/test".to_string()),
            ("GET", format!("/api/automator/runs/{ID}/blob/{ID}")),
        ] {
            assert!(
                lookup(method, &path).is_none(),
                "{method} {path} must stay off the gateway",
            );
        }
    }

    /// A test run is `compute`, so it does not ask the user to approve it. That is only
    /// honest because `automator_api::test_run` seals an automated one: notifications and
    /// external calls forced off, refused outright on a workflow carrying a token. Every
    /// other automator write changes what the user sees or what runs, so it asks.
    #[test]
    fn only_the_automator_test_run_is_compute() {
        let test = lookup("POST", "/api/automator/workflows/1/test").expect("test entry");
        assert!(test.compute, "a sealed test run should not prompt");
        for (method, path) in [
            ("PUT", "/api/automator/workflows/1"),
            ("POST", "/api/automator/workflows"),
            ("POST", "/api/automator/workflows/1/adopt"),
            ("POST", "/api/automator/workflows/1/run"),
            ("POST", "/api/automator/workflows/1/rollback"),
            ("POST", "/api/automator/schedules"),
            ("PATCH", "/api/automator/schedules/1"),
        ] {
            let e = lookup(method, path).expect("entry");
            assert!(!e.compute, "{method} {path} writes something the user would miss");
        }
    }

    /// Every prefix in the untrusted list must name a real allowlisted path, or the mark is
    /// documentation nobody applies. The reverse guard is the point: mail and feed bodies
    /// reach the model verbatim, so they may never be served unfenced.
    #[test]
    fn untrusted_prefixes_cover_the_endpoints_that_serve_outside_text() {
        for prefix in UNTRUSTED_PATHS {
            assert!(
                CATALOG.iter().any(|e| e.path.starts_with(prefix)),
                "{prefix} marks no catalog entry"
            );
        }
        for path in [
            "/api/feed-items",
            "/api/feed-dashboards/11111111-1111-1111-1111-111111111111",
            "/api/mailbox/messages",
            "/api/mailbox/messages/11111111-1111-1111-1111-111111111111",
            "/api/mailbox/senders",
            "/api/search",
        ] {
            assert!(is_untrusted(path), "{path} must be fenced");
        }
        // The user's own writing is not fenced: a warning printed on everything is read on
        // nothing, and the journal holds no third-party text.
        for path in ["/api/journal/trades", "/api/backtest/run", "/api/feedback"] {
            assert!(!is_untrusted(path), "{path} must not be fenced");
        }
        // A prefix stops at a segment boundary.
        assert!(!is_untrusted("/api/searchable"));
    }

    /// Robots are read, never driven, through the gateway: the reads are reachable under
    /// their own key, and every write (create, edit, run, status, arm, flatten, adopt, resume)
    /// stays out, the old Backtest paper routes with them.
    #[test]
    fn robots_are_read_only_on_the_gateway() {
        let id = "33333333-3333-3333-3333-333333333333";
        for path in [
            "/api/robots".to_string(),
            "/api/robots/fleet".to_string(),
            format!("/api/robots/{id}"),
            format!("/api/robots/{id}/dashboard"),
            format!("/api/robots/{id}/trades"),
            format!("/api/robots/{id}/guards/events"),
            format!("/api/robots/{id}/execution"),
            "/api/robots/events".to_string(),
            "/api/robots/variables".to_string(),
        ] {
            let e = lookup("GET", &path).unwrap_or_else(|| panic!("GET {path} should be reachable"));
            assert_eq!(e.module, "robots", "GET {path} is scoped to the wrong module");
            assert!(!e.compute, "GET {path} compute flag");
        }
        for (method, path) in [
            ("POST", "/api/robots".to_string()),
            ("PUT", format!("/api/robots/{id}")),
            ("DELETE", format!("/api/robots/{id}")),
            ("POST", format!("/api/robots/{id}/status")),
            ("POST", format!("/api/robots/{id}/run")),
            ("PUT", format!("/api/robots/{id}/arm")),
            ("DELETE", format!("/api/robots/{id}/arm")),
            ("POST", format!("/api/robots/{id}/flatten")),
            ("POST", format!("/api/robots/{id}/adopt")),
            ("POST", format!("/api/robots/{id}/resume")),
            ("POST", format!("/api/robots/{id}/strategy")),
            ("POST", "/api/robots/events/seen".to_string()),
            ("GET", "/api/backtest/paper".to_string()),
            ("POST", "/api/backtest/paper".to_string()),
        ] {
            assert!(lookup(method, &path).is_none(), "{method} {path} must not be on the gateway");
        }
    }

    /// The chart page is its own permission key: granting the workspace, the rail and the
    /// alerts must not require handing over the market-data key, and vice versa. The series
    /// reads stay on `histdata` because that is what they are.
    #[test]
    fn the_chart_objects_are_a_key_of_their_own() {
        let id = "44444444-4444-4444-4444-444444444444";
        for (method, path) in [
            ("GET", "/api/histviz/workspaces".to_string()),
            ("POST", "/api/histviz/workspaces".to_string()),
            ("PUT", format!("/api/histviz/workspaces/{id}")),
            ("DELETE", format!("/api/histviz/workspaces/{id}")),
            ("GET", "/api/histviz/lists".to_string()),
            ("POST", "/api/histviz/lists".to_string()),
            ("PUT", format!("/api/histviz/lists/{id}")),
            ("DELETE", format!("/api/histviz/lists/{id}")),
            ("POST", format!("/api/histviz/lists/{id}/promote")),
            ("GET", "/api/histviz/alerts".to_string()),
            ("POST", "/api/histviz/alerts".to_string()),
            ("GET", format!("/api/histviz/alerts/{id}")),
            ("PUT", format!("/api/histviz/alerts/{id}")),
            ("DELETE", format!("/api/histviz/alerts/{id}")),
        ] {
            let e = lookup(method, &path)
                .unwrap_or_else(|| panic!("{method} {path} should be reachable"));
            assert_eq!(e.module, "histviz", "{method} {path} is scoped to the wrong module");
        }
        for path in ["/api/histviz/series", "/api/histviz/series/batch"] {
            assert_eq!(lookup("POST", path).expect("series entry").module, "histdata");
        }
        // The opaque blobs and the streams stay out.
        for (method, path) in [
            ("GET", "/api/histviz/layout"),
            ("PUT", "/api/histviz/layout"),
            ("PUT", "/api/histviz/layouts/1"),
            ("GET", "/api/histviz/chart-settings"),
            ("PUT", "/api/histviz/chart-settings"),
            ("GET", "/api/histviz/stream"),
            ("GET", "/api/histviz/streams"),
        ] {
            assert!(lookup(method, path).is_none(), "{method} {path} must stay off the gateway");
        }
    }

    /// A portfolio is only a net worth once its cash rows are reachable, and only correct
    /// once the curve behind them can be rebuilt. Both are writes: they prompt.
    #[test]
    fn the_cash_ledger_and_the_daily_history_are_reachable_writes() {
        let id = "55555555-5555-5555-5555-555555555555";
        for (method, path) in [
            ("POST", format!("/api/portfolios/{id}/operations")),
            ("GET", format!("/api/portfolios/{id}/history/coverage")),
            ("POST", format!("/api/portfolios/{id}/history/sync")),
            ("POST", format!("/api/portfolios/{id}/history/rebuild")),
            ("POST", "/api/portfolios/scenarios".to_string()),
            ("PUT", format!("/api/portfolios/scenarios/{id}")),
            ("DELETE", format!("/api/portfolios/scenarios/{id}")),
        ] {
            let e = lookup(method, &path)
                .unwrap_or_else(|| panic!("{method} {path} should be reachable"));
            assert_eq!(e.module, "portfolios");
            assert!(!e.compute, "{method} {path} must be confirmed like any other write");
        }
    }

    /// The journal measures its own trades against candles, and that whole chain has to be
    /// reachable or the Market data tab is a screen an agent cannot answer from.
    #[test]
    fn the_journal_market_chain_is_reachable() {
        let id = "66666666-6666-6666-6666-666666666666";
        for (method, path) in [
            ("GET", "/api/journal/market/settings".to_string()),
            ("PATCH", "/api/journal/market/settings".to_string()),
            ("GET", "/api/journal/market/coverage".to_string()),
            ("POST", "/api/journal/market/sync".to_string()),
            ("POST", "/api/journal/market/compute".to_string()),
            ("GET", "/api/journal/report".to_string()),
            ("GET", "/api/journal/routines/links".to_string()),
            ("POST", "/api/journal/routines/links".to_string()),
            ("PATCH", format!("/api/journal/routines/links/{id}")),
            ("DELETE", format!("/api/journal/routines/links/{id}")),
            ("GET", "/api/journal/routines/status".to_string()),
        ] {
            let e = lookup(method, &path)
                .unwrap_or_else(|| panic!("{method} {path} should be reachable"));
            assert_eq!(e.module, "journal");
            assert!(!e.compute, "{method} {path} either downloads or writes: it must prompt");
        }
    }

    /// The `(method, path)` pairs the crate's own `routes()` builders declare, read from the
    /// sources: the router is assembled in `main` from those builders and Axum cannot be
    /// asked what it holds, so this is the only way to compare the two lists in a unit test.
    /// Param names are normalized away (`{id}` and `{asset_id}` are the same template to the
    /// matcher).
    fn declared_routes() -> std::collections::HashSet<(String, String)> {
        const VERBS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];
        let mut out = std::collections::HashSet::new();
        let mut files = Vec::new();
        let mut stack = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("readable source dir") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        for file in files {
            let src = std::fs::read_to_string(&file).expect("readable source");
            for (i, _) in src.match_indices(".route(") {
                let rest = &src[i + ".route(".len()..];
                let Some(open) = rest.find('"') else { continue };
                if rest[..open].contains(';') {
                    continue;
                }
                let Some(len) = rest[open + 1..].find('"') else { continue };
                let path = normalize(&rest[open + 1..open + 1 + len]);
                if !path.starts_with("/api/") {
                    continue;
                }
                // The handler half: everything up to the `.route(` call's closing paren.
                let mut depth = 1usize;
                let tail = &rest[open + 1 + len + 1..];
                let mut end = tail.len();
                for (j, c) in tail.char_indices() {
                    match c {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                end = j;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                for verb in verbs_in(&tail[..end]) {
                    if VERBS.contains(&verb.as_str()) {
                        out.insert((verb, path.clone()));
                    }
                }
            }
        }
        out
    }

    /// `/api/watchlists/{id}` and `/api/watchlists/{list_id}` are one template.
    fn normalize(path: &str) -> String {
        let mut out = String::with_capacity(path.len());
        let mut in_param = false;
        for c in path.chars() {
            match c {
                '{' => {
                    in_param = true;
                    out.push_str("{}");
                }
                '}' => in_param = false,
                _ if in_param => {}
                _ => out.push(c),
            }
        }
        out
    }

    /// Method idents applied to a route: `get(h).post(h)`, `axum::routing::patch(h)`. Only a
    /// bare verb immediately followed by `(` counts, so a handler named `get_layout` does not.
    fn verbs_in(expr: &str) -> Vec<String> {
        let b = expr.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if !(b[i] as char).is_alphanumeric() && b[i] != b'_' {
                i += 1;
                continue;
            }
            let start = i;
            while i < b.len() && ((b[i] as char).is_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if i < b.len() && b[i] == b'(' {
                out.push(expr[start..i].to_uppercase());
            }
        }
        out
    }

    /// Every catalog entry must name a route the API really serves. The gateway resolves a
    /// call against this list and then dispatches it into the router, so an entry whose path
    /// or verb drifted becomes a 404 the agent cannot do anything with.
    #[test]
    fn every_entry_names_a_route_the_api_serves() {
        let declared = declared_routes();
        assert!(declared.len() > 200, "route scan found too little: {}", declared.len());
        for e in CATALOG.iter() {
            let key = (e.method.to_string(), normalize(e.path));
            assert!(
                declared.contains(&key),
                "{} {} is in the catalog but no route declares it",
                e.method,
                e.path,
            );
        }
    }

    /// Every source file of the crate, as (file stem, contents).
    fn crate_sources() -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut stack = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("readable source dir") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
                    out.push((stem, std::fs::read_to_string(&path).expect("readable source")));
                }
            }
        }
        out
    }

    /// Text between the paren at `open` and its match.
    fn balanced(src: &str, open: usize) -> &str {
        let mut depth = 0usize;
        for (j, c) in src[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return &src[open + 1..open + j];
                    }
                }
                _ => {}
            }
        }
        &src[open + 1..]
    }

    /// Last path segment of each `Query<T>` in `text`: `Query<mailbox::MessageQuery>` → `MessageQuery`.
    fn query_types(text: &str) -> std::collections::BTreeSet<String> {
        extractor_types(text, "Query<")
    }

    /// Last path segment of each `<extractor><T>` in `text` (`Query<`, `Json<`).
    fn extractor_types(text: &str, extractor: &str) -> std::collections::BTreeSet<String> {
        text.match_indices(extractor)
            .filter(|(i, _)| {
                // `Query<` itself, not the tail of `RawQuery<` or `MyQuery<`.
                *i == 0 || !text.as_bytes()[i - 1].is_ascii_alphanumeric()
            })
            .filter_map(|(i, m)| {
                let rest = &text[i + m.len()..];
                let ty = &rest[..rest.find('>')?];
                Some(ty.rsplit("::").next().unwrap_or(ty).trim().to_string())
            })
            .collect()
    }

    /// The `Query<T>` types a catalog entry's handler extracts, found by reading the route
    /// builders and the handler signature from the sources.
    fn handler_query_types(
        sources: &[(String, String)],
        method: &str,
        path: &str,
    ) -> Option<std::collections::BTreeSet<String>> {
        handler_params(sources, method, path).map(|sig| query_types(&sig))
    }

    /// The parameter list of a catalog entry's handler, found by reading the route builders
    /// and the handler signature from the sources.
    fn handler_params(sources: &[(String, String)], method: &str, path: &str) -> Option<String> {
        let verb = method.to_ascii_lowercase();
        for (_, src) in sources {
            for (i, _) in src.match_indices(".route(") {
                let args = balanced(src, i + ".route".len());
                let Some(q) = args.find('"') else { continue };
                let Some(len) = args[q + 1..].find('"') else { continue };
                if args[q + 1..q + 1 + len] != *path {
                    continue;
                }
                // `get(handler)` inside the method chain.
                let chain = &args[q + 1 + len + 1..];
                let mut at = None;
                for (j, _) in chain.match_indices(&format!("{verb}(")) {
                    if j == 0 || !chain.as_bytes()[j - 1].is_ascii_alphanumeric() && chain.as_bytes()[j - 1] != b'_' {
                        at = Some(j + verb.len());
                        break;
                    }
                }
                let handler = balanced(chain, at?).trim();
                let (file, name) = match handler.rsplit_once("::") {
                    Some((module, name)) => {
                        let stem = module.rsplit("::").next().unwrap_or(module);
                        let file = sources.iter().find(|(s, _)| s == stem).map(|(_, f)| f.as_str())?;
                        (file, name)
                    }
                    None => (src.as_str(), handler),
                };
                let sig_at = file.find(&format!("fn {name}("))
                    .or_else(|| file.find(&format!("fn {name}<")))?;
                let open = sig_at + file[sig_at..].find('(')?;
                return Some(balanced(file, open).to_string());
            }
        }
        None
    }

    /// The types each entry's `.with_query(...)` names, read from this file's own source.
    fn declared_query_types() -> std::collections::HashMap<(String, String), std::collections::BTreeSet<String>> {
        const CTORS: &[(&str, &str)] = &[
            ("get", "GET"), ("delete_body", "DELETE"), ("delete", "DELETE"),
            ("compute_post_empty", "POST"), ("compute_post", "POST"), ("post_empty", "POST"),
            ("post", "POST"), ("put", "PUT"), ("patch", "PATCH"),
        ];
        let src = include_str!("catalog.rs");
        let table = &src[src.find("pub static CATALOG").unwrap()..];
        let table = &table[..table.find("\n]);").unwrap()];
        let mut starts: Vec<(usize, &str)> = Vec::new();
        for (i, line) in table.split_inclusive('\n').scan(0, |pos, l| {
            let at = *pos;
            *pos += l.len();
            Some((at, l))
        }) {
            let t = line.trim_start();
            if let Some((_, m)) = CTORS.iter().find(|(c, _)| t.starts_with(&format!("{c}(\""))) {
                starts.push((i + line.len() - t.len(), m));
            }
        }
        let mut out = std::collections::HashMap::new();
        for (k, (at, method)) in starts.iter().enumerate() {
            let end = starts.get(k + 1).map(|(n, _)| *n).unwrap_or(table.len());
            let entry = &table[*at..end];
            let mut quoted = entry.split('"').skip(1).step_by(2);
            let _module = quoted.next();
            let path = quoted.next().unwrap_or("").to_string();
            let mut types = std::collections::BTreeSet::new();
            if let Some(w) = entry.find(".with_query(") {
                let call = balanced(entry, w + ".with_query".len());
                let generics = &call[call.find("::<").map(|g| g + 3).unwrap_or(0)..call.rfind('>').unwrap_or(call.len())];
                for ty in generics.split(',') {
                    let ty = ty.trim();
                    types.insert(ty.rsplit("::").next().unwrap_or(ty).to_string());
                }
            }
            out.insert((method.to_string(), path), types);
        }
        out
    }

    /// Serde drops a query param it does not know without a word, so a param the catalog
    /// misnames is a filter the agent believes it applied. Every handler that extracts a
    /// `Query<T>` must publish exactly those types through `.with_query(...)`, and a handler
    /// that extracts none must publish none.
    #[test]
    fn every_entry_publishes_the_query_params_its_handler_reads() {
        let sources = crate_sources();
        let declared = declared_query_types();
        let mut checked = 0;
        for e in CATALOG.iter() {
            let Some(read) = handler_query_types(&sources, e.method, e.path) else {
                continue;
            };
            checked += 1;
            let published = declared
                .get(&(e.method.to_string(), e.path.to_string()))
                .unwrap_or_else(|| panic!("{} {} not found in the catalog source", e.method, e.path));
            assert_eq!(
                &read, published,
                "{} {}: the handler reads Query<{:?}>, the catalog publishes {:?}",
                e.method, e.path, read, published,
            );
            assert_eq!(e.query.is_some(), !read.is_empty(), "{} {}", e.method, e.path);
        }
        assert!(checked > 200, "handler scan resolved too few entries: {checked}");
    }

    /// Handlers that extract `Json<Value>` and deserialize the whole body into the checked
    /// type themselves, first thing (the raw value is kept for a cache key or a dry-run gate).
    /// The check refuses exactly what that first `serde_json::from_value` refuses, only earlier.
    const PARSES_RAW_BODY: &[(&str, &str)] = &[
        ("/api/insights", "insights_api.rs run: let body: InsightsBody = serde_json::from_value(raw.clone())"),
        ("/api/backtest/run", "backtest_api.rs parse_run_body: let body: RunBody = serde_json::from_value(raw)"),
        ("/api/backtest/run/intrabar", "same run_inner and parse_run_body as /api/backtest/run"),
    ];

    /// A body check refuses before dispatch, so a check built from the wrong type would refuse
    /// bodies the handler accepts. Every `.checked::<T>()`, `.check_only::<T>()` and
    /// `.with_example::<T>(...)` must name the `Json<T>` its handler extracts (or, for
    /// [`PARSES_RAW_BODY`], the type it parses its `Json<Value>` into).
    #[test]
    fn every_body_check_names_the_type_its_handler_reads() {
        let sources = crate_sources();
        let all_src: String = sources.iter().map(|(_, f)| f.as_str()).collect();
        let src = include_str!("catalog.rs");
        let table = &src[src.find("pub static CATALOG").unwrap()..];
        let table = &table[..table.find("\n]);").unwrap()];
        let mut checked = 0;
        let mut wrong = Vec::new();
        for line in table.lines() {
            let Some(at) = line
                .find(".checked::<")
                .or_else(|| line.find(".check_only::<"))
                .or_else(|| line.find(".with_example::<"))
            else {
                continue;
            };
            let rest = &line[at..];
            let ty = &rest[rest.find("::<").unwrap() + 3..rest.find(">(").unwrap()];
            let ty = ty.rsplit("::").next().unwrap();
            let mut quoted = line.split('"').skip(1).step_by(2);
            let _module = quoted.next();
            let path = quoted.next().unwrap();
            let method = match line.trim_start().split('(').next().unwrap() {
                "put" => "PUT",
                "patch" => "PATCH",
                "delete_body" => "DELETE",
                _ => "POST",
            };
            let sig = handler_params(&sources, method, path)
                .unwrap_or_else(|| panic!("{method} {path}: handler not found"));
            let read = extractor_types(&sig, "Json<");
            let parses_raw = read.contains("Value")
                && PARSES_RAW_BODY.iter().any(|(p, _)| *p == path)
                && all_src.contains(&format!("let body: {ty} = serde_json::from_value(raw"));
            if !read.contains(ty) && !parses_raw {
                wrong.push(format!("{method} {path}: checked as {ty}, the handler reads Json<{read:?}>"));
            }
            checked += 1;
        }
        assert!(wrong.is_empty(), "{} wrong body checks:\n{}", wrong.len(), wrong.join("\n"));
        assert!(checked >= 200, "only {checked} checked entries");
    }

    /// Write and compute entries whose body carries no pre-dispatch check, each with the reason.
    /// Empty today: every body type in the catalog is `DeserializeOwned`.
    const UNCHECKED_BODIES: &[(&str, &str, &str)] = &[];

    /// Every entry that takes a body runs serde on it before dispatch, so a malformed body is
    /// refused by the gateway with serde's message instead of reaching the handler.
    #[test]
    fn every_body_entry_carries_a_check() {
        let missing: Vec<String> = CATALOG
            .iter()
            .filter(|e| e.body.is_some() && e.check.is_none())
            .filter(|e| !UNCHECKED_BODIES.iter().any(|(m, p, _)| *m == e.method && *p == e.path))
            .map(|e| format!("{} {}", e.method, e.path))
            .collect();
        assert!(missing.is_empty(), "{} body entries without a check:\n{}", missing.len(), missing.join("\n"));
        for (m, p, _) in UNCHECKED_BODIES {
            assert!(lookup(m, p).is_some_and(|e| e.check.is_none()), "{m} {p}: stale allow-list entry");
        }
    }

    /// [`lookup`] returns the first match, so a second entry for the same route is dead text
    /// that can also shadow the real contract (a phantom body entry once hid the no-body
    /// `POST /api/taxcalc/scenarios/{id}/compute`).
    #[test]
    fn no_route_is_listed_twice() {
        let mut seen = std::collections::HashSet::new();
        let dups: Vec<String> = CATALOG
            .iter()
            .filter(|e| !seen.insert((e.method, e.path)))
            .map(|e| format!("{} {}", e.method, e.path))
            .collect();
        assert!(dups.is_empty(), "routes listed twice: {dups:?}");
    }

    #[test]
    fn a_near_miss_path_suggests_the_real_one() {
        let all = |_: &Endpoint| true;
        assert_eq!(suggest("/api/journal/trade", all)[0], "GET /api/journal/trades");
        let id = "11111111-1111-1111-1111-111111111111";
        let near = suggest(&format!("/api/journal/trade/{id}"), all);
        assert!(near.iter().any(|l| l.ends_with("/api/journal/trades/{id}")), "{near:?}");
        assert!(suggest("/api/zzzzzz/qqqqqqqqqq/wwwwwwww", all).is_empty());
    }

    /// Every module key must be spelled the same way in [`MODULES`] and in the entries, or
    /// a token can be granted a key that reaches nothing (and an endpoint can hide behind a
    /// key the permission UI never offers).
    #[test]
    fn every_entry_names_a_declared_module() {
        for e in CATALOG.iter() {
            assert!(
                MODULES.iter().any(|(m, _)| *m == e.module),
                "{} {} is scoped to undeclared module {}",
                e.method,
                e.path,
                e.module,
            );
        }
        for (module, _) in MODULES {
            assert!(
                CATALOG.iter().any(|e| e.module == *module),
                "module {module} is offered in the permission UI but reaches no endpoint",
            );
        }
    }
}
