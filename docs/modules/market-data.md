# Market data & backtesting

These modules form a chain: **Historical Data** downloads price history into local datasets; **Backtest** and **Quant Tools** work on those datasets, **Charts** charts any instrument a connector serves, stored or not, and **Scanner** scans instruments on the same connectors. All four require Historical Data to be installed, since it owns the dataset catalogue they read. **Options** reads its chains straight from a connector and needs no dataset.

## Historical Data {#histdata}

Download OHLCV candles from external providers into datasets stored in your database, or [import a file](#import) you already have. Once stored, the data is yours: chart it, backtest it, export it, no re-fetching.

### Providers & credentials

Providers are configured once, centrally, as **[data connectors](/config/connectors)**: a named provider account with its credentials, an optional request limit, and the modules allowed to use it. Historical Data has **no provider settings of its own**: the **Connectors** button in the page header, next to the *Download* and *Datasets* tabs, opens the same shared screen you'd find in Settings, in a pop-up. When the picked connector lacks its credentials, the form names them and offers *Open Settings*, which opens that pop-up.

Some providers are **keyless** (Binance and Binance futures, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo Finance) and work immediately; others need an API key, and most have free tiers. A connector missing its credentials shows *needs credentials* and is skipped until you set them.

Outbound calls are counted in **Settings → API rate** so you can watch your free-tier usage.

### Downloading

Pick provider, asset type, timeframe, ticker and date range, then **Download**. Notes:

- **Tickers are checked first.** The ticker box suggests symbols from the provider as you type. On **Download**, each ticker must resolve at the provider before anything is queued: one it does not list is refused with the closest matches it does, and nothing is queued. A provider with no symbol search checks the ticker with its first download instead.
- **Futures** use contract codes: base + month letter + year digit (`F G H J K M N Q U V X Z` = Jan…Dec), e.g. `GCJ5` for April 2025 gold.
- **Options** are built from underlying, expiry, call/put and strike.
- **Intraday limits**: Yahoo Finance only serves intraday bars for a limited lookback: 30 days at 1m, 60 days at 5m and 15m, 730 days at 1h. Older history is available at **1d / 1w** without limit. On a Yahoo connector, the form warns you before you queue an impossible range.

::: warning Datasets downloaded before v0.0.15
Before v0.0.15, a download or an update that reached the current time could store the candle still forming, and later updates started after it. Such a dataset can hold **incomplete candles** (high, low, close and volume cut short). Download it again to replace them. Since v0.0.15, a candle is stored only once its period has ended.

| Provider | Datasets that can hold incomplete candles |
|---|---|
| Coinbase, Kraken, Yahoo Finance, Alpaca, Massive, EODHD, Alpha Vantage, Capital.com, Interactive Brokers | downloaded or updated before v0.0.15 |
| Binance (spot) | downloaded or updated before v0.0.12 |
| Binance USDⓈ-M, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, OANDA, TradeStation, FOREX.com | none |
:::

### Several at once

One form queues a whole batch: tick **as many timeframes** as you need and type **several tickers separated by commas** (`BTCUSDT, ETHUSDT, SOLUSDT`). One download is queued per symbol × timeframe pair (3 symbols × 2 timeframes = 6 downloads), all on the same connector and the same date range.

Before you press Download, the form **prices the batch**: how many downloads it is, roughly how many provider requests that costs, and the minimum time it will take (they run one after another to respect the provider's rate limits). When the connector carries a [request limit](/config/connectors#request-limits), a small gauge shows how much of the current window is already spent, and the line warns you when the batch goes past it. It is not blocked: the rest waits for the quota to reset and resumes on its own.

### Watching the jobs

Downloads run as background **jobs**, chunk by chunk, with live progress. Filter jobs by status, provider, timeframe or ticker; a batch is grouped under one header showing how many of its downloads are done.

- **A job that hit a limit is `waiting`, not failed.** The row says why (*quota reached* or *provider rate limit*) and counts down to the moment it resumes by itself.
- **Cancel** stops any unfinished job, and one click cancels **the rest of a batch**. A cancel takes effect within a second, even mid-request: the chunk in flight is dropped and the bars already written are kept.
- **Restart** on a failed, cancelled or partial job queues it again from where it stopped; the bars already stored are kept.
- A long park and the end of a batch raise a notification, pushed to the [channels](/config/settings#notifications) Historical Data has been granted.

### Datasets

The **Datasets** tab lists everything stored: bar counts, date range, size. Filter the list by provider, timeframe, ticker, tag or a minimum size (*Min MB*), and sort it by file size. Each row carries three buttons to where the series goes next: **Chart**, **Backtest** and **Quant**, each opening the module on that dataset. Everything that maintains the series sits in the row's **More actions** menu:

- **Fetch newer**: pull bars newer than the last one stored (top up a dataset).
- **Refresh**: a [scheduled refresh](#refresh) of its last bars.
- **Check gaps**: find missing candles, told apart from holidays and quiet minutes, and fetch the ones you pick after seeing the request estimate.
- **Export** as **CSV** or **Parquet**. CSV opens in any spreadsheet; Parquet is the same bars typed and compressed, roughly a tenth the size, read by `pd.read_parquet` with no date parsing or dtype guessing. The Parquet file also carries the instrument, timeframe and source in its own metadata, so importing it back anywhere in the app fills the form by itself.
- **Delete** a dataset (drops all its bars).

Capital.com, OANDA and FOREX.com downloads also store the **bid and ask** of every candle; for the other providers a backtest fetches them when it [needs them](#bid-ask-providers).

Imported datasets sit in the same list, named after where their file came from rather than after a provider. Their **More actions** menu has no *Fetch newer*: there is no provider behind them, and the way to extend one is another file.

#### Scheduled refresh {#refresh}

**Refresh** on a dataset sets how often its last bars are pulled again: off, every minute, 5 minutes, 15 minutes, hour or day, over a window of the last *N* bars (200 by default). Each pass goes through the dataset's own connector, a custom HTTP source included, keeps to its delay between requests and stops at its declared quota; only bars whose period has ended are written, over what is stored. The row shows when it last ran, or why it failed.

An imported dataset refreshes when it knows where its file lives: a **URL** (fetched under the same private-address guard as a custom HTTP source), or a path in the server's **import folder** (`OTW_IMPORT_DIR`, `/data/import` by default; uncomment the volume in `deploy/docker-compose.yml`). The file is read again with the mapping its last import used, and its last *N* bars are written. A path that leaves the folder, by `..` or by a link, is refused. A push source has nothing to fetch, and an import with no source has nothing to read: both refuse a refresh and say so.

### Importing your own file {#import}

**Import** on the Datasets tab reads price history you already have: an exchange dump, a broker export, a spreadsheet, a vendor's archive. CSV, TSV, TXT, JSON or **Parquet**, up to 20 MB, one row per bar.

The file never leaves your browser between steps and is never stored on the server: each step ships it again, so there is no half-finished upload to resume or clean up.

**The columns are proposed, you confirm them.** Headers are matched against a multilingual dictionary (six languages) *and* against what the values actually look like, so `Date;Ouverture;Plus haut;…` and `open_time,open,high,low,close,volume` both land mapped. A dot next to each column says how sure the detector is; anything it is unsure about is left for you. Correcting a column teaches it: the next file with that header maps itself. **Adjusted** open, high, low and close columns (a vendor's `Adj Close`) map to their own fields and are never read as the price.

A file that stacks several tables (a broker statement, each row tagged with its section) gets a **Table** picker: choose the table that holds the bars, or *Whole file, flat* to read it as one grid.

A Parquet file is read into the same grid as a CSV, so column detection, the mapping step and the preview work identically. Its types are honoured: a legacy INT96 timestamp (what Spark and older pandas write) and a `DATE` become dates, a `DECIMAL` keeps its scale, a null stays an empty cell. The same reader serves the Journal and Portfolio imports, so those accept Parquet too.

**Timestamps** are read as dates or as Unix integers in seconds, milliseconds, microseconds or nanoseconds, detected per column and overridable. A text timestamp that carries no timezone is read at the offset you pick, which decides *which period* each row belongs to, not merely how it is displayed.

**What is missing is filled, never invented.** A file with a single price column is a close series (a NAV, an index level): open, high and low are filled from the close, making a flat bar, and the form says so. A column you *did* map that is empty on a row is an error naming its line, not a zero.

Before anything is written, the preview reports over the whole file: bars, rows, columns, the first and last date, the spacing your timestamps actually have (offered as the timeframe), periods missing at that spacing, rows sharing a period, bars whose high/low do not contain their open/close, and every row that could not be read.

**What the file cannot say, you say.** A file says "Close"; it does not say the bars are AAPL daily. So the import asks for:

- **Ticker**, **asset type** and **timeframe** (the timeframe is pre-filled from the file's own spacing).
- **Source**: the broker, venue or vendor the file came from, free text. It is *part of the series identity*, so the same instrument exported by two brokers stays two datasets instead of two tapes averaged into one.
- **Name** and **tags**: your own labels, used to find the series again in the catalogue and to filter it.

**Importing twice is safe.** A re-import lands on the same dataset and overwrites period for period: same file, same result. Overlapping periods are counted in the preview before you commit.

A Parquet file exported from here skips most of that form: it already knows its ticker, asset type, timeframe and source, and only fills the boxes you left empty, so anything you typed still wins. Export, edit in pandas, import back.

Once imported, the series is an ordinary dataset: backtests, Quant Tools, journal enrichment and the portfolio's factor proxies read it like any downloaded one.

### A custom HTTP source {#custom-http}

A REST endpoint that answers candles as JSON can be a connector without any code: **Add connector**, pick **Custom HTTP source**, describe the endpoint, then **Test connection**. Each such connector is its own source, with its own provider id, so two of them never share a dataset.

| Field | What it says |
|---|---|
| URL template | The bars endpoint. `{symbol}` is required; `{tf}`, `{from}`, `{to}`, `{limit}` and `{asset_type}` are filled when present. `{from}`/`{to}` follow the timestamp unit; `{from_s}`, `{from_ms}`, `{from_iso}` (and the same for `to`) force one. |
| Method, POST body | `GET` or `POST`. A POST body is JSON with the same placeholders. |
| Timeframes | JSON from chart timeframe to the source's own token, e.g. `{"1m": "1", "1h": "60", "1d": "D"}`. Only these timeframes are offered. |
| Rows path | Dot path to the rows (`data.candles`, `result.0`). Empty when the answer is the rows. |
| Columns | JSON naming where `ts`, `open`, `high`, `low`, `close` and `volume` sit. A number is a position (each row is a list), a text is a key (each row is an object, or the answer is one object of parallel lists). `ts` and `close` are required; a missing open, high or low makes a flat bar on the close. |
| Timestamp unit | `s`, `ms` or `iso`. An ISO time without an offset is read as UTC. |
| Bar stamp | `open` (default) or `close`. A close stamp is moved back one bar. |
| Daily time zone | IANA name of where the source's day starts (`America/New_York`). Daily and weekly bars are stored at that day's midnight. |
| Asset types | Comma-separated groups the bars are filed under. Empty means `other`. |
| Bars per request, delay | The most bars one request returns (`{limit}`), and the pause kept between two requests. |
| Auth header or query parameter | Where the `auth_value` credential goes. The value itself is a sealed credential, set from the vault. |
| Symbols, Symbols URL, path, key | A fixed list for the symbol search, or an endpoint answering one. Without either, type the symbol in the chart. |
| Test symbol | What **Test connection** asks for. The test shows the last bars it parsed, exactly as a download would store them. |
| Allow private hosts | `true` to reach a server on your own network. By default an address that resolves to loopback, link-local or a private range is refused, and the error names it. |

A download walks each window: when one answer covers only part of it, the rest is asked for again, and a source still short after many requests is an error naming *Bars per request*, never a silent hole. A row that cannot be read is an error naming the row.

**Presets.** *Export preset* on a connector gives its settings as JSON, never its credentials. Paste one under *Paste a preset* in the add form to set up the same source elsewhere.

A custom HTTP source goes live by polling, like the REST providers: see [Polled live feed](/modules/charts#polled-live). A script can also push bars into one through a webhook, as for a push source below.

### Push source {#custom-push}

A source OpenTraderWorld cannot fetch (signed requests, OAuth, cursor paging, protobuf, several symbols per answer) is fed by your own script instead: **Add connector**, pick **Custom push source**, then create a webhook in [Webhooks](/modules/productivity#webhooks) with the target **Historical data** bound to it. The script POSTs JSON to the webhook URL, in any language.

| Field | What it says |
|---|---|
| Timeframes | Comma-separated timeframes the script pushes bars at (`1m, 1d`). A live chart can also fold ticks into any of them. |
| Columns, Timestamp unit, Bar stamp, Daily time zone, Asset types | Read exactly as for a custom HTTP source. |
| Symbols | An optional fixed list for the symbol search. |

Two payloads:

- `{"symbol": "ACME", "timeframe": "1m", "bars": [...]}`: the bars, as a list of lists or a list of objects following *Columns*. Bars whose period has ended are written to the dataset of `(source, asset type, symbol, timeframe)`, created on the first write. The bar still forming reaches the charts watching it but is not stored: push it again once its period is over. The newest bars reach the charts watching them. The answer says `written`, `first`, `last` and `forming_skipped` (forming bars left out). A bar that cannot be read fails the whole payload with the reason; nothing is half written.
- `{"symbol": "ACME", "tick": {"ts": ..., "price": ..., "size": ...}}`: one trade, `ts` in the timestamp unit. It folds into the forming candle of every timeframe on screen. A tick is live only: with no chart watching it is answered `ignored` and stored nowhere, and a chart that records stores the closed candles it folded.

An optional `asset_type` picks one of the source's asset types (default: the first). A body is at most 64 KB, so send long history in batches. A push source downloads nothing: the chart shows what the script has sent. The demo refuses pushes.

### Value series {#value-series}

A source can carry **one number per period** instead of candles: CPI, a rate, a sentiment index, any time series. Set **Shape** to `value` on a custom HTTP or push source and map, in *Columns*, `period_start` and `value` (both required) and optionally `released_at`, the instant the value was published. **Frequency** is `1d`, `1W`, `1M`, `1Q`, `1Y` or `irregular` (each row stands alone: rate decisions, releases), and **Unit** is free text. Timeframes are not asked for. A row with no value (empty, `null`, `NA`, `N/A`, `NaN`, `.`, `-`) is skipped and counted, never stored as 0 or as the previous value; any other text in the value column is an error.

A value source is not a market: its series are stored in [Fundamentals](/modules/fundamentals#macro), not as datasets, and its symbols are series codes.

- **HTTP.** `{symbol}` in the URL is the series code. Add the series from Fundamentals (**Add series**, your source in the provider list): it is fetched once to check the code, then refreshed with the other macro series.
- **Push.** POST `{"series": "CPI", "observations": [...]}` (rows per *Columns*, optional `"title"`) to the webhook bound to the source. The series is created on its first push.
- **File.** The import stores a file mapped with `shape: value` the same way, under the series code you give.

A period is stored once: a later value for it replaces the earlier one (latest vintage wins; no revision history), and a missing release time never erases one already stored. A row that cannot be read fails the payload with its row number.

On the chart, a series is drawn from the indicator sheet's **Data series** tab (see [Data series on the chart](/modules/charts#data-series)).

### Look before you download

You don't have to queue a job to find out whether a symbol is worth storing. The chart fetches a window through a connector and **stores nothing**; when the window looks right, **save** it and the normal download job is queued for exactly that range. Saving over bars you already hold consolidates rather than duplicating, so topping up a dataset from the chart is safe.

## Charts {#histviz}

Charts has its own page: [Charts](/modules/charts).

## Backtest {#backtest}

*Combine indicator signals, size with pyramiding, measure the edge.* Pick one dataset or a whole portfolio, define rules, run. No code.

An instrument you have not stored yet is one search away: **Search a live symbol** in the dataset picker opens the chart's instrument search, and the window you choose is downloaded and stored in Historical Data, so every run reads the same bars and can be reproduced. Quant Tools has the same button.

### Strategy

- **Entry / exit rules** per side, built from comparisons between indicators, price and fixed values. Group rules with **AND** (all must hold) or **OR** (any one is enough).
- **Direction**: long, short, or both. Options: derive the short side as the mirror of long (inverse operators, oscillator levels mirrored: RSI below 30 becomes RSI above 70; ADX, ATR and volume filters kept as they are), and **stop & reverse** (flip position when the opposite signal fires).
- **Stop-loss / take-profit** per side: each is a checkbox you turn on or off independently (percent of average entry, or a multiple of the ATR of the last candle closed before the entry). With no exit rules, exits happen via SL/TP, the trailing stop or reversal.
- **Trailing stop** per side: a percent of the best price since entry or a price distance (*Distance*), optionally held off until the trade is that far in profit (*Start at*), with an optional move to the entry price (*Breakeven at*). Its level is recalculated at each candle close and never loosens; the exit triggers inside the candle, like the stop-loss.

### Sizing, account & costs

- Size by **percent of equity** or **fixed quantity/lots/contracts**, with **leverage** and **starting capital**. Fixed quantity **scales with leverage**, following the retail convention, so a leverage of 3 on a fixed size of 1 opens 3 units.
- **Pyramiding**: allow up to N stacked entries when the entry signal re-fires; SL/TP then track the average entry price. An add is sent at the open, before the candle is tested: a candle that then hits the stop closes the position the add made, and a stop the add moved (breakeven) is tested on that same candle.
- **Costs**: fee (fixed or % of notional, per trade or per unit) and **spread %**, so results aren't fantasy. A fee can be negative, for a maker rebate or a broker that pays per fill. The entry fee leaves the cash at the fill, as a broker debits it, so the equity, drawdown and adds of an open position are net of it.
- Settings with no meaning (no capital, a size or leverage of zero or below, a contract worth nothing, a grid that cannot be traded) are refused before the run, and so is a dataset with a candle that is not one (a high below the low, a price that is not a number), with that candle named.

### Sizing (advanced)

Beyond percent-of-equity and fixed quantity:

- **Risk per trade**: size so a stop-loss hit costs a fixed % of equity (needs a stop on the traded side).
- **Fractional Kelly**: size from the win rate and payoff of the strategy's last *N* signal trades, skipped ones included (a breakeven trade is neither a win nor a loss), scaled by your chosen fraction and capped; a warm-up size is used until the window fills. A losing stretch pauses entries without stopping them for good: they resume once the edge comes back.
- **Equity tiers**: a table of thresholds; the highest tier whose level is ≤ current equity sets the size.

### Portfolio (multi-asset)

Add several datasets (up to 8) and run one strategy across all of them on a **merged clock** (all locked to the same timeframe):

- An **alignment preview** shows the merged-clock length, the overlapping window, indicator warm-up bars (including the cumulative lookback of a chained custom indicator), and per-asset missing bars, all before you simulate.
- **Portfolio limits**: cap the number of open positions and total / per-asset exposure. A position held at an open keeps its slot there even when it closes later in that candle.
- **Sessions**: assets whose candles open at different hours (a crypto day at 00:00 UTC, a New York one at 13:30) act in that order. An order at the earlier open sizes and checks its limits on the later asset's previous close, not on an open that has not happened yet.
- A **per-asset breakdown** reports trades, net PnL, fees, win rate and exposure for each instrument.

### Grid strategy

A ladder of price levels on **one** dataset, between a lower and upper bound; each cell buys low and sells at the next level up, **long**, **short** or **neutral**. Size a fixed quantity per level or split a total budget across cells, with optional stops above/below the ladder. Results report fills, round trips and end inventory.

- **Neutral** trades both sides of the centre line: the cells below it buy and sell one level up, the cells above it sell short and buy back one level down. It needs an odd number of levels.
- A buy rests only on a line **below** the last close (a sell above it), and fills at the line, or at the open when the candle opens past it. Targets fill the same way.
- A **stop** below or above the ladder fills at its level (at the open on a gap), after the fills the price met on its way to it, then halts the grid.
- With no bounds, the ladder spans the range known so far: the lowest low and highest high of the candles before each one.
- Outside the trading window with *close*, the inventory goes at the open, before anything else in the candle.

### DCA (savings plan)

A third mode next to signal rules and the grid, for the way most money is actually invested: a **weighted basket**, bought over time, never rebalanced.

- **Weights, fixed.** Every euro deployed is split by the weights you set per ticker. Nothing is rebalanced, so a rule that fires on one asset of five deploys that asset's own share.
- **Money in.** The starting capital is bought in one shot at each asset's first bar. Everything after it is **new money**: a recurring contribution (per bar, day, week, month, quarter or year, invested on arrival or kept as cash), and buy rules that pay an amount in when their condition holds.
- **Buy rules**: a fixed amount, a % of cash, of the portfolio or of the cost basis, with a maximum number of fires and a cooldown, filled at the next bar's open.
- **Sell rules**: a % of the position, the whole position, a number of units or an amount, triggered by a **gain objective**, a condition, or both, with the proceeds kept as cash or withdrawn.
- **Conditions** are the engine's ordinary rule groups plus two families written for this mode: **market metrics** (drop from the high, rise from the low, change over N bars, change since the start, relative volume) and the **live position** (P&L %, drift since the last buy, average cost, units, value, weight %, cash %, drawdown). They are evaluated on a **weighted basket index** by default, or per asset, which then buys only the assets that hold.
- **Measures for a savings plan**, not for a strategy: drawdown and Sharpe on the **deposit-adjusted (time-weighted)** curve, so a deposit is not read as a rally; return on the money in; **IRR** for the money-weighted return; and a benchmark of the same total contributed deployed in one lump sum at the start.

Sizing, pyramiding and stops do not apply here: the plan's own rules decide every fill.

### Trading window

A **Filters** step decides *when* the strategy may open, on the clock you choose: a named time zone (`America/New_York`), which follows daylight saving, or a fixed UTC offset, which does not:

- **Weekdays** and **sessions** (several per day, an end before its start wraps past midnight).
- **Calendar**: trade only on given dates, or never on them. *Never* wins over *only*.
- Outside the window the position is either **kept** or **closed**, and pyramiding adds can be blocked too. Entries are gated; exits, stops and take-profits keep running on every bar.

### Costs & execution realism

- **Slippage**: a fixed number of ticks or a percent of price, applied to every fill.
- **Funding**: a constant annual rate on open notional for perp estimates (longs pay, shorts receive).
- **Circuit breakers**: halt trading after a max daily loss (for the day) or a max drawdown (for the run).
- **Instrument profile**: price tick, lot step, minimum quantity and contract multiplier, so sizes and prices snap to a realistic contract. Every fill and every stop, target, limit and grid line is rounded onto the tick, against the trader: a buy pays the tick above, a long's stop sits a tick lower.

### Order execution {#execution}

How stops and targets fill, always:

- A trade is tested against its stop and take profit **on the candle it opens in**, not from the next one.
- The **take profit is a limit order**: it fills at the target, with no slippage and no spread charged, once the side that deals reaches it (the bid for a long, the ask for a short), or only once the price **trades through** it if you pick that (Advanced, *Execution*). A candle that **opens past the target** fills it at that open, before anything else in the candle.
- The **stop loss is a stop order**: it fills at the stop, or at the open when the candle gaps past it, and pays spread and slippage.
- When one candle reaches **both** the stop and the target and nothing else says which came first, the stop wins.
- A trade closed inside a candle (stop, target, limit) is not reopened at that candle's open, a price from before the exit: a new entry waits for the next candle.
- Every signal decided at a close is acted on at the **next open**: an entry, the exit condition, and *exit when the entry stops holding*. Nothing fills at the close that produced its own decision.
- MAE and MFE count only what the trade lived through: from its fill to its exit, never the rest of the candle after it left.

Options in the **Advanced** step (*Execution*), all off by default:

- **Entry order**: market, or **limit**. A limit rests below the reference to buy and above it to sell, at an offset (percent, price distance or ATR multiple) from the signal candle's close or the next candle's open. It stays valid for the number of candles you set, fills on a touch or only when the price trades through it, and fills at its own price with no slippage (at the open when a candle opens past it). A signal that keeps holding does not move a resting order. Pyramid adds follow the same rule.
- **Exit order**: the same choice for signal exits (the exit condition, and *exit when the entry stops holding*). An exit limit that does not fill in time either **goes market** at the next open or is **cancelled**. A stop-and-reverse stays a market flip.
- **Check lower timeframe for SL/TP**: when a candle reaches both the stop and the target, or a limit fills mid-candle, the run reads a lower timeframe of the same instrument (same provider) inside *that candle only* to see what came first. It reads a stored dataset at that timeframe first, then candles downloaded by an earlier run, which are kept for later runs. *Auto* takes the finest stored timeframe, otherwise the finest the provider serves in one request per candle. Lower-timeframe candles that do not match the candle (different extremes) are not used.
- **Download missing lower-timeframe candles**: with this option, the candles a run needs and does not hold are downloaded from the provider, and only those. After a run, a notice says how many candles settled as a stop for want of them, with the cost (requests and time) and a checkbox to fetch them. A download up to about 4 minutes starts by itself in a progress window; a longer one waits for you, with the provider's rate limit and the quota left on its connector, since it can fail when not enough is left. The run then replays with the downloaded candles. When the provider refuses (no permission or subscription for that data, a key, a rate limit) or fails three times in a row, the run stops asking it and says so next to the results. A [bot](/modules/robots) with the option downloads the candles under the candle that just closed when it needs them, waiting a moment for the provider to publish them; without the option, or when they never come, the stop wins.
- **Use bid/ask prices**: fills read the bid and ask instead of the mid and the spread (a market buy pays the ask, a long's stop and target trigger on the bid). They are fetched from the provider only for the candles where a fill can happen, the easiest way it offers (see the table below), and kept for later runs. A short fetch starts by itself after the run, a long one asks first, with the same progress window as the lower timeframe. A candle without bid/ask uses the spread, and the result says how many did. Providers with no historical bid/ask leave the option off and say why.
- **Separate maker fee** (in the Costs block): limit fills (entry and exit limits, take profit) pay their own fee, negative for a rebate.
- **Raw prices**: stocks and ETFs are priced on bars adjusted for splits and dividends where the provider gives them (Yahoo, EODHD, Alpaca; Interactive Brokers bars come split-adjusted). Tick this to run on prices as traded. A stock dataset with no adjusted series is flagged next to the results.

The result shows limit orders placed, filled and expired, how many candles had both a stop and a target in reach and how they were settled (lower timeframe or worst case), and how many fills were priced on bid/ask.

#### Bid/ask and live price by provider {#bid-ask-providers}

| Provider | Historical bid/ask (backtest) | Live price (bot stops, targets, limits) | Live bid/ask (bot fills) |
|---|---|---|---|
| Capital.com | Bid and ask candles | Yes | Yes |
| OANDA | Bid and ask candles | No, checked at candle close | Not used |
| Interactive Brokers | Bid and ask candle series | Yes | Yes |
| FOREX.com | Bid and ask candles | No, checked at candle close | Not used |
| Alpaca | Quotes at the candle's open and close (stocks, ETFs, crypto) | Yes | Yes |
| Massive | Quotes at the candle's open and close (stocks, ETFs, options, forex) | Yes | Yes |
| Binance, Binance Futures, Kraken, OKX, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, Coinbase | None, the spread applies | Yes | Yes |
| TradeStation, Yahoo, EODHD, Alpha Vantage | None, the spread applies | No, checked at candle close | Not used |

With quotes read at the open and the close, the spread inside the candle is their average around the candle's own high and low.

#### Bots on the live price {#paper-live}

A [trading bot](/modules/robots) (what paper sessions became) reads its signals on closed candles, at its timeframe, and watches its levels on the live price in between:

- The **stop loss, the take profit and limit orders** (entry and exit) trigger on the first live price that reaches them, without waiting for the candle to close. The **trailing stop** still moves at each close, and the live price triggers it at the level set then.
- The fill is priced on the live bid/ask when the strategy uses bid/ask, otherwise on the live price: the strategy's spread and slippage are not added, since the costs are the broker's. It is **alerted at once**, and the next run replays it on its candle as it happened, without a second alert.
- A provider with no live price for the instrument is named in the bot wizard and in the bot's settings: there, stops, targets and limits are checked at candle close. If the live feed stops, or the app is offline, the candle takes over again and the bot's log says so.
- An entry is **alerted at the close that gives its signal**. A market order is announced at that close's price, with its size (taken on the equity marked at that close) and its **amount** of money for a broker that takes a notional order in fractional units, then fills at the next open: on the first live price when the provider streams one (its stop and target are then watched live from that fill), otherwise at that candle's open once it has closed. The price is updated without a second alert. A limit order is announced when it is placed (*Triggering limit order*), and its fill is alerted when it happens.
- A limit entry filled live gets its stop and target from the next run; until then that position is protected at candle close.

A bot runs the same engine as the backtest, with the strategy's signals, stop, target and execution options, but not its costs, trading window, capital or instrument (see [Run as bot](#run-as-robot)). With *Download missing lower-timeframe candles* or bid/ask on, a run fetches what the candle that just closed needs, waiting a moment for the provider to publish it. The bot's dashboard lists the orders it has pending.

### Strategies and custom indicators

- **Named strategies**: save, search, duplicate and edit full strategy configurations. The **Strategies** window searches them by name or tag, filters by tag and sorts newest or oldest first; each row has *Open*, *Automate* (see [Run as bot](#run-as-robot)), duplicate and delete. Saving asks for a name and tags, and over a saved strategy offers *Save as new* or *Overwrite*.
- **Strategy versions** (opt-in): with versioning on in [Settings → Versioning](/config/settings#versioning), a saved strategy can be versioned from the history menu in the header. Save a version (dated, with an optional note), review what each step said, restore it (the restored state is saved as one new version, noted with the restored version's date, and keeps its name) or delete it. The history opens in a window with a search over notes and dates; the version matching the current strategy is marked. Notes are capped at 500 characters. Unsaved edits are saved before the version is taken. Turning versioning off for a strategy asks whether to keep or delete its versions. Deleting a strategy with versions asks whether to keep them; kept ones can restore it from **Deleted strategies** in the header of the **Strategies** window. Agents with Backtest write access can do the same through [MCP](/config/ai-agents), saving a version after each update like a commit.
- **Custom indicators**: build your own from named steps, no code. Each step either applies a built-in indicator to a **source** (a price field or the output of an earlier step) or computes a **formula** referencing earlier steps by name (`@volume / @vol_avg`, with `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). This lets you chain indicators: a Hull MA of an RSI, a MACD of an RSI, a smoothed volume ratio, and so on. Indicators that read full candles (ATR, Stochastic, ADX, VWAP…) only apply to the price, not to a derived step. The highlighted step(s) are the output. Custom indicators become operands in the rule editor alongside the built-ins, and the library is **shared with the chart**, which draws the same definition ([Custom indicators on the chart](/modules/charts#custom-indicators-on-the-chart)).
- **Searchable indicator picker**: pick indicators from a grouped, type-to-filter list (in both the rule editor and the custom-indicator builder) instead of scrolling one long dropdown.

### Date windows and parameter sweeps (API)

**Date windows.** The **Data** step's *Backtest period* (*Start*, *End*) restricts the simulated span of every selected dataset, each clipped to the candles it holds; left empty, the run uses all the data. That is what walk-forward validation and regime slicing need: run 2019 to 2021, then 2022 to 2024, and compare. Over the API, the same window is `from` / `to` on a run (and on the alignment preview), `to` inclusive of the whole day.

**Parameter sweeps** live on the API rather than in the form. They exist for the [assistant](/modules/agent) and for anyone driving the app over [MCP](/config/ai-agents):

- **`POST /api/backtest/sweep`**: run a parameter grid server-side and get **every trial back**, along with the trial count. Grid paths reach into arrays (`long.entry.conditions.0.left.period`), so indicator periods are sweepable; capped at 4 axes and 64 trials.

A sweep also returns a **deflated Sharpe**: the Sharpe the best of N *worthless* strategies would be expected to reach, given how much these particular trials varied. Compare the winner against that bar, not against zero: on real daily bars, the best of eight moving-average crossovers scoring 0.59 against a selection bar of 0.70 means *no evidence of an edge*, which the maximum alone would have hidden.

It also returns the **probability of backtest overfitting** (PBO) of the grid: the trials' equity curves are cut into 16 blocks, every half is used once as the in-sample and once as the out-of-sample set, and PBO is the share of splits where the in-sample winner ranks in the bottom half out of sample. The Quant [Compare](#quant) tab computes the same figure on saved runs.

### Optimizer

Take a finished run and **vary its parameters**: indicator lengths and thresholds per side, stops (trailing stop included), sizing, costs, portfolio limits, grid settings, and which weekdays to exclude (every subset is tried). Each parameter gets a from / to / step, and the header counts the variants as you widen them, capped so a grid stays finite.

- **Before it starts**, it estimates the cost from what past runs measured on your machine: milliseconds per variant, workers, total time. You can stop at any point and keep what has been computed.
- **Ranking** on the metric you pick (Sharpe, Sortino, return, net P&L, profit factor, win rate, expectancy, avg trade, max drawdown, trades); any column re-sorts afterwards. With an out-of-sample split, every ranked figure is the **in-sample** one, and the out-of-sample return is shown but never ranked: a winner picked on it would have seen it.
- **Analysis** shows the spread of the chosen metric across every variant: worst, average, best, and how many came out positive. A single good number means little if its neighbours are terrible. Per parameter, it shows what each of its values averaged and its best: a parameter whose bars are all the same height did not matter.
- **3D cloud** draws one dot per variant on three axes you pick (a metric or a swept parameter), coloured profitable, losing or flat. Drag to rotate, wheel to zoom, narrow each axis with its slider, and click a dot to open that variant.
- **Multiple-testing haircut**: measured on the candles per year the data actually has (a 24/7 market has about five times more hourly candles than a stock), the best Sharpe is shown against the **selection bar**, the Sharpe the best of that many *worthless* strategies would be expected to reach. Below the bar, trying this many variants is enough to explain the winner.
- Click a variant to read its **full backtest**, replayed from its own settings. Nothing is stored until you **keep** it in the history.

### Out-of-sample split

Split the data into an **in-sample** head and an **out-of-sample** tail; the strategy runs on both and the two stat blocks (return, profit factor, win rate, max drawdown, trades) are shown side by side. A large gap between the columns is a sign of overfitting.

### Run as bot {#run-as-robot}

*A finished run, left running forward.* **Run as bot** on a result, or **Automate** on a saved strategy in the **Strategies** window, opens the wizard of [Trading Bots](/modules/robots), where the instruments, account, capital, guards, schedule and notifications are set. Paper sessions now live there, with their data, grants and channels; an old paper link opens the bot's page.

A bot runs the ordinary backtest engine, on its own terms:

- **Only the signals are frozen.** The strategy's entries, exits, stop and target are kept as they ran; editing the strategy afterwards changes nothing on the bot until you update it. The money is the bot's: its allocation, share in one position, leverage and entries per position (one on a broker account). Its exclusions replace the strategy's trading window. Fees, spread, slippage and funding are left to the broker, and the tick size, point value and size step come from the venue.
- **Its own instruments.** The wizard's *Instruments* step picks what the bot trades, each with its data source, which can be changed later.
- **It starts now, not in the past.** A signal bot acts only on the last closed candle: what the window shows before it is never recorded nor alerted, and the positions it takes are carried forward as they were filled. A grid or DCA bot seeds its book from the window once, summarized in a single event.
- **On the strategy's clock.** The bot runs at each close of its strategy's timeframe and decides on the candle that just closed. It **downloads the candle it waits for**, once closed; a run that finds no new candle costs nothing. The schedule set in the wizard plans a **status report**, not the runs.
- **First run at creation.** The bot runs at once, in a window that follows its history download (*Run in background* to close it). On a broker account, the same window then offers to *Arm* it.
- **Exclusions**: whole days, hour ranges and date ranges in the bot's time zone, where it opens nothing and still manages its exits. With *Leave the market*, it also cancels its orders and closes its positions when a period starts.
- Its stops, targets and limits are watched [on the live price](#paper-live) between closes.

### Results

- Headline stats: return (vs **buy & hold**), net PnL and fees, win rate, profit factor, expectancy, max drawdown, Sharpe/Sortino. On a portfolio, buy & hold is an equal-weight basket of its assets.
- **Warnings** over the results say what the numbers hide: no trade opened (with what to check), fewer than 30 trades, trades lasting about one bar, a run with no costs, an out-of-sample tail with no trade.
- **Holes in the data.** No trade is carried across a stretch of missing candles: a trade cut by one is left out of the results, counted and listed (*Show excluded trades*). Each hole says whether it is not downloaded yet, downloading, or has no data at the provider, and *Download the missing data* queues the downloads from the result.
- **Equity curve** overlaid on price with entry/exit markers.
- A full **performance summary** (gross profit/loss, payoff ratio, largest win/loss, max consecutive wins/losses, average bars in trade…) and the complete **list of trades** with per-trade **MAE/MFE** (worst open loss / best open profit while in the trade), filterable, and exit reasons (signal faded, exit signal, stop-loss, trailing stop, take-profit, reversed, grid reset, window closed, data end).
- **Insights** on a saved run reads its trades for patterns worth acting on, see [Insights](/modules/journal#insights).
- **History** keeps every run on its own, the last 300 of them; a run you star, or name with *Save results*, is never pruned. The **History** window searches by symbol or name, shows *All* or *Starred*, and per run offers *Load settings*, *Report*, star and delete, plus *Clear history*. The **Reports** menu of a finished run exports it whole, per side and per asset: a **PDF** with every chart (*Print / PDF* opens the report page for your browser to print), or **Markdown** with the figures alone (*Download .md*). Neither carries the trade list; the file is named after the strategy and the moment it was exported.

## Quant Tools {#quant}

Analytics on your datasets, your saved backtests and, for derivatives, straight from a provider. The tabs come in six groups.

Which tabs need what:

- **Asset** and **Multi-asset** read stored [Historical Data](#histdata) datasets. **Search a live symbol** in the picker stores one on the spot, as in [Backtest](#backtest).
- **Strategy** reads saved [Backtest](#backtest) runs.
- **Sizing** and **Calculators** take numbers you type (volatility targeting also reads a dataset).
- **Derivatives** reads an Interactive Brokers or Massive [connector](/config/connectors) granted to Quant.

### Asset

One dataset and one time window, shared by every tab of the group.

- **Risk**: annualized historical volatility, max drawdown, **Value at Risk** and **Conditional VaR** at your confidence. The tail beyond the VaR is estimated three ways (normal, Cornish-Fisher, a Generalized Pareto fit of the worst losses). A table lists the worst drawdowns with their depth, dates, and the bars it took to reach the trough and to recover, since one max drawdown figure hides how long the hole took to fill.
- **Statistics**: what kind of series this is.
  - Distribution against a normal of the same mean and volatility: skew, excess kurtosis, a QQ plot.
  - Serial dependence: autocorrelation of returns and of absolute returns, with Ljung-Box p-values. Returns rarely show any, absolute returns usually do: that is volatility clustering.
  - Trend or mean reversion: Hurst (R/S and DFA), variance ratios by horizon, and the price half-life.
  - Stationarity: ADF and KPSS, read together.
  - Whether the Sharpe ratio is distinguishable from luck: t-stat, probabilistic Sharpe, minimum track record length.
- **Volatility**:
  - Five estimators on the same bars. Close-to-close uses the closes only; Parkinson, Garman-Klass, Rogers-Satchell and Yang-Zhang also read the bar's range.
  - Their rolling paths.
  - A **volatility cone** that says whether today's reading is high or low for its horizon.
  - A **GARCH(1,1)** forecast with its persistence and shock half-life.
- **Regimes**:
  - A Gaussian hidden Markov model splits the returns into 2 to 4 states, calmest first, and shades the price chart by the most likely state.
  - Each state's return, volatility, time spent and typical stay.
  - The transition probabilities, and which state the market is most likely in now.
- **Events**: pick a condition (gap, big close, SMA or RSI cross, new N-bar high or low, streak, volume spike) and see what the market did next.
  - Forward returns at several horizons against the unconditional baseline over the same bars, with a p-value per horizon.
  - The average path around the event.
- **Seasonality**:
  - A month × weekday heatmap of mean return, volatility, bar range or volume, plus strips by month, weekday and (intraday only) hour.
  - Each cell shows its sample count and win rate. The hourly clock is **UTC**.

### Multi-asset

Two or more datasets with the same timeframe.

- **Portfolio**: correlation matrix, **efficient frontier** (a cloud of random allocations; click the max-Sharpe or min-volatility point to read its weights) and **risk parity**.
- **Pairs**:
  - Cointegration (Engle-Granger, and Johansen in both directions) and the spread with its hedge ratio, z-score and half-life.
  - Rolling correlation and beta.
  - Lead-lag correlation and Granger causality, to see whether one series moves first.
- **Basket**:
  - **PCA**: how many independent bets the basket really holds.
  - A correlation **dendrogram**: who moves together.
  - A **hierarchical risk parity** allocation.
  - A relative-strength table over 1, 3, 6 and 12 months.
  - A stress test that holds a weighting through each past crisis the data covers (2008, 2020, 2022 and others).
- **Regression**:
  - An asset's returns on one or more factor datasets (an index, bonds, gold, a sector).
  - Alpha with its t-stat, each factor's beta, R², tracking error and information ratio.
  - Up/down capture and a rolling beta.

Mixing asset classes is fine, including different providers: bars are matched by the **period** they belong to, not by the timestamp the provider stamped them with. A daily crypto candle opens at 00:00 UTC and a US equity one at the New York session start, and both are the same day. Two things follow, and the panel says which one applied:

- A basket that mixes a 24/7 market with an exchange-hours one is measured **weekly**. Aligned daily, the weekend move of the continuous asset would land on the same row as the other's Monday and understate how much they really move together.
- Annualization is **counted on the clock** rather than assumed: the same daily datasets are 252 periods a year on an exchange and 365 on a 24/7 market.

Intraday datasets are the exception: 4h bars anchored on a trading session and 4h bars anchored on the clock are 90 minutes apart, so a mixed-provider intraday basket is refused rather than approximated. Use daily datasets, or one provider for the whole basket.

### Strategy

Saved backtest runs. Each run is replayed on the server to regenerate its exact trades.

- **Monte Carlo**: resample a run's trades thousands of times (one by one, or in blocks to keep streaks together).
  - **Percentile bands** on the equity path, final equity and max drawdown.
  - The probability of ending at a loss.
  - A **risk of ruin**: the share of paths whose equity ever fell to a threshold you set.
  - The real equity curve drawn on top.
- **Trades**: what the trades are worth per unit of risk.
  - Expectancy in currency and in **R**, the R-multiple distribution, and **SQN** (on at most 100 trades, with Van Tharp's grading).
  - The **MAE/MFE** scatter: how much heat the winners took, how far the losers ran first.
  - 1R is the stop when the run has a percentage stop, otherwise the average loss, and the page says which. Grid and DCA runs record no MAE/MFE, so the scatter is left out for them.
- **Compare**: 2 to 20 runs on their common dates.
  - Rebased equity curves, a table of return, volatility, Sharpe and drawdown, and the correlation of their returns.
  - The **deflated Sharpe** of the best run, the others counting as the trials it was picked from.
  - The **probability of backtest overfitting** (PBO, by combinatorially symmetric cross-validation over 8 to 16 blocks). A PBO above 50% means the in-sample winner usually lands in the bottom half out of sample.

### Sizing

- **Position size**: from your stack, entry, stop and risk (percent or fixed), the **size, notional, margin, exposure and reward:risk**. It can **suggest stops** from a dataset (volatility, ATR, swing) and fill the entry from the last close.
- **Kelly**: the Kelly fraction from win rate and payoff, with half and quarter Kelly. Full Kelly maximizes long-run growth but swings hard; most traders size at half or quarter.
- **Vol targeting**:
  - Hold target volatility ÷ estimated volatility of the asset, with the estimate rolling or EWMA, capped at a maximum leverage.
  - Each bar is sized on the estimate known before it, so there is no look-ahead.
  - Shows the weight and the units to hold now for your equity, and the scaled track against holding the asset flat.
- **Risk of ruin**: the chance that a win rate, a payoff and a risk per trade reach a given drawdown, with a fixed amount or a fixed fraction risked per trade. Three answers:
  - The closed forms: Vince, for a fixed amount; the Cramér-Lundberg bound, for either sizing.
  - A simulation over the number of trades you set, with its standard error and the curve of ruin by trade count.

### Calculators

- **Options**: Black-Scholes-Merton price and greeks (vega and rho per point, theta per day), a binomial tree for American exercise with the early-exercise premium, and the **implied volatility** of a quoted price.
- **Futures basis**: from a spot and a futures price, the basis, the carry it implies per year, the implied repo, the fair value at your rate and yield, and the roll yield to the next contract.
- **Compounding**:
  - Where a capital and a return per period lead, with contributions.
  - The return needed to reach a target, and how many periods it takes.
  - The gain it takes to climb back from a drawdown.
- **Sharpe test**: for a Sharpe quoted without its data.
  - Is it distinguishable from zero, or from a benchmark?
  - How long a record does it need?
  - What is left of it once the number of strategies tried is accounted for (deflated Sharpe, with skew and kurtosis)?

### Derivatives

These read the provider directly instead of a stored dataset, so they need an **Interactive Brokers** or **Massive** connector granted to Quant.

A run is dozens of provider requests, paced by the provider. The page shows the requests done out of planned and what is being fetched. What was fetched is kept for six hours, so changing a rate or a roll rule recomputes without asking the provider again.

- **Futures curve**: the dated contracts of one product (`ES@CME` at Interactive Brokers, `ES` at Massive), expired ones included.
  - The **term structure** on the last finished session.
  - The **roll yield** between the front and the next contract over time.
  - A continuous series of holding the front and rolling, back-adjusted by ratio so it ends on today's price, next to the spliced one that jumps at each roll.
  - The roll is a calendar rule: the front is the nearest contract with more than *N* days left.
  - With a spot ticker (for example `SPX` as an index), it adds the basis, the carry `ln(F/S)` per year, the implied repo, and the mispricing against the fair value at the rate and yield you enter.
  - Massive curves use the settlement price of each session.
- **IV surface**: an underlying's option chain.
  - A few expiries spread between the minimum and maximum days you set, out-of-the-money strikes on each side, each price turned into a Black-Scholes-Merton implied volatility.
  - Smiles by expiry, the **ATM term structure**, 25-delta **risk reversal** and **butterfly**, and a check that ATM total variance never falls from one expiry to the next.
  - Interactive Brokers prices each option at the last hourly midpoint, taken the same hour as the underlying, so no options market-data subscription is needed. Massive prices each at the session close.
  - The page tells you the number of requests before you start: on a free Massive key (5 a minute) a chain takes several minutes.
- **Implied vs realized** (Interactive Brokers only): the underlying's 30-day implied volatility, up to ten years back, against the close-to-close volatility before and after each day.
  - The **volatility premium**: IV minus the volatility that followed.
  - **IV rank** and **percentile** over a lookback you choose.
  - How well IV forecast realized volatility (a regression of the realized that followed on IV).
  - The correlation of IV changes with price moves.

## Options {#options}

*Read an underlying's option chain, build a strategy, see what it can make and what it ties up.* For analysis only: OpenTraderWorld sends no option orders, and refuses them on every account. An open option position can still be closed from the broker book.

### Sources

Chains come from a data connector granted to Options: **Interactive Brokers**, **Massive** or **Alpaca**. A free Alpaca key reads the indicative feed: trades are 15 minutes late and bid and ask are modified quotes, which the page says. Set the connector's Market data feed to `sip` on a paid plan for OPRA quotes. Alpaca has no index options, and files ETFs under Equity.

### Chain

Pick a source and an underlying, then the expiries and strikes to load. A call reads at most 8 expiries and 400 contracts. Click a contract for its quote, value, greeks beside the provider's, and payoff. **Columns** (the cog) picks and orders the chain's columns. Beside the underlying, *Open on chart*, *Add to watchlist* and *Download* (its history, in Historical Data) act on it without leaving the page.

Equity and ETF options are priced as **American**, with early exercise; index options as **European**. A blank IV is not missing data: the quote sits at or under what exercising pays right now, so no volatility can explain it.

### Dividends

The chain prices with the **cash dividends** from your Fundamentals dividend provider: those announced, then the stock's pattern carried forward and marked as projected. Untick *Price with cash dividends* to type a yield instead.

### Builder

Start from a handbook template, the chain or by hand. **Saved strategies** keeps the legs under a name with notes: load one back, duplicate it, delete it, or add it to the comparison (*Compare*) to draw its payoff over the current one. The payoff shows the position at expiry, at a date you pick, and along the way to expiry. Legs with different expiries read at the front expiry, the later ones priced by the model, so their extremes are estimates.

- **IV shift** moves every leg's volatility by the same amount.
- **Sticky strike** keeps each strike's volatility when the spot moves. **Sticky delta** moves it along the loaded chain's smile.
- **Buying power** is a Reg T strategy-based estimate. Your broker may ask for more, and portfolio margin works differently.
- **Early assignment**: a short American option can be assigned on any day. The Builder flags a short call whose time value is under the next dividend, a short put whose time value is under the interest on its strike, and any in-the-money short in its last week. The check reads the price on each leg, so no warning does not mean no risk.
- **Probability of profit** is a model estimate, not real odds. Real results are often lower.
- **Commissions, fees and slippage are not counted**: no connector publishes them.

### Volatility

The IV surface and IV history panels of Quant Tools. They use Black-Scholes, so their IVs can differ slightly from the chain's.

## Scanner {#scanner}

The Scanner watches a list of instruments on each closed bar and tells you when your conditions hold. It never places an order: a hit links to the chart. It needs Historical Data, reads through the [data connectors](/config/connectors) granted to the Scanner and notifies on the [channels](/config/settings#notifications) granted to it.

### Items and hives

- An **item** is one instrument on one connector at one timeframe. Add items from the symbol lookup, or import a chart list or a watchlist.
- A watchlist symbol is added only on an exact match on exactly one connector granted to the Scanner. The others are listed with the reason, to add from the lookup.
- A **hive** groups items, and an item can sit in several. An item takes the color of its first hive unless it has its own.
- A hive holds up to 200 items by default (1 to 2000, set in the Hives tab). Each item is read once per bar, so a big hive means many reads.

### Signals

A signal is a reusable condition, built one of four ways:

- **Signal**: conditions on prices and indicators, the same ones backtests and chart alerts use, Pine Script plots from your library included. A signal that reads a script is judged over the last 400 closed bars.
- **Event**: move from the open (of the session, or of the day in a timezone), move over a number of bars, new high, new low, gap, volume spike, range expansion. A threshold fires on the bar that crosses it, not on every bar past it. A window that starts mid-session does not know the open, so it stays silent.
- **Pattern**: engulfing, pin bar, inside bar, outside bar, doji, hammer, shooting star, three bar reversal, breakout, consolidation, higher highs and lows, lower highs and lows. The exact rule of each is shown next to it.
- **Time**: market sessions, weekdays, a from/to window or an exact time, in a timezone. Alone it is a schedule; with other signals it gates them. A bar counts at the time it closed.

**Test** runs a signal on the stored bars of one item and says on how many it held.

### Alerts

An alert scans one item or one hive with one or more signals, and every signal must hold on the same closed bar. For an OR, make two alerts.

- **Notify**: one digest per run, or one message per hit. A **cooldown** blocks a second hit on the same item for that many minutes.
- **Channels**: none picked means every channel granted to the Scanner. The in-app notification always arrives.
- **Run now** scans every item's last closed bar at once. New hits are recorded and sent to the alert's channels, even when the alert is disabled. The cooldown applies, and the scheduled scan does not repeat them.
- A hit is recorded once per alert, item and bar, kept 90 days, and listed under **Hits** with its values and a link to the chart.
- A problem (deleted hive, hive over its cap, an item that cannot be read) is shown on the alert and notified once, then once more when it clears.

The scan runs every minute. An item is read only when a new bar has closed since the last one seen: from its stored dataset when that is fresh, otherwise with one small request through its connector.

### Board

The **Board** holds named boards, shown as tabs, and only the open one loads. A board is a set of views, and a view shows one hive as a **grid**, a **honeycomb** or small **line** charts (the first 48 items).

- **Color by**: change on the bar, change from the open, volume against its average, how recent the last hit is, or whether a signal is lit.
- **Sort by** orders the items, and **Hits only** hides the ones that have not hit.
- **Live** follows the live price while the page is open, up to 100 items per board. Over that, and for items whose connector cannot stream, the values stay on the last closed bar and the board says so.

In [demo mode](/guide/demo), alerts and settings are read-only, live is off and items are limited to stored datasets.
