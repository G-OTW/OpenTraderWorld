<script>
  // The instruments of one universe, in order: symbol, timeframe, provider, and what Hist
  // Data holds for each (stored range, to download, downloading, the download's error).
  // `onreorder` / `onremove` / `ontimeframe` given = editable rows.
  import Icon from '$lib/ui/Icon.svelte';
  import Select from '$lib/ui/Select.svelte';
  import { fmtDate, fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: items, onreorder(fromIndex, toIndex), onremove(index), ontimeframe(index, tf),
  //        timeframesOf(item) (the timeframes its provider serves), busy
  let { items = [], onreorder = null, onremove = null, ontimeframe = null, timeframesOf = () => [], busy = false } = $props();

  const editable = $derived(!!(onreorder || onremove));

  /** The timeframes a row can move to: its provider's, less those another row of the same
      instrument already has. */
  function options(it) {
    const taken = new Set(items.filter((x) => x !== it && x.provider === it.provider && x.asset_type === it.asset_type && x.ticker === it.ticker).map((x) => x.timeframe));
    return [...new Set([it.timeframe, ...timeframesOf(it)])].filter((tf) => tf === it.timeframe || !taken.has(tf));
  }
</script>

{#if !items.length}
  <p class="lab-muted">{$t('lab.universe.noItems')}</p>
{:else}
  <div class="tbl">
    <ul class="items" class:editable>
      <li class="head" aria-hidden="true">
        <span class="idx">#</span>
        <span>{$t('lab.universe.col.symbol')}</span>
        <span>{$t('lab.universe.col.timeframe')}</span>
        <span>{$t('lab.universe.col.source')}</span>
        <span>{$t('lab.universe.col.range')}</span>
        <span class="r">{$t('lab.universe.col.bars')}</span>
        <span>{$t('lab.universe.col.status')}</span>
        {#if editable}<span></span>{/if}
      </li>
      {#each items as it, i (it.id)}
        {@const opts = ontimeframe ? options(it) : []}
        <li class="row">
          <span class="idx lab-num">{i + 1}</span>
          <span class="sym">
            <span class="tk lab-num">{it.ticker}</span>
            {#if it.label && it.label !== it.ticker}<span class="label" title={it.label}>{it.label}</span>{/if}
          </span>
          <span class="tf">
            {#if opts.length > 1}
              <Select options={opts} value={it.timeframe} disabled={busy} onpick={(v) => v !== it.timeframe && ontimeframe(i, v)} />
            {:else}
              <span class="lab-chip">{it.timeframe}</span>
            {/if}
          </span>
          <span class="src">
            <span class="prov">{it.provider}</span>
            <span class="type">{it.asset_type}</span>
          </span>
          <span class="range lab-num">
            {#if it.bar_count > 0}
              {fmtDate(it.range_from)}<Icon name="arrow-right" size={11} />{fmtDate(it.range_to)}
            {:else}
              <span class="none">-</span>
            {/if}
          </span>
          <span class="bars r lab-num">{it.bar_count > 0 ? fmtNum(it.bar_count, 0) : ''}</span>
          <span class="st">
            {#if it.state === 'downloading'}
              <span class="state run"><Icon name="download" size={12} />{$t('lab.universe.state.downloading')}{#if it.progress?.total}<span class="lab-num">{it.progress.done}/{it.progress.total}</span>{/if}</span>
            {:else if it.state === 'error'}
              <span class="state bad" title={it.error ?? ''}><Icon name="alert-triangle" size={12} />{$t('lab.universe.state.error')}</span>
            {:else if it.state === 'to_download'}
              <span class="state warn"><Icon name="download" size={12} />{$t('lab.universe.state.toDownload')}</span>
            {:else}
              <span class="state ok"><Icon name="check" size={12} />{$t('lab.universe.state.ready')}</span>
            {/if}
          </span>
          {#if editable}
            <span class="tools">
              {#if onreorder}
                <button class="lab-ico" disabled={busy || i === 0} title={$t('lab.universe.up')} aria-label={$t('lab.universe.up')} onclick={() => onreorder(i, i - 1)}><Icon name="arrow-up" size={13} /></button>
                <button class="lab-ico" disabled={busy || i === items.length - 1} title={$t('lab.universe.down')} aria-label={$t('lab.universe.down')} onclick={() => onreorder(i, i + 1)}><Icon name="arrow-down" size={13} /></button>
              {/if}
              {#if onremove}
                <button class="lab-ico del" disabled={busy} title={$t('common.remove')} aria-label={$t('common.remove')} onclick={() => onremove(i)}><Icon name="x" size={13} /></button>
              {/if}
            </span>
          {/if}
          {#if it.state !== 'ready' && it.error}<p class="why">{it.error}</p>{/if}
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  /* One grid for the whole list: every row is a subgrid, so the columns line up whatever the
     ticker or provider length. */
  .tbl {
    container-type: inline-size;
    min-width: 0;
  }
  .items {
    display: grid;
    grid-template-columns:
      2rem minmax(7rem, 1.1fr) 5.5rem minmax(8rem, 1fr) minmax(13rem, 1.4fr)
      4.5rem minmax(7.5rem, auto);
    column-gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .items.editable {
    grid-template-columns:
      2rem minmax(7rem, 1.1fr) 5.5rem minmax(8rem, 1fr) minmax(13rem, 1.4fr)
      4.5rem minmax(7.5rem, auto) auto;
  }
  li {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 0 var(--space-2);
  }
  .head {
    min-height: 30px;
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  .row {
    min-height: 44px;
    border-radius: var(--radius-sm);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    transition: background-color var(--dur-fast) ease;
  }
  .row:last-child {
    box-shadow: none;
  }
  .row:hover,
  .row:focus-within {
    background: var(--bg-subtle);
  }
  .r {
    text-align: right;
  }
  .idx {
    color: var(--text-muted);
    font-size: var(--text-11);
  }
  .sym {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .tk {
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    overflow-wrap: anywhere;
  }
  .label {
    overflow: hidden;
    color: var(--text-muted);
    font-size: var(--text-11);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The timeframe picker sits in the row: a compact filled control, no frame. */
  .tf :global(.dd .trigger) {
    height: 28px;
    padding: 0 var(--space-2);
    font-family: var(--font-mono);
    font-size: var(--text-12);
  }
  .tf :global(.field) {
    gap: 0;
  }
  .src {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
    font-size: var(--text-12);
    white-space: nowrap;
  }
  .prov {
    overflow: hidden;
    color: var(--text-secondary);
    text-overflow: ellipsis;
  }
  .type {
    color: var(--text-muted);
    font-size: var(--text-11);
  }
  .range {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-12);
    white-space: nowrap;
  }
  .range :global(svg) {
    color: var(--text-muted);
  }
  .none {
    color: var(--text-muted);
  }
  .bars {
    color: var(--text-primary);
    font-size: var(--text-12);
  }
  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-12);
    white-space: nowrap;
  }
  .state.ok {
    color: var(--text-muted);
  }
  .state.ok :global(svg) {
    color: var(--up);
  }
  .state.warn {
    color: var(--warn);
  }
  .state.bad {
    color: var(--down);
  }
  .state.run {
    color: var(--text-link);
  }
  .tools {
    display: inline-flex;
    justify-content: flex-end;
    gap: 2px;
    opacity: 0.35;
    transition: opacity var(--dur-fast) ease;
  }
  .row:hover .tools,
  .row:focus-within .tools {
    opacity: 1;
  }
  .why {
    grid-column: 2 / -1;
    margin: 0 0 var(--space-2);
    color: var(--down);
    font-size: var(--text-12);
    overflow-wrap: anywhere;
  }

  /* Narrow: each row folds into two lines, the instrument above, its data below. */
  @container (max-width: 760px) {
    .items,
    .items.editable {
      display: block;
    }
    .head,
    .idx {
      display: none;
    }
    .row {
      grid-template-columns: auto minmax(0, 1fr) auto auto;
      grid-template-areas:
        'sym sym tf tools'
        'src range bars st';
      gap: var(--space-1) var(--space-3);
      padding: var(--space-2);
    }
    .sym {
      grid-area: sym;
    }
    .tf {
      grid-area: tf;
      width: 5.5rem;
    }
    .src {
      grid-area: src;
    }
    .range {
      grid-area: range;
    }
    .bars {
      grid-area: bars;
    }
    .st {
      grid-area: st;
    }
    .tools {
      grid-area: tools;
      opacity: 1;
    }
    .why {
      grid-column: 1 / -1;
      margin: 0;
    }
  }
  @container (max-width: 520px) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto auto;
      grid-template-areas:
        'sym tf tools'
        'src src st'
        'range range bars';
    }
  }
  @media (hover: none) {
    .tools {
      opacity: 1;
    }
  }
</style>
