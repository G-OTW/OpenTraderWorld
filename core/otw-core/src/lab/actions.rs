//! The Lab's action catalog. A `quant` or `proba` action is one existing Quant endpoint, its
//! parameters mirroring that endpoint's request struct (`crate::quant_api`); a run builds the
//! request body from the picked datasets and the parameters and hands it to the real handler
//! through `crate::internal_call`. The other families (`discover`, `signals`, `ideas`,
//! `fundamentals`) run in the Lab (`crate::lab::compute`), over the same quant functions and
//! through the Scanner, Backtest and Fundamentals modules' own code and routes.
//!
//! A parameter key with a dot names a nested field (`condition.kind` is `condition: {kind}`).
//! A parameter with `when` is read only when another parameter holds one of the listed values.
//! `from` and `until` take `YYYY-MM-DD` (the day's start, the day's end, UTC) or RFC 3339.
//! A `form` parameter is one of several variants, its value `{<discriminator>: id, ...fields}`.
//! Each action carries its `view` (`crate::lab::view`), each parameter its English label and
//! help (`crate::lab::texts`).
//!
//! Units: a percentage is typed as a percent everywhere in the Lab (`2` is 2 %). [`build_body`]
//! is the one place a percent becomes the fraction an endpoint wants; the stored parameters
//! keep what was typed.

use serde_json::{json, Map, Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use super::texts;
use super::view::{self, View};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arity {
    /// No dataset: a calculator.
    None,
    /// Exactly one dataset.
    One,
    /// Exactly two datasets.
    Two,
    /// Two or more datasets.
    Many,
    /// One or more datasets (shown as `many`, `min_datasets` 1).
    OneOrMore,
}

impl Arity {
    pub fn as_str(self) -> &'static str {
        match self {
            Arity::None => "none",
            Arity::One => "one",
            Arity::Two => "two",
            Arity::Many | Arity::OneOrMore => "many",
        }
    }

    pub fn min_datasets(self) -> usize {
        match self {
            Arity::None => 0,
            Arity::One | Arity::OneOrMore => 1,
            Arity::Two | Arity::Many => 2,
        }
    }
}

/// Where the picked datasets go in a Quant request body.
#[derive(Clone, Copy)]
pub enum Shape {
    /// No dataset field.
    Calc,
    /// `dataset_id`: the one dataset.
    One,
    /// `dataset_ids`: all of them, in order.
    Ids,
    /// `dataset_id` the first, `factor_ids` the rest.
    Factors,
}

/// How an action runs.
#[derive(Clone, Copy)]
pub enum Exec {
    /// A Quant endpoint, through the in-process router.
    Quant { endpoint: &'static str, shape: Shape },
    /// Computed by the Lab (`crate::lab::compute`), the datasets passed as `dataset_ids`.
    Lab,
}

/// What a `ref` parameter names, so the page can offer a picker.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefKind {
    /// A Backtest strategy id.
    Strategy,
    /// A Scanner signal id.
    Signal,
    /// A Lab universe id.
    Universe,
    /// A Fundamentals series id.
    Series,
    /// A company ticker as Fundamentals stores it.
    Ticker,
}

impl RefKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RefKind::Strategy => "strategy",
            RefKind::Signal => "signal",
            RefKind::Universe => "universe",
            RefKind::Series => "series",
            RefKind::Ticker => "ticker",
        }
    }

    pub fn is_id(self) -> bool {
        !matches!(self, RefKind::Ticker)
    }
}

/// The unit a number is typed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    /// A percent, sent as typed (the module reads percents).
    Percent,
    /// A percent, sent as a fraction (the module reads fractions): divided by 100 in
    /// [`build_body`], and only there.
    PercentAsFraction,
    Bars,
    Periods,
}

