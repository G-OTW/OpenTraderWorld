<div align="center">

# OpenTraderWorld

**Votre espace de trading, sur votre propre machine.**

[English](README.md) · **Français** · [Deutsch](README.de.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português](README.pt.md) · [中文](README.zh.md)

[![Website](https://img.shields.io/badge/website-opentraderworld.com-1f6feb)](https://opentraderworld.com)
[![License](https://img.shields.io/badge/license-FSL--1.1--MIT-blue)](LICENSE)
[![Docs](https://img.shields.io/github/actions/workflow/status/G-OTW/OpenTraderWorld/docs.yml?branch=master&label=docs)](https://g-otw.github.io/OpenTraderWorld/fr/)
[![Docker Compose](https://img.shields.io/badge/deploy-Docker%20Compose-2496ED?logo=docker&logoColor=white)](https://g-otw.github.io/OpenTraderWorld/fr/guide/install)

Une plateforme gratuite et auto-hébergée qui réunit les outils que traders et investisseurs
utilisent chaque jour : journal, graphiques, backtest, portefeuilles, actualités et recherche.
Vos données restent sur votre machine, et votre propre agent IA peut travailler à vos côtés.

[**Démo en ligne**](https://demo.opentraderworld.com) ·
[Installer](#démarrage-rapide) ·
[Documentation](https://g-otw.github.io/OpenTraderWorld/fr/) ·
[Site web](https://opentraderworld.com) ·
[Proposer une fonctionnalité](https://opentraderworld.com/suggestions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/charts-dark.gif">
  <img width="80%" alt="Graphiques : un indicateur Pine Script ajouté depuis la bibliothèque, puis une ligne de tendance tracée sur BTCUSDT, dans un espace 2×2" src="docs/public/screenshots/charts-light.gif">
</picture>

</div>

## Sommaire

- [Pourquoi OpenTraderWorld](#pourquoi-opentraderworld)
- [Captures d'écran](#captures-décran)
- [Modules](#modules)
- [Données et brokers](#données-et-brokers)
- [Démarrage rapide](#démarrage-rapide)
- [Mise à jour](#mise-à-jour)
- [Architecture](#architecture)
- [Communauté](#communauté)
- [Avertissement](#avertissement)
- [Licence](#licence)

## Pourquoi OpenTraderWorld

Un terminal Bloomberg coûte environ 30 000 $ par an, et ce qu'il vend, c'est l'accès, pas les
écrans. OpenTraderWorld ne cherche pas à être le prochain. C'est l'espace de travail autour de vos
propres décisions, avec les fournisseurs de données que vous payez déjà, ou les gratuits.

- **Gratuit.** Pas d'abonnement, pas de publicité, pas de paywall, pas d'offre pro.
- **Privé.** Tourne sur votre ordinateur ou votre serveur avec Docker. Pas de compte, pas de
  cloud, pas de télémétrie. Ne répond que sur localhost tant que vous ne l'ouvrez pas.
- **Modulaire.** Plus de 25 modules. Gardez ce que vous utilisez, détachez le reste.
- **L'IA à vos conditions.** Un [agent](https://g-otw.github.io/OpenTraderWorld/fr/modules/agent)
  intégré avec votre propre fournisseur, et un [serveur MCP](https://g-otw.github.io/OpenTraderWorld/fr/config/ai-agents)
  pour les agents externes. Tous deux désactivés tant que vous ne les activez pas, limités par jeton.
- **Automatisé, sous votre contrôle.** Des [workflows](https://g-otw.github.io/OpenTraderWorld/fr/modules/automator)
  planifiés pour les imports, rapports, scans et alertes. Rien ne s'exécute ni ne s'envoie sans
  votre accord.
- **Secrets scellés.** Les identifiants sont stockés dans un [Coffre](https://g-otw.github.io/OpenTraderWorld/fr/config/settings#vault)
  chiffré, en écriture seule une fois enregistrés et jamais envoyés au navigateur.
- **7 langues.** Anglais, français, allemand, espagnol, italien, portugais, chinois.

## Captures d'écran

Capturées sur une installation locale. Les cours, actualités et backtests sont réels ; les
chiffres du journal, du portefeuille et des fondamentaux sont des données d'exemple.

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/dashboard-dark.gif">
  <img alt="Dashboard : passage entre les espaces Investor, Trader, Quant et Portfolio" src="docs/public/screenshots/dashboard-light.gif">
</picture>
<b>Dashboard</b> : un espace par casquette, construit à partir de widgets.
</td>
<td width="50%" valign="top">
<img alt="Agent : l'assistant lance un backtest complet sur AAPL via ses outils, puis rédige son verdict face au buy and hold" src="docs/public/screenshots/agent-dark.gif">
<b>Agent</b> : un backtest sur 10 ans demandé en langage courant, exécuté de bout en bout.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/backtest-dark.gif">
  <img alt="Backtest : chargement d'une stratégie, ajout du jeu de données AAPL, exécution et lecture du rapport" src="docs/public/screenshots/backtest-light.gif">
</picture>
<b>Backtest</b> : chaque trade sur le graphique, mesuré face au buy and hold.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journal-dark.png">
  <img alt="Trading Journal : courbe d'equity et statistiques de performance" src="docs/public/screenshots/journal-light.png">
</picture>
<b>Trading Journal</b> : courbe d'equity, taux de réussite, R-multiples, schémas de comportement.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/portfolio-dark.png">
  <img alt="Portfolio Tracker : historique de valeur, répartition en anneau et tableau des positions" src="docs/public/screenshots/portfolio-light.png">
</picture>
<b>Portfolio Tracker</b> : positions valorisées chaque jour, P/L, répartition, registre complet.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/quant-dark.png">
  <img alt="Quant Tools : métriques de risque BTCUSDT, courbe de drawdown et distribution des rendements" src="docs/public/screenshots/quant-light.png">
</picture>
<b>Quant Tools</b> : volatilité, drawdown, VaR, corrélation, frontière efficiente.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/fundamentals-dark.png">
  <img alt="Fundamentals : CPI américain et taux des Fed funds sur un même graphique macro" src="docs/public/screenshots/fundamentals-light.png">
</picture>
<b>Fundamentals</b> : séries macro, états financiers, dépôts réglementaires, données alternatives.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/automator-dark.gif">
  <img alt="Automator : ouverture du workflow de briefing pré-marché, de son étape IA, puis de l'historique des exécutions" src="docs/public/screenshots/automator-light.gif">
</picture>
<b>Automator</b> : workflows planifiés avec étapes IA et historique des exécutions.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/news-dark.png">
  <img alt="News : titres de marché de CNBC, Bloomberg, MarketWatch, CoinDesk et des banques centrales" src="docs/public/screenshots/news-light.png">
</picture>
<b>News</b> : vos flux RSS et API JSON dans un seul fil consultable.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/routines-dark.png">
  <img alt="Trading Routines : checklists pré-marché, exécution et revue de la journée" src="docs/public/screenshots/routines-light.png">
</picture>
<b>Trading Routines</b> : checklists pré-marché, en séance et de revue.
</td>
</tr>
</table>

## Modules

Tous les modules sont livrés avec l'application. Visite complète dans [la documentation des modules](https://g-otw.github.io/OpenTraderWorld/fr/modules/).

<table>
<tr>
<td valign="top" width="33%">

**Trading**

<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/market-data#backtest">Backtest</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/market-data#histviz">Charts</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#mindset">Mindset</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/config/paper-trading">Paper trading</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/market-data#scanner">Scanner</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/journal">Trading Journal</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/robots">Trading Bots</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#routines">Trading Routines</a>

</td>
<td valign="top" width="33%">

**Données de marché et recherche**

<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/news-research#community-docs">Community Docs</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/news-research#economics">Economic Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/news-research#findb">FinanceDatabase</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/fundamentals">Fundamentals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/market-data#histdata">Historical Data</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/lab">Lab</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/news-research#mailbox">Mailbox</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/news-research#news">News</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/market-data#options">Options</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/market-data#quant">Quant Tools</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/news-research#resources">Resources</a>

</td>
<td valign="top" width="33%">

**Portefeuilles et finances**

<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/portfolio#mportfolios">Managers' Portfolios</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/portfolio#wealth">MyWealth</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/portfolio#portfolios">Portfolio Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/portfolio#subscriptions">Subscriptions</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/portfolio#taxcalc">Tax Calculator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/portfolio#watchlists">Watchlists</a>

</td>
</tr>
<tr>
<td valign="top" width="33%">

**Productivité**

<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#calendar">Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#editor">Editor</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#goals">Goals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#prompt-store">Prompt Store</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#remindme">RemindMe</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#time">Time Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#todos">ToDo</a>

</td>
<td valign="top" width="33%">

**Automatisation et IA**

<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/agent">Agent</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/automator">Automator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/config/ai-agents">Serveur MCP</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/config/settings">Notifications</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/config/voice">Commande vocale</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/fr/modules/productivity#webhooks">Webhooks</a>

</td>
</tr>
</table>

## Données et brokers

Une seule liste de connecteurs pour toute l'application : chaque compte fournisseur est configuré
une fois, avec ses identifiants scellés, et attribué aux modules qui l'utilisent. Un compte broker
importe vos exécutions, positions et ordres, et n'envoie d'ordres que là où vous activez
**Trading** pour lui.

| Fournisseur | Marchés | Données | Temps réel | Trading |
|---|---|:-:|:-:|:-:|
| **Alpaca** | actions, crypto, options | ✓ | ✓ | lecture |
| **Alpha Vantage** | actions, ETF | ✓ | | |
| **Binance** | crypto spot | ✓ | ✓ | ✓ |
| **Binance USDⓈ-M Futures** | perpétuels et futures crypto | ✓ | ✓ | ✓ |
| **Bitfinex** | crypto spot et perpétuels | ✓ | ✓ | ✓\* |
| **Bitget** | crypto spot et futures USDT-M | ✓ | ✓ | ✓\* |
| **Bybit** | crypto spot, perpétuels et futures, options (lecture) | ✓ | ✓ | ✓\* |
| **Bybit EU** | crypto spot | ✓ | ✓ | ✓\* |
| **Capital.com** | FX, indices, actions, crypto (CFD) | ✓ | ✓ | lecture |
| **Coinbase** | crypto spot | ✓ | ✓ | ✓\* |
| **Deribit** | crypto spot, perpétuels, futures et options | ✓ | ✓ | ✓\* |
| **EODHD** | actions, ETF, FX, crypto | ✓ | | |
| **FOREX.com (StoneX)** | FX, CFD | ✓ | | lecture |
| **Gate.io** | crypto spot et perpétuels | ✓ | ✓ | ✓\* |
| **Interactive Brokers** | actions, ETF, crypto, FX, indices, futures, options | ✓ | ✓ | ✓ |
| **Kraken** | crypto spot | ✓ | ✓ | ✓\* |
| **Kraken Futures** | perpétuels et futures crypto | | | ✓\* |
| **KuCoin** | crypto spot | ✓ | ✓ | ✓\* |
| **KuCoin Futures** | perpétuels et futures crypto | ✓ | ✓ | ✓\* |
| **Massive (Polygon.io)** | actions, ETF, options, futures, crypto, FX, indices | ✓ | ✓ | |
| **MEXC** | crypto spot et perpétuels | ✓ | ✓ | ✓\* |
| **NinjaTrader** | futures | | | lecture |
| **OANDA** | FX, CFD | ✓ | | lecture |
| **OKX** | crypto spot, perpétuels et futures | ✓ | ✓ | ✓\* |
| **TradeStation** | actions, ETF, options, futures, indices | ✓ | | lecture |
| **Yahoo Finance** | actions, ETF, indices, crypto | ✓ | | |
| **Paper trading** (géré par l'application) | tout ce qu'un connecteur fournit | | | ✓ |

**Données** : historique et recherche de symboles. **Temps réel** : cours en direct avec meilleur
bid et ask. **Trading** : ✓ envoie des ordres depuis le graphique, **lecture** lit uniquement les
exécutions, positions et ordres.

\* Développé à partir de la documentation du broker, pas encore testé sur un compte réel.

> [!WARNING]
> Le trading depuis le graphique est expérimental sur tous les brokers. Un compte réel n'accepte
> d'ordres qu'une fois **Live trading** activé pour lui, avec une taille maximale par ordre, une
> taille maximale par position et une limite de perte. Vérifiez chaque ordre chez votre broker,
> commencez petit, et tradez à vos risques.

Le temps réel sur Interactive Brokers et Alpaca dépend de votre abonnement aux données de marché ;
sur Massive, il faut un plan payant. Interactive Brokers passe par votre propre IB Gateway ou TWS.
Détails dans les guides [connecteurs](https://g-otw.github.io/OpenTraderWorld/fr/config/connectors),
[comptes broker](https://g-otw.github.io/OpenTraderWorld/fr/config/brokers) et
[trading](https://g-otw.github.io/OpenTraderWorld/fr/config/trading).
Un fournisseur manque ? [Demandez-le](https://github.com/G-OTW/OpenTraderWorld/issues).

## Démarrage rapide

Nécessite [Docker](https://g-otw.github.io/OpenTraderWorld/fr/guide/docker) sur macOS, Linux ou Windows.

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/install.sh | bash
```

L'installeur génère les secrets, télécharge les images, démarre la stack et affiche une seule
fois votre mot de passe admin. Ouvrez ensuite **http://localhost:5454**.

- Pas à pas : [installation guidée](https://opentraderworld.com/hosting/setup).
- Un serveur Debian ou Ubuntu loué sous votre propre domaine : l'installeur serveur sécurise la
  machine, installe en HTTPS et met en place des sauvegardes nocturnes, en une ligne :
  `curl -fsSL https://get.opentraderworld.com/configure_install.sh | bash -s -- --domain app.example.com`.
  Voir le [guide d'installation](https://g-otw.github.io/OpenTraderWorld/fr/guide/install#server-installer).
- Installation manuelle, serveurs sans écran, réseau local, HTTPS, exposition publique, sauvegardes :
  [guide d'installation](https://g-otw.github.io/OpenTraderWorld/fr/guide/install).
- Vous avez déjà un reverse proxy (Nginx, Caddy, Traefik, Cloudflare Tunnel) ?
  Voir le [guide reverse proxy](https://g-otw.github.io/OpenTraderWorld/fr/guide/hosting/reverse-proxy).
- La page ne charge pas en HTTP sur votre réseau local ? Le mode HTTPS uniquement de votre
  navigateur réécrit `http://` en `https://` et le met en cache. Autorisez HTTP pour cet hôte, ou
  passez en LAN + HTTPS dans Settings → Network.

**Pas encore prêt à installer ?** La [démo en ligne](https://demo.opentraderworld.com) est un bac
à sable partagé avec des données réalistes, réinitialisé toutes les 15 minutes. Les réglages, les
brokers et les notifications y sont désactivés.

## Mise à jour

**Settings → Update app** vous prévient quand une nouvelle version sort. Sauvegardez d'abord la
base de données ; les migrations s'exécutent au premier démarrage de la nouvelle version. Vos
fichiers `.env`, `network.env` et `dns.env` sont conservés.

Sur une machine configurée avec l'installeur serveur, `otw update` fait tout : sauvegarde, mise à
jour, et retour arrière si la nouvelle version ne répond pas
([installation serveur](https://g-otw.github.io/OpenTraderWorld/fr/guide/updating#server-install)).

<details>
<summary>Installation par défaut (images précompilées)</summary>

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
<summary>Compilation depuis les sources (clone complet)</summary>

Les versions sont des instantanés neufs : réinitialisez sur la version plutôt que de faire
`git pull`. Cela supprime les modifications locales des fichiers suivis.

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

</details>

Détails dans [le guide de mise à jour](https://g-otw.github.io/OpenTraderWorld/fr/guide/updating).

## Architecture

| Couche | Technologie |
|---|---|
| Backend | **Rust** (Axum) : API, planificateur, tâches de fond |
| Frontend | Application monopage **SvelteKit** |
| Données | **PostgreSQL**, le seul endroit où vivent vos données |
| Proxy et TLS | **Caddy**, certificats HTTPS automatiques |
| Déploiement | **Docker Compose** |

```
OpenTraderWorld/
├── install.sh     # installeur en une commande
├── deploy/        # stack docker-compose, setup.sh, config Caddy
├── core/          # workspace Rust (API, stockage, planificateur, connecteurs)
├── frontend/      # application SvelteKit
├── docs/          # site de documentation (VitePress)
├── fixtures/      # entrées de test figées partagées par toutes les suites
├── scripts/       # contrôles de validation et de parité
├── testbook/      # non-régression sur une instance jetable
└── .github/       # workflows CI (tests, docs, images de release), modèles d'issues
```

## Communauté

OpenTraderWorld est activement développé et grandit grâce aux retours des utilisateurs.

- **Mettez une étoile au dépôt** et partagez-le : cela aide d'autres traders à trouver le projet.
- **Proposez et votez** pour des fonctionnalités sur [opentraderworld.com/suggestions](https://opentraderworld.com/suggestions).
- **Signalez les bugs** dans les [issues GitHub](https://github.com/G-OTW/OpenTraderWorld/issues), avec le symptôme et quelques lignes de log.
- **Écrivez un guide** dans l'Editor de l'application et soumettez-le aux [Community Docs](https://opentraderworld.com/docs).

| Lien | Ce que vous y trouverez |
|---|---|
| [opentraderworld.com](https://opentraderworld.com) | Accueil du projet, aperçu des modules, vote sur la feuille de route |
| [Documentation](https://g-otw.github.io/OpenTraderWorld/fr/) | Installation, configuration et référence des modules |
| [Démo en ligne](https://demo.opentraderworld.com) | Bac à sable partagé, réinitialisé toutes les 15 minutes |
| [Installation guidée](https://opentraderworld.com/hosting/setup) | Mise en place, pas à pas |

**Développé avec l'IA.** OpenTraderWorld est développé avec des assistants de code IA. Chaque changement est relu et testé par le mainteneur avant sa sortie.

## Avertissement

Ce logiciel est fourni **à des fins éducatives et informatives uniquement**. Il ne constitue
**pas** un conseil financier, d'investissement ou de trading. **UTILISEZ-LE À VOS RISQUES ET
PÉRILS.** L'auteur et toute partie affiliée **déclinent toute responsabilité** quant à vos
résultats de trading ou d'investissement, ou à toute perte ou dommage résultant de l'utilisation
de ce logiciel. Ne risquez jamais de l'argent que vous ne pouvez pas vous permettre de perdre. Il
y aura des bugs : le logiciel est fourni **« tel quel », sans garantie d'aucune sorte**. Vous seul
êtes responsable de la façon dont vous l'utilisez et des décisions que vous prenez avec.

## Licence

[FSL-1.1-MIT](LICENSE) (Functional Source License). Gratuit pour tous, y compris pour un usage
commercial, l'auto-hébergement en entreprise, la modification, la redistribution et les forks. La
seule chose qu'elle n'accorde pas est un **Competing Use** : vendre le logiciel, ou le proposer à
d'autres comme produit payant ou service hébergé. Chaque version passe en **MIT** simple deux ans
après sa publication.

Cette traduction est fournie pour information ; en cas de divergence, la version anglaise du
[README](README.md) et le texte du fichier [LICENSE](LICENSE) font foi.
