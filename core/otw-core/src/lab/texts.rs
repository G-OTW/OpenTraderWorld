//! The English texts of the catalog's parameters: each parameter's label and help, the labels
//! of enum options and of form variants. The page translates the i18n key next to each (the
//! key is made from the same suffix), the built report and the agent read the English.
//!
//! A parameter's suffix is its key with dots as underscores (`condition.pct` is
//! `condition_pct`); a field of a form is `<form>_<variant>_<field>` (`signal_event_pct`); a
//! few keys that mean something else in one action carry that action's own suffix
//! ([`OVERRIDES`]). Labels already name the unit the user types ("Move (%)").
//!
//! The sentences the Lab writes into a result for a person to read (a row note, a result note,
//! an execution assumption, the rule of a verdict) are listed once in [`CODED`], by kind and
//! code. Each is written twice ([`put`]): its English text where a reader of the result looks
//! for it (`note`, `execution.entry`, `verdict.rule`), read by the report, the agent and MCP
//! clients; and beside it, in `<field>_coded`, the list of its sentences as
//! `{ code, args, text }`, which the page renders from `lab.<kind>.<code>` in the user's
//! language. `args` maps each placeholder to `{ value, format, signed }`, as a verdict's do.

use serde_json::{json, Map, Value};

use super::view::{fmt_value, Fmt};

