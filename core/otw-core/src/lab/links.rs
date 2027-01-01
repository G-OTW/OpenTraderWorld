//! The link registry's resolvers: for each object type of another module a study can link,
//! whether the object still exists and what it is called now, the page that opens it, and how
//! to delete or rename it. Every answer comes from that module's own store or handler code,
//! so the Lab never keeps a second copy of anything; the rows are `otw_store::lab::Link`.
//!
//! A temporary object is named `lab:<study code>/<name>` in its module ([`temp_name`]). The
//! registry is the truth, the prefix is for the eye.

use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

use otw_store::lab::{self as store, Link, NewLink};

use crate::{ApiError, AppState};

const TEMP_PREFIX: &str = "lab:";

/// The name a temporary object of study `code` carries in its own module (the agent's writes
/// are named with it, `lab::agent::creators`).
pub fn temp_name(code: &str, name: &str) -> String {
    format!("{TEMP_PREFIX}{code}/{}", strip_temp_prefix(name))
}

/// `name` without its `lab:<code>/` prefix, every one of them when it was given twice; a name
/// without one comes back as is.
pub fn strip_temp_prefix(name: &str) -> &str {
    let mut cur = name;
    while let Some(rest) = cur
        .strip_prefix(TEMP_PREFIX)
        .and_then(|rest| rest.split_once('/'))
        .filter(|(code, _)| !code.is_empty() && !code.contains(char::is_whitespace))
        .map(|(_, rest)| rest)
    {
        cur = rest;
    }
    cur
}

/// Which module code answers for a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    EditorDocument,
    EditorDatabase,
    HistdataDataset,
    BacktestRun,
    BacktestIndicator,
    BacktestStrategy,
    HistvizList,
    ScannerSignal,
    ScannerAlert,
    ScannerHive,
    ScannerItem,
}

/// One object type a study can link.
#[derive(Debug, Serialize)]
pub struct LinkKind {
    pub module: &'static str,
    pub kind: &'static str,
    pub label_key: &'static str,
    /// The Lab may delete such an object (only a temporary one, see the API).
    pub can_delete: bool,
    /// The Lab may rename such an object (promote drops the prefix).
    pub can_rename: bool,
    #[serde(skip)]
    target: Target,
    /// Cleanup order, lowest first: an alert goes before the signals it uses.
    #[serde(skip)]
    delete_rank: u8,
}

const fn kind(
    module: &'static str,
    kind: &'static str,
    label_key: &'static str,
    can_delete: bool,
    can_rename: bool,
    target: Target,
    delete_rank: u8,
) -> LinkKind {
    LinkKind { module, kind, label_key, can_delete, can_rename, target, delete_rank }
}

/// The static registry, in display order.
pub static KINDS: &[LinkKind] = &[
    kind("editor", "document", "lab.link_kind.editor.document", true, true, Target::EditorDocument, 1),
    kind("editor", "database", "lab.link_kind.editor.database", true, true, Target::EditorDatabase, 1),
    kind("histdata", "dataset", "lab.link_kind.histdata.dataset", false, false, Target::HistdataDataset, 1),
    kind("backtest", "run", "lab.link_kind.backtest.run", true, true, Target::BacktestRun, 1),
    kind("backtest", "indicator", "lab.link_kind.backtest.indicator", true, true, Target::BacktestIndicator, 1),
    kind("backtest", "strategy", "lab.link_kind.backtest.strategy", true, true, Target::BacktestStrategy, 1),
    kind("histviz", "list", "lab.link_kind.histviz.list", true, true, Target::HistvizList, 1),
    kind("scanner", "alert", "lab.link_kind.scanner.alert", true, true, Target::ScannerAlert, 0),
    kind("scanner", "signal", "lab.link_kind.scanner.signal", true, true, Target::ScannerSignal, 2),
    kind("scanner", "hive", "lab.link_kind.scanner.hive", true, true, Target::ScannerHive, 1),
    // An item is the instrument itself: renaming it would rename it on every board.
    kind("scanner", "item", "lab.link_kind.scanner.item", true, false, Target::ScannerItem, 2),
];

pub fn find(module: &str, kind: &str) -> Option<&'static LinkKind> {
    KINDS.iter().find(|k| k.module == module && k.kind == kind)
}

/// An id no object can have reads as a missing object, not as an error.
fn uuid(object_id: &str) -> Option<Uuid> {
    object_id.trim().parse().ok()
}

impl LinkKind {
    /// Only an object the Lab may delete can be temporary: a temporary object is one the Lab
    /// will clean up.
    pub fn can_be_temporary(&self) -> bool {
        self.can_delete
    }

