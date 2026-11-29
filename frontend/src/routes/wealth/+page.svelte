<script>
  // MyWealth module. Assets tab: the headline block (net worth, change over the period, the
  // curve, the tiles), then the composition and the analysis panels (movers, then versus
  // now, liquidity, targets), then the balance sheet. Goals, Settings and Templates are
  // their own tabs. Money converts into the display currency.
  //
  // One filter row scopes the page: the period chips drive the curve and the movers and
  // then-versus-now panels; type, category and owner drive the breakdown and the table, so
  // the headline always describes the rows under it.
  //
  // Deep links: ?asset=<id> opens an asset, ?new=1 the new-asset form, ?view=goals |
  // settings | templates a tab, ?insight=compare | liquidity | targets a panel.
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import { wealthApi, CURRENCIES, assetTypeLabel } from '$lib/modules/wealth/api.js';
  import HeadlinePanel from '$lib/modules/wealth/HeadlinePanel.svelte';
  import CompositionPanel from '$lib/modules/wealth/CompositionPanel.svelte';
  import AssetsTable from '$lib/modules/wealth/AssetsTable.svelte';
  import TemplatesView from '$lib/modules/wealth/TemplatesView.svelte';
  import AssetForm from '$lib/modules/wealth/AssetForm.svelte';
  import TemplateBuilder from '$lib/modules/wealth/TemplateBuilder.svelte';
  import LinkPortfolioModal from '$lib/modules/wealth/LinkPortfolioModal.svelte';
  import AssetDetail from '$lib/modules/wealth/AssetDetail.svelte';
  import MoversPanel from '$lib/modules/wealth/MoversPanel.svelte';
  import ComparePanel from '$lib/modules/wealth/ComparePanel.svelte';
  import LiquidityPanel from '$lib/modules/wealth/LiquidityPanel.svelte';
  import TargetsPanel from '$lib/modules/wealth/TargetsPanel.svelte';
  import GoalsPanel from '$lib/modules/wealth/GoalsPanel.svelte';
  import SettingsPanel from '$lib/modules/wealth/SettingsPanel.svelte';
  import TaxSendModal from '$lib/modules/wealth/TaxSendModal.svelte';
  import { periodQuery, periodPoints, monthsBack } from '$lib/modules/wealth/engine.js';
  import { identityColor, otherColor } from '$lib/ui/charts/palette.js';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import QuickReminderButton from '$lib/modules/remindme/QuickReminderButton.svelte';
  import { ensureInstalled } from '$lib/modules/installed.js';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import { createFxRates } from '$lib/fx.svelte.js';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { dateKey } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import '$lib/modules/wealth/wealth-v2.css';

  const VIEWS = ['assets', 'goals', 'settings', 'templates'];
  const INSIGHTS = ['movers', 'compare', 'liquidity', 'targets'];

  let view = $state('assets');
  let assets = $state([]);
  let templates = $state([]);
  let bd = $state(null);
  let settings = $state({ display_currency: 'USD' });
  let loading = $state(true);
  // Every category and owner in use, filter-independent, for the pickers.
  let allCategories = $state([]);
  let allOwners = $state([]);
  // Every asset, unfiltered, for the pair picker and the paired debt lookup.
  let everyAsset = $state([]);
  // Category names ranked by value over the whole book: the colour each one keeps.
  let catRank = $state([]);

  let period = $state('1Y');
  let insight = $state('movers');
  // Bumped after any write so the panels reload what they show.
  let reloadKey = $state(0);
  let menuOpen = $state(false);
  let exportError = $state('');
  let showTax = $state(false);

  let tType = $state([]);
  let tCategory = $state([]);
  let tOwner = $state([]);

  let showAsset = $state(false);
  let editingAsset = $state(null);
  let showImport = $state(false);
  let showUpdate = $state(false);
  let updateAsset = $state(null);
  let updateRevs = $state([]);
  let showTemplate = $state(false);
  let editingTemplate = $state(null);

  const filter = $derived({ asset_type: tType.join(','), category: tCategory.join(','), owner: tOwner.join(',') });
  const unfiltered = $derived(tType.length === 0 && tCategory.length === 0 && tOwner.length === 0);
  const categories = $derived([...new Set(allCategories)].sort((a, b) => a.localeCompare(b)));
  const owners = $derived([...new Set(allOwners)].sort((a, b) => a.localeCompare(b)));
  const cur = $derived(settings.display_currency);
  const fx = createFxRates();
  // Display-currency view of an amount. null => no rate, the caller shows the native amount.
  const inDisplay = (amount, from) => fx.to(amount, from, cur);

  // Colour follows the category, not its rank under the current filter: six named slots
  // from the whole book's ranking, everything past them in the fold colour.
  const c = $derived(chartColors());
  const colorFor = $derived.by(() => {
    const order = new Map(catRank.map((k, i) => [k, i]));
    return (cat) => {
      const i = order.get(cat ?? '');
      return i != null && i < 6 ? identityColor(i, c, 6) : otherColor(c);
    };
  });

  onMount(async () => {
    ensureInstalled();
    const q = page.url.searchParams;
    if (VIEWS.includes(q.get('view'))) view = q.get('view');
    if (INSIGHTS.includes(q.get('insight'))) insight = q.get('insight');
    [settings, templates] = await Promise.all([wealthApi.getSettings(), wealthApi.listTemplates(), fx.load()]);
    await reload();
    loading = false;
    const deep = q.get('asset');
    if (deep) {
      const a = everyAsset.find((x) => x.id === deep);
      if (a) openUpdate(a);
    } else if (q.get('new') === '1') openAddAsset();
  });

  async function fetchBreakdown() {
    const pq = periodQuery(period, dateKey());
    const got = await wealthApi.breakdown({ ...filter, ...pq });
    // Five years of month ends did not reach the start: read the whole history by year.
    if (period === 'ALL' && got.points?.length >= pq.points_back && got.points[0]?.net_worth) {
      return wealthApi.breakdown({ ...filter, granularity: 'year', points_back: 60 });
    }
    return got;
  }

  async function reload() {
    [assets, bd] = await Promise.all([wealthApi.listAssets(filter), fetchBreakdown()]);
    // Learn the picker vocabulary and the colour ranking only from the unfiltered book,
    // never from a subset.
    if (unfiltered) {
      allCategories = assets.map((a) => a.category).filter(Boolean);
      allOwners = assets.map((a) => a.owner).filter(Boolean);
      everyAsset = assets;
      catRank = Object.entries(bd?.by_category ?? {})
        .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
        .map(([k]) => k);
    }
    reloadKey += 1;
  }
  $effect(() => {
    void filter;
    void period;
    if (!loading) reload();
  });

  // The curve the period shows, and where it starts: the movers and then-versus-now panels
  // read from that same date, so their totals agree with the headline change.
  const points = $derived(periodPoints(bd?.points ?? [], period));
  const lastValued = $derived(assets.reduce((m, a) => (a.latest_at && a.latest_at > m ? a.latest_at : m), '') || null);
  const from = $derived(points[0]?.at ?? monthsBack(dateKey(), 12));

  function tplFor(id) {
    return templates.find((x) => x.id === id) ?? null;
  }

  function openAddAsset() {
    editingAsset = null;
    showAsset = true;
  }
  function openEditAsset(a) {
    editingAsset = a;
    showAsset = true;
  }
  async function saveAsset(payload) {
    if (editingAsset) await wealthApi.updateAsset(editingAsset.id, payload);
    else await wealthApi.addAsset(payload);
    showAsset = false;
    // A category typed here may not be in the vocabulary yet, and `reload` won't learn it
    // while a filter is on (it would be reading a subset).
    if (payload.category) allCategories = [...allCategories, payload.category];
    if (payload.owner) allOwners = [...allOwners, payload.owner];
    await reload();
  }
  function openImport() {
    showAsset = false;
    showImport = true;
  }

  // One dialog, three callers: ConfirmModal instead of the browser's confirm().
  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let onConfirmYes = $state(() => {});
  function askConfirm(message, onyes) {
    confirmMessage = message;
    onConfirmYes = onyes;
    confirmOpen = true;
  }
  function delAsset(a) {
    askConfirm($t('wealth.page.confirmDeleteAsset', { name: a.name }), async () => {
      await wealthApi.deleteAsset(a.id);
      await reload();
    });
  }

  // Revisions.
  async function refreshRevs() {
    updateRevs = await wealthApi.listRevisions(updateAsset.id);
  }
  // After a write the asset row itself changed (latest value, date): keep the open one fresh.
  function refreshOpenAsset() {
    if (!updateAsset) return;
    updateAsset = assets.find((a) => a.id === updateAsset.id) ?? everyAsset.find((a) => a.id === updateAsset.id) ?? updateAsset;
  }
  async function openUpdate(a) {
    updateAsset = a;
    await refreshRevs();
    showUpdate = true;
  }
  async function saveUpdate(payload) {
    await wealthApi.addRevision(updateAsset.id, payload);
    await refreshRevs();
    await reload();
    refreshOpenAsset();
  }
  async function editRevision(id, payload) {
    await wealthApi.updateRevision(id, payload);
    await refreshRevs();
    await reload();
    refreshOpenAsset();
  }
  function deleteRevision(rev) {
    askConfirm($t('wealth.page.confirmDeleteRevision', { date: rev.valued_at }), async () => {
      await wealthApi.deleteRevision(rev.id);
      await refreshRevs();
      await reload();
      refreshOpenAsset();
    });
  }

  // Templates.
  function openAddTemplate() {
    editingTemplate = null;
    showTemplate = true;
  }
  function openEditTemplate(tpl) {
    if (tpl.is_builtin) return;
    editingTemplate = tpl;
    showTemplate = true;
  }
  async function saveTemplate(payload) {
    if (editingTemplate) await wealthApi.updateTemplate(editingTemplate.id, payload);
    else await wealthApi.addTemplate(payload);
    showTemplate = false;
    templates = await wealthApi.listTemplates();
  }
  function delTemplate(tpl) {
    askConfirm($t('wealth.page.confirmDeleteTemplate', { name: tpl.name }), async () => {
      await wealthApi.deleteTemplate(tpl.id);
      templates = await wealthApi.listTemplates();
    });
  }

  async function setCurrency(v) {
    settings = await wealthApi.updateSettings({ display_currency: v });
    await reload();
  }

  async function exportCsv() {
    menuOpen = false;
    exportError = '';
    try {
      await wealthApi.download('/wealth/export.csv', 'mywealth.csv');
    } catch (e) {
      exportError = e.message;
    }
  }

  const emptyBook = $derived(assets.length === 0 && unfiltered);
  const viewTabs = $derived([
    { id: 'assets', label: $t('wealth.page.assetsTab') },
    { id: 'goals', label: $t('wealth.goals.tab') },
    { id: 'settings', label: $t('wealth.settings.tab') },
    { id: 'templates', label: $t('wealth.page.templatesTab') }
  ]);
  const insightTabs = $derived([
    { id: 'movers', label: $t('wealth.movers.tab') },
    { id: 'compare', label: $t('wealth.compare.tab') },
    { id: 'liquidity', label: $t('wealth.liquidity.tab') },
    { id: 'targets', label: $t('wealth.targets.tab') }
  ]);

  // N opens the new-asset form on the Assets tab (shown as a kbd hint).
  function onKey(e) {
    if (view !== 'assets' || e.defaultPrevented) return;
    if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey || e.key.toLowerCase() !== 'n') return;
    const tgt = e.target;
    if (tgt instanceof HTMLElement && (tgt.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(tgt.tagName))) return;
    if (document.querySelector('[role="dialog"]')) return;
    e.preventDefault();
    openAddAsset();
  }