/// `(suffix, label, help)`.
pub const PARAMS: &[(&str, &str, &str)] = &[
    ("confidence", "Confidence (%)", "Confidence level of the value at risk and the expected shortfall, in percent (95 = 95 %)."),
    ("from", "From (date)", "First day of the window, YYYY-MM-DD. Empty: the run scope's, else the universe's."),
    ("until", "Until (date)", "Last day of the window, YYYY-MM-DD, included. Empty: the run scope's, else the universe's."),
    ("lags", "Lags (periods)", "Lags shown in the correlogram."),
    ("risk_free", "Risk-free rate (%)", "Annual risk-free rate, in percent (3 = 3 % a year)."),
    ("benchmark_sharpe", "Benchmark Sharpe", "Annual Sharpe ratio the probabilistic Sharpe is measured against."),
    ("window", "Window (bars)", "Length of the rolling window, in bars."),
    ("horizon", "Forecast horizon (bars)", "Bars ahead the GARCH forecast covers."),
    ("states", "States", "Number of hidden regimes, 2 to 4."),
    ("measure", "Measure at", "Clock the returns are measured on: auto, stored, or a timeframe such as 1d, 1w or 1M (never finer than the stored bars)."),
    ("max_lag", "Max lag (periods)", "Largest lag of the lead and lag correlation and of the Granger tests."),
    ("log", "Log prices", "Work on log prices instead of raw prices."),
    ("linkage", "Linkage", "How clusters are joined in the dendrogram and the risk parity weights."),
    ("samples", "Samples", "Random portfolios drawn for the efficient frontier."),
    ("target", "Target volatility (%)", "Annual volatility the exposure aims at, in percent (10 = 10 %)."),
    ("estimator", "Estimator", "How the current volatility is estimated."),
    ("max_leverage", "Max leverage", "Largest exposure allowed, as a multiple of the equity (2 = 200 %)."),
    ("equity", "Equity", "Account equity, to count the units to hold at the last close. Optional."),
    ("condition_kind", "Condition", "What must happen on a bar for it to count as an event, judged at the bar's close."),
    ("condition_pct", "Move (%)", "Size of the move or the gap, in percent (2 = 2 %)."),
    ("condition_period", "Period (bars)", "Bars of the moving average, of the RSI, or of the lookback."),
    ("condition_level", "Level", "RSI level the line must cross."),
    ("condition_count", "Count", "How many closes in a row."),
    ("condition_mult", "Multiple", "Volume against its average: 2 = twice the average."),
    ("horizons", "Horizons (bars)", "Bars after each event the forward return is measured over: whole numbers."),
    ("key_horizon", "Key horizon (bars)", "The horizon the key figures and the verdict read. Empty: the Bars after value when it is one of the horizons, else the first horizon."),
    ("pre", "Bars before", "Bars shown before the event on the average path."),
    ("post", "Bars after", "Bars shown after the event on the average path."),
    ("min_gap", "Min bars between", "Fewest bars between two counted events, so overlapping windows are not counted twice."),
    ("win_rate", "Win rate (%)", "Share of winning trades, in percent (55 = 55 %)."),
    ("avg_win", "Average win", "Average winning trade, in any unit (the same as the average loss)."),
    ("avg_loss", "Average loss", "Average losing trade, a positive number in the same unit as the average win."),
    ("payoff", "Payoff ratio", "Average win over the amount risked per trade (in R)."),
    ("risk", "Risk per trade (%)", "Share of the capital risked on each trade, in percent (1 = 1 %)."),
    ("ruin", "Ruin threshold (%)", "Drawdown that counts as ruin, in percent of the starting capital (50 = 50 %)."),
    ("sizing", "Sizing", "Fixed: the same amount each trade. Fractional: a share of the current capital."),
    ("ruin_horizon", "Trades per path", "Trades simulated on each path."),
    ("paths", "Paths", "Simulated paths."),
    ("scope", "Search in", "Where the candidates come from: a universe, or every dataset of the catalog with the same timeframe."),
    ("universe_id", "Universe", "The universe the candidates come from. Empty: the study's universe when it has exactly one."),
    ("top", "How many", "Most similar assets listed."),
    ("method", "Method", "Correlation of returns, distance between profiles, or both."),
    ("similar_window", "Window (common periods)", "Only the last N common periods are correlated. Empty: all of them."),
    ("signal", "Signal", "The Scanner signal to look for: a saved one, or an event, a pattern or a time built here."),
    ("save_as_scanner", "Also set it up in the Scanner", "Create a Scanner hive of these assets and an alert on the signal, named after the study."),
    ("strategy", "Strategy", "A saved Backtest strategy, or a simple rule built here: enter when a condition fires, hold some bars."),
    ("save", "Keep the backtest runs", "Save each run of a saved strategy in the Backtest history, named after the study. A rule built here runs in the Lab and keeps nothing."),
    ("ticker", "Company", "Ticker of a company stored in Fundamentals."),
    ("series", "Macro series", "A series stored in Fundamentals."),
    ("tickers", "Companies", "Tickers of companies stored in Fundamentals."),
    // The signal form.
    ("signal_saved_signal_id", "Scanner signal", "A signal saved in the Scanner (any builder, node graphs and scripts included)."),
    ("signal_event_kind", "Event", "What happened on the bar, as the Scanner judges it."),
    ("signal_event_pct", "Move (%)", "Size of the move or the gap, in percent (2 = 2 %)."),
    ("signal_event_bars", "Bars", "Bars of the move, or the lookback of the new high or low."),
    ("signal_event_direction", "Direction", "Up, down or either way."),
    ("signal_event_factor", "Multiple", "Volume or range against its average: 2 = twice the average."),
    ("signal_event_period", "Average over (bars)", "Bars of the average the volume or the range is compared with."),
    ("signal_event_timezone", "Timezone", "Where the day starts for a move from the open (an IANA name such as America/New_York). Empty: UTC."),
    ("signal_pattern_kind", "Pattern", "The candle pattern or price structure, as the Scanner judges it."),
    ("signal_pattern_direction", "Direction", "Up, down or either way."),
    ("signal_pattern_bars", "Bars", "Lookback of the breakout, or length of the consolidation."),
    ("signal_pattern_max_range_pct", "Max range (%)", "Largest span of the consolidation, in percent of the price."),
    ("signal_pattern_count", "Count", "Bars in a row with a higher high and a higher low (or lower ones)."),
    ("signal_time_weekdays", "Days of the week", "Whole numbers, 1 = Monday to 7 = Sunday. Empty: every day."),
    ("signal_time_from", "From (HH:MM)", "Start of a daily window, local time. Goes with Until."),
    ("signal_time_to", "Until (HH:MM)", "End of the daily window, local time. Before From, the window runs overnight."),
    ("signal_time_at", "At (HH:MM)", "Holds on the bar during which the clock reads this time."),
    ("signal_time_timezone", "Timezone", "IANA timezone of the days and the times. Empty: UTC."),
    // The strategy form.
    ("strategy_saved_strategy_id", "Backtest strategy", "A strategy saved in the Backtest module, run by its engine."),
    ("strategy_condition_hold_direction", "Side", "Long buys when the condition fires, short sells."),
    ("strategy_condition_hold_condition", "Enter when", "The condition, judged at the bar's close; the entry is at the next bar's open."),
    ("strategy_condition_hold_pct", "Move (%)", "Size of the move or the gap, in percent (2 = 2 %)."),
    ("strategy_condition_hold_period", "Period (bars)", "Bars of the moving average, of the RSI, or of the lookback."),
    ("strategy_condition_hold_level", "Level", "RSI level the line must cross."),
    ("strategy_condition_hold_count", "Count", "How many closes in a row."),
    ("strategy_condition_hold_mult", "Multiple", "Volume against its average: 2 = twice the average."),
    ("strategy_condition_hold_hold", "Hold (bars)", "Bars the position is held; it closes at the open of the next bar."),
    ("strategy_condition_hold_stop_pct", "Stop (%)", "Loss from the entry price that closes the trade, in percent. Empty: no stop."),
    ("strategy_condition_hold_target_pct", "Target (%)", "Gain from the entry price that closes the trade, in percent. Empty: no target."),
    ("strategy_settings_settings", "Engine settings (JSON)", "The Backtest engine's settings object, as a saved strategy stores it. For advanced use."),
];