    /// The object's current name, `None` when it no longer exists.
    pub async fn name(&self, state: &AppState, object_id: &str) -> Result<Option<String>, ApiError> {
        let Some(id) = uuid(object_id) else { return Ok(None) };
        let pool = &state.pool;
        Ok(match self.target {
            Target::EditorDocument | Target::EditorDatabase => {
                otw_store::documents::get(pool, id).await?.filter(|d| self.holds_document(&d.kind)).map(|d| d.title)
            }
            Target::HistdataDataset => otw_store::histdata::get_dataset(pool, id).await?.map(|d| {
                d.label.filter(|l| !l.trim().is_empty()).unwrap_or_else(|| format!("{} {} ({})", d.ticker, d.timeframe, d.provider))
            }),
            Target::BacktestRun => otw_store::backtest::get_run(pool, id)
                .await?
                .map(|r| if r.name.trim().is_empty() { format!("{} {}", r.ticker, r.timeframe) } else { r.name }),
            Target::BacktestIndicator => otw_store::backtest::get_indicator(pool, id).await?.map(|i| i.name),
            Target::BacktestStrategy => otw_store::backtest::get_strategy(pool, id).await?.map(|s| s.name),
            Target::HistvizList => otw_store::histviz::get_list(pool, id).await?.map(|l| l.name),
            Target::ScannerSignal => otw_store::scanner::get_signal(pool, id).await?.map(|s| s.name),
            Target::ScannerAlert => otw_store::scanner::get_alert(pool, id).await?.map(|a| a.name),
            Target::ScannerHive => otw_store::scanner::get_hive(pool, id).await?.map(|h| h.name),
            Target::ScannerItem => otw_store::scanner::get_item(pool, id)
                .await?
                .map(|i| if i.label.trim().is_empty() { format!("{} {}", i.ticker, i.timeframe) } else { i.label }),
        })
    }

    /// An Editor `document` is a page or a folder; a `database` is a database.
    fn holds_document(&self, doc_kind: &str) -> bool {
        match self.target {
            Target::EditorDatabase => doc_kind == "database",
            _ => matches!(doc_kind, "page" | "folder"),
        }
    }

    /// The app page that opens the object. Where the module has no deep link, its page.
    pub fn url(&self, object_id: &str) -> Option<String> {
        let id = uuid(object_id)?;
        Some(match self.target {
            Target::EditorDocument | Target::EditorDatabase => format!("/editor?doc={id}"),
            Target::HistdataDataset => format!("/histviz?dataset={id}"),
            Target::BacktestRun => format!("/backtest?run={id}"),
            Target::BacktestIndicator | Target::BacktestStrategy => "/backtest".to_string(),
            Target::HistvizList => "/histviz".to_string(),
            Target::ScannerSignal | Target::ScannerAlert | Target::ScannerHive | Target::ScannerItem => "/scanner".to_string(),
        })
    }

    /// Delete the object the way its module does. `false` when it was already gone; an error
    /// when this kind cannot be deleted from the Lab or the module refuses.
    pub async fn delete(&self, state: &AppState, object_id: &str) -> Result<bool, ApiError> {
        if !self.can_delete {
            return Err(ApiError::bad_request(&format!("a {} {} cannot be deleted from the Lab", self.module, self.kind)));
        }
        if self.name(state, object_id).await?.is_none() {
            return Ok(false);
        }
        let Some(id) = uuid(object_id) else { return Ok(false) };
        let pool = &state.pool;
        Ok(match self.target {
            Target::EditorDocument | Target::EditorDatabase => otw_store::versions::delete_doc(pool, id).await?,
            Target::HistdataDataset => false,
            Target::BacktestRun => otw_store::backtest::delete_run(pool, id).await?,
            Target::BacktestIndicator => crate::backtest_api::remove_indicator(state, id).await?,
            // As the strategy page deletes it: the version history goes with it.
            Target::BacktestStrategy => otw_store::versions::delete_strategy(pool, id, false).await?,
            Target::HistvizList => otw_store::histviz::delete_list(pool, id).await?,
            Target::ScannerSignal => crate::scanner_api::remove_signal(state, id).await?,
            Target::ScannerAlert => otw_store::scanner::delete_alert(pool, id).await?,
            Target::ScannerHive => otw_store::scanner::delete_hive(pool, id).await?,
            Target::ScannerItem => otw_store::scanner::delete_item(pool, id).await?,
        })
    }

