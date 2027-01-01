<div align="center">

# OpenTraderWorld

**你的交易工作台，运行在你自己的机器上。**

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português](README.pt.md) · **中文**

[![Website](https://img.shields.io/badge/website-opentraderworld.com-1f6feb)](https://opentraderworld.com)
[![License](https://img.shields.io/badge/license-FSL--1.1--MIT-blue)](LICENSE)
[![Docs](https://img.shields.io/github/actions/workflow/status/G-OTW/OpenTraderWorld/docs.yml?branch=master&label=docs)](https://g-otw.github.io/OpenTraderWorld/zh/)
[![Docker Compose](https://img.shields.io/badge/deploy-Docker%20Compose-2496ED?logo=docker&logoColor=white)](https://g-otw.github.io/OpenTraderWorld/zh/guide/install)

一个免费、自托管的平台，汇集交易者和投资者每天使用的工具：交易日志、图表、回测、投资组合、新闻和研究。
你的数据留在你自己的机器上，你自己的 AI 智能体可以与你并肩工作。

[**在线演示**](https://demo.opentraderworld.com) ·
[安装](#快速开始) ·
[文档](https://g-otw.github.io/OpenTraderWorld/zh/) ·
[官网](https://opentraderworld.com) ·
[建议新功能](https://opentraderworld.com/suggestions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/charts-dark.gif">
  <img width="80%" alt="图表：从库中添加一个 Pine Script 指标，然后在 BTCUSDT 上画一条趋势线，2×2 工作区" src="docs/public/screenshots/charts-light.gif">
</picture>

</div>

## 目录

- [为什么选择 OpenTraderWorld](#为什么选择-opentraderworld)
- [截图](#截图)
- [模块](#模块)
- [数据与券商](#数据与券商)
- [快速开始](#快速开始)
- [升级](#升级)
- [架构](#架构)
- [社区](#社区)
- [免责声明](#免责声明)
- [许可证](#许可证)

## 为什么选择 OpenTraderWorld

一台 Bloomberg 终端每年约 30,000 美元，它卖的是数据访问权，而不是屏幕。OpenTraderWorld 并不想成为下一个
Bloomberg。它是围绕你自己决策的工作台，使用你已经付费的数据提供商，或者免费的数据源。

- **免费。** 无订阅、无广告、无付费墙、无专业版。
- **私密。** 通过 Docker 运行在你的电脑或服务器上。无需账号、无云端、无遥测。在你主动开放之前，只在
  localhost 上响应。
- **模块化。** 25 个以上模块。保留你用的，移除其余的。
- **AI 由你掌控。** 内置[智能体](https://g-otw.github.io/OpenTraderWorld/zh/modules/agent)使用你自己的提供商，
  另有供外部智能体使用的 [MCP 服务器](https://g-otw.github.io/OpenTraderWorld/zh/config/ai-agents)。两者默认关闭，
  需你手动开启，并按令牌限定权限。
- **自动化，由你控制。** 定时[工作流](https://g-otw.github.io/OpenTraderWorld/zh/modules/automator)用于导入、
  报告、扫描和提醒。未经你开启，任何内容都不会运行或发送。
- **密钥加密封存。** 凭据存放在加密的[保险库](https://g-otw.github.io/OpenTraderWorld/zh/config/settings#vault)中，
  保存后只能写入，绝不会发送到浏览器。
- **7 种语言。** 英语、法语、德语、西班牙语、意大利语、葡萄牙语、中文。

## 截图

截取自本地安装。价格、新闻和回测为真实数据；交易日志、投资组合和基本面数字为示例数据。

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/dashboard-dark.gif">
  <img alt="Dashboard：在 Investor、Trader、Quant 和 Portfolio 工作区之间切换" src="docs/public/screenshots/dashboard-light.gif">
</picture>
<b>Dashboard</b>：每种身份一个工作区，由小组件搭建。
</td>
<td width="50%" valign="top">
<img alt="Agent：助手通过其工具完成一次完整的 AAPL 回测，然后给出与买入持有对比的结论" src="docs/public/screenshots/agent-dark.gif">
<b>Agent</b>：用自然语言提出一个 10 年回测，从头到尾自动完成。
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/backtest-dark.gif">
  <img alt="Backtest：加载策略，添加 AAPL 数据集，运行并阅读报告" src="docs/public/screenshots/backtest-light.gif">
</picture>
<b>Backtest</b>：每笔交易都显示在图表上，并与买入持有对比。
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journal-dark.png">
  <img alt="Trading Journal：权益曲线和绩效统计" src="docs/public/screenshots/journal-light.png">
</picture>
<b>Trading Journal</b>：权益曲线、胜率、R 倍数、行为模式。
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/portfolio-dark.png">
  <img alt="Portfolio Tracker：价值历史、配置环形图和持仓表" src="docs/public/screenshots/portfolio-light.png">
</picture>
<b>Portfolio Tracker</b>：持仓每日估值、盈亏、资产配置、完整流水。
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/quant-dark.png">
  <img alt="Quant Tools：BTCUSDT 风险指标、回撤曲线和收益分布" src="docs/public/screenshots/quant-light.png">
</picture>
<b>Quant Tools</b>：波动率、回撤、VaR、相关性、有效前沿。
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/fundamentals-dark.png">
  <img alt="Fundamentals：美国 CPI 与联邦基金利率在同一宏观图表上" src="docs/public/screenshots/fundamentals-light.png">
</picture>
<b>Fundamentals</b>：宏观序列、财务报表、监管文件、另类数据。
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/automator-dark.gif">
  <img alt="Automator：打开盘前简报工作流及其 AI 步骤，然后查看运行历史" src="docs/public/screenshots/automator-light.gif">
</picture>
<b>Automator</b>：带 AI 步骤和运行历史的定时工作流。
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/news-dark.png">
  <img alt="News：来自 CNBC、Bloomberg、MarketWatch、CoinDesk 和各国央行的市场头条" src="docs/public/screenshots/news-light.png">
</picture>
<b>News</b>：你的 RSS 和 JSON API 订阅源汇成一个可搜索的信息流。
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/routines-dark.png">
  <img alt="Trading Routines：当天的盘前、执行和复盘清单" src="docs/public/screenshots/routines-light.png">
</picture>
<b>Trading Routines</b>：盘前、盘中和复盘清单。
</td>
</tr>
</table>

## 模块

所有模块都随应用一起提供。完整介绍见[模块文档](https://g-otw.github.io/OpenTraderWorld/zh/modules/)。

<table>
<tr>
<td valign="top" width="33%">

**交易**

<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/market-data#backtest">Backtest</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/market-data#histviz">Charts</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#mindset">Mindset</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/config/paper-trading">Paper trading</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/market-data#scanner">Scanner</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/journal">Trading Journal</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/robots">Trading Bots</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#routines">Trading Routines</a>

</td>
<td valign="top" width="33%">

**市场数据与研究**

<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/news-research#community-docs">Community Docs</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/news-research#economics">Economic Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/news-research#findb">FinanceDatabase</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/fundamentals">Fundamentals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/market-data#histdata">Historical Data</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/lab">Lab</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/news-research#mailbox">Mailbox</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/news-research#news">News</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/market-data#options">Options</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/market-data#quant">Quant Tools</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/news-research#resources">Resources</a>

</td>
<td valign="top" width="33%">

**投资组合与资金**

<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/portfolio#mportfolios">Managers' Portfolios</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/portfolio#wealth">MyWealth</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/portfolio#portfolios">Portfolio Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/portfolio#subscriptions">Subscriptions</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/portfolio#taxcalc">Tax Calculator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/portfolio#watchlists">Watchlists</a>

</td>
</tr>
<tr>
<td valign="top" width="33%">

**效率工具**

<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#calendar">Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#editor">Editor</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#goals">Goals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#prompt-store">Prompt Store</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#remindme">RemindMe</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#time">Time Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#todos">ToDo</a>

</td>
<td valign="top" width="33%">

**自动化与 AI**

<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/agent">Agent</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/automator">Automator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/config/ai-agents">MCP 服务器</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/config/settings">通知</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/config/voice">语音控制</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/zh/modules/productivity#webhooks">Webhooks</a>

</td>
</tr>
</table>

## 数据与券商

整个应用共用一份连接器列表：每个提供商账户只需设置一次，凭据加密封存，再授权给使用它的模块。券商账户会导入你的
成交、持仓和订单，并且只在你为其开启 **Trading** 的地方发送订单。

| 提供商 | 市场 | 数据 | 实时 | 交易 |
|---|---|:-:|:-:|:-:|
| **Alpaca** | 股票、加密货币、期权 | ✓ | ✓ | 只读 |
| **Alpha Vantage** | 股票、ETF | ✓ | | |
| **Binance** | 加密货币现货 | ✓ | ✓ | ✓ |
| **Binance USDⓈ-M Futures** | 加密货币永续和期货 | ✓ | ✓ | ✓ |
| **Bitfinex** | 加密货币现货和永续 | ✓ | ✓ | ✓\* |
| **Bitget** | 加密货币现货和 USDT-M 期货 | ✓ | ✓ | ✓\* |
| **Bybit** | 加密货币现货、永续和期货，期权（只读） | ✓ | ✓ | ✓\* |
| **Bybit EU** | 加密货币现货 | ✓ | ✓ | ✓\* |
| **Capital.com** | 外汇、指数、股票、加密货币（差价合约） | ✓ | ✓ | 只读 |
| **Coinbase** | 加密货币现货 | ✓ | ✓ | ✓\* |
| **Deribit** | 加密货币现货、永续、期货和期权 | ✓ | ✓ | ✓\* |
| **EODHD** | 股票、ETF、外汇、加密货币 | ✓ | | |
| **FOREX.com (StoneX)** | 外汇、差价合约 | ✓ | | 只读 |
| **Gate.io** | 加密货币现货和永续 | ✓ | ✓ | ✓\* |
| **Interactive Brokers** | 股票、ETF、加密货币、外汇、指数、期货、期权 | ✓ | ✓ | ✓ |
| **Kraken** | 加密货币现货 | ✓ | ✓ | ✓\* |
| **Kraken Futures** | 加密货币永续和期货 | | | ✓\* |
| **KuCoin** | 加密货币现货 | ✓ | ✓ | ✓\* |
| **KuCoin Futures** | 加密货币永续和期货 | ✓ | ✓ | ✓\* |
| **Massive (Polygon.io)** | 股票、ETF、期权、期货、加密货币、外汇、指数 | ✓ | ✓ | |
| **MEXC** | 加密货币现货和永续 | ✓ | ✓ | ✓\* |
| **NinjaTrader** | 期货 | | | 只读 |
| **OANDA** | 外汇、差价合约 | ✓ | | 只读 |
| **OKX** | 加密货币现货、永续和期货 | ✓ | ✓ | ✓\* |
| **TradeStation** | 股票、ETF、期权、期货、指数 | ✓ | | 只读 |
| **Yahoo Finance** | 股票、ETF、指数、加密货币 | ✓ | | |
| **Paper trading**（由应用运行） | 任何连接器提供的品种 | | | ✓ |

**数据**：历史数据和代码搜索。**实时**：带最优买卖价的实时行情。**交易**：✓ 可从图表发送订单，**只读** 仅读取
成交、持仓和订单。

\* 根据券商文档开发，尚未在真实账户上测试。

> [!WARNING]
> 从图表交易在所有券商上都属于实验功能。真实账户只有在你为其开启 **Live trading** 后才会接受订单，并需设置单笔
> 订单数量上限、单个持仓数量上限和亏损上限。请在券商处核对每一笔订单，从小仓位开始，风险自负。

Interactive Brokers 和 Alpaca 的实时行情取决于你的市场数据订阅；Massive 需要付费套餐。Interactive Brokers
通过你自己的 IB Gateway 或 TWS 运行。详见[连接器](https://g-otw.github.io/OpenTraderWorld/zh/config/connectors)、
[券商账户](https://g-otw.github.io/OpenTraderWorld/zh/config/brokers)和
[交易](https://g-otw.github.io/OpenTraderWorld/zh/config/trading)指南。
缺少某个提供商？[提出需求](https://github.com/G-OTW/OpenTraderWorld/issues)。

## 快速开始

需要在 macOS、Linux 或 Windows 上安装 [Docker](https://g-otw.github.io/OpenTraderWorld/zh/guide/docker)。

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/install.sh | bash
```

安装程序会生成密钥、拉取镜像、启动服务栈，并只显示一次管理员密码。然后打开 **http://localhost:5454**。

- 分步操作：[引导式安装](https://opentraderworld.com/hosting/setup)。
- 使用你自己域名的租用 Debian 或 Ubuntu 服务器：服务器安装程序会加固系统、通过 HTTPS 安装并设置每晚备份，只需一行：
  `curl -fsSL https://get.opentraderworld.com/configure_install.sh | bash -s -- --domain app.example.com`。
  参见[安装指南](https://g-otw.github.io/OpenTraderWorld/zh/guide/install#server-installer)。
- 手动安装、无显示器服务器、局域网、HTTPS、公网访问、备份：
  [安装指南](https://g-otw.github.io/OpenTraderWorld/zh/guide/install)。
- 已经有反向代理（Nginx、Caddy、Traefik、Cloudflare Tunnel）？
  见[反向代理指南](https://g-otw.github.io/OpenTraderWorld/zh/guide/hosting/reverse-proxy)。
- 在局域网中通过 HTTP 打不开页面？浏览器的仅 HTTPS 模式会把 `http://` 改写为 `https://` 并缓存。请为该主机允许
  HTTP，或在 Settings → Network 中切换到 LAN + HTTPS。

**还不想安装？** [在线演示](https://demo.opentraderworld.com)是一个使用真实感数据的共享沙盒，每 15 分钟重置一次。
其中设置、券商和通知功能均已禁用。

## 升级

**Settings → Update app** 会在新版本发布时提醒你。请先备份数据库；数据库迁移会在新版本首次启动时运行。你的
`.env`、`network.env` 和 `dns.env` 会被保留。

在使用服务器安装程序设置的机器上，`otw update` 会完成所有步骤：备份、更新，并在新版本无响应时回滚
（[服务器安装](https://g-otw.github.io/OpenTraderWorld/zh/guide/updating#server-install)）。

<details>
<summary>默认安装（预构建镜像）</summary>

```bash
cd /path/to/opentraderworld
TMP=$(mktemp -d)
curl -fsSL https://codeload.github.com/G-OTW/OpenTraderWorld/tar.gz/master | tar -xz -C "$TMP"
cp -R "$TMP"/*/deploy/. deploy/
rm -rf "$TMP"
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  pull
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d
```

</details>

<details>
<summary>从源码构建（完整克隆）</summary>

每个版本都是全新快照：请重置到该版本，而不是使用 `git pull`。这会丢弃已跟踪文件的本地修改。

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

</details>

详见[升级指南](https://g-otw.github.io/OpenTraderWorld/zh/guide/updating)。

## 架构

| 层 | 技术 |
|---|---|
| 后端 | **Rust**（Axum）：API、调度器、后台任务 |
| 前端 | **SvelteKit** 单页应用 |
| 数据 | **PostgreSQL**，你的数据唯一存放的地方 |
| 代理与 TLS | **Caddy**，自动 HTTPS 证书 |
| 部署 | **Docker Compose** |

```
OpenTraderWorld/
├── install.sh     # 一键安装程序
├── deploy/        # docker-compose 服务栈、setup.sh、Caddy 配置
├── core/          # Rust 工作区（API、存储、调度器、连接器）
├── frontend/      # SvelteKit 应用
├── docs/          # 文档站点（VitePress）
├── fixtures/      # 所有测试套件共享的固定测试输入
├── scripts/       # 校验和一致性检查
├── testbook/      # 在一次性实例上运行的回归测试
└── .github/       # CI 工作流（测试、文档、发布镜像）、issue 模板
```

## 社区

OpenTraderWorld 正在积极开发中，并随着用户反馈不断成长。

- **为仓库点 Star** 并分享：这能帮助其他交易者发现这个项目。
- **提出建议并投票**：前往 [opentraderworld.com/suggestions](https://opentraderworld.com/suggestions)。
- **报告 Bug**：在 [GitHub issues](https://github.com/G-OTW/OpenTraderWorld/issues) 中提交，附上症状和几行日志。
- **撰写指南**：在应用的 Editor 中编写，并提交到 [Community Docs](https://opentraderworld.com/docs)。

| 链接 | 内容 |
|---|---|
| [opentraderworld.com](https://opentraderworld.com) | 项目主页、模块概览、路线图投票 |
| [文档](https://g-otw.github.io/OpenTraderWorld/zh/) | 安装、配置和模块参考 |
| [在线演示](https://demo.opentraderworld.com) | 共享沙盒，每 15 分钟重置 |
| [引导式安装](https://opentraderworld.com/hosting/setup) | 分步设置 |

**借助 AI 开发。** OpenTraderWorld 借助 AI 编程助手开发。每项改动在发布前都由维护者审阅和测试。

## 免责声明

本软件**仅用于教育和信息目的**。它**不**构成任何金融、投资或交易建议。**使用风险自负。**作者及任何关联方对你的
交易或投资结果，或因使用本软件而产生的任何损失或损害，**不承担任何责任**。切勿投入你无法承受损失的资金。软件一定会
有 Bug：本软件按**“原样”提供，不附带任何形式的担保**。你对自己如何使用它以及据此做出的决定负全部责任。

## 许可证

[FSL-1.1-MIT](LICENSE)（Functional Source License）。对所有人免费，包括商业用途、在工作中自托管、修改、再分发和
fork。它唯一不授予的是 **Competing Use**：出售本软件，或将其作为付费产品或托管服务提供给他人。每个版本在发布两年后
转为普通的 **MIT** 许可。

本译文仅供参考；如有出入，以英文版 [README](README.md) 和 [LICENSE](LICENSE) 文件文本为准。
