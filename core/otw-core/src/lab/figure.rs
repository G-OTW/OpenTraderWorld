//! A report's figures: a fenced block of language `chart` holding a small JSON names what to
//! draw, never the numbers. The points are read from what the study stores each time the
//! report is shown or exported, so a chart cannot say anything its source does not.
//!
//! - `{"run": id, "chart": "equity"}`: a chart of the run's action (`lab::view`).
//! - `{"group": id, "y": "max_drawdown"}`: a key figure of a batch, one bar per asset.
//! - `{"table": id, "kind": "bar", "x": "Asset", "y": ["Sharpe"]}`: columns of a study table.
//! - `{"piece": id, "kind": "line", "x": "time", "y": ["rsi"]}`: columns of a CSV piece.
//! - `{"piece": id}`: an image piece.
//!
//! `title` names it; `format` (`number|pct|int|money`) is how a table's or a CSV's values read.
//! The page draws [`Figure::to_json`] (the shape its result charts use), the PDF
//! [`Figure::block`]. Reading the source is `lab_report_api::figures`.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use super::report::{Cite, CiteKind};
use super::view::{self, Fmt, Shape};
use crate::report::{self as engine, Block, PlotKind};

/// Lines past this many points are thinned to the lowest and highest of each stretch.
const MAX_POINTS: usize = 2000;
const MAX_BARS: usize = 1000;
const MAX_SCATTER: usize = 5000;
const MAX_CELLS: usize = 2500;
const MAX_SERIES: usize = 12;

/// Marks the place of figure `n` in a report's text: private-use characters, stripped from
/// what the user or the agent wrote.
const OPEN: char = '\u{E002}';
const CLOSE: char = '\u{E003}';

// ── Blocks of the markdown ───────────────────────────────────────────────────

/// The `chart` blocks of `md`: first line, line after the last, body.
fn blocks(md: &str) -> Vec<(usize, usize, String)> {
    let lines: Vec<&str> = md.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(lang) = lines[i].trim_start().strip_prefix("```") else {
            i += 1;
            continue;
        };
        let start = i;
        i += 1;
        while i < lines.len() && !lines[i].trim_start().starts_with("```") {
            i += 1;
        }
        let body = lines[start + 1..i].join("\n");
        i = (i + 1).min(lines.len());
        if lang.trim().eq_ignore_ascii_case("chart") {
            out.push((start, i, body));
        }
    }
    out
}

/// What each `chart` block of `md` asks for, in order.
pub fn specs(md: &str) -> Vec<Result<Spec, String>> {
    blocks(md).into_iter().map(|(_, _, body)| parse(&body)).collect()
}

/// `md` with each `chart` block replaced by its caption, which cites the source. With
/// `placed`, a paragraph [`placed_at`] recognises comes first, for the drawing.
pub fn with_captions(md: &str, captions: &[String], placed: bool) -> String {
    let clean: String = md.chars().filter(|c| !matches!(*c, OPEN | CLOSE)).collect();
    let lines: Vec<&str> = clean.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    for (n, (start, end, _)) in blocks(&clean).into_iter().enumerate() {
        out.extend(lines[at..start].iter().map(|l| l.to_string()));
        out.push(String::new());
        if placed {
            out.push(format!("{OPEN}{n}{CLOSE}"));
            out.push(String::new());
        }
        out.push(captions.get(n).cloned().unwrap_or_default());
        out.push(String::new());
        at = end;
    }
    out.extend(lines[at.min(lines.len())..].iter().map(|l| l.to_string()));
    out.join("\n")
}

/// The figure a paragraph stands for.
pub fn placed_at(paragraph: &str) -> Option<usize> {
    paragraph.trim().strip_prefix(OPEN)?.strip_suffix(CLOSE)?.parse().ok()
}

// ── Spec ─────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    run: Option<Uuid>,
    group: Option<Uuid>,
    table: Option<Uuid>,
    piece: Option<Uuid>,
    chart: Option<String>,
    kind: Option<String>,
    x: Option<String>,
    y: Option<OneOrMany>,
    title: Option<String>,
    format: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub source: Cite,
    pub chart: Option<String>,
    pub kind: Option<String>,
    pub x: Option<String>,
    pub y: Vec<String>,
    pub title: Option<String>,
    pub format: Fmt,
}

