//! How a run's stored result is shown: the key figures, charts and tables of each catalog
//! action, as paths into the result. The page renders from this, the comparison of a batch
//! takes its columns from the figures, and the built report prints them. Everything else in a
//! result stays reachable as the raw tree.
//!
//! Paths are dotted; a segment that is a number indexes an array (`states.0.vol_annual`). A
//! chart of `shape` `rows` reads `x` and `y` as keys of each element of the array at `path`
//! (an element that is itself an array is indexed by `"0"`, `"1"`, ...); `y: ["*"]` means every
//! numeric key of the element other than `x`, each key being a series name. A chart of shape
//! `columns` reads `x` and every `y` as paths to parallel arrays (`path` is then empty). A
//! `heatmap` reads `x` as the labels and the single `y` as the square matrix.
//!
//! Labels are English here, the i18n key next to each: the report prints the English one,
//! the page translates the key.

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fmt {
    Number,
    /// A fraction shown as a percentage.
    Pct,
    Ratio,
    Int,
    /// A calendar date (a period, a filing): always shown as a day.
    Date,
    /// A bar's stamp: shown as a day when the run's result says `intraday: false`, as a date
    /// and time otherwise. Served as `date` ([`Fmt::wire`]): the page reads `intraday`.
    DateTime,
    /// Offered by the contract; no figure of the catalog uses it yet.
    #[allow(dead_code)]
    Duration,
    Text,
    Money,
}

impl Fmt {
    pub fn as_str(self) -> &'static str {
        match self {
            Fmt::Number => "number",
            Fmt::Pct => "pct",
            Fmt::Ratio => "ratio",
            Fmt::Int => "int",
            Fmt::Date => "date",
            Fmt::DateTime => "datetime",
            Fmt::Duration => "duration",
            Fmt::Text => "text",
            Fmt::Money => "money",
        }
    }

    /// The format the page and the comparison are served: a bar stamp goes out as `date`,
    /// which the page shows as a day, or with its time when the result says `intraday: true`.
    pub fn wire(self) -> &'static str {
        match self {
            Fmt::DateTime => "date",
            f => f.as_str(),
        }
    }
}

pub struct Metric {
    pub path: &'static str,
    /// The figure's name, the last segment of its label key.
    pub name: &'static str,
    /// English label; `{name}` placeholders are filled from `label_args`.
    pub label: &'static str,
    pub format: Fmt,
    /// A gain or a loss: shown with its sign.
    pub signed: bool,
    /// A key figure: a comparison shows it by default, the report prints it.
    pub key: bool,
    /// A magnitude that is a loss (a drawdown): stored positive, shown as a loss.
    pub loss: bool,
    /// Placeholders of the label: `(name, path into the result)`.
    pub label_args: &'static [(&'static str, &'static str)],
    /// Path of the currency code of a `money` figure, when the source has one.
    pub currency_path: Option<&'static str>,
    /// Path of the unit of a figure whose unit the source names (a macro series).
    pub unit_path: Option<&'static str>,
    /// Path of the decimals a plain number is written with, when the source has one precision
    /// for all its figures (a macro series): its tiles and its table then read alike.
    pub decimals_path: Option<&'static str>,
    /// Shown only when the result has a value for it (`hide_empty`: hidden when null, absent,
    /// 0 or an empty text): a figure that exists for some results only, such as the coarser
    /// clock every correlation was read on, or the count of failed assets.
    pub hide_empty: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Rows,
    Columns,
}

pub struct Chart {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub path: &'static str,
    pub x: &'static str,
    pub y: &'static [&'static str],
    /// English name of each `y` series when there are several, same order.
    pub series: &'static [&'static str],
    pub y_format: Option<Fmt>,
    pub shape: Shape,
    /// Axis titles of a scatter: `(x, y)`, English.
    pub axes: Option<(&'static str, &'static str)>,
}

pub struct Column {
    pub key: &'static str,
    pub label: &'static str,
    pub format: Fmt,
    pub signed: bool,
    pub loss: bool,
    /// Placeholders of the label: `(name, path into the run's result, from its root)`.
    pub label_args: &'static [(&'static str, &'static str)],
    /// Key of the row holding the currency code of a `money` column.
    pub currency_key: Option<&'static str>,
    /// Path, from the result's root, of the decimals a plain number is written with.
    pub decimals_path: Option<&'static str>,
}

pub struct TableSpec {
    pub name: &'static str,
    /// English label; `{name}` placeholders are filled from `label_args`.
    pub label: &'static str,
    pub path: &'static str,
    pub columns: &'static [Column],
    pub label_args: &'static [(&'static str, &'static str)],
}

pub struct View {
    pub metrics: &'static [Metric],
    pub charts: &'static [Chart],
    pub tables: &'static [TableSpec],
}

const fn m(path: &'static str, name: &'static str, label: &'static str, format: Fmt) -> Metric {
    Metric { path, name, label, format, signed: false, key: true, loss: false, label_args: &[], currency_path: None, unit_path: None, decimals_path: None, hide_empty: false }
}

/// Shown only when the result has a value for it.
const fn when_set(x: Metric) -> Metric {
    Metric { hide_empty: true, ..x }
}

const fn ms(path: &'static str, name: &'static str, label: &'static str, format: Fmt) -> Metric {
    Metric { signed: true, ..m(path, name, label, format) }
}

/// Not a key figure: shown with the result, offered as a comparison column, hidden by default.
const fn extra(x: Metric) -> Metric {
    Metric { key: false, ..x }
}

const fn loss(x: Metric) -> Metric {
    Metric { loss: true, ..x }
}

const fn args(x: Metric, label_args: &'static [(&'static str, &'static str)]) -> Metric {
    Metric { label_args, ..x }
}

const fn cur(x: Metric, path: &'static str) -> Metric {
    Metric { currency_path: Some(path), ..x }
}

