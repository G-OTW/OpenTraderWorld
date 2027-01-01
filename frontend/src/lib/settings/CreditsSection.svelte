<script>
  import { t } from '$lib/i18n';
  // Credits: data sources and upstream projects each module relies on. Provider
  // attributions that a source's terms require to appear on the data itself (e.g.
  // Dataroma, TradingView) stay inside their module; this page is the central,
  // plain-view credit list. Static — edit the list below when a source changes.
  // Grouped by kind of data, not by module: the same market-data providers feed several
  // modules (quotes, watchlist, historical download), so a per-module split duplicated most
  // of the list. Market data lists every connector the platform can pull from, whether or
  // not you've configured one.
  const credits = [
    {
      group: 'Market data',
      sources: [
        { name: 'Yahoo Finance', url: 'https://finance.yahoo.com' },
        { name: 'Binance', url: 'https://www.binance.com' },
        { name: 'Binance USDⓈ-M Futures', url: 'https://www.binance.com/en/futures' },
        { name: 'Bitfinex', url: 'https://www.bitfinex.com' },
        { name: 'Bitget', url: 'https://www.bitget.com' },
        { name: 'Bybit', url: 'https://www.bybit.com' },
        { name: 'Bybit EU', url: 'https://www.bybit.eu' },
        { name: 'Deribit', url: 'https://www.deribit.com' },
        { name: 'Gate.io', url: 'https://www.gate.com' },
        { name: 'KuCoin', url: 'https://www.kucoin.com' },
        { name: 'MEXC', url: 'https://www.mexc.com' },
        { name: 'OKX', url: 'https://www.okx.com' },
        { name: 'OANDA', url: 'https://www.oanda.com' },
        { name: 'Kraken', url: 'https://www.kraken.com' },
        { name: 'Kraken Futures', url: 'https://futures.kraken.com' },
        { name: 'NinjaTrader (Tradovate)', url: 'https://ninjatrader.com' },
        { name: 'Coinbase', url: 'https://www.coinbase.com' },
        { name: 'CoinGecko', url: 'https://www.coingecko.com' },
        { name: 'Alpha Vantage', url: 'https://www.alphavantage.co' },
        { name: 'EODHD', url: 'https://eodhd.com' },
        { name: 'Alpaca', url: 'https://alpaca.markets' },
        { name: 'Massive (Polygon.io)', url: 'https://massive.com' },
        { name: 'TradeStation', url: 'https://www.tradestation.com' },
        { name: 'Capital.com', url: 'https://capital.com' },
        { name: 'FOREX.com (StoneX)', url: 'https://www.forex.com' },
        { name: 'Interactive Brokers', url: 'https://www.interactivebrokers.com' }
      ]
    },
    {
      group: 'Fundamentals',
      sources: [
        { name: 'FRED (St. Louis Fed)', url: 'https://fred.stlouisfed.org' },
        { name: 'SEC EDGAR', url: 'https://www.sec.gov/edgar' },
        { name: 'BEA', url: 'https://www.bea.gov' },
        { name: 'BLS', url: 'https://www.bls.gov' },
        { name: 'U.S. Census Bureau', url: 'https://www.census.gov' },
        { name: 'EIA', url: 'https://www.eia.gov' },
        { name: 'U.S. Treasury Fiscal Data', url: 'https://fiscaldata.treasury.gov' },
        { name: 'USAspending', url: 'https://www.usaspending.gov' },
        { name: 'USPTO', url: 'https://www.uspto.gov' },
        { name: 'CFTC', url: 'https://www.cftc.gov' },
        { name: 'FINRA', url: 'https://www.finra.org' },
        { name: 'LDA (Lobbying Disclosure)', url: 'https://lda.gov' },
        { name: 'ECB Data Portal', url: 'https://data.ecb.europa.eu' },
        { name: 'Eurostat', url: 'https://ec.europa.eu/eurostat' },
        { name: 'OECD', url: 'https://www.oecd.org' },
        { name: 'IMF', url: 'https://data.imf.org' },
        { name: 'BIS', url: 'https://data.bis.org' },
        { name: 'World Bank', url: 'https://data.worldbank.org' },
        { name: 'Finnhub', url: 'https://finnhub.io' },
        { name: 'Financial Modeling Prep', url: 'https://financialmodelingprep.com' },
        { name: 'Quiver Quantitative', url: 'https://www.quiverquant.com' }
      ]
    },
    {
      group: 'Economic calendar',
      sources: [{ name: 'TradingView', url: 'https://www.tradingview.com' }]
    },
    {
      group: 'Investor portfolios',
      sources: [{ name: 'Dataroma', url: 'https://www.dataroma.com' }]
    },
    {
      group: 'Instrument reference',
      sources: [
        { name: 'FinanceDatabase (JerBouma)', url: 'https://github.com/JerBouma/FinanceDatabase' }
      ]
    },
    {
      group: 'Exchange calendars',
      sources: [
        { name: 'exchange_calendars (gerrymanoim)', url: 'https://github.com/gerrymanoim/exchange_calendars' }
      ]
    },
    {
      group: 'FX rates',
      sources: [
        { name: 'Frankfurter', url: 'https://frankfurter.dev' },
        { name: 'open.er-api', url: 'https://www.exchangerate-api.com' }
      ]
    }
  ];