pub fn parse(body: &str) -> Result<Spec, String> {
    let r: Raw = serde_json::from_str(body).map_err(|e| format!("the chart block is not valid: {e}"))?;
    let named: Vec<Cite> = [(CiteKind::Run, r.run), (CiteKind::Group, r.group), (CiteKind::Table, r.table), (CiteKind::Piece, r.piece)]
        .into_iter()
        .filter_map(|(kind, id)| id.map(|id| Cite { kind, id }))
        .collect();
    let [source] = named.as_slice() else {
        return Err("a chart block names one source: run, group, table or piece".into());
    };
    if let Some(k) = r.kind.as_deref().filter(|k| !matches!(*k, "line" | "area" | "bar" | "scatter" | "heatmap")) {
        return Err(format!("kind is line, area, bar, scatter or heatmap, not {k}"));
    }
    let format = match r.format.as_deref() {
        None | Some("number") => Fmt::Number,
        Some("pct") => Fmt::Pct,
        Some("int") => Fmt::Int,
        Some("money") => Fmt::Money,
        Some(f) => return Err(format!("format is number, pct, int or money, not {f}")),
    };
    let text = |s: Option<String>| s.map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty());
    Ok(Spec {
        source: *source,
        chart: text(r.chart),
        kind: r.kind,
        x: text(r.x),
        y: match r.y {
            None => Vec::new(),
            Some(OneOrMany::One(y)) => vec![y.trim().to_string()],
            Some(OneOrMany::Many(ys)) => ys.iter().map(|y| y.trim().to_string()).collect(),
        },
        title: text(r.title),
        format,
    })
}

// ── Data ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Axis {
    /// Epoch milliseconds.
    Time(Vec<f64>),
    Value(Vec<f64>),
    Category(Vec<String>),
}

impl Axis {
    fn len(&self) -> usize {
        match self {
            Axis::Time(v) | Axis::Value(v) => v.len(),
            Axis::Category(v) => v.len(),
        }
    }
    fn pick(&self, at: &[usize]) -> Axis {
        match self {
            Axis::Time(v) => Axis::Time(at.iter().map(|i| v[*i]).collect()),
            Axis::Value(v) => Axis::Value(at.iter().map(|i| v[*i]).collect()),
            Axis::Category(v) => Axis::Category(at.iter().map(|i| v[*i].clone()).collect()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub key: String,
    /// English, or the column's own name.
    pub name: String,
    pub name_key: Option<String>,
    pub values: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Drawn {
    Plot { kind: String, x: Axis, series: Vec<Series>, labels: Vec<Option<String>>, axes: Option<(String, String)> },
    Heat { x: Vec<String>, y: Vec<String>, cells: Vec<(usize, usize, Option<f64>)> },
    /// An image piece, by id.
    Image(Uuid),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    pub title: String,
    pub source: Cite,
    pub format: Fmt,
    pub intraday: Option<bool>,
    pub drawn: Drawn,
}

/// `YYYY-MM-DD`, with an optional time and offset, as epoch milliseconds. No offset is UTC.
fn epoch_ms(s: &str) -> Option<f64> {
    use time::{Date, Month, Time, UtcOffset};
    let s = s.trim();
    let b = s.as_bytes();
    if !s.is_ascii() || b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let month = Month::try_from(s[5..7].parse::<u8>().ok()?).ok()?;
    let date = Date::from_calendar_date(s[..4].parse().ok()?, month, s[8..10].parse().ok()?).ok()?;
    if b.len() == 10 {
        return Some(date.midnight().assume_utc().unix_timestamp() as f64 * 1000.0);
    }
    if !matches!(b[10], b' ' | b'T') || b.len() < 16 {
        return None;
    }
    let rest = &s[11..];
    let split = rest.find(['Z', '+', '-']).unwrap_or(rest.len());
    let (clock, zone) = rest.split_at(split);
    let mut parts = clock.trim_end().split(':');
    let (h, m) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    let secs: f64 = parts.next().map_or(Some(0.0), |x| x.parse().ok())?;
    if parts.next().is_some() || !(0.0..60.0).contains(&secs) {
        return None;
    }
    let time = Time::from_hms(h, m, secs as u8).ok()?;
    let offset = match zone {
        "" | "Z" => UtcOffset::UTC,
        z => {
            let digits: String = z[1..].chars().filter(|c| *c != ':').collect();
            let sign = if z.starts_with('-') { -1 } else { 1 };
            let part = |r: std::ops::Range<usize>| digits.get(r).map_or(Some(0), |x| x.parse::<i8>().ok());
            UtcOffset::from_hms(sign * part(0..2)?, sign * part(2..4)?, 0).ok()?
        }
    };
    Some(date.with_time(time).assume_offset(offset).unix_timestamp() as f64 * 1000.0 + (secs.fract() * 1000.0).round())
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) if !s.trim().is_empty() => s.trim().parse().ok(),
        _ => None,
    }
    .filter(|x| x.is_finite())
}

fn text(v: &Value) -> String {
    v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())
}

/// A field of a row: its own key first (a ticker such as `CSPX.L`), else a path.
fn field<'a>(row: &'a Value, key: &str) -> Option<&'a Value> {
    row.as_object().and_then(|o| o.get(key)).or_else(|| view::resolve(row, key)).filter(|v| !v.is_null())
}