const fn c(key: &'static str, label: &'static str, format: Fmt) -> Column {
    Column { key, label, format, signed: false, loss: false, label_args: &[], currency_key: None, decimals_path: None }
}

const fn cs(key: &'static str, label: &'static str, format: Fmt) -> Column {
    Column { signed: true, ..c(key, label, format) }
}

const fn closs(key: &'static str, label: &'static str, format: Fmt) -> Column {
    Column { loss: true, ..c(key, label, format) }
}

const fn cargs(x: Column, label_args: &'static [(&'static str, &'static str)]) -> Column {
    Column { label_args, ..x }
}

const fn ccur(x: Column, key: &'static str) -> Column {
    Column { currency_key: Some(key), ..x }
}

/// A macro series' figures share the series' own precision.
const fn mdec(x: Metric) -> Metric {
    Metric { decimals_path: Some("decimals"), ..x }
}

const fn cdec(x: Column) -> Column {
    Column { decimals_path: Some("decimals"), ..x }
}

const fn table(name: &'static str, label: &'static str, path: &'static str, columns: &'static [Column]) -> TableSpec {
    TableSpec { name, label, path, columns, label_args: &[] }
}

#[allow(clippy::too_many_arguments)]
const fn rows(
    id: &'static str,
    label: &'static str,
    kind: &'static str,
    path: &'static str,
    x: &'static str,
    y: &'static [&'static str],
    series: &'static [&'static str],
    y_format: Option<Fmt>,
) -> Chart {
    Chart { id, label, kind, path, x, y, series, y_format, shape: Shape::Rows, axes: None }
}

const fn cols(
    id: &'static str,
    label: &'static str,
    kind: &'static str,
    x: &'static str,
    y: &'static [&'static str],
    y_format: Option<Fmt>,
) -> Chart {
    Chart { id, label, kind, path: "", x, y, series: &[], y_format, shape: Shape::Columns, axes: None }
}

use Fmt::*;

// ── Quant and proba ──────────────────────────────────────────────────────────

pub const SINGLE: View = View {
    metrics: &[
        m("result.hv_annual", "volatility", "Annual volatility", Pct),
        loss(m("result.max_drawdown", "max_drawdown", "Max drawdown", Pct)),
        m("result.var_hist", "var", "Historical VaR", Pct),
        m("result.cvar", "cvar", "Expected shortfall", Pct),
        ms("result.mean_return", "mean_return", "Mean return per period", Pct),
        m("tail.var_cornish_fisher", "var_cf", "Cornish-Fisher VaR", Pct),
        m("result.periods", "periods", "Periods", Int),
    ],
    charts: &[rows("drawdown", "Drawdown", "area", "result.drawdown_curve", "ts", &["dd"], &[], Some(Pct))],
    tables: &[table(
        "episodes",
        "Worst drawdowns",
        "episodes",
        &[
            closs("depth", "Depth", Pct),
            c("peak_at", "Peak", DateTime),
            c("trough_at", "Trough", DateTime),
            c("recovered_at", "Recovered", DateTime),
            c("to_trough", "Periods to trough", Int),
            c("to_recover", "Periods to recover", Int),
        ],
    )],
};

pub const STATS: View = View {
    metrics: &[
        ms("moments.mean", "mean", "Mean log return", Pct),
        m("moments.stdev", "stdev", "Standard deviation", Pct),
        m("moments.skew", "skew", "Skew", Number),
        m("moments.excess_kurtosis", "kurtosis", "Excess kurtosis", Number),
        m("hurst.rs", "hurst", "Hurst exponent", Number),
        m("sharpe.sharpe_annual", "sharpe", "Annual Sharpe", Ratio),
        m("sharpe.psr", "psr", "Probabilistic Sharpe", Pct),
        m("adf_price.pvalue", "adf_pvalue", "ADF p-value on price", Number),
    ],
    charts: &[rows("variance_ratio", "Variance ratio by lag", "bar", "variance_ratio", "lags", &["vr"], &[], Some(Number))],
    tables: &[
        table("variance_ratio", "Variance ratios", "variance_ratio", &[c("lags", "Lags", Int), c("vr", "Ratio", Number), c("pvalue", "p-value", Number)]),
        table("ljung_box", "Ljung-Box tests", "correlogram.ljung_box", &[c("lag", "Lag", Int), c("q", "Q", Number), c("pvalue", "p-value", Number)]),
    ],
};

pub const VOLATILITY: View = View {
    metrics: &[
        m("result.annual.close_to_close", "close_to_close", "Close to close", Pct),
        m("result.annual.yang_zhang", "yang_zhang", "Yang-Zhang", Pct),
        m("result.annual.parkinson", "parkinson", "Parkinson", Pct),
        m("result.cones.0.current_rank", "rank", "Current volatility rank", Pct),
        m("result.garch.persistence", "garch_persistence", "GARCH persistence", Number),
        m("result.garch.long_run_vol", "garch_long_run", "GARCH long run volatility", Pct),
        m("result.bars", "bars", "Bars", Int),
    ],
    charts: &[rows(
        "rolling",
        "Rolling volatility",
        "line",
        "result.rolling",
        "ts",
        &["cc", "parkinson", "yang_zhang"],
        &["Close to close", "Parkinson", "Yang-Zhang"],
        Some(Pct),
    )],
    tables: &[table(
        "cones",
        "Volatility cones",
        "result.cones",
        &[
            c("window", "Window", Int),
            c("current", "Current", Pct),
            c("median", "Median", Pct),
            c("p10", "10th percentile", Pct),
            c("p90", "90th percentile", Pct),
            c("current_rank", "Rank", Pct),
        ],
    )],
};

