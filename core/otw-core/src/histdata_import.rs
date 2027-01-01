//! Reading an OHLCV series out of a file the user already has.
//!
//! Same front half as every other import in the app (`crate::import`): bytes become a
//! grid, columns are scored against the shared multilingual dictionary and against their
//! own values, and the proposed mapping is *shown* before a single bar is written. What
//! differs is the far end: a row here is a **period**, not a transaction, and it lands in
//! `histdata_bars` under a dataset filed against the reserved `import` provider.
//!
//! Three things this import will not do:
//!   - **guess the instrument.** A file says "Close"; it does not say the bars are AAPL
//!     daily. Ticker, timeframe and asset type are asked for, and a timeframe that is not
//!     a timeframe is an error naming the vocabulary, never a string written to the
//!     catalog for the alignment layer to choke on later.
//!   - **guess the clock.** A naive timestamp is read in the offset the user names; an
//!     epoch integer is read at the precision the column actually carries. Both are shown
//!     back as real dates in the preview, which is the only way to notice a wrong one.
//!   - **average two tapes.** The source (the broker or vendor the file came from) is part
//!     of an imported dataset's identity, so the same ticker exported by two brokers stays
//!     two series. Re-importing the same file, though, lands on the same dataset and
//!     overwrites bar for bar: an import is idempotent, never additive.
//!
//! The file rides in the request body as base64 on every call, like the journal and
//! portfolio imports: no server-side upload state, no temp file, nothing to clean up.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use uuid::Uuid;

use otw_store::histdata::{self as store, Bar};

use crate::import::detect::{self, Profile};
use crate::import::dict;
use crate::import::parse::{self, DateOrder, Grid};
use crate::timeframe::Timeframe;

/// Learned header aliases are per target set (see `crate::import::dict`).
const ALIAS_SCOPE: &str = "histdata";

/// Bars one commit may write. A decade of 1m bars is ~3.5M rows and belongs in a download,
/// not in a browser round trip; the cap is what a 20 MB file can plausibly hold anyway.
pub const MAX_BARS: usize = 1_000_000;

/// Timestamps outside this are a misread column (a price read as an epoch, a two-digit
/// year), not history. Bounds are deliberately wide: some indices publish back to 1900.
const TS_MIN_YEAR: i32 = 1800;
const TS_MAX_YEAR: i32 = 2200;

// ── The mapping document ─────────────────────────────────────────────────────

/// How to read the file. Everything about the *file*; nothing about the instrument.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mapping {
    /// 0-based index of the header row inside the file (skips export preambles).
    #[serde(default)]
    pub header_row: Option<usize>,
    #[serde(default)]
    pub delimiter: Option<String>,
    /// Which table of a stacked export to read. `None` = pick the biggest,
    /// `Some("")` = read the file flat, ignoring the sections.
    #[serde(default)]
    pub section: Option<String>,
    /// Decimal separator, forced for the whole file: "auto" | "." | ",".
    #[serde(default = "auto")]
    pub decimal: String,
    /// "auto" | "dmy" | "mdy" | "ymd".
    #[serde(default = "auto")]
    pub date_order: String,
    /// Minutes to apply to timestamps that carry no zone of their own. A bar is a period,
    /// so this is not cosmetic: it decides which period every row in the file belongs to.
    #[serde(default)]
    pub tz_offset: i32,
    /// How to read the timestamp column: "auto" | "text" | "s" | "ms" | "us" | "ns" |
    /// "ymdh" (`YYYYMMDDHH`).
    #[serde(default = "auto")]
    pub ts_unit: String,
    /// column index (as a string) → target field id, or "ignore".
    #[serde(default)]
    pub columns: BTreeMap<String, String>,
    /// `ohlcv` (bars, the default) or `value`: one number per period, stored as a
    /// Fundamentals series. A value file maps `period_start`, `value` and optionally
    /// `released_at`; see [`commit_values`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shape: String,
}

fn auto() -> String {
    "auto".to_string()
}

impl Default for Mapping {
    fn default() -> Self {
        Self {
            header_row: None,
            delimiter: None,
            section: None,
            decimal: auto(),
            date_order: auto(),
            tz_offset: 0,
            ts_unit: auto(),
            columns: BTreeMap::new(),
            shape: String::new(),
        }
    }
}

impl Mapping {
    fn delimiter_char(&self) -> Option<char> {
        match self.delimiter.as_deref() {
            Some("\\t") | Some("\t") => Some('\t'),
            Some(s) => s.chars().next(),
            None => None,
        }
    }
}

// ── What the bars are ────────────────────────────────────────────────────────

/// The instrument the file is bars *of*, and how the user files it. None of it can be
/// read from the file, so all of it is asked.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Destination {
    /// Free text (crypto, equity, etf, fx, index, …): it only groups the catalog.
    #[serde(default)]
    pub asset_type: String,
    #[serde(default)]
    pub ticker: String,
    /// Canonical timeframe (`1m`, `4h`, `1d`, `1w`, `1M`).
    #[serde(default)]
    pub timeframe: String,
    /// Where the file came from: a broker, a venue, a data vendor. Free text, and part of
    /// the dataset's identity.
    #[serde(default)]
    pub source: String,
    /// The user's own name for the series.
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Value shape only: the unit the values are in, and the series' frequency (`1d`, `1W`,
    /// `1M`, `1Q`, `1Y` or `irregular`).
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub frequency: String,
}

impl Destination {
    fn asset_type(&self) -> String {
        self.asset_type.trim().to_lowercase()
    }
    fn ticker(&self) -> String {
        self.ticker.trim().to_string()
    }
    fn timeframe(&self) -> String {
        self.timeframe.trim().to_string()
    }
    fn source(&self) -> String {
        self.source.trim().to_string()
    }
    /// Tags, trimmed, de-duplicated, order kept.
    fn tags(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in &self.tags {
            let t = t.trim();
            if !t.is_empty() && !out.iter().any(|k| k.eq_ignore_ascii_case(t)) {
                out.push(t.to_string());
            }
        }
        out
    }

    /// Everything a commit needs, or the first thing missing said as a fixable sentence.
    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(!self.ticker().is_empty(), "a ticker is required: the file does not say which instrument these bars are");
        anyhow::ensure!(!self.asset_type().is_empty(), "an asset type is required (crypto, equity, etf, fx, index, …)");
        let tf = self.timeframe();
        anyhow::ensure!(!tf.is_empty(), "a timeframe is required: 1m, 5m, 15m, 1h, 4h, 1d, 1w or 1M");
        Timeframe::parse(&tf)
            .map_err(|e| anyhow::anyhow!("{tf:?} is not a timeframe ({e}). Use 1m, 5m, 15m, 1h, 4h, 1d, 1w or 1M"))?;
        Ok(())
    }
}

// ── Reading one row ──────────────────────────────────────────────────────────

/// How a timestamp column is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TsUnit {
    Auto,
    Text,
    Secs,
    Millis,
    Micros,
    Nanos,
    /// `YYYYMMDDHH`: ten digits, like an epoch in seconds, so it has to be named.
    DateHour,
}

impl TsUnit {
    fn from_str(s: &str) -> Self {
        match s {
            "text" => TsUnit::Text,
            "s" | "sec" | "secs" => TsUnit::Secs,
            "ms" => TsUnit::Millis,
            "us" => TsUnit::Micros,
            "ns" => TsUnit::Nanos,
            "ymdh" => TsUnit::DateHour,
            _ => TsUnit::Auto,
        }
    }
    fn label(&self) -> &'static str {
        match self {
            TsUnit::Auto => "auto",
            TsUnit::Text => "text",
            TsUnit::Secs => "s",
            TsUnit::Millis => "ms",
            TsUnit::Micros => "us",
            TsUnit::Nanos => "ns",
            TsUnit::DateHour => "ymdh",
        }
    }
    fn divisor(&self) -> Option<i64> {
        match self {
            TsUnit::Secs => Some(1),
            TsUnit::Millis => Some(1_000),
            TsUnit::Micros => Some(1_000_000),
            TsUnit::Nanos => Some(1_000_000_000),
            _ => None,
        }
    }
}

/// An integer that can only be an epoch, and at which precision.
///
/// Decided by magnitude, not by digit count, so a pre-1970 (negative) second stamp and a
/// 2038 one are read the same way. The windows do not overlap: seconds run out of range
/// four orders of magnitude before milliseconds begin.
fn epoch_unit(n: i64) -> Option<TsUnit> {
    let a = n.unsigned_abs() as f64;
    if (1e8..4e9).contains(&a) {
        Some(TsUnit::Secs)
    } else if (1e11..4e12).contains(&a) {
        Some(TsUnit::Millis)
    } else if (1e14..4e15).contains(&a) {
        Some(TsUnit::Micros)
    } else if (1e17..4e18).contains(&a) {
        Some(TsUnit::Nanos)
    } else {
        None
    }
}