/// The positions kept of a long line: per stretch, where each series is lowest and highest,
/// and both ends. Every point drawn is one of the source.
fn thinned(n: usize, series: &[Series]) -> Vec<usize> {
    let stretches = (MAX_POINTS / (2 * series.len().max(1))).max(1);
    let mut keep = std::collections::BTreeSet::from([0, n - 1]);
    for s in 0..stretches {
        let (lo, hi) = (s * n / stretches, (s + 1) * n / stretches);
        for one in series {
            let seen = || (lo..hi).filter_map(|i| one.values[i].map(|v| (i, v)));
            keep.extend(seen().min_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0));
            keep.extend(seen().max_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0));
        }
    }
    keep.into_iter().collect()
}

/// The plot of `series` over `xs`, points without an x dropped. The axis is time when every x
/// is a date, a value when every x is a number (never for bars), categories otherwise.
fn plot(kind: &str, xs: Vec<Option<Value>>, mut series: Vec<Series>, labels: Vec<Option<String>>) -> Result<Drawn, String> {
    let kept: Vec<usize> = (0..xs.len()).filter(|i| xs[*i].as_ref().is_some_and(|v| v.as_str() != Some(""))).collect();
    let vals: Vec<&Value> = kept.iter().filter_map(|i| xs[*i].as_ref()).collect();
    if vals.is_empty() || series.is_empty() {
        return Err("there is nothing to draw: no row has an x".into());
    }
    let dates: Option<Vec<f64>> = vals.iter().map(|v| v.as_str().and_then(epoch_ms)).collect();
    let numbers: Option<Vec<f64>> = vals.iter().map(|v| v.as_f64().filter(|x| x.is_finite())).collect();
    let mut x = match (dates, numbers) {
        (Some(d), _) => Axis::Time(d),
        (None, Some(n)) if kind != "bar" => Axis::Value(n),
        _ => Axis::Category(vals.iter().map(|v| text(v)).collect()),
    };
    if kind == "scatter" && matches!(x, Axis::Category(_)) {
        return Err("a scatter needs a number or a date as x".into());
    }
    let at = |values: &[Option<f64>], order: &[usize]| order.iter().map(|i| values.get(*i).copied().flatten()).collect::<Vec<_>>();
    for s in &mut series {
        s.values = at(&s.values, &kept);
    }
    let mut labels: Vec<Option<String>> = kept.iter().map(|i| labels.get(*i).cloned().flatten()).collect();
    if series.iter().all(|s| s.values.iter().all(Option::is_none)) {
        return Err("there is nothing to draw: no value is a number".into());
    }
    let n = x.len();
    let line = matches!(kind, "line" | "area");
    let mut order: Vec<usize> = (0..n).collect();
    if let (true, Axis::Time(v) | Axis::Value(v)) = (line, &x) {
        order.sort_by(|a, b| v[*a].total_cmp(&v[*b]));
    }
    x = x.pick(&order);
    for s in &mut series {
        s.values = at(&s.values, &order);
    }
    labels = order.iter().map(|i| labels[*i].clone()).collect();
    if line && n > MAX_POINTS {
        let keep = thinned(n, &series);
        x = x.pick(&keep);
        for s in &mut series {
            s.values = at(&s.values, &keep);
        }
        labels = keep.iter().map(|i| labels[*i].clone()).collect();
    }
    let cap = if kind == "bar" { MAX_BARS } else { MAX_SCATTER };
    if !line && n > cap {
        return Err(format!("{n} points are too many for a {kind} chart (at most {cap}): group them first"));
    }
    Ok(Drawn::Plot { kind: kind.to_string(), x, series, labels, axes: None })
}

