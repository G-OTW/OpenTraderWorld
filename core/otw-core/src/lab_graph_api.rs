//! Lab API, the graph of a study: what ran, what each run started, produced and read.
//!
//! - `GET                /api/lab/studies/{id}/graph`        `{nodes, edges, truncated}`
//!
//! Computed on every read from the rows that already say it: the runs (`parent_run_id`, and
//! `lab_agent_runs.role` for an agent or a sub-agent), the links and pieces (`run_id`), the
//! study's tables and report page, and the agent events that record a read. Nothing is
//! stored: there is no second source of truth to keep in step.
//!
//! A node id is `<type>:<uuid>`, unique in the graph. `ref` names what the page opens; `url`
//! is set only for an object another module opens (a linked object, a table, a dataset, the
//! report page). An object no run is known for hangs off the study node.

use std::collections::{HashMap, HashSet};

use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

use otw_store::lab::{self as store, GraphRun};

use crate::lab::links;
use crate::{ApiError, AppState};

/// The most nodes a graph answers: the newest ones, the study node always kept.
pub(crate) const MAX_NODES: usize = 1000;

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/lab/studies/{id}/graph", get(graph))
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct NodeRef {
    pub kind: &'static str,
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Node {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub label: String,
    pub status: Option<String>,
    #[serde(serialize_with = "rfc3339")]
    pub at: OffsetDateTime,
    #[serde(rename = "ref")]
    pub target: NodeRef,
    pub url: Option<String>,
    pub temporary: bool,
    pub broken: bool,
    /// The column it is drawn in: `input` (datasets, consulted objects, web sources), `study`,
    /// `run` (runs started from the study: by hand, the main agent, code), `subrun`
    /// (sub-agents, runs an agent started), `output` (tables, pieces, created objects),
    /// `report`.
    pub lane: &'static str,
}

fn rfc3339<S: serde::Serializer>(t: &OffsetDateTime, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&t.format(&Rfc3339).unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash)]
pub(crate) struct Edge {
    pub from: String,
    pub to: String,
    pub kind: &'static str,
}

/// Nodes and edges as they are collected, before the cap.
#[derive(Default)]
struct Builder {
    nodes: Vec<Node>,
    seen: HashSet<String>,
    edges: Vec<Edge>,
    edge_seen: HashSet<Edge>,
}

impl Builder {
    fn node(&mut self, n: Node) {
        if self.seen.insert(n.id.clone()) {
            self.nodes.push(n);
        }
    }

    fn edge(&mut self, from: &str, to: &str, kind: &'static str) {
        let e = Edge { from: from.to_string(), to: to.to_string(), kind };
        if from != to && self.edge_seen.insert(e.clone()) {
            self.edges.push(e);
        }
    }

    fn has(&self, id: &str) -> bool {
        self.seen.contains(id)
    }
}

/// The node type of a run: an agent run, a sub-agent, a code run or an action run.
fn run_type(r: &GraphRun) -> &'static str {
    match (r.action_id.as_str(), r.role.as_deref()) {
        (_, Some("subagent")) => "subagent",
        (_, Some(_)) => "agent_run",
        (otw_store::lab_agent::AGENT_ACTION, None) => "agent_run",
        ("code", _) => "code_run",
        _ => "action_run",
    }
}

/// The lane of a run: one started by an agent or a sub-agent, and a sub-agent itself, is a
/// sub-run; anything else started from the study is a run.
fn lane_of(kind: &str, parent: Option<&'static str>) -> &'static str {
    match (kind, parent) {
        ("subagent", _) => "subrun",
        (_, Some("agent_run" | "subagent")) => "subrun",
        _ => "run",
    }
}

fn run_node_id(runs: &HashMap<Uuid, &'static str>, id: Uuid) -> Option<String> {
    runs.get(&id).map(|t| format!("{t}:{id}"))
}

/// The host part of a URL, the URL itself when it has none.
fn host_of(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| url.to_string())
}

/// What a dataset is called: its label, else `TICKER timeframe (provider)`.
fn dataset_label(d: &store::DatasetRef) -> String {
    match d.label.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => l.to_string(),
        None => format!("{} {} ({})", d.ticker, d.timeframe, d.provider),
    }
}

