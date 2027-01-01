//! What a universe still has to download. A universe names instruments and a window; Hist
//! Data stores the bars. An instrument is `ready` when its dataset holds the window, else it
//! is `to_download`, `downloading` (a job of its last download is still open) or `error` (that
//! download failed, in the worker's own words). Nothing is fetched here: the plan is a list of
//! windows, queued as ordinary Hist Data download jobs.

use otw_store::lab::{ItemJob, UniverseItem};
use time::{Duration, OffsetDateTime};

/// The provider id of an imported file: its bars cannot be downloaded.
pub const IMPORT: &str = "import";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ready,
    ToDownload,
    Downloading,
    Error,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Ready => "ready",
            State::ToDownload => "to_download",
            State::Downloading => "downloading",
            State::Error => "error",
        }
    }
}

/// An instrument's state, why it failed, and the windows to download.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub state: State,
    pub error: Option<String>,
    pub fetch: Vec<(OffsetDateTime, OffsetDateTime)>,
}

fn plan(state: State, error: Option<String>, fetch: Vec<(OffsetDateTime, OffsetDateTime)>) -> Plan {
    Plan { state, error, fetch }
}

/// How far a stored edge may sit from the asked one and still hold it: bars do not start on
/// the asked instant (a weekend, a holiday, a closed session).
fn slack(tf_secs: i64) -> Duration {
    Duration::seconds((3 * tf_secs).max(4 * 86_400))
}

