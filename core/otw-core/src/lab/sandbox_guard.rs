//! Core refuses every request whose TCP peer is the Lab code sandbox. The sandbox network is
//! internal (no route out), but a Docker network is two-way: without this, a script could
//! open a connection to core and reach its public routes (login, inbound hooks, MCP).
//!
//! The sandbox's addresses are the host of [`super::sandbox::ENV_URL`], resolved and kept
//! for [`TTL`]. Unset, or a name that does not resolve, is an empty set: nothing is refused.
//! Only the real peer address counts, never a forwarded header. A loopback or unspecified
//! address is never the sandbox, so a dev URL on 127.0.0.1 cannot lock the local user out.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// How long a resolved address set is trusted before the next request resolves it again.
const TTL: Duration = Duration::from_secs(30);
/// The longest a lookup may hold a request.
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(2);
/// At most one warning line per this period.
const WARN_EVERY: Duration = Duration::from_secs(60);

enum Target {
    /// No sandbox configured.
    None,
    /// The URL names an address directly (or a test set it).
    Fixed(Arc<[IpAddr]>),
    /// A host name and port, resolved lazily.
    Name(String, u16),
}

/// The sandbox's addresses, as the guard sees them.
pub struct SandboxPeers {
    target: Target,
    cache: tokio::sync::Mutex<Option<(Instant, Arc<[IpAddr]>)>>,
    last_warn: Mutex<Option<Instant>>,
}

impl SandboxPeers {
    fn new(target: Target) -> Self {
        Self { target, cache: tokio::sync::Mutex::new(None), last_warn: Mutex::new(None) }
    }

    /// From a sandbox base URL such as `http://lab-sandbox:8000`.
    pub fn from_url(url: Option<&str>) -> Self {
        let parsed = url.map(str::trim).filter(|u| !u.is_empty()).and_then(|u| reqwest::Url::parse(u).ok());
        let target = match parsed.as_ref().and_then(|u| u.host_str().map(|h| (h.trim_start_matches('[').trim_end_matches(']').to_string(), u.port_or_known_default().unwrap_or(80)))) {
            Some((host, port)) => match host.parse::<IpAddr>() {
                Ok(ip) => Target::Fixed(Arc::new([ip.to_canonical()])),
                Err(_) => Target::Name(host, port),
            },
            None => Target::None,
        };
        Self::new(target)
    }

    /// A fixed set, for tests.
    #[cfg(test)]
    pub fn fixed(ips: &[IpAddr]) -> Self {
        Self::new(Target::Fixed(ips.into()))
    }

    /// The process-wide set, read from the environment once.
    pub fn global() -> Arc<SandboxPeers> {
        static G: OnceLock<Arc<SandboxPeers>> = OnceLock::new();
        G.get_or_init(|| Arc::new(Self::from_url(std::env::var(super::sandbox::ENV_URL).ok().as_deref()))).clone()
    }

    fn is_configured(&self) -> bool {
        !matches!(self.target, Target::None)
    }

    /// The current set, resolved again once it is older than [`TTL`].
    async fn current(&self) -> Arc<[IpAddr]> {
        match &self.target {
            Target::None => Arc::new([]),
            Target::Fixed(ips) => ips.clone(),
            Target::Name(name, port) => {
                let mut cache = self.cache.lock().await;
                if let Some((at, ips)) = cache.as_ref() {
                    if at.elapsed() < TTL {
                        return ips.clone();
                    }
                }
                let ips = resolve(name, *port).await;
                *cache = Some((Instant::now(), ips.clone()));
                ips
            }
        }
    }

    /// Resolve now, whatever the age of the set. A code run calls this before it sends a job,
    /// so a sandbox started or restarted since the last lookup is known before its script runs.
    pub async fn refresh(&self) {
        if let Target::Name(name, port) = &self.target {
            let mut cache = self.cache.lock().await;
            *cache = Some((Instant::now(), resolve(name, *port).await));
        }
    }

