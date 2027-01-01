<div align="center">

# OpenTraderWorld

**O seu espaço de trading, na sua própria máquina.**

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Italiano](README.it.md) · **Português** · [中文](README.zh.md)

[![Website](https://img.shields.io/badge/website-opentraderworld.com-1f6feb)](https://opentraderworld.com)
[![License](https://img.shields.io/badge/license-FSL--1.1--MIT-blue)](LICENSE)
[![Docs](https://img.shields.io/github/actions/workflow/status/G-OTW/OpenTraderWorld/docs.yml?branch=master&label=docs)](https://g-otw.github.io/OpenTraderWorld/pt/)
[![Docker Compose](https://img.shields.io/badge/deploy-Docker%20Compose-2496ED?logo=docker&logoColor=white)](https://g-otw.github.io/OpenTraderWorld/pt/guide/install)

Uma plataforma gratuita e auto-hospedada que reúne as ferramentas que traders e investidores usam
todos os dias: diário, gráficos, backtesting, carteiras, notícias e pesquisa. Os seus dados ficam
na sua máquina, e o seu próprio agente de IA pode trabalhar ao seu lado.

[**Demo ao vivo**](https://demo.opentraderworld.com) ·
[Instalar](#início-rápido) ·
[Documentação](https://g-otw.github.io/OpenTraderWorld/pt/) ·
[Site](https://opentraderworld.com) ·
[Sugerir uma funcionalidade](https://opentraderworld.com/suggestions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/charts-dark.gif">
  <img width="80%" alt="Gráficos: um indicador Pine Script adicionado a partir da biblioteca e depois uma linha de tendência traçada em BTCUSDT, num espaço 2×2" src="docs/public/screenshots/charts-light.gif">
</picture>

</div>

## Conteúdo

- [Porquê OpenTraderWorld](#porquê-opentraderworld)
- [Capturas de ecrã](#capturas-de-ecrã)
- [Módulos](#módulos)
- [Dados e corretoras](#dados-e-corretoras)
- [Início rápido](#início-rápido)
- [Atualização](#atualização)
- [Arquitetura](#arquitetura)
- [Comunidade](#comunidade)
- [Aviso legal](#aviso-legal)
- [Licença](#licença)

## Porquê OpenTraderWorld

Um Bloomberg Terminal custa cerca de 30 000 $ por ano, e o que vende é acesso, não ecrãs.
OpenTraderWorld não tenta ser o próximo. É o espaço de trabalho em torno das suas próprias
decisões, com os fornecedores de dados que já paga, ou com os gratuitos.

- **Gratuito.** Sem assinatura, sem anúncios, sem paywall, sem plano pro.
- **Privado.** Funciona no seu computador ou servidor com Docker. Sem conta, sem nuvem, sem
  telemetria. Só responde em localhost até o abrir.
- **Modular.** Mais de 25 módulos. Mantenha o que usa, desligue o resto.
- **IA nos seus termos.** Um [agente](https://g-otw.github.io/OpenTraderWorld/pt/modules/agent)
  integrado com o seu próprio fornecedor, e um [servidor MCP](https://g-otw.github.io/OpenTraderWorld/pt/config/ai-agents)
  para agentes externos. Ambos desligados até os ativar, limitados por token.
- **Automatizado, sob o seu controlo.** [Workflows](https://g-otw.github.io/OpenTraderWorld/pt/modules/automator)
  agendados para importações, relatórios, análises e alertas. Nada corre nem é enviado sem que o
  tenha ativado.
- **Segredos selados.** As credenciais ficam num [Cofre](https://g-otw.github.io/OpenTraderWorld/pt/config/settings#vault)
  cifrado, só de escrita depois de guardadas e nunca enviadas ao navegador.
- **7 idiomas.** Inglês, francês, alemão, espanhol, italiano, português, chinês.

## Capturas de ecrã

Capturadas a partir de uma instalação local. Preços, notícias e backtests são reais; os números do
diário, da carteira e dos fundamentais são dados de exemplo.

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/dashboard-dark.gif">
  <img alt="Dashboard: alternar entre os espaços Investor, Trader, Quant e Portfolio" src="docs/public/screenshots/dashboard-light.gif">
</picture>
<b>Dashboard</b>: um espaço para cada papel que assume, construído com widgets.
</td>
<td width="50%" valign="top">
<img alt="Agent: o assistente executa um backtest completo de AAPL com as suas ferramentas e depois escreve o veredicto face ao buy and hold" src="docs/public/screenshots/agent-dark.gif">
<b>Agent</b>: um backtest de 10 anos pedido em linguagem corrente, executado do início ao fim.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/backtest-dark.gif">
  <img alt="Backtest: carregar uma estratégia, adicionar o conjunto de dados AAPL, executá-lo e ler o relatório" src="docs/public/screenshots/backtest-light.gif">
</picture>
<b>Backtest</b>: cada trade no gráfico, comparado com o buy and hold.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journal-dark.png">
  <img alt="Trading Journal: curva de capital e estatísticas de desempenho" src="docs/public/screenshots/journal-light.png">
</picture>
<b>Trading Journal</b>: curva de capital, taxa de acerto, múltiplos R, padrões de comportamento.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/portfolio-dark.png">
  <img alt="Portfolio Tracker: histórico de valor, gráfico de alocação e tabela de posições" src="docs/public/screenshots/portfolio-light.png">
</picture>
<b>Portfolio Tracker</b>: posições avaliadas diariamente, P/L, alocação, registo completo.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/quant-dark.png">
  <img alt="Quant Tools: métricas de risco de BTCUSDT, curva de drawdown e distribuição de retornos" src="docs/public/screenshots/quant-light.png">
</picture>
<b>Quant Tools</b>: volatilidade, drawdown, VaR, correlação, fronteira eficiente.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/fundamentals-dark.png">
  <img alt="Fundamentals: CPI dos EUA e taxa dos Fed funds num único gráfico macro" src="docs/public/screenshots/fundamentals-light.png">
</picture>
<b>Fundamentals</b>: séries macro, demonstrações financeiras, relatórios regulatórios, dados alternativos.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/automator-dark.gif">
  <img alt="Automator: abrir o workflow de briefing pré-mercado, o seu passo de IA e depois o histórico de execuções" src="docs/public/screenshots/automator-light.gif">
</picture>
<b>Automator</b>: workflows agendados com passos de IA e histórico de execuções.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/news-dark.png">
  <img alt="News: manchetes de mercado da CNBC, Bloomberg, MarketWatch, CoinDesk e bancos centrais" src="docs/public/screenshots/news-light.png">
</picture>
<b>News</b>: os seus feeds RSS e API JSON num único fluxo pesquisável.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/routines-dark.png">
  <img alt="Trading Routines: checklists de pré-mercado, execução e revisão do dia" src="docs/public/screenshots/routines-light.png">
</picture>
<b>Trading Routines</b>: checklists de pré-mercado, durante a sessão e de revisão.
</td>
</tr>
</table>

## Módulos

Todos os módulos vêm com a aplicação. Visita completa na [documentação dos módulos](https://g-otw.github.io/OpenTraderWorld/pt/modules/).

<table>
<tr>
<td valign="top" width="33%">

**Trading**

<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/market-data#backtest">Backtest</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/market-data#histviz">Charts</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#mindset">Mindset</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/config/paper-trading">Paper trading</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/market-data#scanner">Scanner</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/journal">Trading Journal</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/robots">Trading Bots</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#routines">Trading Routines</a>

</td>
<td valign="top" width="33%">

**Dados de mercado e pesquisa**

<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/news-research#community-docs">Community Docs</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/news-research#economics">Economic Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/news-research#findb">FinanceDatabase</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/fundamentals">Fundamentals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/market-data#histdata">Historical Data</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/lab">Lab</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/news-research#mailbox">Mailbox</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/news-research#news">News</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/market-data#options">Options</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/market-data#quant">Quant Tools</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/news-research#resources">Resources</a>

</td>
<td valign="top" width="33%">

**Carteiras e finanças**

<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/portfolio#mportfolios">Managers' Portfolios</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/portfolio#wealth">MyWealth</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/portfolio#portfolios">Portfolio Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/portfolio#subscriptions">Subscriptions</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/portfolio#taxcalc">Tax Calculator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/portfolio#watchlists">Watchlists</a>

</td>
</tr>
<tr>
<td valign="top" width="33%">

**Produtividade**

<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#calendar">Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#editor">Editor</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#goals">Goals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#prompt-store">Prompt Store</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#remindme">RemindMe</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#time">Time Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#todos">ToDo</a>

</td>
<td valign="top" width="33%">

**Automação e IA**

<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/agent">Agent</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/automator">Automator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/config/ai-agents">Servidor MCP</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/config/settings">Notificações</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/config/voice">Controlo por voz</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/pt/modules/productivity#webhooks">Webhooks</a>

</td>
</tr>
</table>

## Dados e corretoras

Uma única lista de conectores para toda a aplicação: cada conta de fornecedor é configurada uma
vez, com as credenciais seladas, e atribuída aos módulos que a usam. Uma conta de corretora importa
as suas execuções, posições e ordens, e só envia ordens onde ativar **Trading** para ela.

| Fornecedor | Mercados | Dados | Tempo real | Trading |
|---|---|:-:|:-:|:-:|
| **Alpaca** | ações, cripto, opções | ✓ | ✓ | leitura |
| **Alpha Vantage** | ações, ETF | ✓ | | |
| **Binance** | cripto spot | ✓ | ✓ | ✓ |
| **Binance USDⓈ-M Futures** | perpétuos e futuros cripto | ✓ | ✓ | ✓ |
| **Bitfinex** | cripto spot e perpétuos | ✓ | ✓ | ✓\* |
| **Bitget** | cripto spot e futuros USDT-M | ✓ | ✓ | ✓\* |
| **Bybit** | cripto spot, perpétuos e futuros, opções (leitura) | ✓ | ✓ | ✓\* |
| **Bybit EU** | cripto spot | ✓ | ✓ | ✓\* |
| **Capital.com** | FX, índices, ações, cripto (CFD) | ✓ | ✓ | leitura |
| **Coinbase** | cripto spot | ✓ | ✓ | ✓\* |
| **Deribit** | cripto spot, perpétuos, futuros e opções | ✓ | ✓ | ✓\* |
| **EODHD** | ações, ETF, FX, cripto | ✓ | | |
| **FOREX.com (StoneX)** | FX, CFD | ✓ | | leitura |
| **Gate.io** | cripto spot e perpétuos | ✓ | ✓ | ✓\* |
| **Interactive Brokers** | ações, ETF, cripto, FX, índices, futuros, opções | ✓ | ✓ | ✓ |
| **Kraken** | cripto spot | ✓ | ✓ | ✓\* |
| **Kraken Futures** | perpétuos e futuros cripto | | | ✓\* |
| **KuCoin** | cripto spot | ✓ | ✓ | ✓\* |
| **KuCoin Futures** | perpétuos e futuros cripto | ✓ | ✓ | ✓\* |
| **Massive (Polygon.io)** | ações, ETF, opções, futuros, cripto, FX, índices | ✓ | ✓ | |
| **MEXC** | cripto spot e perpétuos | ✓ | ✓ | ✓\* |
| **NinjaTrader** | futuros | | | leitura |
| **OANDA** | FX, CFD | ✓ | | leitura |
| **OKX** | cripto spot, perpétuos e futuros | ✓ | ✓ | ✓\* |
| **TradeStation** | ações, ETF, opções, futuros, índices | ✓ | | leitura |
| **Yahoo Finance** | ações, ETF, índices, cripto | ✓ | | |
| **Paper trading** (gerido pela aplicação) | tudo o que um conector fornece | | | ✓ |

**Dados**: histórico e pesquisa de símbolos. **Tempo real**: preços em direto com melhor bid e
ask. **Trading**: ✓ envia ordens a partir do gráfico, **leitura** lê apenas execuções, posições e
ordens.

\* Desenvolvido a partir da documentação da corretora, ainda não testado numa conta real.

> [!WARNING]
> O trading a partir do gráfico é experimental em todas as corretoras. Uma conta real só aceita
> ordens depois de ativar **Live trading** para ela, com um limite de tamanho por ordem, um limite
> de tamanho por posição e um limite de perda. Verifique cada ordem na sua corretora, comece com
> pouco e negoceie por sua conta e risco.

O tempo real na Interactive Brokers e na Alpaca depende da sua assinatura de dados de mercado; na
Massive exige um plano pago. A Interactive Brokers funciona através do seu próprio IB Gateway ou
TWS. Detalhes nos guias de [conectores](https://g-otw.github.io/OpenTraderWorld/pt/config/connectors),
[contas de corretora](https://g-otw.github.io/OpenTraderWorld/pt/config/brokers) e
[trading](https://g-otw.github.io/OpenTraderWorld/pt/config/trading).
Falta um fornecedor? [Peça-o](https://github.com/G-OTW/OpenTraderWorld/issues).

## Início rápido

Requer [Docker](https://g-otw.github.io/OpenTraderWorld/pt/guide/docker) em macOS, Linux ou Windows.

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/install.sh | bash
```

O instalador gera os segredos, descarrega as imagens, arranca a stack e mostra a sua palavra-passe
de administrador uma única vez. Depois abra **http://localhost:5454**.

- Passo a passo: [instalação guiada](https://opentraderworld.com/hosting/setup).
- Um servidor Debian ou Ubuntu alugado com o seu próprio domínio: o instalador de servidor reforça
  a segurança da máquina, instala em HTTPS e configura cópias de segurança noturnas, numa linha:
  `curl -fsSL https://get.opentraderworld.com/configure_install.sh | bash -s -- --domain app.example.com`.
  Consulte o [guia de instalação](https://g-otw.github.io/OpenTraderWorld/pt/guide/install#server-installer).
- Instalação manual, servidores sem ecrã, LAN, HTTPS, exposição pública, cópias de segurança:
  [guia de instalação](https://g-otw.github.io/OpenTraderWorld/pt/guide/install).
- Já tem um proxy reverso (Nginx, Caddy, Traefik, Cloudflare Tunnel)?
  Veja o [guia de proxy reverso](https://g-otw.github.io/OpenTraderWorld/pt/guide/hosting/reverse-proxy).
- A página não carrega em HTTP na sua rede local? O modo só HTTPS do navegador reescreve `http://`
  em `https://` e guarda-o em cache. Permita HTTP para esse anfitrião, ou mude para LAN + HTTPS em
  Settings → Network.

**Ainda não quer instalar?** A [demo ao vivo](https://demo.opentraderworld.com) é uma sandbox
partilhada com dados realistas, reposta a cada 15 minutos. As definições, corretoras e notificações
estão desativadas.

## Atualização

**Settings → Update app** avisa quando sai uma nova versão. Faça primeiro uma cópia de segurança
da base de dados; as migrações correm no primeiro arranque da nova versão. Os seus `.env`,
`network.env` e `dns.env` são mantidos.

Numa máquina configurada com o instalador de servidor, `otw update` faz tudo: cópia de segurança,
atualização e reversão se a nova versão não responder
([instalação em servidor](https://g-otw.github.io/OpenTraderWorld/pt/guide/updating#server-install)).

<details>
<summary>Instalação predefinida (imagens pré-compiladas)</summary>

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
<summary>Compilação a partir do código-fonte (clone completo)</summary>

As versões são snapshots novos: reponha para a versão em vez de usar `git pull`. Isto descarta as
alterações locais em ficheiros versionados.

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

</details>

Detalhes no [guia de atualização](https://g-otw.github.io/OpenTraderWorld/pt/guide/updating).

## Arquitetura

| Camada | Tecnologia |
|---|---|
| Backend | **Rust** (Axum): API, agendador, tarefas em segundo plano |
| Frontend | Aplicação de página única **SvelteKit** |
| Dados | **PostgreSQL**, o único lugar onde vivem os seus dados |
| Proxy e TLS | **Caddy**, certificados HTTPS automáticos |
| Implementação | **Docker Compose** |

```
OpenTraderWorld/
├── install.sh     # instalador num só comando
├── deploy/        # stack docker-compose, setup.sh, configuração do Caddy
├── core/          # workspace Rust (API, armazenamento, agendador, conectores)
├── frontend/      # aplicação SvelteKit
├── docs/          # site de documentação (VitePress)
├── fixtures/      # entradas de teste fixas partilhadas por todas as suites
├── scripts/       # verificações de validação e paridade
├── testbook/      # testes de não regressão numa instância descartável
└── .github/       # workflows de CI (testes, docs, imagens de release), modelos de issues
```

## Comunidade

OpenTraderWorld está em desenvolvimento ativo e cresce com o feedback dos utilizadores.

- **Dê uma estrela ao repositório** e partilhe-o: ajuda outros traders a encontrar o projeto.
- **Sugira e vote** em funcionalidades em [opentraderworld.com/suggestions](https://opentraderworld.com/suggestions).
- **Reporte bugs** nas [issues do GitHub](https://github.com/G-OTW/OpenTraderWorld/issues), com o sintoma e algumas linhas de log.
- **Escreva um guia** no Editor da aplicação e submeta-o às [Community Docs](https://opentraderworld.com/docs).

| Link | O que vai encontrar |
|---|---|
| [opentraderworld.com](https://opentraderworld.com) | Página do projeto, visão geral dos módulos, votação do roadmap |
| [Documentação](https://g-otw.github.io/OpenTraderWorld/pt/) | Instalação, configuração e referência dos módulos |
| [Demo ao vivo](https://demo.opentraderworld.com) | Sandbox partilhada, reposta a cada 15 minutos |
| [Instalação guiada](https://opentraderworld.com/hosting/setup) | Configuração, passo a passo |

**Desenvolvido com IA.** O OpenTraderWorld é desenvolvido com assistentes de programação com IA. Cada mudança é revisada e testada pelo mantenedor antes do lançamento.

## Aviso legal

Este software destina-se **exclusivamente a fins educativos e informativos**. **Não** constitui
aconselhamento financeiro, de investimento ou de trading. **USE-O POR SUA CONTA E RISCO.** O autor
e quaisquer afiliados **não assumem qualquer responsabilidade** pelos seus resultados de trading ou
investimento, nem por perdas ou danos resultantes da utilização deste software. Nunca arrisque
dinheiro que não pode perder. Haverá bugs: o software é fornecido **"tal como está", sem garantia
de qualquer tipo**. Só o utilizador é responsável pela forma como o usa e pelas decisões que toma
com ele.

## Licença

[FSL-1.1-MIT](LICENSE) (Functional Source License). Gratuito para todos, incluindo uso comercial,
auto-hospedagem no trabalho, modificação, redistribuição e forks. A única coisa que não concede é
um **Competing Use**: vender o software, ou oferecê-lo a terceiros como produto pago ou serviço
alojado. Cada versão passa a **MIT** simples dois anos após a sua publicação.

Esta tradução é fornecida a título informativo; em caso de divergência, prevalecem a versão em
inglês do [README](README.md) e o texto do ficheiro [LICENSE](LICENSE).
