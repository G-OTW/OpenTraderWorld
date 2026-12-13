# Behind your reverse proxy

You already run Nginx, Caddy, Traefik, Nginx Proxy Manager or a Cloudflare Tunnel? Put OpenTraderWorld behind it.

## The rule

- Your proxy handles HTTPS.
- OpenTraderWorld stays in **Localhost only** mode (Settings → Network) and serves plain HTTP on port `5454`.
- Do not use **LAN + HTTPS** or **Public** behind a proxy: both take ports 80 and 443, which your proxy already uses.
- Enter your domain in Settings → Network → **Your reverse proxy domain**: AI agents that sign in with OAuth ([MCP](/config/ai-agents)) need it.

## Where your proxy points

| Your proxy runs | OpenTraderWorld mode | Target |
|---|---|---|
| on the same machine | Localhost only | `http://127.0.0.1:5454` |
| in Docker, same machine | Localhost only | `http://opentraderworld-caddy-1:80` |
| on another machine | Local network (LAN) | `http://<machine IP>:5454` |

A proxy in Docker must join the OpenTraderWorld network. In your proxy's `docker-compose.yml`:

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## Examples

Replace `otw.example.com` with your domain.

::: code-group

```txt [Caddy]
otw.example.com {
    reverse_proxy 127.0.0.1:5454
}
```

```nginx [Nginx]
server {
    listen 443 ssl;
    server_name otw.example.com;
    # your ssl_certificate lines

    client_max_body_size 600m;          # backup restore

    location / {
        proxy_pass http://127.0.0.1:5454;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;   # live prices (WebSocket)
        proxy_set_header Connection "upgrade";
        proxy_buffering off;                       # live updates (SSE)
        proxy_read_timeout 1h;
    }
}
```

```yaml [Traefik]
# dynamic configuration (file provider)
http:
  routers:
    otw:
      rule: Host(`otw.example.com`)
      entryPoints: [websecure]        # your HTTPS entry point
      tls:
        certResolver: letsencrypt     # your resolver
      service: otw
  services:
    otw:
      loadBalancer:
        servers:
          - url: http://opentraderworld-caddy-1:80
```

```yaml [Cloudflare Tunnel]
# cloudflared config.yml
ingress:
  - hostname: otw.example.com
    service: http://127.0.0.1:5454
  - service: http_status:404
```

:::

**Nginx Proxy Manager**, new Proxy Host:

| Field | Value |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | on |
| SSL tab | request a certificate, Force SSL on |
| Advanced tab | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

Cloudflare refuses uploads over 100 MB: restore a large backup from the machine itself (`http://localhost:5454`).

## Check

1. Open `https://otw.example.com/api/health`: it shows `{"status":"ok"}`.
2. Sign in and open a chart: prices move. If they stay frozen, your proxy blocks WebSocket or buffers the stream.

::: danger Proxy open to the internet?
Then the app is too. Create your admin account first, use a strong password and turn on [two-factor authentication](/config/security#totp).
:::