pub const REGIMES: View = View {
    metrics: &[
        m("result.k", "states", "States", Int),
        // The quant module returns these as fractions (0.42 for 42 %): shown as percents.
        ms("result.states.0.mean_annual", "state1_mean", "State 1 annual mean", Pct),
        m("result.states.0.vol_annual", "state1_vol", "State 1 annual volatility", Pct),
        ms("result.states.1.mean_annual", "state2_mean", "State 2 annual mean", Pct),
        m("result.states.1.vol_annual", "state2_vol", "State 2 annual volatility", Pct),
        m("result.current.0", "state1_now", "Probability of state 1 now", Pct),
        m("bars", "bars", "Bars", Int),
    ],
    charts: &[rows("price", "Price", "line", "price", "0", &["1"], &[], Some(Number))],
    tables: &[
        table(
            "states",
            "States",
            "result.states",
            &[
                // Numbered from 1, as the key figures name them (`verdict::ensure`).
                c("state_number", "State", Int),
                cs("mean_annual", "Annual mean", Pct),
                c("vol_annual", "Annual volatility", Pct),
                c("occupancy", "Time in state", Pct),
                c("expected_duration", "Expected stay (periods)", Number),
            ],
        ),
        table(
            "segments",
            "Segments",
            "result.segments",
            &[
                c("from", "From", DateTime),
                c("to", "To", DateTime),
                c("state_number", "State", Int),
                c("bars", "Bars", Int),
                cs("ret", "Return", Pct),
            ],
        ),
    ],
};

pub const PAIRS: View = View {
    metrics: &[
        m("correlation", "correlation", "Return correlation", Number),
        m("engle_granger_yx.pvalue", "coint_pvalue", "Cointegration p-value", Number),
        m("spread.hedge_ratio", "hedge_ratio", "Hedge ratio", Number),
        ms("spread.z_now", "z_now", "Spread z-score now", Number),
        m("spread.half_life.half_life", "half_life", "Spread half-life (periods)", Number),
        m("johansen.rank_95", "johansen_rank", "Johansen rank", Int),
        m("periods", "periods", "Common periods", Int),
    ],
    charts: &[
        rows("spread_z", "Spread z-score", "line", "spread.points", "ts", &["z"], &[], Some(Number)),
        rows("rolling_corr", "Rolling correlation", "line", "rolling", "ts", &["corr"], &[], Some(Number)),
    ],
    tables: &[table("lead_lag", "Lead and lag", "lead_lag", &[c("lag", "Lag", Int), c("corr", "Correlation", Number)])],
};

pub const BASKET: View = View {
    metrics: &[
        m("pca.components.0.explained", "pc1", "First component share", Pct),
        m("hrp.vol", "hrp_vol", "Risk parity (HRP) volatility", Pct),
        m("periods", "periods", "Common periods", Int),
        m("periods_per_year", "periods_per_year", "Periods per year", Number),
    ],
    charts: &[cols("hrp_weights", "HRP weights", "bar", "hrp.labels", &["hrp.weights"], Some(Pct))],
    tables: &[
        table(
            "strength",
            "Relative strength",
            "strength.rows",
            &[
                c("label", "Asset", Text),
                c("rank", "Rank", Int),
                c("score", "Score", Number),
                cs("ret_1m", "Return, 1 month", Pct),
                cs("ret_3m", "Return, 3 months", Pct),
                cs("ret_6m", "Return, 6 months", Pct),
                cs("ret_12m", "Return, 12 months", Pct),
                cs("momentum_12_1", "Momentum 12-1", Pct),
                c("vol", "Volatility", Pct),
                c("risk_adjusted", "Risk adjusted", Ratio),
                c("note", "Note", Text),
            ],
        ),
        table(
            "stress",
            "Stress windows",
            "stress.windows",
            &[
                c("key", "Window", Text),
                c("from", "From", Date),
                c("to", "To", Date),
                cs("ret", "Return", Pct),
                closs("max_drawdown", "Max drawdown", Pct),
            ],
        ),
    ],
};

pub const PORTFOLIO: View = View {
    metrics: &[
        m("frontier.max_sharpe.sharpe", "max_sharpe", "Best Sharpe", Ratio),
        ms("frontier.max_sharpe.ret", "max_sharpe_return", "Its annual return", Pct),
        m("frontier.max_sharpe.vol", "max_sharpe_vol", "Its volatility", Pct),
        m("frontier.min_vol.vol", "min_vol", "Lowest volatility", Pct),
        m("risk_parity.portfolio_vol", "risk_parity_vol", "Risk parity volatility", Pct),
        m("periods", "periods", "Common periods", Int),
    ],
    charts: &[
        Chart {
            axes: Some(("Volatility", "Annual return")),
            ..rows("frontier", "Efficient frontier", "scatter", "frontier.cloud", "vol", &["ret"], &[], Some(Pct))
        },
        cols("risk_parity", "Risk parity weights", "bar", "risk_parity.labels", &["risk_parity.weights"], Some(Pct)),
        cols("correlation", "Correlation", "heatmap", "correlation.labels", &["correlation.matrix"], Some(Number)),
    ],
    tables: &[],
};

pub const REGRESSION: View = View {
    metrics: &[
        ms("regression.alpha_annual", "alpha", "Annual alpha", Pct),
        m("regression.betas.0.beta", "beta", "Beta on the first factor", Number),
        m("regression.r2", "r2", "R squared", Pct),
        m("regression.information_ratio", "information_ratio", "Information ratio", Ratio),
        m("regression.tracking_error", "tracking_error", "Tracking error", Pct),
        m("regression.up_capture", "up_capture", "Up capture", Ratio),
        m("regression.down_capture", "down_capture", "Down capture", Ratio),
        m("regression.observations", "observations", "Observations", Int),
    ],
    charts: &[rows("rolling_beta", "Rolling beta", "line", "rolling", "ts", &["beta"], &[], Some(Number))],
    tables: &[table(
        "betas",
        "Factor betas",
        "regression.betas",
        &[c("label", "Factor", Text), c("beta", "Beta", Number), c("t", "t-stat", Number), c("p", "p-value", Number)],
    )],
};

