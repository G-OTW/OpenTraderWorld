<script>
  // Searchable multi-select of datasets (checkbox list), for the multi-asset panels.
  import { dsLabel } from './api.js';
  import { t } from '$lib/i18n';
  import Icon from '$lib/ui/Icon.svelte';

  // `labelOf` / `subOf` let the same list pick other rows (saved backtest runs).
  let {
    datasets = [],
    value = $bindable([]),
    exclude = null,
    max = 30,
    labelOf = dsLabel,
    subOf = (d) => d.provider
  } = $props();

  let q = $state('');
  const list = $derived.by(() => {
    const s = q.trim().toLowerCase();
    return datasets.filter(
      (d) => d.id !== exclude && (!s || `${labelOf(d)} ${subOf(d) ?? ''}`.toLowerCase().includes(s))
    );
  });

  // The picked rows as removable chips over the list (QUANT.md §2 A.1, multi-select).
  const picked = $derived(value.map((id) => datasets.find((d) => d.id === id)).filter(Boolean));

  function toggle(id) {
    if (value.includes(id)) value = value.filter((x) => x !== id);
    else if (value.length < max) value = [...value, id];
  }
</script>

<div class="dl">
  {#if picked.length}
    <div class="qt-chips">
      {#each picked as d (d.id)}
        <span class="qt-pick">{labelOf(d)}<button type="button" aria-label="{$t('common.remove')} {labelOf(d)}" onclick={() => toggle(d.id)}><Icon name="x" size={11} /></button></span>
      {/each}
    </div>
  {/if}
  <input class="search" placeholder={$t('quant.page.searchDatasetsPlaceholder')} bind:value={q} />
  <div class="list">
    {#each list as d (d.id)}
      <label class="chk">
        <input type="checkbox" checked={value.includes(d.id)} onchange={() => toggle(d.id)} />
        <span>{labelOf(d)}</span>
        {#if subOf(d)}<span class="prov">{subOf(d)}</span>{/if}
      </label>
    {/each}
    {#if list.length === 0}
      <p class="none">{$t('quant.page.noMatches')}</p>
    {/if}
  </div>
</div>

<style>
  .dl {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
    width: 100%;
  }
  .search {
    width: 100%;
  }
  .list {
    display: flex;
    flex-direction: column;
    max-height: 220px;
    overflow-y: auto;
    padding: var(--space-1);
  }
  .chk {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .prov {
    margin-left: auto;
  }
  .none {
    color: var(--muted);
    font-size: var(--fs-body);
    padding: var(--space-1);
  }

  .chk input {
    flex-shrink: 0;
  }
  .chk span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .prov {
    text-align: right;
  }
  @media (max-width: 767px), (hover: none) {
    .chk {
      min-height: 44px;
    }
  }

  /* Design V2: the list on the sunken ground (no frame inside the run bar), the search a filled
     field, labels mono, the provider muted mono. */
  :global(:root) .list {
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  :global(:root) .search {
    height: 36px;
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    box-shadow: none;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .search:focus {
    outline: none;
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) .chk {
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  :global(:root) .chk:hover {
    background: var(--bg-subtle);
  }
  :global(:root) .chk:has(input:checked) {
    background: var(--bg-surface);
  }
  :global(:root) .prov {
    flex: none;
    max-width: none;
    color: var(--text-muted);
    font-size: var(--text-11);
    white-space: nowrap;
  }

</style>
