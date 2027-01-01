//! The Lab's code sandbox: an optional service (`deploy/sandbox/`, compose profile `lab`)
//! that runs one Python script per request. Never inside `core`: core never gets the docker
//! socket and never starts a process for user code; it only sends a job over HTTP to the
//! service, on a network that has no route out.
//!
//! Core finds the service at [`ENV_URL`]. Unset, or a service that does not answer, means
//! "not running": every code route answers 409 with the host command that starts it, and the
//! rest of the Lab works. The package list the image is built with is a file the host's
//! compose bind-mounts into core at [`ENV_REQUIREMENTS`], the way `network.env` is.
//!
//! Inputs are passed in the request, never read by the sandbox: datasets as
//! `data/<ticker>_<timeframe>.csv`, tables as `tables/<title>.csv`, pieces as
//! `pieces/<name>`, and `inputs.json` listing them.

use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{ApiError, AppState};

/// Where core reaches the sandbox, e.g. `http://lab-sandbox:8000`.
pub const ENV_URL: &str = "OTW_LAB_SANDBOX_URL";
/// The sandbox's `requirements-extra.txt`, as mounted into core.
pub const ENV_REQUIREMENTS: &str = "OTW_LAB_SANDBOX_REQUIREMENTS";

/// The host command that builds the sandbox image (extra packages included) and starts it
/// with core attached to its network. Run from the folder holding `deploy/`.
pub const COMMAND: &str = "docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox && docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core";

/// Settings: a code run's timeout, and the cap on what it may write.
pub const TIMEOUT_KEY: &str = "lab_code_timeout_s";
pub const OUTPUT_MAX_KEY: &str = "lab_code_output_max_mb";
pub const DEFAULT_TIMEOUT_S: u64 = 120;
pub const MAX_TIMEOUT_S: u64 = 1800;
pub const DEFAULT_OUTPUT_MAX_MB: u64 = 50;

const HEALTH_TIMEOUT: Duration = Duration::from_secs(3);
/// Time on top of the script's own timeout for the transfer both ways.
const TRANSFER_MARGIN: Duration = Duration::from_secs(120);
/// Lines a package list may hold, and the longest line.
const MAX_PACKAGES: usize = 100;
const MAX_LINE: usize = 200;

/// The answer to a code route when the sandbox is not there.
pub fn not_running() -> ApiError {
    ApiError::conflict(&format!("the code sandbox is not running: start it on the host with `{COMMAND}`"))
}

// ── Where it is ──────────────────────────────────────────────────────────────

#[cfg(test)]
fn overrides() -> &'static std::sync::Mutex<std::collections::HashMap<String, String>> {
    static O: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, String>>> = std::sync::OnceLock::new();
    O.get_or_init(Default::default)
}

/// Tests point the sandbox of their own database at a test container, without touching the
/// process environment other tests read.
#[cfg(test)]
pub fn set_test_url(state: &AppState, url: &str) {
    let db = state.pool.connect_options().get_database().unwrap_or_default().to_string();
    overrides().lock().unwrap().insert(db, url.to_string());
}