/// A key that means something else in one action: `(action, key, suffix)`.
pub const OVERRIDES: &[(&str, &str, &str)] = &[("ruin", "horizon", "ruin_horizon"), ("similar", "window", "similar_window")];

/// Option labels: `(scope, value, label)`. Scope `""` is the shared `lab.options.<value>`,
/// any other `lab.choice.<scope>.<value>`.
pub const OPTIONS: &[(&str, &str, &str)] = &[
    ("", "single", "Single"),
    ("", "complete", "Complete"),
    ("", "average", "Average"),
    ("", "ward", "Ward"),
    ("", "rolling", "Rolling"),
    ("", "ewma", "EWMA"),
    ("", "fixed", "Fixed"),
    ("", "fractional", "Fractional"),
    ("", "gap_up", "Gap up"),
    ("", "gap_down", "Gap down"),
    ("", "big_up", "Big up close"),
    ("", "big_down", "Big down close"),
    ("", "cross_above_sma", "Close crosses above SMA"),
    ("", "cross_below_sma", "Close crosses below SMA"),
    ("", "rsi_below", "RSI crosses below level"),
    ("", "rsi_above", "RSI crosses above level"),
    ("", "new_high", "New N-bar high close"),
    ("", "new_low", "New N-bar low close"),
    ("", "streak_up", "N higher closes in a row"),
    ("", "streak_down", "N lower closes in a row"),
    ("", "volume_spike", "Volume spike"),
    ("", "universe", "Study universe"),
    ("", "catalog", "Whole catalog"),
    ("", "correlation", "Correlation"),
    ("", "features", "Profile features"),
    ("", "both", "Both"),
    ("scanner_event", "move_from_open", "Move from the open"),
    ("scanner_event", "move", "Move over N bars"),
    ("scanner_event", "new_high", "New N-bar high"),
    ("scanner_event", "new_low", "New N-bar low"),
    ("scanner_event", "gap", "Gap from the previous close"),
    ("scanner_event", "volume_spike", "Volume spike"),
    ("scanner_event", "range_expansion", "Range expansion"),
    ("scanner_pattern", "engulfing", "Engulfing"),
    ("scanner_pattern", "pin_bar", "Pin bar"),
    ("scanner_pattern", "inside_bar", "Inside bar"),
    ("scanner_pattern", "outside_bar", "Outside bar"),
    ("scanner_pattern", "doji", "Doji"),
    ("scanner_pattern", "hammer", "Hammer"),
    ("scanner_pattern", "shooting_star", "Shooting star"),
    ("scanner_pattern", "three_bar_reversal", "Three-bar reversal"),
    ("scanner_pattern", "breakout", "Breakout"),
    ("scanner_pattern", "consolidation", "Consolidation"),
    ("scanner_pattern", "hh_hl", "Higher highs and higher lows"),
    ("scanner_pattern", "lh_ll", "Lower highs and lower lows"),
    ("direction", "up", "Up"),
    ("direction", "down", "Down"),
    ("direction", "either", "Either way"),
    ("side", "long", "Long"),
    ("side", "short", "Short"),
];