</script>

<div class="section dm-section cr-section">
  <div class="head">
    <h2>{$t('settings.credits.title')}</h2>
  </div>
  <p class="muted small">{$t('settings.credits.subtitle')}</p>

  <table class="tbl">
    <thead>
      <tr><th>{$t('settings.credits.colGroup')}</th><th>{$t('settings.credits.colSource')}</th></tr>
    </thead>
    <tbody>
      {#each credits as c (c.group)}
        {#each c.sources as s, i (s.name)}
          <tr>
            <td class="mod" class:gap={i > 0} class:open={i < c.sources.length - 1}>
              {i === 0 ? c.group : ''}
            </td>
            <td>
              <a href={s.url} target="_blank" rel="noopener noreferrer">{s.url}</a>
              <span class="name">— {s.name}</span>
            </td>
          </tr>
        {/each}
      {/each}
    </tbody>
  </table>
</div>

<style>
  .section {
    max-width: 760px;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
  }
  .muted {
    color: var(--dim);
  }
  .small {
    font-size: var(--text-base);
  }
  .tbl {
    width: 100%;
    border-collapse: collapse;
    margin-top: var(--space-3);
    font-size: var(--text-base);
  }
  .tbl th,
  .tbl td {
    text-align: left;
    padding: var(--space-2) 10px;
    border-bottom: var(--hairline) solid var(--border);
    vertical-align: top;
  }
  .tbl th {
    color: var(--muted);
    font-weight: var(--fw-medium);
    font-size: var(--text-sm);
  }
  .mod {
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .tbl a {
    color: var(--text);
    text-decoration: underline;
    word-break: break-all;
  }
  .tbl a:hover {
    text-decoration: underline;
  }
  .name {
    color: var(--muted);
    margin-left: var(--space-1);
  }
  /* Every row keeps its group cell (empty after the first) so all rows share one structure:
     a rowspan made the source cell the first child of later rows, and the settings table's
     first-child rule shifted it. The divider under the group column shows only at a group's end. */
  :global(:root .settings-module.settings-module) .cr-section table.tbl td.mod.open {
    box-shadow: none;
  }
  /* Phone: one block per source under its group heading; the link is a finger-sized target. */
  @media (max-width: 767px) {
    .tbl,
    .tbl tbody,
    .tbl tr,
    .tbl td {
      display: block;
    }
    .tbl thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .tbl td {
      height: auto;
      padding: var(--space-1) 0;
      overflow-wrap: anywhere;
    }
    .tbl td.mod {
      padding-top: var(--space-4);
      border-bottom: none;
    }
    .tbl td.gap {
      display: none;
    }
    .tbl a {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
    .name {
      display: block;
      margin-left: 0;
    }
  }
</style>
