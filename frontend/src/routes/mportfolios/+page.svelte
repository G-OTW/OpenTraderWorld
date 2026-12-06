<script>
  import Icon from '$lib/ui/Icon.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  // Managers' Portfolios — superinvestor 13F summaries cached on a schedule from Dataroma.
  // Two tabs: "Portfolios" (live cache — name search + ticker filter, click a row for holdings,
  // 📷 to save a snapshot) and "Snapshots" (the user's saved point-in-time copies, grouped by
  // portfolio). Attribution to Dataroma is shown in the footer per the source's request. Distinct
  // from the future user "portfolios" module.
  import { mportfoliosApi, fmtValue } from '$lib/modules/mportfolios/api.js';
  import MportfolioDetail from '$lib/modules/mportfolios/MportfolioDetail.svelte';
  import SnapshotDetail from '$lib/modules/mportfolios/SnapshotDetail.svelte';
  import { t } from '$lib/i18n';
  import { pref } from '$lib/prefs.svelte.js';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { fmtDateTime } from '$lib/format.js';
  import { toast } from '$lib/ui/toast.svelte.js';
  // Design V2 look (MANAGERS.md): module-scoped.
  import '$lib/modules/mportfolios/mportfolios-v2.css';

  // Active tab, a user preference (`$lib/prefs.svelte.js`).
  const TAB_KEY = 'otw.mportfolios.tab.v1';
  const tabPref = pref(TAB_KEY, 'portfolios');
  const tab = $derived(tabPref.value === 'snapshots' ? 'snapshots' : 'portfolios'); // 'portfolios' | 'snapshots'

  // ---- Portfolios tab -----------------------------------------------------
  let portfolios = $state([]);
  let updatedAt = $state(null);
  let error = $state('');
  let loading = $state(false);
  let refreshing = $state(false);

  let q = $state('');
  let ticker = $state('');
  let selected = $state(null); // slug of the open detail modal
  let snappingSlug = $state(null); // slug currently being snapshotted (row spinner)

  // Alphabetical sort by name, per tab: '' (off) | 'asc' (A→Z) | 'desc' (Z→A).
  // On the Snapshots tab, an active alpha sort overrides the manual family order.
  let pAlpha = $state('');
  let snapAlpha = $state('');
  const cycleAlpha = (v) => (v === '' ? 'asc' : v === 'asc' ? 'desc' : '');

  const shownPortfolios = $derived.by(() => {
    if (!pAlpha) return portfolios;
    const dir = pAlpha === 'asc' ? 1 : -1;
    return [...portfolios].sort((a, b) => a.name.localeCompare(b.name) * dir);
  });

  let debounce;
  function load() {
    loading = true;
    error = '';
    return mportfoliosApi
      .list({ q, ticker })
      .then((r) => {
        portfolios = r.portfolios;
        updatedAt = r.updated_at;
      })
      .catch((e) => (error = e.message))
      .finally(() => (loading = false));
  }

  $effect(() => {
    q;
    ticker;
    clearTimeout(debounce);
    debounce = setTimeout(load, 200);
    return () => clearTimeout(debounce);
  });

  async function refresh() {
    refreshing = true;
    error = '';
    try {
      await mportfoliosApi.refresh();
      await load();
    } catch (e) {
      error = e.message;
    } finally {
      refreshing = false;
    }
  }

  /** Save a snapshot of the given live portfolio, then refresh the snapshots list. */
  async function snapshot(slug) {
    snappingSlug = slug;
    error = '';
    try {
      await mportfoliosApi.snapshot(slug);
      loadSnapshots();
      toast.ok($t('mportfolios.snapshotSaved'), 2000);
    } catch (e) {
      error = e.message;
    } finally {
      snappingSlug = null;
    }
  }

  // V2 list: "Manager - Firm" names show the manager over the firm; firm-only names stay whole.
  function splitName(name) {
    const i = (name ?? '').indexOf(' - ');
    return i < 0 ? [name, ''] : [name.slice(0, i), name.slice(i + 3)];
  }

  let updatedLabel = $derived(updatedAt ? fmtDateTime(updatedAt) : null);

  // ---- Snapshots tab ------------------------------------------------------
  let snapshots = $state([]);
  let snapQ = $state('');
  let snapError = $state('');
  let snapLoading = $state(false);
  let openSnapId = $state(null); // snapshot id of the open detail modal
  let expanded = $state(new Set()); // source_slug values whose group is open

  let snapDebounce;
  function loadSnapshots() {
    snapLoading = true;
    snapError = '';
    mportfoliosApi
      .listSnapshots({ q: snapQ })
      .then((r) => (snapshots = r.snapshots))
      .catch((e) => (snapError = e.message))
      .finally(() => (snapLoading = false));
  }

  $effect(() => {
    snapQ;
    clearTimeout(snapDebounce);
    snapDebounce = setTimeout(loadSnapshots, 200);
    return () => clearTimeout(snapDebounce);
  });

  // Group snapshots by source portfolio (newest-first within a group by default).
  let groups = $derived.by(() => {
    const m = new Map();
    for (const s of snapshots) {
      if (!m.has(s.source_slug)) m.set(s.source_slug, { slug: s.source_slug, name: s.name, items: [] });
      m.get(s.source_slug).items.push(s);
    }
    const list = [...m.values()];
    if (snapAlpha) {
      const dir = snapAlpha === 'asc' ? 1 : -1;
      list.sort((a, b) => a.name.localeCompare(b.name) * dir);
    }
    return list;
  });

  function toggle(slug) {
    const next = new Set(expanded);
    next.has(slug) ? next.delete(slug) : next.add(slug);
    expanded = next;
  }

  async function deleteSnapshot(id) {
    snapError = '';
    try {
      await mportfoliosApi.deleteSnapshot(id);
      loadSnapshots();
    } catch (e) {
      snapError = e.message;
    }
  }

  // ConfirmModal rather than the browser's confirm(), which it exists to replace.
  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let onConfirmYes = $state(() => {});

  function askConfirm(message, onyes) {
    confirmMessage = message;
    onConfirmYes = onyes;
    confirmOpen = true;
  }

  function deleteGroup(slug, name) {
    askConfirm($t('mportfolios.snapshots.confirmDeleteGroup', { name }), () =>
      doDeleteGroup(slug)
    );
  }

  async function doDeleteGroup(slug) {
    snapError = '';
    try {
      await mportfoliosApi.deleteSnapshotsBySlug(slug);
      loadSnapshots();
    } catch (e) {
      snapError = e.message;
    }
  }

  const fmtTs = (t) => fmtDateTime(t);