/// Keep the newest [`MAX_NODES`] nodes (the study node always), drop the edges that lost an
/// end, order the nodes by `at`. `true` when something was cut.
pub(crate) fn finish(mut nodes: Vec<Node>, edges: Vec<Edge>, study_node: &str) -> (Vec<Node>, Vec<Edge>, bool) {
    nodes.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    let truncated = nodes.len() > MAX_NODES;
    if truncated {
        let study = nodes.iter().position(|n| n.id == study_node).map(|i| nodes.remove(i));
        let keep_others = MAX_NODES - usize::from(study.is_some());
        let cut = nodes.len().saturating_sub(keep_others);
        nodes.drain(..cut);
        if let Some(s) = study {
            nodes.insert(0, s);
        }
    }
    let kept: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let edges = edges.into_iter().filter(|e| kept.contains(e.from.as_str()) && kept.contains(e.to.as_str())).collect();
    (nodes, edges, truncated)
}

async fn graph(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let study = store::get_study(&state.pool, id).await?.ok_or_else(|| ApiError::not_found("study not found"))?;
    Ok(Json(build(&state, &study).await?))
}

/// The graph of `study` as the route answers it.
pub(crate) async fn build(state: &AppState, study: &store::Study) -> Result<Value, ApiError> {
    let pool = &state.pool;
    let mut b = Builder::default();
    let study_node = format!("study:{}", study.id);
    b.node(Node {
        id: study_node.clone(),
        kind: "study",
        label: study.title.clone(),
        status: Some(study.status.clone()),
        at: study.created_at,
        target: NodeRef { kind: "study", id: study.id.to_string() },
        url: None,
        temporary: false,
        broken: false,
        lane: "study",
    });

    // Runs, then who started each.
    let runs = store::graph_runs(pool, study.id).await?;
    let types: HashMap<Uuid, &'static str> = runs.iter().map(|r| (r.id, run_type(r))).collect();
    let all_datasets: Vec<Uuid> = {
        let mut v: Vec<Uuid> = runs.iter().flat_map(|r| r.dataset_ids.iter().copied()).collect();
        v.sort();
        v.dedup();
        v
    };
    let datasets = store::datasets_by_ids(pool, &all_datasets).await?;
    let dataset_kind = links::find("histdata", "dataset");
    let ticker_of = |id: &Uuid| datasets.iter().find(|d| d.id == *id).map(|d| format!("{} {}", d.ticker, d.timeframe));
    for r in &runs {
        let kind = types[&r.id];
        let label = match kind {
            "agent_run" => r.goal.clone().unwrap_or_else(|| "agent".to_string()),
            "subagent" => r
                .task
                .as_ref()
                .and_then(|t| t.get("title"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| r.goal.clone())
                .unwrap_or_else(|| "sub-agent".to_string()),
            _ => {
                let tickers: Vec<String> = r.dataset_ids.iter().filter_map(ticker_of).collect();
                if tickers.is_empty() { r.action_id.clone() } else { format!("{} {}", r.action_id, tickers.join(", ")) }
            }
        };
        let ref_kind = if matches!(kind, "agent_run" | "subagent") { "agent_run" } else { "run" };
        b.node(Node {
            id: format!("{kind}:{}", r.id),
            kind,
            label,
            status: Some(r.status.clone()),
            at: r.started_at,
            target: NodeRef { kind: ref_kind, id: r.id.to_string() },
            url: None,
            temporary: false,
            broken: false,
            lane: lane_of(kind, r.parent_run_id.and_then(|p| types.get(&p)).copied()),
        });
    }
    for r in &runs {
        let me = format!("{}:{}", types[&r.id], r.id);
        let parent = r.parent_run_id.and_then(|p| run_node_id(&types, p)).unwrap_or_else(|| study_node.clone());
        b.edge(&parent, &me, "spawned");
        for ds in &r.dataset_ids {
            let node = format!("dataset:{ds}");
            if !b.has(&node) {
                let found = datasets.iter().find(|d| d.id == *ds);
                b.node(Node {
                    id: node.clone(),
                    kind: "dataset",
                    label: found.map(dataset_label).unwrap_or_else(|| ds.to_string()),
                    status: None,
                    at: r.started_at,
                    target: NodeRef { kind: "dataset", id: ds.to_string() },
                    url: dataset_kind.and_then(|k| k.url(&ds.to_string())),
                    temporary: false,
                    broken: found.is_none(),
                    lane: "input",
                });
            }
            b.edge(&me, &node, "used");
        }
    }
    let author = |run: Option<Uuid>| run.and_then(|r| run_node_id(&types, r)).unwrap_or_else(|| study_node.clone());

    // Tables: the Editor databases in the study's folder, with the run their link names.
    let tables = match study.editor_folder_id {
        Some(folder) if store::editor_folder_exists(pool, folder).await? => store::tables_in(pool, folder).await?,
        _ => Vec::new(),
    };
    let study_links = store::list_links(pool, study.id, None, None).await?;
    let mut table_ids: HashSet<String> = HashSet::new();
    for t in &tables {
        let tid = t.id.to_string();
        let link = study_links.iter().find(|l| l.module == "editor" && l.kind == "database" && l.object_id == tid);
        let node = format!("table:{}", t.id);
        b.node(Node {
            id: node.clone(),
            kind: "table",
            label: t.title.clone(),
            status: None,
            at: link.map_or(t.updated_at, |l| l.created_at),
            target: NodeRef { kind: "table", id: tid.clone() },
            url: Some(format!("/editor?doc={}", t.id)),
            temporary: link.is_some_and(|l| l.temporary),
            broken: false,
            lane: "output",
        });
        b.edge(&author(link.and_then(|l| l.run_id)), &node, "produced");
        table_ids.insert(tid);
    }

    // Linked objects: one node per link, as its module reads it now. A table already drawn
    // is not drawn twice; a linked dataset is the dataset node.
    for l in &study_links {
        if l.module == "editor" && l.kind == "database" && table_ids.contains(&l.object_id) {
            continue;
        }
        let resolved = links::resolve(state, l).await?;
        let broken = resolved["broken"].as_bool().unwrap_or(true);
        let label = resolved["label"].as_str().unwrap_or(&l.label).to_string();
        let url = resolved["url"].as_str().map(str::to_string);
        let from = author(l.run_id);
        if l.module == "histdata" && l.kind == "dataset" {
            let node = format!("dataset:{}", l.object_id.trim());
            if !b.has(&node) {
                b.node(Node {
                    id: node.clone(),
                    kind: "dataset",
                    label,
                    status: None,
                    at: l.created_at,
                    target: NodeRef { kind: "dataset", id: l.object_id.trim().to_string() },
                    url,
                    temporary: false,
                    broken,
                    lane: "input",
                });
            }
            b.edge(&from, &node, "used");
            continue;
        }
        let node = format!("object:{}", l.id);
        b.node(Node {
            id: node.clone(),
            kind: "object",
            label,
            status: None,
            at: l.created_at,
            target: NodeRef { kind: "link", id: l.id.to_string() },
            url,
            temporary: l.temporary,
            broken,
            lane: if l.temporary { "output" } else { "input" },
        });
        // What the study created is produced; what it only consulted is used.
        b.edge(&from, &node, if l.temporary { "produced" } else { "used" });
    }

    // Pieces; a web piece also draws the source it came from.
    for p in store::list_pieces(pool, study.id).await? {
        let node = format!("piece:{}", p.id);
        b.node(Node {
            id: node.clone(),
            kind: "piece",
            label: p.name.clone(),
            status: None,
            at: p.created_at,
            target: NodeRef { kind: "piece", id: p.id.to_string() },
            url: None,
            temporary: false,
            broken: false,
            lane: "output",
        });
        b.edge(&author(p.run_id), &node, "produced");
        if let Some(src) = p.source_url.as_deref().filter(|_| p.kind == "web") {
            let web = format!("web_source:{}", p.id);
            b.node(Node {
                id: web.clone(),
                kind: "web_source",
                label: host_of(src),
                status: None,
                at: p.fetched_at.unwrap_or(p.created_at),
                target: NodeRef { kind: "piece", id: p.id.to_string() },
                url: Some(src.to_string()),
                temporary: false,
                broken: false,
                lane: "input",
            });
            b.edge(&web, &node, "produced");
        }
    }

    // What the agent events say: a run read a piece or a table, a run wrote the report.
    let events = store::graph_events(pool, study.id).await?;
    let mut report_author: Option<Uuid> = None;
    for (run, kind, data) in &events {
        let Some(me) = run_node_id(&types, *run) else { continue };
        if kind == "notes" {
            report_author = Some(*run);
            continue;
        }
        let input = &data["input"];
        let target = match data["name"].as_str() {
            Some("lab_piece_read") => input["piece_id"].as_str().map(|p| format!("piece:{}", p.trim())),
            Some("lab_table_read") => input["table_id"].as_str().map(|t| format!("table:{}", t.trim())),
            _ => None,
        };
        if let Some(t) = target.filter(|t| b.has(t)) {
            b.edge(&me, &t, "used");
        }
    }

    // The report page, when the study has one.
    let (_, report) = otw_store::lab_agent::pages(pool, study.id).await?;
    if let Some(doc_id) = report {
        let doc = otw_store::documents::get(pool, doc_id).await?;
        let node = format!("report:{doc_id}");
        b.node(Node {
            id: node.clone(),
            kind: "report",
            label: doc.as_ref().map_or_else(|| "Report".to_string(), |d| d.title.clone()),
            status: None,
            at: doc.as_ref().map_or(study.updated_at, |d| d.updated_at),
            target: NodeRef { kind: "report", id: doc_id.to_string() },
            url: Some(format!("/editor?doc={doc_id}")),
            temporary: false,
            broken: doc.is_none(),
            lane: "report",
        });
        b.edge(&author(report_author), &node, "produced");
    }

    let (nodes, edges, truncated) = finish(b.nodes, b.edges, &study_node);
    Ok(json!({ "nodes": nodes, "edges": edges, "truncated": truncated }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, secs: i64) -> Node {
        Node {
            id: id.to_string(),
            kind: "piece",
            label: id.to_string(),
            status: None,
            at: OffsetDateTime::from_unix_timestamp(secs).unwrap(),
            target: NodeRef { kind: "piece", id: id.to_string() },
            url: None,
            temporary: false,
            broken: false,
            lane: "output",
        }
    }

    #[test]
    fn the_cap_keeps_the_newest_nodes_and_the_study() {
        let mut nodes = vec![node("study:s", 0)];
        for i in 0..(MAX_NODES + 5) {
            nodes.push(node(&format!("piece:{i}"), 10 + i as i64));
        }
        let edges = vec![
            Edge { from: "study:s".into(), to: "piece:0".into(), kind: "produced" },
            Edge { from: "study:s".into(), to: format!("piece:{}", MAX_NODES + 4), kind: "produced" },
        ];
        let (nodes, edges, cut) = finish(nodes, edges, "study:s");
        assert!(cut);
        assert_eq!(nodes.len(), MAX_NODES);
        assert_eq!(nodes[0].id, "study:s");
        assert_eq!(nodes.last().unwrap().id, format!("piece:{}", MAX_NODES + 4));
        assert!(!nodes.iter().any(|n| n.id == "piece:0"));
        assert_eq!(edges.len(), 1);

        let (nodes, _, cut) = finish(vec![node("piece:b", 5), node("study:s", 1)], vec![], "study:s");
        assert!(!cut);
        assert_eq!(nodes[0].id, "study:s");
    }

    #[test]
    fn a_node_serializes_as_the_contract_says() {
        let v = serde_json::to_value(node("piece:x", 0)).unwrap();
        assert_eq!(v["type"], "piece");
        assert_eq!(v["ref"]["kind"], "piece");
        assert_eq!(v["at"], "1970-01-01T00:00:00Z");
        assert!(v["url"].is_null() && v["status"].is_null());
        assert_eq!(host_of("https://example.com/a/b.pdf"), "example.com");
    }
}