impl Unit {
    pub fn as_str(self) -> &'static str {
        match self {
            Unit::Percent | Unit::PercentAsFraction => "percent",
            Unit::Bars => "bars",
            Unit::Periods => "periods",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Number,
    Integer,
    Str,
    Bool,
    Enum,
    /// A list of strings.
    List,
    /// A list of whole numbers: at most `.0` of them, each from 1 to `.1`.
    IntList(usize, u64),
    /// A day (`YYYY-MM-DD`) or an RFC 3339 instant.
    Date,
    Ref(RefKind),
    /// A JSON object passed as is to the module that reads it (a backtest's settings).
    Object,
    /// `auto`, `stored`, or a timeframe such as `1w`.
    Timeframe,
    /// One of several variants, each with its own fields.
    Form(&'static Form),
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Number => "number",
            Kind::Integer => "integer",
            Kind::Str | Kind::Timeframe => "string",
            Kind::Bool => "bool",
            Kind::Enum => "enum",
            Kind::List => "list",
            Kind::IntList(..) => "int_list",
            Kind::Date => "date",
            Kind::Ref(_) => "ref",
            Kind::Object => "object",
            Kind::Form(_) => "form",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Init {
    Null,
    Num(f64),
    Int(i64),
    Text(&'static str),
    Flag(bool),
    Ints(&'static [i64]),
}

impl Init {
    fn value(self) -> Value {
        match self {
            Init::Null => Value::Null,
            Init::Num(v) => json!(v),
            Init::Int(v) => json!(v),
            Init::Text(v) => json!(v),
            Init::Flag(v) => json!(v),
            Init::Ints(v) => json!(v),
        }
    }
}

/// A parameter read only while `key` holds one of `any`.
#[derive(Clone, Copy, Debug)]
pub struct When {
    pub key: &'static str,
    pub any: &'static [&'static str],
}

#[derive(Debug)]
pub struct Param {
    pub key: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub default: Init,
    pub options: &'static [&'static str],
    pub when: Option<When>,
    pub unit: Option<Unit>,
    /// Read by the Lab (the key figures, the verdict), never sent to the Quant endpoint.
    pub lab_only: bool,
    /// The scope of the option labels (`crate::lab::texts::OPTIONS`); `""` the shared one.
    pub choice: &'static str,
}

/// One variant of a form.
#[derive(Debug)]
pub struct Variant {
    pub id: &'static str,
    pub fields: &'static [Param],
}

/// A discriminated form: its value is `{<discriminator>: variant id, ...the variant's fields}`.
#[derive(Debug)]
pub struct Form {
    /// The label-key scope of its fields (`lab.params.<key>_<variant>_<field>`).
    pub key: &'static str,
    pub discriminator: &'static str,
    pub variants: &'static [Variant],
}

impl Form {
    pub fn variant(&self, id: &str) -> Option<&'static Variant> {
        self.variants.iter().find(|v| v.id == id)
    }

    fn ids(&self) -> String {
        self.variants.iter().map(|v| v.id).collect::<Vec<_>>().join(", ")
    }
}

pub struct Action {
    pub id: &'static str,
    pub family: &'static str,
    pub arity: Arity,
    pub exec: Exec,
    pub params: &'static [Param],
    pub view: &'static View,
    /// English label: the built report prints it, the catalog carries it as a fallback.
    pub label: &'static str,
    /// English description, the catalog's fallback.
    pub desc: &'static str,
}

/// A parameter's default as the catalog shows it.
pub fn default_of(p: &Param) -> Value {
    p.default.value()
}

const fn p(key: &'static str, kind: Kind, required: bool, default: Init) -> Param {
    Param { key, kind, required, default, options: &[], when: None, unit: None, lab_only: false, choice: "" }
}

const fn choice(key: &'static str, required: bool, default: Init, options: &'static [&'static str]) -> Param {
    Param { key, kind: Kind::Enum, required, default, options, when: None, unit: None, lab_only: false, choice: "" }
}

const fn scoped(param: Param, scope: &'static str) -> Param {
    Param { choice: scope, ..param }
}

const fn when(param: Param, key: &'static str, any: &'static [&'static str]) -> Param {
    Param { when: Some(When { key, any }), ..param }
}

const fn unit(param: Param, u: Unit) -> Param {
    Param { unit: Some(u), ..param }
}

const fn lab_only(param: Param) -> Param {
    Param { lab_only: true, ..param }
}

const FROM: Param = p("from", Kind::Date, false, Init::Null);
const UNTIL: Param = p("until", Kind::Date, false, Init::Null);
const MEASURE: Param = p("measure", Kind::Timeframe, false, Init::Null);

/// `quant::events::Condition` variants, as their serde tags.
pub const CONDITIONS: &[&str] = &[
    "gap_up",
    "gap_down",
    "big_up",
    "big_down",
    "cross_above_sma",
    "cross_below_sma",
    "rsi_below",
    "rsi_above",
    "new_high",
    "new_low",
    "streak_up",
    "streak_down",
    "volume_spike",
];
pub const WITH_PCT: &[&str] = &["gap_up", "gap_down", "big_up", "big_down"];
pub const WITH_PERIOD: &[&str] =
    &["cross_above_sma", "cross_below_sma", "rsi_below", "rsi_above", "new_high", "new_low", "volume_spike"];
pub const WITH_LEVEL: &[&str] = &["rsi_below", "rsi_above"];
pub const WITH_COUNT: &[&str] = &["streak_up", "streak_down"];
pub const WITH_MULT: &[&str] = &["volume_spike"];

/// `scanner::events::Event` kinds a form offers (a calendar event is refused by the Scanner).
pub const SCANNER_EVENTS: &[&str] = &["move_from_open", "move", "new_high", "new_low", "gap", "volume_spike", "range_expansion"];
/// `scanner::patterns::Pattern` kinds.
pub const SCANNER_PATTERNS: &[&str] = &[
    "engulfing",
    "pin_bar",
    "inside_bar",
    "outside_bar",
    "doji",
    "hammer",
    "shooting_star",
    "three_bar_reversal",
    "breakout",
    "consolidation",
    "hh_hl",
    "lh_ll",
];
const DIRECTIONS: &[&str] = &["up", "down", "either"];

/// The signal of a signal scan: a saved Scanner signal, or one built from the Scanner's own
/// event, pattern and time builders, exactly as the Scanner takes them. A node-graph or
/// script signal is used saved only.
pub static SIGNAL_FORM: Form = Form {
    key: "signal",
    discriminator: "source",
    variants: &[
        Variant { id: "saved", fields: &[p("signal_id", Kind::Ref(RefKind::Signal), true, Init::Null)] },
        Variant {
            id: "event",
            fields: &[
                scoped(choice("kind", true, Init::Text("gap"), SCANNER_EVENTS), "scanner_event"),
                when(unit(p("pct", Kind::Number, false, Init::Num(2.0)), Unit::Percent), "kind", &["move_from_open", "move", "gap"]),
                when(unit(p("bars", Kind::Integer, false, Init::Int(20)), Unit::Bars), "kind", &["move", "new_high", "new_low"]),
                when(scoped(choice("direction", false, Init::Text("either"), DIRECTIONS), "direction"), "kind", &["move_from_open", "move", "gap"]),
                when(p("factor", Kind::Number, false, Init::Num(2.0)), "kind", &["volume_spike", "range_expansion"]),
                when(unit(p("period", Kind::Integer, false, Init::Int(20)), Unit::Bars), "kind", &["volume_spike", "range_expansion"]),
                when(p("timezone", Kind::Str, false, Init::Null), "kind", &["move_from_open"]),
            ],
        },
        Variant {
            id: "pattern",
            fields: &[
                scoped(choice("kind", true, Init::Text("engulfing"), SCANNER_PATTERNS), "scanner_pattern"),
                when(
                    scoped(choice("direction", false, Init::Text("either"), DIRECTIONS), "direction"),
                    "kind",
                    &["engulfing", "pin_bar", "three_bar_reversal", "breakout"],
                ),
                when(unit(p("bars", Kind::Integer, false, Init::Int(20)), Unit::Bars), "kind", &["breakout", "consolidation"]),
                when(unit(p("max_range_pct", Kind::Number, false, Init::Num(3.0)), Unit::Percent), "kind", &["consolidation"]),
                when(p("count", Kind::Integer, false, Init::Int(3)), "kind", &["hh_hl", "lh_ll"]),
            ],
        },
        Variant {
            id: "time",
            fields: &[
                p("weekdays", Kind::IntList(7, 7), false, Init::Null),
                p("from", Kind::Str, false, Init::Null),
                p("to", Kind::Str, false, Init::Null),
                p("at", Kind::Str, false, Init::Null),
                p("timezone", Kind::Str, false, Init::Null),
            ],
        },
    ],
};

/// The strategy of a backtest: a saved Backtest strategy, the built-in rule "enter when a
/// condition fires, hold N bars", or the engine's settings object as is.
pub static STRATEGY_FORM: Form = Form {
    key: "strategy",
    discriminator: "source",
    variants: &[
        Variant { id: "saved", fields: &[p("strategy_id", Kind::Ref(RefKind::Strategy), true, Init::Null)] },
        Variant {
            id: "condition_hold",
            fields: &[
                scoped(choice("direction", true, Init::Text("long"), &["long", "short"]), "side"),
                choice("condition", true, Init::Text("big_down"), CONDITIONS),
                when(unit(p("pct", Kind::Number, false, Init::Num(2.0)), Unit::PercentAsFraction), "condition", WITH_PCT),
                when(unit(p("period", Kind::Integer, false, Init::Int(20)), Unit::Bars), "condition", WITH_PERIOD),
                when(p("level", Kind::Number, false, Init::Num(30.0)), "condition", WITH_LEVEL),
                when(p("count", Kind::Integer, false, Init::Int(3)), "condition", WITH_COUNT),
                when(p("mult", Kind::Number, false, Init::Num(2.0)), "condition", WITH_MULT),
                unit(p("hold", Kind::Integer, true, Init::Int(5)), Unit::Bars),
                unit(p("stop_pct", Kind::Number, false, Init::Null), Unit::PercentAsFraction),
                unit(p("target_pct", Kind::Number, false, Init::Null), Unit::PercentAsFraction),
            ],
        },
        Variant { id: "settings", fields: &[p("settings", Kind::Object, true, Init::Null)] },
    ],
};

const fn quant(endpoint: &'static str, shape: Shape) -> Exec {
    Exec::Quant { endpoint, shape }
}

pub const ACTIONS: &[Action] = &[
    // ── quant ──
    Action {
        id: "single",
        family: "quant",
        arity: Arity::One,
        exec: quant("/api/quant/single", Shape::One),
        params: &[unit(p("confidence", Kind::Number, false, Init::Num(95.0)), Unit::PercentAsFraction), FROM, UNTIL],
        view: &view::SINGLE,
        label: "Risk of one asset",
        desc: "Volatility, drawdown, value at risk and expected shortfall of one dataset.",
    },
    Action {
        id: "stats",
        family: "quant",
        arity: Arity::One,
        exec: quant("/api/quant/stats", Shape::One),
        params: &[
            FROM,
            UNTIL,
            unit(p("lags", Kind::Integer, false, Init::Int(20)), Unit::Periods),
            unit(p("risk_free", Kind::Number, false, Init::Num(0.0)), Unit::PercentAsFraction),
            p("benchmark_sharpe", Kind::Number, false, Init::Num(0.0)),
        ],
        view: &view::STATS,
        label: "Return statistics",
        desc: "Distribution, serial dependence, Hurst, unit-root tests and Sharpe significance.",
    },
    Action {
        id: "volatility",
        family: "quant",
        arity: Arity::One,
        exec: quant("/api/quant/volatility", Shape::One),
        params: &[
            FROM,
            UNTIL,
            unit(p("window", Kind::Integer, false, Init::Int(21)), Unit::Bars),
            unit(p("horizon", Kind::Integer, false, Init::Int(21)), Unit::Bars),
        ],
        view: &view::VOLATILITY,
        label: "Volatility",
        desc: "Range estimators, volatility cones and a GARCH forecast.",
    },
    Action {
        id: "regimes",
        family: "quant",
        arity: Arity::One,
        exec: quant("/api/quant/regimes", Shape::One),
        params: &[FROM, UNTIL, p("states", Kind::Integer, false, Init::Int(2))],
        view: &view::REGIMES,
        label: "Regimes",
        desc: "Hidden Markov regimes of the period returns.",
    },
    Action {
        id: "pairs",
        family: "quant",
        arity: Arity::Two,
        exec: quant("/api/quant/pairs", Shape::Ids),
        params: &[
            MEASURE,
            unit(p("window", Kind::Integer, false, Init::Int(60)), Unit::Bars),
            unit(p("max_lag", Kind::Integer, false, Init::Int(5)), Unit::Periods),
            p("log", Kind::Bool, false, Init::Flag(true)),
        ],
        view: &view::PAIRS,
        label: "Pair",
        desc: "Cointegration, spread, rolling correlation, lead and lag of two datasets.",
    },
    Action {
        id: "basket",
        family: "quant",
        arity: Arity::Many,
        exec: quant("/api/quant/basket", Shape::Ids),
        params: &[
            MEASURE,
            choice("linkage", false, Init::Text("single"), &["single", "complete", "average", "ward"]),
        ],
        view: &view::BASKET,
        label: "Basket",
        desc: "Principal components, clustering, HRP, relative strength and stress windows.",
    },
    Action {
        id: "portfolio",
        family: "quant",
        arity: Arity::Many,
        exec: quant("/api/quant/portfolio", Shape::Ids),
        params: &[
            p("samples", Kind::Integer, false, Init::Int(5000)),
            unit(p("risk_free", Kind::Number, false, Init::Num(0.0)), Unit::PercentAsFraction),
            MEASURE,
        ],
        view: &view::PORTFOLIO,
        label: "Portfolio",
        desc: "Correlation, efficient frontier and risk parity.",
    },
    Action {
        id: "regression",
        family: "quant",
        arity: Arity::Many,
        exec: quant("/api/quant/regression", Shape::Factors),
        params: &[
            MEASURE,
            unit(p("risk_free", Kind::Number, false, Init::Num(0.0)), Unit::PercentAsFraction),
            unit(p("window", Kind::Integer, false, Init::Int(60)), Unit::Bars),
        ],
        view: &view::REGRESSION,
        label: "Factor regression",
        desc: "Alpha, betas, capture and rolling beta of the first dataset on the others.",
    },
    Action {
        id: "voltarget",
        family: "quant",
        arity: Arity::One,
        exec: quant("/api/quant/voltarget", Shape::One),
        params: &[
            FROM,
            UNTIL,
            unit(p("target", Kind::Number, true, Init::Null), Unit::PercentAsFraction),
            unit(p("window", Kind::Integer, false, Init::Int(20)), Unit::Bars),
            choice("estimator", false, Init::Text("rolling"), &["rolling", "ewma"]),
            p("max_leverage", Kind::Number, false, Init::Num(2.0)),
            p("equity", Kind::Number, false, Init::Null),
        ],
        view: &view::VOLTARGET,
        label: "Volatility targeting",
        desc: "Exposure scaled to a target volatility, and its track.",
    },
    // ── proba ──
    Action {
        id: "events",
        family: "proba",
        arity: Arity::One,
        exec: quant("/api/quant/events", Shape::One),
        params: &[
            FROM,
            UNTIL,
            choice("condition.kind", true, Init::Text("big_down"), CONDITIONS),
            when(unit(p("condition.pct", Kind::Number, false, Init::Num(2.0)), Unit::PercentAsFraction), "condition.kind", WITH_PCT),
            when(unit(p("condition.period", Kind::Integer, false, Init::Int(20)), Unit::Bars), "condition.kind", WITH_PERIOD),
            when(p("condition.level", Kind::Number, false, Init::Num(30.0)), "condition.kind", WITH_LEVEL),
            when(p("condition.count", Kind::Integer, false, Init::Int(3)), "condition.kind", WITH_COUNT),
            when(p("condition.mult", Kind::Number, false, Init::Num(2.0)), "condition.kind", WITH_MULT),
            unit(p("horizons", Kind::IntList(6, 500), false, Init::Ints(&[1, 5, 10, 20])), Unit::Bars),
            lab_only(unit(p("key_horizon", Kind::Integer, false, Init::Null), Unit::Bars)),
            unit(p("pre", Kind::Integer, false, Init::Int(10)), Unit::Bars),
            unit(p("post", Kind::Integer, false, Init::Int(20)), Unit::Bars),
            unit(p("min_gap", Kind::Integer, false, Init::Int(1)), Unit::Bars),
        ],
        view: &view::EVENTS,
        label: "Event study",
        desc: "Forward returns after a condition fires, against the baseline.",
    },
    Action {
        id: "kelly",
        family: "proba",
        arity: Arity::None,
        exec: quant("/api/quant/kelly", Shape::Calc),
        params: &[
            unit(p("win_rate", Kind::Number, true, Init::Null), Unit::PercentAsFraction),
            p("avg_win", Kind::Number, true, Init::Null),
            p("avg_loss", Kind::Number, true, Init::Null),
        ],
        view: &view::KELLY,
        label: "Kelly sizing",
        desc: "Kelly fractions from a win rate and the average win and loss.",
    },
    Action {
        id: "ruin",
        family: "proba",
        arity: Arity::None,
        exec: quant("/api/quant/ruin", Shape::Calc),
        params: &[
            unit(p("win_rate", Kind::Number, true, Init::Null), Unit::PercentAsFraction),
            p("payoff", Kind::Number, true, Init::Null),
            unit(p("risk", Kind::Number, true, Init::Null), Unit::PercentAsFraction),
            unit(p("ruin", Kind::Number, true, Init::Null), Unit::PercentAsFraction),
            choice("sizing", true, Init::Text("fixed"), &["fixed", "fractional"]),
            p("horizon", Kind::Integer, false, Init::Int(1000)),
            p("paths", Kind::Integer, false, Init::Int(20_000)),
        ],
        view: &view::RUIN,
        label: "Risk of ruin",
        desc: "Probability of reaching a drawdown that counts as ruin.",
    },
    // ── discover ──
    Action {
        id: "profile",
        family: "discover",
        arity: Arity::One,
        exec: Exec::Lab,
        params: &[FROM, UNTIL],
        view: &view::PROFILE,
        label: "Asset profile",
        desc: "Return and risk, distribution, dependence, volatility regime, trend, seasonality and liquidity of one asset.",
    },
    Action {
        id: "similar",
        family: "discover",
        arity: Arity::One,
        exec: Exec::Lab,
        params: &[
            choice("scope", false, Init::Text("universe"), &["universe", "catalog"]),
            when(p("universe_id", Kind::Ref(RefKind::Universe), false, Init::Null), "scope", &["universe"]),
            p("top", Kind::Integer, false, Init::Int(10)),
            choice("method", false, Init::Text("both"), &["correlation", "features", "both"]),
            unit(p("window", Kind::Integer, false, Init::Null), Unit::Periods),
        ],
        view: &view::SIMILAR,
        label: "Similar assets",
        desc: "Datasets of the same timeframe ranked by return correlation and by distance between their profiles.",
    },
    // ── signals ──
    Action {
        id: "signal_scan",
        family: "signals",
        arity: Arity::OneOrMore,
        exec: Exec::Lab,
        params: &[
            p("signal", Kind::Form(&SIGNAL_FORM), true, Init::Null),
            unit(p("horizons", Kind::IntList(3, 500), false, Init::Ints(&[1, 5, 20])), Unit::Bars),
            p("save_as_scanner", Kind::Bool, false, Init::Flag(false)),
        ],
        view: &view::SIGNAL_SCAN,
        label: "Signal scan",
        desc: "Where one Scanner signal held over the history of each asset, and what followed.",
    },
    // ── ideas ──
    Action {
        id: "backtest",
        family: "ideas",
        arity: Arity::OneOrMore,
        exec: Exec::Lab,
        params: &[p("strategy", Kind::Form(&STRATEGY_FORM), true, Init::Null), FROM, UNTIL, p("save", Kind::Bool, false, Init::Flag(false))],
        view: &view::BACKTEST,
        label: "Backtest",
        desc: "One strategy run over each asset: a saved one by the Backtest module, a simple condition rule in the Lab.",
    },
    // ── fundamentals ──
    Action {
        id: "fundamentals_company",
        family: "fundamentals",
        arity: Arity::None,
        exec: Exec::Lab,
        params: &[p("ticker", Kind::Ref(RefKind::Ticker), true, Init::Null)],
        view: &view::FUNDAMENTALS_COMPANY,
        label: "Company fundamentals",
        desc: "Ratios, revenue, income, margins and growth of a company stored in Fundamentals.",
    },
    Action {
        id: "fundamentals_macro",
        family: "fundamentals",
        arity: Arity::None,
        exec: Exec::Lab,
        params: &[p("series", Kind::Ref(RefKind::Series), true, Init::Null), FROM, UNTIL],
        view: &view::FUNDAMENTALS_MACRO,
        label: "Macro series",
        desc: "A stored macro series: latest value, change and history.",
    },
    Action {
        id: "fundamentals_compare",
        family: "fundamentals",
        arity: Arity::None,
        exec: Exec::Lab,
        params: &[p("tickers", Kind::List, true, Init::Null)],
        view: &view::FUNDAMENTALS_COMPARE,
        label: "Companies side by side",
        desc: "Ratios of several companies stored in Fundamentals, side by side.",
    },
];

pub fn find(id: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|a| a.id == id)
}

/// The English label of an action id, the id itself when it is not in the catalog (`code`,
/// `agent`).
pub fn label_of(id: &str) -> &str {
    match id {
        "code" => "Code run",
        "agent" => "Agent run",
        _ => find(id).map(|a| a.label).unwrap_or(id),
    }
}

/// One parameter as the catalog shows it. `suffix` names its label and help keys.
fn param_json(p: &Param, suffix: &str) -> Value {
    let (label, help) = texts::param(suffix).unwrap_or(("", ""));
    let mut v = json!({
        "key": p.key,
        "type": p.kind.as_str(),
        "required": p.required,
        "default": p.default.value(),
        "label_key": format!("lab.params.{suffix}"),
        "label": label,
        "help_key": format!("lab.help.{suffix}"),
        "help": help,
    });
    if let Some(u) = p.unit {
        v["unit"] = json!(u.as_str());
    }
    match p.kind {
        Kind::Enum => {
            v["options"] = json!(p.options);
            v["option_labels"] = json!(p
                .options
                .iter()
                .map(|o| {
                    let (key, label) = texts::option(p.choice, o);
                    json!({ "value": o, "label_key": key, "label": label })
                })
                .collect::<Vec<_>>());
        }
        Kind::Ref(r) => v["ref"] = json!(r.as_str()),
        Kind::IntList(max, hi) => {
            v["max_items"] = json!(max);
            v["min_value"] = json!(1);
            v["max_value"] = json!(hi);
        }
        Kind::Timeframe => v["format"] = json!("timeframe"),
        Kind::Form(f) => {
            v["discriminator"] = json!(f.discriminator);
            v["variants"] = json!(f
                .variants
                .iter()
                .map(|var| {
                    let (key, label) = texts::variant(f.key, var.id);
                    json!({
                        "id": var.id,
                        "label_key": key,
                        "label": label,
                        "fields": var.fields.iter().map(|x| param_json(x, &field_suffix(f, var, x))).collect::<Vec<_>>(),
                    })
                })
                .collect::<Vec<_>>());
        }
        _ => {}
    }
    if p.lab_only {
        v["lab_only"] = json!(true);
    }
    if let Some(w) = p.when {
        v["when"] = json!({ "key": w.key, "in": w.any });
    }
    v
}

/// The label suffix of a form field.
pub fn field_suffix(f: &Form, var: &Variant, field: &Param) -> String {
    format!("{}_{}_{}", f.key, var.id, field.key)
}

/// One action as the catalog serves it.
pub fn action_json(a: &Action) -> Value {
    let params: Vec<Value> = a.params.iter().map(|p| param_json(p, &texts::suffix(a.id, p.key))).collect();
    json!({
        "id": a.id,
        "family": a.family,
        "label_key": format!("lab.actions.{}.label", a.id),
        "desc_key": format!("lab.actions.{}.desc", a.id),
        "label": a.label,
        "desc": a.desc,
        "arity": a.arity.as_str(),
        "min_datasets": a.arity.min_datasets(),
        "params": params,
        "view": view::to_json(a.id, a.view),
    })
}

/// The catalog as the page reads it.
pub fn catalog() -> Vec<Value> {
    ACTIONS.iter().map(action_json).collect()
}

/// An example call of an action: its required parameters with their defaults (a form with its
/// first variant that needs no id), for the agent's schema tool.
pub fn example(a: &Action) -> Value {
    let mut params = Map::new();
    for p in a.params {
        match p.kind {
            Kind::Form(f) => {
                let var = f.variants.iter().find(|v| v.fields.iter().all(|x| !matches!(x.kind, Kind::Ref(_) | Kind::Object))).unwrap_or(&f.variants[0]);
                let mut o = Map::new();
                o.insert(f.discriminator.into(), json!(var.id));
                for x in var.fields.iter().filter(|x| x.when.is_none() || x.required) {
                    let d = x.default.value();
                    if !d.is_null() {
                        o.insert(x.key.into(), d);
                    }
                }
                params.insert(p.key.into(), Value::Object(o));
            }
            _ if p.required => {
                let d = p.default.value();
                params.insert(p.key.into(), if d.is_null() { json!(format!("<{}>", p.kind.as_str())) } else { d });
            }
            _ => {}
        }
    }
    let ids: Vec<String> = (0..a.arity.min_datasets()).map(|i| format!("<dataset id {}>", i + 1)).collect();
    json!({ "action_id": a.id, "dataset_ids": ids, "params": params })
}

/// A date parameter as an RFC 3339 instant: a plain day is its start (`from`) or its end
/// (`until`), UTC. `None` when the text is neither form.
pub fn normalize_date(key: &str, s: &str) -> Option<String> {
    let s = s.trim();
    if time::OffsetDateTime::parse(s, &Rfc3339).is_ok() {
        return Some(s.to_string());
    }
    let fmt = time::macros::format_description!("[year]-[month]-[day]");
    let d = time::Date::parse(s, &fmt).ok()?;
    let end = key.ends_with("until") || key.ends_with("to");
    Some(if end { format!("{d}T23:59:59Z") } else { format!("{d}T00:00:00Z") })
}

/// A number given as a number or as a numeric text.
fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
    .filter(|x| x.is_finite())
}

/// A whole number of 0 or more given as a number or as a numeric text.
fn whole(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64().or_else(|| n.as_f64().filter(|x| x.fract() == 0.0 && *x >= 0.0).map(|x| x as u64)),
        Value::String(s) => s.trim().parse::<u64>().ok(),
        _ => None,
    }
}

/// The whole numbers of an int list: a list of numbers or numeric texts, or one text of
/// numbers separated by commas or spaces.
fn int_list(name: &str, v: &Value, max: usize, hi: u64) -> Result<Vec<u64>, String> {
    let items: Vec<Value> = match v {
        Value::Array(a) => a.clone(),
        Value::String(s) => s.split([',', ' ', ';']).filter(|x| !x.trim().is_empty()).map(|x| json!(x.trim())).collect(),
        Value::Number(_) => vec![v.clone()],
        _ => return Err(format!("{name} must be a list of whole numbers, such as [1, 5, 20]")),
    };
    let mut out: Vec<u64> = Vec::new();
    for x in &items {
        let n = whole(x).ok_or_else(|| format!("{name}: {x} is not a whole number (give numbers from 1 to {hi})"))?;
        if !(1..=hi).contains(&n) {
            return Err(format!("{name}: {n} is outside 1 to {hi}"));
        }
        if !out.contains(&n) {
            out.push(n);
        }
    }
    if out.len() > max {
        return Err(format!("{name}: at most {max} values, {} given", out.len()));
    }
    out.sort_unstable();
    Ok(out)
}

/// Check one value against its parameter, normalised: a date becomes RFC 3339, a number given
/// as text a number, a percent the fraction its endpoint reads. The reason when it does not
/// fit. `name` is how the error names it (`signal.pct`).
fn fit(name: &str, p: &Param, v: &Value) -> Result<Value, String> {
    let to_wire = |x: f64| if p.unit == Some(Unit::PercentAsFraction) { x / 100.0 } else { x };
    match p.kind {
        Kind::Number => number(v).map(|x| json!(to_wire(x))).ok_or_else(|| format!("{name} must be a number")),
        Kind::Integer => whole(v).map(|n| json!(n)).ok_or_else(|| format!("{name} must be a whole number, 0 or more")),
        Kind::Str => v.as_str().map(|s| json!(s.trim())).ok_or_else(|| format!("{name} must be text")),
        Kind::Bool => v.as_bool().map(Value::Bool).ok_or_else(|| format!("{name} must be true or false")),
        Kind::Enum => match v.as_str().map(str::trim) {
            Some(s) if p.options.contains(&s) => Ok(json!(s)),
            Some("calendar") if p.choice == "scanner_event" => Err(crate::scanner::events::CALENDAR_REFUSAL.to_string()),
            _ => Err(format!("{name} must be one of: {}", p.options.join(", "))),
        },
        Kind::List => {
            let items: Option<Vec<String>> = match v {
                Value::Array(a) => a.iter().map(|x| x.as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())).collect(),
                Value::String(s) => Some(s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()),
                _ => None,
            };
            items.filter(|i| !i.is_empty()).map(|i| json!(i)).ok_or_else(|| format!("{name} must be a list of texts, none empty"))
        }
        Kind::IntList(max, hi) => int_list(name, v, max, hi).map(|l| json!(l)),
        Kind::Object => match v {
            Value::Object(_) => Ok(v.clone()),
            Value::String(s) => match serde_json::from_str::<Value>(s) {
                Ok(o @ Value::Object(_)) => Ok(o),
                _ => Err(format!("{name} must be a JSON object")),
            },
            _ => Err(format!("{name} must be a JSON object")),
        },
        Kind::Date => v
            .as_str()
            .and_then(|s| normalize_date(p.key, s))
            .map(Value::String)
            .ok_or_else(|| format!("{name} must be a date, YYYY-MM-DD or RFC 3339")),
        Kind::Timeframe => {
            let s = v.as_str().map(str::trim).unwrap_or("");
            if matches!(s, "auto" | "stored") || crate::timeframe::Timeframe::parse(s).is_ok() {
                Ok(json!(s))
            } else {
                Err(format!(
                    "{name} must be auto, stored, or a timeframe such as 1d, 1w or 1M (a number then a unit: m, h, d, w, M), not {v}"
                ))
            }
        }
        Kind::Ref(r) => {
            let Some(s) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) else {
                return Err(format!("{name} must name a {}", r.as_str()));
            };
            if r.is_id() && s.parse::<Uuid>().is_err() {
                return Err(format!("{name} must be a {} id or its exact name: pick one from its list", r.as_str()));
            }
            Ok(json!(s))
        }
        Kind::Form(f) => fit_form(name, f, v),
    }
}