fn heat(rows: impl Iterator<Item = (String, String, Option<f64>)>) -> Result<Drawn, String> {
    let (mut x, mut y, mut cells) = (Vec::<String>::new(), Vec::<String>::new(), Vec::new());
    let place = |list: &mut Vec<String>, v: String| {
        list.iter().position(|c| *c == v).unwrap_or_else(|| {
            list.push(v);
            list.len() - 1
        })
    };
    for (cx, cy, v) in rows {
        if cells.len() >= MAX_CELLS {
            return Err(format!("a heatmap holds at most {MAX_CELLS} cells"));
        }
        cells.push((place(&mut x, cx), place(&mut y, cy), v));
    }
    if cells.is_empty() {
        return Err("there is nothing to draw".into());
    }
    Ok(Drawn::Heat { x, y, cells })
}

// ── From a run ───────────────────────────────────────────────────────────────

fn english(label: &str, result: &Value) -> String {
    view::fill_label(label, &[("h", "key.horizon")], result)
}

/// The charts of an action, as an error or the agent's reading lists them.
pub fn chart_ids(action: &super::actions::Action) -> Vec<&'static str> {
    action.view.charts.iter().map(|c| c.id).collect()
}

/// A chart of a finished run. `on` names what it ran on, for the default title.
pub fn from_run(spec: &Spec, action: &super::actions::Action, result: &Value, on: &str) -> Result<Figure, String> {
    let ids = chart_ids(action);
    if ids.is_empty() {
        return Err(format!("{} draws no chart: use a study table or a CSV", action.label));
    }
    let ch = match &spec.chart {
        Some(id) => action.view.charts.iter().find(|c| c.id == id),
        None => action.view.charts.first(),
    }
    .ok_or_else(|| format!("{} has no chart {}: its charts are {}", action.label, spec.chart.as_deref().unwrap_or(""), ids.join(", ")))?;
    let title = spec.title.clone().unwrap_or_else(|| {
        let label = english(ch.label, result);
        if on.is_empty() { label } else { format!("{label}, {on}") }
    });
    let mut drawn = view_data(action.id, ch, result).map_err(|e| format!("{}: {e}", ch.id))?;
    if let Drawn::Plot { axes, .. } = &mut drawn {
        *axes = ch.axes.map(|(x, y)| (x.to_string(), y.to_string()));
    }
    Ok(Figure { title, source: spec.source, format: ch.y_format.unwrap_or(Fmt::Number), intraday: result["intraday"].as_bool(), drawn })
}

