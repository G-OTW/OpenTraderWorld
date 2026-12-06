//! MCP OAuth addresses behind the owner's own reverse proxy (Settings → Network, proxy
//! domain). Without the setting nothing changes; with it, only requests that came in by
//! that domain are told `https://<domain>`, and only in the Localhost and LAN modes.

use axum::http::{header, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

use super::{app, request, send, signed_in, state_over};

const DOMAIN: &str = "otw.example.com";

/// The app with OAuth on, one registered client and a signed-in owner.
struct Ctx {
    app: Router,
    client_id: String,
    cookie: String,
}

async fn oauth_app(pool: &PgPool) -> Ctx {
    otw_store::settings::set(pool, "mcp_enabled", "true").await.unwrap();
    otw_store::settings::set(pool, "mcp_oauth_enabled", "true").await.unwrap();
    let state = state_over(pool.clone()).await;
    let app = app(state.clone()).merge(crate::mcp::oauth::public_routes().with_state(state));
    let body = json!({ "client_name": "test", "redirect_uris": ["https://client.example/cb"] }).to_string();
    let (status, reg) = send(&app, request("POST", "/api/mcp/oauth/register", Some(&body), None, &[])).await;
    assert!(status.is_success(), "{reg}");
    let client_id = reg["client_id"].as_str().unwrap().to_string();
    let cookie = signed_in(pool).await;
    Ctx { app, client_id, cookie }
}

/// What a client reaching the app by `host` is told: issuer, resource, the 401 challenge
/// and the `iss` of a declined consent.
async fn addresses(ctx: &Ctx, host: &str) -> (Value, Value, String, String) {
    let app = &ctx.app;
    let get = |path: &str| {
        let mut req = request("GET", path, None, None, &[]);
        req.headers_mut().insert(header::HOST, host.parse().unwrap());
        req
    };
    let (status, server) = send(app, get("/.well-known/oauth-authorization-server")).await;
    assert_eq!(status, StatusCode::OK, "{server}");
    let (status, resource) = send(app, get("/.well-known/oauth-protected-resource/api/mcp")).await;
    assert_eq!(status, StatusCode::OK, "{resource}");

    let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let unknown = format!("Bearer otw_mcp_{}", "0".repeat(64));
    let mut req = request("POST", "/api/mcp", Some(ping), None, &[("authorization", &unknown)]);
    req.headers_mut().insert(header::HOST, host.parse().unwrap());
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let challenge = resp.headers()[header::WWW_AUTHENTICATE].to_str().unwrap().to_string();

    let body = json!({ "client_id": ctx.client_id, "redirect_uri": "https://client.example/cb" }).to_string();
    let mut req = request("POST", "/api/mcp/oauth/deny", Some(&body), Some(&ctx.cookie), &[("sec-fetch-site", "same-origin")]);
    req.headers_mut().insert(header::HOST, host.parse().unwrap());
    let (status, denied) = send(app, req).await;
    assert_eq!(status, StatusCode::OK, "{denied}");
    let redirect = reqwest::Url::parse(denied["redirect"].as_str().unwrap()).unwrap();
    let iss = redirect.query_pairs().find(|(k, _)| k == "iss").unwrap().1.to_string();

    (server, resource, challenge, iss)
}

fn assert_origin(found: &(Value, Value, String, String), origin: &str) {
    let (server, resource, challenge, iss) = found;
    assert_eq!(server["issuer"], origin, "{server}");
    assert_eq!(server["token_endpoint"], format!("{origin}/api/mcp/oauth/token"));
    assert_eq!(resource["resource"], format!("{origin}/api/mcp"), "{resource}");
    assert_eq!(resource["authorization_servers"], json!([origin]));
    assert!(
        challenge.contains(&format!("\"{origin}/.well-known/oauth-protected-resource/api/mcp\"")),
        "{challenge}"
    );
    assert_eq!(iss, origin);
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn without_a_proxy_domain_addresses_are_unchanged(pool: PgPool) {
    let ctx = oauth_app(&pool).await;
    otw_store::settings::set(&pool, "net_mode", "local").await.unwrap();
    assert_origin(&addresses(&ctx, DOMAIN).await, "http://otw.example.com");
    assert_origin(&addresses(&ctx, "localhost:5454").await, "http://localhost:5454");

    otw_store::settings::set(&pool, "net_proxy_domain", "").await.unwrap();
    assert_origin(&addresses(&ctx, DOMAIN).await, "http://otw.example.com");
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_proxy_domain_is_https_only_for_requests_that_came_by_it(pool: PgPool) {
    let ctx = oauth_app(&pool).await;
    otw_store::settings::set(&pool, "net_proxy_domain", DOMAIN).await.unwrap();
    for mode in ["local", "lan"] {
        otw_store::settings::set(&pool, "net_mode", mode).await.unwrap();
        assert_origin(&addresses(&ctx, DOMAIN).await, "https://otw.example.com");
        assert_origin(&addresses(&ctx, "localhost:5454").await, "http://localhost:5454");
        assert_origin(&addresses(&ctx, "192.168.1.10:5454").await, "http://192.168.1.10:5454");
    }
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn the_https_modes_ignore_the_proxy_domain(pool: PgPool) {
    let ctx = oauth_app(&pool).await;
    otw_store::settings::set(&pool, "net_proxy_domain", "other.example.com").await.unwrap();
    for mode in ["web", "lan_https"] {
        otw_store::settings::set(&pool, "net_mode", mode).await.unwrap();
        assert_origin(&addresses(&ctx, DOMAIN).await, "https://otw.example.com");
        assert_origin(&addresses(&ctx, "other.example.com").await, "https://other.example.com");
        assert_origin(&addresses(&ctx, "localhost:5454").await, "https://localhost:5454");
    }
}