/// A cell holding a plain number and nothing else (sign, digits, decimals), as its whole
/// part. A cell with a `-`, `/`, `:` or `T` in it is a date: its digits are never an epoch.
fn plain_number(cell: &str) -> Option<i64> {
    let s = cell.trim();
    let digits = s.strip_prefix('-').unwrap_or(s);
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    let all_digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !all_digits(whole) || !all_digits(decimals) {
        return None;
    }
    s.split('.').next()?.parse().ok()
}

/// How a timestamp column is written, asked of the whole column and never of one cell, so
/// one stray value cannot flip the reading of the rest.
///
/// One written date makes it a column of dates. Digits alone are ambiguous at two lengths:
/// twelve (`YYYYMMDDHHMM`, or milliseconds of the year 1976) and ten (`YYYYMMDDHH`, or
/// seconds). The calendar settles both, and for ten digits only where the epoch would be in
/// the future, which no bar is.
fn detect_ts(values: &[&str], now: OffsetDateTime) -> TsUnit {
    let (mut plain, mut stamps, mut hours, mut epochs) = (0usize, 0usize, 0usize, 0usize);
    let mut unit = None;
    for v in values.iter().map(|v| v.trim()).filter(|v| !v.is_empty()) {
        let Some(n) = plain_number(v) else {
            if parse::parse_datetime(v, DateOrder::Auto, 0).is_some() {
                return TsUnit::Text;
            }
            continue;
        };
        plain += 1;
        if let Some(u) = epoch_unit(n) {
            epochs += 1;
            unit = unit.or(Some(u));
        }
        if parse::compact_stamp(v, UtcOffset::UTC).is_some() {
            match v.len() {
                10 if n > now.unix_timestamp() => hours += 1,
                12 => stamps += 1,
                _ => {}
            }
        }
    }
    // A majority, not all: one damaged cell is an error on its row, not another reading of
    // the whole file.
    if stamps * 2 > plain {
        TsUnit::Text
    } else if hours * 2 > plain {
        TsUnit::DateHour
    } else if plain > 0 && epochs * 10 >= plain * 9 {
        unit.unwrap_or(TsUnit::Text)
    } else {
        TsUnit::Text
    }
}

/// The day/month order of a column of written dates. `Err` when nothing in the file decides
/// it: 01/02 is then two different days, and picking one would be a guess.
fn detect_order(values: &[&str]) -> Result<DateOrder, ()> {
    if let Some(order) = parse::column_date_order(values) {
        return Ok(order);
    }
    // No component is past 12. A file lists its bars in time order, one way or the other, so
    // an order that shuffles them is the wrong one.
    let read = |order| -> Vec<OffsetDateTime> {
        values.iter().filter_map(|v| parse::parse_datetime(v, order, 0)).collect()
    };
    let (dmy, mdy) = (read(DateOrder::Dmy), read(DateOrder::Mdy));
    if dmy == mdy {
        return Ok(DateOrder::Auto); // year first, month names, 03/03: nothing to decide
    }
    let sorted = |ts: &[OffsetDateTime]| ts.is_sorted() || ts.is_sorted_by(|a, b| a >= b);
    match (sorted(&dmy), sorted(&mdy)) {
        (true, false) => Ok(DateOrder::Dmy),
        (false, true) => Ok(DateOrder::Mdy),
        _ => Err(()),
    }
}

struct Reader<'a> {
    grid: &'a Grid,
    mapping: &'a Mapping,
    profiles: &'a [Profile],
    /// field id → column index
    fields: HashMap<String, usize>,
    ts_unit: TsUnit,
    date_order: DateOrder,
    /// The dates read both ways and the mapping does not say which.
    order_ambiguous: bool,
}

impl<'a> Reader<'a> {
    fn new(grid: &'a Grid, mapping: &'a Mapping, profiles: &'a [Profile]) -> Self {
        let mut fields = HashMap::new();
        for (key, target) in &mapping.columns {
            let Ok(idx) = key.parse::<usize>() else { continue };
            if idx >= grid.width() || target == "ignore" || target.is_empty() {
                continue;
            }
            // A bar has no free-form fields: there is nowhere to put a custom column.
            if target.starts_with("field:") {
                continue;
            }
            fields.insert(target.clone(), idx);
        }
        let mut ts_unit = TsUnit::from_str(&mapping.ts_unit);
        let mut date_order = DateOrder::from_str(&mapping.date_order);
        let mut order_ambiguous = false;
        // Resolve "auto" once, over the column, rather than per cell.
        if let Some(idx) = fields.get("ts") {
            let column = grid.column(*idx);
            if ts_unit == TsUnit::Auto {
                ts_unit = detect_ts(&column, OffsetDateTime::now_utc());
            }
            if ts_unit == TsUnit::Text && date_order == DateOrder::Auto {
                match detect_order(&column) {
                    Ok(order) => date_order = order,
                    Err(()) => order_ambiguous = true,
                }
            }
        }
        Self { grid, mapping, profiles, fields, ts_unit, date_order, order_ambiguous }
    }

    fn raw(&self, row: &'a [String], field: &str) -> Option<&'a str> {
        let idx = *self.fields.get(field)?;
        let v = self.grid.cell(row, idx);
        (!v.is_empty()).then_some(v)
    }

    fn num(&self, row: &[String], field: &str) -> Option<f64> {
        let idx = *self.fields.get(field)?;
        let raw = self.raw(row, field)?;
        let decimal = match self.mapping.decimal.as_str() {
            "." => '.',
            "," => ',',
            _ => self.profiles[idx].decimal,
        };
        parse::parse_number(raw, decimal)
    }

    fn ts(&self, row: &[String]) -> Option<OffsetDateTime> {
        let raw = self.raw(row, "ts")?;
        if let Some(div) = self.ts_unit.divisor() {
            return OffsetDateTime::from_unix_timestamp(plain_number(raw)? / div).ok();
        }
        if self.ts_unit == TsUnit::DateHour {
            let offset = UtcOffset::from_whole_seconds(self.mapping.tz_offset * 60).unwrap_or(UtcOffset::UTC);
            return parse::compact_stamp(raw.trim(), offset).filter(|_| raw.trim().len() == 10);
        }
        // Whole seconds, like an epoch: a bar is a period, and no period is shorter.
        parse::parse_datetime(raw, self.date_order, self.mapping.tz_offset)?.replace_nanosecond(0).ok()
    }
}

// ── Rows → bars ──────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct RowError {
    /// 1-based line number in the source file (header row included).
    pub row: usize,
    pub message: String,
    pub raw: String,
}

/// A bar that was read, with where it came from and what is odd about it.
pub struct BuiltBar {
    pub bar: Bar,
    pub source_row: usize,
    /// The bar's own high/low do not contain its open/close.
    pub inconsistent: bool,
    /// An earlier row in the same file carried this timestamp too; this one wins.
    pub file_duplicate: bool,
}

pub struct BuildResult {
    pub bars: Vec<BuiltBar>,
    pub errors: Vec<RowError>,
    /// Price fields filled from `close` because the file has no column for them.
    pub synthesized: Vec<&'static str>,
    /// How the timestamp column was actually read.
    pub ts_unit: &'static str,
    /// The day/month order the dates were read in.
    pub date_order: &'static str,
    /// Nothing says which of the two numbers is the day, so no row was read.
    pub order_ambiguous: bool,
}