pub const VOLTARGET: View = View {
    metrics: &[
        m("result.current_weight", "weight", "Exposure now", Pct),
        m("result.current_vol", "current_vol", "Volatility now", Pct),
        ms("result.scaled_return", "scaled_return", "Targeted annual return", Pct),
        ms("result.asset_return", "asset_return", "Asset annual return", Pct),
        m("result.scaled_sharpe", "scaled_sharpe", "Targeted Sharpe", Ratio),
        m("result.asset_sharpe", "asset_sharpe", "Asset Sharpe", Ratio),
        loss(m("result.scaled_max_dd", "scaled_max_dd", "Targeted max drawdown", Pct)),
        m("result.avg_weight", "avg_weight", "Average exposure", Pct),
    ],
    charts: &[rows(
        "equity",
        "Asset against targeted",
        "line",
        "result.points",
        "0",
        &["3", "4"],
        &["Asset", "Targeted"],
        Some(Number),
    )],
    tables: &[],
};

/// Label placeholder of the event study's key horizon.
const KEY_H: &[(&str, &str)] = &[("h", "key.horizon")];

pub const EVENTS: View = View {
    metrics: &[
        m("result.events", "events", "Events", Int),
        args(ms("key.mean", "mean", "Mean forward return, {h} bars", Pct), KEY_H),
        args(m("key.hit_rate", "hit_rate", "Share positive, {h} bars", Pct), KEY_H),
        args(ms("key.base_mean", "base_mean", "Baseline mean, {h} bars", Pct), KEY_H),
        args(m("key.p_vs_base", "p_vs_base", "p-value against the baseline, {h} bars", Number), KEY_H),
        args(m("key.n", "n", "Events with a full window, {h} bars", Int), KEY_H),
        extra(args(m("key.base_hit_rate", "base_hit_rate", "Baseline share positive, {h} bars", Pct), KEY_H)),
        extra(m("result.events_raw", "events_raw", "Triggers before thinning", Int)),
    ],
    // The band is the 95 % confidence interval of the mean path (mean plus or minus 1.96
    // standard errors across events, `quant::events::study`), not the spread of the events.
    charts: &[rows(
        "path",
        "Average path around the event",
        "line",
        "result.path",
        "offset",
        &["mean", "low", "high"],
        &["Mean", "Lower bound of the mean (95 %)", "Upper bound of the mean (95 %)"],
        Some(Pct),
    )],
    tables: &[table(
        "horizons",
        "Forward returns",
        "result.horizons",
        &[
            c("horizon", "Horizon (bars)", Int),
            c("n", "Events", Int),
            cs("mean", "Mean", Pct),
            c("hit_rate", "Share positive", Pct),
            cs("base_mean", "Baseline mean", Pct),
            c("base_hit_rate", "Baseline share positive", Pct),
            c("p_vs_base", "p-value against baseline", Number),
        ],
    )],
};

pub const KELLY: View = View {
    metrics: &[
        ms("kelly", "kelly", "Full Kelly", Pct),
        m("kelly_clamped", "kelly_clamped", "Kelly, capped", Pct),
        m("half_kelly", "half_kelly", "Half Kelly", Pct),
        m("quarter_kelly", "quarter_kelly", "Quarter Kelly", Pct),
        m("payoff", "payoff", "Payoff ratio", Ratio),
    ],
    charts: &[],
    tables: &[],
};

pub const RUIN: View = View {
    metrics: &[
        m("simulated", "simulated", "Risk of ruin (simulated)", Pct),
        ms("expectancy_r", "expectancy_r", "Expectancy (R)", Number),
        m("lundberg", "lundberg", "Lundberg bound", Pct),
        m("vince", "vince", "Closed form (fixed risk)", Pct),
        m("horizon", "horizon", "Trades simulated", Int),
        m("paths", "paths", "Paths", Int),
    ],
    charts: &[rows("by_trade", "Share ruined by trade count", "line", "by_trade", "0", &["1"], &[], Some(Pct))],
    tables: &[],
};

// ── Discover ─────────────────────────────────────────────────────────────────

const SEASON_COLUMNS: &[Column] = &[
    c("label", "Bucket", Text),
    c("count", "Periods", Int),
    cs("mean_return", "Mean return per period", Pct),
    c("hit_rate", "Share positive", Pct),
];

const MONTHLY_COLUMNS: &[Column] = &[
    c("label", "Bucket", Text),
    c("count", "Periods", Int),
    cs("mean_monthly", "Mean monthly return", Pct),
    c("hit_rate", "Share positive", Pct),
];

pub const PROFILE: View = View {
    metrics: &[
        ms("returns.annual_return", "annual_return", "Annual return", Pct),
        m("returns.volatility", "volatility", "Annual volatility", Pct),
        m("returns.sharpe", "sharpe", "Sharpe ratio", Ratio),
        loss(m("returns.max_drawdown", "max_drawdown", "Max drawdown", Pct)),
        m("returns.var_95", "var_95", "VaR 95 % per period", Pct),
        m("distribution.skew", "skew", "Skew", Number),
        m("distribution.excess_kurtosis", "kurtosis", "Excess kurtosis", Number),
        m("liquidity.avg_dollar_volume", "avg_dollar_volume", "Average dollar volume per period", Money),
        extra(m("dependence.hurst", "hurst", "Hurst exponent", Number)),
        extra(m("volatility.regime", "vol_regime", "Volatility regime now", Text)),
        extra(m("trend.state", "trend", "Trend", Text)),
    ],
    charts: &[
        rows("price", "Price", "line", "series.price", "ts", &["close"], &[], Some(Number)),
        rows("drawdown", "Drawdown", "area", "series.drawdown", "ts", &["dd"], &[], Some(Pct)),
        rows("rolling_vol", "Rolling volatility", "line", "series.rolling_vol", "ts", &["vol"], &[], Some(Pct)),
        rows("weekday", "Mean return per period by weekday", "bar", "seasonality.weekday", "label", &["mean_return"], &[], Some(Pct)),
        rows("month", "Mean return per period by month", "bar", "seasonality.month", "label", &["mean_return"], &[], Some(Pct)),
        rows("monthly_return", "Mean monthly return by month", "bar", "seasonality.monthly_return", "label", &["mean_monthly"], &[], Some(Pct)),
        rows("hour", "Mean return per period by hour", "bar", "seasonality.hour", "label", &["mean_return"], &[], Some(Pct)),
    ],
    tables: &[
        table("weekday", "By weekday", "seasonality.weekday", SEASON_COLUMNS),
        table("month", "By month", "seasonality.month", SEASON_COLUMNS),
        table("monthly_return", "Monthly returns by month", "seasonality.monthly_return", MONTHLY_COLUMNS),
        TableSpec {
            name: "hour",
            label: "By hour ({tz})",
            path: "seasonality.hour",
            columns: SEASON_COLUMNS,
            label_args: &[("tz", "seasonality.timezone")],
        },
    ],
};

