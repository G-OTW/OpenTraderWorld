<script>
  // Performance summary table: one metric per row, columns for
  // All / Long / Short. Reads the scoped SideStats blocks the engine returns.
  import { fmtNum } from './api.js';
  import { t } from '$lib/i18n';

  // `dca` renders the plan variant: a savings plan is long-only accumulation, so a Long
  // column identical to All and an empty Short one are three columns saying one thing.
  let { stats = {}, dca = false } = $props();

  const scopes = $derived(dca ? [stats.all ?? {}] : [stats.all ?? {}, stats.long ?? {}, stats.short ?? {}]);
  // The engine reports a finite stand-in instead of an infinite profit factor so it can sort
  // and serialize. A plan whose only sell rule is a profit objective hits it every time.
  const NO_LOSS = 1e9;

  // fmt: currency-ish number (signed tint), pct, ratio, int, bars
  const ROW_DEFS = [
    { labelKey: 'backtest.perf.netProfit', key: 'net_pnl', fmt: 'signed', group: 'pnl' },
    { labelKey: 'backtest.perf.grossProfit', key: 'gross_profit', fmt: 'num' },
    { labelKey: 'backtest.perf.grossLoss', key: 'gross_loss', fmt: 'neg' },
    { labelKey: 'backtest.perf.profitFactor', key: 'profit_factor', fmt: 'ratio' },
    { labelKey: 'backtest.perf.totalFees', key: 'total_fees', fmt: 'num' },
    { labelKey: 'backtest.perf.totalTrades', key: 'trades', fmt: 'int', group: 'trades' },
    { labelKey: 'backtest.perf.winningTrades', key: 'wins', fmt: 'int' },
    { labelKey: 'backtest.perf.losingTrades', key: 'losses', fmt: 'int' },
    { labelKey: 'backtest.perf.winRate', key: 'win_rate', fmt: 'pct' },
    { labelKey: 'backtest.perf.avgTrade', key: 'avg_trade', fmt: 'signed', group: 'perTrade' },
    { labelKey: 'backtest.perf.avgWinningTrade', key: 'avg_win', fmt: 'num' },
    { labelKey: 'backtest.perf.avgLosingTrade', key: 'avg_loss', fmt: 'neg' },
    { labelKey: 'backtest.perf.payoffRatio', key: 'payoff_ratio', fmt: 'ratio' },
    { labelKey: 'backtest.perf.expectancyPerTrade', key: 'expectancy_pct', fmt: 'signedPct' },
    { labelKey: 'backtest.perf.largestWinningTrade', key: 'largest_win', fmt: 'num' },
    { labelKey: 'backtest.perf.largestLosingTrade', key: 'largest_loss', fmt: 'neg' },
    { labelKey: 'backtest.perf.maxConsecWins', key: 'max_consec_wins', fmt: 'int', group: 'streaks' },
    { labelKey: 'backtest.perf.maxConsecLosses', key: 'max_consec_losses', fmt: 'int' },
    { labelKey: 'backtest.perf.avgBarsInTrade', key: 'avg_bars_held', fmt: 'bars' }
  ];
  // The fee row of this table is the fee carried by the closed trades. In a savings plan
  // most fills never close, so the label has to say which total it is.
  const ROWS = $derived(
    ROW_DEFS.map((r) => ({
      ...r,
      label:
        dca && r.key === 'total_fees' ? $t('backtest.perf.feesOnClosed') : $t(r.labelKey)
    }))
  );

  function cell(scope, row) {
    const v = scope[row.key];
    if (v == null) return { text: '–', tone: 0 };
    switch (row.fmt) {
      case 'signed':
        return { text: fmtNum(v), tone: Math.sign(v) };
      case 'signedPct':
        return { text: `${fmtNum(v)}%`, tone: Math.sign(v) };
      case 'neg':
        return { text: v > 0 ? `−${fmtNum(v)}` : fmtNum(0), tone: v > 0 ? -1 : 0 };
      case 'pct':
        return { text: `${fmtNum(v)}%`, tone: 0 };
      case 'ratio':
        if (v >= NO_LOSS) return { text: $t('backtest.perf.noLoss'), tone: 1 };
        return { text: fmtNum(v), tone: v === 0 ? 0 : Math.sign(v - 1) };
      case 'int':
        return { text: fmtNum(v, 0), tone: 0 };
      case 'bars':
        return { text: fmtNum(v, 1), tone: 0 };
      default:
        return { text: fmtNum(v), tone: 0 };
    }
  }
