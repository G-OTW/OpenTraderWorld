<script>
  import Icon from '$lib/ui/Icon.svelte';
  import DatePicker from '$lib/ui/DatePicker.svelte';
  // Trades list for the selected category. Log new trades from a template, edit/delete.
  import { journalApi, fmtSignedMoney, ASSET_CLASSES } from './api.js';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import TradeForm from './TradeForm.svelte';
  import BulkEditModal from './BulkEditModal.svelte';
  import BrokerSyncModal from './BrokerSyncModal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ScrollTop from '$lib/ui/ScrollTop.svelte';
  import { infiniteScroll } from '$lib/ui/infiniteScroll.js';
  import { t } from '$lib/i18n';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';

  let {
    categoryId = '',
    categories = [],
    strategies = [],
    templates = [],
    feeSchedules = [],
    suggestions = { tickers: [], exchanges: [], signals: [] },
    // Discipline tags, offered as chips in the trade form.
    tags = [],
    // Optional 'YYYY-MM-DD' to pre-scope the list to a single day (calendar click-through).
    // Applied once on mount, overriding any persisted date filter.
    initialDay = '',
    // Set only when this list was opened from a calendar cell: drilling in from a grid
    // has to have a way out that lands back on the day you left.
    onback = null,
    onchanged = () => {},
    // Open the exit-signal lab on this scope.
    onexits = null
  } = $props();

  // id → tag, so a trade row can show its tags without a second request.
  const tagById = $derived(new Map(tags.map((x) => [x.id, x])));
  const tagsOf = (trade) => (trade.tags ?? []).map((id) => tagById.get(id)).filter(Boolean);

  let trades = $state([]);
  let loading = $state(true);

  // ── Filters (persisted per browser). Ticker/side/date are sent to the API;
  // win/loss is derived client-side from net_pnl since PnL is computed on read. ──
  const FILTERS_KEY = 'otw.journal.trades.filters.v1';
  let fTicker = $state('');
  let fSide = $state(''); // '' | long | short
  let fResult = $state(''); // '' | win | loss
  let fSince = $state(''); // yyyy-mm-dd
  let fUntil = $state('');
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the filters is never echoed back as a write.
  let stored = '';
  const filterSnapshot = () => ({ fTicker, fSide, fResult, fSince, fUntil });

  function applyFilters(p) {
    p = p && typeof p === 'object' ? p : {};
    if (typeof p.fTicker === 'string') fTicker = p.fTicker;
    if (['', 'long', 'short'].includes(p.fSide)) fSide = p.fSide;
    if (['', 'win', 'loss'].includes(p.fResult)) fResult = p.fResult;
    if (typeof p.fSince === 'string') fSince = p.fSince;
    if (typeof p.fUntil === 'string') fUntil = p.fUntil;
    stored = JSON.stringify(filterSnapshot());
  }

  function loadFilters() {
    applyFilters(getPref(FILTERS_KEY, {}));
  }

  // The stored filters may arrive from the server after the list opened.
  $effect(() => onPref(FILTERS_KEY, applyFilters));
  $effect(() => {
    const snap = filterSnapshot();
    const json = JSON.stringify(snap);
    if (json === stored) return;
    stored = json;
    setPref(FILTERS_KEY, snap);
  });

  const activeFilterCount = $derived(
    [fTicker, fSide, fResult, fSince, fUntil].filter(Boolean).length
  );
  function clearFilters() {
    fTicker = fSide = fResult = fSince = fUntil = '';
  }

  // View-only filters applied after fetch (so they refresh live as you type, without a
  // round-trip): ticker is a case-insensitive substring match; win/loss derives from the
  // computed net_pnl. Side/date stay server-side.
  const visibleTrades = $derived.by(() => {
    const tq = fTicker.trim().toLowerCase();
    return trades.filter((t) => {
      if (tq && !(t.ticker ?? '').toLowerCase().includes(tq)) return false;
      if (fResult === 'win') return t.net_pnl != null && t.net_pnl >= 0;
      if (fResult === 'loss') return t.net_pnl != null && t.net_pnl < 0;
      return true;
    });
  });

  // ── Infinite scroll ──
  // The whole filtered set is fetched (ticker/win-loss filter client-side, so the list
  // has to be complete to stay exact); only a slice of it is rendered, grown a page at
  // a time as the sentinel comes into view. A year of imported executions is thousands
  // of rows — that is a DOM problem, not a network one.
  const PAGE = 50;
  let visibleCount = $state(PAGE);
  const pageTrades = $derived(visibleTrades.slice(0, visibleCount));
  const hasMore = $derived(visibleCount < visibleTrades.length);

  // Any change of scope or filter starts the list over at the top of the first page.
  $effect(() => {
    void [trades, fTicker, fResult];
    visibleCount = PAGE;
  });

  let showForm = $state(false);
  let editing = $state(null); // existing trade or null
  let formTemplate = $state(null);

  // Autocomplete pools (tickers/exchanges/signals) come from the parent via the
  // `suggestions` prop; the parent refreshes them after each save (onchanged).

  // The API filter payload (date inputs become RFC3339 day bounds). Ticker is intentionally
  // not sent — it's matched client-side as a live substring (see visibleTrades).
  const apiFilter = $derived({
    category_id: categoryId || undefined,
    side: fSide,
    since: fSince ? new Date(fSince + 'T00:00:00').toISOString() : '',
    until: fUntil ? new Date(fUntil + 'T23:59:59').toISOString() : ''
  });

  // Load whenever the scope or any server-side filter changes.
  $effect(() => {
    const f = apiFilter;
    let current = true; // an answer for a scope left since is dropped
    loading = true;
    journalApi
      .listTrades(f)
      .then((r) => {
        if (current) trades = r;
      })
      .finally(() => {
        if (current) loading = false;
      });
    return () => (current = false);
  });

  async function reload() {
    const f = apiFilter;
    const r = await journalApi.listTrades(f);
    if (f === apiFilter) trades = r;
  }

  // The sync modal refreshes the list in place; the page is told once it closes, since
  // telling it remounts this list and the modal with it.
  let syncOpen = $state(false);
  let syncChanged = false;
  $effect(() => {
    if (syncOpen || !syncChanged) return;
    syncChanged = false;
    onchanged();
  });

  // Restore persisted filters on first mount (before the load effect settles).
  loadFilters();
  // A calendar click-through wins over the restored range: pin both ends to that day.
  if (initialDay) {
    fSince = initialDay;
    fUntil = initialDay;
  }

  // The exit lab needs candles: the button stays greyed until the scope holds a closed
  // trade whose series is in store.
  let exitsReady = $state(null);
  $effect(() => {
    const scope = { category_id: categoryId || undefined };
    if (!onexits) return;
    journalApi
      .exitsReady(scope)
      .then((r) => (exitsReady = r))
      .catch(() => (exitsReady = null));
  });
  const exitsHint = $derived(
    !exitsReady?.trades.length
      ? $t('journal.exits.hint.noData')
      : $t('journal.exits.hint.ready', {
          ready: exitsReady.trades.length,
          total: exitsReady.closed
        })
  );

  function newTrade(template) {
    editing = null;
    formTemplate = template;
    showForm = true;
  }

  function editTrade(tr) {
    editing = tr;
    formTemplate = templates.find((t) => t.id === tr.template_id) ?? null;
    showForm = true;
  }

  async function save(payload) {
    if (editing) {
      await journalApi.updateTrade(editing.id, payload);
    } else {
      await journalApi.addTrade(payload);
    }
    showForm = false;
    await reload();
    onchanged();
  }

  let confirmOpen = $state(false);
  let pendingDelete = $state(null);
  function del(tr) {
    pendingDelete = tr;
    confirmOpen = true;
  }
  async function confirmDelete() {
    const tr = pendingDelete;
    pendingDelete = null;
    if (!tr) return;
    await journalApi.deleteTrade(tr.id);
    await reload();
    onchanged();
  }

  // ── Selection ──
  // An action only reaches trades the filters currently show: a ticked row that a filter
  // hides is left out of the count and of the action.
  let selected = $state(new Set());
  const picked = $derived(visibleTrades.filter((x) => selected.has(x.id)));
  const allPicked = $derived(visibleTrades.length > 0 && picked.length === visibleTrades.length);

  function togglePick(id) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    selected = next;
  }
  // Every trade matching the filters, including those the scroll has not drawn yet.
  function toggleAll() {
    selected = allPicked ? new Set() : new Set(visibleTrades.map((x) => x.id));
  }
  function clearPicked() {
    selected = new Set();
    bulkError = '';
  }

  let bulkBusy = $state(false);
  let bulkError = $state('');
  let bulkEditOpen = $state(false);
  let bulkDeleteOpen = $state(false);

  // One trade at a time, stopping at the first refusal: the list is re-read and what is
  // still ticked can be retried.
  async function runBulk(action) {
    if (bulkBusy) return;
    const ids = picked.map((x) => x.id);
    let done = 0;
    bulkBusy = true;
    bulkError = '';
    try {
      for (const id of ids) {
        await action(id);
        done += 1;
      }
      await reload();
      selected = new Set();
      onchanged();
    } catch (e) {
      bulkError = $t('journal.trades.bulkFailed', { done, total: ids.length, error: e.message });
      await reload().catch(() => {});
    } finally {
      bulkBusy = false;
    }
  }

  // A single ticked trade gets the full form, several get the fields they can share.
  function editPicked() {
    if (picked.length === 1) editTrade(picked[0]);
    else bulkEditOpen = true;
  }
  // The update replaces the whole trade, so it starts from the stored one, not from the list.
  const bulkEdit = ({ addTags, ...patch }) =>
    runBulk(async (id) => {
      const tr = await journalApi.getTrade(id);
      await journalApi.updateTrade(id, {
        ...tr,
        ...patch,
        tags: [...new Set([...(tr.tags ?? []), ...addTags])]
      });
    });
  const bulkDelete = () => runBulk((id) => journalApi.deleteTrade(id));

  function catName(id) {
    return categories.find((c) => c.id === id)?.name ?? '';
  }
  function assetLabel(id) {
    return ASSET_CLASSES.find((a) => a.id === id)?.label ?? id;
  }
  // Trade times are stored to the minute (TIMESTAMPTZ, entered via datetime-local), so the
  // list shows them: two scalps on the same day are otherwise indistinguishable here. A
  // legacy row that carries an exact local midnight is a date-only entry, and stays one.
  function fmtDate(iso) {
    if (!iso) return '—';
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return '—';
    const day = d.toLocaleDateString();
    if (d.getHours() === 0 && d.getMinutes() === 0) return day;
    return `${day} ${d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}`;
  }

  // Decimal places in a number's string form (0 for integers).
  function decimals(n) {
    if (n == null) return 0;
    const s = String(n);
    const i = s.indexOf('.');
    return i < 0 ? 0 : s.length - i - 1;
  }

  // The QTY column shows a quantity. An advanced trade has no flat `quantity`, so it is the
  // sum of the entry legs; a partially-open one reads "closed/total" since the two differ.
  function fmtQty(tr) {
    if (!tr.advanced) return tr.quantity ?? '—';
    const total = (tr.entries ?? []).reduce((n, l) => n + (Number(l.qty) || 0), 0);
    if (!total) return '—';
    const open = Number(tr.open_qty) || 0;
    const trim = (n) => Number(n.toFixed(8)).toString();
    return open > 0 ? `${trim(total - open)}/${trim(total)}` : trim(total);
  }

  // Average entry display: weighted average can be a long repeating decimal, so show it
  // at the precision the user actually typed for the entry legs + 2 (e.g. prices entered
  // with 2 decimals show 4), capped at 6, with trailing zeros trimmed.
  function fmtAvgEntry(tr) {
    if (tr.avg_entry == null) return '—';
    const legPrec = (tr.entries ?? []).reduce((m, l) => Math.max(m, decimals(l.price)), 0);
    const dp = Math.min(legPrec + 2, 6);
    return Number(tr.avg_entry.toFixed(dp)).toString();
  }
