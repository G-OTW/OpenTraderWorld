# Charts {#histviz}

Chart any instrument your [connectors](/config/connectors) serve, downloaded or not. Bars you already stored are read from your database and only the missing ones are fetched. Nothing is stored unless you ask.

Charts needs the [Historical Data](/modules/market-data#histdata) module installed.

## Finding an instrument

Click the **symbol at the top left of a chart**. One search covers every connector granted to Charts, and each result names its connector. You can filter by asset type and tick or untick connectors in the same window. With an empty search, it lists your recent and stored instruments.

- **Open a file on the chart** (the upload button) charts a file of bars through the [import](/modules/market-data#import) form. It lasts for the session, unless you tick *Keep in Historical Data*.
- **Futures at Interactive Brokers**: the **continuous series** (`MNQ@CME`) is listed before the dated months. On a dated contract, bars from before it became the front month come from the continuous series, shifted by the price gap between the two. The chart marks where they stop (*Continuous*).

## Workspaces {#workspaces}

A workspace is a grid of charts, from 1x1 to 3x4. Pick rows and columns in the toolbar, drag the splitters to resize, maximize a chart, or use **Organize** to swap two charts. Each chart has its own instrument, timeframe, type and indicators.

- **Saving** is manual: *Save* (<kbd>Ctrl/⌘+S</kbd>), *Save as* and *Revert*. You are warned before leaving unsaved changes.
- **Crosshair sync**: *Off*, *Vertical* (time), *Horizontal* (price) or *Both*.
- **Link groups**: give charts the same colour with their link button and they share the symbol and the crosshair, plus the visible period when they are on the same timeframe.
- **Clocks**: *Add a time zone*, from the clock in the bottom bar.

## The instrument list {#rail}

The list on the left shows two kinds of lists. Click a row to chart it in the active chart, or drag it onto another one.

- **Chart lists**, created with `+`, plus your **Recent** instruments.
- **Watchlists** from the Watchlists module, read-only here. Editing one makes a chart list copy. *Copy this list into Watchlists* does the reverse. A row quoted by a data connector is charted on that same connector only.

## Loading history

A chart opens on the last **1500 bars**. The button at the left edge loads older ones, and nothing older is requested until you click it.

- **Timeframes**: the menu lists every size the connector serves. Type another one (`7m`, `3D`) to build a custom timeframe. Right-click a size, or press <kbd>F</kbd> over it, to add it to your **Favorites**.
- **Market closed**: an intraday chart shows the last session.
- **Cache**: loaded bars stay in your browser, see [Chart cache](/config/settings#chart-cache).

## Live streaming {#live}

The chart goes live by itself when the connector supports it. The live control shows the connection state and the delay, and starts or stops the feed. Live bars are not stored, unless the instrument is saved: closed bars are then added to its dataset.

- Charts on the same account share one connection to the provider.
- If a provider has several connectors, choose which one to use in the live control.
- What each provider streams is in [live streaming](/config/connectors#live-streaming).

### Polled live feed {#polled-live}

Providers without a live feed (Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com, custom HTTP sources) are asked for their last bars at a fixed interval. The live control then shows *polled every 15s*.

The interval is the connector setting *Live poll interval (s)*: 15 by default, from 5 to 3600. Each poll is one request per instrument on screen and counts against the connector's request limit; once that limit is spent, polling pauses until it resets. Alpha Vantage's free key allows 25 requests a day, so it lasts a few minutes.

### When live does not start

| Message | Cause | What to do |
|---|---|---|
| *Credentials* / *Plan* | Wrong credentials, or a plan without live data (a free Massive key only downloads history) | Fix the connector, then *Try again* |
| *Subscription* | Your account has no live data for this instrument (Alpaca free covers IEX, not SIP or OPRA) | Add the subscription at the provider, or pick another instrument |
| *Symbol* | The live feed does not know this symbol | Check the ticker |
| *Seat in use* | Another program uses the account's only live connection | Close it; the chart retries by itself |
| *Not supported* | This timeframe or asset type is not streamed | Pick a timeframe listed by the control |
| *Connector not granted* | Charts may not use this connector | Grant it from the link in the message |
| *Market data lines* nearly all used | Interactive Brokers limits how many symbols stream at once | Close a chart or stop a live feed |
| *Connection* | The connection dropped | Nothing, it reconnects by itself |

## Chart types and settings

- **Types**: candles, hollow candles, volume candles, OHLC bars, high-low, columns, line, line with markers, step line, area, HLC area, baseline, Heikin Ashi, Renko, range, line break, Kagi, point & figure.
- **Indicators**: on the price or in their own pane. Hide, set or remove one from its line in the chart header, which also shows its value under the cursor.
- **Moving around**: drag to pan, wheel to zoom. The range bar under the chart goes from `1D` to `All`.
- **Panes**: drag a boundary to resize, double-click it to reset, reorder with *Move pane up* and *Move pane down*.
- **Chart templates** save indicators and layout under a name, to apply to other charts.
- **Very small prices** are written `0.0₅4549`: the small digit is the number of zeros.

The cog on each chart opens its settings, with *Apply to all charts*:

| Tab | What you set |
|---|---|
| *Symbol*, *Scales*, *Canvas* | Colours, linear or log scale, scale side, grid, day separators, previous close, crosshair, tooltip, last price line and tag, countdown to bar close, bid and ask lines (live charts, where the provider streams them) |
| *Trading* | How positions, orders and fills are drawn, see [On the chart](/config/trading#on-the-chart) |
| *Data* | **Autosave data**: stores each instrument the first time you chart it. Off by default |

## Comparing two instruments

Add a second instrument to a chart and choose how to read the two:

- **Percent change**: both start from zero at the left of the window.
- **Ratio**: the first divided by the second, starting at 100. It rises when the first does better.

## Saving the chart

- **As an image**: a PNG of the chart as shown.
- **As a page**: one HTML file with the picture, the bars, the instrument, the period and the indicators. It opens offline. Nothing is uploaded.

Type, indicators and drawings are saved per instrument on the server a moment after each change. They come back in any chart, workspace or browser.

## Custom indicators on the chart

The indicator window has four tabs: **Catalog**, **Custom**, **Pine Script** and **Data series**.

**Custom** indicators share one library with [Backtest](/modules/market-data#strategies-and-custom-indicators). Build one here or pick an existing one, then choose whether it sits on the price or in its own pane. Its source can be a price, another indicator, a formula, or a [data series](#data-series) (for example `@close / @cpi`). For a change or a volatility computed on a data series, set **Between values** to *New values only*. Deleting an indicator from the library removes it from every chart and template.

**Pine Script**: paste a v5 or v6 indicator.

- It needs `//@version=5` or `6` and `indicator()`. `strategy()` and `library()` are refused.
- Not supported: `request.*`, `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*`, `strategy.*`. A plot that needs one is an error; elsewhere it is skipped with a warning.
- `alert()` and `alertcondition()` are skipped: set a chart [alert](#alerts) on the plot instead.
- Any plot can be used as a condition in a [backtest](/modules/market-data#backtest).

**Futures**: tick size, point value and currency are filled in from the [QuantConnect Lean](https://github.com/QuantConnect/Lean) database (Apache 2.0) when you leave them empty. If a contract trades on several exchanges, put the exchange in the ticker (`ES@CME`). Margins are not filled in.

## Data series on the chart {#data-series}

The **Data series** tab lists the series stored in [Fundamentals](/modules/fundamentals#macro): FRED, the ECB, a [value source](/modules/market-data#value-series) or an imported file. A series is drawn as steps, in its own pane or over the candles: each value holds until the next one.

**Placed at** sets where a value starts:

- **Release** (default): the day it was published, or the end of its period when the source gives no release date. January's CPI appears in February.
- **Period start**: the first day of its period, so before it was known.

## Drawing tools

The rail on the left of the chart has: trend line, horizontal and vertical line, horizontal ray, parallel channel, rectangle, Fibonacci retracement and extension, text, callout, long and short position (entry, target, stop and R:R), and a measure (price, percent, bars, time).

- Drag the handles to edit. The **magnet** snaps them to the open, high, low or close of a bar.
- **Style templates** save a style to reuse. One can be the default for new drawings.
- <kbd>Ctrl/⌘+C</kbd> and <kbd>Ctrl/⌘+V</kbd> copy a drawing, to another instrument too. <kbd>Ctrl/⌘+D</kbd> duplicates it. <kbd>Ctrl/⌘+Z</kbd> undoes the last drawing or quick backtest order.
- A drawing belongs to the instrument: it shows on every timeframe and every chart of that symbol.

### The objects list

It lists every drawing on the instrument, with its price. Hide, lock, delete or reorder them there; the order sets which one is on top.

## AI shortcuts {#ai-shortcuts}

A shortcut is a prompt you save once and run on any chart. The model's answer is drawn on the chart instead of written as text. You need a provider set up in the [Agent module](/modules/agent#add-a-provider).

Click the sparkles button next to **Indicators** in the chart's bar, then **Manage…** → **New shortcut**.

| Field | What it does |
|---|---|
| **Prompt** | What to look for, e.g. *the key supports and resistances of the last 200 bars*. |
| **Output** | **Levels**: prices, as horizontal lines or rays. **Points**: dots at a time and a price. **Forecast**: candles after the last bar, which are the model's guess. **Drawings**: only the tools you tick (trend line, channel, rectangle, Fibonacci, text…). |
| **Bars sent** | 10 to 5000, 200 by default. If the chart holds fewer, the stored dataset completes them. More bars cost more tokens, and the provider returns an error when they exceed the model's limit. |
| **Send indicators** | Also sends the values of the indicators visible on the chart. Off by default. |
| **Provider**, **Model** | Left as is, the agent's provider and its default model. |
| **Skill** | One of the agent's [skills](/modules/agent#memory-skills), or your own text, added to the instructions. |
| **Reasoning**, **Max tokens** | How long the model thinks, and the most it may write. Reasoning counts toward the output tokens. |

To run a shortcut, open the menu and click it. The menu shows the elapsed time and a **Cancel** button; a run stops on its own after 10 minutes. It then shows the time, the tokens and, when the provider reports it, the cost.

- The result is made of regular drawings: hide, lock or delete them one by one in the [objects list](#the-objects-list). **Remove AI drawings** deletes the ones on this instrument and leaves yours.
- A second run adds to the first, it does not replace it.
- One answer draws at most 50 objects, or 500 candles for a forecast.
- The model receives your prompt, the skill, the instrument, the bars and the indicators if you send them. It has no tools, so it cannot read your other modules or place an order.
- *Answer cut at max tokens*: raise **Max tokens** or lower **Reasoning**. The tokens already used are still billed.
- Calls are counted in **Settings → API rate**, not in the agent's **Usage**.

## Alerts {#alerts}

An alert watches the instrument and notifies you when its condition is met, in the app and on the [channels](/config/settings#notifications) you choose (all by default).

Create one from the alerts window, from a horizontal line, or from the `+` on the price scale. The `+` on the time scale creates an *at time* alert, which fires once at that time.

**Condition**: two values and how they meet. A value is a price, volume, an indicator, a Pine Script plot, a metric or a fixed number.

| Condition | Fires when |
|---|---|
| *Crosses above*, *crosses below*, *crosses* | the first value passes through the second. It does not fire if it is already past it |
| *Closes above*, *closes below* | a bar closes past the level, and again on each bar that does |

Examples: *SMA 9 crosses above SMA 21*, *change over 5 bars above 3 %*, *relative volume (20) above 2*.

**Where it is watched**:

| Mode | Works with the app closed | Reads |
|---|---|---|
| *Live, app open* (default when the provider streams the instrument) | No | the live feed |
| *Background live* | Yes | the live feed. Uses one of the provider's streams |
| *Background* | Yes | closed bars, so it can fire up to one bar late |

- A Pine Script is always read when the bar closes. A plot that looks ahead of its bar is refused.
- Indicators are read on the chart's timeframe.
- **How often**: once, every time, once per bar close, per cooldown or per market session. An expiry date is optional.

**All alerts** lists them for every instrument, with the last time each one fired and the reason when one cannot run. You can edit, pause, re-arm or delete them there. Active alerts are also marked on the scales; click a mark to open it.

### Trade on alert

Tick *Send an order to a broker account when this alert fires* to enter a position, or to exit the one you hold. Size is in *Units*, *Amount* or *Risk*. Entry, stop loss and take profit are distances: *Amount*, *% of price*, *Ticks* or *ATR 14*.

**Preview** the order, then **arm** it. It fires once and waits to be armed again. Account requirements and refusals are in [Trade on alert](/config/trading#trade-on-alert).

## Broker book {#broker-book}

Sync a [broker account](/config/brokers) and the chart shows a line for each open position, at its average cost, and for each working order. A position without an average cost gets no line.

It is read-only and updates when you press *Sync*. With trading on for the account, you also move, cancel and close from the chart: see [Trading from the chart](/config/trading), which covers the order panel, the [kill switch](/config/trading#risk-limits) and the [guards](/config/trading#guards).

**Entry and exit markers** (chart settings, *Trading* tab, off by default) show your fills of the last 30 days, 7 on Interactive Brokers.

## Quick backtest

Trade a chart by hand, without any order being sent. Turn it on with the lightning button, then **click the chart to open a position and click again to close it**. Long-press to choose the side and size, and click a marker's arrow to flip it.

- The session covers every chart of the workspace, and its figures are their total.
- Size is in units, contracts (times the point value) or notional.
- The bar under the workspace shows the result, **Undo** and **Reset**. Expand it for the **Trades**, **Statistics** and **Performance** tabs.
- R is measured against each trade's worst open loss, since there is no stop.
- The session lasts until you close it or leave the page. It is never added to the [Trading Journal](/modules/journal).

The **Backtest** button opens the instrument in [Backtest](/modules/market-data#backtest), and stores it first if needed.

## When data is missing

A notice above the chart gives the reason. The bars that did arrive stay on screen.

| Reason | What happened |
|---|---|
| **auth** | The connector's credential is missing or rejected. |
| **quota** | The connector hit its own [request limit](/config/connectors#request-limits). |
| **rate_limit** | The provider throttled the request. |
| **symbol** | The provider doesn't know this ticker. |
| **depth** | The provider won't serve history that far back at this timeframe. |
| **empty** | No bars in this window. |
| **history_start** | No older bars: the provider's history starts here. |
| **provider** | Anything else the provider returned. |
