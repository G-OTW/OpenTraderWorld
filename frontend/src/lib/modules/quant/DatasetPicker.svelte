<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Searchable single-select for a Historical Data dataset. Type to filter by ticker /
  // timeframe / provider, pick with click or Enter. Binds `value` to the dataset id.
  import { dsLabel } from './api.js';
  import { t } from '$lib/i18n';

  let {
    value = $bindable(null),
    datasets = [],
    placeholder = undefined,
    onchange = () => {},
    /** `onlive()`, when given, adds a way out of an empty list: search a live symbol
     *  and store it (the page owns that dialog). */
    onlive = null
  } = $props();

  let open = $state(false);
  let query = $state('');
  let active = $state(0);
  let root = $state(null);
  let input = $state(null);

  const selected = $derived(datasets.find((d) => d.id === value) ?? null);

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return datasets;
    return datasets.filter((d) =>
      `${d.ticker} ${d.timeframe} ${d.provider ?? ''}`.toLowerCase().includes(q)
    );
  });

  function openMenu() {
    open = true;
    query = '';
    active = 0;
    queueMicrotask(() => input?.focus());
  }
  function pick(d) {
    value = d.id;
    onchange(d.id);
    open = false;
  }
  function onKey(e) {
    if (!open) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      active = Math.min(active + 1, filtered.length - 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      active = Math.max(active - 1, 0);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (filtered[active]) pick(filtered[active]);
    } else if (e.key === 'Escape') {
      open = false;
    }
  }
  $effect(() => {
    query;
    active = 0;
  });

  function onDocClick(e) {
    if (root && !root.contains(e.target)) open = false;
  }
</script>

<svelte:document onclick={onDocClick} />

