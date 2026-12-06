# Hinter Ihrem Reverse Proxy

Sie betreiben bereits Nginx, Caddy, Traefik, Nginx Proxy Manager oder einen Cloudflare Tunnel? Stellen Sie OpenTraderWorld dahinter.

## Die Regel

- Ihr Proxy übernimmt HTTPS.
- OpenTraderWorld bleibt im Modus **Nur Localhost** (Einstellungen → Netzwerk) und liefert einfaches HTTP auf Port `5454`.
- Verwenden Sie hinter einem Proxy weder **LAN + HTTPS** noch **Öffentlich**: Beide belegen die Ports 80 und 443, die Ihr Proxy schon nutzt.
- Tragen Sie Ihre Domain unter Einstellungen → Netzwerk → **Domain Ihres Reverse Proxys** ein: KI-Agenten, die sich per OAuth anmelden ([MCP](/de/config/ai-agents)), brauchen sie.

## Wohin Ihr Proxy zeigt

| Ihr Proxy läuft | OpenTraderWorld-Modus | Ziel |
|---|---|---|
| auf demselben Rechner | Nur Localhost | `http://127.0.0.1:5454` |
| in Docker, derselbe Rechner | Nur Localhost | `http://opentraderworld-caddy-1:80` |
| auf einem anderen Rechner | Lokales Netzwerk (LAN) | `http://<IP des Rechners>:5454` |

Ein Proxy in Docker muss dem OpenTraderWorld-Netzwerk beitreten. In der `docker-compose.yml` Ihres Proxys:

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## Beispiele

Ersetzen Sie `otw.example.com` durch Ihre Domain.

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

**Nginx Proxy Manager**, neuer Proxy Host:

| Feld | Wert |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | an |
| Reiter SSL | Zertifikat anfordern, Force SSL an |
| Reiter Advanced | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

Cloudflare lehnt Uploads über 100 MB ab: Stellen Sie eine große Sicherung direkt auf dem Rechner wieder her (`http://localhost:5454`).

## Prüfen

1. Öffnen Sie `https://otw.example.com/api/health`: Die Seite zeigt `{"status":"ok"}`.
2. Melden Sie sich an und öffnen Sie einen Chart: Die Kurse bewegen sich. Stehen sie still, blockiert Ihr Proxy WebSocket oder puffert den Stream.

::: danger Proxy aus dem Internet erreichbar?
Dann ist es die App auch. Legen Sie zuerst Ihr Admin-Konto an, nutzen Sie ein starkes Passwort und aktivieren Sie die [Zwei-Faktor-Authentifizierung](/de/config/security#totp).
:::
