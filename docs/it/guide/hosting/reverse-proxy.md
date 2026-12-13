# Dietro il vostro reverse proxy

Usate già Nginx, Caddy, Traefik, Nginx Proxy Manager o un Cloudflare Tunnel? Mettete OpenTraderWorld dietro.

## La regola

- Il vostro proxy gestisce l'HTTPS.
- OpenTraderWorld resta in modalità **Solo localhost** (Impostazioni → Rete) e serve HTTP semplice sulla porta `5454`.
- Non usate **LAN + HTTPS** né **Pubblico** dietro un proxy: entrambi occupano le porte 80 e 443, già usate dal vostro proxy.
- Inserite il vostro dominio in Impostazioni → Rete → **Dominio del vostro reverse proxy**: serve agli agenti IA che accedono con OAuth ([MCP](/it/config/ai-agents)).

## Dove punta il vostro proxy

| Il vostro proxy gira | Modalità OpenTraderWorld | Destinazione |
|---|---|---|
| sulla stessa macchina | Solo localhost | `http://127.0.0.1:5454` |
| in Docker, stessa macchina | Solo localhost | `http://opentraderworld-caddy-1:80` |
| su un'altra macchina | Rete locale (LAN) | `http://<IP della macchina>:5454` |

Un proxy in Docker deve unirsi alla rete di OpenTraderWorld. Nel `docker-compose.yml` del vostro proxy:

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## Esempi

Sostituite `otw.example.com` con il vostro dominio.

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

**Nginx Proxy Manager**, nuovo Proxy Host:

| Campo | Valore |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | attivo |
| Scheda SSL | richiedere un certificato, Force SSL attivo |
| Scheda Advanced | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

Cloudflare rifiuta i caricamenti oltre 100 MB: ripristinate un backup grande dalla macchina stessa (`http://localhost:5454`).

## Verificare

1. Aprite `https://otw.example.com/api/health`: mostra `{"status":"ok"}`.
2. Accedete e aprite un grafico: i prezzi si muovono. Se restano fermi, il vostro proxy blocca il WebSocket o bufferizza il flusso.

::: danger Proxy aperto a Internet?
Allora lo è anche l'app. Create prima il vostro account admin, usate una password robusta e attivate l'[autenticazione a due fattori](/it/config/security#totp).
:::
