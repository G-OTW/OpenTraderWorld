<div align="center">

# OpenTraderWorld

**Tu espacio de trading, en tu propia máquina.**

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Español** · [Italiano](README.it.md) · [Português](README.pt.md) · [中文](README.zh.md)

[![Website](https://img.shields.io/badge/website-opentraderworld.com-1f6feb)](https://opentraderworld.com)
[![License](https://img.shields.io/badge/license-FSL--1.1--MIT-blue)](LICENSE)
[![Docs](https://img.shields.io/github/actions/workflow/status/G-OTW/OpenTraderWorld/docs.yml?branch=master&label=docs)](https://g-otw.github.io/OpenTraderWorld/es/)
[![Docker Compose](https://img.shields.io/badge/deploy-Docker%20Compose-2496ED?logo=docker&logoColor=white)](https://g-otw.github.io/OpenTraderWorld/es/guide/install)

Una plataforma gratuita y autoalojada que reúne las herramientas que traders e inversores usan a
diario: diario, gráficos, backtesting, carteras, noticias e investigación. Tus datos se quedan en
tu máquina, y tu propio agente de IA puede trabajar a tu lado.

[**Demo en vivo**](https://demo.opentraderworld.com) ·
[Instalar](#inicio-rápido) ·
[Documentación](https://g-otw.github.io/OpenTraderWorld/es/) ·
[Sitio web](https://opentraderworld.com) ·
[Sugerir una función](https://opentraderworld.com/suggestions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/charts-dark.gif">
  <img width="80%" alt="Gráficos: un indicador Pine Script añadido desde la biblioteca y luego una línea de tendencia trazada sobre BTCUSDT, en un espacio 2×2" src="docs/public/screenshots/charts-light.gif">
</picture>

</div>

## Contenido

- [Por qué OpenTraderWorld](#por-qué-opentraderworld)
- [Capturas de pantalla](#capturas-de-pantalla)
- [Módulos](#módulos)
- [Datos y brokers](#datos-y-brokers)
- [Inicio rápido](#inicio-rápido)
- [Actualización](#actualización)
- [Arquitectura](#arquitectura)
- [Comunidad](#comunidad)
- [Aviso legal](#aviso-legal)
- [Licencia](#licencia)

## Por qué OpenTraderWorld

Un Bloomberg Terminal cuesta unos 30.000 $ al año, y lo que vende es acceso, no pantallas.
OpenTraderWorld no pretende ser el siguiente. Es el espacio de trabajo en torno a tus propias
decisiones, con los proveedores de datos que ya pagas, o con los gratuitos.

- **Gratis.** Sin suscripción, sin anuncios, sin muro de pago, sin plan pro.
- **Privado.** Funciona en tu ordenador o servidor con Docker. Sin cuenta, sin nube, sin
  telemetría. Solo responde en localhost hasta que lo abras.
- **Modular.** Más de 25 módulos. Quédate con lo que usas y desactiva el resto.
- **IA en tus términos.** Un [agente](https://g-otw.github.io/OpenTraderWorld/es/modules/agent)
  integrado con tu propio proveedor, y un [servidor MCP](https://g-otw.github.io/OpenTraderWorld/es/config/ai-agents)
  para agentes externos. Ambos desactivados hasta que los enciendas, limitados por token.
- **Automatizado, bajo tu control.** [Workflows](https://g-otw.github.io/OpenTraderWorld/es/modules/automator)
  programados para importaciones, informes, escaneos y alertas. Nada se ejecuta ni se envía si no
  lo has activado.
- **Secretos sellados.** Las credenciales se guardan en una [Bóveda](https://g-otw.github.io/OpenTraderWorld/es/config/settings#vault)
  cifrada, de solo escritura una vez guardadas y nunca enviadas al navegador.
- **7 idiomas.** Inglés, francés, alemán, español, italiano, portugués, chino.

## Capturas de pantalla

Tomadas de una instalación local. Precios, noticias y backtests son reales; las cifras del diario,
la cartera y los fundamentales son datos de ejemplo.

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/dashboard-dark.gif">
  <img alt="Dashboard: cambio entre los espacios Investor, Trader, Quant y Portfolio" src="docs/public/screenshots/dashboard-light.gif">
</picture>
<b>Dashboard</b>: un espacio por cada rol que asumes, hecho con widgets.
</td>
<td width="50%" valign="top">
<img alt="Agent: el asistente ejecuta un backtest completo de AAPL con sus herramientas y luego escribe su veredicto frente a comprar y mantener" src="docs/public/screenshots/agent-dark.gif">
<b>Agent</b>: un backtest de 10 años pedido en lenguaje natural, ejecutado de principio a fin.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/backtest-dark.gif">
  <img alt="Backtest: cargar una estrategia, añadir el conjunto de datos de AAPL, ejecutarlo y leer el informe" src="docs/public/screenshots/backtest-light.gif">
</picture>
<b>Backtest</b>: cada operación en el gráfico, comparada con comprar y mantener.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journal-dark.png">
  <img alt="Trading Journal: curva de capital y estadísticas de rendimiento" src="docs/public/screenshots/journal-light.png">
</picture>
<b>Trading Journal</b>: curva de capital, tasa de acierto, múltiplos R, patrones de comportamiento.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/portfolio-dark.png">
  <img alt="Portfolio Tracker: historial de valor, gráfico de asignación y tabla de posiciones" src="docs/public/screenshots/portfolio-light.png">
</picture>
<b>Portfolio Tracker</b>: posiciones valoradas a diario, P/L, asignación, registro completo.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/quant-dark.png">
  <img alt="Quant Tools: métricas de riesgo de BTCUSDT, curva de drawdown y distribución de rentabilidades" src="docs/public/screenshots/quant-light.png">
</picture>
<b>Quant Tools</b>: volatilidad, drawdown, VaR, correlación, frontera eficiente.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/fundamentals-dark.png">
  <img alt="Fundamentals: IPC de EE. UU. y tipo de los Fed funds en un mismo gráfico macro" src="docs/public/screenshots/fundamentals-light.png">
</picture>
<b>Fundamentals</b>: series macro, estados financieros, informes regulatorios, datos alternativos.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/automator-dark.gif">
  <img alt="Automator: abrir el workflow de informe premercado, su paso de IA y luego el historial de ejecuciones" src="docs/public/screenshots/automator-light.gif">
</picture>
<b>Automator</b>: workflows programados con pasos de IA e historial de ejecuciones.
</td>
</tr>
<tr>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/news-dark.png">
  <img alt="News: titulares de mercado de CNBC, Bloomberg, MarketWatch, CoinDesk y bancos centrales" src="docs/public/screenshots/news-light.png">
</picture>
<b>News</b>: tus feeds RSS y API JSON en un solo flujo con búsqueda.
</td>
<td valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/routines-dark.png">
  <img alt="Trading Routines: listas de premercado, ejecución y revisión del día" src="docs/public/screenshots/routines-light.png">
</picture>
<b>Trading Routines</b>: listas de premercado, en sesión y de revisión.
</td>
</tr>
</table>

## Módulos

Todos los módulos vienen con la aplicación. Recorrido completo en [la documentación de módulos](https://g-otw.github.io/OpenTraderWorld/es/modules/).

<table>
<tr>
<td valign="top" width="33%">

**Trading**

<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/market-data#backtest">Backtest</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/market-data#histviz">Charts</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#mindset">Mindset</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/config/paper-trading">Paper trading</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/market-data#scanner">Scanner</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/journal">Trading Journal</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/robots">Trading Bots</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#routines">Trading Routines</a>

</td>
<td valign="top" width="33%">

**Datos de mercado e investigación**

<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/news-research#community-docs">Community Docs</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/news-research#economics">Economic Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/news-research#findb">FinanceDatabase</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/fundamentals">Fundamentals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/market-data#histdata">Historical Data</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/lab">Lab</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/news-research#mailbox">Mailbox</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/news-research#news">News</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/market-data#options">Options</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/market-data#quant">Quant Tools</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/news-research#resources">Resources</a>

</td>
<td valign="top" width="33%">

**Carteras y finanzas**

<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/portfolio#mportfolios">Managers' Portfolios</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/portfolio#wealth">MyWealth</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/portfolio#portfolios">Portfolio Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/portfolio#subscriptions">Subscriptions</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/portfolio#taxcalc">Tax Calculator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/portfolio#watchlists">Watchlists</a>

</td>
</tr>
<tr>
<td valign="top" width="33%">

**Productividad**

<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#calendar">Calendar</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#editor">Editor</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#goals">Goals</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#prompt-store">Prompt Store</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#remindme">RemindMe</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#time">Time Tracker</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#todos">ToDo</a>

</td>
<td valign="top" width="33%">

**Automatización e IA**

<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/agent">Agent</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/automator">Automator</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/config/ai-agents">Servidor MCP</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/config/settings">Notificaciones</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/config/voice">Control por voz</a><br>
<a href="https://g-otw.github.io/OpenTraderWorld/es/modules/productivity#webhooks">Webhooks</a>

</td>
</tr>
</table>

## Datos y brokers

Una sola lista de conectores para toda la aplicación: cada cuenta de proveedor se configura una
vez, con sus credenciales selladas, y se asigna a los módulos que la usan. Una cuenta de broker
importa tus ejecuciones, posiciones y órdenes, y solo envía órdenes donde actives **Trading** para
ella.

| Proveedor | Mercados | Datos | Tiempo real | Trading |
|---|---|:-:|:-:|:-:|
| **Alpaca** | acciones, cripto, opciones | ✓ | ✓ | lectura |
| **Alpha Vantage** | acciones, ETF | ✓ | | |
| **Binance** | cripto spot | ✓ | ✓ | ✓ |
| **Binance USDⓈ-M Futures** | perpetuos y futuros cripto | ✓ | ✓ | ✓ |
| **Bitfinex** | cripto spot y perpetuos | ✓ | ✓ | ✓\* |
| **Bitget** | cripto spot y futuros USDT-M | ✓ | ✓ | ✓\* |
| **Bybit** | cripto spot, perpetuos y futuros, opciones (lectura) | ✓ | ✓ | ✓\* |
| **Bybit EU** | cripto spot | ✓ | ✓ | ✓\* |
| **Capital.com** | FX, índices, acciones, cripto (CFD) | ✓ | ✓ | lectura |
| **Coinbase** | cripto spot | ✓ | ✓ | ✓\* |
| **Deribit** | cripto spot, perpetuos, futuros y opciones | ✓ | ✓ | ✓\* |
| **EODHD** | acciones, ETF, FX, cripto | ✓ | | |
| **FOREX.com (StoneX)** | FX, CFD | ✓ | | lectura |
| **Gate.io** | cripto spot y perpetuos | ✓ | ✓ | ✓\* |
| **Interactive Brokers** | acciones, ETF, cripto, FX, índices, futuros, opciones | ✓ | ✓ | ✓ |
| **Kraken** | cripto spot | ✓ | ✓ | ✓\* |
| **Kraken Futures** | perpetuos y futuros cripto | | | ✓\* |
| **KuCoin** | cripto spot | ✓ | ✓ | ✓\* |
| **KuCoin Futures** | perpetuos y futuros cripto | ✓ | ✓ | ✓\* |
| **Massive (Polygon.io)** | acciones, ETF, opciones, futuros, cripto, FX, índices | ✓ | ✓ | |
| **MEXC** | cripto spot y perpetuos | ✓ | ✓ | ✓\* |
| **NinjaTrader** | futuros | | | lectura |
| **OANDA** | FX, CFD | ✓ | | lectura |
| **OKX** | cripto spot, perpetuos y futuros | ✓ | ✓ | ✓\* |
| **TradeStation** | acciones, ETF, opciones, futuros, índices | ✓ | | lectura |
| **Yahoo Finance** | acciones, ETF, índices, cripto | ✓ | | |
| **Paper trading** (gestionado por la aplicación) | todo lo que sirva un conector | | | ✓ |

**Datos**: historial y búsqueda de símbolos. **Tiempo real**: precios en directo con mejor bid y
ask. **Trading**: ✓ envía órdenes desde el gráfico, **lectura** solo lee ejecuciones, posiciones y
órdenes.

\* Desarrollado a partir de la documentación del broker, aún no probado en una cuenta real.

> [!WARNING]
> El trading desde el gráfico es experimental en todos los brokers. Una cuenta real solo acepta
> órdenes cuando activas **Live trading** para ella, con un tamaño máximo por orden, un tamaño
> máximo por posición y un límite de pérdida. Revisa cada orden en tu broker, empieza con poco y
> opera bajo tu propio riesgo.

El tiempo real en Interactive Brokers y Alpaca depende de tu suscripción a datos de mercado; en
Massive requiere un plan de pago. Interactive Brokers funciona a través de tu propio IB Gateway o
TWS. Detalles en las guías de [conectores](https://g-otw.github.io/OpenTraderWorld/es/config/connectors),
[cuentas de broker](https://g-otw.github.io/OpenTraderWorld/es/config/brokers) y
[trading](https://g-otw.github.io/OpenTraderWorld/es/config/trading).
¿Falta un proveedor? [Pídelo](https://github.com/G-OTW/OpenTraderWorld/issues).

## Inicio rápido

Requiere [Docker](https://g-otw.github.io/OpenTraderWorld/es/guide/docker) en macOS, Linux o Windows.

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/install.sh | bash
```

El instalador genera los secretos, descarga las imágenes, arranca el stack y muestra tu
contraseña de administrador una sola vez. Después abre **http://localhost:5454**.

- Paso a paso: [instalación guiada](https://opentraderworld.com/hosting/setup).
- Un servidor Debian o Ubuntu alquilado con tu propio dominio: el instalador de servidor refuerza
  la máquina, instala con HTTPS y configura copias de seguridad nocturnas, en una línea:
  `curl -fsSL https://get.opentraderworld.com/configure_install.sh | bash -s -- --domain app.example.com`.
  Consulta la [guía de instalación](https://g-otw.github.io/OpenTraderWorld/es/guide/install#server-installer).
- Instalación manual, servidores sin pantalla, LAN, HTTPS, exposición pública, copias de seguridad:
  [guía de instalación](https://g-otw.github.io/OpenTraderWorld/es/guide/install).
- ¿Ya tiene un proxy inverso (Nginx, Caddy, Traefik, Cloudflare Tunnel)?
  Vea la [guía de proxy inverso](https://g-otw.github.io/OpenTraderWorld/es/guide/hosting/reverse-proxy).
- ¿La página no carga por HTTP en tu red local? El modo solo HTTPS de tu navegador reescribe
  `http://` como `https://` y lo guarda en caché. Permite HTTP para ese host, o cambia a LAN + HTTPS
  en Settings → Network.

**¿Aún no quieres instalar?** La [demo en vivo](https://demo.opentraderworld.com) es un entorno de
pruebas compartido con datos realistas, que se reinicia cada 15 minutos. Los ajustes, brokers y
notificaciones están desactivados allí.

## Actualización

**Settings → Update app** te avisa cuando sale una nueva versión. Haz primero una copia de
seguridad de la base de datos; las migraciones se ejecutan en el primer arranque de la nueva
versión. Tus `.env`, `network.env` y `dns.env` se conservan.

En una máquina configurada con el instalador de servidor, `otw update` lo hace todo: copia de
seguridad, actualización y vuelta atrás si la nueva versión no responde
([instalación en servidor](https://g-otw.github.io/OpenTraderWorld/es/guide/updating#server-install)).

<details>
<summary>Instalación por defecto (imágenes precompiladas)</summary>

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
<summary>Compilación desde el código fuente (clon completo)</summary>

Las versiones son instantáneas nuevas: restablece a la versión en lugar de usar `git pull`. Esto
descarta los cambios locales en archivos versionados.

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

</details>

Detalles en [la guía de actualización](https://g-otw.github.io/OpenTraderWorld/es/guide/updating).

## Arquitectura

| Capa | Tecnología |
|---|---|
| Backend | **Rust** (Axum): API, planificador, tareas en segundo plano |
| Frontend | Aplicación de una sola página **SvelteKit** |
| Datos | **PostgreSQL**, el único lugar donde viven tus datos |
| Proxy y TLS | **Caddy**, certificados HTTPS automáticos |
| Despliegue | **Docker Compose** |

```
OpenTraderWorld/
├── install.sh     # instalador de un solo comando
├── deploy/        # stack docker-compose, setup.sh, configuración de Caddy
├── core/          # workspace Rust (API, almacenamiento, planificador, conectores)
├── frontend/      # aplicación SvelteKit
├── docs/          # sitio de documentación (VitePress)
├── fixtures/      # entradas de prueba fijas compartidas por todas las suites
├── scripts/       # comprobaciones de validación y paridad
├── testbook/      # pruebas de no regresión contra una instancia desechable
└── .github/       # workflows de CI (tests, docs, imágenes de release), plantillas de issues
```

## Comunidad

OpenTraderWorld está en desarrollo activo y crece con los comentarios de los usuarios.

- **Dale una estrella al repositorio** y compártelo: ayuda a otros traders a encontrar el proyecto.
- **Sugiere y vota** funciones en [opentraderworld.com/suggestions](https://opentraderworld.com/suggestions).
- **Informa de errores** en las [issues de GitHub](https://github.com/G-OTW/OpenTraderWorld/issues), con el síntoma y algunas líneas de log.
- **Escribe una guía** en el Editor de la aplicación y envíala a los [Community Docs](https://opentraderworld.com/docs).

| Enlace | Qué encontrarás |
|---|---|
| [opentraderworld.com](https://opentraderworld.com) | Inicio del proyecto, resumen de módulos, votación de la hoja de ruta |
| [Documentación](https://g-otw.github.io/OpenTraderWorld/es/) | Instalación, configuración y referencia de módulos |
| [Demo en vivo](https://demo.opentraderworld.com) | Entorno de pruebas compartido, reiniciado cada 15 minutos |
| [Instalación guiada](https://opentraderworld.com/hosting/setup) | Configuración, paso a paso |

**Desarrollado con IA.** OpenTraderWorld se desarrolla con asistentes de programación con IA. Cada cambio lo revisa y prueba el mantenedor antes de publicarse.

## Aviso legal

Este software tiene **fines exclusivamente educativos e informativos**. **No** constituye
asesoramiento financiero, de inversión ni de trading. **ÚSALO BAJO TU PROPIO RIESGO.** El autor y
cualquier afiliado **no asumen ninguna responsabilidad** por tus resultados de trading o inversión,
ni por pérdidas o daños derivados del uso de este software. Nunca arriesgues dinero que no puedas
permitirte perder. Habrá errores: el software se proporciona **"tal cual", sin garantía de ningún
tipo**. Solo tú eres responsable de cómo lo usas y de las decisiones que tomas con él.

## Licencia

[FSL-1.1-MIT](LICENSE) (Functional Source License). Gratis para todos, incluido el uso comercial,
el autoalojamiento en el trabajo, la modificación, la redistribución y los forks. Lo único que no
concede es un **Competing Use**: vender el software, u ofrecerlo a terceros como producto de pago
o servicio alojado. Cada versión pasa a ser **MIT** simple dos años después de su publicación.

Esta traducción se ofrece a título informativo; en caso de discrepancia, prevalecen la versión en
inglés del [README](README.md) y el texto del archivo [LICENSE](LICENSE).