/// Read every row. Bars come back sorted by timestamp, one per timestamp, last row wins.
pub fn build(grid: &Grid, mapping: &Mapping, profiles: &[Profile]) -> BuildResult {
    let r = Reader::new(grid, mapping, profiles);
    let has = |f: &str| r.fields.contains_key(f);
    let synthesized: Vec<&'static str> = ["open", "high", "low"]
        .into_iter()
        .filter(|f| !has(f))
        .collect();

    let mut bars: Vec<BuiltBar> = Vec::new();
    let mut errors: Vec<RowError> = Vec::new();

    if !has("ts") {
        errors.push(RowError {
            row: grid.header_row + 1,
            message: "no column is mapped to the bar timestamp".into(),
            raw: String::new(),
        });
        return BuildResult { bars, errors, synthesized, ts_unit: r.ts_unit.label(), date_order: r.date_order.as_str(), order_ambiguous: r.order_ambiguous };
    }
    if !has("close") {
        errors.push(RowError {
            row: grid.header_row + 1,
            message: "no column is mapped to the close: a bar with no close is not a bar".into(),
            raw: String::new(),
        });
        return BuildResult { bars, errors, synthesized, ts_unit: r.ts_unit.label(), date_order: r.date_order.as_str(), order_ambiguous: r.order_ambiguous };
    }

    if r.order_ambiguous {
        errors.push(RowError {
            row: grid.row_lines.first().copied().unwrap_or(grid.header_row + 1),
            message: "the dates read both as day/month and as month/day. Choose the date order".into(),
            raw: String::new(),
        });
        return BuildResult { bars, errors, synthesized, ts_unit: r.ts_unit.label(), date_order: r.date_order.as_str(), order_ambiguous: true };
    }

    for (i, row) in grid.rows.iter().enumerate() {
        let line = grid.row_lines.get(i).copied().unwrap_or(i + 1);
        let fail = |msg: String| RowError { row: line, message: msg, raw: row.join(" | ") };

        let Some(ts) = r.ts(row) else {
            errors.push(fail(match r.raw(row, "ts") {
                Some(v) => format!("cannot read {v:?} as a timestamp"),
                None => "the timestamp cell is empty".into(),
            }));
            continue;
        };
        if ts.year() < TS_MIN_YEAR || ts.year() > TS_MAX_YEAR {
            errors.push(fail(format!(
                "{} is not a plausible bar timestamp. Check the timestamp column and its unit",
                ts.format(&Rfc3339).unwrap_or_else(|_| ts.year().to_string())
            )));
            continue;
        }

        let Some(close) = r.num(row, "close") else {
            errors.push(fail(match r.raw(row, "close") {
                Some(v) => format!("cannot read {v:?} as a price"),
                None => "the close cell is empty".into(),
            }));
            continue;
        };
        // A missing open/high/low column makes a flat bar on the close; a mapped column
        // that holds nothing on this row is a hole in the file, and holes are errors.
        let price = |field: &'static str| -> Result<f64, RowError> {
            if !has(field) {
                return Ok(close);
            }
            r.num(row, field).ok_or_else(|| match r.raw(row, field) {
                Some(v) => fail(format!("cannot read {v:?} as the {field}")),
                None => fail(format!("the {field} cell is empty")),
            })
        };
        let (open, high, low) = match (price("open"), price("high"), price("low")) {
            (Ok(o), Ok(h), Ok(l)) => (o, h, l),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => {
                errors.push(e);
                continue;
            }
        };
        if [open, high, low, close].iter().any(|p| !p.is_finite() || *p <= 0.0) {
            errors.push(fail("a bar price is zero, negative or not a number".into()));
            continue;
        }
        let volume = r.num(row, "volume").unwrap_or(0.0);
        if volume < 0.0 || !volume.is_finite() {
            errors.push(fail(format!("volume {volume} is not a volume")));
            continue;
        }

        bars.push(BuiltBar {
            bar: Bar {
                ts,
                open,
                high,
                low,
                close,
                volume,
                adj_open: r.num(row, "adj_open"),
                adj_high: r.num(row, "adj_high"),
                adj_low: r.num(row, "adj_low"),
                adj_close: r.num(row, "adj_close"),
            },
            source_row: line,
            inconsistent: high < open.max(close) || low > open.min(close) || high < low,
            file_duplicate: false,
        });
    }

    // One bar per period. The file's own order decides which wins (the last one), and the
    // row that lost is *counted*, not dropped silently: a file that lists the same period
    // twice is either a bad export or two tapes concatenated, and the user has to know.
    bars.sort_by_key(|b| b.bar.ts);
    let mut deduped: Vec<BuiltBar> = Vec::with_capacity(bars.len());
    for b in bars {
        match deduped.last_mut() {
            Some(prev) if prev.bar.ts == b.bar.ts => {
                *prev = BuiltBar { file_duplicate: true, ..b };
            }
            _ => deduped.push(b),
        }
    }

    BuildResult { bars: deduped, errors, synthesized, ts_unit: r.ts_unit.label(), date_order: r.date_order.as_str(), order_ambiguous: r.order_ambiguous }
}

// ── Analysis payload ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct PreviewBar {
    pub source_row: usize,
    pub ts: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub adj_close: Option<f64>,
    pub inconsistent: bool,
    /// This period is already stored in the dataset the commit would write to.
    pub existing: bool,
}

#[derive(Debug, Serialize, Default)]
pub struct Stats {
    /// Data rows in the file.
    pub rows: usize,
    /// Columns in the file.
    pub columns: usize,
    /// Bars the commit would write.
    pub bars: usize,
    /// Bars left out because their period has not ended yet (a file exported mid-session).
    pub forming: usize,
    pub errors: usize,
    /// Rows dropped because another row carried the same period.
    pub file_duplicates: usize,
    /// Bars that would overwrite a period the dataset already holds.
    pub existing: usize,
    /// Bars whose high/low do not contain their open/close.
    pub inconsistent: usize,
    pub first_ts: Option<String>,
    pub last_ts: Option<String>,
    /// The spacing the timestamps actually have, as a timeframe (the most common gap).
    pub detected_timeframe: Option<String>,
    /// Periods missing between the first and the last bar, at that spacing.
    pub missing_periods: Option<i64>,
}

