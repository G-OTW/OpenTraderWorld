# Detrás de su proxy inverso

¿Ya usa Nginx, Caddy, Traefik, Nginx Proxy Manager o un Cloudflare Tunnel? Ponga OpenTraderWorld detrás.

## La regla

- Su proxy gestiona el HTTPS.
- OpenTraderWorld se queda en modo **Solo localhost** (Ajustes → Red) y sirve HTTP simple en el puerto `5454`.
- No use **LAN + HTTPS** ni **Público** detrás de un proxy: ambos ocupan los puertos 80 y 443, que su proxy ya usa.
- Indique su dominio en Ajustes → Red → **Dominio de su proxy inverso**: los agentes de IA que inician sesión con OAuth ([MCP](/es/config/ai-agents)) lo necesitan.

## Adónde apunta su proxy

| Su proxy funciona | Modo de OpenTraderWorld | Destino |
|---|---|---|
| en la misma máquina | Solo localhost | `http://127.0.0.1:5454` |
| en Docker, misma máquina | Solo localhost | `http://opentraderworld-caddy-1:80` |
| en otra máquina | Red local (LAN) | `http://<IP de la máquina>:5454` |

Un proxy en Docker debe unirse a la red de OpenTraderWorld. En el `docker-compose.yml` de su proxy:

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## Ejemplos

Sustituya `otw.example.com` por su dominio.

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

**Nginx Proxy Manager**, nuevo Proxy Host:

| Campo | Valor |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | activado |
| Pestaña SSL | solicitar un certificado, Force SSL activado |
| Pestaña Advanced | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

Cloudflare rechaza subidas de más de 100 MB: restaure una copia grande desde la propia máquina (`http://localhost:5454`).

## Comprobar

1. Abra `https://otw.example.com/api/health`: muestra `{"status":"ok"}`.
2. Inicie sesión y abra un gráfico: los precios se mueven. Si se quedan quietos, su proxy bloquea el WebSocket o almacena el flujo en búfer.

::: danger ¿Proxy abierto a Internet?
Entonces la aplicación también. Cree primero su cuenta de administrador, use una contraseña fuerte y active la [autenticación en dos factores](/es/config/security#totp).
:::