    /// Rename the object in its module. `false` when it no longer exists. A backtest run is
    /// renamed by saving it under the name, as the backtest page does.
    pub async fn rename(&self, state: &AppState, object_id: &str, name: &str) -> Result<bool, ApiError> {
        if !self.can_rename {
            return Err(ApiError::bad_request(&format!("a {} {} cannot be renamed from the Lab", self.module, self.kind)));
        }
        if self.name(state, object_id).await?.is_none() {
            return Ok(false);
        }
        let Some(id) = uuid(object_id) else { return Ok(false) };
        let pool = &state.pool;
        use otw_store::{backtest as bt, scanner as sc};
        Ok(match self.target {
            Target::EditorDocument | Target::EditorDatabase => {
                otw_store::documents::update(pool, id, Some(name), None, None).await?
            }
            Target::HistdataDataset => false,
            Target::BacktestRun => bt::pin_run(pool, id, name).await?,
            Target::BacktestIndicator => match bt::get_indicator(pool, id).await? {
                Some(i) => {
                    let w = bt::IndicatorWrite {
                        name,
                        description: &i.description,
                        kind: &i.kind,
                        definition: i.definition.as_ref(),
                        source: i.source.as_deref(),
                        meta: i.meta.as_ref(),
                    };
                    bt::update_indicator(pool, id, &w).await?
                }
                None => false,
            },
            Target::BacktestStrategy => match bt::get_strategy(pool, id).await? {
                Some(s) => bt::update_strategy(pool, id, name, &s.description, &s.tags, &s.settings).await?,
                None => false,
            },
            Target::HistvizList => match otw_store::histviz::get_list(pool, id).await? {
                Some(l) => otw_store::histviz::update_list(pool, id, name, &l.items, l.position).await?.is_some(),
                None => false,
            },
            Target::ScannerSignal => match sc::get_signal(pool, id).await? {
                Some(s) => sc::update_signal(pool, id, name, &s.builder, &s.config, &s.color).await?.is_some(),
                None => false,
            },
            Target::ScannerAlert => match sc::get_alert(pool, id).await? {
                Some(a) => {
                    let input = sc::AlertInput {
                        name,
                        enabled: a.enabled,
                        target_kind: &a.target_kind,
                        target_id: a.target_id,
                        signal_ids: &a.signal_ids,
                        notify: &a.notify,
                        channels: &a.channels,
                        cooldown_secs: a.cooldown_secs,
                    };
                    sc::update_alert(pool, id, input).await?.is_some()
                }
                None => false,
            },
            Target::ScannerHive => match sc::get_hive(pool, id).await? {
                Some(h) => sc::update_hive(pool, id, name, &h.color, None).await?.is_some(),
                None => false,
            },
            Target::ScannerItem => false,
        })
    }
}

/// A link as the API answers it: the row plus what its module says now. `label` is the
/// object's current name, the stored one once it is gone (`broken`).
pub async fn resolve(state: &AppState, link: &Link) -> Result<Value, ApiError> {
    let kind = find(&link.module, &link.kind);
    let name = match kind {
        Some(k) => k.name(state, &link.object_id).await?,
        None => None,
    };
    let mut v = json!(link);
    if let Some(o) = v.as_object_mut() {
        o.insert("broken".into(), json!(name.is_none()));
        o.insert("url".into(), json!(kind.and_then(|k| k.url(&link.object_id))));
        if let Some(n) = name {
            o.insert("label".into(), json!(n));
        }
    }
    Ok(v)
}

/// Link an object that exists to a study, idempotently. Refused when the kind is unknown,
/// the object does not exist, or it is asked temporary while the Lab may not delete it.
/// Linking never renames the object.
#[allow(clippy::too_many_arguments)]
pub async fn link_object(
    state: &AppState,
    study_id: Uuid,
    module: &str,
    kind: &str,
    object_id: &str,
    temporary: bool,
    created_by: &str,
    run_id: Option<Uuid>,
) -> Result<Link, ApiError> {
    let k = find(module, kind).ok_or_else(|| ApiError::bad_request(&format!("unknown link kind {module}/{kind}")))?;
    if temporary && !k.can_be_temporary() {
        return Err(ApiError::bad_request(&format!("a {module} {kind} is never temporary: the Lab does not delete it")));
    }
    let name = k
        .name(state, object_id)
        .await?
        .ok_or_else(|| ApiError::bad_request(&format!("no {module} {kind} {object_id}")))?;
    let link = NewLink {
        study_id,
        module: k.module,
        kind: k.kind,
        object_id: object_id.trim(),
        label: &name,
        temporary,
        created_by,
        run_id,
    };
    Ok(store::register_link(&state.pool, &link).await?)
}

