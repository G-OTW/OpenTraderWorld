# Atrás do seu proxy reverso

Já usa Nginx, Caddy, Traefik, Nginx Proxy Manager ou um Cloudflare Tunnel? Coloque o OpenTraderWorld atrás dele.

## A regra

- Seu proxy cuida do HTTPS.
- O OpenTraderWorld fica no modo **Somente localhost** (Configurações → Rede) e serve HTTP simples na porta `5454`.
- Não use **LAN + HTTPS** nem **Público** atrás de um proxy: os dois ocupam as portas 80 e 443, que seu proxy já usa.
- Informe seu domínio em Configurações → Rede → **Domínio do seu proxy reverso**: os agentes de IA que entram com OAuth ([MCP](/pt/config/ai-agents)) precisam dele.

## Para onde seu proxy aponta

| Seu proxy roda | Modo do OpenTraderWorld | Destino |
|---|---|---|
| na mesma máquina | Somente localhost | `http://127.0.0.1:5454` |
| no Docker, mesma máquina | Somente localhost | `http://opentraderworld-caddy-1:80` |
| em outra máquina | Rede local (LAN) | `http://<IP da máquina>:5454` |

Um proxy no Docker precisa entrar na rede do OpenTraderWorld. No `docker-compose.yml` do seu proxy:

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## Exemplos

Troque `otw.example.com` pelo seu domínio.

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

**Nginx Proxy Manager**, novo Proxy Host:

| Campo | Valor |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | ligado |
| Aba SSL | pedir um certificado, Force SSL ligado |
| Aba Advanced | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

O Cloudflare recusa envios acima de 100 MB: restaure um backup grande na própria máquina (`http://localhost:5454`).

## Verificar

1. Abra `https://otw.example.com/api/health`: a página mostra `{"status":"ok"}`.
2. Entre e abra um gráfico: os preços se mexem. Se ficarem parados, seu proxy bloqueia o WebSocket ou retém o fluxo em buffer.

::: danger Proxy aberto para a internet?
Então o app também está. Crie primeiro sua conta de admin, use uma senha forte e ative a [autenticação em dois fatores](/pt/config/security#totp).
:::
