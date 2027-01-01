# Lab

A **research workbench**. A study holds one question, the assets it is asked on, every run made to answer it, the tables, the downloaded files and the report. You run the analyses yourself, or hand a goal to an agent that uses the same ones.

The Lab adds no engine of its own for what the app already does: statistics come from Quant Tools, signals from the Scanner, strategies from Backtest, company data from Fundamentals, tables from the Editor. It needs **Historical Data** and the **Editor** installed.

The Lab is for research. It sends no order and does not touch trading bots.

## Studies

**Lab → New study** starts from a blank study or from a template:

| Template | Asks for | Question it sets up |
|---|---|---|
| Test an idea | one dataset | Did this pattern or rule hold up in the history of the asset? |
| Discover an asset | one dataset | What are the characteristics of this asset? |
| Find assets that behave alike | one dataset | Which assets move with it or share its profile? |
| Fundamental research | one company | What do its ratios, revenue, margins and growth say? |
| Scan a set of assets | a universe | Which assets of the set stand out? |

A template fills the question, attaches the assets, puts its suggested actions on top of the catalog and writes an agent goal you can edit. Nothing starts by itself.

Studies sit in **folders** (nested), carry **tags**, and can be searched, moved, duplicated and archived. An archived study reads only. Deleting a study deletes its runs, pieces and notes; two checkboxes decide whether its tables (its Editor folder) and its temporary objects in other modules go with it.

## Universes

A **universe** is a named list of instruments (symbol, provider, timeframe) with a date range. The library (**Lab → Universes**) is shared: one universe can be attached to several studies, and a study can hold several.

**Add instruments** opens the same picker as Charts: search every source Historical Data may download from, or take a recent, favorite or stored instrument, then tick one or more timeframes for each. Rows can be reordered or removed, and **Duplicate** copies a universe.

**Start** and **End** set the widest range the universe holds; an empty end means up to now. Without a start date nothing is downloaded, and runs read what is already stored.

The table shows, for each instrument, the range and the number of bars stored, and its status: ready, to download, downloading, or download failed with the reason.

You do not have to prepare the data first: a run started from the Lab downloads the missing bars through Historical Data, waits for them, then starts. **Download** does it ahead of time. Only the part of the range that is not stored is fetched. Deleting a universe keeps the bars in Historical Data.

The Lab reads no file of its own. Import a CSV in Historical Data first, then pick it under **Stored**.

### Run scope

At the bottom of a study's **Universe** tab, **Run scope** narrows every run of that study, by hand or by the agent:

- a date range inside the universe's. An empty date takes the universe's;
- weekdays and intraday sessions. Sessions do not apply to bars of one day or more;
- dates to keep only, or to leave out.

A backtest opens trades only inside the scope. Every other action reads only the bars inside it. The result of a run states the scope it used.

## Actions

The **Actions** tab lists the catalog. Pick an action, tick the datasets, fill the form, run.