    fn warn(&self, ip: IpAddr, method: &str, path: &str) {
        let mut last = self.last_warn.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < WARN_EVERY) {
            return;
        }
        *last = Some(Instant::now());
        tracing::warn!("refused a request from the Lab code sandbox ({ip}): {method} {path}");
    }
}

async fn resolve(name: &str, port: u16) -> Arc<[IpAddr]> {
    match tokio::time::timeout(LOOKUP_TIMEOUT, tokio::net::lookup_host((name, port))).await {
        Ok(Ok(addrs)) => {
            let mut ips: Vec<IpAddr> = addrs.map(|a| a.ip().to_canonical()).collect();
            ips.sort();
            ips.dedup();
            ips.into()
        }
        _ => Arc::new([]),
    }
}

/// Whether a request whose peer is `peer` comes from the sandbox. No peer (an in-process call
/// or a test router) is not the sandbox, nor is a loopback or unspecified address.
pub fn is_sandbox(peer: Option<IpAddr>, sandbox: &[IpAddr]) -> bool {
    let Some(ip) = peer.map(|p| p.to_canonical()) else { return false };
    if ip.is_loopback() || ip.is_unspecified() {
        return false;
    }
    sandbox.iter().any(|s| s.to_canonical() == ip)
}

/// Router middleware: 403 with an empty body for a request from the sandbox.
pub async fn refuse(State(peers): State<Arc<SandboxPeers>>, req: Request, next: Next) -> Response {
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip().to_canonical());
    let Some(ip) = peer.filter(|ip| peers.is_configured() && !ip.is_loopback() && !ip.is_unspecified()) else {
        return next.run(req).await;
    };
    if is_sandbox(Some(ip), &peers.current().await) {
        peers.warn(ip, req.method().as_str(), req.uri().path());
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn a_peer_in_the_set_is_the_sandbox() {
        assert!(is_sandbox(Some(ip("172.30.0.2")), &[ip("172.30.0.2")]));
        // An IPv4-mapped IPv6 peer is the same address.
        assert!(is_sandbox(Some(ip("::ffff:172.30.0.2")), &[ip("172.30.0.2")]));
    }

    #[test]
    fn a_peer_outside_the_set_is_not() {
        assert!(!is_sandbox(Some(ip("172.28.53.20")), &[ip("172.30.0.2")]));
    }

    #[test]
    fn loopback_and_unspecified_are_never_the_sandbox() {
        let set = [ip("127.0.0.1"), ip("::1"), ip("0.0.0.0")];
        assert!(!is_sandbox(Some(ip("127.0.0.1")), &set));
        assert!(!is_sandbox(Some(ip("::1")), &set));
        assert!(!is_sandbox(Some(ip("::ffff:127.0.0.1")), &set));
        assert!(!is_sandbox(Some(ip("0.0.0.0")), &set));
    }

    #[test]
    fn an_empty_set_refuses_nothing() {
        assert!(!is_sandbox(Some(ip("172.30.0.2")), &[]));
    }

    #[test]
    fn no_connect_info_is_not_the_sandbox() {
        assert!(!is_sandbox(None, &[ip("172.30.0.2")]));
    }

    #[tokio::test]
    async fn the_url_host_becomes_the_set() {
        assert!(SandboxPeers::from_url(None).current().await.is_empty());
        assert!(SandboxPeers::from_url(Some("  ")).current().await.is_empty());
        assert_eq!(&*SandboxPeers::from_url(Some("http://172.30.0.2:8000")).current().await, &[ip("172.30.0.2")]);
        assert_eq!(&*SandboxPeers::from_url(Some("http://[fd00::2]:8000")).current().await, &[ip("fd00::2")]);
        let local = SandboxPeers::from_url(Some("http://localhost:8000")).current().await;
        assert!(local.iter().all(|a| a.is_loopback()));
        // A name that does not resolve is an empty set (RFC 6761 reserves `.invalid`).
        assert!(SandboxPeers::from_url(Some("http://nowhere.invalid:8000")).current().await.is_empty());
    }
}