pub const SIMILAR: View = View {
    metrics: &[
        m("candidates", "candidates", "Candidates", Int),
        m("scored", "scored", "Compared", Int),
        m("best.ticker", "best", "Closest asset", Text),
        m("best.score", "best_score", "Its score", Number),
        m("best.correlation", "best_correlation", "Its correlation", Number),
        m("best.feature_distance", "best_distance", "Its feature distance", Number),
        // Present only when every correlation was read on one coarser clock; each row's own
        // clock is the `measured_on` column.
        when_set(extra(m("measured_on", "measured_on", "Correlation measured on", Text))),
    ],
    charts: &[
        rows("score", "Similarity score", "bar", "rows", "ticker", &["score"], &[], Some(Number)),
        Chart {
            axes: Some(("Feature distance", "Correlation")),
            ..rows("map", "Correlation against feature distance", "scatter", "rows", "feature_distance", &["correlation"], &[], Some(Number))
        },
    ],
    tables: &[table(
        "ranking",
        "Ranking",
        "rows",
        &[
            c("rank", "Rank", Int),
            c("ticker", "Asset", Text),
            c("provider", "Provider", Text),
            c("correlation", "Correlation", Number),
            c("overlap", "Common periods", Int),
            c("measured_on", "Measured on", Text),
            c("feature_distance", "Feature distance", Number),
            c("score", "Score", Number),
            c("note", "Note", Text),
        ],
    )],
};

// ── Signals and ideas ────────────────────────────────────────────────────────

pub const SIGNAL_SCAN: View = View {
    metrics: &[
        m("summary.assets", "assets", "Assets scanned", Int),
        m("summary.assets_hit", "assets_hit", "Assets with a hit", Int),
        m("summary.hits", "hits", "Hits", Int),
        m("summary.hit_now", "hit_now", "Hits on the last closed bar", Int),
        m("summary.last_hit", "last_hit", "Last hit", DateTime),
        args(ms("summary.fwd_1", "fwd_1", "Mean forward return, {h} bars", Pct), &[("h", "horizons.0")]),
        args(m("summary.hit_rate_1", "hit_rate_1", "Share positive, {h} bars", Pct), &[("h", "horizons.0")]),
        extra(args(ms("summary.base_1", "base_1", "Baseline mean, {h} bars", Pct), &[("h", "horizons.0")])),
    ],
    charts: &[rows("timeline", "Hits over time", "bar", "timeline", "period", &["hits"], &[], Some(Int))],
    tables: &[table(
        "assets",
        "By asset",
        "rows",
        &[
            c("ticker", "Asset", Text),
            c("provider", "Provider", Text),
            c("hits", "Hits", Int),
            c("first_hit", "First hit", DateTime),
            c("last_hit", "Last hit", DateTime),
            c("hit_now", "Hit now", Text),
            cargs(cs("fwd_1", "Forward return, {h} bars", Pct), &[("h", "horizons.0")]),
            cargs(cs("fwd_2", "Forward return, {h} bars", Pct), &[("h", "horizons.1")]),
            cargs(cs("fwd_3", "Forward return, {h} bars", Pct), &[("h", "horizons.2")]),
            cargs(c("hit_rate_1", "Share positive, {h} bars", Pct), &[("h", "horizons.0")]),
            cargs(c("hit_rate_2", "Share positive, {h} bars", Pct), &[("h", "horizons.1")]),
            cargs(c("hit_rate_3", "Share positive, {h} bars", Pct), &[("h", "horizons.2")]),
            c("note", "Note", Text),
        ],
    )],
};

pub const BACKTEST: View = View {
    metrics: &[
        m("summary.assets", "assets", "Assets", Int),
        m("summary.profitable", "profitable", "Profitable", Int),
        ms("summary.mean_return", "mean_return", "Mean total return", Pct),
        m("summary.best", "best", "Best asset", Text),
        ms("summary.best_return", "best_return", "Best total return", Pct),
        ms("summary.worst_return", "worst_return", "Worst total return", Pct),
        m("summary.mean_sharpe", "mean_sharpe", "Mean Sharpe", Ratio),
        m("summary.trades", "trades", "Trades", Int),
        extra(ms("summary.mean_buy_hold", "mean_buy_hold", "Mean buy and hold return", Pct)),
        when_set(extra(m("summary.failed", "failed", "Assets that failed", Int))),
    ],
    charts: &[rows("equity", "Equity curves (rebased to 100)", "line", "equity", "ts", &["*"], &[], Some(Number))],
    tables: &[table(
        "assets",
        "By asset",
        "rows",
        &[
            c("ticker", "Asset", Text),
            cs("total_return", "Total return", Pct),
            cs("buy_hold", "Buy and hold", Pct),
            cs("cagr", "CAGR", Pct),
            c("sharpe", "Sharpe", Ratio),
            closs("max_drawdown", "Max drawdown", Pct),
            c("trades", "Trades", Int),
            c("win_rate", "Win rate", Pct),
            c("profit_factor", "Profit factor", Ratio),
            c("note", "Note", Text),
        ],
    )],
};