/// Variant labels: `(form, variant, label)`, key `lab.variant.<form>.<variant>`.
pub const VARIANTS: &[(&str, &str, &str)] = &[
    ("signal", "saved", "A saved Scanner signal"),
    ("signal", "event", "An event"),
    ("signal", "pattern", "A candle pattern"),
    ("signal", "time", "A time of day or week"),
    ("strategy", "saved", "A saved Backtest strategy"),
    ("strategy", "condition_hold", "Enter on a condition, hold N bars"),
    ("strategy", "settings", "Engine settings (advanced)"),
];

/// The label and help of a parameter suffix.
pub fn param(suffix: &str) -> Option<(&'static str, &'static str)> {
    PARAMS.iter().find(|(s, _, _)| *s == suffix).map(|(_, l, h)| (*l, *h))
}

/// The suffix of a top-level parameter of `action`.
pub fn suffix(action: &str, key: &str) -> String {
    OVERRIDES
        .iter()
        .find(|(a, k, _)| *a == action && *k == key)
        .map(|(_, _, s)| s.to_string())
        .unwrap_or_else(|| key.replace('.', "_"))
}

/// The i18n key and English label of an option.
pub fn option(scope: &str, value: &str) -> (String, &'static str) {
    let key = if scope.is_empty() { format!("lab.options.{value}") } else { format!("lab.choice.{scope}.{value}") };
    let label = OPTIONS.iter().find(|(s, v, _)| *s == scope && *v == value).map(|(_, _, l)| *l).unwrap_or("");
    (key, label)
}

pub fn variant(form: &str, id: &str) -> (String, &'static str) {
    let label = VARIANTS.iter().find(|(f, v, _)| *f == form && *v == id).map(|(_, _, l)| *l).unwrap_or("");
    (format!("lab.variant.{form}.{id}"), label)
}

/// `n` and its noun, singular for one: `count(1, "bar", "bars")` is `1 bar`.
pub fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// The plural nouns a server sentence or label counts, with their singular. Longer phrases
/// first, so `common periods` is read before `periods`.
const COUNTED: &[(&str, &str)] = &[
    ("common periods", "common period"),
    ("observations", "observation"),
    ("companies", "company"),
    ("periods", "period"),
    ("events", "event"),
    ("trades", "trade"),
    ("assets", "asset"),
    ("times", "time"),
    ("bars", "bar"),
    ("hits", "hit"),
    ("rows", "row"),
];

