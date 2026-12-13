<script>
  // Headline KPI row for a run: six tiles with a secondary line each. Signed values are
  // tinted green/red; the detailed breakdown lives in PerfTable / TradesTable below.
  import { fmtNum } from './api.js';
  import { t } from '$lib/i18n';

  // `dca`: a savings plan is not measured against buy and hold. `buy_hold_return_pct` then
  // carries the lump-sum line (the same total money deployed at the start), so the tile has
  // to name it for what it is. The prop doubles as the flag and the block: an accumulation
  // only plan has no round trip, so the two trade tiles read what it holds at the last bar.
  let { stats = {}, dca = false } = $props();
  const plan = $derived(dca && typeof dca === 'object' ? dca : null);
  const noTrades = $derived(!!plan && !(stats.trades ?? 0));

  const vsBH = $derived((stats.return_pct ?? 0) - (stats.buy_hold_return_pct ?? 0));

  const hero = $derived([
    {
      label: $t('backtest.stats.return'),
      value: `${fmtNum(stats.return_pct)}%`,
      signed: stats.return_pct,
      sub: $t(dca ? 'backtest.stats.returnSubLump' : 'backtest.stats.returnSub', {
        buyHold: `${fmtNum(stats.buy_hold_return_pct)}%`,
        vsBH: `${vsBH >= 0 ? '+' : ''}${fmtNum(vsBH)}%`
      })
    },
    {
      label: $t('backtest.stats.netPnl'),
      value: fmtNum(stats.net_pnl),
      signed: stats.net_pnl,
      sub: $t('backtest.stats.netPnlSub', {
        fees: fmtNum(stats.total_fees),
        final: fmtNum(stats.final_equity)
      })
    },
    ...(noTrades
      ? [
          {
            label: $t('backtest.dca.tile_unrealized'),
            value: fmtNum(plan.unrealized_pnl),
            signed: plan.unrealized_pnl,
            sub: $t('backtest.stats.holdingSub', { value: fmtNum(plan.holdings_value) })
          },
          {
            label: $t('backtest.dca.tile_fills'),
            value: fmtNum(plan.buys + plan.sells, 0),
            sub: $t('backtest.dca.fillCount', { b: plan.buys, s: plan.sells })
          }
        ]
      : [
          {
            label: $t('backtest.stats.winRate'),
            value: `${fmtNum(stats.win_rate)}%`,
            sub: $t('backtest.stats.winRateSub', {
              wins: stats.wins ?? 0,
              losses: stats.losses ?? 0,
              trades: fmtNum(stats.trades, 0)
            })
          },
          {
            label: $t('backtest.stats.profitFactor'),
            // A finite stand-in for "no losing trade", so it can sort and serialize: printing it
            // as a ratio put 1,000,000,000 on the screen, the normal case for a savings plan.
            value:
              stats.profit_factor >= 1e9 ? $t('backtest.perf.noLoss') : fmtNum(stats.profit_factor),
            signed: stats.profit_factor != null ? stats.profit_factor - 1 : null,
            sub: $t('backtest.stats.profitFactorSub', { expectancy: `${fmtNum(stats.expectancy_pct)}%` })
          }
        ]),
    {
      label: $t('backtest.stats.maxDrawdown'),
      value: `−${fmtNum(stats.max_drawdown_pct)}%`,
      signed: -(stats.max_drawdown_pct || 0),
      sub: stats.max_drawdown != null ? `−${fmtNum(stats.max_drawdown)}` : ''
    },
    {
      label: $t('backtest.stats.sharpe'),
      value: fmtNum(stats.sharpe),
      signed: stats.sharpe,
      sub: $t('backtest.stats.sharpeSub', { sortino: fmtNum(stats.sortino) })
    }
  ]);
</script>

<!-- The dark band (otw-scope-dark resolves the band's own token pair). A positive return, P&L
     or Sharpe shows its plus sign there; the profit factor is a ratio. -->
<div class="hero otw-scope-dark">
  {#each hero as c, i (c.label)}
    <div class="kpi" class:pos={c.signed > 0} class:neg={c.signed < 0} class:lead={i === 0}
      class:plus={c.signed > 0 && c.label !== $t('backtest.stats.profitFactor')}>
      <span class="label">{c.label}</span>
      <span class="value">{c.value}</span>
      {#if c.sub}<span class="sub">{c.sub}</span>{/if}
    </div>
  {/each}
</div>

<style>
  /* Continuous filet grid: cells on --bg separated by 0.5px --border hairlines. */
  .hero {
    display: grid;
  }
  .kpi {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .value {
    font-family: var(--mono);
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
  }
  .sub {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* ── Design V2: dark band, Return large and signed, then the figures split by hairlines. */
  :global(:root) .hero {
    grid-template-columns: minmax(220px, 1.5fr) repeat(5, minmax(0, 1fr));
    gap: 0;
    padding: var(--space-5) var(--space-6);
    border: none;
    border-radius: var(--radius-xl);
    background: var(--bg-band);
    box-shadow: var(--shadow-band);
    color: var(--text-on-band);
  }
  :global(:root) .kpi {
    gap: var(--space-1);
    padding: var(--space-1) var(--space-4);
    background: transparent;
    box-shadow: inset 1px 0 0 var(--border-band);
  }
  :global(:root) .kpi.lead {
    padding-left: 0;
    box-shadow: none;
  }
  :global(:root) .label {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .kpi.lead .label {
    color: var(--text-on-band-accent);
  }
  :global(:root) .value {
    color: var(--text-on-band);
    font-size: 20px;
    letter-spacing: -0.03em;
  }
  :global(:root) .kpi.lead .value {
    font-size: 36px;
    line-height: 1.1;
    letter-spacing: var(--tracking-number);
  }
  :global(:root) .kpi.pos .value {
    color: var(--up);
  }
  :global(:root) .kpi.neg .value {
    color: var(--down);
  }
  :global(:root) .kpi.plus .value::before {
    content: '+';
  }
  :global(:root) .sub {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
  }
  @media (max-width: 1100px) {
    :global(:root) .hero {
      grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
      row-gap: var(--space-3);
    }
    :global(:root) .kpi {
      padding-left: 0;
      box-shadow: none;
    }
  }
</style>