// ── Fundamentals ─────────────────────────────────────────────────────────────

pub const FUNDAMENTALS_COMPANY: View = View {
    metrics: &[
        cur(m("market_cap", "market_cap", "Market cap", Money), "currency"),
        m("ratios.pe", "pe", "Price to earnings", Ratio),
        m("ratios.ps", "ps", "Price to sales", Ratio),
        m("ratios.net_margin", "net_margin", "Net margin", Pct),
        m("ratios.roe", "roe", "Return on equity", Pct),
        cur(m("latest.revenue", "revenue", "Revenue, last year", Money), "currency"),
        ms("latest.revenue_growth", "revenue_growth", "Revenue growth", Pct),
        m("ratios.debt_equity", "debt_equity", "Debt to equity", Ratio),
    ],
    charts: &[
        rows("revenue", "Revenue", "bar", "history", "period", &["revenue"], &[], Some(Money)),
        rows(
            "margins",
            "Margins",
            "line",
            "history",
            "period",
            &["gross_margin", "operating_margin", "net_margin"],
            &["Gross", "Operating", "Net"],
            Some(Pct),
        ),
    ],
    tables: &[table(
        "history",
        "Annual history",
        "history",
        &[
            c("period", "Period", Text),
            ccur(c("revenue", "Revenue", Money), "currency"),
            ccur(cs("net_income", "Net income", Money), "currency"),
            c("gross_margin", "Gross margin", Pct),
            c("net_margin", "Net margin", Pct),
            cs("revenue_growth", "Revenue growth", Pct),
        ],
    )],
};

pub const FUNDAMENTALS_MACRO: View = View {
    metrics: &[
        mdec(Metric { unit_path: Some("unit"), ..m("latest.value", "latest", "Latest value", Number) }),
        m("latest.period", "latest_period", "Latest period", Date),
        mdec(Metric { unit_path: Some("unit"), ..ms("change", "change", "Change on the previous period", Number) }),
        ms("change_pct", "change_pct", "Percent change on the previous period", Pct),
        ms("year_change_pct", "year_change_pct", "Percent change on a year earlier", Pct),
        m("count", "count", "Observations", Int),
    ],
    charts: &[rows("series", "Series", "line", "observations", "period", &["value"], &[], Some(Number))],
    tables: &[table(
        "recent",
        "Recent observations",
        "recent",
        &[c("period", "Period", Date), cdec(c("value", "Value", Number)), cdec(cs("change", "Change", Number))],
    )],
};

pub const FUNDAMENTALS_COMPARE: View = View {
    metrics: &[
        m("summary.companies", "companies", "Companies", Int),
        m("summary.found", "found", "Found in Fundamentals", Int),
        m("summary.median_pe", "median_pe", "Median price to earnings", Ratio),
        m("summary.median_net_margin", "median_net_margin", "Median net margin", Pct),
    ],
    charts: &[rows("net_margin", "Net margin", "bar", "rows", "ticker", &["net_margin"], &[], Some(Pct))],
    tables: &[table(
        "companies",
        "Side by side",
        "rows",
        &[
            c("ticker", "Ticker", Text),
            c("name", "Name", Text),
            c("sector", "Sector", Text),
            ccur(c("market_cap", "Market cap", Money), "currency"),
            c("pe", "Price to earnings", Ratio),
            c("ps", "Price to sales", Ratio),
            c("net_margin", "Net margin", Pct),
            c("roe", "Return on equity", Pct),
            cs("revenue_growth", "Revenue growth", Pct),
            c("debt_equity", "Debt to equity", Ratio),
            c("note", "Note", Text),
        ],
    )],
};

// ── Reading ──────────────────────────────────────────────────────────────────