/// The sandbox's base URL, when one is configured.
pub fn base_url(state: &AppState) -> Option<String> {
    #[cfg(test)]
    {
        let _ = ENV_URL;
        let db = state.pool.connect_options().get_database().unwrap_or_default().to_string();
        return overrides().lock().unwrap().get(&db).cloned();
    }
    #[cfg(not(test))]
    {
        let _ = state;
        std::env::var(ENV_URL).ok().map(|u| u.trim().trim_end_matches('/').to_string()).filter(|u| !u.is_empty())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Package {
    pub name: String,
    pub version: String,
}

/// What a running sandbox says about itself.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Health {
    #[serde(default)]
    pub packages: Vec<Package>,
    /// The packages its image was asked for (base and extra), by name.
    #[serde(default)]
    pub requested: Vec<String>,
    /// The extra lines its image was built with.
    #[serde(default)]
    pub extra: Vec<String>,
}

impl Health {
    /// The packages the image was asked for, with the version installed.
    pub fn requested_packages(&self) -> Vec<&Package> {
        let norm = |s: &str| s.to_ascii_lowercase().replace(['_', '.'], "-");
        self.requested
            .iter()
            .filter_map(|r| self.packages.iter().find(|p| norm(&p.name) == norm(r)))
            .collect()
    }
}

/// The sandbox's health, `None` when none is configured or it does not answer.
pub async fn health(state: &AppState) -> Option<(String, Health)> {
    let url = base_url(state)?;
    let answer = state.http.get(format!("{url}/health")).timeout(HEALTH_TIMEOUT).send().await.ok()?;
    if !answer.status().is_success() {
        return None;
    }
    let h: Health = answer.json().await.ok()?;
    Some((url, h))
}

// ── Package list ─────────────────────────────────────────────────────────────

const HEADER: &str = "# Lab code sandbox: extra Python packages, one per line (a name and an optional version\n\
# constraint, nothing else). Edited from the Lab or by hand; installed when the sandbox\n\
# image is built, so a change needs a rebuild.\n";

/// One line of the extra list, checked: a package name and an optional version constraint
/// (`pandas-ta`, `arch>=7`, `lightgbm==4.5.0`, `x>=1,<2`). No URL, no path, no option, no
/// extras, no marker. Answers the line as it will be written.
pub fn check_package(line: &str) -> Result<String, String> {
    let l = line.trim();
    if l.is_empty() {
        return Err("an empty package line".into());
    }
    if l.len() > MAX_LINE {
        return Err(format!("a package line is at most {MAX_LINE} characters"));
    }
    let bad = |why: &str| Err(format!("{l}: {why}; write a package name and an optional version, like arch>=7"));
    if l.starts_with('-') {
        return bad("options are not accepted");
    }
    if l.contains("://") || l.contains('/') || l.contains('\\') || l.contains('@') {
        return bad("URLs and paths are not accepted");
    }
    let name_end = l.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))).unwrap_or(l.len());
    let name = &l[..name_end];
    let valid_name = !name.is_empty()
        && name.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && name.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
    if !valid_name {
        return bad("not a package name");
    }
    let rest = l[name_end..].trim();
    if rest.is_empty() {
        return Ok(name.to_string());
    }
    let mut out = Vec::new();
    for clause in rest.split(',') {
        let c = clause.trim();
        let op = ["===", "==", "~=", "!=", ">=", "<=", ">", "<"].iter().find(|op| c.starts_with(**op));
        let Some(op) = op else { return bad("a version constraint starts with ==, >=, <=, ~=, !=, > or <") };
        let v = c[op.len()..].trim();
        let ok = !v.is_empty()
            && v.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '*' | '+' | '!' | '-' | '_'))
            && v.chars().next().is_some_and(|ch| ch.is_ascii_alphanumeric());
        if !ok {
            return bad("not a version");
        }
        out.push(format!("{op}{v}"));
    }
    Ok(format!("{name}{}", out.join(",")))
}

/// The normalized name of a checked line (for duplicates).
fn package_key(line: &str) -> String {
    let end = line.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))).unwrap_or(line.len());
    line[..end].to_ascii_lowercase().replace(['_', '.'], "-")
}

/// Check a whole list: every line valid, no name twice, at most [`MAX_PACKAGES`].
pub fn check_packages(lines: &[String]) -> Result<Vec<String>, String> {
    let checked: Vec<String> = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| check_package(l))
        .collect::<Result<_, _>>()?;
    if checked.len() > MAX_PACKAGES {
        return Err(format!("at most {MAX_PACKAGES} extra packages"));
    }
    let mut seen = std::collections::HashSet::new();
    for l in &checked {
        if !seen.insert(package_key(l)) {
            return Err(format!("{} is listed twice", package_key(l)));
        }
    }
    Ok(checked)
}

/// The lines of a requirements file: comments and blank lines skipped.
pub fn parse_extra_file(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_string).collect()
}

pub fn render_extra_file(lines: &[String]) -> String {
    let mut out = HEADER.to_string();
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    out
}

fn requirements_path() -> Option<String> {
    std::env::var(ENV_REQUIREMENTS).ok().map(|p| p.trim().to_string()).filter(|p| !p.is_empty())
}

