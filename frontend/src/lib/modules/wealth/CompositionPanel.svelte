<script>
  // What the net worth is made of: one tall segmented bar by category (six named parts,
  // the rest folded into Other) with its legend rows (value, share), and, when more than one
  // household member holds something, the owner split as a thin bar.
  import Segmented from '$lib/ui/charts/Segmented.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import { money } from './view.js';
  import { t } from '$lib/i18n';

  let {
    byCategory = {},
    byOwner = {},
    currency = 'USD',
    /** Category name -> identity colour, stable across filters (the page keeps it). */
    colorFor = () => undefined
  } = $props();

  const label = (c) => c || $t('wealth.page.uncategorized');
  const cats = $derived(
    Object.entries(byCategory ?? {}).map(([k, v]) => ({ key: k || '__none', label: label(k), value: v, color: colorFor(k) }))
  );
  const owners = $derived(
    Object.entries(byOwner ?? {}).map(([k, v]) => ({ key: k || '__none', label: k || $t('wealth.owner.none'), value: v }))
  );
  const anyPositive = $derived(cats.some((c) => c.value > 0));
  const fmt = (v) => money(v, currency);
</script>

<section class="box comp">
  <header class="head">
    <h3>{$t('wealth.composition.title')}</h3>
    <span class="sub">{$t('wealth.composition.byCategory')}</span>
  </header>
  {#if anyPositive}
    <Segmented items={cats} max={6} size="tall" otherLabel={$t('wealth.composition.other')} format={fmt} ariaLabel={$t('wealth.composition.byCategory')} />
  {:else}
    <EmptyState icon="pie-chart" description={$t('wealth.categoryBars.empty')} compact />
  {/if}
  {#if owners.length > 1}
    <div class="owners">
      <span class="eyebrow">{$t('wealth.composition.byOwner')}</span>
      <Segmented items={owners} max={4} size="thin" otherLabel={$t('wealth.composition.other')} format={fmt} ariaLabel={$t('wealth.composition.byOwner')} />
    </div>
  {/if}
</section>

<style>
  .box {
    min-width: 0;
  }
  .comp {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .head {
    display: flex;
    gap: var(--space-2);
  }
  h3 {
    margin: 0;
    font-weight: var(--weight-semibold);
    color: var(--text);
  }
  .sub {
    font-size: var(--text-12);
  }
  .owners {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-top: var(--space-3);
  }

  /* Design V2: a widget card (surface, ring, radius 14), the title row 46px. */
  :global(:root) .box {
    padding: 0 var(--space-4) var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .head {
    align-items: center;
    justify-content: flex-start;
    min-height: 46px;
  }
  :global(:root) h3 {
    font-size: 14px;
    letter-spacing: -0.01em;
  }
  :global(:root) .sub {
    color: var(--text-muted);
  }
  :global(:root) .owners {
    border-top: none;
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  :global(:root) .eyebrow {
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-muted);
  }
</style>