/// The value at a dotted `path` of `v`; `None` when a segment is missing. A numeric segment
/// indexes an array.
pub fn resolve<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    if path.is_empty() {
        return Some(v);
    }
    let mut cur = v;
    for seg in path.split('.') {
        cur = match cur {
            Value::Object(o) => o.get(seg)?,
            Value::Array(a) => a.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(cur)
}

fn args_json(args: &[(&str, &str)]) -> Value {
    Value::Object(args.iter().map(|(k, p)| (k.to_string(), json!(p))).collect())
}

/// The view as the catalog serves it, label keys made from the action id.
pub fn to_json(action: &str, v: &View) -> Value {
    let metrics: Vec<Value> = v
        .metrics
        .iter()
        .map(|x| {
            let mut o = json!({
                "path": x.path,
                "name": x.name,
                "label_key": format!("lab.metric.{action}.{}", x.name),
                "label": x.label,
                "format": x.format.wire(),
                "signed": x.signed,
                "key": x.key,
            });
            if x.loss {
                o["sign"] = json!("loss");
            }
            if !x.label_args.is_empty() {
                o["label_args"] = args_json(x.label_args);
            }
            if let Some(c) = x.currency_path {
                o["currency_path"] = json!(c);
            }
            if let Some(u) = x.unit_path {
                o["unit_path"] = json!(u);
            }
            if let Some(d) = x.decimals_path {
                o["decimals_path"] = json!(d);
            }
            if x.hide_empty {
                o["hide_empty"] = json!(true);
            }
            o
        })
        .collect();
    let charts: Vec<Value> = v
        .charts
        .iter()
        .map(|ch| {
            let mut o = json!({
                "id": ch.id,
                "label_key": format!("lab.chart.{action}.{}", ch.id),
                "label": ch.label,
                "kind": ch.kind,
                "path": ch.path,
                "x": ch.x,
                "y": ch.y,
                "shape": match ch.shape { Shape::Rows => "rows", Shape::Columns => "columns" },
            });
            if let Some(f) = ch.y_format {
                o["y_format"] = json!(f.wire());
            }
            if let Some((x, y)) = ch.axes {
                o["x_label_key"] = json!(format!("lab.chart.{action}.{}_x_axis", ch.id));
                o["x_label"] = json!(x);
                o["y_axis_label_key"] = json!(format!("lab.chart.{action}.{}_y_axis", ch.id));
                o["y_axis_label"] = json!(y);
            }
            if !ch.series.is_empty() {
                o["y_label_keys"] = json!(ch.y.iter().map(|y| format!("lab.chart.{action}.{}_{y}", ch.id)).collect::<Vec<_>>());
                o["y_labels"] = json!(ch.series);
            }
            o
        })
        .collect();
    let tables: Vec<Value> = v
        .tables
        .iter()
        .map(|t| {
            let mut o = json!({
                "name": t.name,
                "path": t.path,
                "label_key": format!("lab.table.{action}.{}", t.name),
                "label": t.label,
                "columns": t.columns.iter().map(|col| {
                    let mut c = json!({
                        "key": col.key,
                        "label_key": format!("lab.col.{action}.{}", col.key),
                        "label": col.label,
                        "format": col.format.wire(),
                        "signed": col.signed,
                    });
                    if col.loss {
                        c["sign"] = json!("loss");
                    }
                    if !col.label_args.is_empty() {
                        c["label_args"] = args_json(col.label_args);
                    }
                    if let Some(k) = col.currency_key {
                        c["currency_key"] = json!(k);
                    }
                    if let Some(d) = col.decimals_path {
                        c["decimals_path"] = json!(d);
                    }
                    c
                }).collect::<Vec<_>>(),
            });
            if !t.label_args.is_empty() {
                o["label_args"] = args_json(t.label_args);
            }
            o
        })
        .collect();
    json!({ "metrics": metrics, "charts": charts, "tables": tables })
}

/// A label with its `{name}` placeholders filled from `result` (`args` are paths into it). A
/// placeholder whose value is missing stays as it is.
pub fn fill_label(label: &str, args: &[(&str, &str)], result: &Value) -> String {
    let mut out = label.to_string();
    for (name, path) in args {
        if let Some(v) = resolve(result, path).filter(|v| !v.is_null()) {
            let text = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            out = out.replace(&format!("{{{name}}}"), &text);
        }
    }
    crate::lab::texts::singular_counts(&out)
}

/// Every label key of a view with its English text.
#[cfg(test)]
pub fn labels(action: &str, v: &View) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    for x in v.metrics {
        out.push((format!("lab.metric.{action}.{}", x.name), x.label));
    }
    for ch in v.charts {
        out.push((format!("lab.chart.{action}.{}", ch.id), ch.label));
        for (y, name) in ch.y.iter().zip(ch.series) {
            out.push((format!("lab.chart.{action}.{}_{y}", ch.id), *name));
        }
        if let Some((x, y)) = ch.axes {
            out.push((format!("lab.chart.{action}.{}_x_axis", ch.id), x));
            out.push((format!("lab.chart.{action}.{}_y_axis", ch.id), y));
        }
    }
    for t in v.tables {
        out.push((format!("lab.table.{action}.{}", t.name), t.label));
        for col in t.columns {
            out.push((format!("lab.col.{action}.{}", col.key), col.label));
        }
    }
    out
}

/// A percent with enough digits to show a small one: two decimals from 1 %, three
/// significant digits below, never a signed zero.
pub fn pct_text(x: f64) -> String {
    let p = x * 100.0;
    let a = p.abs();
    let decimals = if a >= 1.0 || a == 0.0 { 2 } else { (2 - a.log10().floor() as i32).clamp(2, 10) as usize };
    let s = format!("{p:.decimals$}");
    let s = if s.trim_start_matches('-').chars().all(|c| c == '0' || c == '.') { s.trim_start_matches('-').to_string() } else { s };
    format!("{s}%")
}

/// A figure as text for the report: by its format, a sign on a gain or a loss.
pub fn fmt_value(v: &Value, format: Fmt, signed: bool) -> String {
    fmt_value_in(v, format, signed, None)
}

/// [`fmt_value`] for a run whose bars are known: a bar stamp of a daily or longer run
/// (`intraday` false) is its day, one of an intraday run keeps its time (`HH:MM UTC`); unknown,
/// a stamp at midnight UTC is a day.
pub fn fmt_value_in(v: &Value, format: Fmt, signed: bool, intraday: Option<bool>) -> String {
    let sign = |x: f64, s: String| if signed && x > 0.0 { format!("+{s}") } else { s };
    match format {
        Text => match v {
            Value::String(s) => s.clone(),
            Value::Null => "n/a".to_string(),
            other => other.to_string(),
        },
        Date => match v.as_str() {
            Some(s) => s.get(..10).unwrap_or(s).to_string(),
            None => "n/a".to_string(),
        },
        DateTime => match v.as_str() {
            Some(s) if intraday == Some(false) => s.get(..10).unwrap_or(s).to_string(),
            Some(s) if s.get(11..16).is_some() && (intraday == Some(true) || s.get(10..19).is_some_and(|t| t != "T00:00:00")) => {
                format!("{} {} UTC", &s[..10], &s[11..16])
            }
            Some(s) => s.get(..10).unwrap_or(s).to_string(),
            None => "n/a".to_string(),
        },
        _ => {
            let Some(x) = v.as_f64().filter(|x| x.is_finite()) else { return "n/a".to_string() };
            match format {
                Pct => sign(x, pct_text(x)),
                Ratio => sign(x, format!("{x:.2}")),
                Int => sign(x, format!("{}", x.round() as i64)),
                Money => sign(x, money(x)),
                _ => sign(x, crate::lab::report::fmt_metric(v).unwrap_or_else(|| x.to_string())),
            }
        }
    }
}

