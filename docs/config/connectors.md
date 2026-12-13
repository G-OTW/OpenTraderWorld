# Data connectors

Every module that reads market data draws from **one shared list of connectors**. A provider account is created once and granted to the modules that may use it.

Manage them in **Settings → Data connectors**, or from the connector button any data module puts next to its provider picker. Both render the same screen; the old **/connectors** page now opens the Settings section.

## What a connector is

A **connector is a named instance of a provider**, not the provider itself. Four things belong to it:

- **the provider**: Binance, Yahoo Finance, EODHD…;
- **its credentials**: typed in, or plugged from the [Vault](/config/settings#vault). Write-only: the app only ever knows *which* secret names are set;
- **an optional request limit**: a maximum number of calls per period;
- **the modules allowed to use it**: one or more, or *all modules* (a wildcard that also covers data modules added in future versions).

Several connectors of the same provider can coexist. That is the point: a read-only key for charting and a separate key for bulk downloads, each with its own limit, each granted to a different module.

## Providers

| Provider | Credentials | Asset types | Symbol search | Live stream |
|---|---|---|---|---|
| **Binance** | none | crypto | yes | yes |
| **Binance USDⓈ-M Futures** | none | crypto | yes | yes |
| **Bitfinex** | none | crypto | yes | yes |
| **Bitget** | none | crypto | yes | yes |
| **Bybit** | none | crypto | yes | yes |
| **Bybit EU** | none | crypto | yes | yes |
| **Deribit** | none | crypto | yes | yes |
| **Gate.io** | none | crypto | yes | yes |
| **KuCoin** | none | crypto | yes | yes |
| **KuCoin Futures** | none | crypto | yes | yes |
| **MEXC** | none | crypto | yes | yes |
| **OKX** | none | crypto | yes | yes |
| **Kraken** | none | crypto | yes | yes |
| **Coinbase** | none | crypto | yes | yes |
| **OANDA** | `api_token` (+ account id) | FX and CFDs | yes | polled |
| **Yahoo Finance** | none | equity, ETF, index, crypto | yes | polled |
| **Alpha Vantage** | `api_key` | equity, ETF | yes | polled |
| **EODHD** | `api_key` | equity, ETF, FX, crypto | yes | polled |
| **Alpaca** | `api_key`, `api_secret` | equity, crypto, option | yes | yes |
| **Massive (Polygon.io)** | `api_key` | equity, ETF, option, future, crypto, FX, index | yes | yes, paid plan |
| **TradeStation** | `client_id`, `client_secret`, `refresh_token` | equity, ETF, option, future, index | by symbol | polled |
| **FOREX.com (StoneX)** | `username`, `password`, `app_key` | FX and CFDs | yes | polled |
| **Capital.com** | `api_key`, `identifier`, `api_password` | FX, indices, shares, crypto (all CFDs) | yes | yes |
| **Interactive Brokers** | none (host + port) | equity, ETF, crypto, FX, index, future, option | yes | yes |
| **Custom HTTP source** | `auth_value`, when the endpoint needs one | what you declare | no | polled |
| **Custom push source** | none | what you declare | no | the ticks your script pushes |

The two custom sources read a JSON endpoint you describe, or take the bars your own script posts to a webhook: see [A custom HTTP source](/modules/market-data#custom-http) and [Push source](/modules/market-data#custom-push). The create form also lists the sources of [Fundamentals](/modules/fundamentals): EDGAR, FRED, the US Treasury, the ECB, Eurostat, the BIS, the OECD, the IMF, BLS, BEA, EIA, the US Census, the World Bank, the CFTC, FINRA, FMP, Finnhub, USAspending, LDA, USPTO and Quiver.

The keyless ones work the moment you create the connector. Each provider row links to its own API documentation and carries a note on its rate limits, and a connector that streams also carries a note on what live costs there.

### Live streaming

Live reach follows download reach: a provider that streams does so on every timeframe it downloads. Seven sources have no live socket: Yahoo Finance, Alpha Vantage, EODHD, OANDA, TradeStation, FOREX.com and the custom HTTP source. Their live candle is polled from their REST bars every 15 seconds, or every *Live poll interval (s)* set on the connector (5 seconds at least), and each poll is a request against the provider's limit.

- The crypto exchanges publish a candle channel per interval, so **every** timeframe they download they also stream, daily included: on a 24/7 market the daily candle *is* the epoch day. Bitget and OKX anchor their own daily and weekly candles on Hong Kong midnight, so both the download and the live feed ask for their UTC-aligned variants instead, and a series downloaded there lines up with one downloaded anywhere else.
- **OANDA, TradeStation and FOREX.com publish live prices the charts cannot read.** OANDA and TradeStation publish them over a long-lived HTTP response, and FOREX.com over Lightstreamer; none of the three is the WebSocket the live charts speak. Their history downloads and their account side work; the live candle is polled from the REST bars instead.
- Alpaca, Massive and Interactive Brokers publish one grain each and the chart's timeframe is folded from it: one-minute bars on Alpaca (an option's prints, since its feed has no bars), one-minute aggregates on Massive, each print on Interactive Brokers (the midpoint on cash FX and crypto, five-second bars on options and non-CME indices). **Every timeframe streams, daily and weekly included**: a daily or weekly candle takes its start from the provider's own session bars rather than from midnight UTC, and is re-read from the provider once it closes, so the stored row is the official one.
- Live is often sold separately from history. A free Massive key downloads history and is refused at the live login; Alpaca's free key streams IEX and the indicative options feed but not SIP or OPRA; Interactive Brokers serves what your account subscribes to. When a feed cannot run, the chart names which of those it is and stops, rather than reconnecting behind a dot that never turns green.
- Most of these vendors allow **one live connection per account**, so a second program on the same key takes the seat. That case is reported as such and keeps retrying, since it clears when you close the other one.
- **Best bid and ask.** The crypto exchanges, Alpaca (stocks and crypto), Massive (a separate Massive plan) and Interactive Brokers stream the venue's best bid and ask, which a chart can draw and paper trading fills on. Capital.com reads them from its bid and ask candles. Indices have none.

**Alpaca** carries one setting for this: *Market data feed*, `iex` (free plan, the default) or `sip` (paid). It selects the live socket and the feed of the Options chain; downloads are unaffected.

### The crypto derivatives providers

`BTCUSDT` is a spot pair **and** a perpetual, and the two are different series: the perpetual trades at a basis to spot and a dated contract converges to it. So which market a dataset holds is never inferred from the ticker.

- **Binance USDⓈ-M Futures** is its own provider next to Binance, not a setting on it. Contracts are spelled as the futures market spells them: `BTCUSDT` for a perpetual, `ETHUSDT_250926` for a dated one. Coin-M (inverse) contracts are not served.
- **Bitget** carries a *Market* setting, `spot` (the default) or `usdt-futures`, because it spells the same ticker identically on both books.
- **Bybit** carries the same *Market* setting, `spot` (the default), `linear` or `inverse`. Linear covers the USDT perpetuals (`BTCUSDT`), the USDC perpetuals (`BTCPERP`) and the USDT dated futures (`BTCUSDT-26DEC26`); inverse the coin-settled contracts (`BTCUSD`, `BTCUSDZ26`), whose volume is stored in the coin like every other book. Bybit publishes no option candles.
- **Bybit EU** is its own provider: bybit.eu is a separate platform with its own, thinner spot book and its own pairs (`BTCEUR`, `BTCUSDC`), so its prices are not bybit.com's.
- **Gate.io** carries a *Market* setting, `spot` (the default) or `futures` (the USDT-settled perpetuals, volume stored in the coin), since it spells the same ticker (`BTC_USDT`) on both books. Gate.io keeps only the last 10000 bars of each timeframe, so 1m history reaches back about a week and 1h about a year; an older period is refused with the date of the oldest bar.
- **KuCoin** and **KuCoin Futures** are two providers, since KuCoin runs them as separate platforms with their own symbols: `BTC-USDT` on spot, `XBTUSDTM` (USDT-margined) or `ETHUSDCM` (USDC-margined) on futures, whose volume is stored in the coin. Coin-margined contracts (`XBTUSDM`) are not served. KuCoin's own weekly spot bar opens on Thursday, so a spot week is built from days, Monday to Sunday.
- **MEXC** carries a *Market* setting, `spot` (the default, pairs written `BTCUSDT`) or `futures` (the perpetuals settled in their quote coin, written `BTC_USDT`, volume stored in the coin). MEXC keeps 30 days of 1m bars and 360 days of 5m and 15m bars; 1h and longer reach back to the listing. An older period is refused with the date of the oldest bar. One spot socket streams 30 panes at most.
- **Bitfinex** carries a *Market* setting, `spot` (the default, pairs written `BTCUSD`, or `AVAX:USD` when a code is longer than three letters) or `derivatives` (the perpetuals, written `BTCF0:USTF0`, volume stored in the coin). Every timeframe reaches back to the listing. Bitfinex keeps its own currency codes: `UST` is USDt.
- **Deribit** needs no setting: the name says the kind, `BTC-PERPETUAL` (inverse perpetual), `BTC_USDC-PERPETUAL` (USDC-settled), `BTC-27DEC26` (dated future), `BTC-27DEC26-100000-C` (option), `BTC_USDT` (spot). Its daily bar opens at 08:00 UTC, Deribit's settlement time, not at midnight. Spot pairs matched on Coinbase Exchange (`BTC_USDC`, `ETH_USDC`) have no candles at Deribit: download them from Coinbase.
- **OKX** needs no setting: its own instrument ids say which market a ticker is on, `BTC-USDT` for spot, `BTC-USDT-SWAP` for a perpetual, `BTC-USD-241227` for a dated contract.

### OANDA

The only keyed FX provider here, and its key is the account's: OANDA issues no market-data-only token, so the connector asks for the same personal access token the [broker account](/config/brokers) uses, plus the account number it reads prices through.

- **Settings**: *Account ID* (`001-004-1234567-001`) and *Environment* (`live` or `practice`, which are different hosts with different tokens).
- **Instruments** are written `base_quote`, indices and commodities included: `EUR_USD`, `XAU_USD`, `SPX500_USD`. *Test connection* reports how many the account is allowed to price.
- **Daily candles are pinned to midnight UTC.** OANDA's own default rolls the day at 17:00 New York, which is the FX session but not the day every other dataset here is stored on, so the connector asks for the UTC one.
- Volume is a **tick count**, not a traded size: a dealing desk publishes how many prices it made, not how much changed hands.

When a provider holds several connectors, the chart's live control grows an account picker: two keys are two entitlements and two connection seats, so which one is spent is your choice, not a fallback.

### TradeStation

Its market-data scope rides on the account's own OAuth key, so the connector asks for the same API key pair and refresh token the [broker account](/config/brokers) uses. There is no separate market-data credential.

- **Settings**: *Environment* (`live` or `sim`).
- **Symbols** are TradeStation's own: `AAPL` for a share, `@ES` for the continuous future, `ESH26` for a contract, `$SPX.X` for a cash index, `MSFT 260116C400` for an option. Typing one looks it up and shows what it is, which is the fastest way to catch a typo.
- **Bars are stamped at their close**, so the connector subtracts the interval and stores the open, like every other series here.
- **Only 1m, 5m, 15m and 1d are offered.** TradeStation builds intraday bars from the *session* open, so its hourly candle starts at 9:30 and would not line up with the hourly candle anywhere else in your library. Download 15m and read it at any intraday timeframe instead; the refusal says so.

### FOREX.com (StoneX)

Same story: no market-data credential of its own, so it signs in with the same username, password and AppKey as the [broker account](/config/brokers), and the two share one session.

- **A market is a number.** The API takes a numeric market id; you type `EUR/USD` and the connector resolves it. When a name matches several markets the error lists them with their ids, and you download by id.
- **No volume.** A dealing desk publishes prices, not size, so the volume column is zero rather than a plausible number.
- **A daily bar is the venue's session**, which rolls at the New York close, not at midnight UTC. That is the period StoneX actually traded and it is stored as such, so a daily series from here does not sit on top of one from a UTC-day provider.
- `4h` is refused: StoneX does not say where it starts counting one. Download `1h` and read it at 4h.

### Capital.com

The third keyed one whose key is the account's: Capital.com issues no market-data credential, so the connector signs in with the same API key, login and custom password as the [broker account](/config/brokers), and the two share one session.

- **Settings**: *Environment* (`live` or `demo`).
- **An instrument is an epic**, Capital.com's own market name: `EURUSD`, `US500`, `AAPL`, `BTCUSD`. The symbol search returns them.
- **A candle is the mid of the two sides** the desk deals on, in the download and on the live chart alike.
- **A daily bar is the venue's session**, not the UTC day, so a daily series from here does not sit on top of one from a UTC-day provider.
- **Live** rides the same session and allows 40 instruments at once. Capital.com streams the bid and the ask as two separate candles, so a pane fills once both sides have ticked.

### Interactive Brokers

The odd one out: there is no vendor URL and no API key. You run **IB Gateway** or **TWS** on your own machine and the connector speaks its socket protocol, so what it carries is an **address**, not a credential: a host and a port, stored in the clear so a failed connection can be diagnosed. The data is whatever your IB account is subscribed to.

- **Settings**: *Gateway host* (`host.docker.internal` for a gateway on the same machine, since OpenTraderWorld runs in a container) and *API port* (4001 live / 4002 paper for the Gateway, 7496 / 7497 for TWS).
- **In the gateway**: Global Configuration → API → Settings, tick *Enable ActiveX and Socket Clients*, and check the port matches. On Docker Desktop the call arrives from the host loopback, so *Allow connections from localhost only* already covers it; on Docker Engine untick it and add `172.28.53.10` to *Trusted IPs*, which takes single addresses and not a range.
- **Test connection** reports what answered, and names the setting to change when nothing does.
- **Tickers**: `AAPL`, `SAN:EUR` or `7203@TSEJ:JPY` for shares, `EURUSD` for a cash pair, an OCC symbol for an option. A future is written with its month, `ES.202512`, or with the local symbol TWS shows, `MNQU6`. Futures are looked up against the gateway before anything is downloaded, so the exchange is optional: when the ticker names more than one listing, the error lists them and you pick.
- The client id is chosen by the app in a high private band, never asked for, so nothing else you have connected to the gateway is kicked off.
- Interactive Brokers allows 60 historical requests per rolling 10 minutes **per account** on bars of 30 seconds or less: the connector paces itself there, so a long backfill of small bars is slow by design. Larger bars only wait 1.5 seconds between two requests.

Tested against **IB Gateway build 10.50.1e (25 Aug 2026)**. Older builds are expected to work, the socket protocol being negotiated down, but that one is the version this connector was verified on.

## Create one

1. **Add connector**, pick the provider, and name it: the name is what module pickers show, so *Binance charts* beats *Binance 2*.
2. Fill the credentials the provider requires, or pick them from the Vault. Keyless providers skip this.
3. Choose the **modules** it serves. Opened from a module, the new connector is granted to that module only; opened from Settings, it is granted to everything.
4. Optionally set a **request limit** (see below).

A connector missing a required credential shows *not set* next to each missing one and is skipped by every module until you set it.

## Module grants

The grant list is **server-side**: a module asking for a connector it was never given is refused, so a checkbox that only lived in the browser would have been decoration. Ticking every data module collapses back to the *all modules* wildcard, which keeps future data modules covered.

The grantable modules today:

| Module | What it reads |
|---|---|
| **Historical Data** | the download form's provider list, and the symbol lookup |
| **Charts** | the chart's symbol search, its on-demand windows and its live stream |
| **Watchlists** | the quote source of a list, or of a single symbol |
| **Trading Journal** | the candles behind the Market data and Open risk tabs |
| **Portfolio Tracker** | the candles behind the rebuilt daily curve, downloaded as Historical Data jobs |
| **Quant Tools** | the Derivatives tabs: futures contracts, option chains and implied volatility, from Interactive Brokers or Massive |
| **Fundamentals** | every source of the module: macro series, company data, aggregator datasets |
| **Scanner** | the bars of each item, for its alerts and its board |
| **Options** | the option chains, from Interactive Brokers, Massive or Alpaca |
| **Trading Bots** | a bot's candles and live price |

## Request limits

A limit is a count of outbound calls per **month**, **week**, **day**, **hour** or **minute**, tracked per connector.

- On the chart's on-demand fetches it **blocks**: once the connector is at its limit the window comes back with the bars already stored and a *request limit reached* notice, instead of quietly burning through a metered plan.
- A **Historical Data download** parks until the window rolls over, then carries on.
- A **polled live feed** pauses until the window rolls over.
- A **Fundamentals** refresh waits for the next window.
- Everywhere else in the app it is **observe-only**: it feeds the counters in [Settings → API rate](/config/settings#api-rate) and warns you, but nothing is throttled.

Leave the limit off if you'd rather let the provider be the one that says no.

## Where connectors are used

- **Historical Data**: the download form's provider list, and the symbol lookup.
- **Charts**: the Data tab searches every connector granted to the chart at once; the live stream runs on the connector you pick in the live control, or on the oldest one the chart is granted for that provider.
- **Watchlists**: the quote source of a list, or of a single symbol. CoinGecko and Yahoo remain available with no connector at all.
- **Trading Journal**: the candles behind the Market data and Open risk tabs, with a source pickable per asset type.
- **Portfolio Tracker**: the candles behind the rebuilt daily curve, downloaded as Historical Data jobs.
- **Quant Tools**: the Derivatives tabs list a product's futures contracts or an underlying's option chain and price each one. Only Interactive Brokers and Massive list them; implied volatility history comes from Interactive Brokers alone.
- **Fundamentals**: every source of the module: macro series, company data, aggregator datasets.
- **Scanner**: the bars of each item, for its alerts and its board.
- **Options**: the option chains, from Interactive Brokers, Massive or Alpaca.
- **Trading Bots**: a bot's candles and live price.

::: tip Upgrading from the old per-module settings
Historical Data's *Settings* tab and Watchlists' *Sources* tab no longer exist: they were two disconnected copies of this screen over two disconnected lists. Accounts created in either one are now connectors here, each still granted to the module it came from, so nothing changes reach on upgrade. Names are globally unique again: a name that existed in both lists is kept once and the other renamed `<name> #2`.
:::
