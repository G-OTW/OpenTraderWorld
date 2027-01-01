<div align="center">

# OpenTraderWorld

**Il tuo spazio di trading, sulla tua macchina.**

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Italiano** · [Português](README.pt.md) · [中文](README.zh.md)

[![Website](https://img.shields.io/badge/website-opentraderworld.com-1f6feb)](https://opentraderworld.com)
[![License](https://img.shields.io/badge/license-FSL--1.1--MIT-blue)](LICENSE)
[![Docs](https://img.shields.io/github/actions/workflow/status/G-OTW/OpenTraderWorld/docs.yml?branch=master&label=docs)](https://g-otw.github.io/OpenTraderWorld/it/)
[![Docker Compose](https://img.shields.io/badge/deploy-Docker%20Compose-2496ED?logo=docker&logoColor=white)](https://g-otw.github.io/OpenTraderWorld/it/guide/install)

Una piattaforma gratuita e self-hosted che riunisce gli strumenti che trader e investitori usano
ogni giorno: diario, grafici, backtest, portafogli, notizie e ricerca. I tuoi dati restano sulla
tua macchina, e il tuo agente IA può lavorare al tuo fianco.

[**Demo dal vivo**](https://demo.opentraderworld.com) ·
[Installa](#avvio-rapido) ·
[Documentazione](https://g-otw.github.io/OpenTraderWorld/it/) ·
[Sito web](https://opentraderworld.com) ·
[Suggerisci una funzione](https://opentraderworld.com/suggestions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/charts-dark.gif">
  <img width="80%" alt="Grafici: un indicatore Pine Script aggiunto dalla libreria, poi una trendline tracciata su BTCUSDT, in uno spazio 2×2" src="docs/public/screenshots/charts-light.gif">
</picture>

</div>

## Indice

- [Perché OpenTraderWorld](#perché-opentraderworld)
- [Screenshot](#screenshot)
- [Moduli](#moduli)
- [Dati e broker](#dati-e-broker)
- [Avvio rapido](#avvio-rapido)
- [Aggiornamento](#aggiornamento)
- [Architettura](#architettura)
- [Community](#community)
- [Avvertenze](#avvertenze)
- [Licenza](#licenza)

## Perché OpenTraderWorld

Un Bloomberg Terminal costa circa 30.000 $ all'anno, e ciò che vende è l'accesso, non gli
schermi. OpenTraderWorld non cerca di essere il prossimo. È lo spazio di lavoro intorno alle tue
decisioni, con i fornitori di dati che già paghi, o con quelli gratuiti.

- **Gratuito.** Nessun abbonamento, nessuna pubblicità, nessun paywall, nessun piano pro.
- **Privato.** Gira sul tuo computer o server con Docker. Nessun account, nessun cloud, nessuna
  telemetria. Risponde solo su localhost finché non lo apri.
- **Modulare.** Oltre 25 moduli. Tieni ciò che usi, scollega il resto.
- **L'IA alle tue condizioni.** Un [agente](https://g-otw.github.io/OpenTraderWorld/it/modules/agent)
  integrato con il tuo provider, e un [server MCP](https://g-otw.github.io/OpenTraderWorld/it/config/ai-agents)
  per gli agenti esterni. Entrambi spenti finché non li attivi, limitati da token.
- **Automatizzato, sotto il tuo controllo.** [Workflow](https://g-otw.github.io/OpenTraderWorld/it/modules/automator)
  pianificati per importazioni, report, scansioni e avvisi. Nulla viene eseguito o inviato se non
  l'hai attivato.
- **Segreti sigillati.** Le credenziali stanno in una [Cassaforte](https://g-otw.github.io/OpenTraderWorld/it/config/settings#vault)
  cifrata, in sola scrittura una volta salvate e mai inviate al browser.
- **7 lingue.** Inglese, francese, tedesco, spagnolo, italiano, portoghese, cinese.

## Screenshot

Acquisiti da un'installazione locale. Prezzi, notizie e backtest sono reali; i dati di diario,
portafoglio e fondamentali sono dati di esempio.

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/dashboard-dark.gif">
  <img alt="Dashboard: passaggio tra gli spazi Investor, Trader, Quant e Portfolio" src="docs/public/screenshots/dashboard-light.gif">
</picture>
<b>Dashboard</b>: uno spazio per ogni ruolo che ricopri, costruito con widget.
</td>
<td width="50%" valign="top">
<img alt="Agent: l'assistente esegue un backtest completo su AAPL con i suoi strumenti, poi scrive il verdetto rispetto al buy and hold" src="docs/public/screenshots/agent-dark.gif">
<b>Agent</b>: un backtest di 10 anni chiesto in linguaggio naturale, eseguito dall'inizio alla fine.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/backtest-dark.gif">
  <img alt="Backtest: caricamento di una strategia, aggiunta del dataset AAPL, esecuzione e lettura del report" src="docs/public/screenshots/backtest-light.gif">
</picture>
<b>Backtest</b>: ogni trade sul grafico, confrontato con il buy and hold.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journal-dark.png">
  <img alt="Trading Journal: curva dell'equity e statistiche di performance" src="docs/public/screenshots/journal-light.png">
</picture>
<b>Trading Journal</b>: curva dell'equity, percentuale di successo, multipli R, schemi di comportamento.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/portfolio-dark.png">
  <img alt="Portfolio Tracker: storico del valore, grafico di allocazione e tabella delle posizioni" src="docs/public/screenshots/portfolio-light.png">
</picture>
<b>Portfolio Tracker</b>: posizioni valutate ogni giorno, P/L, allocazione, registro completo.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/quant-dark.png">
  <img alt="Quant Tools: metriche di rischio di BTCUSDT, curva di drawdown e distribuzione dei rendimenti" src="docs/public/screenshots/quant-light.png">
</picture>
<b>Quant Tools</b>: volatilità, drawdown, VaR, correlazione, frontiera efficiente.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/fundamentals-dark.png">
  <img alt="Fundamentals: CPI statunitense e tasso dei Fed funds su un unico grafico macro" src="docs/public/screenshots/fundamentals-light.png">
</picture>
<b>Fundamentals</b>: serie macro, bilanci, documenti regolamentari, dati alternativi.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/automator-dark.gif">
  <img alt="Automator: apertura del workflow di briefing pre-mercato, del suo passo IA, poi dello storico delle esecuzioni" src="docs/public/screenshots/automator-light.gif">
</picture>
<b>Automator</b>: workflow pianificati con passi IA e storico delle esecuzioni.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/news-dark.png">
  <img alt="News: titoli di mercato da CNBC, Bloomberg, MarketWatch, CoinDesk e banche centrali" src="docs/public/screenshots/news-light.png">
</picture>
<b>News</b>: i tuoi feed RSS e API JSON in un unico flusso ricercabile.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/routines-dark.png">
  <img alt="Trading Routines: checklist di pre-mercato, esecuzione e revisione della giornata" src="docs/public/screenshots/routines-light.png">
</picture>
<b>Trading Routines</b>: checklist di pre-mercato, in sessione e di revisione.
</td>
</tr>
</table>

## Moduli

Ogni modulo è incluso nell'app. Panoramica completa nella [documentazione dei moduli](https://g-otw.github.io/OpenTraderWorld/it/modules/).

<table>
<tr>
<td valign="top" width="33%">

**Trading**

<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/market-data#backtest">Backtest</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/market-data#histviz">Charts</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#mindset">Mindset</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/config/paper-trading">Paper trading</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/market-data#scanner">Scanner</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/journal">Trading Journal</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/robots">Trading Bots</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#routines">Trading Routines</a>

</td>
<td valign="top" width="33%">

**Dati di mercato e ricerca**

<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/news-research#community-docs">Community Docs</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/news-research#economics">Economic Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/news-research#findb">FinanceDatabase</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/fundamentals">Fundamentals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/market-data#histdata">Historical Data</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/lab">Lab</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/news-research#mailbox">Mailbox</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/news-research#news">News</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/market-data#options">Options</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/market-data#quant">Quant Tools</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/news-research#resources">Resources</a>

</td>
<td valign="top" width="33%">

**Portafogli e finanze**

<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/portfolio#mportfolios">Managers' Portfolios</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/portfolio#wealth">MyWealth</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/portfolio#portfolios">Portfolio Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/portfolio#subscriptions">Subscriptions</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/portfolio#taxcalc">Tax Calculator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/portfolio#watchlists">Watchlists</a>

</td>
</tr>
<tr>
<td valign="top" width="33%">

**Produttività**

<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#calendar">Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#editor">Editor</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#goals">Goals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#prompt-store">Prompt Store</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#remindme">RemindMe</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#time">Time Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#todos">ToDo</a>

</td>
<td valign="top" width="33%">

**Automazione e IA**

<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/agent">Agent</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/automator">Automator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/config/ai-agents">Server MCP</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/config/settings">Notifiche</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/config/voice">Controllo vocale</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/it/modules/productivity#webhooks">Webhooks</a>

</td>
</tr>
</table>

## Dati e broker

Un unico elenco di connettori per tutta l'app: ogni account fornitore si configura una volta, con
le credenziali sigillate, e si assegna ai moduli che lo usano. Un account broker importa i tuoi
eseguiti, posizioni e ordini, e invia ordini solo dove attivi **Trading** per esso.

| Fornitore | Mercati | Dati | Tempo reale | Trading |
|---|---|:-:|:-:|:-:|
| **Alpaca** | azioni, cripto, opzioni | ✓ | ✓ | lettura |
| **Alpha Vantage** | azioni, ETF | ✓ | | |
| **Binance** | cripto spot | ✓ | ✓ | ✓ |
| **Binance USDⓈ-M Futures** | perpetual e futures cripto | ✓ | ✓ | ✓ |
| **Bitfinex** | cripto spot e perpetual | ✓ | ✓ | ✓\* |
| **Bitget** | cripto spot e futures USDT-M | ✓ | ✓ | ✓\* |
| **Bybit** | cripto spot, perpetual e futures, opzioni (lettura) | ✓ | ✓ | ✓\* |
| **Bybit EU** | cripto spot | ✓ | ✓ | ✓\* |
| **Capital.com** | FX, indici, azioni, cripto (CFD) | ✓ | ✓ | lettura |
| **Coinbase** | cripto spot | ✓ | ✓ | ✓\* |
| **Deribit** | cripto spot, perpetual, futures e opzioni | ✓ | ✓ | ✓\* |
| **EODHD** | azioni, ETF, FX, cripto | ✓ | | |
| **FOREX.com (StoneX)** | FX, CFD | ✓ | | lettura |
| **Gate.io** | cripto spot e perpetual | ✓ | ✓ | ✓\* |
| **Interactive Brokers** | azioni, ETF, cripto, FX, indici, futures, opzioni | ✓ | ✓ | ✓ |
| **Kraken** | cripto spot | ✓ | ✓ | ✓\* |
| **Kraken Futures** | perpetual e futures cripto | | | ✓\* |
| **KuCoin** | cripto spot | ✓ | ✓ | ✓\* |
| **KuCoin Futures** | perpetual e futures cripto | ✓ | ✓ | ✓\* |
| **Massive (Polygon.io)** | azioni, ETF, opzioni, futures, cripto, FX, indici | ✓ | ✓ | |
| **MEXC** | cripto spot e perpetual | ✓ | ✓ | ✓\* |
| **NinjaTrader** | futures | | | lettura |
| **OANDA** | FX, CFD | ✓ | | lettura |
| **OKX** | cripto spot, perpetual e futures | ✓ | ✓ | ✓\* |
| **TradeStation** | azioni, ETF, opzioni, futures, indici | ✓ | | lettura |
| **Yahoo Finance** | azioni, ETF, indici, cripto | ✓ | | |
| **Paper trading** (gestito dall'app) | tutto ciò che un connettore fornisce | | | ✓ |

**Dati**: storico e ricerca dei simboli. **Tempo reale**: prezzi live con miglior bid e ask.
**Trading**: ✓ invia ordini dal grafico, **lettura** legge solo eseguiti, posizioni e ordini.

\* Sviluppato a partire dalla documentazione del broker, non ancora testato su un conto reale.

> [!WARNING]
> Il trading dal grafico è sperimentale su ogni broker. Un conto reale accetta ordini solo dopo
> che hai attivato **Live trading** per esso, con un limite di dimensione per ordine, un limite di
> dimensione per posizione e un limite di perdita. Controlla ogni ordine presso il tuo broker,
> inizia in piccolo e fai trading a tuo rischio.

Il tempo reale su Interactive Brokers e Alpaca dipende dal tuo abbonamento ai dati di mercato; su
Massive serve un piano a pagamento. Interactive Brokers passa dal tuo IB Gateway o TWS. Dettagli
nelle guide su [connettori](https://g-otw.github.io/OpenTraderWorld/it/config/connectors),
[account broker](https://g-otw.github.io/OpenTraderWorld/it/config/brokers) e
[trading](https://g-otw.github.io/OpenTraderWorld/it/config/trading).
Manca un fornitore? [Richiedilo](https://github.com/G-OTW/OpenTraderWorld/issues).

## Avvio rapido

Richiede [Docker](https://g-otw.github.io/OpenTraderWorld/it/guide/docker) su macOS, Linux o Windows.

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/install.sh | bash
```

L'installer genera i segreti, scarica le immagini, avvia lo stack e mostra la password di
amministratore una sola volta. Poi apri **http://localhost:5454**.

- Passo dopo passo: [installazione guidata](https://opentraderworld.com/hosting/setup).
- Un server Debian o Ubuntu a noleggio con il tuo dominio: l'installer per server mette in
  sicurezza la macchina, installa in HTTPS e configura backup notturni, in una riga:
  `curl -fsSL https://get.opentraderworld.com/configure_install.sh | bash -s -- --domain app.example.com`.
  Vedi la [guida all'installazione](https://g-otw.github.io/OpenTraderWorld/it/guide/install#server-installer).
- Installazione manuale, server senza schermo, LAN, HTTPS, esposizione pubblica, backup:
  [guida all'installazione](https://g-otw.github.io/OpenTraderWorld/it/guide/install).
- Avete già un reverse proxy (Nginx, Caddy, Traefik, Cloudflare Tunnel)?
  Vedere la [guida reverse proxy](https://g-otw.github.io/OpenTraderWorld/it/guide/hosting/reverse-proxy).
- La pagina non si carica in HTTP sulla tua rete locale? La modalità solo HTTPS del browser
  riscrive `http://` in `https://` e lo memorizza. Consenti HTTP per quell'host, oppure passa a
  LAN + HTTPS in Settings → Network.

**Non sei ancora pronto a installare?** La [demo dal vivo](https://demo.opentraderworld.com) è una
sandbox condivisa con dati realistici, azzerata ogni 15 minuti. Impostazioni, broker e notifiche
sono disattivati.

## Aggiornamento

**Settings → Update app** ti avvisa quando esce una nuova versione. Fai prima un backup del
database; le migrazioni vengono eseguite al primo avvio della nuova versione. I tuoi `.env`,
`network.env` e `dns.env` vengono conservati.

Su una macchina configurata con l'installer per server, `otw update` fa tutto: backup,
aggiornamento e ripristino se la nuova versione non risponde
([installazione su server](https://g-otw.github.io/OpenTraderWorld/it/guide/updating#server-install)).

<details>
<summary>Installazione predefinita (immagini precompilate)</summary>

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
<summary>Build dai sorgenti (clone completo)</summary>

Le release sono snapshot nuovi: reimposta sulla release invece di usare `git pull`. Questo scarta
le modifiche locali ai file tracciati.

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

</details>

Dettagli nella [guida all'aggiornamento](https://g-otw.github.io/OpenTraderWorld/it/guide/updating).

## Architettura

| Livello | Tecnologia |
|---|---|
| Backend | **Rust** (Axum): API, scheduler, job in background |
| Frontend | App a pagina singola **SvelteKit** |
| Dati | **PostgreSQL**, l'unico posto in cui vivono i tuoi dati |
| Proxy e TLS | **Caddy**, certificati HTTPS automatici |
| Distribuzione | **Docker Compose** |

```
OpenTraderWorld/
├── install.sh     # installer con un solo comando
├── deploy/        # stack docker-compose, setup.sh, configurazione Caddy
├── core/          # workspace Rust (API, archiviazione, scheduler, connettori)
├── frontend/      # app SvelteKit
├── docs/          # sito di documentazione (VitePress)
├── fixtures/      # input di test congelati condivisi da tutte le suite
├── scripts/       # controlli di validazione e parità
├── testbook/      # test di non regressione su un'istanza usa e getta
└── .github/       # workflow CI (test, docs, immagini di release), modelli di issue
```

## Community

OpenTraderWorld è in sviluppo attivo e cresce grazie al feedback degli utenti.

- **Metti una stella al repository** e condividilo: aiuta altri trader a trovare il progetto.
- **Suggerisci e vota** le funzioni su [opentraderworld.com/suggestions](https://opentraderworld.com/suggestions).
- **Segnala i bug** nelle [issue di GitHub](https://github.com/G-OTW/OpenTraderWorld/issues), con il sintomo e qualche riga di log.
- **Scrivi una guida** nell'Editor dell'app e inviala alle [Community Docs](https://opentraderworld.com/docs).

| Link | Cosa trovi |
|---|---|
| [opentraderworld.com](https://opentraderworld.com) | Home del progetto, panoramica dei moduli, voto sulla roadmap |
| [Documentazione](https://g-otw.github.io/OpenTraderWorld/it/) | Installazione, configurazione e riferimento dei moduli |
| [Demo dal vivo](https://demo.opentraderworld.com) | Sandbox condivisa, azzerata ogni 15 minuti |
| [Installazione guidata](https://opentraderworld.com/hosting/setup) | Configurazione, passo dopo passo |

**Sviluppato con l'IA.** OpenTraderWorld è sviluppato con assistenti di programmazione IA. Ogni modifica viene rivista e testata dal maintainer prima del rilascio.

## Avvertenze

Questo software è destinato **esclusivamente a scopi educativi e informativi**. **Non** costituisce
consulenza finanziaria, di investimento o di trading. **USALO A TUO RISCHIO.** L'autore e gli
eventuali affiliati **non si assumono alcuna responsabilità** per i tuoi risultati di trading o di
investimento, né per perdite o danni derivanti dall'uso di questo software. Non rischiare mai
denaro che non puoi permetterti di perdere. Ci saranno bug: il software è fornito **"così com'è",
senza garanzie di alcun tipo**. Sei l'unico responsabile di come lo usi e delle decisioni che
prendi con esso.

## Licenza

[FSL-1.1-MIT](LICENSE) (Functional Source License). Gratuito per tutti, incluso l'uso commerciale,
il self-hosting in azienda, la modifica, la redistribuzione e i fork. L'unica cosa che non concede
è un **Competing Use**: vendere il software, oppure offrirlo ad altri come prodotto a pagamento o
servizio in hosting. Ogni release diventa semplice **MIT** due anni dopo la pubblicazione.

Questa traduzione è fornita a titolo informativo; in caso di discrepanze prevalgono la versione
inglese del [README](README.md) e il testo del file [LICENSE](LICENSE).