/// Whether a field of a form, or a parameter, is read given the values around it.
fn active_in(when: Option<When>, values: &Map<String, Value>, siblings: &[Param]) -> bool {
    let Some(w) = when else { return true };
    let current = values.get(w.key).filter(|v| !v.is_null()).cloned().or_else(|| {
        siblings.iter().find(|q| q.key == w.key).map(|q| q.default.value()).filter(|v| !v.is_null())
    });
    current.as_ref().and_then(Value::as_str).is_some_and(|s| w.any.contains(&s.trim()))
}

/// A value absent for the builder: null, or an empty text.
fn absent(v: &Value) -> bool {
    v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty())
}

/// A form value checked against its variant: the discriminator, then each field read under
/// its `when` (a default for the missing ones), units converted. Unknown fields are refused.
fn fit_form(name: &str, f: &Form, v: &Value) -> Result<Value, String> {
    let Some(obj) = v.as_object() else {
        return Err(format!("{name} must be an object with {}: one of {}", f.discriminator, f.ids()));
    };
    let Some(id) = obj.get(f.discriminator).and_then(Value::as_str).map(str::trim) else {
        return Err(format!("{name}.{} is required: one of {}", f.discriminator, f.ids()));
    };
    let var = f
        .variant(id)
        .ok_or_else(|| format!("{name}.{} must be one of {}, not {id}", f.discriminator, f.ids()))?;
    if let Some(k) = obj.keys().find(|k| k.as_str() != f.discriminator && !var.fields.iter().any(|x| x.key == k.as_str())) {
        let fields: Vec<&str> = var.fields.iter().map(|x| x.key).collect();
        return Err(format!("{name}: the {id} variant has no field {k} (its fields: {})", fields.join(", ")));
    }
    let mut out = Map::new();
    out.insert(f.discriminator.into(), json!(id));
    for x in var.fields {
        if !active_in(x.when, obj, var.fields) {
            continue;
        }
        let field = format!("{name}.{}", x.key);
        let given = obj.get(x.key).filter(|v| !absent(v));
        let val = match given {
            Some(v) => v.clone(),
            None => match x.default.value() {
                Value::Null if x.required => return Err(format!("{field} is required")),
                Value::Null => continue,
                d => d,
            },
        };
        out.insert(x.key.into(), fit(&field, x, &val)?);
    }
    Ok(Value::Object(out))
}

