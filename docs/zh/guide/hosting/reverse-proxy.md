# 放在你的反向代理后面

已经在用 Nginx、Caddy、Traefik、Nginx Proxy Manager 或 Cloudflare Tunnel？把 OpenTraderWorld 放在它后面。

## 规则

- HTTPS 由你的代理负责。
- OpenTraderWorld 保持 **仅本机** 模式（设置 → 网络），在端口 `5454` 上提供普通 HTTP。
- 代理后面不要用 **LAN + HTTPS** 或 **公开** 模式：这两种模式会占用 80 和 443 端口，而你的代理已经在用。
- 在 设置 → 网络 → **反向代理的域名** 中填写你的域名：通过 OAuth 登录的 AI 代理（[MCP](/zh/config/ai-agents)）需要它。

## 代理指向哪里

| 代理运行在 | OpenTraderWorld 模式 | 目标 |
|---|---|---|
| 同一台机器 | 仅本机 | `http://127.0.0.1:5454` |
| 同一台机器的 Docker 里 | 仅本机 | `http://opentraderworld-caddy-1:80` |
| 另一台机器 | 局域网（LAN） | `http://<机器 IP>:5454` |

Docker 里的代理必须加入 OpenTraderWorld 的网络。在代理的 `docker-compose.yml` 中：

```yaml
services:
  proxy:              # your proxy service
    networks: [default, otw]

networks:
  otw:
    name: opentraderworld_default
    external: true
```

## 示例

把 `otw.example.com` 换成你的域名。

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

**Nginx Proxy Manager**，新建 Proxy Host：

| 字段 | 值 |
|---|---|
| Domain Names | `otw.example.com` |
| Scheme / Forward Hostname / Port | `http` / `opentraderworld-caddy-1` / `80` |
| Websockets Support | 开启 |
| SSL 标签页 | 申请证书，开启 Force SSL |
| Advanced 标签页 | `client_max_body_size 600m;`<br>`proxy_buffering off;` |

Cloudflare 拒绝超过 100 MB 的上传：大的备份请在本机恢复（`http://localhost:5454`）。

## 检查

1. 打开 `https://otw.example.com/api/health`：页面显示 `{"status":"ok"}`。
2. 登录并打开一个图表：价格在跳动。如果不动，说明代理拦截了 WebSocket 或缓冲了数据流。

::: danger 代理对互联网开放？
那应用也对外开放了。先创建管理员账户，使用强密码，并开启[双因素认证](/zh/config/security#totp)。
:::