/// A money amount: thousands separated, two decimals under a million, a suffix above.
fn money(x: f64) -> String {
    let a = x.abs();
    let neg = if x < 0.0 { "-" } else { "" };
    if a >= 1e12 {
        format!("{neg}{:.2}T", a / 1e12)
    } else if a >= 1e9 {
        format!("{neg}{:.2}B", a / 1e9)
    } else if a >= 1e6 {
        format!("{neg}{:.2}M", a / 1e6)
    } else {
        let whole = a.trunc() as u64;
        let s = whole.to_string();
        let mut grouped = String::new();
        for (i, ch) in s.chars().enumerate() {
            if i > 0 && (s.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(ch);
        }
        format!("{neg}{grouped}.{:02}", ((a.fract() * 100.0).round() as u64).min(99))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_index_objects_and_arrays() {
        let v = json!({ "a": { "b": [ { "c": 1 }, { "c": 2 } ] }, "t": [["x", 3]] });
        assert_eq!(resolve(&v, "a.b.1.c"), Some(&json!(2)));
        assert_eq!(resolve(&v, "t.0.1"), Some(&json!(3)));
        assert_eq!(resolve(&v, "a.b.2.c"), None);
        assert_eq!(resolve(&v, "a.x"), None);
        assert_eq!(resolve(&v, ""), Some(&v));
    }

    #[test]
    fn figures_print_by_format() {
        assert_eq!(fmt_value(&json!(0.1234), Pct, false), "12.34%");
        assert_eq!(fmt_value(&json!(0.05), Pct, true), "+5.00%");
        assert_eq!(fmt_value(&json!(-0.05), Pct, true), "-5.00%");
        assert_eq!(fmt_value(&json!(1.2345), Ratio, false), "1.23");
        assert_eq!(fmt_value(&json!(12.0), Int, false), "12");
        assert_eq!(fmt_value(&json!("2024-03-01T00:00:00Z"), Date, false), "2024-03-01");
        assert_eq!(fmt_value(&Value::Null, Pct, false), "n/a");
        assert_eq!(fmt_value(&json!(1234567.0), Money, false), "1.23M");
        assert_eq!(fmt_value(&json!(1234.5), Money, false), "1,234.50");
        assert_eq!(fmt_value(&json!("up"), Text, false), "up");
        assert_eq!(fmt_value(&json!(0.000012), Pct, false), "0.00120%");
        assert_eq!(fmt_value(&json!(-0.0000001), Pct, false), "-0.0000100%");
        assert_eq!(fmt_value(&json!(-0.0), Pct, false), "0.00%");
        assert_eq!(fmt_value(&json!("2024-03-01T00:00:00Z"), DateTime, false), "2024-03-01");
        assert_eq!(fmt_value(&json!("2024-03-01T14:30:00Z"), DateTime, false), "2024-03-01 14:30 UTC");
        let r = json!({ "key": { "horizon": 5 } });
        assert_eq!(fill_label("Mean, {h} bars", &[("h", "key.horizon")], &r), "Mean, 5 bars");
        let r = json!({ "key": { "horizon": 1 } });
        assert_eq!(fill_label("Mean, {h} bars", &[("h", "key.horizon")], &r), "Mean, 1 bar");
    }

    #[test]
    fn a_bar_stamp_is_a_day_on_daily_bars_and_keeps_its_time_intraday() {
        // A daily bar of New York stamped at its midnight (05:00Z): a day, never "05:00 UTC".
        let s = json!("2025-01-03T05:00:00Z");
        assert_eq!(fmt_value_in(&s, DateTime, false, Some(false)), "2025-01-03");
        assert_eq!(fmt_value_in(&s, DateTime, false, Some(true)), "2025-01-03 05:00 UTC");
        assert_eq!(fmt_value_in(&json!("2025-01-03T00:00:00Z"), DateTime, false, Some(true)), "2025-01-03 00:00 UTC");
        // Served as `date`: the page shows it by the result's `intraday`.
        assert_eq!(DateTime.wire(), "date");
        let scan = to_json("signal_scan", &SIGNAL_SCAN);
        let last = scan["metrics"].as_array().unwrap().iter().find(|m| m["name"] == "last_hit").unwrap();
        assert_eq!(last["format"], "date");
        assert!(!to_json("signal_scan", &SIGNAL_SCAN).to_string().contains("\"datetime\""));
    }

    #[test]
    fn regime_annual_figures_are_percents_without_a_unit_in_their_label() {
        let figures = REGIMES.metrics.iter().filter(|m| m.path.contains("_annual"));
        let columns = REGIMES.tables[0].columns.iter().filter(|c| c.key.ends_with("_annual"));
        for (label, format) in figures.map(|m| (m.label, m.format)).chain(columns.map(|c| (c.label, c.format))) {
            assert_eq!(format, Pct, "{label}");
            assert!(!label.contains('%'), "{label}: the value carries the percent");
        }
        // The quant module's fraction (0.4206) prints as 42.06 %.
        assert_eq!(fmt_value(&json!(0.4206), Pct, true), "+42.06%");
    }

    #[test]
    fn label_keys_have_no_dot_inside_their_last_segment_and_are_unique_per_action() {
        for a in crate::lab::actions::ACTIONS {
            let ls = labels(a.id, a.view);
            for (i, (k, label)) in ls.iter().enumerate() {
                assert!(!label.is_empty(), "{k}");
                assert_eq!(k.split('.').count(), 4, "{k}: four segments, so no key is both a text and a group");
                // The same key may repeat in two tables of one action, always with one label.
                for (k2, l2) in &ls[..i] {
                    if k2 == k {
                        assert_eq!(l2, label, "{k} has two labels");
                    }
                }
            }
            let keys = a.view.metrics.iter().filter(|m| m.key).count();
            assert!((1..=8).contains(&keys), "{}: 1 to 8 key figures", a.id);
        }
    }
}