| Family | Actions |
|---|---|
| Discover | Asset profile (return, risk, distribution, volatility regime, trend, seasonality, liquidity), Similar assets |
| Quant and statistics | Risk, Statistics, Volatility, Regimes, Pairs, Basket, Portfolio, Regression, Vol targeting |
| Probabilities and events | Events (what followed a condition), Kelly, Risk of ruin |
| Signals | Signal scan: where a Scanner signal held over the history of each asset, and what followed |
| Ideas | Backtest: one strategy over each asset |
| Fundamentals | Company fundamentals, Companies side by side, Macro series |
| Code | Python script, see [Code sandbox](#code-sandbox) |

Percent fields take percents: type `2` for 2 %, `95` for a 95 % confidence.

### Signals and strategies without leaving the form

**Signal scan** takes a signal saved in the Scanner, or one built in the form: an event (move, gap, new high or low, volume spike, range expansion), a candle pattern (engulfing, pin bar, inside bar, breakout, consolidation and others) or a time of day or week. **Also set it up in the Scanner** creates a hive of these assets and an enabled alert, which then notifies on every hit.

**Backtest** takes a strategy saved in the Backtest module, run by its engine, or a rule built in the form: enter when a condition fires, hold N bars, with an optional stop and target. That rule runs in the Lab over the stored bars. The condition is judged at the close of a bar, the entry is at the open of the next one, and the result states the cost assumptions it used.

### Reading a result

A result opens with its key figures, then charts and tables. Events, Signal scan, Backtest, Pairs and Similar assets add **one sentence of verdict** against a baseline (any bar, buy and hold, a cointegration test), with the rule that produced it. With too few cases the verdict says so instead of concluding.

Assets that do not trade on the same calendar are compared on a coarser clock, and the result names it.

### Every asset at once

An action that takes one dataset can run on **every asset** of a universe, up to 100. The comparison lines the assets up in one table: sort it, choose the columns, export it as CSV or save it as a table of the study. A failed asset is listed with its reason and does not stop the others.

From a Similar assets ranking, tick rows to pair one with the target, profile them or save them as a new universe.

## Tables

A table of a study is an **Editor database**, stored in the Editor folder `Lab/<study>`. The Tables tab lists them and **Open in the Editor** gives the Editor's views, sorts and filters. There is one copy, so an edit on either side is the same edit.

## Pieces and links

**Pieces** are the files of a study: uploads, pages fetched from a URL, exports, scripts and what they produced. The viewer shows PDF, HTML, Markdown, CSV, JSON, images and text. A fetched HTML page is shown without scripts and without network access. Tick several pieces to delete them in one go.

**Linked objects** are objects of other modules the study relies on: a document, a dataset, a saved backtest, a strategy, an indicator, a Scanner signal, alert or hive, a chart list. Unlinking never deletes the object. An object deleted in its own module shows as "missing".

**Temporary objects** are the ones a run created in another module for this study. They are named `lab:<study code>/...` there, so they can be told apart. **Keep** makes one permanent and removes the prefix. They can be deleted one by one, per run or all at once; nothing is deleted without a request.

## Agent

The **Agent** tab takes a research goal. The run works on the server: close the page and come back, the feed replays from the start. You can send an instruction while it works (it is read at the end of the current round), pause, resume, stop, and continue a finished run with a follow-up. A run interrupted by a server restart can be resumed.

The agent uses the [Agent module](/modules/agent)'s providers, models, personas, memory and external MCP servers. No provider is preselected, and the Lab does not work as an agent until one is configured there. The manual part of the Lab needs none.

What it does in a run:

- runs the catalog actions, single or batch, and reads their results;
- creates and fills tables;
- fetches web pages into pieces and reads them;
- runs Python in the sandbox when it is started;
- keeps a **Plan and notes** page in the study's Editor folder (goal, plan, decisions, progress, findings, open questions), read again on every resume;
- starts **sub-agents** for bounded tasks. Each works in its own context and hands back a short result;
- writes the report, with a source on each figure.

A tool result too long for the context is stored as a piece and read in slices. Long runs are compacted into a summary.

### Access

**Access beyond the Lab** sets what a run may reach outside the study:

- **Lab research** (default): reads every module except the trading ones (brokers, orders, bots), creates in Lab, Editor, Scanner, Backtest, Charts, Quant Tools, Fundamentals and Historical Data, deletes nothing outside the study. Its levels can be changed in **Settings → MCP** under the token named "Lab research".
- **One of my tokens**: the modules and levels of an MCP token you pick.
- **Lab only**: the study, its actions, tables, pieces and notes.

**Automatic mode** off: every write outside the study asks you first, whatever the persona allows. On: creations go through. A delete asks in both cases.

### Run settings

Per study: the model of the main agent, of the sub-agents and of the summaries, the reasoning level, the context window and the compaction threshold, max output tokens, tool rounds per run and per sub-agent, sub-agents at once, prompt caching, and a limit per run in output tokens or in dollars. **Agent usage** shows tokens, cache reads and writes, requests and cost by run, by role and by model.

## Graph

The **Graph** tab draws the path of a study in lanes: inputs (datasets, web sources), runs, what agents started, outputs (tables, pieces, objects in other modules), report. It is built from the runs and the links, and updates while a run works. Click a node to open the run, the table, the piece or the object in its module.

## Report

The **Report** tab holds one Markdown report per study. There are three ways to fill it, and they combine:

- **Write with AI** starts the study's agent. It reads the current report, the notes and every result, then writes the full report, or completes the one already there. The page shows the text as it is written. It needs a configured agent, see [Agent](#agent).
- **Insert raw results** drafts it from the runs, tables and pieces. It asks before replacing a report that has content.
- Edit it by hand.

A source is cited with `[run:<id>]`, `[group:<id>]` (a batch), `[piece:<id>]` or `[table:<id>]` and reads as a numbered link to it. Export as Markdown, text or PDF.

### Charts in a report

A fenced code block of language `chart` draws a chart. It names a source of the study, never the numbers, so a chart always shows what its source holds:

````md
```chart
{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"], "title": "Sharpe by asset"}
```
````

| Source | Block |
|---|---|
| A chart of a run | `{"run": "<id>", "chart": "equity"}` |
| A key figure of a batch, one bar per asset | `{"group": "<id>", "y": "max_drawdown"}` |
| Columns of a table | `{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"]}` |
| Columns of a CSV piece | `{"piece": "<id>", "kind": "line", "x": "time", "y": ["rsi"]}` |
| An image, for example one made by a script | `{"piece": "<id>"}` |

The agent writes these blocks itself. Charts show on the page and in the PDF; one that cannot be drawn says why.

## Code sandbox

For what the catalog does not cover, a study can run a **Python script**. The sandbox is an optional, separate container. Without it the rest of the Lab works.

Start it on the host (the command is also shown in **Lab settings**, with a copy button):

```bash
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core
```

- The script gets the datasets, tables and pieces you tick, in `data/`, `tables/` and `pieces/`, listed in `inputs.json`. It writes under `out/`. Files written there become pieces, and CSV files can become tables.
- The container has no network, no access to the database and no secret. It cannot call the app either.
- Time limit per run: 120 s by default, 1800 s at most. Memory and CPU are capped by `OTW_LAB_SANDBOX_MEM` (2 GB) and `OTW_LAB_SANDBOX_CPUS` (2).
- Installed: pandas, numpy, scipy, statsmodels, scikit-learn, matplotlib, pyarrow. Add packages in **Lab settings → Extra packages**, then run the command again to rebuild the image. The network is used at build time only.

The script and its output are kept as pieces of the run, so a calculation can be read and run again.

Code starts from the app only: script execution is not in the MCP catalog.

## From an external agent

The Lab's studies, universes, actions, runs, tables, pieces, links, graph and report are in the [MCP catalog](/config/ai-agents), under the `lab` module of a token. An external agent can drive a study the way the built-in one does. Running code and downloading binary files stay out.
