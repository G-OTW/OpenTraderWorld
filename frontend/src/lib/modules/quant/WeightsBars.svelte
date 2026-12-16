<script>
  // Horizontal bars for a weight vector (e.g. risk-parity weights, or a frontier portfolio's
  // weights). Optionally overlays each asset's risk contribution so equal-risk is visible.
  import { fmtRatioPct } from '$lib/modules/quant/api.js';
  import { t } from '$lib/i18n';

  let { labels = [], weights = [], risk = null, title = undefined } = $props();
  const resolvedTitle = $derived(title ?? $t('quant.weights.defaultTitle'));

  let rows = $derived(
    labels.map((l, i) => ({ label: l, w: weights[i] ?? 0, rc: risk ? (risk[i] ?? 0) : null }))
  );
  let maxW = $derived(Math.max(0.0001, ...rows.map((r) => r.w)));
</script>

<div class="wrap">
  <h4>{resolvedTitle}</h4>
  {#each rows as r (r.label)}
    <div class="row">
      <span class="lbl">{r.label}</span>
      <div class="track">
        <div class="fill" style="width:{(r.w / maxW) * 100}%"></div>
        {#if r.rc != null}
          <div class="risk" style="width:{(r.rc / maxW) * 100}%" title={$t('quant.weights.riskContribution')}></div>
        {/if}
      </div>
      <span class="val">{fmtRatioPct(r.w, 1)}{#if r.rc != null}<span class="rc"> · {$t('quant.weights.riskInline', { pct: fmtRatioPct(r.rc, 0) })}</span>{/if}</span>
    </div>
  {/each}
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .row {
    display: grid;
    grid-template-columns: minmax(60px, 90px) minmax(40px, 1fr) minmax(90px, 140px);
    align-items: center;
    gap: var(--space-2);
  }
  .track {
    position: relative;
    overflow: hidden;
  }
  .fill {
    position: absolute;
    inset: 0 auto 0 0;
  }
  .risk {
    position: absolute;
    inset: 0 auto 0 0;
    border-right: 2px solid var(--amber);
  }
  .val {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .rc {
    color: var(--amber-text, var(--amber));
  }

  /* Design V2: title in sentence case 12/600, label in mono, a 10px teal bar on the sunken
     track (radius 4), values mono 12.5 in ink; the risk-share marker keeps its amber (the
     title names it "amber"). */
  :global(:root) h4 {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .lbl {
    font-family: var(--font-mono);
    font-size: 12.5px;
    font-weight: var(--weight-semibold);
  }
  :global(:root) .track {
    height: 10px;
    border-radius: 4px;
    background: var(--bg-sunken);
  }
  :global(:root) .fill {
    border-radius: 4px;
    background: var(--otw-teal-mid);
    opacity: 1;
  }
  :global(:root) .val {
    color: var(--text-primary);
    font-size: 12.5px;
  }

  .lbl {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  @container quant-page (max-width: 440px) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .track {
      grid-column: 1 / -1;
      grid-row: 2;
    }
  }

</style>