/// The dataset a commit would land in, when one already exists.
#[derive(Debug, Serialize)]
pub struct ExistingDataset {
    pub id: Uuid,
    pub bar_count: i64,
    pub range_from: Option<String>,
    pub range_to: Option<String>,
    pub label: Option<String>,
    pub tags: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct Analysis {
    pub filename: String,
    pub delimiter: String,
    pub header_row: usize,
    pub preamble: Vec<String>,
    pub sections: Vec<String>,
    pub section: Option<String>,
    pub headers: Vec<String>,
    pub mapping: Mapping,
    pub columns: Vec<detect::ColumnInfo>,
    pub destination: Destination,
    pub preview: Vec<PreviewBar>,
    pub errors: Vec<RowError>,
    pub stats: Stats,
    /// Price fields filled from the close because the file carries no column for them.
    pub synthesized: Vec<&'static str>,
    /// How the timestamp column was read: text | s | ms | us | ns | ymdh.
    pub ts_unit: String,
    pub existing_dataset: Option<ExistingDataset>,
    /// True when the mapping came from the detector rather than from the client.
    pub detected: bool,
}

#[derive(Debug, Serialize)]
pub struct CommitReport {
    pub dataset_id: Uuid,
    pub provider: &'static str,
    pub asset_type: String,
    pub ticker: String,
    pub timeframe: String,
    pub source: String,
    /// Bars written (inserted plus overwritten).
    pub written: usize,
    pub inserted: u64,
    pub updated: u64,
    pub file_duplicates: usize,
    /// Bars left out because their period has not ended yet.
    pub forming: usize,
    pub errors: usize,
    pub range_from: Option<String>,
    pub range_to: Option<String>,
    pub bar_count: i64,
}

// ── Pipeline ─────────────────────────────────────────────────────────────────

/// The spacing the file's own timestamps have, and how many periods are missing between
/// its ends at that spacing.
///
/// The *most common* gap, not the smallest and not the average: a daily series has a
/// three-day gap every weekend and a one-day gap the rest of the time, and only the mode
/// answers "what timeframe is this file" correctly for both.
/// Whether `bar`'s period is still running at `now`. A file exported during a session ends
/// with that period, and stored it would be a fragment no later file could tell from a whole
/// bar. Unknown until the timeframe is: then nothing counts as forming.
fn forming(bar: &Bar, timeframe: &str, now: OffsetDateTime) -> bool {
    Timeframe::parse(timeframe).is_ok_and(|tf| tf.closes_at(bar.ts) > now)
}

fn spacing(bars: &[BuiltBar]) -> (Option<String>, Option<i64>) {
    if bars.len() < 2 {
        return (None, None);
    }
    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
    for w in bars.windows(2) {
        let d = (w[1].bar.ts - w[0].bar.ts).whole_seconds();
        if d > 0 {
            *counts.entry(d).or_default() += 1;
        }
    }
    let Some((&step, _)) = counts.iter().max_by_key(|(_, n)| **n) else {
        return (None, None);
    };
    let span = (bars[bars.len() - 1].bar.ts - bars[0].bar.ts).whole_seconds();
    let expected = span / step + 1;
    let missing = (expected - bars.len() as i64).max(0);
    (Some(label_secs(step)), Some(missing))
}

/// Seconds as the timeframe string the app writes, when they are one.
fn label_secs(secs: i64) -> String {
    const WEEK: i64 = 604_800;
    const DAY: i64 = 86_400;
    match secs {
        s if s % WEEK == 0 => format!("{}w", s / WEEK),
        s if s % DAY == 0 => format!("{}d", s / DAY),
        s if s % 3_600 == 0 => format!("{}h", s / 3_600),
        s if s % 60 == 0 => format!("{}m", s / 60),
        s => format!("{s}s"),
    }
}

/// Fill the empty half of the destination from the file's own metadata, when it carries
/// any. Exporting a dataset to Parquet and importing it back should not mean retyping the
/// instrument, and a `source` survives the round trip so provenance is not lost either.
fn adopt_file_metadata(dest: &mut Destination, filename: &str, bytes: &[u8]) {
    if !crate::import::parquet::looks_parquet(filename, bytes) {
        return;
    }
    let meta = crate::import::parquet::file_metadata(bytes);
    if meta.is_empty() {
        return;
    }
    let fill = |field: &mut String, key: &str| {
        if field.trim().is_empty() {
            if let Some(v) = meta.get(key) {
                *field = v.clone();
            }
        }
    };
    fill(&mut dest.ticker, "ticker");
    fill(&mut dest.asset_type, "asset_type");
    fill(&mut dest.timeframe, "timeframe");
    fill(&mut dest.source, "source");
    fill(&mut dest.label, "label");
}

/// Detect a mapping for a freshly read grid: the shared detector, plus the one thing it
/// cannot know here.
fn propose(
    grid: &Grid,
    profiles: &[Profile],
    aliases: &HashMap<String, String>,
    base: Mapping,
) -> (Mapping, HashMap<usize, &'static str>) {
    let s = detect::suggest(grid, profiles, aliases, &dict::HISTDATA);
    let mut columns: BTreeMap<String, String> = (0..grid.width())
        .map(|i| {
            (
                i.to_string(),
                s.columns.get(&i).cloned().unwrap_or_else(|| "ignore".into()),
            )
        })
        .collect();
    // An epoch column profiles as numbers, so neither its header nor its values will have
    // offered it as a date. It is still the timestamp, and a file that writes one writes
    // nothing else shaped like one.
    if !columns.values().any(|v| v == "ts") {
        if let Some(i) = (0..grid.width()).find(|i| {
            columns.get(&i.to_string()).is_some_and(|v| v == "ignore")
                && detect_ts(&grid.column(*i), OffsetDateTime::now_utc()) != TsUnit::Text
        }) {
            columns.insert(i.to_string(), "ts".into());
        }
    }
    let m = Mapping {
        header_row: Some(grid.header_row),
        delimiter: Some(grid.delimiter.to_string()),
        decimal: s.decimal.to_string(),
        date_order: s.date_order.as_str().to_string(),
        section: grid.section.clone(),
        columns,
        ..base
    };
    (m, s.confidence)
}

/// Read the file, decide (or accept) a mapping, and build every bar it would write.
/// Writes nothing. `preview_limit` caps how many bars come back; the statistics always
/// cover the whole file.
pub async fn analyze(
    pool: &PgPool,
    filename: &str,
    bytes: &[u8],
    supplied: Option<Mapping>,
    mut destination: Destination,
    section: Option<String>,
    preview_limit: usize,
) -> anyhow::Result<Analysis> {
    let detected = supplied.is_none();
    let mut base = supplied.unwrap_or_default();
    // Pointing a fresh detection at another table of an export: its columns are different
    // ones entirely, so this is a re-detection, not an edit of the mapping.
    if detected {
        base.section = section;
    }
    let grid = parse::read_grid(
        filename,
        bytes,
        base.header_row,
        base.delimiter_char(),
        base.section.as_deref(),
    )?;
    let profiles: Vec<Profile> = (0..grid.width())
        .map(|i| detect::profile_column(&grid, i))
        .collect();

    // A file this app exported says what it is. Only blanks are filled, so anything the
    // user has already typed wins, and a file from anywhere else changes nothing.
    adopt_file_metadata(&mut destination, filename, bytes);

    let (mapping, confidence) = if detected {
        let aliases = otw_store::imports::load_aliases(pool, ALIAS_SCOPE)
            .await
            .unwrap_or_default();
        propose(&grid, &profiles, &aliases, base)
    } else {
        let mut m = base;
        m.header_row = Some(grid.header_row);
        m.delimiter = Some(grid.delimiter.to_string());
        m.section = m.section.or_else(|| grid.section.clone());
        (m, Default::default())
    };

    let built = build(&grid, &mapping, &profiles);
    let (detected_timeframe, missing_periods) = spacing(&built.bars);
    // The file knows its own spacing; the user should not have to type it. Only offered,
    // never forced: a user re-filing 1m bars as an hourly series is entitled to.
    if destination.timeframe.trim().is_empty() {
        if let Some(tf) = detected_timeframe.as_deref() {
            if Timeframe::parse(tf).is_ok() {
                destination.timeframe = tf.to_string();
            }
        }
    }

    // What a commit would land on, and which of its periods it would overwrite.
    let existing_row = if destination.validate().is_ok() {
        store::find_import_dataset(
            pool,
            &destination.asset_type(),
            &destination.ticker(),
            &destination.timeframe(),
            &destination.source(),
        )
        .await?
    } else {
        None
    };
    let existing_ts: std::collections::HashSet<OffsetDateTime> = match &existing_row {
        Some(d) if !built.bars.is_empty() => {
            let all: Vec<OffsetDateTime> = built.bars.iter().map(|b| b.bar.ts).collect();
            store::existing_ts(pool, d.id, &all).await.unwrap_or_default()
        }
        _ => Default::default(),
    };

    let now = OffsetDateTime::now_utc();
    let forming_count = built.bars.iter().filter(|b| forming(&b.bar, &destination.timeframe(), now)).count();
    let stats = Stats {
        rows: grid.rows.len(),
        columns: grid.width(),
        bars: built.bars.len() - forming_count,
        forming: forming_count,
        errors: built.errors.len(),
        file_duplicates: built.bars.iter().filter(|b| b.file_duplicate).count(),
        existing: built.bars.iter().filter(|b| existing_ts.contains(&b.bar.ts)).count(),
        inconsistent: built.bars.iter().filter(|b| b.inconsistent).count(),
        first_ts: built.bars.first().map(|b| iso(b.bar.ts)),
        last_ts: built.bars.last().map(|b| iso(b.bar.ts)),
        detected_timeframe,
        missing_periods,
    };

    let preview = built
        .bars
        .iter()
        .take(preview_limit)
        .map(|b| PreviewBar {
            source_row: b.source_row,
            ts: iso(b.bar.ts),
            open: b.bar.open,
            high: b.bar.high,
            low: b.bar.low,
            close: b.bar.close,
            volume: b.bar.volume,
            adj_close: b.bar.adj_close,
            inconsistent: b.inconsistent,
            existing: existing_ts.contains(&b.bar.ts),
        })
        .collect();

    let mut columns = detect::describe(&grid, &profiles, &mapping.columns, &confidence);
    // The shared profile only looks for a day past 12; the row order may have settled it since.
    for c in columns.iter_mut().filter(|c| c.target == "ts") {
        c.ambiguous_dates = built.order_ambiguous;
    }

    Ok(Analysis {
        filename: filename.to_string(),
        delimiter: grid.delimiter.to_string(),
        header_row: grid.header_row,
        preamble: grid.preamble.clone(),
        sections: grid.sections.clone(),
        section: grid.section.clone(),
        headers: grid.headers.clone(),
        mapping,
        columns,
        destination,
        preview,
        errors: built.errors,
        stats,
        synthesized: built.synthesized,
        ts_unit: built.ts_unit.to_string(),
        existing_dataset: existing_row.map(|d| ExistingDataset {
            id: d.id,
            bar_count: d.bar_count,
            range_from: d.range_from.map(iso),
            range_to: d.range_to.map(iso),
            label: d.label,
            tags: d.tags,
        }),
        detected,
    })
}

/// What a commit reads out of the file before it writes anything.
struct Read {
    grid: Grid,
    built: BuildResult,
    /// The bars to write: every built bar whose period has ended.
    bars: Vec<Bar>,
}

/// Read the file the way a commit does, refusing what a commit would refuse.
fn read_for_write(filename: &str, bytes: &[u8], mapping: &Mapping, destination: &Destination) -> anyhow::Result<Read> {
    destination.validate()?;
    let grid = parse::read_grid(
        filename,
        bytes,
        mapping.header_row,
        mapping.delimiter_char(),
        mapping.section.as_deref(),
    )?;
    let profiles: Vec<Profile> = (0..grid.width())
        .map(|i| detect::profile_column(&grid, i))
        .collect();
    let built = build(&grid, mapping, &profiles);
    if built.order_ambiguous {
        anyhow::bail!("{}", built.errors[0].message);
    }
    anyhow::ensure!(
        !built.bars.is_empty(),
        "no bar could be read from this file. Check the column mapping"
    );
    anyhow::ensure!(
        built.bars.len() <= MAX_BARS,
        "{} bars is past the {MAX_BARS} an import may write in one go. Split the file",
        built.bars.len()
    );
    let timeframe = destination.timeframe();
    let now = OffsetDateTime::now_utc();
    let bars: Vec<Bar> = built.bars.iter().map(|b| b.bar.clone()).filter(|b| !forming(b, &timeframe, now)).collect();
    anyhow::ensure!(
        !bars.is_empty(),
        "every bar in this file is a {timeframe} period that has not ended yet. Import it once the period is over"
    );
    Ok(Read { grid, built, bars })
}

/// The bars a commit would write, without writing them: what the chart shows for a file it
/// opens without keeping.
pub fn series(filename: &str, bytes: &[u8], mapping: &Mapping, destination: &Destination) -> anyhow::Result<Vec<Bar>> {
    Ok(read_for_write(filename, bytes, mapping, destination)?.bars)
}

/// The mapping with what was detected written in place of "auto": a shorter or differently
/// sorted file must not be read another way than the one the user validated.
fn resolved(mapping: &Mapping, built: &BuildResult) -> Mapping {
    Mapping {
        ts_unit: built.ts_unit.to_string(),
        date_order: built.date_order.to_string(),
        ..mapping.clone()
    }
}

/// Write the bars the user validated. Idempotent: the same file imported twice leaves the
/// same dataset, bar for bar.
pub async fn commit(
    pool: &PgPool,
    filename: &str,
    bytes: &[u8],
    mapping: Mapping,
    destination: Destination,
) -> anyhow::Result<CommitReport> {
    let Read { grid, built, bars } = read_for_write(filename, bytes, &mapping, &destination)?;
    let (asset_type, ticker, timeframe, source) = (
        destination.asset_type(),
        destination.ticker(),
        destination.timeframe(),
        destination.source(),
    );
    let forming_count = built.bars.len() - bars.len();
    let tags = serde_json::to_value(destination.tags())?;
    let dataset_id = store::upsert_import_dataset(
        pool,
        &asset_type,
        &ticker,
        &timeframe,
        &source,
        destination.label.trim(),
        &tags,
    )
    .await?;

    // `write_bars` counts every upserted row, so new bars are what the dataset grew by and
    // the rest of the file revised bars it already held.
    let before = store::get_dataset(pool, dataset_id).await?.map(|d| d.bar_count).unwrap_or(0);
    store::write_bars(pool, dataset_id, &bars).await?;
    // Kept so a scheduled re-import (`histdata_refresh`) reads the next file the same way.
    let saved_mapping = resolved(&mapping, &built);
    store::set_import_mapping(pool, dataset_id, &serde_json::json!({ "filename": filename, "mapping": saved_mapping })).await?;
    // Learn the header→field pairs the user settled on, so the next file of this shape
    // maps itself. Only the columns that are actually mapped teach anything.
    for (key, target) in &mapping.columns {
        if target == "ignore" || target.is_empty() {
            continue;
        }
        let Ok(idx) = key.parse::<usize>() else { continue };
        let Some(header) = grid.headers.get(idx) else { continue };
        let norm = parse::normalize(header);
        if !norm.is_empty() {
            otw_store::imports::record_alias(pool, ALIAS_SCOPE, &norm, target)
                .await
                .ok();
        }
    }

    let saved = store::get_dataset(pool, dataset_id).await?;
    let after = saved.as_ref().map(|d| d.bar_count).unwrap_or(before);
    let inserted = after.saturating_sub(before).max(0) as u64;
    Ok(CommitReport {
        dataset_id,
        provider: crate::histdata::IMPORT_PROVIDER,
        asset_type,
        ticker,
        timeframe,
        source,
        written: bars.len(),
        inserted,
        updated: (bars.len() as u64).saturating_sub(inserted),
        file_duplicates: built.bars.iter().filter(|b| b.file_duplicate).count(),
        forming: forming_count,
        errors: built.errors.len(),
        range_from: saved.as_ref().and_then(|d| d.range_from).map(iso),
        range_to: saved.as_ref().and_then(|d| d.range_to).map(iso),
        bar_count: saved.map(|d| d.bar_count).unwrap_or(bars.len() as i64),
    })
}

impl Mapping {
    /// Whether this file is a value series rather than bars.
    pub fn is_value(&self) -> bool {
        self.shape.trim().eq_ignore_ascii_case("value")
    }
}

/// The observations a value-shaped file holds, read with the mapping: `period_start` and
/// `value` required, `released_at` optional. A row that does not read fails the file with its
/// row number; nothing is guessed or dropped.
pub fn read_values(filename: &str, bytes: &[u8], mapping: &Mapping) -> anyhow::Result<crate::histdata::kinds::value::ValueRows> {
    use crate::histdata::kinds::{http::TsUnit, value};
    let grid = parse::read_grid(filename, bytes, mapping.header_row, mapping.delimiter_char(), mapping.section.as_deref())?;
    let col = |field: &str| {
        mapping
            .columns
            .iter()
            .find(|(_, target)| target.as_str() == field)
            .and_then(|(k, _)| k.parse::<usize>().ok())
    };
    let (Some(pi), Some(vi)) = (col("period_start"), col("value")) else {
        anyhow::bail!("map a column to period_start and one to value: a value file needs both");
    };
    let ri = col("released_at");
    let unit = match mapping.ts_unit.as_str() {
        "ms" => TsUnit::Millis,
        "s" => TsUnit::Secs,
        _ => TsUnit::Iso,
    };
    let decimal = if mapping.decimal == "," { ',' } else { '.' };
    let mut by_period: BTreeMap<time::Date, value::Obs> = BTreeMap::new();
    let mut missing = std::collections::BTreeSet::new();
    for (n, row) in grid.rows.iter().enumerate() {
        let line = grid.row_lines.get(n).copied().unwrap_or(n + 1);
        let cell = |i: usize| row.get(i).map(|s| s.trim()).unwrap_or("");
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let period_start = value::read_date(cell(pi), unit)
            .map_err(|e| anyhow::anyhow!("line {line}: period_start {:?}: {e}", cell(pi)))?;
        if value::is_missing(cell(vi)) {
            missing.insert(period_start);
            continue;
        }
        let v = parse::parse_number(cell(vi), decimal)
            .filter(|v| v.is_finite())
            .ok_or_else(|| anyhow::anyhow!("line {line}: value {:?} is not a number", cell(vi)))?;
        let released_at = match ri.map(cell).filter(|s| !s.is_empty()) {
            None => None,
            Some(s) => Some(value::read_instant(s, unit).map_err(|e| anyhow::anyhow!("line {line}: released_at {s:?}: {e}"))?),
        };
        by_period.insert(period_start, value::Obs { period_start, released_at, value: v });
    }
    anyhow::ensure!(!by_period.is_empty(), "no observation could be read from this file. Check the column mapping");
    missing.retain(|d| !by_period.contains_key(d));
    Ok(value::ValueRows { obs: by_period.into_values().collect(), missing })
}

/// What a value-shaped commit stored.
#[derive(Debug, Serialize)]
pub struct ValueReport {
    pub series_id: Uuid,
    pub code: String,
    pub written: usize,
    pub changed: usize,
    /// Periods the file left without a value, skipped.
    pub missing: usize,
    pub first: String,
    pub last: String,
}

/// Store a value-shaped file as a Fundamentals series (provider `import`, code = the ticker
/// given), upserted by period: re-importing a revised file keeps the latest vintage.
pub async fn commit_values(
    pool: &PgPool,
    hub: &crate::live::hub::LiveHub,
    filename: &str,
    bytes: &[u8],
    mapping: &Mapping,
    destination: &Destination,
) -> anyhow::Result<ValueReport> {
    let code = destination.ticker();
    anyhow::ensure!(!code.is_empty(), "a series code is required: the file does not say which series these values are");
    let frequency = crate::histdata::kinds::value::frequency_code(&destination.frequency)?;
    let read = read_values(filename, bytes, mapping)?;
    let (obs, missing) = (read.obs, read.missing.len());
    let title = if destination.label.trim().is_empty() { code.clone() } else { destination.label.trim().to_string() };
    let meta = otw_store::fundamentals::SeriesMeta {
        provider: crate::histdata::IMPORT_PROVIDER.to_string(),
        code: code.clone(),
        title,
        category: "other".into(),
        country: String::new(),
        unit: destination.unit.trim().to_string(),
        frequency: frequency.to_string(),
        seasonal_adj: false,
        notes: if destination.source().is_empty() { "Imported file".into() } else { format!("Imported from {}", destination.source()) },
    };
    let series_id = otw_store::fundamentals::ensure_series(pool, &meta).await?;
    let changed = crate::fundamentals::custom::store_observations(pool, hub, series_id, &obs).await?;
    Ok(ValueReport {
        series_id,
        code,
        written: obs.len(),
        changed,
        missing,
        first: obs[0].period_start.to_string(),
        last: obs[obs.len() - 1].period_start.to_string(),
    })
}

fn iso(t: OffsetDateTime) -> String {
    t.format(&Rfc3339).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Detect + build the way `analyze` does, without a database.
    fn run(name: &str, file: &str) -> (Mapping, BuildResult) {
        run_bytes(name, file.as_bytes())
    }

    /// The same, for a format that is not text.
    fn run_bytes(name: &str, file: &[u8]) -> (Mapping, BuildResult) {
        let grid = parse::read_grid(name, file, None, None, None).expect("grid");
        let profiles: Vec<Profile> = (0..grid.width())
            .map(|i| detect::profile_column(&grid, i))
            .collect();
        let (mapping, _) = propose(&grid, &profiles, &Default::default(), Mapping::default());
        let built = build(&grid, &mapping, &profiles);
        (mapping, built)
    }

    fn target_of(m: &Mapping, idx: usize) -> &str {
        m.columns.get(&idx.to_string()).map(|s| s.as_str()).unwrap_or("ignore")
    }

    /// The shape every equity vendor hands out. The adjusted close must not be read as
    /// the close: they differ by every split the instrument ever had.
    #[test]
    fn reads_a_yahoo_export() {
        let (m, b) = run(
            "AAPL.csv",
            "Date,Open,High,Low,Close,Adj Close,Volume\n\
             2024-01-02,187.15,188.44,183.89,185.64,184.90,82488700\n\
             2024-01-03,184.22,185.88,183.43,184.25,183.51,58414500\n",
        );
        assert_eq!(target_of(&m, 0), "ts");
        assert_eq!(target_of(&m, 4), "close");
        assert_eq!(target_of(&m, 5), "adj_close");
        assert_eq!(target_of(&m, 6), "volume");
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        assert_eq!(b.bars.len(), 2);
        assert_eq!(b.bars[0].bar.close, 185.64);
        assert_eq!(b.bars[0].bar.adj_close, Some(184.90));
        assert!(b.synthesized.is_empty());
    }

    /// An exchange dump stamps its bars in epoch milliseconds. Nothing about that column
    /// looks like a date, which is exactly why the detector gets a second pass.
    #[test]
    fn reads_epoch_millis() {
        let (m, b) = run(
            "BTCUSDT-1h.csv",
            "open_time,open,high,low,close,volume\n\
             1704067200000,42283.58,42554.57,42120.00,42475.23,1183.4\n\
             1704070800000,42475.23,42690.00,42400.11,42602.87,970.2\n",
        );
        assert_eq!(target_of(&m, 0), "ts");
        assert_eq!(b.ts_unit, "ms");
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        assert_eq!(b.bars[0].bar.ts.unix_timestamp(), 1_704_067_200);
        assert_eq!(b.bars[1].bar.ts.unix_timestamp(), 1_704_070_800);
    }

    /// Seconds and milliseconds are four orders of magnitude apart; neither window can
    /// swallow the other.
    #[test]
    fn epoch_windows_do_not_overlap() {
        assert_eq!(epoch_unit(1_704_067_200), Some(TsUnit::Secs));
        assert_eq!(epoch_unit(1_704_067_200_000), Some(TsUnit::Millis));
        assert_eq!(epoch_unit(1_704_067_200_000_000), Some(TsUnit::Micros));
        // A price is not an epoch.
        assert_eq!(epoch_unit(185), None);
        assert_eq!(epoch_unit(42_475), None);
    }

    /// Sixteen 15m bars from 2026-06-28 09:30, each stamp written by `write`.
    fn quarter_hours(write: impl Fn(OffsetDateTime) -> String) -> String {
        let mut file = String::from("time;open;high;low;close;volume\n");
        for i in 0..16 {
            let t = time::macros::datetime!(2026-06-28 09:30 UTC) + time::Duration::minutes(15 * i);
            file += &format!("{};10;12;9;11;100\n", write(t));
        }
        file
    }

    /// Every way a file writes its stamps lands on the same bars. None of them may come back
    /// as another date: the digits of "2026-06-28 09:30" are also milliseconds of 1976.
    #[test]
    fn every_written_form_lands_on_the_same_bars() {
        const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        type Write = fn(i32, u8, u8) -> String;
        let dates: [(&str, Write); 9] = [
            ("iso", |y, m, d| format!("{y}-{m:02}-{d:02}")),
            ("iso slashes", |y, m, d| format!("{y}/{m:02}/{d:02}")),
            ("compact", |y, m, d| format!("{y}{m:02}{d:02}")),
            ("mdy", |y, m, d| format!("{m:02}/{d:02}/{y}")),
            ("mdy short", |y, m, d| format!("{m}/{d}/{:02}", y % 100)),
            ("dmy", |y, m, d| format!("{d:02}/{m:02}/{y}")),
            ("dmy dots", |y, m, d| format!("{d:02}.{m:02}.{y}")),
            ("month name", |y, m, d| format!("{} {d}, {y}", MONTHS[m as usize - 1])),
            ("day month name", |y, m, d| format!("{d}-{}-{y}", MONTHS[m as usize - 1])),
        ];
        type Clock = fn(u8, u8) -> String;
        let clocks: [(&str, Clock); 8] = [
            ("h:m", |h, m| format!("{h:02}:{m:02}")),
            ("h:m short", |h, m| format!("{h}:{m:02}")),
            ("h:m:s", |h, m| format!("{h:02}:{m:02}:00")),
            ("millis", |h, m| format!("{h:02}:{m:02}:00.000")),
            ("fraction", |h, m| format!("{h:02}:{m:02}:00.250")),
            ("hhmm", |h, m| format!("{h:02}{m:02}")),
            ("hhmmss", |h, m| format!("{h:02}{m:02}00")),
            ("am pm", |h, m| {
                let half = if h < 12 { "AM" } else { "PM" };
                format!("{}:{m:02}:00 {half}", if h % 12 == 0 { 12 } else { h % 12 })
            }),
        ];
        let first = time::macros::datetime!(2026-06-28 09:30 UTC);
        let check = |name: &str, file: &str, first: OffsetDateTime| {
            let (m, b) = run("x.csv", file);
            assert_eq!(target_of(&m, 0), "ts", "{name}");
            assert!(b.errors.is_empty(), "{name}: {:?}", b.errors[0]);
            assert_eq!(b.bars.len(), 16, "{name}");
            for (i, bar) in b.bars.iter().enumerate() {
                assert_eq!(bar.bar.ts, first + time::Duration::minutes(15 * i as i64), "{name}, bar {i}");
            }
        };
        for (dn, date) in dates {
            for (cn, clock) in clocks {
                // No colon leaves a month name's own spaces undecided: not a form in use.
                if cn.starts_with("hhmm") && dn.contains("month name") {
                    continue;
                }
                for sep in [" ", "T", ", "] {
                    if (sep == "T" && !dn.starts_with("iso")) || (sep == ", " && cn.starts_with("hhmm")) {
                        continue;
                    }
                    for (zone, hours) in [("", 0), ("Z", 0), (" UTC", 0), ("+00", 0), ("+00:00", 0), ("-05:00", 5), ("+0200", -2)] {
                        let file = quarter_hours(|t| {
                            format!("{}{sep}{}{zone}", date(t.year(), t.month() as u8, t.day()), clock(t.hour(), t.minute()))
                        });
                        check(&format!("{dn}{sep}{cn}{zone}"), &file, first + time::Duration::hours(hours));
                    }
                }
            }
        }
        let digits = |t: OffsetDateTime| {
            format!("{}{:02}{:02}{:02}{:02}", t.year(), t.month() as u8, t.day(), t.hour(), t.minute())
        };
        check("yyyymmddhhmm", &quarter_hours(digits), first);
        check("yyyymmddhhmmss", &quarter_hours(|t| digits(t) + "00"), first);
        for (name, factor) in [("s", 1i64), ("ms", 1_000), ("us", 1_000_000), ("ns", 1_000_000_000)] {
            let file = quarter_hours(|t| (t.unix_timestamp() * factor).to_string());
            check(name, &file, first);
            assert_eq!(run("x.csv", &file).1.ts_unit, name);
        }
    }

    fn closes(stamps: &[&str]) -> String {
        let rows: String = stamps.iter().map(|s| format!("{s};11\n")).collect();
        format!("time;close\n{rows}")
    }

    fn days(b: &BuildResult) -> Vec<String> {
        b.bars.iter().map(|b| b.bar.ts.date().to_string()).collect()
    }

    #[test]
    fn ten_digits_are_an_hour_only_where_the_epoch_is_ahead() {
        let (_, b) = run("x.csv", &closes(&["2026062809", "2026062810", "2026062811"]));
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        assert_eq!(b.ts_unit, "ymdh");
        assert_eq!(iso(b.bars[0].bar.ts), "2026-06-28T09:00:00Z");
        let (_, b) = run("x.csv", &closes(&["1704067200", "1704070800"]));
        assert_eq!(b.ts_unit, "s");
    }

    /// Milliseconds before September 2001 have twelve digits too.
    #[test]
    fn old_milliseconds_stay_milliseconds() {
        let (_, b) = run("x.csv", &closes(&["946684800000", "946771200000", "1009843200000"]));
        assert_eq!(b.ts_unit, "ms");
        assert_eq!(days(&b), ["2000-01-01", "2000-01-02", "2002-01-01"]);
    }

    #[test]
    fn a_damaged_stamp_is_an_error_on_its_row_only() {
        let (_, b) = run("x.csv", &closes(&["202606280930", "202613280945", "202606281000"]));
        assert_eq!((b.bars.len(), b.errors.len()), (2, 1));
        assert_eq!(days(&b), ["2026-06-28", "2026-06-28"]);
        let (_, b) = run("x.csv", &closes(&["2026-06-28 09:30", "2026-06-28 09:45 EST", "2026-06-28 10:00"]));
        assert_eq!((b.bars.len(), b.errors.len()), (2, 1));
    }

    /// Forcing a unit on a column of dates is an error per row, never a date in 1976.
    #[test]
    fn a_forced_unit_does_not_read_dates() {
        let file = closes(&["2026-06-28 09:30", "2026-06-28 09:45"]);
        let (mut m, _) = run("x.csv", &file);
        let grid = parse::read_grid("x.csv", file.as_bytes(), None, None, None).unwrap();
        let profiles: Vec<Profile> = (0..grid.width()).map(|i| detect::profile_column(&grid, i)).collect();
        for unit in ["s", "ms", "us", "ns", "ymdh"] {
            m.ts_unit = unit.into();
            let b = build(&grid, &m, &profiles);
            assert_eq!((b.bars.len(), b.errors.len()), (0, 2), "{unit}");
        }
    }

    #[test]
    fn the_row_order_settles_day_and_month_or_the_user_does() {
        // As month/day these rows jump from April back to January.
        let (_, b) = run("x.csv", &closes(&["02/04/2026", "01/05/2026", "04/05/2026"]));
        assert_eq!(days(&b), ["2026-04-02", "2026-05-01", "2026-05-04"]);
        assert_eq!(b.date_order, "dmy");
        // The same file, newest first.
        let (_, b) = run("x.csv", &closes(&["04/05/2026", "01/05/2026", "02/04/2026"]));
        assert_eq!(b.date_order, "dmy");
        let (_, b) = run("x.csv", &closes(&["04/02/2026", "05/01/2026", "05/04/2026"]));
        assert_eq!(b.date_order, "mdy");

        // Three days or three months: both are in order, so neither is taken.
        let file = closes(&["01/02/2026", "01/03/2026", "01/04/2026"]);
        let (mut m, b) = run("x.csv", &file);
        assert!(b.order_ambiguous && b.bars.is_empty());
        let dest = Destination { ticker: "ACME".into(), asset_type: "equity".into(), timeframe: "1d".into(), ..Default::default() };
        let refused = series("x.csv", file.as_bytes(), &m, &dest).unwrap_err().to_string();
        assert!(refused.contains("date order"), "{refused}");
        m.date_order = "mdy".into();
        assert_eq!(series("x.csv", file.as_bytes(), &m, &dest).unwrap().len(), 3);
        // Year first and equal day and month leave nothing to ask.
        assert!(!run("x.csv", &closes(&["2026-01-02", "2026-01-03"])).1.order_ambiguous);
        assert!(!run("x.csv", &closes(&["03/03/2026"])).1.order_ambiguous);
    }

    /// What was detected is what a scheduled re-import reads with, even on a file too short
    /// to detect anything from.
    #[test]
    fn the_saved_mapping_carries_what_was_detected() {
        let (m, b) = run("x.csv", &closes(&["02/04/2026", "01/05/2026", "04/05/2026"]));
        let saved = resolved(&m, &b);
        assert_eq!((saved.ts_unit.as_str(), saved.date_order.as_str()), ("text", "dmy"));
        let dest = Destination { ticker: "ACME".into(), asset_type: "equity".into(), timeframe: "1d".into(), ..Default::default() };
        let next = series("x.csv", closes(&["05/06/2026"]).as_bytes(), &saved, &dest).unwrap();
        assert_eq!(next[0].ts.date().to_string(), "2026-06-05");
    }

    /// A file opened on the chart without keeping it shows exactly what a commit would write:
    /// the period still running is left out, and the instrument is still asked, not guessed.
    #[test]
    fn series_is_the_commit_without_the_write() {
        let today = OffsetDateTime::now_utc().date();
        let file = format!(
            "date,open,high,low,close\n2024-01-02,1,2,0.5,1.5\n2024-01-03,1.5,2.5,1,2\n{today},2,3,1.5,2.5\n"
        );
        let (mapping, _) = run("x.csv", &file);
        let dest = Destination {
            asset_type: "equity".into(),
            ticker: "X".into(),
            timeframe: "1d".into(),
            ..Default::default()
        };
        let bars = series("x.csv", file.as_bytes(), &mapping, &dest).expect("series");
        assert_eq!(bars.len(), 2, "today's bar has not closed yet");
        assert_eq!(bars[1].close, 2.0);

        let blank = Destination { ticker: String::new(), ..dest };
        assert!(series("x.csv", file.as_bytes(), &mapping, &blank).is_err());
    }

    /// A fund publishes one number a day. That is a close series, not an open series, and
    /// the bar it makes is flat rather than wrong.
    #[test]
    fn a_single_price_column_is_a_close() {
        let (m, b) = run("nav.csv", "Date;Value\n15/01/2024;12,4501\n16/01/2024;12,5130\n");
        assert_eq!(target_of(&m, 0), "ts");
        assert_eq!(target_of(&m, 1), "close");
        assert_eq!(b.synthesized, vec!["open", "high", "low"]);
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        let first = &b.bars[0].bar;
        assert_eq!(first.close, 12.4501);
        assert_eq!(first.open, first.close);
        assert_eq!(first.high, first.close);
        assert!(!b.bars[0].inconsistent);
    }

    /// Two rows for one period: the later one wins and the collision is reported, because
    /// a file that does this is either a bad export or two tapes stapled together.
    #[test]
    fn one_bar_per_period() {
        let (_, b) = run(
            "dup.csv",
            "time,open,high,low,close\n\
             2024-01-02,1,2,0.5,1.5\n\
             2024-01-02,1,3,0.5,2.5\n\
             2024-01-03,2.5,2.6,2.4,2.55\n",
        );
        assert_eq!(b.bars.len(), 2);
        assert_eq!(b.bars[0].bar.close, 2.5);
        assert!(b.bars[0].file_duplicate);
        assert!(!b.bars[1].file_duplicate);
    }

    /// A high under the close is a broken bar, not an unreadable row: it is stored and
    /// flagged, so the user decides whether their source is trustworthy.
    #[test]
    fn a_broken_bar_is_flagged_not_dropped() {
        let (_, b) = run(
            "odd.csv",
            "time,open,high,low,close\n2024-01-02,10,10.5,9.8,11.2\n2024-01-03,11,11.5,10.8,11.2\n",
        );
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        assert!(b.bars[0].inconsistent);
        assert!(!b.bars[1].inconsistent);
    }

    /// A price that cannot be read is an error naming its line, never a zero.
    #[test]
    fn an_unreadable_price_is_an_error() {
        let (_, b) = run(
            "holes.csv",
            "time,open,high,low,close\n\
             2024-01-02,10,10.5,9.8,10.2\n\
             2024-01-03,11,11.5,10.8,\n\
             2024-01-04,12,12.5,11.8,12.2\n",
        );
        assert_eq!(b.bars.len(), 2);
        assert_eq!(b.errors.len(), 1);
        assert_eq!(b.errors[0].row, 3);
    }

    /// The spacing of a daily series is one day even though every weekend is three.
    #[test]
    fn spacing_is_the_common_gap_not_the_largest() {
        let (_, b) = run(
            "daily.csv",
            "time,close\n\
             2024-01-02,1\n2024-01-03,2\n2024-01-04,3\n2024-01-05,4\n2024-01-08,5\n2024-01-09,6\n",
        );
        let (tf, missing) = spacing(&b.bars);
        assert_eq!(tf.as_deref(), Some("1d"));
        // The weekend: two calendar days with no session.
        assert_eq!(missing, Some(2));
    }

    /// A JSON array of objects is a grid too; every API that is not CSV hands one out.
    #[test]
    fn reads_json() {
        let (m, b) = run(
            "bars.json",
            r#"[{"t":"2024-01-02T00:00:00Z","o":1,"h":2,"l":0.5,"c":1.5,"v":10},
                {"t":"2024-01-03T00:00:00Z","o":1.5,"h":2.5,"l":1.4,"c":2.4,"v":12}]"#,
        );
        assert!(b.errors.is_empty(), "{:?} {:?}", b.errors, m.columns);
        assert_eq!(b.bars.len(), 2);
    }