/// Put `v` at a dotted `key` inside `body`.
fn put(body: &mut Map<String, Value>, key: &str, v: Value) {
    match key.split_once('.') {
        None => {
            body.insert(key.to_string(), v);
        }
        Some((head, rest)) => {
            let child = body.entry(head.to_string()).or_insert_with(|| json!({}));
            if let Some(obj) = child.as_object_mut() {
                put(obj, rest, v);
            }
        }
    }
}

/// How many datasets the arity wants, as a sentence for a refusal. `None` when `n` fits.
fn arity_misfit(a: Arity, n: usize) -> Option<&'static str> {
    match a {
        Arity::None if n != 0 => Some("takes no dataset"),
        Arity::One if n != 1 => Some("takes exactly one dataset"),
        Arity::Two if n != 2 => Some("takes exactly two datasets"),
        Arity::Many if n < 2 => Some("takes two datasets or more"),
        Arity::OneOrMore if n < 1 => Some("takes one dataset or more"),
        _ => None,
    }
}

/// A non empty text, an id or a name.
fn text_of(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

/// A non empty object.
fn object_of(v: Option<&Value>) -> Option<Map<String, Value>> {
    match v {
        Some(Value::Object(o)) if !o.is_empty() => Some(o.clone()),
        Some(Value::String(s)) => match serde_json::from_str::<Value>(s) {
            Ok(Value::Object(o)) if !o.is_empty() => Some(o),
            _ => None,
        },
        _ => None,
    }
}

/// The earlier parameters of a signal scan (`signal_id`, or `builder` and `config`) as its
/// `signal` form.
fn alias_signal(params: &mut Map<String, Value>) -> Result<(), String> {
    let id = params.remove("signal_id");
    let builder = params.remove("builder");
    let config = params.remove("config");
    let (id, builder) = (text_of(id.as_ref()), text_of(builder.as_ref()));
    if id.is_none() && builder.is_none() {
        return Ok(());
    }
    if params.get("signal").is_some_and(|v| !absent(v)) {
        return Err("give signal only (signal_id, builder and config are its older spelling)".into());
    }
    let form = match (id, builder) {
        (Some(_), Some(_)) => return Err("give signal_id (a saved Scanner signal) or builder and config, not both".into()),
        (Some(id), None) => json!({ "source": "saved", "signal_id": id }),
        (None, Some(b)) => match b.as_str() {
            "event" | "pattern" | "time" => {
                let mut o = object_of(config.as_ref()).ok_or_else(|| format!("config is required with builder {b} (the Scanner's shape for it)"))?;
                if b == "time" {
                    // The Scanner keeps the days as a bit mask, Monday = bit 0; the form lists them.
                    if let Some(mask) = o.get("weekdays").and_then(Value::as_i64) {
                        let days: Vec<i64> = (0..7).filter(|d| mask & (1 << d) != 0).map(|d| d + 1).collect();
                        o.insert("weekdays".into(), json!(days));
                    }
                }
                o.insert("source".into(), json!(b));
                Value::Object(o)
            }
            "signal" => {
                return Err("a node-graph or script signal is read saved only: save it in the Scanner, then give its signal_id".into())
            }
            other => return Err(format!("builder must be event, pattern or time (or a saved signal_id), not {other}")),
        },
        (None, None) => unreachable!("checked above"),
    };
    params.insert("signal".into(), form);
    Ok(())
}

/// The earlier parameters of a backtest (`strategy_id`, `settings`) as its `strategy` form. A
/// `settings` sent empty next to a `strategy_id` is ignored.
fn alias_strategy(params: &mut Map<String, Value>) -> Result<(), String> {
    let id = text_of(params.remove("strategy_id").as_ref());
    let raw_settings = params.remove("settings");
    let settings = object_of(raw_settings.as_ref());
    if id.is_none() && settings.is_none() {
        // `settings` alone and empty is the engine settings variant with nothing in it: kept,
        // so the refusal names the empty settings rather than a missing strategy.
        if raw_settings.as_ref().is_some_and(|v| v.is_object()) && !params.get("strategy").is_some_and(|v| !absent(v)) {
            params.insert("strategy".into(), json!({ "source": "settings", "settings": {} }));
        }
        return Ok(());
    }
    if params.get("strategy").is_some_and(|v| !absent(v)) {
        return Err("give strategy only (strategy_id and settings are its older spelling)".into());
    }
    let form = match (id, settings) {
        (Some(_), Some(_)) => return Err("give strategy_id (a saved Backtest strategy) or settings, not both".into()),
        (Some(id), None) => json!({ "source": "saved", "strategy_id": id }),
        (None, Some(s)) => json!({ "source": "settings", "settings": s }),
        (None, None) => unreachable!("checked above"),
    };
    params.insert("strategy".into(), form);
    Ok(())
}

/// A form value as its variant reads it: a plain id or name is the saved variant, an object
/// holding only the saved variant's id field is that variant, and an enum field given as an
/// object `{kind, ...}` (an agent's `condition: {kind, pct}`) is the kind plus its fields.
fn shape_form(f: &Form, v: &mut Value) {
    if let Some(s) = v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string) {
        if let Some(saved) = f.variant("saved") {
            let mut o = Map::new();
            o.insert(f.discriminator.into(), json!("saved"));
            o.insert(saved.fields[0].key.into(), json!(s));
            *v = Value::Object(o);
        }
        return;
    }
    let Some(obj) = v.as_object_mut() else { return };
    if !obj.contains_key(f.discriminator) {
        if let Some(saved) = f.variant("saved").filter(|s| obj.contains_key(s.fields[0].key)) {
            obj.insert(f.discriminator.into(), json!(saved.id));
        }
    }
    let Some(var) = obj.get(f.discriminator).and_then(Value::as_str).and_then(|id| f.variant(id)) else { return };
    let nested: Vec<(String, Map<String, Value>)> = obj
        .iter()
        .filter(|(k, _)| var.fields.iter().any(|x| x.key == k.as_str() && matches!(x.kind, Kind::Enum)))
        .filter_map(|(k, v)| v.as_object().map(|o| (k.clone(), o.clone())))
        .collect();
    for (k, inner) in nested {
        if let Some(kind) = inner.get("kind").cloned() {
            obj.insert(k, kind);
        }
        for (sk, sv) in inner {
            if sk != "kind" && !obj.contains_key(&sk) {
                // `pct` given inside the condition is the form's `pct`.
                obj.insert(sk, sv);
            }
        }
    }
    // Numbers given as text in an int list.
    for x in var.fields {
        if let (Kind::IntList(..), Some(Value::String(s))) = (x.kind, obj.get(x.key)) {
            let parts: Vec<Value> = s.split([',', ' ']).filter(|p| !p.trim().is_empty()).map(|p| json!(p.trim())).collect();
            obj.insert(x.key.into(), json!(parts));
        }
    }
}