/// The plan of one instrument. `window` is the universe's (`None` start = whatever is stored,
/// `None` end = up to `now`); `jobs` are the item's last download's.
pub fn of(item: &UniverseItem, jobs: &[ItemJob], window: (Option<OffsetDateTime>, Option<OffsetDateTime>), tf_secs: i64, now: OffsetDateTime) -> Plan {
    let open = |j: &&ItemJob| matches!(j.status.as_str(), "queued" | "running" | "waiting" | "cancelling");
    if jobs.iter().any(|j| open(&j)) {
        return plan(State::Downloading, None, Vec::new());
    }
    let failed = jobs.iter().find(|j| matches!(j.status.as_str(), "error" | "cancelled"));
    let stored = match (item.bar_count, item.range_from, item.range_to) {
        (Some(n), Some(a), Some(b)) if n > 0 => Some((a, b)),
        _ => None,
    };
    let Some(from) = window.0 else {
        // No start asked: what is stored is the universe's data.
        return match stored {
            Some(_) => plan(State::Ready, None, Vec::new()),
            None => plan(State::ToDownload, Some("set the universe's start date: nothing is stored for this instrument yet".into()), Vec::new()),
        };
    };
    let until = window.1.map_or(now, |u| u.min(now));
    if from >= until {
        return plan(State::Error, Some("the universe's window starts in the future".into()), Vec::new());
    }
    let tol = slack(tf_secs);
    // A window already asked for holds it too, once its download ended well: an instrument
    // listed after the start never stores the start.
    let asked = if failed.is_none() { item.fetched_from.zip(item.fetched_until) } else { None };
    let mut fetch = Vec::new();
    match stored {
        None => fetch.push((from, until)),
        Some((a, b)) => {
            if a > from + tol && asked.is_none_or(|(f, _)| f > from) {
                fetch.push((from, a));
            }
            if b < until - tol && asked.is_none_or(|(_, u)| u < until - tol) {
                fetch.push((b, until));
            }
        }
    }
    if fetch.is_empty() {
        return plan(State::Ready, None, fetch);
    }
    if item.provider == IMPORT {
        return match stored {
            // An imported file is what it is: it cannot be extended.
            Some(_) => plan(State::Ready, None, Vec::new()),
            None => plan(State::Error, Some("this imported series is no longer in Hist Data: import the file again".into()), Vec::new()),
        };
    }
    if let Some(j) = failed {
        let why = j.error.clone().unwrap_or_else(|| format!("the download was {}", j.status));
        return plan(State::Error, Some(why), fetch);
    }
    if stored.is_none() && asked.is_some_and(|(f, u)| f <= from && u >= until - tol) {
        return plan(State::Error, Some("the provider returned no bar over this window".into()), fetch);
    }
    plan(State::ToDownload, None, fetch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;
    use uuid::Uuid;

    fn item(stored: Option<(OffsetDateTime, OffsetDateTime)>) -> UniverseItem {
        UniverseItem {
            id: Uuid::nil(),
            universe_id: Uuid::nil(),
            provider: "binance".into(),
            asset_type: "crypto".into(),
            ticker: "BTCUSDT".into(),
            timeframe: "1d".into(),
            connector_id: None,
            fetched_from: None,
            fetched_until: None,
            job_ids: Vec::new(),
            dataset_id: stored.map(|_| Uuid::nil()),
            label: None,
            range_from: stored.map(|s| s.0),
            range_to: stored.map(|s| s.1),
            bar_count: stored.map(|_| 100),
        }
    }

    fn job(status: &str, error: Option<&str>) -> ItemJob {
        ItemJob { id: Uuid::nil(), status: status.into(), error: error.map(str::to_string), chunks_done: 0, chunks_total: 1 }
    }

    const NOW: OffsetDateTime = datetime!(2024-07-01 0:00 UTC);
    const FROM: OffsetDateTime = datetime!(2023-01-01 0:00 UTC);
    const DAY: i64 = 86_400;

    #[test]
    fn only_the_missing_edges_are_downloaded() {
        let w = (Some(FROM), None);
        // Nothing stored: the whole window.
        let p = of(&item(None), &[], w, DAY, NOW);
        assert_eq!((p.state, p.fetch.clone()), (State::ToDownload, vec![(FROM, NOW)]));
        // The window held, within the slack of a weekend.
        let held = item(Some((datetime!(2023-01-03 0:00 UTC), datetime!(2024-06-29 0:00 UTC))));
        assert_eq!(of(&held, &[], w, DAY, NOW).state, State::Ready);
        // Both edges short: one window each, nothing stored is fetched again.
        let (a, b) = (datetime!(2023-06-01 0:00 UTC), datetime!(2024-01-01 0:00 UTC));
        assert_eq!(of(&item(Some((a, b))), &[], w, DAY, NOW).fetch, vec![(FROM, a), (b, NOW)]);
        // An explicit end in the past is held by older bars.
        let w2 = (Some(FROM), Some(datetime!(2024-01-02 0:00 UTC)));
        assert_eq!(of(&item(Some((FROM, b))), &[], w2, DAY, NOW).state, State::Ready);
    }

    #[test]
    fn a_download_already_asked_is_not_asked_again() {
        let w = (Some(FROM), None);
        // Listed in 2024: the start was asked and the job ended well, so it is ready.
        let mut late = item(Some((datetime!(2024-03-01 0:00 UTC), datetime!(2024-06-30 0:00 UTC))));
        late.fetched_from = Some(FROM);
        late.fetched_until = Some(NOW);
        assert_eq!(of(&late, &[job("done", None)], w, DAY, NOW).state, State::Ready);
        // The same with a failed job: its reason, and the window to ask again.
        let p = of(&late, &[job("error", Some("gateway unreachable"))], w, DAY, NOW);
        assert_eq!((p.state, p.error.as_deref()), (State::Error, Some("gateway unreachable")));
        assert_eq!(p.fetch.len(), 1);
        // An open job: nothing is queued twice.
        let p = of(&item(None), &[job("running", None)], w, DAY, NOW);
        assert_eq!((p.state, p.fetch.len()), (State::Downloading, 0));
        // Asked, ended well, still nothing stored: the provider has no bar there.
        let mut empty = item(None);
        empty.fetched_from = Some(FROM);
        empty.fetched_until = Some(NOW);
        assert_eq!(of(&empty, &[job("done", None)], w, DAY, NOW).state, State::Error);
    }

    #[test]
    fn no_start_date_reads_what_is_stored() {
        assert_eq!(of(&item(Some((FROM, NOW))), &[], (None, None), DAY, NOW).state, State::Ready);
        let p = of(&item(None), &[], (None, None), DAY, NOW);
        assert_eq!(p.state, State::ToDownload);
        assert!(p.error.unwrap().contains("start date") && p.fetch.is_empty());
        // An import cannot be extended: what it stores is ready.
        let mut imp = item(Some((datetime!(2024-01-01 0:00 UTC), datetime!(2024-02-01 0:00 UTC))));
        imp.provider = IMPORT.into();
        assert_eq!(of(&imp, &[], (Some(FROM), None), DAY, NOW).state, State::Ready);
    }
}
