//! A study's report: the default one assembled from the study's stored rows, and the report
//! markdown turned into the shared report engine's neutral blocks for the PDF export, into
//! footnoted markdown and into plain text.
//!
//! Citations: `[run:<uuid>]`, `[piece:<uuid>]`, `[table:<uuid>]` and `[group:<uuid>]` (the
//! runs of one batch) in the markdown name the source of a figure. An export numbers them in order of first appearance and lists what
//! each names at the end. The page itself is an Editor page (`lab::agent::report_page`), read
//! and written through the markdown bridge of `lab::agent::notes`.

use serde_json::Value;
use uuid::Uuid;

use crate::lab::agent::notes;
use crate::lab::{actions, figure, view};
use crate::report::{self, Block, Cell, Section, Table};

// ── Citations ────────────────────────────────────────────────────────────────

/// What a citation names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CiteKind {
    Run,
    Piece,
    Table,
    /// The runs of one batch, by their group id.
    Group,
}

impl CiteKind {
    pub fn tag(self) -> &'static str {
        match self {
            CiteKind::Run => "run",
            CiteKind::Piece => "piece",
            CiteKind::Table => "table",
            CiteKind::Group => "group",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cite {
    pub kind: CiteKind,
    pub id: Uuid,
}

impl Cite {
    pub fn tag(&self) -> String {
        format!("[{}:{}]", self.kind.tag(), self.id)
    }
}

/// The citation starting at byte `i` of `s`, with its length.
fn cite_at(s: &str, i: usize) -> Option<(Cite, usize)> {
    let rest = &s[i..];
    for kind in [CiteKind::Run, CiteKind::Piece, CiteKind::Table, CiteKind::Group] {
        let head = format!("[{}:", kind.tag());
        if let Some(tail) = rest.strip_prefix(&head) {
            let end = tail.find(']')?;
            let id = tail[..end].trim().parse::<Uuid>().ok()?;
            return Some((Cite { kind, id }, head.len() + end + 1));
        }
    }
    None
}

/// Every citation of `md`, each once, in order of first appearance.
pub fn citations(md: &str) -> Vec<Cite> {
    let mut out: Vec<Cite> = Vec::new();
    for (i, _) in md.match_indices('[') {
        if let Some((c, _)) = cite_at(md, i) {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// `md` with each citation replaced by `with(its number)`, numbers from [`citations`].
fn number_citations(md: &str, cites: &[Cite], with: impl Fn(usize) -> String) -> String {
    let mut out = String::with_capacity(md.len());
    let mut i = 0;
    while i < md.len() {
        if md.as_bytes()[i] == b'[' {
            if let Some((c, len)) = cite_at(md, i) {
                if let Some(n) = cites.iter().position(|x| *x == c) {
                    out.push_str(&with(n + 1));
                    i += len;
                    continue;
                }
            }
        }
        let ch = md[i..].chars().next().expect("in bounds");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// The markdown export: citations as numbered footnotes, defined at the end. `labels` is one
/// line per citation of [`citations`], in the same order.
pub fn footnoted_md(md: &str, labels: &[String]) -> String {
    let cites = citations(md);
    let mut out = number_citations(md, &cites, |n| format!("[^{n}]"));
    if !cites.is_empty() {
        out = out.trim_end().to_string();
        out.push_str("\n\n");
        for (n, l) in labels.iter().enumerate().take(cites.len()) {
            out.push_str(&format!("[^{}]: {}\n", n + 1, one_line(l)));
        }
    }
    out
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ── Markdown blocks ──────────────────────────────────────────────────────────

/// The block structure of a report's markdown, enough for the PDF and the plain text.
#[derive(Debug, PartialEq)]
enum MdBlock {
    Heading(usize, String),
    Paragraph(String),
    Bullets(Vec<String>),
    Table(Vec<String>, Vec<Vec<String>>),
    Code(String),
}

fn is_table_line(t: &str) -> bool {
    t.starts_with('|') && t.len() > 1
}

fn is_separator_row(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|c| {
            let c = c.trim();
            !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':'))
        })
}

/// The cells of a `| a | b |` row; `\|` is a pipe inside a cell.
fn row_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(c),
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn bullet(line: &str) -> Option<&str> {
    let t = line.trim_start();
    if let Some(r) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("+ ")) {
        return Some(r);
    }
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && digits <= 9 {
        return t[digits..].strip_prefix(". ").or_else(|| t[digits..].strip_prefix(") "));
    }
    None
}

fn heading(t: &str) -> Option<(usize, &str)> {
    let hashes = t.chars().take_while(|c| *c == '#').count();
    ((1..=6).contains(&hashes) && t[hashes..].starts_with(' ')).then(|| (hashes, t[hashes..].trim()))
}

fn md_structure(md: &str) -> Vec<MdBlock> {
    let lines: Vec<&str> = md.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if t.is_empty() || t == "---" || t == "***" || t == "___" {
            i += 1;
            continue;
        }
        if t.starts_with("```") {
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                body.push(lines[i]);
                i += 1;
            }
            i += 1;
            out.push(MdBlock::Code(body.join("\n")));
            continue;
        }
        if let Some((level, text)) = heading(t) {
            out.push(MdBlock::Heading(level, text.to_string()));
            i += 1;
            continue;
        }
        if is_table_line(t) {
            let mut rows: Vec<Vec<String>> = Vec::new();
            while i < lines.len() && is_table_line(lines[i].trim()) {
                let cells = row_cells(lines[i]);
                if !is_separator_row(&cells) {
                    rows.push(cells);
                }
                i += 1;
            }
            if !rows.is_empty() {
                let head = rows.remove(0);
                out.push(MdBlock::Table(head, rows));
            }
            continue;
        }
        if bullet(lines[i]).is_some() {
            let mut items: Vec<String> = Vec::new();
            while i < lines.len() {
                if let Some(rest) = bullet(lines[i]) {
                    items.push(rest.trim().to_string());
                } else if !lines[i].trim().is_empty() && lines[i].starts_with("  ") {
                    if let Some(last) = items.last_mut() {
                        last.push(' ');
                        last.push_str(lines[i].trim());
                    }
                } else {
                    break;
                }
                i += 1;
            }
            out.push(MdBlock::Bullets(items));
            continue;
        }
        let mut para: Vec<&str> = Vec::new();
        while i < lines.len() {
            let l = lines[i].trim();
            if l.is_empty() || l.starts_with("```") || heading(l).is_some() || is_table_line(l) || bullet(lines[i]).is_some() {
                break;
            }
            para.push(l.strip_prefix('>').map(str::trim).unwrap_or(l));
            i += 1;
        }
        out.push(MdBlock::Paragraph(para.join(" ")));
    }
    out
}

/// Inline markdown (bold, italic, code, links) as its text, through the Editor bridge. A
/// leading run of characters the bridge would read as a block marker (`1. `, `- `, `> `,
/// `#`) is text here and kept as written.
fn inline_plain(s: &str) -> String {
    let t = s.trim_start();
    let lead = match bullet(t) {
        Some(rest) => t.len() - rest.len(),
        None => t.len() - t.trim_start_matches(['#', '>', '|']).len(),
    };
    if lead > 0 {
        return format!("{}{}", &t[..lead], inline_plain(&t[lead..]));
    }
    let blocks = notes::md_blocks(s);
    let text = blocks.iter().map(notes::text_of).collect::<Vec<_>>().join(" ");
    if text.trim().is_empty() { s.to_string() } else { text.replace('\n', " ") }
}

// ── PDF and plain text ───────────────────────────────────────────────────────

/// The report as the shared engine's document. The first level-1 heading is the title (else
/// `fallback_title`), level 2 opens a section, level 3 and below a sub-section. Citations
/// read `[n]`; a last section `Sources` lists them. `figures` are drawn where
/// [`figure::with_captions`] placed them, `None` for one that cannot be.
pub fn to_report(md: &str, fallback_title: &str, labels: &[String], figures: Vec<Option<Block>>) -> report::Report {
    let mut figures = figures;
    let cites = citations(md);
    let numbered = number_citations(md, &cites, |n| format!("[{n}]"));
    let mut r = report::Report::new(fallback_title);
    let mut titled = false;
    let mut current = Section { heading: String::new(), level: 2, blocks: Vec::new() };
    for b in md_structure(&numbered) {
        match b {
            MdBlock::Heading(1, text) if !titled => {
                r.title = inline_plain(&text);
                titled = true;
            }
            MdBlock::Heading(level, text) => {
                let next = if level <= 2 { Section::new(inline_plain(&text)) } else { Section::sub(inline_plain(&text)) };
                let done = std::mem::replace(&mut current, next);
                if !done.heading.is_empty() || !done.blocks.is_empty() {
                    r.sections.push(done);
                }
            }
            MdBlock::Paragraph(p) => match figure::placed_at(&p) {
                Some(n) => current.blocks.extend(figures.get_mut(n).and_then(Option::take)),
                None => current.blocks.push(Block::Paragraph(inline_plain(&p))),
            },
            MdBlock::Code(c) => current.blocks.push(Block::Paragraph(c)),
            MdBlock::Bullets(items) => current.blocks.push(Block::Bullets(items.iter().map(|i| inline_plain(i)).collect())),
            MdBlock::Table(head, rows) => {
                let width = head.len();
                let rows = rows
                    .into_iter()
                    .map(|row| {
                        let mut cells: Vec<Cell> = row.iter().take(width).map(|c| Cell::new(inline_plain(c))).collect();
                        cells.resize_with(width, || Cell::new(""));
                        cells
                    })
                    .collect();
                current.blocks.push(Block::Table(Table {
                    headers: head.iter().map(|h| inline_plain(h)).collect(),
                    aligns: Vec::new(),
                    rows,
                }));
            }
        }
    }
    if !current.heading.is_empty() || !current.blocks.is_empty() {
        r.sections.push(current);
    }
    if !cites.is_empty() {
        let mut s = Section::new("Sources");
        s.blocks.push(Block::Bullets(
            labels.iter().take(cites.len()).enumerate().map(|(n, l)| format!("[{}] {}", n + 1, one_line(l))).collect(),
        ));
        r.sections.push(s);
    }
    r
}

/// The report as plain text: no markup, citations `[n]`, a `Sources` list at the end.
pub fn plain_text(md: &str, labels: &[String]) -> String {
    let cites = citations(md);
    let numbered = number_citations(md, &cites, |n| format!("[{n}]"));
    let mut parts: Vec<String> = Vec::new();
    for b in md_structure(&numbered) {
        parts.push(match b {
            MdBlock::Heading(level, text) => {
                let t = inline_plain(&text);
                if level <= 1 { t.to_uppercase() } else { t }
            }
            MdBlock::Paragraph(p) => inline_plain(&p),
            MdBlock::Code(c) => c,
            MdBlock::Bullets(items) => items.iter().map(|i| format!("- {}", inline_plain(i))).collect::<Vec<_>>().join("\n"),
            MdBlock::Table(head, rows) => std::iter::once(head)
                .chain(rows)
                .map(|r| r.iter().map(|c| inline_plain(c)).collect::<Vec<_>>().join("    "))
                .collect::<Vec<_>>()
                .join("\n"),
        });
    }
    if !cites.is_empty() {
        let mut s = String::from("Sources\n");
        for (n, l) in labels.iter().take(cites.len()).enumerate() {
            s.push_str(&format!("[{}] {}\n", n + 1, one_line(l)));
        }
        parts.push(s.trim_end().to_string());
    }
    let mut out = parts.join("\n\n");
    out.push('\n');
    out
}

// ── The default report ───────────────────────────────────────────────────────

/// Most scalar metrics listed for one run.
const MAX_METRICS: usize = 40;

/// A number as stored, shown with at most six significant digits (never more decimals than
/// it has). Text, arrays and objects are not metrics.
pub fn fmt_metric(v: &Value) -> Option<String> {
    if let Some(i) = v.as_i64() {
        return Some(i.to_string());
    }
    if let Some(u) = v.as_u64() {
        return Some(u.to_string());
    }
    let x = v.as_f64().filter(|x| x.is_finite())?;
    if x == 0.0 {
        return Some("0".to_string());
    }
    let int_digits = x.abs().log10().floor() as i32 + 1;
    let decimals = (6 - int_digits).clamp(0, 10) as usize;
    let s = format!("{x:.decimals$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    Some(if s == "-0" { "0".to_string() } else { s })
}

/// The scalar numbers of a stored result, by dotted path, three levels deep at most; arrays
/// (series, tables) are left out. Values exactly as stored, see [`fmt_metric`].
pub fn scalar_metrics(result: &Value) -> Vec<(String, String)> {
    fn walk(v: &Value, prefix: &str, depth: usize, out: &mut Vec<(String, String)>) {
        let Some(obj) = v.as_object() else { return };
        for (k, child) in obj {
            if out.len() >= MAX_METRICS {
                return;
            }
            let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
            if let Some(n) = fmt_metric(child) {
                out.push((path, n));
            } else if child.is_object() && depth < 3 {
                walk(child, &path, depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(result, "", 1, &mut out);
    out
}

/// A run as the default report shows it: a finished one with its result, or a failed one.
pub struct RunInput {
    pub id: Uuid,
    pub action_id: String,
    pub status: String,
    pub error: Option<String>,
    pub group_id: Option<Uuid>,
    pub datasets: Vec<String>,
    pub params: Value,
    /// The parameters as read (`lab::refs::display`): `Label: value` with units and names.
    /// When absent, the raw keys that differ from the defaults are printed.
    pub params_text: Option<String>,
    pub result: Value,
}

/// A code run, summarised: its script, how it ended, what it wrote.
pub struct CodeInput {
    pub id: Uuid,
    pub status: String,
    pub script: Option<String>,
    pub exit_code: Option<i64>,
    pub timed_out: bool,
    pub outputs: Vec<String>,
    pub tables: Vec<String>,
}

pub struct TableInput {
    pub id: Uuid,
    pub title: String,
    pub rows: usize,
}

pub struct PieceInput {
    pub id: Uuid,
    pub name: String,
    pub source_url: Option<String>,
}

/// What the default report is assembled from: only rows the study already stores.
pub struct BuildInput {
    pub title: String,
    pub question: String,
    pub context: String,
    /// (universe name, its datasets as labels)
    pub universes: Vec<(String, Vec<String>)>,
    /// Action runs, oldest first, done or failed.
    pub runs: Vec<RunInput>,
    pub code_runs: Vec<CodeInput>,
    pub tables: Vec<TableInput>,
    /// The study's files, a code run's script and streams left out (its section names them).
    pub pieces: Vec<PieceInput>,
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

/// The parameters that differ from the action's defaults, `key = value`, or `defaults`.
fn params_line(action: Option<&actions::Action>, params: &Value) -> String {
    let set: Vec<String> = params
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, v)| {
            !v.is_null()
                && v.as_str() != Some("")
                && action.and_then(|a| a.params.iter().find(|p| p.key == k.as_str())).is_none_or(|p| {
                    let d = actions::default_of(p);
                    // 95 and 95.0 are the same default.
                    match (d.as_f64(), v.as_f64()) {
                        (Some(a), Some(b)) => a != b,
                        _ => d != **v,
                    }
                })
        })
        .map(|(k, v)| match v {
            Value::String(s) => format!("`{k} = {s}`"),
            other => format!("`{k} = {other}`"),
        })
        .collect();
    if set.is_empty() { "defaults".to_string() } else { set.join(", ") }
}

fn on(datasets: &[String]) -> String {
    if datasets.is_empty() { String::new() } else { format!(" on {}", datasets.join(", ")) }
}

/// The key figures of a run, `- Label: value`, by its action's view (labels filled, a loss
/// shown with its minus sign).
pub(crate) fn figures(action: &actions::Action, result: &Value) -> Vec<String> {
    action
        .view
        .metrics
        .iter()
        .filter(|m| m.key)
        .filter_map(|m| {
            let v = view::resolve(result, m.path)?;
            (!v.is_null()).then(|| format!("- {}: {}", view::fill_label(m.label, m.label_args, result), figure(v, m, result)))
        })
        .collect()
}

/// One figure as text; a loss stored as a positive magnitude reads with its minus sign. A bar
/// stamp reads as a day when the run's bars are daily or longer (`intraday` of `result`).
fn figure(v: &Value, m: &view::Metric, result: &Value) -> String {
    let text = view::fmt_value_in(v, m.format, m.signed, result["intraday"].as_bool());
    if m.loss && v.as_f64().is_some_and(|x| x > 0.0) { format!("-{text}") } else { text }
}

/// One section of single runs and batches, in the order the study made them.
enum Item<'a> {
    Run(&'a RunInput),
    Group(Uuid, Vec<&'a RunInput>),
}

/// The default report: title, question, context, universes and assets; one section per run
/// with its action's key figures (by their format) and one citation; one comparison table
/// per batch; the failed runs in one short list; code runs summarised; the tables and the
/// pieces. Every number in it is one the study stores; nothing is computed here.
pub fn build_markdown(b: &BuildInput) -> String {
    let mut md = format!("# {}\n\n", b.title.trim());
    if !b.question.trim().is_empty() {
        md.push_str(&format!("## Question\n\n{}\n\n", b.question.trim()));
    }
    if !b.context.trim().is_empty() {
        md.push_str(&format!("## Context\n\n{}\n\n", b.context.trim()));
    }
    md.push_str("## Universes and assets\n\n");
    if b.universes.is_empty() {
        md.push_str("No universe attached to the study.\n\n");
    } else {
        for (name, assets) in &b.universes {
            let list = if assets.is_empty() { "no dataset".to_string() } else { assets.join(", ") };
            md.push_str(&format!("- **{}**: {list}\n", name.trim()));
        }
        md.push('\n');
    }
    md.push_str("## Results\n\n");
    let mut items: Vec<Item> = Vec::new();
    for r in b.runs.iter().filter(|r| r.status == "done") {
        match r.group_id {
            Some(g) => match items.iter_mut().find(|i| matches!(i, Item::Group(x, _) if *x == g)) {
                Some(Item::Group(_, rs)) => rs.push(r),
                _ => items.push(Item::Group(g, vec![r])),
            },
            None => items.push(Item::Run(r)),
        }
    }
    if items.is_empty() {
        md.push_str("No finished run yet.\n\n");
    }
    for (n, item) in items.iter().enumerate() {
        match item {
            Item::Run(r) => {
                let action = actions::find(&r.action_id);
                md.push_str(&format!("### {}. {}{}\n\n", n + 1, actions::label_of(&r.action_id), on(&r.datasets)));
                let params = r.params_text.clone().unwrap_or_else(|| params_line(action, &r.params));
                md.push_str(&format!("Parameters: {params}.\n\n"));
                if let Some(v) = r.result.pointer("/verdict/sentence").and_then(Value::as_str) {
                    // A run stored before the counts agreed keeps its old sentence: fix it on the way out.
                    md.push_str(&format!("Verdict: {}\n\n", super::texts::singular_counts(v)));
                }
                let lines = action.map(|a| figures(a, &r.result)).unwrap_or_default();
                if lines.is_empty() {
                    md.push_str("No key figure in the stored result.\n\n");
                } else {
                    md.push_str(&lines.join("\n"));
                    md.push_str("\n\n");
                }
                md.push_str(&format!("Source: {}\n\n", Cite { kind: CiteKind::Run, id: r.id }.tag()));
            }
            Item::Group(g, rs) => {
                let first = rs[0];
                let action = actions::find(&first.action_id);
                md.push_str(&format!(
                    "### {}. {} on {}\n\n",
                    n + 1,
                    actions::label_of(&first.action_id),
                    crate::lab::texts::count(rs.len(), "asset", "assets")
                ));
                let params = first.params_text.clone().unwrap_or_else(|| params_line(action, &first.params));
                md.push_str(&format!("Parameters: {params}.\n\n"));
                if let Some(a) = action {
                    let keys: Vec<&view::Metric> = a.view.metrics.iter().filter(|m| m.key).collect();
                    let head: Vec<String> = std::iter::once("Asset".to_string())
                        .chain(keys.iter().map(|m| cell(&view::fill_label(m.label, m.label_args, &first.result))))
                        .collect();
                    md.push_str(&format!("| {} |\n", head.join(" | ")));
                    md.push_str(&format!("|{}\n", "---|".repeat(head.len())));
                    for r in rs {
                        let mut row = vec![cell(&r.datasets.join(", "))];
                        for m in &keys {
                            let v = view::resolve(&r.result, m.path).cloned().unwrap_or(Value::Null);
                            row.push(cell(&figure(&v, m, &r.result)));
                        }
                        md.push_str(&format!("| {} |\n", row.join(" | ")));
                    }
                    md.push('\n');
                }
                md.push_str(&format!("Source: {}\n\n", Cite { kind: CiteKind::Group, id: *g }.tag()));
            }
        }
    }
    let failed: Vec<&RunInput> = b.runs.iter().filter(|r| r.status == "error").collect();
    if !failed.is_empty() {
        md.push_str("## Failed runs\n\n");
        for r in failed {
            let why = r.error.as_deref().map(|e| crate::agent::truncate(&one_line(e), 160)).unwrap_or_else(|| "no reason recorded".into());
            md.push_str(&format!("- {}{}: {why}\n", actions::label_of(&r.action_id), on(&r.datasets)));
        }
        md.push('\n');
    }
    if !b.code_runs.is_empty() {
        md.push_str("## Code runs\n\n");
        for c in &b.code_runs {
            let script = c.script.as_deref().unwrap_or("script");
            md.push_str(&format!("### {script}\n\n"));
            let ended = if c.timed_out {
                "stopped at its timeout".to_string()
            } else {
                match c.exit_code {
                    Some(0) => "exited normally".to_string(),
                    Some(code) => format!("exited with code {code}"),
                    None => format!("ended {}", c.status),
                }
            };
            let mut line = format!("The script {ended}.");
            if !c.outputs.is_empty() {
                line.push_str(&format!(" Files: {}.", c.outputs.join(", ")));
            }
            if !c.tables.is_empty() {
                line.push_str(&format!(" Tables: {}.", c.tables.join(", ")));
            }
            md.push_str(&format!("{line} Source: {}\n\n", Cite { kind: CiteKind::Run, id: c.id }.tag()));
        }
    }
    md.push_str("## Tables\n\n");
    if b.tables.is_empty() {
        md.push_str("No table.\n\n");
    } else {
        for t in &b.tables {
            let cite = Cite { kind: CiteKind::Table, id: t.id }.tag();
            md.push_str(&format!("- {}: {} {cite}\n", t.title.trim(), crate::lab::texts::count(t.rows, "row", "rows")));
        }
        md.push('\n');
    }
    md.push_str("## Pieces\n\n");
    if b.pieces.is_empty() {
        md.push_str("No piece.\n");
    } else {
        for p in &b.pieces {
            let cite = Cite { kind: CiteKind::Piece, id: p.id }.tag();
            match &p.source_url {
                Some(u) => md.push_str(&format!("- `{}` ({u}) {cite}\n", p.name)),
                None => md.push_str(&format!("- `{}` {cite}\n", p.name)),
            }
        }
    }
    md.trim_end().to_string() + "\n"
}

/// A built report with a summary put right under its title (the first `# ` line), or at the
/// top when it has none.
pub fn with_summary(md: &str, summary: &str) -> String {
    let summary = summary.trim();
    let mut lines = md.lines();
    match md.lines().next() {
        Some(first) if first.starts_with("# ") => {
            lines.next();
            let rest: Vec<&str> = lines.collect();
            format!("{first}\n\n## Summary\n\n{summary}\n\n{}", rest.join("\n").trim_start())
        }
        _ => format!("## Summary\n\n{summary}\n\n{md}"),
    }
}

/// A code run's own files that only repeat its section: the script, stdout and stderr (named
/// `<run>-script.py` since round 8, plainly before).
pub fn is_code_noise(name: &str) -> bool {
    ["script.py", "stdout.txt", "stderr.txt"].iter().any(|n| name == *n || name.ends_with(&format!("-{n}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const A: &str = "11111111-1111-4111-8111-111111111111";
    const B: &str = "22222222-2222-4222-8222-222222222222";

    #[test]
    fn citations_are_numbered_by_first_appearance() {
        let md = format!("x [run:{A}] y [piece:{B}] z [run:{A}] [run:nope] [table:{B}]");
        let c = citations(&md);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], Cite { kind: CiteKind::Run, id: A.parse().unwrap() });
        assert_eq!(c[2].kind, CiteKind::Table);
        let labels = vec!["Run single".to_string(), "notes.md".to_string(), "Table Results".to_string()];
        let out = footnoted_md(&md, &labels);
        assert!(out.starts_with("x [^1] y [^2] z [^1] [run:nope] [^3]"), "{out}");
        assert!(out.ends_with("[^1]: Run single\n[^2]: notes.md\n[^3]: Table Results\n"), "{out}");
        assert_eq!(footnoted_md("no cites", &[]), "no cites");
    }

    #[test]
    fn plain_text_drops_the_markup() {
        let md = format!(
            "# Title\n\nA **bold** [link](https://x.y) and `code` [run:{A}].\n\n## Part\n\n- one\n- two\n\n| Metric | Value |\n|---|---:|\n| sharpe | 1.2 [run:{A}] |\n"
        );
        let t = plain_text(&md, &["Run single on BTCUSDT 1h".to_string()]);
        assert!(t.starts_with("TITLE\n\nA bold link and code [1].\n\nPart\n\n- one\n- two\n\nMetric    Value\nsharpe    1.2 [1]"), "{t}");
        assert!(t.ends_with("Sources\n[1] Run single on BTCUSDT 1h\n"), "{t}");
        assert!(!t.contains("**") && !t.contains('|') && !t.contains('#'));
    }

    #[test]
    fn the_report_model_follows_the_headings() {
        let md = format!("Intro.\n\n# My study\n\n## Runs\n\n### 1. single\n\n| Metric | Value |\n|---|---:|\n| a\\|b | 2 [piece:{B}] |\n\n- x\n");
        let r = to_report(&md, "Fallback", &["notes.md".to_string()], Vec::new());
        assert_eq!(r.title, "My study");
        let heads: Vec<(&str, u8)> = r.sections.iter().map(|s| (s.heading.as_str(), s.level)).collect();
        assert_eq!(heads, vec![("", 2), ("Runs", 2), ("1. single", 3), ("Sources", 2)]);
        match &r.sections[2].blocks[0] {
            Block::Table(t) => {
                assert_eq!(t.headers, vec!["Metric", "Value"]);
                assert_eq!(t.rows[0][0].text, "a|b");
                assert_eq!(t.rows[0][1].text, "2 [1]");
            }
            _ => panic!("a table"),
        }
        match &r.sections[3].blocks[0] {
            Block::Bullets(b) => assert_eq!(b, &vec!["[1] notes.md".to_string()]),
            _ => panic!("the sources"),
        }
        assert_eq!(to_report("text", "Fallback", &[], Vec::new()).title, "Fallback");
    }

    #[test]
    fn metrics_are_the_stored_scalars_only() {
        let v = json!({ "ticker": "BTC", "result": { "sharpe": 1.234567891, "n": 120, "series": [1, 2], "deep": { "a": { "b": { "c": 1 } } } }, "tail": { "var": -0.0123456789 } });
        let m = scalar_metrics(&v);
        assert_eq!(
            m,
            vec![
                ("result.n".to_string(), "120".to_string()),
                ("result.sharpe".to_string(), "1.23457".to_string()),
                ("tail.var".to_string(), "-0.0123457".to_string()),
            ]
        );
        assert_eq!(fmt_metric(&json!(12345.678)), Some("12345.7".to_string()));
        assert_eq!(fmt_metric(&json!(0.5)), Some("0.5".to_string()));
        assert_eq!(fmt_metric(&json!("1.0")), None);
    }

    #[test]
    fn the_default_report_prints_key_figures_with_one_citation_per_section() {
        const C: &str = "33333333-3333-4333-8333-333333333333";
        const D: &str = "44444444-4444-4444-8444-444444444444";
        const G: &str = "55555555-5555-4555-8555-555555555555";
        let run = |id: &str, action: &str, status: &str, group: Option<&str>, ds: &str, result: Value| RunInput {
            id: id.parse().unwrap(),
            action_id: action.into(),
            status: status.into(),
            error: (status == "error").then(|| "dataset has too few bars in the selected range to analyze".to_string()),
            group_id: group.map(|g| g.parse().unwrap()),
            datasets: vec![ds.into()],
            params: json!({ "confidence": 95, "from": "2024-01-01T00:00:00Z" }),
            params_text: None,
            result,
        };
        let single = json!({ "result": { "hv_annual": 0.5123, "max_drawdown": 0.3, "var_hist": 0.04, "cvar": 0.06, "mean_return": 0.001, "periods": 100 }, "tail": { "var_cornish_fisher": 0.05 } });
        let b = BuildInput {
            title: "Vol".into(),
            question: "Is it mean reverting?".into(),
            context: String::new(),
            universes: vec![("Majors".into(), vec!["BTCUSDT 1h (binance)".into()])],
            runs: vec![
                run(A, "single", "done", None, "BTCUSDT 1h", single.clone()),
                run(C, "single", "done", Some(G), "ETHUSDT 1h", single.clone()),
                run(D, "single", "done", Some(G), "SOLUSDT 1h", single),
                run(B, "volatility", "error", None, "XRPUSDT 1h", Value::Null),
            ],
            code_runs: vec![CodeInput {
                id: C.parse().unwrap(),
                status: "done".into(),
                script: Some("3333aaaa-script.py".into()),
                exit_code: Some(0),
                timed_out: false,
                outputs: vec!["3333aaaa-out_chart.png".into()],
                tables: vec!["out results".into()],
            }],
            tables: vec![TableInput { id: B.parse().unwrap(), title: "Results".into(), rows: 3 }],
            pieces: vec![PieceInput { id: B.parse().unwrap(), name: "paper.pdf".into(), source_url: Some("https://example.com/p.pdf".into()) }],
        };
        let md = build_markdown(&b);
        // A single run: its action's label, the figures by format, one citation.
        assert!(md.contains("### 1. Risk of one asset on BTCUSDT 1h"), "{md}");
        assert!(md.contains("- Annual volatility: 51.23%"), "{md}");
        assert!(md.contains("- Mean return per period: +0.100%"), "{md}");
        assert!(md.contains(&format!("Source: [run:{A}]")), "{md}");
        // Only the parameters that differ from the defaults.
        assert!(md.contains("Parameters: `from = 2024-01-01T00:00:00Z`."), "{md}");
        // A batch: one comparison table, one group citation.
        assert!(md.contains("### 2. Risk of one asset on 2 assets"), "{md}");
        assert!(md.contains("| Asset | Annual volatility |"), "{md}");
        assert!(md.contains("| ETHUSDT 1h | 51.23% |"), "{md}");
        assert!(md.contains(&format!("Source: [group:{G}]")), "{md}");
        // Failed runs in one list, code runs summarised.
        assert!(md.contains("## Failed runs\n\n- Volatility on XRPUSDT 1h: dataset has too few bars"), "{md}");
        assert!(md.contains("### 3333aaaa-script.py\n\nThe script exited normally. Files: 3333aaaa-out_chart.png. Tables: out results."), "{md}");
        // The page keeps it as written: the Editor bridge round-trips it.
        assert_eq!(notes::doc_to_md(&notes::md_to_doc(&md)).trim_end(), md.trim_end());
        assert!(md.contains("## Question\n\nIs it mean reverting?"));
        assert!(!md.contains("## Context"));
        assert!(md.contains(&format!("- Results: 3 rows [table:{B}]")));
        assert!(md.contains(&format!("- `paper.pdf` (https://example.com/p.pdf) [piece:{B}]")));
        // run A, group G, code run C, table B, piece B.
        assert_eq!(citations(&md).len(), 5);
        assert!(citations(&md).iter().any(|c| c.kind == CiteKind::Group));
        assert!(is_code_noise("3333aaaa-stdout.txt") && is_code_noise("script.py") && !is_code_noise("out_chart.png"));
        // A drawdown is a loss: shown with its minus sign.
        assert!(md.contains("- Max drawdown: -30.00%"), "{md}");
    }

    #[test]
    fn a_section_reads_its_parameters_by_name_and_its_verdict() {
        let result = json!({
            "result": { "events": 40, "horizons": [] },
            "key": { "horizon": 5, "mean": 0.02, "hit_rate": 0.6, "base_mean": 0.005, "p_vs_base": 0.01, "n": 40 },
            "verdict": { "code": "above", "sentence": "Over 5 bars after the condition, the mean return was +2.00% against +0.50% for any bar (40 events, p = 0.010): above the baseline." },
        });
        let b = BuildInput {
            title: "T".into(),
            question: String::new(),
            context: String::new(),
            universes: vec![],
            runs: vec![RunInput {
                id: Uuid::nil(),
                action_id: "events".into(),
                status: "done".into(),
                error: None,
                group_id: None,
                datasets: vec!["AAPL 1d (yahoo)".into()],
                params: json!({ "condition.pct": 2 }),
                params_text: Some("Condition: Big down close, Move (%): 2 %".into()),
                result,
            }],
            code_runs: vec![],
            tables: vec![],
            pieces: vec![],
        };
        let md = build_markdown(&b);
        assert!(md.contains("Parameters: Condition: Big down close, Move (%): 2 %."), "{md}");
        assert!(md.contains("Verdict: Over 5 bars after the condition"), "{md}");
        assert!(md.contains("- Mean forward return, 5 bars: +2.00%"), "{md}");
        let with = with_summary(&md, "It holds [run:00000000-0000-0000-0000-000000000000].");
        assert!(with.starts_with("# T\n\n## Summary\n\nIt holds"), "{with}");
    }

    #[test]
    fn a_daily_result_prints_its_dates_without_a_time() {
        let scan = actions::find("signal_scan").unwrap();
        let result = |intraday: bool| json!({ "intraday": intraday, "horizons": [1], "summary": { "assets": 1, "last_hit": "2025-01-03T08:00:00Z", "fwd_1": 0.01 } });
        let daily = figures(scan, &result(false)).join("\n");
        assert!(daily.contains("- Last hit: 2025-01-03\n") || daily.ends_with("- Last hit: 2025-01-03"), "{daily}");
        assert!(!daily.contains("UTC"), "{daily}");
        let hourly = figures(scan, &result(true)).join("\n");
        assert!(hourly.contains("- Last hit: 2025-01-03 08:00 UTC"), "{hourly}");
        // A label counting one bar reads in the singular.
        assert!(daily.contains("- Mean forward return, 1 bar: +1.00%"), "{daily}");
    }
}