<div class="combo" class:set={value} bind:this={root} onkeydown={onKey} role="presentation">
  <button type="button" class="trigger" class:placeholder={!selected} onclick={() => (open ? (open = false) : openMenu())}>
    <span class="lead"><Icon name="database" size={15} strokeWidth={1.8} /></span>
    <span class="trig-body">
      {#if selected}
        <span class="trig-label">{selected.ticker} · {selected.timeframe}</span>
        {#if selected.provider}<span class="trig-sub">{selected.provider}</span>{/if}
      {:else}
        <span class="trig-label">{$t('quant.datasetPicker.choose')}</span>
      {/if}
    </span>
    <span class="caret" class:up={open}><Icon name="chevron-down" size={14} /></span>
  </button>
  {#if open}
    <div class="menu">
      <input
        class="combo-search"
        bind:this={input}
        bind:value={query}
        placeholder={placeholder ?? $t('quant.datasetPicker.searchPlaceholder')}
        aria-label={$t('quant.datasetPicker.searchAriaLabel')}
      />
      <ul class="opts">
        {#each filtered as d, i (d.id)}
          <li>
            <button
              type="button"
              class="opt"
              class:active={i === active}
              class:sel={d.id === value}
              onmouseenter={() => (active = i)}
              onclick={() => pick(d)}
            >
              {dsLabel(d)}{#if d.provider}<span class="prov"> · {d.provider}</span>{/if}
            </button>
          </li>
        {/each}
        {#if filtered.length === 0}
          <li class="none">{$t('quant.datasetPicker.noMatches')}</li>
        {/if}
      </ul>
      {#if onlive}
        <!-- Not in the catalog yet: the chart's symbol search, stored on the way in. -->
        <div class="live">
          <span class="live-hint">{$t('histdata.live.pickerHint')}</span>
          <button
            type="button"
            class="live-btn"
            onclick={() => {
              open = false;
              onlive();
            }}
          >
            <Icon name="search" size={12} />
            {$t('histdata.live.open')}
          </button>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .combo {
    position: relative;
    display: block;
    width: 100%;
    min-width: 0;
  }
  .trigger {
    display: inline-flex;
    align-items: center;
    color: var(--text);
    font: inherit;
    font-size: var(--fs-body);
    cursor: pointer;
    width: 100%;
    min-width: 0;
  }
  .combo.set .trigger {
    border-color: var(--border-control);
  }
  .trigger:focus-visible {
    outline-offset: 0;
  }
  /* Leading icon chip. */
  .lead {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-link);
  }
  .trig-body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: row;
    gap: var(--space-2);
    text-align: left;
    line-height: 1.2;
  }
  .trig-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .trig-sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .caret {
    flex: none;
    display: inline-flex;
    transition: transform 0.18s ease;
  }
  .caret.up {
    transform: rotate(180deg);
  }
  .menu {
    position: absolute;
    z-index: var(--z-dropdown);
    top: calc(100% + 6px);
    left: 0;
    width: 100%;
    min-width: 0;
    padding: var(--space-2);
  }
  .combo-search {
    width: 100%;
    color: var(--text);
    padding: var(--space-2) var(--space-3);
    font: inherit;
    font-size: var(--fs-body);
    margin-bottom: var(--space-2);
  }
  .opts {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 260px;
    overflow-y: auto;
  }
  .opt {
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    color: var(--text);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    cursor: pointer;
    font: inherit;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .opt.sel {
    color: var(--text);
  }
  .none {
    color: var(--muted);
    font-size: var(--fs-body);
    padding: var(--space-2) var(--space-3);
  }

  .live {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    border-top: var(--hairline) solid var(--border);
    margin-top: var(--space-2);
    padding-top: var(--space-2);
  }
  .live-hint {
    color: var(--muted);
    font-size: var(--text-xs);
    line-height: 1.4;
  }
  .live-btn {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    align-self: flex-start;
    background: none;
    border: none;
    padding: var(--space-1) 0;
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .live-btn:hover {
    color: var(--text-link);
  }
  .trig-label {
    flex: 1;
    min-width: 0;
  }
  .trig-sub {
    max-width: 40%;
  }

  /* Design V2 (QUANT.md §2 A.1): one filled field (focus C, no frame), the database icon in
     the link colour, `SYMBOL · TF` in mono, the provider as a neutral mono chip, the chevron. */
  :global(:root) .trigger,
  :global(:root) .combo.set .trigger {
    height: 36px;
    gap: var(--space-2);
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .trigger:hover {
    background: var(--field-bg);
  }
  :global(:root) .trigger:focus-visible,
  :global(:root) .combo:has(.menu) .trigger {
    outline: none;
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) .lead,
  :global(:root) .trigger.placeholder .lead {
    width: auto;
    height: auto;
    background: none;
  }
  :global(:root) .trigger.placeholder .lead {
    color: var(--text-muted);
  }
  :global(:root) .trig-body {
    align-items: center;
  }
  :global(:root) .trig-label {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12.5px;
    font-weight: var(--weight-semibold);
  }
  :global(:root) .trigger.placeholder .trig-label {
    color: var(--text-muted);
    font-family: var(--font-sans);
    font-size: var(--text-13);
    font-weight: var(--weight-regular);
  }
  :global(:root) .trig-sub {
    flex: none;
    padding: 1px 6px;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
  }
  :global(:root) .caret {
    color: var(--text-muted);
  }
  :global(:root) .menu {
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface), var(--shadow-pop);
  }
  :global(:root) .combo-search {
    height: 34px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    transition: background-color var(--dur-fast) ease;
  }
  :global(:root) .combo-search:focus {
    outline: none;
    box-shadow: none;
    background: var(--field-bg-focus);
  }
  :global(:root) .opt {
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  :global(:root) .opt.active {
    background: var(--bg-subtle);
  }
  :global(:root) .opt.sel {
    background: var(--bg-selected);
    box-shadow: inset 3px 0 0 var(--otw-teal);
  }
  :global(:root) .prov {
    color: var(--text-muted);
  }
  /* Phone and touch: a dataset name wraps instead of being cut, and each option is a 44px
     target. */
  @media (max-width: 767px), (hover: none) {
    .trigger {
      height: auto;
      min-height: var(--control-h);
      padding-block: var(--space-2);
    }
    .trig-body {
      flex-wrap: wrap;
    }
    .trig-label,
    .trig-sub,
    .opt {
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .trig-sub {
      max-width: none;
    }
    .opt {
      min-height: 44px;
    }
  }
</style>
