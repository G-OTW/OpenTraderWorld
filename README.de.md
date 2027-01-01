<div align="center">

# OpenTraderWorld

**Ihr Trading-Arbeitsplatz, auf Ihrem eigenen Rechner.**

[English](README.md) · [Français](README.fr.md) · **Deutsch** · [Español](README.es.md) · [Italiano](README.it.md) · [Português](README.pt.md) · [中文](README.zh.md)

[![Website](https://img.shields.io/badge/website-opentraderworld.com-1f6feb)](https://opentraderworld.com)
[![License](https://img.shields.io/badge/license-FSL--1.1--MIT-blue)](LICENSE)
[![Docs](https://img.shields.io/github/actions/workflow/status/G-OTW/OpenTraderWorld/docs.yml?branch=master&label=docs)](https://g-otw.github.io/OpenTraderWorld/de/)
[![Docker Compose](https://img.shields.io/badge/deploy-Docker%20Compose-2496ED?logo=docker&logoColor=white)](https://g-otw.github.io/OpenTraderWorld/de/guide/install)

Eine kostenlose, selbst gehostete Plattform, die die Werkzeuge bündelt, die Trader und Anleger
täglich nutzen: Journal, Charts, Backtesting, Portfolios, News und Research. Ihre Daten bleiben
auf Ihrem Rechner, und Ihr eigener KI-Agent kann an Ihrer Seite damit arbeiten.

[**Live-Demo**](https://demo.opentraderworld.com) ·
[Installieren](#schnellstart) ·
[Dokumentation](https://g-otw.github.io/OpenTraderWorld/de/) ·
[Website](https://opentraderworld.com) ·
[Funktion vorschlagen](https://opentraderworld.com/suggestions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/charts-dark.gif">
  <img width="80%" alt="Charts: ein Pine-Script-Indikator aus der Bibliothek hinzugefügt, dann eine Trendlinie auf BTCUSDT gezeichnet, in einem 2×2-Arbeitsbereich" src="docs/public/screenshots/charts-light.gif">
</picture>

</div>

## Inhalt

- [Warum OpenTraderWorld](#warum-opentraderworld)
- [Screenshots](#screenshots)
- [Module](#module)
- [Daten und Broker](#daten-und-broker)
- [Schnellstart](#schnellstart)
- [Aktualisieren](#aktualisieren)
- [Architektur](#architektur)
- [Community](#community)
- [Haftungsausschluss](#haftungsausschluss)
- [Lizenz](#lizenz)

## Warum OpenTraderWorld

Ein Bloomberg Terminal kostet rund 30.000 $ pro Jahr, und was es verkauft, ist Zugang, nicht
Bildschirme. OpenTraderWorld will nicht das nächste sein. Es ist der Arbeitsplatz rund um Ihre
eigenen Entscheidungen, mit den Datenanbietern, für die Sie bereits zahlen, oder den kostenlosen.

- **Kostenlos.** Kein Abo, keine Werbung, keine Paywall, keine Pro-Stufe.
- **Privat.** Läuft mit Docker auf Ihrem Computer oder Server. Kein Konto, keine Cloud, keine
  Telemetrie. Antwortet nur auf localhost, bis Sie es freigeben.
- **Modular.** Über 25 Module. Behalten Sie, was Sie nutzen, und blenden Sie den Rest aus.
- **KI zu Ihren Bedingungen.** Ein integrierter [Agent](https://g-otw.github.io/OpenTraderWorld/de/modules/agent)
  mit Ihrem eigenen Anbieter und ein [MCP-Server](https://g-otw.github.io/OpenTraderWorld/de/config/ai-agents)
  für externe Agenten. Beide aus, bis Sie sie einschalten, per Token beschränkt.
- **Automatisiert, unter Ihrer Kontrolle.** Geplante [Workflows](https://g-otw.github.io/OpenTraderWorld/de/modules/automator)
  für Importe, Berichte, Scans und Alarme. Nichts läuft oder sendet, ohne dass Sie es eingeschaltet haben.
- **Versiegelte Geheimnisse.** Zugangsdaten liegen in einem verschlüsselten [Tresor](https://g-otw.github.io/OpenTraderWorld/de/config/settings#vault),
  nach dem Speichern nur noch beschreibbar und nie an den Browser gesendet.
- **7 Sprachen.** Englisch, Französisch, Deutsch, Spanisch, Italienisch, Portugiesisch, Chinesisch.

## Screenshots

Aufgenommen in einer lokalen Installation. Kurse, News und Backtests sind echt; Zahlen aus
Journal, Portfolio und Fundamentaldaten sind Beispieldaten.

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/dashboard-dark.gif">
  <img alt="Dashboard: Wechsel zwischen den Arbeitsbereichen Investor, Trader, Quant und Portfolio" src="docs/public/screenshots/dashboard-light.gif">
</picture>
<b>Dashboard</b>: ein Arbeitsbereich pro Rolle, aus Widgets aufgebaut.
</td>
<td width="50%" valign="top">
<img alt="Agent: der Assistent führt über seine Werkzeuge einen vollständigen AAPL-Backtest aus und schreibt dann sein Urteil gegenüber Buy and Hold" src="docs/public/screenshots/agent-dark.gif">
<b>Agent</b>: ein 10-Jahres-Backtest, in Alltagssprache angefragt, von Anfang bis Ende ausgeführt.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/backtest-dark.gif">
  <img alt="Backtest: Strategie laden, AAPL-Datensatz hinzufügen, ausführen und Bericht lesen" src="docs/public/screenshots/backtest-light.gif">
</picture>
<b>Backtest</b>: jeder Trade im Chart, gemessen an Buy and Hold.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journal-dark.png">
  <img alt="Trading Journal: Equity-Kurve und Performance-Statistiken" src="docs/public/screenshots/journal-light.png">
</picture>
<b>Trading Journal</b>: Equity-Kurve, Trefferquote, R-Multiples, Verhaltensmuster.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/portfolio-dark.png">
  <img alt="Portfolio Tracker: Wertverlauf, Allokations-Donut und Positionstabelle" src="docs/public/screenshots/portfolio-light.png">
</picture>
<b>Portfolio Tracker</b>: täglich bewertete Positionen, G/V, Allokation, vollständiges Hauptbuch.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/quant-dark.png">
  <img alt="Quant Tools: Risikokennzahlen für BTCUSDT, Drawdown-Kurve und Renditeverteilung" src="docs/public/screenshots/quant-light.png">
</picture>
<b>Quant Tools</b>: Volatilität, Drawdown, VaR, Korrelation, Effizienzkurve.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/fundamentals-dark.png">
  <img alt="Fundamentals: US-Verbraucherpreisindex und Fed-Funds-Satz in einem Makro-Chart" src="docs/public/screenshots/fundamentals-light.png">
</picture>
<b>Fundamentals</b>: Makroreihen, Abschlüsse, Pflichtmeldungen, alternative Daten.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/automator-dark.gif">
  <img alt="Automator: Öffnen des Workflows für das Pre-Market-Briefing, seines KI-Schritts und dann des Ausführungsverlaufs" src="docs/public/screenshots/automator-light.gif">
</picture>
<b>Automator</b>: geplante Workflows mit KI-Schritten und Ausführungsverlauf.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/news-dark.png">
  <img alt="News: Marktschlagzeilen von CNBC, Bloomberg, MarketWatch, CoinDesk und Zentralbanken" src="docs/public/screenshots/news-light.png">
</picture>
<b>News</b>: Ihre RSS- und JSON-API-Feeds in einem durchsuchbaren Strom.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/routines-dark.png">
  <img alt="Trading Routines: Checklisten für Pre-Market, Ausführung und Tagesrückblick" src="docs/public/screenshots/routines-light.png">
</picture>
<b>Trading Routines</b>: Checklisten für Pre-Market, die Sitzung und den Rückblick.
</td>
</tr>
</table>

## Module

Jedes Modul ist in der App enthalten. Vollständige Tour in [der Moduldokumentation](https://g-otw.github.io/OpenTraderWorld/de/modules/).

<table>
<tr>
<td valign="top" width="33%">

**Trading**

<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/market-data#backtest">Backtest</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/market-data#histviz">Charts</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#mindset">Mindset</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/config/paper-trading">Paper trading</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/market-data#scanner">Scanner</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/journal">Trading Journal</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/robots">Trading Bots</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#routines">Trading Routines</a>

</td>
<td valign="top" width="33%">

**Marktdaten und Research**

<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/news-research#community-docs">Community Docs</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/news-research#economics">Economic Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/news-research#findb">FinanceDatabase</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/fundamentals">Fundamentals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/market-data#histdata">Historical Data</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/lab">Lab</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/news-research#mailbox">Mailbox</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/news-research#news">News</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/market-data#options">Options</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/market-data#quant">Quant Tools</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/news-research#resources">Resources</a>

</td>
<td valign="top" width="33%">

**Portfolios und Finanzen**

<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/portfolio#mportfolios">Managers' Portfolios</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/portfolio#wealth">MyWealth</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/portfolio#portfolios">Portfolio Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/portfolio#subscriptions">Subscriptions</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/portfolio#taxcalc">Tax Calculator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/portfolio#watchlists">Watchlists</a>

</td>
</tr>
<tr>
<td valign="top" width="33%">

**Produktivität**

<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#calendar">Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#editor">Editor</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#goals">Goals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#prompt-store">Prompt Store</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#remindme">RemindMe</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#time">Time Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#todos">ToDo</a>

</td>
<td valign="top" width="33%">

**Automatisierung und KI**

<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/agent">Agent</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/automator">Automator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/config/ai-agents">MCP-Server</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/config/settings">Benachrichtigungen</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/config/voice">Sprachsteuerung</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/de/modules/productivity#webhooks">Webhooks</a>

</td>
</tr>
</table>

## Daten und Broker

Eine Konnektorliste für die ganze App: Jedes Anbieterkonto wird einmal eingerichtet, mit
versiegelten Zugangsdaten, und den Modulen freigegeben, die es nutzen. Ein Brokerkonto importiert
Ihre Ausführungen, Positionen und Orders und sendet Orders nur dort, wo Sie **Trading** dafür
einschalten.

| Anbieter | Märkte | Daten | Echtzeit | Trading |
|---|---|:-:|:-:|:-:|
| **Alpaca** | Aktien, Krypto, Optionen | ✓ | ✓ | lesen |
| **Alpha Vantage** | Aktien, ETF | ✓ | | |
| **Binance** | Krypto-Spot | ✓ | ✓ | ✓ |
| **Binance USDⓈ-M Futures** | Krypto-Perpetuals und -Futures | ✓ | ✓ | ✓ |
| **Bitfinex** | Krypto-Spot und -Perpetuals | ✓ | ✓ | ✓\* |
| **Bitget** | Krypto-Spot und USDT-M-Futures | ✓ | ✓ | ✓\* |
| **Bybit** | Krypto-Spot, -Perpetuals und -Futures, Optionen (lesen) | ✓ | ✓ | ✓\* |
| **Bybit EU** | Krypto-Spot | ✓ | ✓ | ✓\* |
| **Capital.com** | FX, Indizes, Aktien, Krypto (CFDs) | ✓ | ✓ | lesen |
| **Coinbase** | Krypto-Spot | ✓ | ✓ | ✓\* |
| **Deribit** | Krypto-Spot, -Perpetuals, -Futures und -Optionen | ✓ | ✓ | ✓\* |
| **EODHD** | Aktien, ETF, FX, Krypto | ✓ | | |
| **FOREX.com (StoneX)** | FX, CFDs | ✓ | | lesen |
| **Gate.io** | Krypto-Spot und -Perpetuals | ✓ | ✓ | ✓\* |
| **Interactive Brokers** | Aktien, ETF, Krypto, FX, Indizes, Futures, Optionen | ✓ | ✓ | ✓ |
| **Kraken** | Krypto-Spot | ✓ | ✓ | ✓\* |
| **Kraken Futures** | Krypto-Perpetuals und -Futures | | | ✓\* |
| **KuCoin** | Krypto-Spot | ✓ | ✓ | ✓\* |
| **KuCoin Futures** | Krypto-Perpetuals und -Futures | ✓ | ✓ | ✓\* |
| **Massive (Polygon.io)** | Aktien, ETF, Optionen, Futures, Krypto, FX, Indizes | ✓ | ✓ | |
| **MEXC** | Krypto-Spot und -Perpetuals | ✓ | ✓ | ✓\* |
| **NinjaTrader** | Futures | | | lesen |
| **OANDA** | FX, CFDs | ✓ | | lesen |
| **OKX** | Krypto-Spot, -Perpetuals und -Futures | ✓ | ✓ | ✓\* |
| **TradeStation** | Aktien, ETF, Optionen, Futures, Indizes | ✓ | | lesen |
| **Yahoo Finance** | Aktien, ETF, Indizes, Krypto | ✓ | | |
| **Paper trading** (von der App betrieben) | alles, was ein Konnektor liefert | | | ✓ |

**Daten**: Historie und Symbolsuche. **Echtzeit**: Live-Kurse mit bestem Bid und Ask.
**Trading**: ✓ sendet Orders aus dem Chart, **lesen** liest nur Ausführungen, Positionen und Orders.

\* Anhand der Dokumentation des Brokers entwickelt, noch nicht mit einem echten Konto getestet.

> [!WARNING]
> Trading aus dem Chart ist bei jedem Broker experimentell. Ein Live-Konto nimmt erst Orders an,
> wenn Sie **Live trading** dafür einschalten, mit einem Größenlimit pro Order, einem Größenlimit
> pro Position und einem Verlustlimit. Prüfen Sie jede Order bei Ihrem Broker, fangen Sie klein an
> und handeln Sie auf eigenes Risiko.

Echtzeit bei Interactive Brokers und Alpaca richtet sich nach Ihrem Marktdaten-Abo; bei Massive
ist ein kostenpflichtiger Plan nötig. Interactive Brokers läuft über Ihr eigenes IB Gateway oder
TWS. Details in den Anleitungen zu [Konnektoren](https://g-otw.github.io/OpenTraderWorld/de/config/connectors),
[Brokerkonten](https://g-otw.github.io/OpenTraderWorld/de/config/brokers) und
[Trading](https://g-otw.github.io/OpenTraderWorld/de/config/trading).
Fehlt ein Anbieter? [Fragen Sie danach](https://github.com/G-OTW/OpenTraderWorld/issues).

## Schnellstart

Benötigt [Docker](https://g-otw.github.io/OpenTraderWorld/de/guide/docker) unter macOS, Linux oder Windows.

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/install.sh | bash
```

Der Installer erzeugt die Geheimnisse, lädt die Images, startet den Stack und zeigt Ihr
Admin-Passwort einmalig an. Öffnen Sie dann **http://localhost:5454**.

- Schritt für Schritt: [geführte Installation](https://opentraderworld.com/hosting/setup).
- Ein gemieteter Debian- oder Ubuntu-Server unter Ihrer eigenen Domain: Der Server-Installer
  härtet die Maschine, installiert über HTTPS und richtet nächtliche Backups ein, in einer Zeile:
  `curl -fsSL https://get.opentraderworld.com/configure_install.sh | bash -s -- --domain app.example.com`.
  Siehe die [Installationsanleitung](https://g-otw.github.io/OpenTraderWorld/de/guide/install#server-installer).
- Manuelle Einrichtung, Server ohne Bildschirm, LAN, HTTPS, öffentlicher Zugang, Backups:
  [Installationsanleitung](https://g-otw.github.io/OpenTraderWorld/de/guide/install).
- Sie haben schon einen Reverse Proxy (Nginx, Caddy, Traefik, Cloudflare Tunnel)?
  Siehe die [Reverse-Proxy-Anleitung](https://g-otw.github.io/OpenTraderWorld/de/guide/hosting/reverse-proxy).
- Die Seite lädt im LAN nicht über HTTP? Der Nur-HTTPS-Modus Ihres Browsers schreibt `http://`
  in `https://` um und speichert das. Erlauben Sie HTTP für diesen Host oder wechseln Sie in
  Settings → Network zu LAN + HTTPS.

**Noch nicht bereit zur Installation?** Die [Live-Demo](https://demo.opentraderworld.com) ist eine
geteilte Sandbox mit realistischen Daten, die alle 15 Minuten zurückgesetzt wird. Einstellungen,
Broker und Benachrichtigungen sind dort deaktiviert.

## Aktualisieren

**Settings → Update app** meldet, wenn eine neue Version erschienen ist. Sichern Sie zuerst die
Datenbank; Migrationen laufen beim ersten Start der neuen Version. Ihre `.env`, `network.env` und
`dns.env` bleiben erhalten.

Auf einer mit dem Server-Installer eingerichteten Maschine erledigt `otw update` alles: Backup,
Update und Rollback, falls die neue Version nicht antwortet
([Server-Installation](https://g-otw.github.io/OpenTraderWorld/de/guide/updating#server-install)).

<details>
<summary>Standardinstallation (vorgefertigte Images)</summary>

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
<summary>Build aus dem Quellcode (vollständiger Klon)</summary>

Releases sind frische Snapshots: Setzen Sie auf das Release zurück statt `git pull` zu nutzen.
Dabei gehen lokale Änderungen an versionierten Dateien verloren.

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

</details>

Details in [der Update-Anleitung](https://g-otw.github.io/OpenTraderWorld/de/guide/updating).

## Architektur

| Schicht | Technik |
|---|---|
| Backend | **Rust** (Axum): API, Scheduler, Hintergrundjobs |
| Frontend | **SvelteKit** Single-Page-App |
| Daten | **PostgreSQL**, der einzige Ort, an dem Ihre Daten liegen |
| Proxy und TLS | **Caddy**, automatische HTTPS-Zertifikate |
| Bereitstellung | **Docker Compose** |

```
OpenTraderWorld/
├── install.sh     # Installer mit einem Befehl
├── deploy/        # docker-compose-Stack, setup.sh, Caddy-Konfiguration
├── core/          # Rust-Workspace (API, Speicher, Scheduler, Konnektoren)
├── frontend/      # SvelteKit-App
├── docs/          # Dokumentationsseite (VitePress)
├── fixtures/      # eingefrorene Testeingaben für alle Testsuiten
├── scripts/       # Validierungs- und Paritätsprüfungen
├── testbook/      # Regressionstests gegen eine Wegwerf-Instanz
└── .github/       # CI-Workflows (Tests, Docs, Release-Images), Issue-Vorlagen
```

## Community

OpenTraderWorld wird aktiv entwickelt und wächst mit dem Feedback der Nutzer.

- **Geben Sie dem Repo einen Stern** und teilen Sie es: So finden andere Trader das Projekt.
- **Schlagen Sie Funktionen vor und stimmen Sie ab** auf [opentraderworld.com/suggestions](https://opentraderworld.com/suggestions).
- **Melden Sie Bugs** in den [GitHub Issues](https://github.com/G-OTW/OpenTraderWorld/issues), mit dem Symptom und ein paar Logzeilen.
- **Schreiben Sie eine Anleitung** im Editor der App und reichen Sie sie bei den [Community Docs](https://opentraderworld.com/docs) ein.

| Link | Was Sie finden |
|---|---|
| [opentraderworld.com](https://opentraderworld.com) | Projektseite, Modulübersicht, Abstimmung zur Roadmap |
| [Dokumentation](https://g-otw.github.io/OpenTraderWorld/de/) | Installation, Konfiguration und Modulreferenz |
| [Live-Demo](https://demo.opentraderworld.com) | Geteilte Sandbox, alle 15 Minuten zurückgesetzt |
| [Geführte Installation](https://opentraderworld.com/hosting/setup) | Einrichtung, Schritt für Schritt |

**Mit KI entwickelt.** OpenTraderWorld wird mit KI-Programmierassistenten entwickelt. Jede Änderung wird vor der Veröffentlichung vom Maintainer geprüft und getestet.

## Haftungsausschluss

Diese Software dient **ausschließlich Bildungs- und Informationszwecken**. Sie ist **keine**
Finanz-, Anlage- oder Tradingberatung. **NUTZUNG AUF EIGENES RISIKO.** Der Autor und alle
verbundenen Personen übernehmen **keine Verantwortung** für Ihre Trading- oder Anlageergebnisse
oder für Verluste oder Schäden, die aus der Nutzung dieser Software entstehen. Riskieren Sie nie
Geld, dessen Verlust Sie sich nicht leisten können. Es wird Bugs geben: Die Software wird **„wie
besehen“, ohne jegliche Gewährleistung** bereitgestellt. Sie allein sind verantwortlich dafür, wie
Sie sie nutzen und welche Entscheidungen Sie damit treffen.

## Lizenz

[FSL-1.1-MIT](LICENSE) (Functional Source License). Kostenlos für alle, auch für kommerzielle
Nutzung, Self-Hosting im Unternehmen, Änderungen, Weitergabe und Forks. Das Einzige, was sie nicht
gewährt, ist eine **Competing Use**: die Software zu verkaufen oder sie anderen als
kostenpflichtiges Produkt oder gehosteten Dienst anzubieten. Jedes Release wird zwei Jahre nach
seiner Veröffentlichung zu einfachem **MIT**.

Diese Übersetzung dient der Information; bei Abweichungen gelten die englische Fassung der
[README](README.md) und der Text der Datei [LICENSE](LICENSE).