fn view_data(action: &str, ch: &view::Chart, result: &Value) -> Result<Drawn, String> {
    let none = || "the run stores no data for this chart".to_string();
    let base = view::resolve(result, ch.path).ok_or_else(none)?;
    let list = |key: &str| field(base, key).or_else(|| field(result, key)).and_then(Value::as_array);
    let name = |i: usize, key: &str| -> (String, Option<String>) {
        match ch.series.get(i) {
            Some(n) => (english(n, result), Some(format!("lab.chart.{action}.{}_{key}", ch.id))),
            None if ch.y.len() == 1 && ch.y[0] != "*" => (english(ch.label, result), Some(format!("lab.chart.{action}.{}", ch.id))),
            None => (key.to_string(), None),
        }
    };
    if ch.kind == "heatmap" {
        return match ch.shape {
            Shape::Rows => {
                let [ky, kv, ..] = ch.y else { return Err(none()) };
                let rows = base.as_array().ok_or_else(none)?;
                heat(rows.iter().filter_map(|r| Some((text(field(r, ch.x)?), text(field(r, ky)?), field(r, kv).and_then(num)))))
            }
            Shape::Columns => {
                let xs = list(ch.x).ok_or_else(none)?;
                let ys = ch.y.get(1).and_then(|k| list(k)).unwrap_or(xs);
                let matrix = list(ch.y[0]).ok_or_else(none)?;
                heat(matrix.iter().zip(ys).flat_map(|(row, y)| {
                    row.as_array().into_iter().flatten().zip(xs).map(move |(v, x)| (text(x), text(y), num(v)))
                }))
            }
        };
    }
    match ch.shape {
        Shape::Rows => {
            let rows: Vec<&Value> = base.as_array().ok_or_else(none)?.iter().filter(|r| r.is_object() || r.is_array()).collect();
            let keys: Vec<String> = if ch.y == ["*"] {
                let mut seen: Vec<String> = Vec::new();
                for (k, v) in rows.iter().filter_map(|r| r.as_object()).flatten() {
                    if k != ch.x && v.is_number() && !seen.contains(k) {
                        seen.push(k.clone());
                    }
                }
                seen
            } else {
                ch.y.iter().map(|k| k.to_string()).collect()
            };
            let series = keys
                .iter()
                .enumerate()
                .map(|(i, k)| {
                    let (name, name_key) = name(i, k);
                    Series { key: k.clone(), name, name_key, values: rows.iter().map(|r| field(r, k).and_then(num)).collect() }
                })
                .collect();
            let labels = rows.iter().map(|r| ["label", "ticker", "name"].iter().find_map(|k| r.get(k)?.as_str()).map(str::to_string)).collect();
            plot(ch.kind, rows.iter().map(|r| field(r, ch.x).cloned()).collect(), series, labels)
        }
        Shape::Columns => {
            let xs = list(ch.x).ok_or_else(none)?;
            let series = ch
                .y
                .iter()
                .enumerate()
                .map(|(i, k)| {
                    let (name, name_key) = name(i, k);
                    Series { key: k.to_string(), name, name_key, values: list(k).into_iter().flatten().map(num).collect() }
                })
                .collect();
            plot(ch.kind, xs.iter().map(|v| Some(v.clone()).filter(|v| !v.is_null())).collect(), series, Vec::new())
        }
    }
}

// ── From a batch ─────────────────────────────────────────────────────────────