</script>

<!-- A labelled region: on a narrow screen the scope columns scroll inside it, by touch or keys. -->
<div class="wrap" role="region" aria-label={$t('backtest.page.performanceSummary')}>
  <table>
    <thead>
      <tr>
        <th class="metric">{$t('backtest.perf.metric')}</th>
        {#if dca}
          <th>{$t('backtest.perf.realized')}</th>
        {:else}
          <th>{$t('backtest.perf.all')}</th>
          <th><span class="dot long"></span>{$t('backtest.side.long')}</th>
          <th><span class="dot short"></span>{$t('backtest.side.short')}</th>
        {/if}
      </tr>
    </thead>
    <tbody>
      {#each ROWS as row (row.labelKey)}
        <!-- The rows read in groups (P&L, Trades, Per trade, Streaks). -->
        {#if row.group}
          <tr class="group"><td colspan={scopes.length + 1}>{$t(`backtest.perf.group.${row.group}`)}</td></tr>
        {/if}
        <tr>
          <td class="metric">{row.label}</td>
          {#each scopes as s, i (i)}
            {@const c = cell(s, row)}
            <td class:pos={c.tone > 0} class:neg={c.tone < 0}
              class:plus={c.tone > 0 && (row.fmt === 'signed' || row.fmt === 'signedPct')}>{c.text}</td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .wrap {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    text-align: right;
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  th,
  .metric {
    font-family: var(--font);
  }
  th {
    font-weight: var(--fw-medium);
  }
  .metric {
    text-align: left;
    color: var(--muted);
  }
  td {
    color: var(--text);
  }
  .dot {
    display: inline-block;
  }
  .dot.long {
    background: var(--green);
  }
  .dot.short {
    background: var(--red);
  }
  /* ── Design V2: a table widget (radius 14, ring), sentence-case 11.5 headers, 44px rows on the
     subtle hairline, mono figures, signed P&L, ▲ / ▼ on the side columns. */
  :global(:root) .wrap {
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) table {
    font-size: var(--text-13);
  }
  :global(:root) th {
    padding: var(--space-2) var(--space-4);
    border-bottom: none;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    color: var(--text-muted);
    font-size: 11.5px;
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) td {
    height: 44px;
    padding: 0 var(--space-4);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    font-size: 12.5px;
  }
  :global(:root) tbody tr:last-child td {
    box-shadow: none;
  }
  :global(:root) tbody tr:nth-child(even) {
    background: transparent;
  }
  :global(:root) tbody tr.group td {
    height: 34px;
    background: var(--bg-subtle);
    color: var(--text-muted);
    font-family: var(--font-sans);
    font-size: 11.5px;
    font-weight: var(--weight-semibold);
    text-align: left;
  }
  /* The All column carries the run: a touch heavier than the side splits. */
  :global(:root) tbody tr:not(.group) td:nth-child(2) {
    font-weight: var(--weight-medium);
  }
  :global(:root) tbody tr:not(.group):hover td {
    background: var(--bg-subtle);
  }
  :global(:root) td.metric {
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) td.pos {
    color: var(--up);
  }
  :global(:root) td.neg {
    color: var(--down);
  }
  :global(:root) td.plus::before {
    content: '+';
  }
  :global(:root) .dot {
    width: auto;
    height: auto;
    margin-right: 4px;
    border-radius: 0;
    background: none;
    font-size: 9px;
    vertical-align: 1px;
  }
  :global(:root) .dot.long {
    color: var(--up);
  }
  :global(:root) .dot.long::before {
    content: '▲';
  }
  :global(:root) .dot.short {
    color: var(--down);
  }
  :global(:root) .dot.short::before {
    content: '▼';
  }

  /* Narrow: the metric name wraps and stays pinned while the scope columns scroll under it. */
  @media (max-width: 767px) {
    th,
    td {
      padding: var(--space-2) var(--space-3);
    }
    .metric {
      position: sticky;
      left: 0;
      z-index: 1;
      min-width: 8em;
      white-space: normal;
      background: var(--surface-2);
    }
    tbody tr:nth-child(even) .metric {
      background: color-mix(in srgb, var(--surface) 45%, var(--surface-2));
    }
  }
</style>
