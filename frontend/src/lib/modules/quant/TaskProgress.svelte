<script>
  // Progress of a provider task: requests done out of planned, and what is being fetched.
  import { t } from '$lib/i18n';
  let { progress = null } = $props();
  const pct = $derived(progress?.total ? Math.min(100, (100 * progress.done) / progress.total) : 0);
</script>

<div class="tp">
  <div class="bar"><div class="fill" style="width: {pct}%"></div></div>
  <span class="qp-hint">
    {#if progress?.total}
      {$t('quant.market.progress', { done: progress.done, total: progress.total, step: progress.step })}
    {:else}
      {$t('quant.market.starting')}
    {/if}
  </span>
</div>

<style>
  .tp {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-width: 520px;
  }
  .bar {
    height: 4px;
    border-radius: var(--radius);
    background: var(--surface-2);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--accent);
    transition: width 0.3s ease;
  }

  /* Design V2 on the Quant page only (Options keeps its own): a 6px sunken track, a teal fill,
     the progress text in mono. */
  :global(:root .quant-page) .tp {
    gap: 6px;
    padding: 12px 14px;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    max-width: none;
  }
  :global(:root .quant-page) .bar {
    height: 6px;
    border-radius: var(--radius-pill);
    background: var(--bg-sunken);
  }
  :global(:root .quant-page) .fill {
    border-radius: var(--radius-pill);
    background: var(--otw-teal-mid);
  }
  :global(:root .quant-page) .tp :global(.qp-hint) {
    font-family: var(--font-mono);
    font-size: var(--text-12);
  }
</style>