/// Key figures of a batch, one bar per asset, from its comparison (`lab::batch`).
pub fn from_group(spec: &Spec, comparison: &Value) -> Result<Figure, String> {
    let columns: Vec<&Value> = comparison["columns"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| !matches!(c["format"].as_str(), Some("text" | "date")))
        .collect();
    let keys = || columns.iter().filter_map(|c| c["key"].as_str()).collect::<Vec<_>>().join(", ");
    if spec.y.is_empty() {
        return Err(format!("y names the key figure to compare: {}", keys()));
    }
    let rows: Vec<&Value> = comparison["rows"].as_array().into_iter().flatten().collect();
    let mut series = Vec::new();
    let mut format = None;
    for y in &spec.y {
        let c = columns.iter().find(|c| c["key"] == json!(y)).ok_or_else(|| format!("the batch has no figure {y}: it has {}", keys()))?;
        if format.get_or_insert(&c["format"]) != &&c["format"] {
            return Err("the figures of one chart share one unit: draw the others apart".into());
        }
        series.push(Series {
            key: y.clone(),
            name: c["label"].as_str().unwrap_or(y).to_string(),
            name_key: None,
            values: rows.iter().map(|r| num(&r["values"][y])).collect(),
        });
    }
    let format = match format.and_then(Value::as_str) {
        Some("pct") => Fmt::Pct,
        Some("ratio") => Fmt::Ratio,
        Some("int") => Fmt::Int,
        Some("money") => Fmt::Money,
        _ => Fmt::Number,
    };
    let title = spec.title.clone().unwrap_or_else(|| series.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "));
    let kind = spec.kind.as_deref().filter(|k| *k == "bar").unwrap_or("bar");
    let drawn = plot(kind, rows.iter().map(|r| Some(r["label"].clone())).collect(), series, Vec::new())?;
    Ok(Figure { title, source: spec.source, format, intraday: None, drawn })
}

// ── From a table or a CSV ────────────────────────────────────────────────────

/// Columns of a sheet: a header and its rows as text.
pub fn from_sheet(spec: &Spec, columns: &[(String, &'static str)], rows: &[Vec<String>]) -> Result<Figure, String> {
    let names = || columns.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join(", ");
    let find = |name: &str| {
        columns
            .iter()
            .position(|c| c.0 == name)
            .or_else(|| columns.iter().position(|c| c.0.eq_ignore_ascii_case(name)))
            .ok_or_else(|| format!("no column {name}: the columns are {}", names()))
    };
    let x = find(spec.x.as_deref().ok_or_else(|| format!("x names a column: {}", names()))?)?;
    if spec.y.is_empty() || spec.y.len() > MAX_SERIES {
        return Err(format!("y names one to {MAX_SERIES} columns: {}", names()));
    }
    let ys = spec.y.iter().map(|y| find(y)).collect::<Result<Vec<_>, _>>()?;
    let cell = |r: &Vec<String>, i: usize| r.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
    let number = |r: &Vec<String>, i: usize| cell(r, i).parse::<f64>().ok().filter(|v| v.is_finite());
    let kind = spec.kind.as_deref().unwrap_or("line");
    let drawn = if kind == "heatmap" {
        let [row, value] = ys.as_slice() else { return Err("a heatmap takes y as [row column, value column]".into()) };
        heat(rows.iter().map(|r| (cell(r, x), cell(r, *row), number(r, *value))))?
    } else {
        if let Some(i) = ys.iter().find(|i| columns[**i].1 != "number") {
            return Err(format!("column {} is not a number", columns[*i].0));
        }
        let xs = rows.iter().map(|r| {
            let text = cell(r, x);
            Some(match text.parse::<f64>() {
                Ok(v) if kind != "bar" && columns[x].1 == "number" => json!(v),
                _ => json!(text),
            })
        });
        let series = ys
            .iter()
            .map(|i| Series { key: columns[*i].0.clone(), name: columns[*i].0.clone(), name_key: None, values: rows.iter().map(|r| number(r, *i)).collect() })
            .collect();
        let mut d = plot(kind, xs.collect(), series, Vec::new())?;
        if let (Drawn::Plot { axes, .. }, "scatter") = (&mut d, kind) {
            *axes = Some((columns[x].0.clone(), columns[ys[0]].0.clone()));
        }
        d
    };
    let title = spec.title.clone().unwrap_or_else(|| {
        format!("{} by {}", ys.iter().map(|i| columns[*i].0.as_str()).collect::<Vec<_>>().join(", "), columns[x].0)
    });
    Ok(Figure { title, source: spec.source, format: spec.format, intraday: None, drawn })
}

// ── Out ──────────────────────────────────────────────────────────────────────

impl Figure {
    /// As the page draws it: `data` is what its result charts take (`chartData`).
    pub fn to_json(&self) -> Value {
        let mut o = json!({ "title": self.title, "source": { "kind": self.source.kind.tag(), "id": self.source.id }, "format": self.format.wire() });
        if let Some(i) = self.intraday {
            o["intraday"] = json!(i);
        }
        match &self.drawn {
            Drawn::Image(id) => o["image"] = json!(id),
            Drawn::Heat { x, y, cells } => o["data"] = json!({ "kind": "heatmap", "xCats": x, "yCats": y, "cells": cells }),
            Drawn::Plot { kind, x, series, labels, axes } => {
                let (x_kind, xs) = match x {
                    Axis::Time(v) => ("time", json!(v)),
                    Axis::Value(v) => ("value", json!(v)),
                    Axis::Category(v) => ("category", json!(v)),
                };
                let mut d = json!({
                    "kind": kind, "xKind": x_kind, "x": xs, "labels": labels,
                    "series": series.iter().map(|s| json!({ "key": s.key, "values": s.values })).collect::<Vec<_>>(),
                });
                if matches!(x, Axis::Value(v) if v.iter().all(|x| x.fract() == 0.0)) {
                    d["xFormat"] = json!("int");
                }
                o["data"] = d;
                let map = |f: &dyn Fn(&Series) -> Option<String>| -> Map<String, Value> {
                    series.iter().filter_map(|s| Some((s.key.clone(), json!(f(s)?)))).collect()
                };
                o["names"] = Value::Object(map(&|s| Some(s.name.clone())));
                o["name_keys"] = Value::Object(map(&|s| s.name_key.clone()));
                if let Some((x, y)) = axes {
                    o["x_title"] = json!(x);
                    o["y_title"] = json!(y);
                }
            }
        }
        o
    }

    /// As the PDF draws it; `None` for an image, whose bytes the caller reads.
    pub fn block(&self) -> Option<Block> {
        let percent = self.format == Fmt::Pct;
        match &self.drawn {
            Drawn::Image(_) => None,
            Drawn::Heat { x, y, cells } => Some(Block::Heat(engine::Heat { x: x.clone(), y: y.clone(), cells: cells.clone(), percent })),
            Drawn::Plot { kind, x, series, labels, axes } => {
                let xs: Vec<f64> = match x {
                    Axis::Time(v) => v.iter().map(|ms| ms / 1000.0).collect(),
                    Axis::Value(v) => v.clone(),
                    Axis::Category(v) => (0..v.len()).map(|i| i as f64).collect(),
                };
                Some(Block::Plot(engine::Plot {
                    kind: match kind.as_str() {
                        "bar" => PlotKind::Bar,
                        "scatter" => PlotKind::Scatter,
                        "area" => PlotKind::Area,
                        _ => PlotKind::Line,
                    },
                    series: series
                        .iter()
                        .map(|s| (s.name.clone(), xs.iter().zip(&s.values).filter_map(|(x, v)| v.map(|v| (*x, v))).collect()))
                        .collect(),
                    categories: match x {
                        Axis::Category(v) => Some(v.clone()),
                        _ => None,
                    },
                    time_axis: matches!(x, Axis::Time(_)),
                    percent,
                    axes: axes.clone(),
                    labels: labels.clone(),
                }))
            }
        }
    }
}

/// The line under a figure: its title and its source, or why it is not drawn.
pub fn caption(f: &Result<Figure, String>) -> String {
    match f {
        Ok(f) => format!("{} {}", f.title, f.source.tag()),
        Err(e) => format!("Chart not drawn: {}", e.split_whitespace().collect::<Vec<_>>().join(" ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "11111111-1111-4111-8111-111111111111";

    fn spec(rest: &str) -> Spec {
        parse(&format!("{{\"table\":\"{ID}\",{rest}}}")).unwrap()
    }

    #[test]
    fn a_block_becomes_its_place_and_its_caption() {
        let md = format!("# T\n\n```chart\n{{\"run\":\"{ID}\"}}\n```\n\nText.\n\n```\n```chart is code\n```\n\nEnd \u{E002}0\u{E003}");
        assert_eq!(specs(&md).len(), 1);
        let out = with_captions(&md, &["Equity [run:x]".into()], true);
        let paras: Vec<&str> = out.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).collect();
        assert_eq!(placed_at(paras[1]), Some(0));
        assert_eq!(paras[2], "Equity [run:x]");
        assert_eq!(paras[3], "Text.");
        assert!(out.ends_with("End 0"), "a mark typed in the text is dropped");
        assert!(!with_captions(&md, &["c".into()], false).contains('\u{E002}'));
    }

    #[test]
    fn a_spec_names_one_source_and_known_words() {
        assert!(parse("{}").unwrap_err().contains("one source"));
        assert!(parse(&format!("{{\"run\":\"{ID}\",\"piece\":\"{ID}\"}}")).unwrap_err().contains("one source"));
        assert!(parse(&format!("{{\"run\":\"{ID}\",\"kind\":\"pie\"}}")).unwrap_err().contains("pie"));
        assert!(parse(&format!("{{\"run\":\"{ID}\",\"values\":[1]}}")).is_err(), "numbers are never typed in a block");
        assert_eq!(spec("\"y\":\"a\"").y, ["a"]);
    }

    #[test]
    fn dates_read_as_scripts_write_them() {
        let noon = 1_704_110_400_000.0;
        for s in ["2024-01-01T12:00:00Z", "2024-01-01 12:00:00+00:00", "2024-01-01 14:00:00+0200", "2024-01-01 12:00"] {
            assert_eq!(epoch_ms(s), Some(noon), "{s}");
        }
        assert_eq!(epoch_ms("2024-01-01"), Some(noon - 43_200_000.0));
        for s in ["2024-13-01", "2024-01", "AAPL", "2024-01-01 25:00", "12345678901"] {
            assert_eq!(epoch_ms(s), None, "{s}");
        }
    }

    #[test]
    fn a_sheet_draws_its_columns() {
        let cols = [("time".to_string(), "text"), ("rsi".to_string(), "number"), ("note".to_string(), "text")];
        let row = |a: &str, b: &str| vec![a.to_string(), b.to_string(), "x".to_string()];
        let rows = vec![row("2024-01-02", "55.5"), row("2024-01-01", ""), row("2024-01-03", "60")];
        let f = from_sheet(&spec("\"x\":\"time\",\"y\":\"RSI\""), &cols, &rows).unwrap();
        let v = f.to_json();
        assert_eq!(v["data"]["xKind"], "time");
        assert_eq!(v["data"]["series"][0]["values"], json!([null, 55.5, 60.0]), "in time order, a gap kept");
        assert_eq!(f.title, "rsi by time");
        assert!(from_sheet(&spec("\"x\":\"time\",\"y\":\"macd\""), &cols, &rows).unwrap_err().contains("time, rsi, note"));
        assert!(from_sheet(&spec("\"x\":\"time\",\"y\":\"note\""), &cols, &rows).unwrap_err().contains("not a number"));
        let bars = from_sheet(&spec("\"kind\":\"bar\",\"x\":\"note\",\"y\":\"rsi\""), &cols, &rows).unwrap();
        assert_eq!(bars.to_json()["data"]["xKind"], "category");
    }

    #[test]
    fn a_long_line_keeps_its_extremes() {
        let cols = [("i".to_string(), "number"), ("v".to_string(), "number")];
        let mut rows: Vec<Vec<String>> = (0..50_000).map(|i| vec![i.to_string(), "1".to_string()]).collect();
        rows[31_234][1] = "99".into();
        rows[40_001][1] = "-7".into();
        let f = from_sheet(&spec("\"x\":\"i\",\"y\":\"v\""), &cols, &rows).unwrap();
        let Drawn::Plot { x, series, .. } = &f.drawn else { panic!("a plot") };
        assert!(x.len() <= MAX_POINTS + 2, "{}", x.len());
        assert!(series[0].values.contains(&Some(99.0)) && series[0].values.contains(&Some(-7.0)));
        assert!(from_sheet(&spec("\"kind\":\"bar\",\"x\":\"i\",\"y\":\"v\""), &cols, &rows).unwrap_err().contains("too many"));
    }

    #[test]
    fn a_batch_compares_one_figure_per_asset() {
        let c = json!({
            "columns": [{ "key": "dd", "label": "Max drawdown", "format": "pct" }, { "key": "n", "label": "Bars", "format": "int" }],
            "rows": [{ "label": "BTC", "values": { "dd": 0.5, "n": 10 } }, { "label": "ETH", "values": { "dd": 0.7, "n": 10 } }]
        });
        let f = from_group(&spec("\"y\":\"dd\""), &c).unwrap();
        assert_eq!((f.title.as_str(), f.format), ("Max drawdown", Fmt::Pct));
        assert_eq!(f.to_json()["data"]["x"], json!(["BTC", "ETH"]));
        assert!(from_group(&spec("\"y\":[\"dd\",\"n\"]"), &c).unwrap_err().contains("one unit"));
        assert!(from_group(&spec("\"y\":\"x\""), &c).unwrap_err().contains("dd, n"));
    }
}