    /// The destination is the half no file states, so it is the half that is checked.
    #[test]
    fn a_destination_is_validated_not_guessed() {
        let mut d = Destination::default();
        assert!(d.validate().is_err());
        d.ticker = "AAPL".into();
        d.asset_type = "Equity".into();
        assert!(d.validate().is_err(), "a timeframe is still missing");
        d.timeframe = "daily".into();
        assert!(d.validate().is_err(), "'daily' is not the vocabulary");
        d.timeframe = "1d".into();
        assert!(d.validate().is_ok());
        assert_eq!(d.asset_type(), "equity");
    }

    #[test]
    fn a_value_file_reads_periods_values_and_releases() {
        let file = "period;cpi;released\n2024-01;3,1;2024-02-13 13:30\n2024-02;3,2;\n";
        let mapping = Mapping {
            header_row: Some(0),
            delimiter: Some(";".into()),
            decimal: ",".into(),
            columns: [("0", "period_start"), ("1", "value"), ("2", "released_at")]
                .into_iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
            shape: "value".into(),
            ..Default::default()
        };
        assert!(mapping.is_value());
        let obs = read_values("cpi.csv", file.as_bytes(), &mapping).unwrap().obs;
        assert_eq!(obs.len(), 2);
        assert_eq!(obs[0].period_start, time::macros::date!(2024 - 01 - 01));
        assert_eq!(obs[0].value, 3.1);
        assert_eq!(obs[0].released_at, Some(time::macros::datetime!(2024-02-13 13:30 UTC)));
        assert_eq!(obs[1].released_at, None);
        let bad = "period;cpi\n2024-01;soon\n";
        let err = read_values("cpi.csv", bad.as_bytes(), &Mapping { columns: mapping.columns.clone(), ..mapping.clone() }).unwrap_err();
        assert!(err.to_string().contains("not a number"), "{err}");
        // No value is not a broken value: the period is left out and counted.
        let gaps = "period;cpi\n2024-01;n/a\n2024-02;3.2\n";
        let read = read_values("cpi.csv", gaps.as_bytes(), &mapping).unwrap();
        assert_eq!((read.obs.len(), read.missing.len()), (1, 1));
        // Nothing but gaps reads as a wrong mapping.
        assert!(read_values("cpi.csv", "period;cpi\n2024-01;n/a\n".as_bytes(), &mapping).is_err());
    }

