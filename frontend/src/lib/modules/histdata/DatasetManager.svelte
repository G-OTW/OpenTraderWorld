<script>
  // Management view: datasets grouped asset type → ticker → timeframe, with size/count/range
  // and per-dataset links (chart, backtest, quant); append (gap-fill), scheduled refresh,
  // gap check, export (CSV, Parquet) and delete live in the row's action menu.
  // A filter bar narrows by provider / ticker / timeframe / minimum size before grouping.
  import { histdataApi, fmtBytes, groupDatasets, IMPORT_PROVIDER } from './api.js';
  import { TF_ORDER } from '../histviz/pane.js';
  import Button from '$lib/ui/Button.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import ImportModal from './ImportModal.svelte';
  import GapCheckModal from './GapCheckModal.svelte';
  import RefreshModal from './RefreshModal.svelte';
  import { infiniteScroll } from '$lib/ui/infiniteScroll.js';
  import { tip } from '$lib/ui/tip.svelte.js';
  import { t, locale, LOCALES } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import { fmtNum } from '$lib/format.js';

  let { datasets = [], onchanged } = $props();

  // Dataset pending deletion (drives the confirm modal); null = closed.
  let pendingDelete = $state(null);
  let importOpen = $state(false);
  // Dataset under the gap check; the modal stays mounted so it can close with its animation.
  let checking = $state(null);
  let checkOpen = $state(false);
  // Dataset whose scheduled refresh is being set.
  let refreshing = $state(null);
  let refreshOpen = $state(false);
  const refreshLabel = (d) => {
    const secs = d.refresh_every_secs;
    if (secs == null) return '';
    const key = { 60: 'm1', 300: 'm5', 900: 'm15', 3600: 'h1', 86400: 'd1' }[secs];
    return key ? $t(`histdata.refresh.every.${key}`) : $t('histdata.refresh.everySecs', { secs });
  };

  /** An imported series has no provider behind it: nothing to append, and `source` is
   *  what answers "where did this come from". */
  const isImported = (d) => d.provider === IMPORT_PROVIDER;
  const originOf = (d) => (isImported(d) ? d.source || IMPORT_PROVIDER : d.provider);
  const tagsOf = (d) => (Array.isArray(d.tags) ? d.tags : []);

  // Filters persist across refresh (a user preference).
  const FILTERS_KEY = 'otw.histdata.datasetFilters.v1';

  let fProvider = $state('');
  let fTimeframe = $state('');
  let fTicker = $state('');
  let fMinSize = $state(''); // in MB
  let fTag = $state('');
  // Size sort within each ticker: '' (default) | 'desc' (largest first) | 'asc' (smallest first).
  let fSizeSort = $state('');
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring it is never echoed back as a write.
  let stored = '';
  const filterSnapshot = () => ({
    provider: fProvider,
    timeframe: fTimeframe,
    ticker: fTicker,
    minSize: fMinSize,
    sizeSort: fSizeSort,
    tag: fTag
  });

  function applyFilters(saved) {
    saved = saved && typeof saved === 'object' ? saved : {};
    fProvider = saved.provider ?? '';
    fTimeframe = saved.timeframe ?? '';
    fTicker = saved.ticker ?? '';
    fMinSize = saved.minSize ?? '';
    fTag = saved.tag ?? '';
    fSizeSort = ['', 'desc', 'asc'].includes(saved.sizeSort) ? saved.sizeSort : '';
    stored = JSON.stringify(filterSnapshot());
  }
  applyFilters(getPref(FILTERS_KEY, {}));
  // The stored filters may arrive from the server after the list opened.
  $effect(() => onPref(FILTERS_KEY, applyFilters));
  $effect(() => {
    const snap = filterSnapshot();
    const json = JSON.stringify(snap);
    if (json === stored) return;
    stored = json;
    setPref(FILTERS_KEY, snap);
  });

  const uniq = (key) => [...new Set(datasets.map((d) => d[key]).filter(Boolean))].sort();
  const providers = $derived(uniq('provider'));
  const tfRank = (v) => (TF_ORDER.includes(v) ? TF_ORDER.indexOf(v) : TF_ORDER.length);
  const timeframes = $derived(uniq('timeframe').sort((a, b) => tfRank(a) - tfRank(b) || a.localeCompare(b)));
  const tags = $derived([...new Set(datasets.flatMap(tagsOf))].sort());

  // Filter dropdowns: the "" entry is the no-filter row, so it is an option like any other.
  const opts = (all, values) => [{ value: '', label: all }, ...values.map((v) => ({ value: v, label: v }))];
  const providerOpts = $derived(opts($t('histdata.jobs.allProviders'), providers));
  const timeframeOpts = $derived(opts($t('histdata.jobs.allTimeframes'), timeframes));
  const tagOpts = $derived(opts($t('histdata.datasets.allTags'), tags));

  const filtered = $derived(
    datasets.filter((d) => {
      const minBytes = fMinSize ? Number(fMinSize) * 1024 * 1024 : 0;
      return (
        (!fProvider || d.provider === fProvider) &&
        (!fTimeframe || d.timeframe === fTimeframe) &&
        (!fTicker ||
          d.ticker.toLowerCase().includes(fTicker.toLowerCase()) ||
          (d.label ?? '').toLowerCase().includes(fTicker.toLowerCase())) &&
        (!fTag || tagsOf(d).includes(fTag)) &&
        (!minBytes || d.size_bytes >= minBytes)
      );
    })
  );

  // Default grouping (alphabetical asset type → ticker). When a size sort is active we
  // reorder both the sets within each ticker AND the ticker rows (by their largest set)
  // AND the asset-type sections (by their largest set) — otherwise the size order would
  // be invisible since most tickers hold a single dataset.
  const groups = $derived.by(() => {
    const base = groupDatasets(filtered);
    if (!fSizeSort) return base;
    const dir = fSizeSort === 'asc' ? 1 : -1;
    const maxSize = (sets) => sets.reduce((m, d) => Math.max(m, d.size_bytes ?? 0), 0);
    return base
      .map((sec) => ({
        asset_type: sec.asset_type,
        tickers: sec.tickers
          .map((tk) => ({
            ticker: tk.ticker,
            sets: [...tk.sets].sort((a, b) => (a.size_bytes - b.size_bytes) * dir)
          }))
          .sort((a, b) => (maxSize(a.sets) - maxSize(b.sets)) * dir)
      }))
      .sort(
        (a, b) =>
          (maxSize(a.tickers.flatMap((t) => t.sets)) -
            maxSize(b.tickers.flatMap((t) => t.sets))) *
          dir
      );
  });

  // Infinite scroll over dataset rows. `groups` is a nested asset→ticker→sets structure in
  // display order; we cap the number of rendered *sets* at `visibleCount` and trim the nested
  // groups to match, dropping now-empty tickers/sections. Reset to one page when the filtered
  // set changes so filtering never leaves us scrolled past the end of a shorter list.
  const PAGE = 40;
  let visibleCount = $state(PAGE);
  $effect(() => {
    void (fProvider + fTimeframe + fTicker + fMinSize + fSizeSort + fTag);
    visibleCount = PAGE;
  });
  const totalSets = $derived(filtered.length);
  const hasMore = $derived(visibleCount < totalSets);

  const pagedGroups = $derived.by(() => {
    let budget = visibleCount;
    const out = [];
    for (const sec of groups) {
      if (budget <= 0) break;
      const tickers = [];
      for (const tk of sec.tickers) {
        if (budget <= 0) break;
        const sets = tk.sets.slice(0, budget);
        budget -= sets.length;
        if (sets.length) tickers.push({ ticker: tk.ticker, sets });
      }
      if (tickers.length) out.push({ asset_type: sec.asset_type, tickers });
    }
    return out;
  });

  const anyFilter = $derived(!!(fProvider || fTimeframe || fTicker || fMinSize || fSizeSort || fTag));
  function clearFilters() {
    fProvider = fTimeframe = fTicker = fMinSize = fSizeSort = fTag = '';
  }
  function cycleSizeSort() {
    fSizeSort = fSizeSort === '' ? 'desc' : fSizeSort === 'desc' ? 'asc' : '';
  }
  const sizeSortLabel = $derived(
    fSizeSort === 'desc'
      ? $t('histdata.datasets.sizeDesc')
      : fSizeSort === 'asc'
        ? $t('histdata.datasets.sizeAsc')
        : $t('histdata.datasets.sizeNone')
  );

  function fmtRange(d) {
    if (!d.range_from) return $t('histdata.datasets.noRange');
    // Deliberately UTC, not dateKey(): these are OHLC bar timestamps. A bar's date is the
    // exchange's date, and must not shift with the viewer's timezone.
    const f = (s) => dayV2(s);
    return `${f(d.range_from)} → ${f(d.range_to)}`;
  }

  // Dates (DATA.md §6): the app language's numeric day, still read in UTC.
  const intlLocale = $derived(LOCALES.find((l) => l.code === $locale)?.html ?? $locale);
  const dayV2 = (s) =>
    new Date(s).toLocaleDateString(intlLocale, { day: '2-digit', month: '2-digit', year: 'numeric', timeZone: 'UTC' });
  const stampV2 = (s) =>
    `${dayV2(s)} ${new Date(s).toLocaleTimeString(intlLocale, { hour: '2-digit', minute: '2-digit', hourCycle: 'h23', timeZone: 'UTC' })} UTC`;
  // Group rows: the asset type as a label ("etf" → "ETF", "crypto" → "Crypto") and its
  // dataset count over the whole filtered list, not just the rendered page.
  const assetLabel = (a) => (a.length <= 3 ? a.toUpperCase() : a.charAt(0).toUpperCase() + a.slice(1));
  const groupCount = $derived(
    Object.fromEntries(groups.map((g) => [g.asset_type, g.tickers.reduce((n, tk) => n + tk.sets.length, 0)]))
  );

  // Row readout: the full timestamps and span behind the day-only range, plus the
  // provider the 90px column may truncate. Same UTC rule as fmtRange.
  const fmtStamp = (s) => stampV2(s);
  function tipContent(d) {
    const rows = [{ label: $t('histdata.datasets.filterProvider'), value: originOf(d) }];
    if (d.range_from) {
      const days = Math.max(1, Math.round((new Date(d.range_to) - new Date(d.range_from)) / 86_400_000));
      rows.push(
        { label: $t('histdata.datasets.tipFrom'), value: fmtStamp(d.range_from) },
        { label: $t('histdata.datasets.tipTo'), value: fmtStamp(d.range_to) },
        { label: $t('histdata.datasets.tipSpan'), value: $t('histdata.datasets.tipDays', { count: fmtNum(days, 0) }) }
      );
    }
    rows.push({ label: $t('histdata.datasets.tipUpdated'), value: fmtStamp(d.last_updated) });
    return { title: `${d.ticker} · ${d.timeframe}`, rows };
  }

  // Short delay so sweeping the list doesn't flash a box per row. The action buttons
  // carry their own titles, so the readout steps aside over them.
  const TIP_DELAY = 250;
  let tipTimer;
  let tipPos = { clientX: 0, clientY: 0 };
  function rowMove(e, d) {
    tipPos = { clientX: e.clientX, clientY: e.clientY };
    if (e.target.closest('.acts')) return rowLeave();
    if (tip.open) return tip.move(e);
    if (tipTimer) return;
    tipTimer = setTimeout(() => {
      tipTimer = null;
      tip.show(tipPos, tipContent(d));
    }, TIP_DELAY);
  }
  function rowLeave() {
    clearTimeout(tipTimer);
    tipTimer = null;
    tip.hide();
  }
  $effect(() => rowLeave);

  // Exports run through fetch so the row can say it is working: the file is built
  // server-side in one go, and a link that saves nothing for thirty seconds reads as a
  // dead button. Keyed by dataset+format, so two rows can export at once.
  let exporting = $state([]);
  let exportError = $state('');
  const isExporting = (d, fmt) => exporting.includes(`${d.id}:${fmt}`);

  async function exportSet(d, fmt) {
    const key = `${d.id}:${fmt}`;
    if (exporting.includes(key)) return;
    exporting = [...exporting, key];
    exportError = '';
    try {
      await histdataApi.exportDataset(d.id, fmt);
    } catch (e) {
      exportError = e.message;
    } finally {
      exporting = exporting.filter((k) => k !== key);
    }
  }

  // Row whose action menu is open; one at a time. An item closes it as it acts. The
  // export items keep it open so their spinner stays visible.
  let menuId = $state(null);
  function act(fn) {
    // The dialog an item opens hands focus back to the ⋯ button on close, not to an item
    // the closed menu no longer has.
    document.querySelector('.kebab[aria-expanded="true"]')?.focus();
    menuId = null;
    fn();
  }
  $effect(() => {
    if (menuId == null) return;
    const onKey = (e) => e.key === 'Escape' && (menuId = null);
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  async function append(d) {
    await histdataApi.append(d.id);
    onchanged?.();
  }
  async function confirmDelete() {
    const d = pendingDelete;
    pendingDelete = null;
    if (!d) return;
    await histdataApi.remove(d.id);
    onchanged?.();
  }
</script>

<div class="filters">
  <Dropdown
    bind:value={fProvider}
    options={providerOpts}
    title={$t('histdata.datasets.filterProvider')}
    ariaLabel={$t('histdata.datasets.filterProvider')}
  />
  <Dropdown
    bind:value={fTimeframe}
    options={timeframeOpts}
    title={$t('histdata.datasets.filterTimeframe')}
    ariaLabel={$t('histdata.datasets.filterTimeframe')}
  />
  <!-- The ticker filter as a field with its search glyph (one frame). -->
  <span class="tkf"><Icon name="search" size={13} /><input class="tk" placeholder={$t('histdata.jobs.tickerPlaceholder')} bind:value={fTicker} /></span>
  <input class="sz" type="number" min="0" placeholder={$t('histdata.datasets.minSizePlaceholder')} bind:value={fMinSize} />
  {#if tags.length}
    <Dropdown
      bind:value={fTag}
      options={tagOpts}
      title={$t('histdata.datasets.filterTag')}
      ariaLabel={$t('histdata.datasets.filterTag')}
    />
  {/if}
  <!-- Tri-state ('' → desc → asc). The direction lives in the label glyph, which a
       screen reader does not announce as sort state — aria-pressed carries the on/off. -->
  <button
    class="btn sizesort"
    class:on={!!fSizeSort}
    aria-pressed={!!fSizeSort}
    onclick={cycleSizeSort}
    title={$t('histdata.datasets.sortBySize')}
  >
    <Icon name="arrow-up-down" size={13} />
    {sizeSortLabel}
  </button>
  {#if anyFilter}
    <Button onclick={clearFilters}>{$t('common.clear')}</Button>
    <span class="count">{filtered.length}/{datasets.length}</span>
  {/if}
  <!-- Import sits with the dataset actions, opposite the CSV export it mirrors. -->
  <Button icon="upload" onclick={() => (importOpen = true)}>{$t('histdata.import.open')}</Button>
</div>

<!-- The label stays put while it runs (no width jump); the spinner and the busy title
     carry the state, and aria-busy announces it. -->
{#snippet exportBtn(d, fmt, label, title)}
  {@const busy = isExporting(d, fmt)}
  <button
    role="menuitem"
    class="exp"
    class:busy
    disabled={busy}
    aria-busy={busy}
    title={busy ? $t('histdata.datasets.exporting') : title}
    onclick={() => exportSet(d, fmt)}
  >
    {#if busy}<span class="spin" aria-hidden="true"></span>{:else}<Icon name="file-text" size={14} />{/if}
    {label}
  </button>
{/snippet}

<div class="mgr">
  {#if !datasets.length}
    <p class="empty">{$t('histdata.datasets.emptyNone')}</p>
  {:else if !filtered.length}
    <p class="empty">{$t('histdata.datasets.emptyFiltered')}</p>
  {/if}
  {#if exportError}
    <p class="export-err">{exportError}</p>
  {/if}
  {#if pagedGroups.length}
    <!-- Column header; the rows below keep their own grid on the same columns. -->
    <div class="dshead" aria-hidden="true">
      <span>{$t('histdata.datasets.colSymbol')}</span>
      <span>{$t('histdata.datasets.colTimeframe')}</span>
      <span>{$t('histdata.datasets.filterProvider')}</span>
      <span>{$t('histdata.datasets.colRange')}</span>
      <span class="r">{$t('histdata.datasets.colBars')}</span>
      <span class="r">{$t('histdata.datasets.colSize')}</span>
      <span>{$t('histdata.datasets.colStatus')}</span>
      <span class="r">{$t('histdata.datasets.colUseIn')}</span>
    </div>
  {/if}
  {#each pagedGroups as g (g.asset_type)}
    <section class="type">
      <h3>{assetLabel(g.asset_type)}<span class="gcount">{groupCount[g.asset_type] ?? ''}</span></h3>
      {#each g.tickers as tk (tk.ticker)}
        <div class="ticker">
          <div class="tname">{tk.ticker}</div>
          <div class="sets">
            {#each tk.sets as d (d.id)}
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <div
                class="set"
                class:err={d.status === 'error'}
                onpointermove={(e) => rowMove(e, d)}
                onpointerleave={rowLeave}
              >
                <span class="tf">{d.timeframe}</span>
                <span class="prov" class:imported={isImported(d)}>{originOf(d)}</span>
                <span class="range">{fmtRange(d)}</span>
                <span class="num">{fmtNum(d.bar_count, 0)}</span>
                <span class="num">{fmtBytes(d.size_bytes)}</span>
                <span class="st" data-st={d.status}>{d.status}</span>
                <span class="acts">
                  <!-- Where a stored series goes next: the same deep links the job list and
                       the chart hand off with. -->
                  <a class="go" href="/histviz?dataset={d.id}" title={$t('histdata.datasets.openChartTitle')}><Icon name="candlestick" size={14} />{$t('histdata.datasets.openChart')}</a>
                  <a class="go" href="/backtest?dataset={d.id}" title={$t('histdata.datasets.openBacktestTitle')}><Icon name="flask" size={14} />{$t('histdata.datasets.openBacktest')}</a>
                  <a class="go" href="/quant?dataset={d.id}" title={$t('histdata.datasets.openQuantTitle')}><Icon name="ruler" size={14} />{$t('histdata.datasets.openQuant')}</a>
                  <!-- Everything that maintains the series (fetch, schedule, gaps, export,
                       delete) sits behind one menu so the row keeps its three exits. -->
                  <span class="more" use:clickOutside={() => menuId === d.id && (menuId = null)}>
                    <button
                      class="kebab"
                      class:on={menuId === d.id || exporting.some((k) => k.startsWith(`${d.id}:`))}
                      aria-haspopup="menu"
                      aria-expanded={menuId === d.id}
                      aria-label={$t('histdata.datasets.moreActions')}
                      title={$t('histdata.datasets.moreActions')}
                      onclick={() => (menuId = menuId === d.id ? null : d.id)}
                    >
                      <Icon name="more-horizontal" size={16} />
                    </button>
                    {#if menuId === d.id}
                      <div class="menu" role="menu" tabindex="-1">
                        <!-- Appending asks a provider for newer bars; an imported series has
                             none, and the way to extend it is another file. -->
                        {#if !isImported(d)}
                          <button role="menuitem" onclick={() => act(() => append(d))} title={$t('histdata.datasets.fetchNewerTitle')}><Icon name="download" size={14} />{$t('histdata.datasets.fetchNewer')}</button>
                        {/if}
                        <button role="menuitem" onclick={() => act(() => ((refreshing = d), (refreshOpen = true)))} title={$t('histdata.refresh.openTitle')}><Icon name="refresh-cw" size={14} />{$t('histdata.refresh.open')}</button>
                        <button role="menuitem" onclick={() => act(() => ((checking = d), (checkOpen = true)))} title={$t('histdata.datasets.checkGapsTitle')}><Icon name="search" size={14} />{$t('histdata.datasets.checkGaps')}</button>
                        <hr />
                        {@render exportBtn(d, 'csv', $t('histdata.datasets.exportCsv'), $t('histdata.datasets.exportCsvTitle'))}
                        {@render exportBtn(d, 'parquet', $t('histdata.datasets.exportParquet'), $t('histdata.datasets.exportParquetTitle'))}
                        <hr />
                        <button role="menuitem" class="danger" onclick={() => act(() => (pendingDelete = d))}><Icon name="trash-2" size={14} />{$t('histdata.datasets.delete')}</button>
                      </div>
                    {/if}
                  </span>
                </span>
                {#if d.refresh_every_secs != null || d.last_refresh_error}
                  <span class="meta refresh">
                    {#if d.refresh_every_secs != null}
                      <span>{$t('histdata.refresh.status', { every: refreshLabel(d) })}</span>
                    {/if}
                    {#if d.last_refresh_error}
                      <span class="rerr">{d.last_refresh_error}</span>
                    {:else if d.last_refresh_at}
                      <span>{$t('histdata.refresh.lastAt', { at: new Date(d.last_refresh_at).toLocaleString() })}</span>
                    {/if}
                  </span>
                {/if}
                {#if d.label || tagsOf(d).length}
                  <span class="meta">
                    {#if d.label}<span class="label">{d.label}</span>{/if}
                    {#each tagsOf(d) as tag (tag)}<span class="tag">{tag}</span>{/each}
                  </span>
                {/if}
              </div>
            {/each}
          </div>
        </div>
      {/each}
    </section>
  {/each}
  {#if hasMore}
    <div
      class="sentinel"
      use:infiniteScroll={{ onLoadMore: () => (visibleCount += PAGE), disabled: !hasMore }}
    >
      {$t('common.loadingMore')}
    </div>
  {/if}
</div>

<ImportModal bind:open={importOpen} {datasets} onimported={() => onchanged?.()} />
<GapCheckModal bind:open={checkOpen} dataset={checking} onfilled={() => onchanged?.()} />
<RefreshModal bind:open={refreshOpen} dataset={refreshing} onsaved={() => onchanged?.()} />

<ConfirmModal
  open={!!pendingDelete}
  title={$t('histdata.datasets.deleteTitle')}
  message={pendingDelete
    ? $t('histdata.datasets.deleteConfirmBody', { provider: pendingDelete.provider, ticker: pendingDelete.ticker, timeframe: pendingDelete.timeframe })
    : ''}
  confirmLabel={$t('histdata.datasets.delete')}
  danger
  onconfirm={confirmDelete}
  oncancel={() => (pendingDelete = null)}
/>

<style>
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .filters input.tk {
    text-transform: none;
    width: 120px;
  }
  .filters input.sz {
    text-transform: none;
    width: 80px;
  }
  /* Fixed width so the row doesn't jump between "All providers" and "yahoo". */
  .filters > :global(.dd) {
    width: 150px;
  }
  /* Rides the global .btn layer so it matches Clear and the controls it sits with;
     only the sort-is-on state is local. */
  .sizesort.on {
    color: var(--text);
    border-color: var(--accent);
  }
  .count {
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .mgr {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .empty {
    color: var(--muted);
  }
  .sentinel {
    text-align: center;
    color: var(--muted);
    font-size: var(--text-sm);
    padding: var(--space-2);
  }
  .type h3 {
    text-transform: uppercase;
    font-size: var(--text-xs);
    letter-spacing: 0.05em;
    color: var(--muted);
    margin-bottom: var(--space-2);
  }
  .ticker {
    margin-bottom: var(--space-2);
  }
  .tname {
    font-weight: var(--fw-medium);
    margin-bottom: var(--space-1);
  }
  .sets {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .set {
    display: grid;
    grid-template-columns: 48px 90px 1fr auto auto 70px auto;
    align-items: center;
    gap: var(--space-3);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-base);
  }
  .set {
    transition: border-color 120ms, background-color 120ms;
  }
  .set:hover {
    border-color: var(--accent);
    background: var(--surface);
  }
  .set:hover .prov,
  .set:hover .range {
    color: var(--text);
  }
  .set.err {
    border-color: var(--red);
  }
  .tf {
    font-weight: var(--fw-medium);
  }
  .prov,
  .range,
  .num {
    color: var(--muted);
  }
  .prov {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* A file, not a feed: named after where it came from, marked as not live. */
  .prov.imported {
    font-style: italic;
  }
  .meta {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs);
  }
  .meta .label {
    color: var(--text);
  }
  .meta.refresh {
    color: var(--muted);
  }
  .meta .rerr {
    color: var(--red);
    overflow-wrap: anywhere;
  }
  .meta .tag {
    color: var(--muted);
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    padding: 0 6px;
  }
  .st {
    text-transform: capitalize;
    font-size: var(--text-xs);
  }
  .st[data-st='complete'] {
    color: var(--green);
  }
  .st[data-st='partial'] {
    color: var(--amber-text, var(--amber));
  }
  .st[data-st='error'] {
    color: var(--red);
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  button,
  .btn {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 2px var(--space-2);
    font-size: var(--text-sm);
    color: var(--text);
    cursor: pointer;
    text-decoration: none;
  }
  .danger {
    color: var(--red);
    border-color: var(--red);
  }
  /* Exits to the analysis modules: quiet chips with the module's own icon, lit on hover. */
  .go {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 3px var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    color: var(--text-link);
    font-size: var(--text-sm);
    font-weight: var(--fw-medium);
    text-decoration: none;
    transition: background-color 120ms, border-color 120ms;
  }
  .go:hover {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    border-color: var(--accent);
  }
  .more {
    position: relative;
    display: inline-flex;
  }
  .kebab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 26px;
    padding: 0;
    background: transparent;
    border-color: transparent;
    color: var(--muted);
  }
  .kebab:hover,
  .kebab.on {
    color: var(--text);
    border-color: var(--border);
    background: var(--surface);
  }
  .menu {
    position: absolute;
    z-index: 20;
    top: calc(100% + 4px);
    right: 0;
    min-width: 180px;
    display: flex;
    flex-direction: column;
    padding: var(--space-1);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.18);
  }
  .menu button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    padding: var(--space-2);
    background: none;
    border: 0;
    text-align: left;
    white-space: nowrap;
  }
  .menu button:hover {
    background: var(--surface-2);
  }
  .menu button.danger {
    color: var(--red);
  }
  .menu hr {
    margin: var(--space-1) 0;
    border: 0;
    border-top: 1px solid var(--border);
  }
  .exp {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  /* Busy, not unavailable: keep it lit and swap the cursor. */
  .exp.busy {
    opacity: 1;
    cursor: progress;
  }
  .spin {
    width: 11px;
    height: 11px;
    flex: none;
    border: 2px solid currentColor;
    border-top-color: transparent;
    border-radius: 50%;
    opacity: 0.7;
    animation: spin 600ms linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .export-err {
    color: var(--red);
    font-size: var(--text-sm);
  }
  @media (max-width: 767px) {
    .filters > :global(.dd),
    .filters input.tk,
    .filters input.sz {
      width: calc(50% - var(--space-2) / 2);
      min-width: 0;
    }
    /* One card per dataset: timeframe and origin, then the range, then the figures and
       status, then the actions on their own wrapping row. */
    .set { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-1) var(--space-3); }
    .set > * { min-width: 0; }
    .set .prov { flex: 1 1 0; }
    .set .range, .set .meta, .set .acts { flex: 1 1 100%; }
    .set .num, .set .st { white-space: nowrap; }
    .set .meta { overflow-wrap: anywhere; }
    .set .acts { display: flex; flex-wrap: wrap; gap: var(--space-2); margin-top: var(--space-1); }
    .set .acts button, .set .acts .go { min-height: 44px; display: inline-flex; align-items: center; }
    .set .acts .kebab { width: 44px; }
  }
</style>