/// A text filled from a template with counts, singular after a lone 1: `Over 1 bars` reads
/// `Over 1 bar`, `(1 events, ...)` reads `(1 event, ...)`. Only a 1 standing alone counts:
/// `0.1`, `11`, `1.5` or `21 bars` stay as they are.
pub fn singular_counts(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let alone = b[i] == b'1'
            && b.get(i + 1) == Some(&b' ')
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'.' | b',' | b'_')));
        if alone {
            let rest = &s[i + 2..];
            let hit = COUNTED.iter().find(|(many, _)| {
                rest.starts_with(many) && rest[many.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric())
            });
            if let Some((many, one)) = hit {
                out.push_str("1 ");
                out.push_str(one);
                i += 2 + many.len();
                continue;
            }
        }
        let ch = s[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// One placeholder of a sentence: its value and how it is formatted.
pub fn arg(value: Value, format: Fmt, signed: bool) -> Value {
    json!({ "value": value, "format": format.as_str(), "signed": signed })
}

/// A whole number placeholder.
pub fn arg_int(n: impl Into<Value>) -> Value {
    arg(n.into(), Fmt::Int, false)
}

/// A word placeholder (a ticker, a timeframe), written as it is.
pub fn arg_text(s: impl Into<Value>) -> Value {
    arg(s.into(), Fmt::Text, false)
}

/// A fraction shown as a percent.
pub fn arg_pct(x: f64) -> Value {
    arg(json!(x), Fmt::Pct, false)
}

/// A threshold with two decimals (0.05, 0.80).
pub fn arg_ratio(x: f64) -> Value {
    arg(json!(x), Fmt::Ratio, false)
}

/// The English sentence of a template, its placeholders formatted, a lone 1 in the singular.
pub fn sentence(template: &str, args: &Map<String, Value>) -> String {
    let mut out = template.to_string();
    for (k, a) in args {
        let fmt = match a["format"].as_str() {
            Some("pct") => Fmt::Pct,
            Some("int") => Fmt::Int,
            Some("ratio") => Fmt::Ratio,
            Some("text") => Fmt::Text,
            _ => Fmt::Number,
        };
        let v = &a["value"];
        let text = match fmt {
            Fmt::Number => match v.as_f64().filter(|x| x.is_finite()) {
                Some(x) if x.abs() < 0.001 && x != 0.0 => format!("{x:.1e}"),
                Some(x) => format!("{x:.3}"),
                None => "n/a".into(),
            },
            _ => fmt_value(v, fmt, a["signed"].as_bool().unwrap_or(false)),
        };
        out = out.replace(&format!("{{{k}}}"), &text);
    }
    singular_counts(&out)
}

/// Every sentence the Lab writes into a result for a person to read: `(kind, code, English
/// template)`, i18n key `lab.<kind>.<code>`. Kinds: `note` (a row note, a result note, an asset
/// that failed for a reason the Lab gives), `exec` (an execution assumption of the Lab's own
/// backtest rule), `rule` (how a verdict is decided, one per action that gives one, its code the
/// action id). Placeholders are `{name}`, filled from the sentence's `args`; the page's own
/// templates count their words (`{n:bars}`).
pub const CODED: &[(&str, &str, &str)] = &[
    // Row and result notes.
    ("note", "key_horizon_moved", "The key horizon {asked} was not measured (longer than half the history, or not among the horizons), so the figures read {h} bars."),
    ("note", "momentum_some", "The 12-1 momentum needs about 13 months of common history: it could not be read here. The shorter lookback returns that exist are shown."),
    ("note", "momentum_none", "The 12-1 momentum needs about 13 months of common history: it could not be read for any asset. The shorter lookback returns that exist are shown."),
    ("note", "condition_never_traded", "The condition fired {n} times and no trade could open."),
    ("note", "closed_at_end", "The last trade was still open on the last bar: it is closed at that close."),
    ("note", "underpowered", "underpowered: {n} trades (under {min}, the statistics are mostly noise)"),
    ("note", "rule_too_few_bars", "{asset} has {n} bars in the window: too few for a {hold} bar hold"),
    ("note", "rule_not_kept", "A rule built in the Lab is not a Backtest strategy: nothing was kept in the Backtest history."),
    ("note", "scan_unknown_timeframe", "unknown timeframe: {error}"),
    ("note", "scan_too_few_bars", "too few closed bars stored"),
    ("note", "scan_horizon_left_out", "a horizon longer than half the history is left out"),
    ("note", "corr_too_few", "Only {n} common periods: at least {min} are needed for a correlation."),
    ("note", "corr_no_bars", "No bars are stored for this dataset."),
    ("note", "corr_other_provider", "Intraday bars from another provider cannot be aligned: their sessions are anchored differently."),
    ("note", "corr_coarser_clock", "Measured on {tf} periods: the two trade on different calendars (one also trades weekends), so the correlation is read on a clock both share."),
    ("note", "profile_too_few_bars", "Too few bars for a profile: at least {min} are needed."),
    ("note", "all_coarser_clock", "Every correlation is measured on {tf} periods: these assets trade on a different calendar from {ticker} (one also trades weekends)."),
    ("note", "not_in_fundamentals", "{ticker} is not stored in Fundamentals: add it there from the company search, then run again."),
    // Execution assumptions of the Lab's backtest rule.
    ("exec", "entry_next_open", "at the open of the bar after the condition bar closes"),
    ("exec", "exit_after_hold", "at the open of the bar after {hold} bars held, or at the stop or target level when a bar reaches it (at the open when the bar opens past it; the stop first when one bar reaches both); a trade still open on the last bar closes at its close"),
    ("exec", "one_position", "one at a time, all the equity, compounded; a condition that fires while in a position is not traded, the close of the last held bar included"),
    ("exec", "adjusted_prices", "adjusted for splits and dividends where the dataset stores an adjusted series, as the Backtest engine trades by default (raw bars otherwise); buy and hold reads the same prices, first close to last close"),
    ("exec", "backtest_costs", "fee {fee}, spread {spread}, slippage {slippage} on each fill (the Backtest module's defaults)"),
    ("exec", "why_lab", "the Backtest engine has no exit after a number of bars held and no gap condition, so this rule is computed by the Lab over the stored bars"),
    // How each verdict is decided.
    ("rule", "events", "too few under {min_n} events with a full window; above or below the baseline when the p-value against it is under {alpha}; no edge otherwise"),
    ("rule", "signal_scan", "too few under {min_n} hits with a full window; above or below the baseline when the p-value against it is under {alpha}; no edge otherwise"),
    ("rule", "backtest", "too few under {min_trades} trades in all; beats buy and hold when the mean of the total return minus buy and hold is above 0 and more than half the assets beat it; trails buy and hold in the mirror case; mixed otherwise"),
    ("rule", "pairs", "too few under {min_periods} common periods; cointegrated when the Engle-Granger p-value is under {alpha}; not cointegrated otherwise"),
    ("rule", "similar", "too few when no candidate could be scored; else by the closest asset's return correlation (a close match from {close_corr}, a loose one from {loose_corr}), or by its feature distance when correlations are not read (close up to {close_dist}, loose up to {loose_dist})"),
];

/// A sentence of [`CODED`] with its placeholders: `{ code, args, text }`, `text` its English.
pub fn said(kind: &str, code: &str, args: &[(&str, Value)]) -> Value {
    let template = CODED.iter().find(|(k, c, _)| *k == kind && *c == code).map(|(_, _, t)| *t);
    #[cfg(test)]
    assert!(template.is_some(), "lab.{kind}.{code} is not in texts::CODED");
    let args: Map<String, Value> = args.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    let text = sentence(template.unwrap_or(""), &args);
    #[cfg(test)]
    assert!(!text.contains('{'), "lab.{kind}.{code}: a placeholder has no argument: {text}");
    json!({ "code": code, "args": args, "text": text })
}

/// Write the text field `field` of `obj` from its sentences ([`said`]): their English joined
/// by a space in `field`, the sentences in `<field>_coded`. No sentence: both are null.
pub fn put(obj: &mut Value, field: &str, parts: Vec<Value>) {
    if parts.is_empty() {
        obj[field] = Value::Null;
        obj[format!("{field}_coded")] = Value::Null;
        return;
    }
    let text = parts.iter().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join(" ");
    obj[field] = json!(text);
    obj[format!("{field}_coded")] = Value::Array(parts);
}

/// A text field written from a text the Lab did not write (another module's error or warning):
/// the English as it came, no coded form.
pub fn put_foreign(obj: &mut Value, field: &str, text: Value) {
    obj[field] = text;
    obj[format!("{field}_coded")] = Value::Null;
}

/// The coded form of a warning the Backtest engine writes, when the Lab knows it: the
/// `underpowered: N trades (under M, ...)` note. `None` for any other text.
pub fn engine_warning(text: &str) -> Option<Value> {
    let rest = text.strip_prefix("underpowered: ")?;
    let (n, rest) = rest.split_once(" trade")?;
    let min = rest.split_once("(under ")?.1.split(|c: char| !c.is_ascii_digit()).next()?;
    let (n, min): (u64, u64) = (n.trim().parse().ok()?, min.parse().ok()?);
    Some(said("note", "underpowered", &[("n", arg_int(n)), ("min", arg_int(min))]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `.rs` file under `dir`, with its text.
    fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                sources(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
            }
        }
    }

    /// The calls of `said` whose kind and code are literals, in a source text.
    fn said_calls(src: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (i, _) in src.match_indices("said(") {
            let Some(rest) = src[i + 5..].trim_start().strip_prefix('"') else { continue };
            let Some((kind, rest)) = rest.split_once('"') else { continue };
            let Some(rest) = rest.trim_start().strip_prefix(',').map(str::trim_start).and_then(|r| r.strip_prefix('"')) else { continue };
            let Some((code, _)) = rest.split_once('"') else { continue };
            out.push((kind.to_string(), code.to_string()));
        }
        out
    }

    #[test]
    fn every_text_the_lab_writes_has_a_code_in_one_registry() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        sources(&root.join("lab"), &mut files);
        for e in std::fs::read_dir(&root).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("lab_") && name.ends_with(".rs") {
                files.push((name, std::fs::read_to_string(e.path()).unwrap()));
            }
        }
        let mut used = std::collections::BTreeSet::new();
        for (file, src) in &files {
            for (kind, code) in said_calls(src) {
                assert!(CODED.iter().any(|(k, c, _)| *k == kind && *c == code), "{file}: lab.{kind}.{code} is not in texts::CODED");
                used.insert((kind, code));
            }
            // A note or a result text is written through `put`, never as a bare English string
            // (the agent's own tool answers are for the model, not the page).
            if file.contains("/lab/agent/") {
                continue;
            }
            for bare in ["[\"note\"] = json!(\"", "[\"note\"] = json!(format!", "_note\"] = json!(", "\"note\": not_stored", "\"measured_note\": measured_on.map"] {
                assert!(!src.contains(bare), "{file}: `{bare}` writes a text without its code");
            }
        }
        // A rule's code is its action's id; every other sentence is written somewhere.
        for (kind, code, template) in CODED {
            assert!(!template.contains('\u{2014}') && !template.contains("--"), "lab.{kind}.{code}");
            if *kind == "rule" {
                assert!(crate::lab::actions::ACTIONS.iter().any(|a| a.id == *code), "lab.rule.{code}: no such action");
            } else {
                assert!(used.contains(&(kind.to_string(), code.to_string())), "lab.{kind}.{code} is never written");
            }
            assert_eq!(CODED.iter().filter(|(k, c, _)| k == kind && c == code).count(), 1, "lab.{kind}.{code} twice");
        }
    }

    /// The page's copy of the registry (`frontend/src/lib/modules/lab/coded-texts.json`), which
    /// the page's tests check against every language pack: it must list exactly [`CODED`].
    #[test]
    fn the_page_reads_the_same_registry() {
        let mut expected = serde_json::Map::new();
        for (kind, code, template) in CODED {
            let group = expected.entry(kind.to_string()).or_insert_with(|| json!({}));
            group[*code] = json!(template);
        }
        let expected = Value::Object(expected);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontend/src/lib/modules/lab/coded-texts.json");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let found: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        assert_eq!(found, expected, "{} must hold:\n{}", path.display(), serde_json::to_string_pretty(&expected).unwrap());
    }

    #[test]
    fn a_coded_text_carries_its_english_and_its_figures() {
        let s = said("note", "condition_never_traded", &[("n", arg_int(1))]);
        assert_eq!(s["code"], "condition_never_traded");
        assert_eq!(s["args"]["n"], json!({ "value": 1, "format": "int", "signed": false }));
        assert_eq!(s["text"], "The condition fired 1 time and no trade could open.");
        let mut row = json!({});
        put(&mut row, "note", vec![said("note", "corr_no_bars", &[]), said("note", "profile_too_few_bars", &[("min", arg_int(60))])]);
        assert_eq!(row["note"], "No bars are stored for this dataset. Too few bars for a profile: at least 60 are needed.");
        assert_eq!(row["note_coded"].as_array().map(Vec::len), Some(2));
        put(&mut row, "note", Vec::new());
        assert!(row["note"].is_null() && row["note_coded"].is_null());
        let w = engine_warning("underpowered: 3 trades (under 30, the statistics are mostly noise)").unwrap();
        assert_eq!((w["args"]["n"]["value"].as_u64(), w["args"]["min"]["value"].as_u64()), (Some(3), Some(30)));
        assert!(engine_warning("frictionless run").is_none());
    }

    #[test]
    fn one_reads_singular_and_only_a_lone_one() {
        assert_eq!(count(1, "bar", "bars"), "1 bar");
        assert_eq!(count(0, "bar", "bars"), "0 bars");
        assert_eq!(count(5, "trade", "trades"), "5 trades");
        assert_eq!(singular_counts("Over 1 bars after a hit (1 hits, p = 0.5)"), "Over 1 bar after a hit (1 hit, p = 0.5)");
        assert_eq!(singular_counts("Forward return, 1 bars"), "Forward return, 1 bar");
        assert_eq!(singular_counts("Only 1 common periods: at least 60"), "Only 1 common period: at least 60");
        assert_eq!(singular_counts("beat it on 1 of 1 assets (1 trades)."), "beat it on 1 of 1 asset (1 trade).");
        for kept in ["Over 11 bars", "Over 21 bars", "0.1 bars", "1.5 bars", "5 bars", "1 barsx", "x1 bars", "Over 1 bar window"] {
            assert_eq!(singular_counts(kept), kept);
        }
        assert_eq!(singular_counts("été 1 bars"), "été 1 bar");
    }
}