/// The extra list as the host file has it; `None` when core has no such file.
pub fn read_extra() -> Option<Vec<String>> {
    let path = requirements_path()?;
    std::fs::read_to_string(path).ok().map(|t| parse_extra_file(&t))
}

/// Rewrite the host file. Refused when core has none mounted.
pub fn write_extra(lines: &[String]) -> Result<(), ApiError> {
    let Some(path) = requirements_path() else {
        return Err(ApiError::conflict(
            "the app cannot write the sandbox package list here: edit deploy/sandbox/requirements-extra.txt on the host, then rebuild",
        ));
    };
    std::fs::write(&path, render_extra_file(lines)).map_err(|e| {
        tracing::error!("writing {path}: {e}");
        ApiError::internal("could not write the sandbox package list")
    })
}

/// A list that differs from the one the image was built with (order and case aside).
pub fn differs(file: &[String], image: &[String]) -> bool {
    let norm = |v: &[String]| {
        let mut x: Vec<String> = v.iter().map(|l| l.trim().to_ascii_lowercase()).filter(|l| !l.is_empty()).collect();
        x.sort();
        x
    };
    norm(file) != norm(image)
}

// ── Inputs ───────────────────────────────────────────────────────────────────

/// One file of a job, under the job directory.
#[derive(Debug, Clone, PartialEq)]
pub struct JobFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// A name safe as one path segment: letters, digits, dot, dash, underscore; nothing that
/// starts with a dot; never empty.
pub fn safe_segment(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    while out.starts_with('.') {
        out.remove(0);
    }
    out.truncate(120);
    if out.is_empty() { "file".to_string() } else { out }
}

/// A CSV field, quoted when it has to be.
fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// A dataset's bars as CSV: `time,open,high,low,close,volume`, time in RFC3339, ascending.
pub fn bars_csv(bars: &[otw_store::histdata::Bar]) -> String {
    let mut out = String::from("time,open,high,low,close,volume\n");
    for b in bars {
        let t = b.ts.format(&time::format_description::well_known::Rfc3339).unwrap_or_default();
        out.push_str(&format!("{t},{},{},{},{},{}\n", b.open, b.high, b.low, b.close, b.volume));
    }
    out
}

/// A cell as CSV text: strings as they are, arrays joined by `;`, null as empty.
fn cell_text(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a.iter().map(|x| cell_text(Some(x))).collect::<Vec<_>>().join(";"),
        Some(other) => other.to_string(),
    }
}

/// A study table as CSV: a header of column names, then one line per row.
pub fn table_csv(data: &otw_store::databases::DatabaseData) -> String {
    let mut out = data.columns.iter().map(|c| csv_field(&c.name)).collect::<Vec<_>>().join(",");
    out.push('\n');
    for r in &data.rows {
        let line: Vec<String> = data.columns.iter().map(|c| csv_field(&cell_text(r.cells.get(c.id.to_string())))).collect();
        out.push_str(&line.join(","));
        out.push('\n');
    }
    out
}

/// One input, as `inputs.json` lists it.
#[derive(Debug, Clone, Serialize)]
pub struct InputEntry {
    pub kind: &'static str,
    pub id: Uuid,
    pub path: String,
    #[serde(flatten)]
    pub meta: Value,
}

