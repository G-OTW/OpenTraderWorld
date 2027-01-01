<script>
  // One figure of a report: a chart the server drew from what the study stores, or an image
  // piece. The title and its source read above it; a chart that cannot be drawn says why.
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import LabChart from './LabChart.svelte';
  import { pieceRawUrl } from './api.js';
  import { fillPeriods } from './logic.js';
  import { labelOf } from './format.js';
  import { t } from '$lib/i18n';

  // props: figure (an entry of `GET .../report/figures`, null while it loads), cite (the
  //        escaped HTML of its citation button)
  let { figure = null, cite = '' } = $props();

  const names = $derived(
    Object.fromEntries(Object.entries(figure?.names ?? {}).map(([k, en]) => [k, figure.name_keys?.[k] ? labelOf($t, figure.name_keys[k], en) : en]))
  );
  const data = $derived(figure?.data ? fillPeriods(figure.data, { y_format: figure.format }) : null);
</script>

<figure>
  {#if !figure}
    <Skeleton height="15rem" />
  {:else if figure.error}
    <p class="failed">{$t('lab.report.figureFailed', { reason: figure.error })}{@html cite}</p>
  {:else}
    <figcaption>{figure.title}{@html cite}</figcaption>
    {#if figure.image}
      <img src={pieceRawUrl(figure.image)} alt={figure.title} loading="lazy" />
    {:else}
      <LabChart {data} {names} format={figure.format} height={280} xTitle={figure.x_title ?? ''} yTitle={figure.y_title ?? ''} intraday={figure.intraday} />
    {/if}
  {/if}
</figure>

<style>
  figure {
    min-width: 0;
    margin: 0 0 var(--space-4);
  }
  figcaption {
    margin-bottom: var(--space-2);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  img {
    display: block;
    max-width: 100%;
    height: auto;
    border-radius: var(--radius-md);
  }
  .failed {
    margin: 0;
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    font-size: var(--text-13);
  }
</style>
