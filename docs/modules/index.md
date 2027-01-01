# Modules overview

OpenTraderWorld is a set of **modules**, feature bundles you switch on individually in **Settings → Modules**. Everything ships with the app; installing a module makes it appear in the module switcher (top left) and on the dashboard. Detach a module to hide it again (its data is kept unless you delete it too).

The [dashboard, search and notifications](/modules/dashboard) sit above all of them and are always there.

[Insights](/modules/journal#insights) is a shared page rather than a module, opened from the Trading Journal, Backtest and Trading Bots.

## Dependencies

Some modules build on **Historical Data**'s dataset catalogue and need it installed:

```
Historical Data ──▶ Charts
                ──▶ Backtest ──▶ Trading Bots
                ──▶ Quant Tools
                ──▶ Scanner
                ──▶ Lab
```

Trading Bots needs **Backtest** installed: a bot runs a Backtest strategy forward.

Webhooks needs **RemindMe** installed.

Lab needs **Historical Data** and the **Editor** installed: its universes are lists of datasets and its tables are Editor databases.

Everything else is independent, though some modules integrate when both are installed (e.g. Tax Calculator can import Trading Journal PnL; MyWealth can link a Portfolio Tracker portfolio and read its value live; Calendar can display ToDos, Goals and Reminders).

Historical Data, Charts, Quant Tools, Options, Watchlists, Portfolio Tracker, Fundamentals, Scanner, Trading Bots and the Trading Journal also share one list of **[data connectors](/config/connectors)**: a provider account is created once and granted to the modules that may use it.

## All modules

### Trading

| Module | What it does |
|---|---|
| [Trading Journal](/modules/journal) | Trade log with templates, fee schedules, multi-currency FX and performance stats. |
| [Trading Bots](/modules/robots) | Backtest strategies running forward, simulated or on a broker account, with a capital policy, guards and a dashboard per bot. |
| [Trading Routines](/modules/productivity#routines) | Recurring session checklists: pre-market prep, in-session discipline, post-market review. |
| [Mindset](/modules/productivity#mindset) | Daily mood & discipline check-ins with a progress dashboard. |

### Market data & analysis

| Module | What it does |
|---|---|
| [Historical Data](/modules/market-data#histdata) | Download OHLCV history from multiple providers into local datasets. |
| [Charts](/modules/charts) | A workspace of charts in 18 types (candles, Heikin Ashi, Renko, Kagi…) with indicators, Pine Script v5/v6 compatible scripts, drawings, comparisons and server-watched alerts, live or on demand, on any instrument a connector serves. |
| [Backtest](/modules/market-data#backtest) | Rule-based strategy backtester with sizing, costs and full stats. |
| [Quant Tools](/modules/market-data#quant) | Risk, statistics, volatility and regimes of a dataset; pairs, baskets and factor regression; overfitting tests on saved backtests; sizing, calculators, futures curves and option volatility surfaces. |
| [Options](/modules/market-data#options) | Option chains from Interactive Brokers, Massive or Alpaca, American pricing with cash dividends, and a multi-leg builder with payoff, margin estimate and assignment warnings. No orders are sent. |
| [Scanner](/modules/market-data#scanner) | Scans instruments and hives of them with reusable signals on each closed bar, and notifies the hits. |
| [Fundamentals](/modules/fundamentals) | Macro series, company statements, SEC filings, transcripts, ETFs, a market calendar and alternative data from primary sources and the aggregators you connect. |

### Portfolios & money

| Module | What it does |
|---|---|
| [Watchlists](/modules/portfolio#watchlists) | Symbol watchlists with live prices, day changes, sparklines and notes. |
| [Portfolio Tracker](/modules/portfolio#portfolios) | Live value, cash and income ledger, performance against the risk taken, allocation drift and stress testing. |
| [MyWealth](/modules/portfolio#wealth) | Net worth across everything you own and owe, with portfolios read live rather than copied. |
| [Managers' Portfolios](/modules/portfolio#mportfolios) | Superinvestor 13F holdings, browsable and snapshotable. |
| [Tax Calculator](/modules/portfolio#taxcalc) | Trading & investing tax estimates from country templates. |
| [Subscriptions](/modules/portfolio#subscriptions) | Recurring subscriptions and spend overview. |

### News & research

| Module | What it does |
|---|---|
| [News](/modules/news-research#news) | RSS & JSON-API news aggregator with polling dashboards. |
| [Mailbox](/modules/news-research#mailbox) | Newsletters, market news and broker mail read from your own IMAP mailbox, tracker-free. |
| [Economic Calendar](/modules/news-research#economics) | Upcoming macro events. |
| [FinanceDatabase](/modules/news-research#findb) | Search 300,000+ instruments locally; organize favorites in folders. |
| [Resources](/modules/news-research#resources) | Bookmark library for books, links and references. |
| [Community Docs](/modules/news-research#community-docs) | Community-written guides, synced and readable offline. |

### Notes & organization

| Module | What it does |
|---|---|
| [Editor](/modules/productivity#editor) | Rich document editor with folders and table/kanban/gallery databases. |
| [ToDo](/modules/productivity#todos) | Task list with due dates and categories. |
| [Goals](/modules/productivity#goals) | Goals with metric tracking and deadlines. |
| [Calendar](/modules/productivity#calendar) | Personal event calendar; overlays reminders, todos and goals. |
| [RemindMe](/modules/productivity#remindme) | Reminders with in-app notifications and email/Telegram/Slack/Discord channels. |
| [Time Tracker](/modules/productivity#time) | Project timers with budgets and hourly-rate value. |
| [Prompt Store](/modules/productivity#prompt-store) | Searchable library of reusable AI prompts, tagged, rated and versioned. |
| [Webhooks](/modules/productivity#webhooks) | Private inbound URLs that turn external alerts into notifications, Automator workflow runs or bars pushed into a custom Historical Data source. |
| [Automator](/modules/automator) | Workflows over your own API and the outside world, by hand or on a schedule. |

### AI

| Module | What it does |
|---|---|
| [Agent](/modules/agent) | Built-in AI chat assistant (bring your own provider) that can also act on your data via MCP, with memory, skills and external MCP servers. |
| [Lab](/modules/lab) | Research workbench: studies that gather assets, statistics, signal scans, backtests, tables, downloaded files and a report, run by hand or by an agent. |