/// The parameters as the catalog names them: a nested object for dotted keys flattened
/// (`condition: {kind, pct}` is `condition.kind`, `condition.pct`), the older spellings of a
/// signal scan and a backtest turned into their form, a form given loosely shaped. Unknown
/// keys are refused with the list of the action's keys. Values are not checked here
/// ([`build_body`] does), so what is stored is what was typed.
pub fn normalize(action: &Action, params: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    let mut out = Map::new();
    for (k, v) in params {
        if let Value::Object(inner) = v {
            let own = action.params.iter().any(|p| p.key == k.as_str());
            let prefix = format!("{k}.");
            if !own && action.params.iter().any(|p| p.key.starts_with(&prefix)) {
                for (sk, sv) in inner {
                    out.insert(format!("{k}.{sk}"), sv.clone());
                }
                continue;
            }
        }
        out.insert(k.clone(), v.clone());
    }
    match action.id {
        "signal_scan" => alias_signal(&mut out)?,
        "backtest" => alias_strategy(&mut out)?,
        _ => {}
    }
    for p in action.params {
        if let (Kind::Form(f), Some(v)) = (p.kind, out.get_mut(p.key)) {
            shape_form(f, v);
        }
    }
    if let Some(k) = out.keys().find(|k| !action.params.iter().any(|p| p.key == k.as_str())) {
        let keys: Vec<&str> = action.params.iter().map(|p| p.key).collect();
        return Err(format!(
            "the action {} has no parameter {k}: its parameters are {} (lab_action_schema gives their types)",
            action.id,
            keys.join(", ")
        ));
    }
    Ok(out)
}

