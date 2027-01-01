# Demo mode

There is a public sandbox at **[demo.opentraderworld.com](https://demo.opentraderworld.com)**: the real app, seeded with sample data, shared by everyone, and reset every **15 minutes**. Nothing to install, nothing to sign up for; you land signed in as `demo`.

This page explains what that mode is, so you know what you're looking at, and so you can run one yourself if you want to show the app to someone.

## What it is

Demo mode is a posture the backend adopts when it starts with `OTW_DEMO=1`. **It is never enabled implicitly**: a normal install is untouched by everything below.

- **The database resets on the quarter hour.** The seed is restored from a template, so anything you change is gone at :00, :15, :30 or :45. The in-app banner counts down to the next one.
- **You are signed in automatically** as the `demo` account. There is no password to guess, and no account to create.
- **Everyone shares one database.** Other visitors' trades, notes and conversations are visible, and yours are visible to them. Don't type anything you wouldn't publish.

## What is blocked

The gate is **default-deny**: a request must match an explicit allowlist or it is refused with `demo_disabled`. A route nobody thought about is closed, not open, the same rule the [MCP catalog](/config/ai-agents) follows.

Broadly (examples, not the full list):

| Blocked | Read-only | Full |
|---|---|---|
| Setup, logout, account & password, network, backup, update, data wipe, module install/detach, **the vault**, brokers, paper trading, external control, inbound webhooks (`/api/hooks`), the MCP endpoint itself, notification channels, FinanceDatabase install, provider downloads | **The Automator**, **Trading Bots**, the Webhooks module, data connectors, feeds, files, managers' portfolios, MCP settings & tokens, API rate, stored datasets, agent providers, memories and skills | Journal, backtest, quant, portfolios, calendar, todos, goals, editor & databases, prompts, resources, subscriptions, taxcalc, time, dashboard, search, agent chat |

So you can log a trade, run a backtest and talk to the assistant; you cannot change the network mode, mint a token, take the database, or make the box fetch from a metered provider on your behalf.

Three of those deserve a word:

- **The vault** is closed outright. It is the one store whose whole purpose is holding credentials, and this database is shared and public.
- **The Automator** is read-only: the graph, its saved revisions and its run history can be browsed, but saving, testing, running or scheduling a workflow answers `demo_disabled`. A workflow reaches whatever its token grants and can call any URL, which is exactly what a public sandbox must not offer.
- **Trading Bots** is read-only: two seeded bots on a demo paper account, one scaled down by its guard and one paused by its guard, show a bot's page. Neither is armed nor runs, and creating, running or arming a bot answers `demo_disabled`.

Chat messages are also capped at 2000 characters.

## Per-visitor quotas

The expensive endpoints cost real money, so each carries **two** budgets: a per-visitor slice, and a global ceiling on top. Per-IP alone wouldn't cap the spend; global alone would let one scripted visitor lock everyone out.

| | Per visitor | Across the demo | Window |
|---|---|---|---|
| **Agent runs** | 3 | 8 | 10 minutes |
| **Agent runs** | 10 | 40 | 24 hours |
| **Backtests & sweeps** | 10 | 30 | 10 minutes |
| **Chart series reads** | 120 | 600 | 10 minutes |

The assistant runs on a **shared key pinned to a free model**, resolved at boot; long-term memory and external MCP servers are off.

## Running your own

The demo has its own stack in `deploy/demo/`, separate from a normal install. It builds from source, so it needs a full clone of the repository. After the copy, fill `POSTGRES_PASSWORD` (`openssl rand -hex 24`) and `OTW_SECRET_KEY` (`openssl rand -hex 32`) in `.env`: compose refuses to start without them.

```bash
cd deploy/demo
cp .env.example .env                              # throwaway values only
docker compose -f docker-compose.demo.yml up -d --build
./reset.sh --init                                 # build the seed template once, then reset
```

Then reset it every 15 minutes from the host's crontab, on the quarter hour to match the countdown the app shows:

```
*/15 * * * * /path/to/deploy/demo/reset.sh
```

Rebuild the seed template once a week as well. Prices, bars, news and relative dates are those of the day it was built, and the quarter-hour reset only restores it:

```
7 4 * * 0 /path/to/deploy/demo/reset.sh --init
```

That stack runs core with `OTW_DEMO=1`. Two optional keys go in `deploy/demo/.env`: `OTW_DEMO_LLM_KEY`, the shared OpenRouter key the assistant runs on, and `OTW_DEMO_AV_KEY`, an Alpha Vantage key that turns on the news sentiment feed (read when the seed is built). Without the first the assistant cannot answer; without the second that feed stays off.

Caddy publishes ports 80 and 443 on every interface (`0.0.0.0`) by default. For a local test, set `OTW_DEMO_BIND=127.0.0.1` and other ports with `OTW_DEMO_PORT` and `OTW_DEMO_HTTPS_PORT`. To host it publicly, `OTW_DOMAIN` is the public hostname (Caddy then gets a Let's Encrypt certificate) and `OTW_IMAGE_TAG` pins a released image tag instead of `latest`. `deploy/demo/.env.example` describes each line.

Outside that stack, the same pieces are:

```bash
OTW_DEMO=1        # in the core service's environment
otw-core --seed-demo   # once, against a scratch database
```

The seed is public: it ships in the repo, contains no secrets, and short-circuits if a `demo` user already exists. The reset is a `CREATE DATABASE … TEMPLATE` restore driven from the host, not by the app.

::: warning Don't point demo mode at your data
The seed writes into whatever `DATABASE_URL` names, and the reset restores over it. Use a scratch database.
:::