    fn dataset(provider: &str, source: &str) -> otw_store::histdata::Dataset {
        otw_store::histdata::Dataset {
            id: Uuid::new_v4(),
            provider: provider.into(),
            asset_type: "equity".into(),
            ticker: "AAPL".into(),
            timeframe: "1d".into(),
            range_from: None,
            range_to: None,
            bar_count: 0,
            size_bytes: 0,
            gaps: serde_json::json!([]),
            status: "complete".into(),
            last_updated: OffsetDateTime::now_utc(),
            label: Some("Apple daily".into()),
            source: source.into(),
            tags: serde_json::json!([]),
            refresh_every_secs: None,
            refresh_window_bars: 200,
            last_refresh_at: None,
            last_refresh_error: None,
            import_source_url: None,
            import_source_path: None,
            import_mapping: None,
        }
    }

    fn bar(ts: i64, close: f64, adj: Option<f64>) -> Bar {
        Bar {
            ts: OffsetDateTime::from_unix_timestamp(ts).unwrap(),
            open: close - 1.0,
            high: close + 1.0,
            low: close - 2.0,
            close,
            volume: 1_000.0,
            adj_open: None,
            adj_high: None,
            adj_low: None,
            adj_close: adj,
        }
    }

    /// A file exported at 10:30 ends with the 10:00 hour: that bar is left out, the 09:00 one
    /// and a daily bar from yesterday are kept. No timeframe yet: nothing is judged.
    #[test]
    fn a_period_still_running_is_not_imported() {
        let now = OffsetDateTime::from_unix_timestamp(1_705_055_400).unwrap(); // 2024-01-12 10:30Z
        let ten = bar(1_705_053_600, 1.0, None);
        let nine = bar(1_705_050_000, 1.0, None);
        assert!(forming(&ten, "1h", now));
        assert!(!forming(&nine, "1h", now));
        assert!(!forming(&bar(1_704_931_200, 1.0, None), "1d", now)); // 2024-01-11
        assert!(forming(&bar(1_705_017_600, 1.0, None), "1d", now)); // 2024-01-12
        assert!(!forming(&ten, "", now));
    }

