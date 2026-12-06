# Derrière votre reverse proxy

Vous avez déjà Nginx, Caddy, Traefik, Nginx Proxy Manager ou un Cloudflare Tunnel ? Placez OpenTraderWorld derrière.

## La règle

- Votre proxy gère le HTTPS.
- OpenTraderWorld reste en mode **Local uniquement** (Paramètres → Réseau) et sert du HTTP simple sur le port `5454`.
- N'utilisez pas **LAN + HTTPS** ni **Public** derrière un proxy : ces deux modes prennent les ports 80 et 443, déjà utilisés par votre proxy.
- Saisissez votre domaine dans Paramètres → Réseau → **Domaine de votre reverse proxy** : les agents IA qui se connectent avec OAuth ([MCP](/fr/config/ai-agents)) en ont besoin.

## Où pointe votre proxy

| Votre proxy tourne | Mode OpenTraderWorld | Cible |
|---|---|---|
| sur la même machine | Local uniquement | `http://127.0.0.1:5454` |
| dans Docker, même machine | Local uniquement | `http://opentraderworld-caddy-1:80` |
| sur une autre machine | Réseau local (LAN) | `http://<IP de la machine>:5454` |

Un proxy dans Docker doit rejoindre le réseau OpenTraderWorld. Dans le `docker-compose.yml` de votre proxy :

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## Exemples

Remplacez `otw.example.com` par votre domaine.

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

**Nginx Proxy Manager**, nouveau Proxy Host :

| Champ | Valeur |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | activé |
| Onglet SSL | demander un certificat, Force SSL activé |
| Onglet Advanced | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

Cloudflare refuse les envois de plus de 100 Mo : restaurez une grosse sauvegarde depuis la machine elle-même (`http://localhost:5454`).

## Vérifier

1. Ouvrez `https://otw.example.com/api/health` : la page affiche `{"status":"ok"}`.
2. Connectez-vous et ouvrez un graphique : les prix bougent. Sinon, votre proxy bloque le WebSocket ou met le flux en tampon.

::: danger Proxy ouvert sur Internet ?
Alors l'application aussi. Créez d'abord votre compte admin, utilisez un mot de passe solide et activez l'[authentification à deux facteurs](/fr/config/security#totp).
:::
