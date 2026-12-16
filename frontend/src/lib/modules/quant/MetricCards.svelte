<script>
  // Single-asset metric cards: HV, Max DD, VaR (hist + parametric), CVaR. Each card states
  // the metric and the plain-language question it answers, to stay friendly for non-quants.
  import { fmtRatioPct } from '$lib/modules/quant/api.js';
  import { t } from '$lib/i18n';

  let { result } = $props();

  let cards = $derived([
    {
      label: $t('quant.metrics.historicalVolatility'),
      value: fmtRatioPct(result.hv_annual, 1),
      tone: 'amber',
      hint: $t('quant.metrics.historicalVolatilityHint')
    },
    {
      label: $t('quant.metrics.maxDrawdown'),
      value: `−${fmtRatioPct(result.max_drawdown, 1)}`,
      tone: 'red',
      hint: $t('quant.metrics.maxDrawdownHint')
    },
    {
      label: $t('quant.metrics.valueAtRisk', { confidence: fmtRatioPct(result.confidence, 0) }),
      value: `−${fmtRatioPct(result.var_hist, 2)}`,
      tone: 'red',
      hint: $t('quant.metrics.valueAtRiskHint', { param: fmtRatioPct(result.var_param, 2) })
    },
    {
      label: $t('quant.metrics.conditionalVar', { confidence: fmtRatioPct(result.confidence, 0) }),
      value: `−${fmtRatioPct(result.cvar, 2)}`,
      tone: 'red',
      hint: $t('quant.metrics.conditionalVarHint')
    }
  ]);
</script>

<div class="grid">
  {#each cards as c (c.label)}
    <div class="card">
      <span class="lbl">{c.label}</span>
      <span class="val" class:red={c.tone === 'red'} class:amber={c.tone === 'amber'}>{c.value}</span>
      <span class="hint">{c.hint}</span>
    </div>
  {/each}
</div>

<style>
  /* Continuous filet grid: cells on --bg separated by 0.5px --border hairlines. */
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 180px), 1fr));
  }
  .card {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .val {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }

  /* Design V2 (QUANT.md §2 A.3 without the dark band, not approved): one surface split by
     hairlines, label 12 sentence case muted, value mono 22, explanation muted. Losses keep the
     down colour and their minus sign; the volatility is a neutral statistic, in ink. */
  :global(:root) .grid {
    gap: 0;
    overflow: hidden;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .card {
    gap: var(--space-1);
    border: none;
    border-radius: 0;
    padding: 14px var(--space-4);
    background: transparent;
    box-shadow: inset -1px 0 0 var(--border-subtle), inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .val {
    color: var(--text-primary);
    font-size: 22px;
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
    line-height: 1.3;
  }
  :global(:root) .val.red {
    color: var(--down);
  }
  :global(:root) .val.amber {
    color: var(--text-primary);
  }
  :global(:root) .hint {
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.45;
  }
</style>