</script>

<!-- Sort toggle: the "Name" button with its state chip. -->
{#snippet alphaContent(v)}
  <Icon name="arrow-up-down" size={14} />{$t('mportfolios.alpha.name')}<span class="mp-chip">{v === 'asc' ? 'A–Z' : v === 'desc' ? 'Z–A' : $t('mportfolios.alpha.offShort')}</span>
{/snippet}

<div class="page mportfolios-module">
  <header>
    <h1>{$t('mportfolios.title')}</h1>
    <!-- Segmented tabs on the title line, snapshot count in mono. -->
    <div class="tabs seg" role="tablist" aria-label={$t('mportfolios.title')}>
      <button role="tab" aria-selected={tab === 'portfolios'} onclick={() => (tabPref.value = 'portfolios')}>{$t('mportfolios.tabs.portfolios')}</button>
      <button role="tab" aria-selected={tab === 'snapshots'} onclick={() => (tabPref.value = 'snapshots')}>
        <Icon name="camera" size={13} />{$t('mportfolios.tabs.snapshots')}<span class="tab-count">{snapshots.length}</span>
      </button>
    </div>
    {#if tab === 'portfolios'}
      <button class="reload" onclick={refresh} disabled={refreshing}>
        <span class="ico" class:spinning={refreshing}><Icon name="refresh-cw" size={13} /></span>
        {refreshing ? $t('mportfolios.refreshing') : $t('common.refresh')}
      </button>
    {/if}
  </header>

  {#if tab === 'portfolios'}
    <div class="filters">
      <label class="fld search-fld solo-field">
        <Icon name="search" size={14} />
        <input class="search" type="search" placeholder={$t('mportfolios.list.searchPlaceholder')} aria-label={$t('mportfolios.list.searchPlaceholder')} bind:value={q} />
      </label>
      <label class="fld ticker-fld solo-field">
        <Icon name="tag" size={13} />
        <input class="ticker" type="search" placeholder={$t('mportfolios.list.tickerPlaceholder')} aria-label={$t('mportfolios.list.tickerPlaceholder')} bind:value={ticker} />
      </label>
      <button class="alpha" class:on={!!pAlpha} aria-pressed={!!pAlpha} onclick={() => (pAlpha = cycleAlpha(pAlpha))} title={$t('mportfolios.list.sortByName')}>
        {@render alphaContent(pAlpha)}
      </button>
    </div>

    <ErrorText error={error} copyable />

    <div class="table-wrap">
      <table class="tbl">
        <thead>
          <tr>
            <th class="l">{$t('mportfolios.list.colManager')}</th>
            <th class="per">{$t('mportfolios.list.colPeriod')}</th>
            <th>{$t('mportfolios.list.colValue')}</th>
            <th>{$t('mportfolios.list.colHoldings')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each shownPortfolios as p (p.slug)}
            {@const [mgr, firm] = splitName(p.name)}
            <tr onclick={() => (selected = p.slug)}>
              <td class="l name">
                <span class="mgr">{mgr}</span>{#if firm}<span class="firm">{firm}</span>{/if}
              </td>
              <td class="num per" data-label={$t('mportfolios.list.colPeriod')}>
                {#if p.period}<span class="mp-chip">{p.period}</span>{:else}{p.period || '—'}{/if}
              </td>
              <td class="num" data-label={$t('mportfolios.list.colValue')}>{fmtValue(p.value_num, p.value_text)}</td>
              <td class="num" data-label={$t('mportfolios.list.colHoldings')}>{p.stock_count}</td>
              <td class="snap-cell">
                <button
                  class="icon"
                  title={$t('mportfolios.list.saveSnapshot')}
                  aria-label="{$t('mportfolios.list.saveSnapshot')}: {p.name}"
                  disabled={snappingSlug === p.slug}
                  onclick={(e) => {
                    e.stopPropagation();
                    snapshot(p.slug);
                  }}
                >
                  {#if snappingSlug === p.slug}…{:else}<Icon name="camera" size={15} />{/if}
                </button>
              </td>
            </tr>
          {/each}
          <!-- States (shared Skeleton / EmptyState): first read, no match on the ticker or the
               name, nothing cached yet; a failed read shows only its error line above. -->
          {#if loading && portfolios.length === 0}
            <tr class="state-row"><td colspan="5" class="loading-cell"><div role="status" aria-label={$t('common.loading')}><Skeleton rows={8} height="34px" gap="16px" /></div></td></tr>
          {:else if !loading && portfolios.length === 0 && !error}
            <tr class="state-row">
              <td colspan="5" class="empty">
                {#if ticker}
                  <EmptyState compact icon="tag" description={$t('mportfolios.list.emptyFiltered', { ticker: ticker.toUpperCase() })} />
                {:else if q.trim()}
                  <EmptyState compact icon="search" description={$t('mportfolios.list.emptySearch', { q: q.trim() })} />
                {:else}
                  <EmptyState compact icon="user-up" description={$t('mportfolios.list.empty')} />
                {/if}
              </td>
            </tr>
          {/if}
        </tbody>
      </table>
    </div>
  {:else}
    <div class="filters">
      <label class="fld search-fld solo-field">
        <Icon name="search" size={14} />
        <input class="search" type="search" placeholder={$t('mportfolios.snapshots.searchPlaceholder')} aria-label={$t('mportfolios.snapshots.searchPlaceholder')} bind:value={snapQ} />
      </label>
      <button class="alpha" class:on={!!snapAlpha} aria-pressed={!!snapAlpha} onclick={() => (snapAlpha = cycleAlpha(snapAlpha))} title={$t('mportfolios.snapshots.sortFamiliesByName')}>
        {@render alphaContent(snapAlpha)}
      </button>
    </div>

    <ErrorText error={snapError} copyable />

    <div class="groups">
      {#each groups as g (g.slug)}
        <div class="group">
          <div class="group-head">
            <button class="group-toggle" onclick={() => toggle(g.slug)}>
              <span class="caret" class:open={expanded.has(g.slug)}><Icon name="chevron-right" size={13} /></span>
              <span class="group-name">{g.name}</span>
              <span class="count">{g.items.length}</span>
            </button>
            <button class="del" title={$t('mportfolios.snapshots.deleteGroupTitle')} aria-label="{$t('mportfolios.snapshots.deleteGroupTitle')}: {g.name}" onclick={() => deleteGroup(g.slug, g.name)}><Icon name="trash" size={14} /></button>
          </div>
          {#if expanded.has(g.slug)}
            <ul class="snap-list">
              {#each g.items as s (s.id)}
                <li>
                  <!-- Camera tile, taken-at over "Snapshot", then period / value / holdings chips. -->
                  <span class="snap-tile" aria-hidden="true"><Icon name="camera" size={15} /></span>
                  <span class="snap-when">
                    <span class="snap-ts">{fmtTs(s.taken_at)}</span>
                    <span class="snap-sub">{$t('mportfolios.detail.snapshotTitle')}</span>
                  </span>
                  <span class="snap-chips">
                    {#if s.period}<span class="mp-chip">{s.period}</span>{/if}
                    <span class="mp-chip">{fmtValue(s.value_num, s.value_text)}</span>
                    <span class="mp-chip">{$t('mportfolios.snapshots.holdingsCount', { count: s.stock_count })}</span>
                  </span>
                  <button class="details" onclick={() => (openSnapId = s.id)}>{$t('mportfolios.snapshots.details')}</button>
                  <button class="del" title={$t('mportfolios.snapshots.deleteTitle')} aria-label={$t('mportfolios.snapshots.deleteTitle')} onclick={() => deleteSnapshot(s.id)}><Icon name="trash" size={14} /></button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/each}
      <!-- States: first read as a skeleton card, no match on the filter, no snapshot yet;
           a failed read shows only its error line above. -->
      {#if snapLoading && snapshots.length === 0}
        <div class="state-card" role="status" aria-label={$t('common.loading')}><Skeleton rows={2} height="30px" gap="18px" /></div>
      {:else if !snapLoading && groups.length === 0 && !snapError}
        <div class="state-card">
          {#if snapQ.trim()}
            <EmptyState compact icon="search" description={$t('mportfolios.snapshots.emptySearch', { q: snapQ.trim() })} />
          {:else}
            <EmptyState compact icon="camera" description={$t('mportfolios.snapshots.empty')} />
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  <footer class="attribution">
    <Icon name="info" size={13} />
    {#if updatedLabel}<span class="muted">{$t('mportfolios.updatedAt', { time: updatedLabel })}</span>{/if}
    <span class="muted">{$t('mportfolios.dataProvidedBy')}</span>
    <a href="https://www.dataroma.com" target="_blank" rel="noopener">Dataroma</a>.
  </footer>
</div>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('mportfolios.snapshots.deleteGroupTitle')}
  message={confirmMessage}
  confirmLabel={$t('common.ok')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={onConfirmYes}
/>

<MportfolioDetail bind:slug={selected} onsnapshot={snapshot} />
<SnapshotDetail bind:id={openSnapId} />

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: var(--space-6);
    gap: var(--space-4);
    overflow-y: auto;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }
  h1 {
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
  }
  .reload {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: var(--space-1) var(--space-3);
    color: var(--text);
    font-size: var(--text-base);
    cursor: pointer;
  }
  .reload:hover:not(:disabled) {
    background: var(--surface-2);
  }
  .reload:disabled {
    opacity: 0.6;
    cursor: default;
  }
  /* The icon keeps turning while the fetch runs, so a slow refresh never reads as stuck. */
  .ico {
    display: inline-flex;
  }
  .ico.spinning {
    animation: spin 900ms linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .ico.spinning {
      animation-duration: 2.4s;
    }
  }
  .tabs {
    display: flex;
    gap: var(--space-1);
    border-bottom: 0.5px solid var(--border);
  }
  /* Continuous filter band under the header. */
  .filters {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
    align-items: center;
    padding: var(--space-3);
    background: var(--bg);
    border: 0.5px solid var(--border);
  }
  /* Field wrappers: the V2 sheet draws the field block. */
  .fld {
    display: contents;
  }
  .search {
    flex: 1 1 320px;
  }
  .ticker {
    flex: 0 1 240px;
  }
  .alpha {
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: var(--space-2) var(--space-3);
    color: var(--muted);
    font-size: var(--text-base);
    cursor: pointer;
    white-space: nowrap;
  }
  .alpha:hover {
    background: var(--surface-2);
  }
  .alpha.on {
    color: var(--text);
    border-left: 1.5px solid var(--accent);
  }
  .table-wrap {
    flex: 1;
    overflow-y: auto;
    border: 0.5px solid var(--border);
    border-radius: 0;
  }
  th,
  td {
    padding: var(--space-2) var(--space-3);
    text-align: right;
    border-bottom: 0.5px solid var(--border);
  }
  th {
    color: var(--dim);
    font-weight: var(--fw-medium);
    position: sticky;
    top: 0;
    background: var(--surface);
  }
  .l {
    text-align: left;
  }
  tbody tr {
    cursor: pointer;
  }
  .name {
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .snap-cell {
    width: 1%;
    white-space: nowrap;
  }
  .empty {
    text-align: center;
    color: var(--faint);
    padding: var(--space-6);
  }
  /* Snapshots tab */
  .groups {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    overflow-y: auto;
  }
  .group {
    border: 0.5px solid var(--border);
    border-radius: 0;
    overflow: hidden;
  }
  .group-head {
    display: flex;
    align-items: center;
    background: var(--surface-2);
  }
  .group-toggle {
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    background: transparent;
    border: none;
    padding: var(--space-2) var(--space-3);
    color: var(--text);
    font-size: var(--text-base);
    cursor: pointer;
    text-align: left;
  }
  .caret {
    display: inline-block;
    transition: transform 0.1s;
    color: var(--muted);
  }
  .caret.open {
    transform: rotate(90deg);
  }
  .group-name {
    font-weight: var(--fw-medium);
  }
  .count {
    color: var(--muted);
    font-size: var(--text-sm);
    font-family: var(--mono);
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: 0;
    padding: 0 var(--space-2);
  }
  .snap-list {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .snap-list li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-top: 0.5px solid var(--border);
    font-size: var(--text-base);
  }
  .details {
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: 2px var(--space-2);
    color: var(--text);
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .details:hover {
    background: var(--surface-2);
  }
  .del {
    background: transparent;
    border: none;
    cursor: pointer;
    font-size: var(--text-base);
    padding: 2px 6px;
    border-radius: 0;
    color: var(--muted);
  }
  .del:hover {
    background: var(--surface-2);
    color: var(--red);
  }
  .attribution {
    font-size: var(--text-sm);
  }
  .attribution a {
    color: var(--muted);
    text-decoration: underline;
  }
  .muted {
    color: var(--muted);
  }

  @media (max-width: 767px) {
    .page {
      padding: var(--space-4) var(--space-4) 80px;
    }
    .page > * {
      flex-shrink: 0;
    }
    .reload,
    .alpha {
      min-height: 44px;
    }
    .search,
    .ticker {
      flex: 1 1 100%;
      min-width: 0;
    }
    /* Each manager is a card: the name opens the holdings, the figures keep their column
       names, and the snapshot button stays on the card. */
    .table-wrap {
      flex: none;
      overflow-y: visible;
    }
    .table-wrap table,
    .table-wrap tbody {
      display: block;
    }
    .table-wrap thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .table-wrap tbody tr {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr)) auto;
      gap: var(--space-2) var(--space-3);
      align-items: end;
      padding: var(--space-3);
      border-bottom: 0.5px solid var(--border);
    }
    .table-wrap tbody tr:last-child {
      border-bottom: none;
    }
    .table-wrap table.tbl td {
      display: block;
      height: auto;
      min-width: 0;
      padding: 0;
      border: none;
      text-align: left;
      overflow-wrap: anywhere;
    }
    .table-wrap table.tbl td.name,
    .table-wrap table.tbl td.empty {
      grid-column: 1 / -1;
    }
    .table-wrap table.tbl td.empty {
      text-align: center;
      padding: var(--space-4);
    }
    .table-wrap table.tbl td[data-label]::before {
      content: attr(data-label);
      display: block;
      font-family: var(--font);
      font-size: 10px;
      text-transform: uppercase;
      letter-spacing: 0.06em;
      color: var(--dim);
    }
    .snap-cell {
      width: auto;
    }
    .snap-cell .icon {
      min-width: 44px;
      min-height: 44px;
    }
    .snap-list li {
      flex-wrap: wrap;
      gap: var(--space-1) var(--space-3);
    }
    .details {
      margin-left: auto;
      min-height: 44px;
    }
    .del,
    .group-toggle {
      min-height: 44px;
    }
    .del {
      min-width: 44px;
    }
  }
</style>