/// Delete a link's object through its resolver, then the link. Only a temporary object goes:
/// one the Lab only consulted is refused, as is a kind it cannot delete.
pub async fn delete_object(state: &AppState, link: &Link) -> Result<(), ApiError> {
    if !link.temporary {
        return Err(ApiError::bad_request(
            "this object is not temporary: the Lab only deletes objects it created for the study",
        ));
    }
    let k = find(&link.module, &link.kind)
        .ok_or_else(|| ApiError::bad_request(&format!("unknown link kind {}/{}", link.module, link.kind)))?;
    k.delete(state, &link.object_id).await?;
    store::delete_link(&state.pool, link.id).await?;
    Ok(())
}

/// What a cleanup did: links removed with their object, and the ones it could not delete.
#[derive(Debug, Serialize)]
pub struct Cleanup {
    pub deleted: usize,
    pub failed: Vec<CleanupFailure>,
}

#[derive(Debug, Serialize)]
pub struct CleanupFailure {
    pub link_id: Uuid,
    pub error: String,
}

/// Delete every temporary object of a study (or of one of its runs) with its link. An object
/// already gone counts as deleted; one its module refuses stays, link and all, and is listed.
/// Non-temporary links are never touched.
pub async fn cleanup(state: &AppState, study_id: Uuid, run_id: Option<Uuid>) -> Result<Cleanup, ApiError> {
    let mut links = store::list_links(&state.pool, study_id, Some(true), run_id).await?;
    links.sort_by_key(|l| find(&l.module, &l.kind).map_or(u8::MAX, |k| k.delete_rank));
    let mut out = Cleanup { deleted: 0, failed: Vec::new() };
    for link in &links {
        match delete_object(state, link).await {
            Ok(()) => out.deleted += 1,
            Err(e) => out.failed.push(CleanupFailure { link_id: link.id, error: e.message().to_string() }),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_names_carry_the_study_code() {
        assert_eq!(temp_name("btc-vol", "Results"), "lab:btc-vol/Results");
        assert_eq!(strip_temp_prefix("lab:btc-vol/Results"), "Results");
        assert_eq!(strip_temp_prefix("lab:btc-vol/a/b"), "a/b");
        // Never prefixed twice, even when the name came with the prefix already, twice.
        assert_eq!(temp_name("x", "lab:y/Notes"), "lab:x/Notes");
        assert_eq!(temp_name("x", "lab:x/lab:x/Notes"), "lab:x/Notes");
        assert_eq!(temp_name("x", "lab:x/BTCUSDT 1d, 2026-12-22"), "lab:x/BTCUSDT 1d, 2026-12-22");
        // Anything else is a user's own name and stays whole.
        assert_eq!(strip_temp_prefix("Results"), "Results");
        assert_eq!(strip_temp_prefix("lab:/x"), "lab:/x");
        assert_eq!(strip_temp_prefix("lab:no-slash"), "lab:no-slash");
        assert_eq!(strip_temp_prefix("my lab:x/y"), "my lab:x/y");
    }

    #[test]
    fn kinds_are_unique_and_only_deletable_ones_can_be_temporary() {
        for (i, k) in KINDS.iter().enumerate() {
            assert!(!KINDS[..i].iter().any(|o| o.module == k.module && o.kind == k.kind), "{}/{}", k.module, k.kind);
            assert_eq!(k.can_be_temporary(), k.can_delete);
        }
        let ds = find("histdata", "dataset").unwrap();
        assert!(!ds.can_delete && !ds.can_rename);
        assert!(find("trading", "order").is_none());
        // An alert is cleaned before the signals it ANDs.
        assert!(find("scanner", "alert").unwrap().delete_rank < find("scanner", "signal").unwrap().delete_rank);
    }

    #[test]
    fn urls_open_the_owning_page() {
        let id = "6f1c1d7e-1111-4222-8333-944455556666";
        assert_eq!(find("editor", "database").unwrap().url(id).unwrap(), format!("/editor?doc={id}"));
        assert_eq!(find("histdata", "dataset").unwrap().url(id).unwrap(), format!("/histviz?dataset={id}"));
        assert_eq!(find("backtest", "run").unwrap().url(id).unwrap(), format!("/backtest?run={id}"));
        assert_eq!(find("scanner", "hive").unwrap().url(id).unwrap(), "/scanner");
        assert!(find("editor", "document").unwrap().url("not-an-id").is_none());
    }

    #[test]
    fn the_kinds_list_shows_what_the_frontend_needs_only() {
        let v = serde_json::to_value(find("scanner", "signal").unwrap()).unwrap();
        assert_eq!(
            v,
            json!({ "module": "scanner", "kind": "signal", "label_key": "lab.link_kind.scanner.signal",
                    "can_delete": true, "can_rename": true })
        );
    }
}