</script>

<svelte:window onkeydown={onKey} />

{#snippet actionButtons()}
  <div class="cur-select">
    <span>{$t('wealth.page.display')}</span>
    <Dropdown value={cur} onpick={setCurrency} ariaLabel={$t('wealth.page.display')} options={CURRENCIES.map((x) => ({ value: x, label: x }))} />
  </div>
  <QuickReminderButton title={$t('wealth.page.addReminder')} />
  <button class="btn" onclick={() => (showTax = true)} disabled={!bd}><Icon name="receipt" size={14} /> {$t('wealth.tax.button')}</button>
  <div class="menu" use:clickOutside={() => (menuOpen = false)}>
    <button class="btn icon-btn" aria-haspopup="menu" aria-expanded={menuOpen} aria-label={$t('wealth.page.more')} title={$t('wealth.page.more')} onclick={() => (menuOpen = !menuOpen)}><Icon name="more-horizontal" size={15} /></button>
    {#if menuOpen}
      <div class="menu-pop" role="menu">
        <button role="menuitem" onclick={exportCsv}><Icon name="download" size={14} /> {$t('wealth.export.csv')}</button>
      </div>
    {/if}
  </div>
  {#if view === 'templates'}
    <button class="primary" onclick={openAddTemplate}><Icon name="plus" size={15} /> {$t('wealth.page.newTemplate')}</button>
  {:else if view === 'assets'}
    <button class="primary" onclick={openAddAsset}><Icon name="plus" size={15} /> {$t('wealth.page.addAsset')} <span class="kbd">N</span></button>
  {/if}
{/snippet}

<div class="wealth v2">
  <div class="v2bar">
    <h1 class="vtitle">MyWealth</h1>
    <nav class="vseg" aria-label="MyWealth">
      {#each viewTabs as v (v.id)}
        <button class:active={view === v.id} aria-current={view === v.id ? 'page' : undefined} onclick={() => (view = v.id)}>
          {v.label}{#if v.id === 'assets' && bd}<span class="vcount">{bd.asset_count ?? 0}</span>{/if}
        </button>
      {/each}
    </nav>
    <div class="v2actions">{@render actionButtons()}</div>
  </div>

  <ErrorText error={exportError} />

  {#if loading}
    <div aria-busy="true">
      <Skeleton rows={6} height="2.2rem" gap="var(--space-2)" />
    </div>
  {:else if view === 'assets'}
    {#if emptyBook}
      <!-- Only the genuinely empty book gets the empty state. A filter that matches nothing
           still renders the controls, otherwise it hides the very buttons that clear it. -->
      <EmptyState icon="wallet" title={$t('wealth.page.noAssetsTitle')} description={$t('wealth.page.noAssetsBody')}>
        {#snippet action()}
          <button class="primary" onclick={openAddAsset}><Icon name="plus" size={15} /> {$t('wealth.page.addAsset')}</button>
        {/snippet}
      </EmptyState>
    {:else}
      <HeadlinePanel {bd} {points} {lastValued} currency={cur} bind:period {settings} toDisplay={inDisplay} {reloadKey} />

      <div class="mid">
        <CompositionPanel byCategory={bd?.by_category ?? {}} byOwner={bd?.by_owner ?? {}} currency={cur} {colorFor} />
        <section class="box insights">
          <div class="itabs" role="tablist" aria-label={$t('wealth.page.insights')}>
            <span class="itrack">
              {#each insightTabs as it (it.id)}
                <button role="tab" aria-selected={insight === it.id} class:active={insight === it.id} onclick={() => (insight = it.id)}>{it.label}</button>
              {/each}
            </span>
            {#if insight === 'movers' || insight === 'compare'}<span class="i-since">{$t('wealth.headline.since', { date: from })}</span>{/if}
          </div>
          <div class="insight-body">
            {#if insight === 'movers'}
              <MoversPanel currency={cur} {reloadKey} {from} />
            {:else if insight === 'compare'}
              <ComparePanel currency={cur} {reloadKey} {from} />
            {:else if insight === 'liquidity'}
              <LiquidityPanel currency={cur} monthlyExpenses={settings.monthly_expenses} toDisplay={inDisplay} {reloadKey} />
            {:else}
              <TargetsPanel {reloadKey} categories={[...new Set(everyAsset.map((a) => a.category || ''))]} />
            {/if}
          </div>
        </section>
      </div>

      <AssetsTable
        {assets}
        currency={cur}
        toDisplay={inDisplay}
        stale={bd?.stale ?? []}
        {categories}
        {owners}
        {colorFor}
        bind:tType
        bind:tCategory
        bind:tOwner
        onopen={openUpdate}
        onedit={openEditAsset}
        ondelete={delAsset}
      />
      {@const staleN = (bd?.stale ?? []).length}
      <div class="v2foot">
        <span class="vstate"><span class="vdot" class:warn={staleN > 0} aria-hidden="true"></span>{staleN ? $t('wealth.page.staleCount', { n: staleN }) : $t('wealth.page.staleNone')}</span>
        <span class="vhints"><span class="kbd">N</span> {$t('wealth.page.addAsset')}</span>
      </div>
    {/if}
  {:else if view === 'goals'}
    <GoalsPanel bind:settings {reloadKey} />
  {:else if view === 'settings'}
    <SettingsPanel bind:settings />
  {:else}
    <TemplatesView {templates} onadd={openAddTemplate} onedit={openEditTemplate} ondelete={delTemplate} />
  {/if}
</div>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('wealth.page.deleteTitle')}
  message={confirmMessage}
  confirmLabel={$t('wealth.page.deleteTitle')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={onConfirmYes}
/>

<Modal bind:open={showAsset} size="md" title={editingAsset ? $t('wealth.page.editAssetTitle') : $t('wealth.page.newAssetTitle')}>
  {#if !editingAsset}
    <!-- Linking a portfolio needs the Portfolio Tracker, linking a broker account does not:
         the dialog is always offered and its portfolio tab says when there is nothing. -->
    <button type="button" class="import-pf" onclick={openImport}>
      <Icon name="link" size={14} /> {$t('wealth.link.open')}
      <Icon name="chevron-right" size={13} />
    </button>
  {/if}
  <AssetForm initial={editingAsset} {templates} {categories} {owners} assets={everyAsset} defaultCurrency={cur} onsubmit={saveAsset} oncancel={() => (showAsset = false)} />
</Modal>

<LinkPortfolioModal bind:open={showImport} existing={everyAsset} defaultCurrency={cur} onimported={reload} />

<TaxSendModal bind:open={showTax} byCategory={bd?.by_category ?? {}} currency={cur} />

<Modal bind:open={showUpdate} size="lg" title={updateAsset ? $t('wealth.page.updateAssetTitle', { name: updateAsset.name }) : $t('wealth.page.updateTitle')}>
  {#snippet head()}
    {#if updateAsset}
      <div class="d-head">
        <span class="d-eyebrow">{[assetTypeLabel(updateAsset.asset_type), updateAsset.category, updateAsset.owner].filter((x, i, all) => x && all.findIndex((y) => y?.toLowerCase() === x.toLowerCase()) === i).join(' · ')}</span>
        <h3 class="d-name">{updateAsset.name}</h3>
      </div>
    {/if}
  {/snippet}
  {#if updateAsset}
    <AssetDetail
      asset={updateAsset}
      assets={everyAsset}
      revisions={updateRevs}
      template={tplFor(updateAsset.template_id)}
      toDisplay={inDisplay}
      currency={cur}
      onsubmit={saveUpdate}
      onupdate={editRevision}
      ondelete={deleteRevision}
      oncancel={() => (showUpdate = false)}
    />
  {/if}
</Modal>

<Modal bind:open={showTemplate} size="md" title={editingTemplate ? $t('wealth.page.editTemplateTitle') : $t('wealth.page.newTemplateTitle')}>
  <TemplateBuilder initial={editingTemplate} onsubmit={saveTemplate} oncancel={() => (showTemplate = false)} />
</Modal>

<style>
  .wealth {
    padding: var(--space-6);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    height: 100%;
    overflow-y: auto;
  }
  .wealth > :global(*) {
    flex-shrink: 0;
  }
  .itabs button {
    background: transparent;
    border: none;
    border-bottom: 1.5px solid transparent;
    border-radius: 0;
    color: var(--muted);
    padding: var(--space-2) var(--space-3);
    margin-bottom: -1px;
    font-size: var(--text-13);
    cursor: pointer;
    white-space: nowrap;
    transition: color 160ms ease;
  }
  .itabs button:hover {
    color: var(--text);
  }
  .itabs button.active {
    color: var(--text);
    font-weight: var(--weight-semibold);
    border-bottom-color: var(--accent);
  }
  .cur-select {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--dim);
    font-size: 10px;
    font-weight: var(--weight-semibold);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .cur-select :global(.dd) {
    text-transform: none;
    letter-spacing: 0;
    min-width: 84px;
  }
  .menu {
    position: relative;
  }
  .icon-btn {
    padding: 0 var(--space-2);
  }
  .menu-pop {
    position: absolute;
    right: 0;
    top: calc(100% + 4px);
    z-index: var(--z-dropdown);
    min-width: 180px;
    display: flex;
    flex-direction: column;
    padding: var(--space-1);
    background: var(--surface-raised);
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius-sm);
  }
  .menu-pop button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    background: transparent;
    border: none;
    border-radius: var(--radius-sm);
    padding: var(--space-2) var(--space-3);
    color: var(--text);
    font-size: var(--text-13);
    cursor: pointer;
    text-align: left;
  }
  .menu-pop button:hover {
    background: var(--surface-hover);
  }

  .box {
    background: var(--bg);
    border: var(--hairline) solid var(--border);
    padding: var(--space-4);
    min-width: 0;
  }
  .mid {
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
    gap: var(--space-4);
    align-items: start;
  }
  .insights {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .itabs {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin: calc(-1 * var(--space-2)) 0 0;
    border-bottom: var(--hairline) solid var(--border);
  }
  /* Transparent to layout: the tabs stay the tablist's flex items (V2 draws it as a track). */
  .itrack {
    display: contents;
  }
  .i-since {
    margin-left: auto;
    color: var(--dim);
    font-size: var(--text-11);
    font-family: var(--mono);
  }

  /* "Link a portfolio or a broker account" at the top of the new-asset modal. */
  .import-pf {
    display: flex;
    align-items: center;
    width: 100%;
    margin-bottom: var(--space-4);
    font-size: var(--text-13);
    cursor: pointer;
    transition: background-color 160ms ease, color 160ms ease;
  }
  .import-pf :global(svg:last-child) {
    margin-left: auto;
  }
  /* V2: the link row of a dialog (MODALS.md §4), a sunken 44px navigation row, teal icon,
     label, muted chevron. */
  :global(:root) .import-pf {
    gap: 10px;
    min-height: 44px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    text-align: left;
  }
  :global(:root) .import-pf > :global(svg:first-child) {
    color: var(--text-link);
  }
  :global(:root) .import-pf > :global(svg:last-child) {
    color: var(--text-muted);
  }
  :global(:root) .import-pf:hover {
    background: color-mix(in srgb, var(--bg-sunken) 70%, var(--bg-kbd));
    color: var(--text-primary);
  }
  :global(:root) .import-pf:focus-visible {
    outline: none;
    background: var(--focus-bg);
  }
  .d-head {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .d-eyebrow {
    color: var(--dim);
    font-size: 10px;
    font-weight: var(--weight-semibold);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .d-name {
    margin: 0;
    font-size: 15px;
    font-weight: var(--weight-semibold);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 1100px) {
    .mid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @media (max-width: 767px) {
    .wealth {
      padding: var(--space-4) var(--space-4) 80px;
    }
    .itabs {
      overflow-x: auto;
    }
    .itabs button,
    .menu-pop button {
      min-height: 44px;
    }
    .i-since {
      display: none;
    }
  }

  /* ══ Design V2 (mywealth.html) ══ */
  .wealth.v2 {
    padding: var(--space-3);
    gap: var(--space-3);
  }
  .wealth.v2 :global(.hero-band) {
    margin-bottom: 0;
  }
  .v2bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .vtitle {
    margin: 0;
    color: var(--text-primary);
    font-size: 22px;
    font-weight: var(--weight-semibold);
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .vseg {
    display: inline-flex;
    gap: 2px;
    margin-left: 6px;
    padding: 3px;
    border-radius: 11px;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  .vseg button {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    height: 30px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .vseg button:hover {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  .vseg button.active {
    background: var(--bg-active);
    color: var(--text-on-active);
    font-weight: var(--weight-semibold);
  }
  .vcount {
    margin-left: 3px;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-regular);
    color: var(--text-muted);
  }
  .vseg button.active .vcount {
    color: var(--text-on-band-accent);
  }
  .v2actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  /* Display currency: one framed control, the label inside it, the picker borderless. Focus C
     on the whole box (fill + slight scale). */
  .v2actions .cur-select {
    height: 34px;
    gap: 0;
    padding: 0 0 0 10px;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-muted);
    font-size: 11.5px;
    font-weight: var(--weight-regular);
    letter-spacing: 0;
    text-transform: none;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .v2actions .cur-select:is(:focus-within, :has(:global(.trigger[aria-expanded='true']))) {
    position: relative;
    z-index: var(--z-dropdown);
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  .v2actions .cur-select :global(.dd) {
    min-width: 0;
  }
  .v2actions .cur-select :global(.dd-toggle),
  .v2actions .cur-select :global(button) {
    height: 34px;
    gap: 6px;
    padding: 0 10px 0 var(--space-2);
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  .v2actions .cur-select :global(button:is(:hover, [aria-expanded='true'])) {
    background: transparent;
  }
  /* Alerts (add a reminder) and the ⋯ menu: 34px icon tiles on the surface ring. */
  .wealth.v2 .v2actions > :global(.rem-icon),
  .wealth.v2 .v2actions .menu > :global(.icon-btn) {
    width: 34px;
    padding: 0;
    justify-content: center;
  }
  .wealth.v2 .v2actions > :global(.rem-icon) {
    height: 34px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-secondary);
  }
  .wealth.v2 .v2actions > :global(.rem-icon:hover) {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  .v2actions > :global(:is(.btn, .rem-icon, button.primary)),
  .v2actions .menu > :global(.btn) {
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .v2actions > :global(:is(.btn, .rem-icon, button.primary):focus-visible),
  .v2actions .menu > :global(.btn:focus-visible) {
    outline: none;
    scale: var(--focus-scale-btn);
  }
  .v2actions > :global(.btn),
  .v2actions .menu > :global(.btn),
  .v2actions > :global(button.primary),
  .v2actions > :global(.qr-wrap > button),
  .v2actions > :global(* > button.btn) {
    height: 34px;
    border: none;
    border-radius: var(--radius-md);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  .v2actions > :global(.btn),
  .v2actions .menu > :global(.btn) {
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  .v2actions > :global(button.primary) {
    background: var(--primary);
    color: var(--primary-fg);
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.1);
  }
  .v2actions > :global(button.primary .kbd) {
    background: var(--bg-band-raised);
    color: var(--text-on-band-muted);
  }
  .wealth.v2 .box {
    padding: 0 var(--space-4) var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  .wealth.v2 .mid {
    gap: var(--space-3);
  }
  .wealth.v2 .itabs {
    gap: 0;
    margin: 0;
    min-height: 46px;
    border-bottom: none;
  }
  .wealth.v2 .itabs [role='tab'] {
    height: 26px;
    margin: 0;
    padding: 0 10px;
    border: none;
    border-radius: 7px;
    color: var(--text-secondary);
    font-size: 12.5px;
  }
  .wealth.v2 .itrack {
    display: inline-flex;
    padding: 2px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .wealth.v2 .itabs [role='tab'].active {
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--ring-surface);
  }
  .wealth.v2 .i-since {
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  /* ⋯ menu: a raised surface, 32px items, focus = fill + slight scale. */
  .wealth.v2 .menu-pop {
    padding: var(--space-1);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface), var(--shadow-pop);
  }
  .wealth.v2 .menu-pop button {
    height: 32px;
    padding: 0 10px;
    border-radius: 7px;
    color: var(--text-primary);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .wealth.v2 .menu-pop button:hover {
    background: var(--bg-sunken);
  }
  .wealth.v2 .menu-pop button:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  .wealth.v2 .menu-pop button :global(svg) {
    color: var(--text-secondary);
  }
  .v2foot {
    display: flex;
    align-items: center;
    gap: 14px;
    flex-wrap: wrap;
    padding: 0 var(--space-1);
    font-size: 11.5px;
    color: var(--text-muted);
  }
  .vstate {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .vdot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--up);
  }
  .vdot.warn {
    background: var(--otw-amber);
  }
  .vhints {
    margin-left: auto;
  }
  @media (prefers-reduced-motion: reduce) {
    .v2actions .cur-select:is(:focus-within, :has(:global(.trigger[aria-expanded='true']))),
    .v2actions > :global(:is(.btn, .rem-icon, button.primary):focus-visible),
    .v2actions .menu > :global(.btn:focus-visible) {
      scale: none;
    }
  }
  @media (max-width: 767px) {
    .wealth.v2 {
      padding: var(--space-3) var(--space-3) 80px;
    }
    .vseg {
      margin-left: 0;
    }
    .v2actions {
      margin-left: 0;
    }
    .vhints {
      display: none;
    }
  }
</style>