</script>

<datalist id="tr-tickers">
  {#each suggestions.tickers as v}<option value={v}></option>{/each}
</datalist>

<div class="trades">
  <div class="toolbar">
    {#if onback}
      <Button icon="chevron-left" onclick={onback}>{$t('journal.trades.backToCalendar')}</Button>
    {/if}
    <div class="new">
      <span class="label">{$t('journal.trades.logTrade')}</span>
      <Button variant="primary" icon="plus" onclick={() => newTrade(null)}>
        {$t('journal.trades.quickAllFields')}
      </Button>
      {#each templates as tpl (tpl.id)}
        <button class="chip" onclick={() => newTrade(tpl)}>{tpl.name}</button>
      {/each}
    </div>
    <span class="sync-btn">
      <Button icon="refresh-cw" onclick={() => (syncOpen = true)}>
        {$t('journal.brokerSync.scheduleButton')}
      </Button>
    </span>
    {#if onexits}
      <!-- The title sits on a wrapper: a disabled button fires no hover event. -->
      <span class="exits-btn" title={exitsHint}>
        <Button icon="flask" disabled={!exitsReady?.trades.length} onclick={onexits}>
          {$t('journal.exits.button')}
        </Button>
      </span>
    {/if}
  </div>

  <section class="filter-bar">
    <input placeholder={$t('journal.trades.filter.ticker')} list="tr-tickers" autocomplete="off" bind:value={fTicker} />
    <Dropdown
      bind:value={fSide}
      title={$t('journal.breakdown.filter.side')}
      ariaLabel={$t('journal.breakdown.filter.side')}
      options={[
        { value: '', label: $t('journal.breakdown.filter.anySide') },
        { value: 'long', label: $t('journal.side.long') },
        { value: 'short', label: $t('journal.side.short') }
      ]}
    />
    <Dropdown
      bind:value={fResult}
      title={$t('journal.trades.filter.result')}
      ariaLabel={$t('journal.trades.filter.result')}
      options={[
        { value: '', label: $t('journal.trades.filter.anyResult') },
        { value: 'win', label: $t('journal.trades.filter.wins') },
        { value: 'loss', label: $t('journal.trades.filter.losses') }
      ]}
    />
    <label class="date">{$t('journal.breakdown.filter.from')} <DatePicker float bind:value={fSince} placeholder="—" ariaLabel={$t('journal.breakdown.filter.from')} /></label>
    <label class="date">{$t('journal.breakdown.filter.to')} <DatePicker float bind:value={fUntil} placeholder="—" ariaLabel={$t('journal.breakdown.filter.to')} /></label>
    {#if activeFilterCount > 0}
      <div class="filter-clear">
        <Button size="sm" icon="x" onclick={clearFilters}>
          {$t('journal.breakdown.filter.clear', { count: activeFilterCount })}
        </Button>
      </div>
    {/if}
  </section>

  {#if loading}
    <!-- Hold the table's shape: swapping it for a line of text makes the page
         jump when the rows land. -->
    <div class="table-wrap">
      <Skeleton rows={6} height="var(--row-h)" gap="1px" />
    </div>
  {:else if trades.length === 0}
    <!-- The existing i18n string is a full sentence ("No trades yet. Log one from a
         template above."), already translated into seven languages. It reads as the
         description; inventing a separate title key would mean inventing seven
         translations. The action below is what the sentence points at. -->
    <EmptyState icon="candlestick" description={$t('journal.trades.empty')}>
      {#snippet action()}
        <Button variant="primary" icon="plus" onclick={() => newTrade(null)}>
          {$t('journal.trades.quickAllFields')}
        </Button>
      {/snippet}
    </EmptyState>
  {:else if visibleTrades.length === 0}
    <!-- Nothing matched: the way out is clearing the filters, so offer it here
         rather than making the reader hunt for the toolbar. -->
    <EmptyState icon="filter" description={$t('journal.trades.noMatch')} compact>
      {#snippet action()}
        <Button icon="x" onclick={clearFilters}>
          {$t('journal.breakdown.filter.clear', { count: activeFilterCount })}
        </Button>
      {/snippet}
    </EmptyState>
  {:else}
    <div class="table-wrap">
      <table class="tbl">
        <thead>
          <tr>
            <th class="pick" data-label={$t('journal.trades.selectAll')}>
              <input
                type="checkbox"
                checked={allPicked}
                indeterminate={picked.length > 0 && !allPicked}
                disabled={bulkBusy}
                aria-label={$t('journal.trades.selectAll')}
                title={$t('journal.trades.selectAll')}
                onchange={toggleAll}
              />
            </th>
            <th>{$t('journal.trades.col.ticker')}</th>
            <th>{$t('journal.trades.col.class')}</th>
            <th>{$t('journal.trades.col.side')}</th>
            <th>{$t('journal.trades.col.entry')}</th>
            <th>{$t('journal.trades.col.exit')}</th>
            <th class="num">{$t('journal.trades.col.qty')}</th>
            <th class="num">{$t('journal.trades.col.netPnl')}</th>
            {#if !categoryId}<th>{$t('journal.trades.col.category')}</th>{/if}
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each pageTrades as tr (tr.id)}
            <tr class:picked={selected.has(tr.id)}>
              <td class="pick">
                <input
                  type="checkbox"
                  checked={selected.has(tr.id)}
                  disabled={bulkBusy}
                  aria-label={`${tr.ticker || '—'} ${fmtDate(tr.entry_at)}`}
                  onchange={() => togglePick(tr.id)}
                />
              </td>
              <td class="strong c-ticker">
                {tr.ticker || '—'}
                <!-- Tags stay a dot rail here: the list is scanned, not read. Hovering
                     names them; the analytics screen is where they are priced. -->
                {#if tagsOf(tr).length}
                  <span class="tagdots" title={tagsOf(tr).map((x) => x.name).join(', ')}>
                    {#each tagsOf(tr) as tag (tag.id)}
                      <span class="tagdot {tag.kind}"></span>
                    {/each}
                  </span>
                {/if}
              </td>
              <td data-label={$t('journal.trades.col.class')}><span class="cls">{assetLabel(tr.asset_class)}</span></td>
              <td data-label={$t('journal.trades.col.side')}><span class="side {tr.side}">{tr.side}</span></td>
              <td class="mono" data-label={$t('journal.trades.col.entry')}>{fmtDate(tr.entry_at)}</td>
              <td class="mono" data-label={$t('journal.trades.col.exit')}>{fmtDate(tr.exit_at)}</td>
              <td class="num" data-label={$t('journal.trades.col.qty')} title={tr.advanced && tr.avg_entry != null ? `@${fmtAvgEntry(tr)}` : ''}>
                {fmtQty(tr)}
              </td>
              <td class="num c-pnl" data-label={$t('journal.trades.col.netPnl')}>
                {#if tr.net_pnl == null}
                  <span class="muted">{$t('journal.trades.open')}</span>
                {:else}
                  <!-- fmtSignedMoney puts the +/− in the text: the color is a second
                       channel, never the only one. -->
                  <span class={tr.net_pnl >= 0 ? 'pos' : 'neg'}>
                    {fmtSignedMoney(tr.net_pnl, tr.currency)}
                  </span>
                  {#if tr.open_qty > 0}
                    <span class="partial" title={$t('journal.trades.partiallyOpen')} aria-label={$t('journal.trades.partiallyOpen')}>●</span>
                  {/if}
                {/if}
              </td>
              {#if !categoryId}<td data-label={$t('journal.trades.col.category')}>{catName(tr.category_id)}</td>{/if}
              <td class="row-actions">
                <button class="icon" title={$t('journal.trades.editTitle')} disabled={bulkBusy} onclick={() => editTrade(tr)}><Icon name="pencil" size={14} /></button>
                <button class="icon" title={$t('journal.fees.schedules.delete')} disabled={bulkBusy} onclick={() => del(tr)}><Icon name="trash" size={14} /></button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <!-- Sentinel below the table (not inside it: a row there would break the grid). -->
    {#if hasMore}
      <div
        class="sentinel"
        use:infiniteScroll={{ onLoadMore: () => (visibleCount += PAGE), disabled: !hasMore }}
      >
        {$t('common.loadingMore')}
      </div>
    {:else if visibleTrades.length > PAGE}
      <div class="sentinel">
        {$t('journal.trades.countOfTotal', { shown: pageTrades.length, total: visibleTrades.length })}
      </div>
    {/if}
    <ScrollTop />
  {/if}

  {#if picked.length || bulkError}
    <!-- Below the list and stuck to the bottom of the screen: ticking a row never moves
         the rows, and the actions stay in reach anywhere in a long list. -->
    <div class="bulk" role="group" aria-label={$t('common.nSelected', { count: picked.length })}>
      <span class="bulk-count" aria-live="polite">{$t('common.nSelected', { count: picked.length })}</span>
      <Button size="sm" icon="pencil" disabled={bulkBusy || !picked.length} onclick={editPicked}>
        {$t('common.edit')}
      </Button>
      <Button
        size="sm"
        variant="danger"
        icon="trash"
        loading={bulkBusy}
        disabled={!picked.length}
        onclick={() => (bulkDeleteOpen = true)}
      >
        {$t('common.delete')}
      </Button>
      <Button size="sm" icon="x" disabled={bulkBusy} onclick={clearPicked}>
        {$t('common.clearSelection')}
      </Button>
      <ErrorText error={bulkError} compact />
    </div>
  {/if}
</div>

<Modal
  bind:open={showForm}
  size="lg"
  title={editing ? $t('journal.trades.editModalTitle') : formTemplate ? $t('journal.trades.newModalTitleWithTemplate', { name: formTemplate.name }) : $t('journal.trades.newModalTitle')}
>
  <TradeForm
    template={formTemplate}
    {categories}
    {strategies}
    {feeSchedules}
    initial={editing}
    defaultCategoryId={categoryId}
    {suggestions}
    {tags}
    onsubmit={save}
    oncancel={() => (showForm = false)}
  />
</Modal>

<BrokerSyncModal
  bind:open={syncOpen}
  {categoryId}
  {categories}
  onchanged={() => {
    syncChanged = true;
    reload();
  }}
/>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('journal.trades.deleteModalTitle')}
  message={pendingDelete ? $t('journal.trades.confirmDelete', { ticker: pendingDelete.ticker || '' }) : ''}
  confirmLabel={$t('journal.fees.deleteModal.confirm')}
  danger
  onconfirm={confirmDelete}
/>

<BulkEditModal
  bind:open={bulkEditOpen}
  count={picked.length}
  {categories}
  {strategies}
  {tags}
  onapply={bulkEdit}
/>

<ConfirmModal
  bind:open={bulkDeleteOpen}
  title={$t('journal.trades.bulkDeleteTitle')}
  message={$t('journal.trades.confirmBulkDelete', { count: picked.length })}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={bulkDelete}
/>

<style>
  /* Tag rail on a trade row: kind is the only distinction, names live in the title. */
  .tagdots {
    display: inline-flex;
    gap: 3px;
    margin-left: var(--space-2);
    vertical-align: middle;
  }
  .tagdot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--muted);
  }
  .tagdot.mistake {
    background: var(--red);
  }
  .tagdot.rule {
    background: var(--green);
  }

  .trades {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .toolbar .new {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  /* .filter-bar / .filter-clear come from theme/components.css (shared with Breakdown). */
  .filter-bar input[list] {
    width: 120px;
  }
  .label {
    font-size: var(--text-sm);
    color: var(--muted);
  }
  /* Template chip: a control, not a pill — hairline outline, no radius. */
  .chip {
    background: transparent;
    border: 0.5px solid var(--border-control);
    color: var(--text);
    border-radius: 0;
    padding: 5px 10px;
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .chip:hover {
    background: var(--surface-2);
  }
  /* Level 1: the table rests on the page, so it takes a hairline filet, no shadow. */
  .table-wrap {
    overflow-x: auto;
    border: 0.5px solid var(--border);
    border-radius: 0;
  }
  tbody tr:last-child td {
    border-bottom: none;
  }
  /* Foot of the list: "loading more…" while the slice grows, then the final count. */
  .sentinel {
    text-align: center;
    color: var(--muted);
    font-size: var(--text-sm);
    padding: var(--space-2);
  }
  .num {
    text-align: right;
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .strong {
    font-weight: var(--fw-medium);
  }

  /* Long/short is a direction, not a status. Institutional: no rounded pill —
     the uppercased word tinted green/red (conventional, not semantic) carries it. */
  .side {
    text-transform: uppercase;
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    letter-spacing: 0.04em;
  }
  .side.long {
    color: var(--green);
  }
  .side.short {
    color: var(--red);
  }

  /* Color is the second channel; fmtSignedMoney already put the +/− in the text. */
  .pos {
    color: var(--green);
    font-weight: var(--fw-medium);
  }
  .neg {
    color: var(--red);
    font-weight: var(--fw-medium);
  }

  .muted {
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .partial {
    color: var(--amber-text, var(--amber));
    font-size: 0.6rem; /* a dot, not text: sized to read as a marker */
    margin-left: var(--space-1);
    vertical-align: middle;
  }
  .sync-btn {
    margin-left: auto;
  }
  .row-actions {
    display: flex;
    gap: var(--space-1);
  }
  .pick {
    width: 44px;
  }
  .pick input {
    display: block;
    margin: 0;
  }
  tr.picked {
    background: var(--surface-2);
  }
  .bulk {
    position: sticky;
    bottom: var(--space-3);
    z-index: 1;
    align-self: flex-start;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    max-width: 100%;
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow-pop);
  }
  .bulk-count {
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  /* Phone: each trade is a record card. Ticker and net PnL lead, every other column keeps
     its header as a caption, and edit/delete sit on the card instead of past the right
     edge of a scrolled table. Only select-all stays visible in the header row, the rest of
     it is for screen readers. */
  @media (max-width: 767px) {
    .table-wrap table,
    .table-wrap tbody {
      display: block;
    }
    .table-wrap thead,
    .table-wrap thead tr {
      display: block;
    }
    .table-wrap thead th:not(.pick) {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .table-wrap table.tbl th.pick {
      display: flex;
      align-items: center;
      gap: var(--space-2);
      width: auto;
      min-height: 44px;
      padding: 0 var(--space-3);
    }
    .table-wrap table.tbl th.pick::after {
      content: attr(data-label);
    }
    .pick input {
      width: 22px;
      height: 22px;
    }
    /* The checkbox takes the free left end of the card's action line. */
    .table-wrap table.tbl td.pick {
      position: absolute;
      left: var(--space-3);
      bottom: var(--space-3);
      display: flex;
      align-items: center;
      width: 44px;
      height: 44px;
    }
    .table-wrap tbody tr {
      position: relative;
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      gap: var(--space-2) var(--space-3);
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
    .table-wrap table.tbl td[data-label]::before {
      content: attr(data-label);
      display: block;
      font-size: 10px;
      font-family: var(--font);
      text-transform: uppercase;
      letter-spacing: 0.06em;
      color: var(--dim);
    }
    .table-wrap table.tbl td.c-ticker {
      font-size: var(--text-base);
      align-self: center;
    }
    .table-wrap table.tbl td.c-pnl {
      grid-column: 2;
      grid-row: 1;
      text-align: right;
      white-space: nowrap;
    }
    .table-wrap table.tbl td.row-actions {
      grid-column: 1 / -1;
      display: flex;
      justify-content: flex-end;
    }
    .row-actions button {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      min-width: 44px;
      min-height: 44px;
    }
  }
  /* Phone: the filters line up two by two; dates and Clear take a full line each. */
  @media (max-width: 767px) {
    .filter-bar {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .filter-bar > :global(*) {
      min-width: 0;
    }
    .filter-bar :global(.dd) {
      min-width: 0;
      width: 100%;
    }
    .filter-bar input:not([type]),
    .filter-bar input[list] {
      width: 100%;
    }
    .filter-bar .date,
    .filter-bar .filter-clear {
      grid-column: 1 / -1;
      margin-left: 0;
    }
    .filter-bar .date :global(.dp) {
      flex: 1;
      min-width: 0;
    }
  }
</style>