    /// Export to Parquet, import it back: the same bars, through the same reader every
    /// other import uses. The adjusted column is null on one row on purpose, since that is
    /// the shape an equity series with a partial history actually has.
    #[test]
    fn parquet_round_trip() {
        let ds = dataset("yahoo", "");
        let bars = vec![
            bar(1_704_153_600, 185.64, Some(184.90)),
            bar(1_704_240_000, 184.25, None),
        ];
        let file = crate::histdata_export::parquet_bytes(&ds, &bars).expect("write");
        let (m, b) = run_bytes("AAPL_1d.parquet", &file);
        assert_eq!(target_of(&m, 0), "ts");
        assert_eq!(target_of(&m, 4), "close");
        assert_eq!(target_of(&m, 5), "volume");
        assert_eq!(target_of(&m, 9), "adj_close");
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        assert_eq!(b.bars.len(), 2);
        assert_eq!(b.bars[0].bar.ts, bars[0].ts);
        assert_eq!(b.bars[0].bar.close, 185.64);
        assert_eq!(b.bars[0].bar.adj_close, Some(184.90));
        assert_eq!(b.bars[1].bar.adj_close, None);
        assert!(b.synthesized.is_empty());
    }

    /// The file says what it is, so the form does not have to be retyped. What the user
    /// already filled in is never overwritten.
    #[test]
    fn parquet_metadata_fills_only_the_blanks() {
        let file = crate::histdata_export::parquet_bytes(&dataset("binance", ""), &[bar(1_704_153_600, 1.0, None)])
            .expect("write");

        let mut fresh = Destination::default();
        adopt_file_metadata(&mut fresh, "x.parquet", &file);
        assert_eq!(fresh.ticker, "AAPL");
        assert_eq!(fresh.asset_type, "equity");
        assert_eq!(fresh.timeframe, "1d");
        // No import source on a downloaded dataset, so the provider is the provenance.
        assert_eq!(fresh.source, "binance");
        assert_eq!(fresh.label, "Apple daily");
        assert!(fresh.validate().is_ok());

        let mut typed = Destination { ticker: "MSFT".into(), source: "my csv".into(), ..Default::default() };
        adopt_file_metadata(&mut typed, "x.parquet", &file);
        assert_eq!(typed.ticker, "MSFT");
        assert_eq!(typed.source, "my csv");
        assert_eq!(typed.timeframe, "1d", "the blank half is still filled");
    }

    /// An imported series keeps the source it was imported under, not the reserved
    /// `import` provider id: re-exporting and re-importing must not lose where it is from.
    #[test]
    fn an_imported_series_exports_its_own_source() {
        let file = crate::histdata_export::parquet_bytes(
            &dataset(crate::histdata::IMPORT_PROVIDER, "degiro"),
            &[bar(1_704_153_600, 1.0, None)],
        )
        .expect("write");
        let mut dest = Destination::default();
        adopt_file_metadata(&mut dest, "x.parquet", &file);
        assert_eq!(dest.source, "degiro");
    }

    /// A CSV carries no metadata and must not be probed as if it did.
    #[test]
    fn a_csv_carries_no_metadata() {
        let mut dest = Destination::default();
        adopt_file_metadata(&mut dest, "bars.csv", b"time,close\n2024-01-02,1\n");
        assert_eq!(dest.ticker, "");
    }

    #[test]
    fn tags_are_trimmed_and_deduplicated() {
        let d = Destination {
            tags: vec![" crypto ".into(), "Crypto".into(), "".into(), "backfill".into()],
            ..Default::default()
        };
        assert_eq!(d.tags(), vec!["crypto".to_string(), "backfill".to_string()]);
    }
}