/// Every reference a run's parameters hold: `(top-level key, form field or None, kind)`.
pub fn refs(action: &Action, params: &Map<String, Value>) -> Vec<(String, Option<String>, RefKind)> {
    let mut out = Vec::new();
    for p in action.params {
        match p.kind {
            Kind::Ref(r) if r.is_id() => {
                if params.get(p.key).is_some_and(|v| !absent(v)) {
                    out.push((p.key.to_string(), None, r));
                }
            }
            Kind::Form(f) => {
                let Some(obj) = params.get(p.key).and_then(Value::as_object) else { continue };
                let Some(var) = obj.get(f.discriminator).and_then(Value::as_str).and_then(|id| f.variant(id)) else { continue };
                for x in var.fields {
                    if let Kind::Ref(r) = x.kind {
                        if r.is_id() && obj.get(x.key).is_some_and(|v| !absent(v)) {
                            out.push((p.key.to_string(), Some(x.key.to_string()), r));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// What a form value becomes in the body a Lab computation reads.
fn form_body(key: &str, v: Value, body: &mut Map<String, Value>) {
    let Some(mut o) = v.as_object().cloned() else { return };
    let source = o.remove("source").and_then(|s| s.as_str().map(str::to_string)).unwrap_or_default();
    match (key, source.as_str()) {
        ("signal", "saved") => {
            body.insert("signal_id".into(), o.remove("signal_id").unwrap_or(Value::Null));
        }
        ("signal", builder) => {
            if builder == "time" {
                if let Some(days) = o.remove("weekdays").and_then(|d| d.as_array().cloned()) {
                    let mask: i64 = days.iter().filter_map(Value::as_i64).map(|d| 1i64 << (d - 1)).sum();
                    o.insert("weekdays".into(), json!(mask));
                }
            }
            body.insert("builder".into(), json!(builder));
            body.insert("config".into(), Value::Object(o));
        }
        ("strategy", "saved") => {
            body.insert("strategy_id".into(), o.remove("strategy_id").unwrap_or(Value::Null));
        }
        ("strategy", "settings") => {
            body.insert("settings".into(), o.remove("settings").unwrap_or(Value::Null));
        }
        ("strategy", "condition_hold") => {
            let mut condition = Map::new();
            condition.insert("kind".into(), o.remove("condition").unwrap_or(Value::Null));
            for k in ["pct", "period", "level", "count", "mult"] {
                if let Some(x) = o.remove(k) {
                    condition.insert(k.into(), x);
                }
            }
            body.insert(
                "rule".into(),
                json!({
                    "direction": o.remove("direction"),
                    "condition": condition,
                    "hold": o.remove("hold"),
                    "stop": o.remove("stop_pct"),
                    "target": o.remove("target_pct"),
                }),
            );
        }
        _ => {
            body.insert(key.into(), Value::Object(o));
        }
    }
}

/// The request body for `action` over `dataset_ids` with `params`. A refusal names the
/// field and what it expects. The parameters are normalised first ([`normalize`]); missing
/// ones take their default; an empty text is absent; a conditional parameter is left out
/// while its condition does not hold; a percent becomes the fraction its endpoint reads. A
/// Lab action's body is its parameters plus `dataset_ids`, its forms turned into the fields
/// its computation reads.
pub fn build_body(action: &Action, dataset_ids: &[Uuid], params: &Map<String, Value>) -> Result<Value, String> {
    if let Some(why) = arity_misfit(action.arity, dataset_ids.len()) {
        return Err(format!("the action {} {why}", action.id));
    }
    let params = normalize(action, params)?;
    let mut body = Map::new();
    for p in action.params {
        if !active_in(p.when, &params, action.params) {
            continue;
        }
        if p.lab_only && matches!(action.exec, Exec::Quant { .. }) {
            continue;
        }
        let given = params.get(p.key).filter(|v| !absent(v));
        let v = match given {
            Some(v) => v.clone(),
            None => match p.default.value() {
                Value::Null if p.required => return Err(format!("{} is required", p.key)),
                Value::Null => continue,
                d => d,
            },
        };
        let v = fit(p.key, p, &v)?;
        match p.kind {
            Kind::Form(_) => form_body(p.key, v, &mut body),
            _ => put(&mut body, p.key, v),
        }
    }
    match action.exec {
        Exec::Lab => {
            body.insert("dataset_ids".into(), json!(dataset_ids));
        }
        Exec::Quant { shape, .. } => match shape {
            Shape::Calc => {}
            Shape::One => {
                body.insert("dataset_id".into(), json!(dataset_ids[0]));
            }
            Shape::Ids => {
                body.insert("dataset_ids".into(), json!(dataset_ids));
            }
            Shape::Factors => {
                body.insert("dataset_id".into(), json!(dataset_ids[0]));
                body.insert("factor_ids".into(), json!(&dataset_ids[1..]));
            }
        },
    }
    Ok(Value::Object(body))
}

/// Every label key of the catalog the page needs, with its English text: action labels and
/// descriptions, parameter labels and helps, option and variant labels, then each view's keys.
#[cfg(test)]
pub fn english_labels() -> Vec<(String, String)> {
    let mut out = Vec::new();
    fn params_of(out: &mut Vec<(String, String)>, action: &str, ps: &[Param], form: Option<(&Form, &Variant)>) {
        for p in ps {
            let suffix = match form {
                Some((f, var)) => field_suffix(f, var, p),
                None => texts::suffix(action, p.key),
            };
            let (label, help) = texts::param(&suffix).unwrap_or(("", ""));
            out.push((format!("lab.params.{suffix}"), label.to_string()));
            out.push((format!("lab.help.{suffix}"), help.to_string()));
            for o in p.options {
                let (k, l) = texts::option(p.choice, o);
                out.push((k, l.to_string()));
            }
            if let Kind::Form(f) = p.kind {
                for var in f.variants {
                    let (k, l) = texts::variant(f.key, var.id);
                    out.push((k, l.to_string()));
                    params_of(out, action, var.fields, Some((f, var)));
                }
            }
        }
    }
    for a in ACTIONS {
        out.push((format!("lab.actions.{}.label", a.id), a.label.to_string()));
        out.push((format!("lab.actions.{}.desc", a.id), a.desc.to_string()));
        params_of(&mut out, a.id, a.params, None);
        for (k, l) in view::labels(a.id, a.view) {
            out.push((k, l.to_string()));
        }
        if a.id == "events" {
            for (k, l) in super::batch::horizon_labels() {
                out.push((k, l.to_string()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn ids_are_unique_and_quant_actions_post_to_quant() {
        let mut ids: Vec<&str> = ACTIONS.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), ACTIONS.len());
        for a in ACTIONS {
            match a.exec {
                Exec::Quant { endpoint, .. } => {
                    assert!(endpoint.starts_with("/api/quant/"));
                    assert!(matches!(a.family, "quant" | "proba"), "{}", a.id);
                }
                Exec::Lab => assert!(!matches!(a.family, "quant" | "proba"), "{}", a.id),
            }
        }
    }

    #[test]
    fn each_body_reads_as_its_endpoint_request() {
        use crate::quant_api as q;
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        let empty = Map::new();
        let one = [a];
        let two = [a, b];
        let three = [a, b, c];
        let body = |id: &str, ids: &[Uuid], params: &Map<String, Value>| build_body(find(id).unwrap(), ids, params).unwrap();
        serde_json::from_value::<q::SingleBody>(body("single", &one, &empty)).unwrap();
        serde_json::from_value::<q::StatsBody>(body("stats", &one, &empty)).unwrap();
        serde_json::from_value::<q::VolatilityBody>(body("volatility", &one, &empty)).unwrap();
        serde_json::from_value::<q::RegimesBody>(body("regimes", &one, &empty)).unwrap();
        serde_json::from_value::<q::PairsBody>(body("pairs", &two, &empty)).unwrap();
        serde_json::from_value::<q::BasketBody>(body("basket", &three, &empty)).unwrap();
        serde_json::from_value::<q::PortfolioBody>(body("portfolio", &three, &empty)).unwrap();
        serde_json::from_value::<q::RegressionBody>(body("regression", &three, &empty)).unwrap();
        serde_json::from_value::<q::VolTargetBody>(body("voltarget", &one, &obj(json!({ "target": 10 })))).unwrap();
        for kind in CONDITIONS {
            let params = obj(json!({ "condition.kind": kind }));
            serde_json::from_value::<q::EventsBody>(body("events", &one, &params)).unwrap();
        }
        let k = obj(json!({ "win_rate": 50, "avg_win": 2.0, "avg_loss": 1.0 }));
        serde_json::from_value::<q::KellyBody>(body("kelly", &[], &k)).unwrap();
        let r = obj(json!({ "win_rate": 50, "payoff": 2.0, "risk": 1, "ruin": 50 }));
        serde_json::from_value::<q::RuinBody>(body("ruin", &[], &r)).unwrap();
    }

    #[test]
    fn a_percent_is_typed_and_the_endpoint_gets_a_fraction() {
        let one = [Uuid::new_v4()];
        let events = find("events").unwrap();
        // The page's dotted key and the agent's nested object give the same body.
        let ui = build_body(events, &one, &obj(json!({ "condition.kind": "big_down", "condition.pct": 2 }))).unwrap();
        let agent = build_body(events, &one, &obj(json!({ "condition": { "kind": "big_down", "pct": "2" } }))).unwrap();
        assert_eq!(ui["condition"], json!({ "kind": "big_down", "pct": 0.02 }));
        assert_eq!(agent["condition"], ui["condition"]);
        // What is stored is what was typed.
        let stored = normalize(events, &obj(json!({ "condition": { "kind": "big_down", "pct": 2 } }))).unwrap();
        assert_eq!(stored["condition.pct"], 2);
        assert_eq!(build_body(find("single").unwrap(), &one, &Map::new()).unwrap()["confidence"], 0.95);
        let vt = build_body(find("voltarget").unwrap(), &one, &obj(json!({ "target": 10 }))).unwrap();
        assert!((vt["target"].as_f64().unwrap() - 0.1).abs() < 1e-12);
        // The Scanner reads percents: its move stays as typed.
        let scan = build_body(
            find("signal_scan").unwrap(),
            &one,
            &obj(json!({ "signal": { "source": "event", "kind": "gap", "pct": 2, "direction": "up" } })),
        )
        .unwrap();
        assert_eq!(scan["builder"], "event");
        assert_eq!(scan["config"], json!({ "kind": "gap", "pct": 2.0, "direction": "up" }));
        crate::scanner::eval::parse("event", &scan["config"]).unwrap();
    }

    #[test]
    fn horizons_are_whole_numbers_given_any_way() {
        let one = [Uuid::new_v4()];
        let events = find("events").unwrap();
        let v = build_body(events, &one, &Map::new()).unwrap();
        assert_eq!(v["horizons"], json!([1, 5, 10, 20]));
        assert!(v.get("key_horizon").is_none(), "a Lab-only parameter never reaches the endpoint");
        let v = build_body(events, &one, &obj(json!({ "horizons": ["10", 2, "2"] }))).unwrap();
        assert_eq!(v["horizons"], json!([2, 10]));
        let v = build_body(events, &one, &obj(json!({ "horizons": "5, 1" }))).unwrap();
        assert_eq!(v["horizons"], json!([1, 5]));
        let e = build_body(events, &one, &obj(json!({ "horizons": [1, 2, 3, 4, 5, 6, 7] }))).unwrap_err();
        assert!(e.contains("at most 6"), "{e}");
        assert!(build_body(events, &one, &obj(json!({ "horizons": ["x"] }))).unwrap_err().contains("x"));
        let scan = find("signal_scan").unwrap();
        let sig = json!({ "source": "pattern", "kind": "doji" });
        assert!(build_body(scan, &one, &obj(json!({ "signal": sig, "horizons": [1, 2, 3, 4] }))).unwrap_err().contains("at most 3"));
    }

    #[test]
    fn regression_puts_the_first_dataset_against_the_rest() {
        let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
        let v = build_body(find("regression").unwrap(), &ids, &Map::new()).unwrap();
        assert_eq!(v["dataset_id"], json!(ids[0]));
        assert_eq!(v["factor_ids"], json!(&ids[1..]));
    }

    #[test]
    fn refusals_name_what_is_wrong() {
        let one = [Uuid::new_v4()];
        let single = find("single").unwrap();
        assert!(build_body(single, &[], &Map::new()).unwrap_err().contains("exactly one"));
        let e = build_body(single, &one, &obj(json!({ "nope": 1 }))).unwrap_err();
        assert!(e.contains("nope") && e.contains("confidence, from, until"), "{e}");
        assert!(build_body(single, &one, &obj(json!({ "confidence": "high" }))).unwrap_err().contains("confidence"));
        let vt = find("voltarget").unwrap();
        assert!(build_body(vt, &one, &Map::new()).unwrap_err().contains("target is required"));
        let regimes = find("regimes").unwrap();
        assert!(build_body(regimes, &one, &obj(json!({ "states": -1 }))).unwrap_err().contains("states"));
        let basket = find("basket").unwrap();
        assert!(build_body(basket, &one, &Map::new()).is_err());
        assert!(build_body(basket, &[one[0], one[0]], &obj(json!({ "linkage": "nearest" }))).unwrap_err().contains("linkage"));
        let e = build_body(basket, &[one[0], one[0]], &obj(json!({ "measure": "weekly" }))).unwrap_err();
        assert!(e.contains("measure must be auto, stored, or a timeframe"), "{e}");
        assert!(!e.contains("unknown timeframe unit"));
        assert!(build_body(basket, &[one[0], one[0]], &obj(json!({ "measure": "1w" }))).is_ok());
        let scan = find("signal_scan").unwrap();
        assert!(build_body(scan, &[], &Map::new()).unwrap_err().contains("one dataset or more"));
        assert!(build_body(scan, &one, &Map::new()).unwrap_err().contains("signal is required"));
        let e = build_body(scan, &one, &obj(json!({ "signal": { "source": "event", "kind": "calendar" } }))).unwrap_err();
        assert!(e.contains("calendar event cannot be judged"), "{e}");
        let e = build_body(scan, &one, &obj(json!({ "builder": "signal", "config": { "conditions": [] } }))).unwrap_err();
        assert!(e.contains("saved only"), "{e}");
        let e = build_body(scan, &one, &obj(json!({ "signal": { "source": "event", "kind": "gap", "nope": 1 } }))).unwrap_err();
        assert!(e.contains("no field nope"), "{e}");
        let fc = find("fundamentals_company").unwrap();
        assert!(build_body(fc, &[], &Map::new()).unwrap_err().contains("ticker is required"));
        assert!(build_body(single, &one, &obj(json!({ "from": "01/02/2024" }))).unwrap_err().contains("YYYY-MM-DD"));
        let bt = find("backtest").unwrap();
        let e = build_body(bt, &one, &obj(json!({ "strategy_id": Uuid::nil(), "settings": { "mode": "long" } }))).unwrap_err();
        assert!(e.contains("not both"), "{e}");
    }

    #[test]
    fn older_spellings_and_loose_forms_read_as_the_form() {
        let one = [Uuid::new_v4()];
        let id = Uuid::new_v4().to_string();
        let bt = find("backtest").unwrap();
        // A strategy id with an empty settings object: the settings are ignored.
        let v = build_body(bt, &one, &obj(json!({ "strategy_id": id, "settings": {} }))).unwrap();
        assert_eq!(v["strategy_id"], json!(id));
        assert!(v.get("settings").is_none());
        let v = build_body(bt, &one, &obj(json!({ "strategy": id }))).unwrap();
        assert_eq!(v["strategy_id"], json!(id));
        let v = build_body(
            bt,
            &one,
            &obj(json!({ "strategy": { "source": "condition_hold", "condition": { "kind": "big_down", "pct": 3 }, "hold": "10", "stop_pct": 5 } })),
        )
        .unwrap();
        assert_eq!(
            v["rule"],
            json!({ "direction": "long", "condition": { "kind": "big_down", "pct": 0.03 }, "hold": 10, "stop": 0.05, "target": null })
        );
        let scan = find("signal_scan").unwrap();
        let v = build_body(scan, &one, &obj(json!({ "signal_id": id }))).unwrap();
        assert_eq!(v["signal_id"], json!(id));
        let v = build_body(scan, &one, &obj(json!({ "builder": "time", "config": { "weekdays": 31, "at": "09:30" } }))).unwrap();
        assert_eq!(v["config"], json!({ "weekdays": 31, "at": "09:30" }));
        crate::scanner::eval::parse("time", &v["config"]).unwrap();
        let v = build_body(scan, &one, &obj(json!({ "signal": { "source": "pattern", "kind": "consolidation" } }))).unwrap();
        assert_eq!(v["config"], json!({ "kind": "consolidation", "bars": 20, "max_range_pct": 3.0 }));
        crate::scanner::eval::parse("pattern", &v["config"]).unwrap();
        for kind in SCANNER_EVENTS {
            let v = build_body(scan, &one, &obj(json!({ "signal": { "source": "event", "kind": kind } }))).unwrap();
            crate::scanner::eval::parse("event", &v["config"]).unwrap_or_else(|e| panic!("{kind}: {e}"));
        }
        for kind in SCANNER_PATTERNS {
            let v = build_body(scan, &one, &obj(json!({ "signal": { "source": "pattern", "kind": kind } }))).unwrap();
            crate::scanner::eval::parse("pattern", &v["config"]).unwrap_or_else(|e| panic!("{kind}: {e}"));
        }
    }

    #[test]
    fn empty_text_is_absent_and_nested_keys_nest() {
        let one = [Uuid::new_v4()];
        let v = build_body(find("events").unwrap(), &one, &obj(json!({ "from": "", "condition.kind": "rsi_below" }))).unwrap();
        assert!(v.get("from").is_none());
        assert_eq!(v["condition"]["kind"], "rsi_below");
        assert_eq!(v["condition"]["period"], 20);
    }

    #[test]
    fn conditional_params_follow_their_condition() {
        let one = [Uuid::new_v4()];
        let events = find("events").unwrap();
        // The default condition (big_down) reads pct only.
        let v = build_body(events, &one, &Map::new()).unwrap();
        assert_eq!(v["condition"], json!({ "kind": "big_down", "pct": 0.02 }));
        // A field another condition reads is dropped even when sent.
        let v = build_body(events, &one, &obj(json!({ "condition.kind": "streak_up", "condition.pct": 0.5 }))).unwrap();
        assert_eq!(v["condition"], json!({ "kind": "streak_up", "count": 3 }));
        let v = build_body(events, &one, &obj(json!({ "condition.kind": "volume_spike" }))).unwrap();
        assert_eq!(v["condition"], json!({ "kind": "volume_spike", "period": 20, "mult": 2.0 }));
        let catalog = catalog();
        let ev = catalog.iter().find(|a| a["id"] == "events").unwrap();
        let level = ev["params"].as_array().unwrap().iter().find(|p| p["key"] == "condition.level").unwrap();
        assert_eq!(level["when"], json!({ "key": "condition.kind", "in": ["rsi_below", "rsi_above"] }));
    }

    #[test]
    fn dates_take_a_day_or_an_instant() {
        let one = [Uuid::new_v4()];
        let v = build_body(find("single").unwrap(), &one, &obj(json!({ "from": "2024-01-01", "until": "2024-06-30" }))).unwrap();
        assert_eq!(v["from"], "2024-01-01T00:00:00Z");
        assert_eq!(v["until"], "2024-06-30T23:59:59Z");
        let v = build_body(find("single").unwrap(), &one, &obj(json!({ "from": "2024-01-01T10:00:00Z" }))).unwrap();
        assert_eq!(v["from"], "2024-01-01T10:00:00Z");
        // What the quant endpoint reads back.
        serde_json::from_value::<crate::quant_api::SingleBody>(v).unwrap();
    }

    #[test]
    fn every_label_key_has_one_english_label() {
        let all = english_labels();
        for (i, (k, l)) in all.iter().enumerate() {
            assert!(!l.is_empty(), "{k} has no English text");
            for (k2, l2) in &all[..i] {
                if k2 == k {
                    assert_eq!(l2, l, "{k} has two labels");
                }
            }
        }
        // Run with the output shown, this lists them for the locales.
        for (k, l) in &all {
            println!("{k} = {l}");
        }
    }

    #[test]
    fn the_catalog_shows_types_refs_units_forms_and_views() {
        let c = catalog();
        let scan = c.iter().find(|a| a["id"] == "signal_scan").unwrap();
        assert_eq!(scan["arity"], "many");
        assert_eq!(scan["min_datasets"], 1);
        let sig = scan["params"].as_array().unwrap().iter().find(|p| p["key"] == "signal").unwrap();
        assert_eq!(sig["type"], "form");
        assert_eq!(sig["discriminator"], "source");
        let saved = &sig["variants"][0];
        assert_eq!(saved["id"], "saved");
        assert_eq!((saved["fields"][0]["type"].as_str(), saved["fields"][0]["ref"].as_str()), (Some("ref"), Some("signal")));
        let event = sig["variants"].as_array().unwrap().iter().find(|v| v["id"] == "event").unwrap();
        let pct = event["fields"].as_array().unwrap().iter().find(|f| f["key"] == "pct").unwrap();
        assert_eq!((pct["label"].as_str(), pct["unit"].as_str()), (Some("Move (%)"), Some("percent")));
        assert_eq!(pct["label_key"], "lab.params.signal_event_pct");
        let single = c.iter().find(|a| a["id"] == "single").unwrap();
        assert_eq!(single["params"][1]["type"], "date");
        assert_eq!(single["view"]["metrics"][0]["label_key"], "lab.metric.single.volatility");
        assert_eq!(single["view"]["metrics"][0]["format"], "pct");
        let ev = c.iter().find(|a| a["id"] == "events").unwrap();
        let h = ev["params"].as_array().unwrap().iter().find(|p| p["key"] == "horizons").unwrap();
        assert_eq!((h["type"].as_str(), h["max_items"].as_u64()), (Some("int_list"), Some(6)));
        let pct = ev["params"].as_array().unwrap().iter().find(|p| p["key"] == "condition.pct").unwrap();
        assert_eq!((pct["label"].as_str(), pct["default"].as_f64()), (Some("Move (%)"), Some(2.0)));
        let kind = ev["params"].as_array().unwrap().iter().find(|p| p["key"] == "condition.kind").unwrap();
        assert_eq!(kind["option_labels"][0], json!({ "value": "gap_up", "label_key": "lab.options.gap_up", "label": "Gap up" }));
        assert!(c.iter().all(|a| a["view"]["metrics"].as_array().is_some_and(|m| !m.is_empty())));
        assert!(c.iter().all(|a| a["params"].as_array().unwrap().iter().all(|p| !p["label"].as_str().unwrap().is_empty())));
        assert_eq!(label_of("profile"), "Asset profile");
        assert_eq!(label_of("code"), "Code run");
        let ex = example(find("backtest").unwrap());
        assert_eq!(ex["params"]["strategy"]["source"], "condition_hold");
        build_body(find("backtest").unwrap(), &[Uuid::new_v4()], ex["params"].as_object().unwrap()).unwrap();
    }
}