/// Give every path a free name: a second `data/x.csv` becomes `data/x-2.csv`.
fn unique_path(dir: &str, name: &str, taken: &mut std::collections::HashSet<String>) -> String {
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    let mut n = 1;
    loop {
        let candidate = if n == 1 { format!("{dir}/{stem}{ext}") } else { format!("{dir}/{stem}-{n}{ext}") };
        if taken.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

/// What a job gets: datasets, tables and pieces as files, plus the manifest.
#[derive(Default)]
pub struct Inputs {
    files: Vec<JobFile>,
    entries: Vec<InputEntry>,
    taken: std::collections::HashSet<String>,
}

impl Inputs {
    pub fn dataset(&mut self, id: Uuid, ticker: &str, timeframe: &str, csv: String) {
        let path = unique_path("data", &format!("{}_{}.csv", safe_segment(ticker), safe_segment(timeframe)), &mut self.taken);
        self.entries.push(InputEntry {
            kind: "dataset",
            id,
            path: path.clone(),
            meta: json!({ "ticker": ticker, "timeframe": timeframe, "columns": ["time", "open", "high", "low", "close", "volume"] }),
        });
        self.files.push(JobFile { path, bytes: csv.into_bytes() });
    }

    pub fn table(&mut self, id: Uuid, title: &str, csv: String) {
        let path = unique_path("tables", &format!("{}.csv", safe_segment(title)), &mut self.taken);
        self.entries.push(InputEntry { kind: "table", id, path: path.clone(), meta: json!({ "title": title }) });
        self.files.push(JobFile { path, bytes: csv.into_bytes() });
    }

    pub fn piece(&mut self, id: Uuid, name: &str, mime: &str, bytes: Vec<u8>) {
        let path = unique_path("pieces", &safe_segment(name), &mut self.taken);
        self.entries.push(InputEntry { kind: "piece", id, path: path.clone(), meta: json!({ "name": name, "mime": mime }) });
        self.files.push(JobFile { path, bytes });
    }

    /// The files of the job, `inputs.json` last.
    pub fn into_files(self) -> Vec<JobFile> {
        let mut files = self.files;
        let manifest = json!({ "inputs": self.entries, "outputs": "write every file to keep under out/" });
        files.push(JobFile { path: "inputs.json".into(), bytes: serde_json::to_vec_pretty(&manifest).unwrap_or_default() });
        files
    }
}

// ── The job ──────────────────────────────────────────────────────────────────

/// A file the script wrote under `out/`.
#[derive(Debug, Clone)]
pub struct OutFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct JobResult {
    pub exit_code: Option<i64>,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: i64,
    pub files: Vec<OutFile>,
    /// Some output was over the cap and not sent back.
    pub truncated: bool,
}

#[derive(Deserialize)]
struct WireFile {
    path: String,
    data: String,
}

#[derive(Deserialize)]
struct WireResult {
    exit_code: Option<i64>,
    #[serde(default)]
    timed_out: bool,
    #[serde(default)]
    stdout: String,
    #[serde(default)]
    stderr: String,
    #[serde(default)]
    stdout_truncated: bool,
    #[serde(default)]
    stderr_truncated: bool,
    #[serde(default)]
    duration_ms: i64,
    #[serde(default)]
    files: Vec<WireFile>,
    #[serde(default)]
    truncated: bool,
}

/// The job's request body.
pub fn job_body(code: &str, files: &[JobFile], timeout_s: u64, output_max_bytes: u64) -> Value {
    let b64 = base64::engine::general_purpose::STANDARD;
    json!({
        "code": code,
        "files": files.iter().map(|f| json!({ "path": f.path, "data": b64.encode(&f.bytes) })).collect::<Vec<_>>(),
        "timeout_s": timeout_s,
        "output_max_bytes": output_max_bytes,
    })
}

/// Send the job and wait for it. An unreachable sandbox is [`not_running`].
pub async fn run(state: &AppState, url: &str, body: &Value, timeout_s: u64) -> Result<JobResult, ApiError> {
    // The guard that refuses the sandbox's own requests learns its current address first.
    super::sandbox_guard::SandboxPeers::global().refresh().await;
    let answer = state
        .http
        .post(format!("{url}/run"))
        .json(body)
        .timeout(Duration::from_secs(timeout_s) + TRANSFER_MARGIN)
        .send()
        .await
        .map_err(|e| {
            if e.is_connect() {
                not_running()
            } else {
                ApiError::bad_gateway(&format!("the code sandbox did not answer: {}", if e.is_timeout() { "timed out" } else { "request failed" }))
            }
        })?;
    let status = answer.status();
    let text = answer.text().await.map_err(|_| ApiError::bad_gateway("the code sandbox answer could not be read"))?;
    if !status.is_success() {
        let msg = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("error").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(ApiError::bad_gateway(&format!("the code sandbox refused the job: {msg}")));
    }
    let w: WireResult = serde_json::from_str(&text).map_err(|_| ApiError::bad_gateway("the code sandbox answered something unexpected"))?;
    let b64 = base64::engine::general_purpose::STANDARD;
    let mut files = Vec::new();
    for f in w.files {
        let bytes = b64.decode(f.data.as_bytes()).map_err(|_| ApiError::bad_gateway("the code sandbox sent a file that is not base64"))?;
        files.push(OutFile { path: f.path, bytes });
    }
    Ok(JobResult {
        exit_code: w.exit_code,
        timed_out: w.timed_out,
        stdout: w.stdout,
        stderr: w.stderr,
        duration_ms: w.duration_ms,
        files,
        truncated: w.truncated || w.stdout_truncated || w.stderr_truncated,
    })
}

// ── Outputs ──────────────────────────────────────────────────────────────────

/// A CSV the script wrote, read as a table: its header, and the column types (`number` when
/// every non empty value of the column parses as one, `text` otherwise). `None` when it is
/// not a CSV with a header.
pub struct CsvTable {
    pub columns: Vec<(String, &'static str)>,
    pub rows: Vec<Vec<String>>,
}

pub fn read_csv(bytes: &[u8]) -> Option<CsvTable> {
    let mut r = csv::ReaderBuilder::new().has_headers(true).flexible(true).from_reader(bytes);
    let headers: Vec<String> = r.headers().ok()?.iter().map(|h| h.trim().to_string()).collect();
    if headers.is_empty() || headers.iter().all(|h| h.is_empty()) {
        return None;
    }
    let mut rows = Vec::new();
    for rec in r.records() {
        let rec = rec.ok()?;
        rows.push((0..headers.len()).map(|i| rec.get(i).unwrap_or("").to_string()).collect::<Vec<_>>());
    }
    let columns = headers
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let numeric = rows.iter().map(|r| r[i].trim()).filter(|v| !v.is_empty()).all(|v| v.parse::<f64>().is_ok_and(f64::is_finite))
                && rows.iter().any(|r| !r[i].trim().is_empty());
            let name = if h.is_empty() { format!("column {}", i + 1) } else { h.clone() };
            (name, if numeric { "number" } else { "text" })
        })
        .collect();
    Some(CsvTable { columns, rows })
}

/// A text cut to `cap` characters, and whether it was cut.
pub fn cap_text(s: &str, cap: usize) -> (String, bool) {
    if s.chars().count() <= cap {
        (s.to_string(), false)
    } else {
        (s.chars().take(cap).collect(), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_lines_are_a_name_and_a_version_only() {
        assert_eq!(check_package("arch").unwrap(), "arch");
        assert_eq!(check_package("  pandas-ta >= 0.3 ").unwrap(), "pandas-ta>=0.3");
        assert_eq!(check_package("lightgbm==4.5.0").unwrap(), "lightgbm==4.5.0");
        assert_eq!(check_package("x>=1, <2").unwrap(), "x>=1,<2");
        assert_eq!(check_package("ruptures~=1.1.9").unwrap(), "ruptures~=1.1.9");
        for bad in [
            "-r other.txt",
            "--index-url https://evil",
            "git+https://github.com/x/y",
            "https://example.com/p.whl",
            "./local",
            "/abs/path",
            "pkg @ https://x/y.whl",
            "pkg[extra]",
            "pkg; python_version<'3.9'",
            "pkg>=",
            "pkg==1.0 --hash=sha256:x",
            "pkg 1.0",
            "-e .",
            "",
            "_x",
        ] {
            assert!(check_package(bad).is_err(), "{bad} should be refused");
        }
        assert!(check_package(&"a".repeat(201)).is_err());
        let e = check_packages(&["arch".into(), "Arch>=7".into()]).unwrap_err();
        assert!(e.contains("twice"), "{e}");
        let many: Vec<String> = (0..101).map(|i| format!("p{i}")).collect();
        assert!(check_packages(&many).is_err());
        assert_eq!(check_packages(&["arch".into(), " ".into(), "ta".into()]).unwrap(), ["arch", "ta"]);
    }

    #[test]
    fn the_extra_file_round_trips_and_detects_a_change() {
        let file = render_extra_file(&["arch>=7".into(), "ta".into()]);
        assert!(file.starts_with("# Lab code sandbox"));
        assert_eq!(parse_extra_file(&file), ["arch>=7", "ta"]);
        assert!(!differs(&["ta".into(), "arch>=7".into()], &["arch>=7".into(), "ta".into()]));
        assert!(differs(&["ta".into()], &[]));
        assert!(!differs(&[], &[]));
    }

    #[test]
    fn inputs_become_files_and_a_manifest() {
        let bar = |d: i64, c: f64| otw_store::histdata::Bar {
            ts: time::OffsetDateTime::from_unix_timestamp(1_700_000_000 + d * 86_400).unwrap(),
            open: c,
            high: c + 1.0,
            low: c - 1.0,
            close: c,
            volume: 10.0,
            adj_open: None,
            adj_high: None,
            adj_low: None,
            adj_close: None,
        };
        let csv = bars_csv(&[bar(0, 100.0), bar(1, 101.5)]);
        assert_eq!(csv, "time,open,high,low,close,volume\n2023-11-14T22:13:20Z,100,101,99,100,10\n2023-11-15T22:13:20Z,101.5,102.5,100.5,101.5,10\n");

        let doc = Uuid::new_v4();
        let col = |name: &str, kind: &str| otw_store::databases::Column {
            id: Uuid::new_v4(),
            document_id: doc,
            name: name.into(),
            kind: kind.into(),
            options: json!({}),
            position: 0.0,
        };
        let (a, b) = (col("asset", "text"), col("sharpe, ann.", "number"));
        let data = otw_store::databases::DatabaseData {
            rows: vec![otw_store::databases::Row {
                id: Uuid::new_v4(),
                document_id: doc,
                cells: json!({ a.id.to_string(): "BTC \"spot\"", b.id.to_string(): 1.25 }),
                position: 0.0,
                updated_at: time::OffsetDateTime::UNIX_EPOCH,
            }],
            columns: vec![a, b],
        };
        assert_eq!(table_csv(&data), "asset,\"sharpe, ann.\"\n\"BTC \"\"spot\"\"\",1.25\n");

        let mut inputs = Inputs::default();
        let (d1, d2, t, p) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        inputs.dataset(d1, "BTC/USDT", "1d", csv.clone());
        inputs.dataset(d2, "BTC/USDT", "1d", csv);
        inputs.table(t, "Results: top 10", table_csv(&data));
        inputs.piece(p, "../../etc/passwd", "text/plain", b"x".to_vec());
        let files = inputs.into_files();
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["data/BTC_USDT_1d.csv", "data/BTC_USDT_1d-2.csv", "tables/Results__top_10.csv", "pieces/_.._etc_passwd", "inputs.json"]);
        let manifest: Value = serde_json::from_slice(&files[4].bytes).unwrap();
        assert_eq!(manifest["inputs"][0]["kind"], "dataset");
        assert_eq!(manifest["inputs"][0]["ticker"], "BTC/USDT");
        assert_eq!(manifest["inputs"][2]["path"], "tables/Results__top_10.csv");
        assert_eq!(manifest["inputs"][3]["id"], json!(p));
        let body = job_body("print(1)", &files, 60, 1024);
        assert_eq!(body["files"][4]["path"], "inputs.json");
        assert_eq!(body["timeout_s"], 60);
        let decoded = base64::engine::general_purpose::STANDARD.decode(body["files"][0]["data"].as_str().unwrap()).unwrap();
        assert_eq!(decoded, files[0].bytes);
    }

    #[test]
    fn a_csv_output_reads_as_typed_columns() {
        let t = read_csv(b"asset,sharpe,note\nBTC,1.2,ok\nETH,,\"a, b\"\n").unwrap();
        assert_eq!(t.columns, [("asset".to_string(), "text"), ("sharpe".to_string(), "number"), ("note".to_string(), "text")]);
        assert_eq!(t.rows[1], ["ETH", "", "a, b"]);
        assert!(read_csv(b"").is_none());
        assert_eq!(cap_text("abcdef", 3), ("abc".to_string(), true));
    }
}
