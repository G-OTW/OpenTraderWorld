<script>
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  // Trading Journal module shell. Left sidebar = sub-views (Breakdown, Trades,
  // Strategies, Templates) + a category selector that scopes Breakdown and Trades.
  // The right pane swaps in the active view. Categories are renamable folders; the
  // default category is protected from deletion.
  import { onMount } from 'svelte';
  import { journalApi, CURRENCIES } from '$lib/modules/journal/api.js';
  import Breakdown from '$lib/modules/journal/Breakdown.svelte';
  import Analytics from '$lib/modules/journal/Analytics.svelte';
  import TagsAdmin from '$lib/modules/journal/TagsAdmin.svelte';
  import CalendarView from '$lib/modules/journal/CalendarView.svelte';
  import DayReport from '$lib/modules/journal/DayReport.svelte';
  import Trades from '$lib/modules/journal/Trades.svelte';
  import Strategies from '$lib/modules/journal/Strategies.svelte';
  import Templates from '$lib/modules/journal/Templates.svelte';
  import FeesSchedules from '$lib/modules/journal/FeesSchedules.svelte';
  import PendingTasks from '$lib/modules/journal/PendingTasks.svelte';
  import ImportView from '$lib/modules/journal/ImportView.svelte';
  import Lab from '$lib/modules/journal/Lab.svelte';
  import { resolveView } from '$lib/modules/journal/lab.js';
  import InsightsButton from '$lib/insights/InsightsButton.svelte';
  import { parseScenario } from '$lib/insights/insights.js';
  import ExportModal from '$lib/modules/journal/ExportModal.svelte';
  import RoutinesModal from '$lib/modules/journal/RoutinesModal.svelte';
  import MindsetModal from '$lib/modules/journal/MindsetModal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import QuickReminderButton from '$lib/modules/remindme/QuickReminderButton.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import '$lib/modules/journal/journal-v2.css';

  // breakdown | analytics | calendar | trades | lab | strategies | tags | templates | fees | import | pending
  let view = $state('breakdown');
  let mobileSectionsOpen = $state(false);
  // Set when navigating from a calendar cell → pins the Trades list to that 'YYYY-MM-DD',
  // and doubles as the way back: the calendar reopens on that day's month.
  let tradesInitialDay = $state('');
  let calendarInitialDay = $state('');
  // The day report opened from a calendar cell ('YYYY-MM-DD'). `tradesFromDay`: the
  // Trades list was opened from that report, so its back button returns there.
  let reportDay = $state('');
  let tradesFromDay = $state(false);
  // '' = all categories (only meaningful for breakdown/trades).
  let categoryId = $state('');

  // ── UI preferences (a user preference, kept in the database) ──
  // The active view + category scope survive a refresh, like the news feed.
  const PREFS_KEY = 'otw.journal.prefs.v1';
  const NAV_IDS = [
    'breakdown',
    'analytics',
    'calendar',
    'trades',
    'lab',
    'strategies',
    'tags',
    'templates',
    'fees',
    'import',
    'pending'
  ];
  let prefsLoaded = $state(false);
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the scope is never echoed back as a write.
  let stored = '';

  /** The stored view (resolved, or null) and category ('' = all, or null). */
  function readPrefs(p = getPref(PREFS_KEY, {})) {
    p = p && typeof p === 'object' ? p : {};
    return {
      nav: resolveView(p.view, NAV_IDS),
      cat: typeof p.categoryId === 'string' ? p.categoryId : null
    };
  }
  function showView(nav) {
    if (!nav) return;
    view = nav.view;
    if (nav.tab) labTab = nav.tab;
  }

  // The stored scope may arrive from the server after the page restored it. It only
  // arrives when nothing was written here first (a local write wins), so it applies as is.
  // Before the restore has run, the restore reads it itself.
  $effect(() =>
    onPref(PREFS_KEY, (p) => {
      if (!prefsLoaded) return;
      const { nav, cat } = readPrefs(p);
      showView(nav);
      if (cat === '' || (cat && categories.some((c) => c.id === cat))) categoryId = cat;
      stored = JSON.stringify({ view, categoryId });
    })
  );

  $effect(() => {
    // The day report is reached from a calendar cell, so a refresh reopens the calendar.
    const snapshot = { view: view === 'day' ? 'calendar' : view, categoryId };
    if (!prefsLoaded) return;
    const json = JSON.stringify(snapshot);
    if (json === stored) return;
    stored = json;
    setPref(PREFS_KEY, snapshot);
  });

  // ── Modal-based confirm/prompt (replaces native confirm()/prompt()) ──
  let confirmOpen = $state(false);
  let confirmTitle = $state('');
  let confirmMessage = $state('');
  let confirmDanger = $state(false);
  let onConfirmYes = $state(() => {});
  function askConfirm({ title, message, danger = false }, onyes) {
    confirmTitle = title;
    confirmMessage = message;
    confirmDanger = danger;
    onConfirmYes = onyes;
    confirmOpen = true;
  }

  let promptOpen = $state(false);
  let promptTitle = $state('');
  let promptFields = $state([]);
  let onPromptConfirm = $state(() => {});
  function askPrompt({ title, fields }, onconfirm) {
    promptTitle = title;
    promptFields = fields;
    onPromptConfirm = onconfirm;
    promptOpen = true;
  }

  let categories = $state([]);
  let strategies = $state([]);
  let templates = $state([]);
  let feeSchedules = $state([]);
  let settings = $state({ display_currency: 'USD' });
  let tags = $state([]);
  let pendingCount = $state(0);
  // Autocomplete pools for the breakdown filter bar (tickers/signals).
  let suggestions = $state({ tickers: [], exchanges: [], signals: [] });

  // Open the broker import on arrival (a background pull's notification links here).
  let openBroker = $state(false);

  // Trades picked in the exit lab and the lab's open tab, kept here so leaving and coming
  // back keeps them. null = not picked yet. `labInitial` = a scenario handed over by a
  // strategy's report card, which the lab opens with its parameters filled.
  let exitSelection = $state(null);
  let labTab = $state('exits');
  let labInitial = $state(null);
  function openLab(scenario) {
    labInitial = scenario;
    labTab = scenario.kind;
    view = 'lab';
  }

  // Bump to force child views to re-fetch after a trade/capital change.
  let dataVersion = $state(0);

  // Until the stored category is restored, `categoryId` is '' (all): nothing is marked as
  // picked and no figure is asked for, or the page would open on every category's.
  let ready = $state(false);
  onMount(() => {
    loadAll().finally(() => (ready = true));
  });

  async function loadAll() {
    const defaultView = view;
    showView(readPrefs().nav);
    const restoredView = view;
    // A link from elsewhere (the Automator's Jobs tab) names the view to open on.
    const params = new URLSearchParams(location.search);
    // `view=exits` is the exit lab's old address: it opens the lab on its Exits tab.
    const asked = resolveView(params.get('view'), NAV_IDS);
    if (asked) {
      view = asked.view;
      if (asked.tab) labTab = asked.tab;
    }
    // A finished background broker pull links here with the journal it filled.
    const brokerBook = params.get('broker');
    [categories, strategies, templates, feeSchedules, settings, suggestions, tags] =
      await Promise.all([
        journalApi.listCategories(),
        journalApi.listStrategies(),
        journalApi.listTemplates(),
        journalApi.listFeeSchedules(),
        journalApi.getSettings(),
        journalApi.suggestions(),
        journalApi.listTags()
      ]);
    // Read again: the server's copy may have replaced the browser's while the lists loaded.
    const { nav, cat: lastCat } = readPrefs(); // lastCat: null | '' (all) | id
    if (!asked && view === restoredView) showView(nav);
    // Restore the persisted scope: '' = all categories; an id if it still exists;
    // otherwise fall back to the default (or first) category.
    if (lastCat === '') {
      categoryId = '';
    } else if (lastCat && categories.some((c) => c.id === lastCat)) {
      categoryId = lastCat;
    } else {
      const def = categories.find((c) => c.is_default) ?? categories[0];
      categoryId = def?.id ?? '';
    }
    // What the preference holds once resolved: not written back. A view asked by the URL
    // (below or above) differs from it, so it is saved as the new choice.
    stored = JSON.stringify({ view: nav ? nav.view : defaultView, categoryId });
    // "Open in lab" from the insights page: the scenario prefilled, in the category it read.
    const handed = parseScenario(params.get('scenario') ?? '');
    if (handed) {
      const cat = params.get('category');
      if (cat && categories.some((c) => c.id === cat)) categoryId = cat;
      openLab(handed);
      history.replaceState(history.state, '', location.pathname);
    }
    // The Mindset check-in links its day here (`?day=YYYY-MM-DD`): that day's report.
    const linkedDay = params.get('day');
    if (linkedDay && /^\d{4}-\d{2}-\d{2}$/.test(linkedDay)) {
      reportDay = linkedDay;
      view = 'day';
      history.replaceState(history.state, '', location.pathname);
    }
    if (brokerBook != null) {
      if (categories.some((c) => c.id === brokerBook)) categoryId = brokerBook;
      view = 'import';
      openBroker = true;
      history.replaceState(history.state, '', location.pathname);
    }
    prefsLoaded = true; // enable persistence now that restore is complete
    refreshPendingCount();
  }

  async function refreshPendingCount() {
    try {
      const [fx, held] = await Promise.all([
        journalApi.fxPending(),
        journalApi.brokerConflicts('').catch(() => [])
      ]);
      pendingCount = fx.length + held.length;
    } catch {
      pendingCount = 0;
    }
  }

  async function reloadCategories() {
    categories = await journalApi.listCategories();
  }
  async function reloadStrategies() {
    strategies = await journalApi.listStrategies();
  }
  async function reloadTemplates() {
    templates = await journalApi.listTemplates();
  }
  async function reloadTags() {
    tags = await journalApi.listTags();
  }
  async function reloadFeesSettings() {
    [feeSchedules, settings] = await Promise.all([
      journalApi.listFeeSchedules(),
      journalApi.getSettings()
    ]);
  }

  // ── Category management ──
  let addingCategory = $state(false);
  let newCatName = $state('');

  async function createCategory() {
    const name = newCatName.trim();
    if (!name) return;
    const cat = await journalApi.addCategory(name);
    newCatName = '';
    addingCategory = false;
    await reloadCategories();
    categoryId = cat.id;
  }

  // Name and colour are edited together, in the category's own modal — same as
  // everywhere else a coloured thing is edited.
  function editCategory(c) {
    askPrompt(
      {
        title: $t('journal.page.editCategory.title'),
        fields: [
          { key: 'name', label: $t('journal.page.renameCategory.label'), value: c.name, required: true },
          { key: 'color', label: $t('journal.page.categories.color'), type: 'color', value: c.color ?? '' }
        ]
      },
      async ({ name, color }) => {
        const trimmed = name.trim();
        if (!trimmed) return;
        if (trimmed === c.name && (color ?? '') === (c.color ?? '')) return;
        // '' clears the colour: the patch COALESCEs, so null would mean "keep".
        await journalApi.updateCategory(c.id, { name: trimmed, color: color || '' });
        await reloadCategories();
      }
    );
  }

  function deleteCategory(c) {
    if (c.is_default) return;
    askConfirm(
      {
        title: $t('journal.page.deleteCategory.title'),
        message: $t('journal.page.deleteCategory.message', { name: c.name }),
        danger: true
      },
      async () => {
        await journalApi.deleteCategory(c.id);
        await reloadCategories();
        if (categoryId === c.id) {
          const def = categories.find((x) => x.is_default) ?? categories[0];
          categoryId = def?.id ?? '';
        }
      }
    );
  }

  // ── Category drag-reordering ──
  // HTML5 DnD: on drop, splice the dragged category to the target slot and persist
  // each affected category's new integer position.
  let dragId = $state(null);
  let dragOverId = $state(null);

  function onDragStart(e, c) {
    dragId = c.id;
    e.dataTransfer.effectAllowed = 'move';
  }
  function onDragOver(e, c) {
    e.preventDefault();
    dragOverId = c.id;
  }
  function onDragEnd() {
    dragId = null;
    dragOverId = null;
  }
  async function onDrop(e, target) {
    e.preventDefault();
    const fromId = dragId;
    dragId = null;
    dragOverId = null;
    if (!fromId || fromId === target.id) return;

    const order = [...categories];
    const from = order.findIndex((c) => c.id === fromId);
    const to = order.findIndex((c) => c.id === target.id);
    if (from < 0 || to < 0) return;
    const [moved] = order.splice(from, 1);
    order.splice(to, 0, moved);

    // Reassign sequential positions and persist them.
    categories = order.map((c, i) => ({ ...c, position: i }));
    await Promise.all(
      categories.map((c) => journalApi.updateCategory(c.id, { position: c.position }))
    );
  }

  const nav = [
    { id: 'breakdown', labelKey: 'journal.page.nav.breakdown', icon: 'bar-chart' },
    { id: 'analytics', labelKey: 'journal.page.nav.analytics', icon: 'trending-up' },
    { id: 'calendar', labelKey: 'journal.page.nav.calendar', icon: 'calendar-days' },
    { id: 'trades', labelKey: 'journal.page.nav.trades', icon: 'receipt' },
    { id: 'lab', labelKey: 'journal.page.nav.lab', icon: 'flask' },
    { id: 'strategies', labelKey: 'journal.page.nav.strategies', icon: 'target' },
    { id: 'tags', labelKey: 'journal.page.nav.tags', icon: 'tag' },
    { id: 'templates', labelKey: 'journal.page.nav.templates', icon: 'layers' },
    { id: 'fees', labelKey: 'journal.page.nav.fees', icon: 'coins' },
    { id: 'import', labelKey: 'journal.page.nav.import', icon: 'download' },
    { id: 'pending', labelKey: 'journal.page.nav.pending', icon: 'check-square' }
  ];

  const scoped = $derived(
    view === 'breakdown' ||
      view === 'analytics' ||
      view === 'calendar' ||
      view === 'day' ||
      view === 'trades' ||
      view === 'lab'
  );
  // The day report sits under the calendar in the menu.
  const navView = $derived(view === 'day' ? 'calendar' : view);
  const title = $derived(nav.find((n) => n.id === navView)?.labelKey);
  const currentCat = $derived(categories.find((c) => c.id === categoryId) ?? null);

  // Export dialog (trades CSV / weekly-monthly report).
  let exportOpen = $state(false);

  // Routines admin (calendar only): the daily habits painted on the month grid.
  // The counter is what tells the calendar to re-read them after an edit.
  let routinesOpen = $state(false);
  let routinesVersion = $state(0);
  // Mindset check-ins read on the calendar: a per-book preference the calendar follows.
  let mindsetOpen = $state(false);

  /** Switch the currency every figure is converted to; children re-fetch server-side. */
  async function setDisplayCurrency(v) {
    settings = await journalApi.updateSettings({ display_currency: v });
    dataVersion += 1;
  }
</script>


<div class="journal-module">
  <button class="mobile-selector" aria-expanded={mobileSectionsOpen} aria-controls="journal-sections"
    onclick={() => mobileSectionsOpen = !mobileSectionsOpen}>
    <span>{$t('mobile.sections')} · {$t(title)}</span><Icon name={mobileSectionsOpen ? 'chevron-up' : 'chevron-down'} size={16} />
  </button>
  <aside id="journal-sections" class="sidebar" class:mobile-open={mobileSectionsOpen}>
    <nav class="views">
      {#each nav as n}
        <button
          class="navitem"
          class:active={navView === n.id}
          onclick={() => {
            // Direct nav clears the click-through state: Trades opens unpinned, and the
            // calendar reopens on the month the user last browsed.
            if (n.id === 'trades') {
              tradesInitialDay = '';
              tradesFromDay = false;
            }
            if (n.id === 'calendar') calendarInitialDay = '';
            view = n.id;
            mobileSectionsOpen = false;
          }}
        >
          <span class="nicon"><Icon name={n.icon} size={16} strokeWidth={1.6} /></span>
          <span class="nlabel">{$t(n.labelKey)}</span>
          {#if n.id === 'pending' && pendingCount > 0}<span class="badge">{pendingCount}</span>{/if}
        </button>
      {/each}
      <!-- The day's other two stops, one click from any journal view. -->
      <a class="navitem daily" href="/routines">
        <span class="nicon"><Icon name="check-square" size={16} strokeWidth={1.6} /></span>
        <span class="nlabel">{$t('journal.routines.button')}</span>
      </a>
      <a class="navitem" href="/mindset">
        <span class="nicon"><Icon name="brain" size={16} strokeWidth={1.6} /></span>
        <span class="nlabel">{$t('journal.mindset.button')}</span>
      </a>
    </nav>

    {#if scoped}
      <div class="cat-section">
        <div class="cat-head">
          <span>{$t('journal.page.categories.title')}</span>
          <button class="add" title={$t('journal.page.categories.new')} onclick={() => (addingCategory = !addingCategory)}
            ><Icon name="plus" size={16} /></button
          >
        </div>
        {#if addingCategory}
          <form
            class="cat-add"
            onsubmit={(e) => {
              e.preventDefault();
              createCategory();
            }}
          >
            <!-- svelte-ignore a11y_autofocus -->
            <input placeholder={$t('journal.page.categories.namePlaceholder')} bind:value={newCatName} autofocus />
            <button type="submit" class="cat-create" disabled={!newCatName.trim()}>{$t('journal.page.categories.create')}</button>
          </form>
        {/if}
        <ul class="cat-list">
          <li class="all-row">
            <button class="cat" class:active={ready && categoryId === ''} onclick={() => (categoryId = '')}
              >{$t('journal.page.categories.all')}</button
            >
          </li>
          {#each categories as c, i (c.id)}
            <li
              class:dragging={dragId === c.id}
              class:dragover={dragOverId === c.id && dragId !== c.id}
              draggable="true"
              ondragstart={(e) => onDragStart(e, c)}
              ondragover={(e) => onDragOver(e, c)}
              ondragleave={() => (dragOverId = null)}
              ondrop={(e) => onDrop(e, c)}
              ondragend={onDragEnd}
            >
              <span class="handle" title={$t('journal.page.categories.dragToReorder')}>⠿</span>
              <span class="dot" style:background={c.color || 'var(--muted)'}></span>
              <button class="cat" class:active={categoryId === c.id} onclick={() => (categoryId = c.id)}>
                {c.name}
                {#if c.is_default}<span class="def">{$t('journal.page.categories.default')}</span>{/if}
              </button>
              <span class="cat-actions">
                <button class="mini" title={$t('journal.page.categories.rename')} onclick={() => editCategory(c)}><Icon name="pencil" size={14} /></button>
                {#if !c.is_default}
                  <button class="mini" title={$t('journal.fees.schedules.delete')} onclick={() => deleteCategory(c)}><Icon name="trash" size={14} /></button>
                {/if}
              </span>
              <!-- Touch has no HTML drag: the same drop handler, one slot at a time. -->
              <span class="mobile-move">
                <button class="mini" aria-label="{$t('dashboard.moveUp')}: {c.name}" title={$t('dashboard.moveUp')} disabled={i === 0}
                  onclick={() => { dragId = c.id; onDrop({ preventDefault() {} }, categories[i - 1]); }}><Icon name="chevron-up" size={14} /></button>
                <button class="mini" aria-label="{$t('dashboard.moveDown')}: {c.name}" title={$t('dashboard.moveDown')} disabled={i === categories.length - 1}
                  onclick={() => { dragId = c.id; onDrop({ preventDefault() {} }, categories[i + 1]); }}><Icon name="chevron-down" size={14} /></button>
              </span>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  </aside>

  <main class="content">
    <header class="content-head">
      <h1>
        {$t(title)}
        {#if scoped && ready}<span class="scope">· {currentCat ? currentCat.name : $t('journal.page.categories.all')}</span>{/if}
      </h1>
      <div class="head-actions">
        <!-- The breakdown, the calendar and the trades list are all money on screen, so
             the currency they are shown in belongs here rather than three views away in
             Fees & currency. Trades keep the currency they were entered in; this only
             changes what they are converted to. -->
        {#if scoped}
          <div class="cur-select">
            <span>{$t('journal.page.displayCurrency')}</span>
            <Dropdown
              value={settings.display_currency}
              onpick={setDisplayCurrency}
              ariaLabel={$t('journal.page.displayCurrency')}
              options={CURRENCIES.map((c) => ({ value: c.id, label: c.id }))}
            />
          </div>
        {/if}
        <!-- Both exports (trades CSV, periodic report) read the trade list, so the
             button only belongs on the views that show trades. -->
        {#if scoped && view !== 'lab'}
          <button class="btn" onclick={() => (exportOpen = true)}>
            <Icon name="download" size={15} />
            {$t('journal.export.button')}
          </button>
        {/if}
        <!-- Routines are a per-book habit painted on the calendar, so the button
             only belongs on that view and only once a category is picked. -->
        {#if scoped && view === 'calendar'}
          <button class="btn" onclick={() => (routinesOpen = true)}>
            <Icon name="check-square" size={15} />
            {$t('journal.routines.button')}
          </button>
          <button class="btn" onclick={() => (mindsetOpen = true)}>
            <Icon name="brain" size={15} />
            {$t('journal.mindset.button')}
          </button>
        {/if}
        <InsightsButton source={{ kind: 'journal', filters: categoryId ? { category_id: categoryId } : {} }} />
        <QuickReminderButton title={$t('journal.page.addReminder')} />
      </div>
    </header>

    <div class="content-body">
      {#if scoped && !ready}
        <Skeleton height="260px" />
      {:else if view === 'breakdown'}
        {#key dataVersion}
          <Breakdown
            {categoryId}
            category={currentCat}
            {strategies}
            {tags}
            {suggestions}
            displayCurrency={settings.display_currency}
            oncategoryChanged={reloadCategories}
          />
        {/key}
      {:else if view === 'analytics'}
        {#key dataVersion}
          <Analytics
            {categoryId}
            {strategies}
            {tags}
            {suggestions}
            displayCurrency={settings.display_currency}
          />
        {/key}
      {:else if view === 'calendar'}
        {#key dataVersion}
          <CalendarView
            {categoryId}
            {routinesVersion}
            displayCurrency={settings.display_currency}
            initialDay={calendarInitialDay}
            onviewday={(day) => {
              reportDay = day;
              view = 'day';
            }}
          />
        {/key}
      {:else if view === 'day'}
        {#key dataVersion}
          <DayReport
            bind:date={reportDay}
            {categoryId}
            {tags}
            displayCurrency={settings.display_currency}
            onback={() => {
              calendarInitialDay = reportDay;
              view = 'calendar';
              dataVersion += 1; // remount the calendar on that month
            }}
            ontrades={(day) => {
              tradesInitialDay = day;
              tradesFromDay = true;
              view = 'trades';
              dataVersion += 1; // remount Trades so it picks up the pinned day
            }}
          />
        {/key}
      {:else if view === 'trades'}
        {#key dataVersion}
          <Trades
            {categoryId}
            {categories}
            {strategies}
            {templates}
            {feeSchedules}
            {suggestions}
            {tags}
            onexits={() => {
              labTab = 'exits';
              view = 'lab';
            }}
            initialDay={tradesInitialDay}
            onback={tradesInitialDay
              ? () => {
                  if (tradesFromDay) {
                    // Back to the day report it was opened from, with any edit re-read.
                    reportDay = tradesInitialDay;
                    tradesInitialDay = '';
                    tradesFromDay = false;
                    view = 'day';
                    dataVersion += 1;
                    return;
                  }
                  calendarInitialDay = tradesInitialDay;
                  tradesInitialDay = '';
                  view = 'calendar';
                  dataVersion += 1; // remount the calendar on that month
                }
              : null}
            onchanged={async () => {
              dataVersion += 1;
              suggestions = await journalApi.suggestions();
            }}
          />
        {/key}
      {:else if view === 'lab'}
        <Lab
          {categoryId}
          {feeSchedules}
          bind:tab={labTab}
          bind:exitSelection
          initial={labInitial}
          ongofees={() => (view = 'fees')}
        />
      {:else if view === 'strategies'}
        <Strategies
          {categories}
          {strategies}
          oncategoriesChanged={reloadCategories}
          onstrategiesChanged={reloadStrategies}
          onopenlab={openLab}
        />
      {:else if view === 'tags'}
        <TagsAdmin {tags} ontagsChanged={reloadTags} />
      {:else if view === 'templates'}
        <Templates {templates} {feeSchedules} onchanged={reloadTemplates} />
      {:else if view === 'fees'}
        <FeesSchedules schedules={feeSchedules} {settings} onchanged={reloadFeesSettings} />
      {:else if view === 'import'}
        <ImportView
          bind:openBroker
          {categoryId}
          {categories}
          {templates}
          onchanged={async () => {
            dataVersion += 1; // imported trades must show up in Trades/Breakdown
            suggestions = await journalApi.suggestions();
          }}
        />
      {:else if view === 'pending'}
        <PendingTasks {categories} onchanged={refreshPendingCount} />
      {/if}
    </div>
  </main>
</div>

<ExportModal
  bind:open={exportOpen}
  categoryId={categoryId}
  categoryName={currentCat?.name ?? ''}
/>

<RoutinesModal
  bind:open={routinesOpen}
  categoryId={categoryId}
  categoryName={currentCat?.name ?? ''}
  onchanged={() => (routinesVersion += 1)}
/>

<MindsetModal bind:open={mindsetOpen} {categoryId} categoryName={currentCat?.name ?? ''} />

<ConfirmModal
  bind:open={confirmOpen}
  title={confirmTitle}
  message={confirmMessage}
  confirmLabel={$t('journal.fees.deleteModal.confirm')}
  danger={confirmDanger}
  onconfirm={onConfirmYes}
/>
<PromptModal
  bind:open={promptOpen}
  title={promptTitle}
  fields={promptFields}
  confirmLabel={$t('common.save')}
  onconfirm={onPromptConfirm}
/>

<style>
  .journal-module {
    display: grid;
    grid-template-columns: 260px 1fr;
    height: 100%;
    min-height: 0;
  }
  .sidebar {
    border-right: 0.5px solid var(--border);
    background: var(--surface);
    overflow-y: auto;
    min-height: 0;
    padding: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  /* The nav is fixed furniture: it never scrolls away, only the category list below
     it does (see .cat-list). */
  .views {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex-shrink: 0;
  }
  .navitem {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    min-height: 30px;
    background: transparent;
    border: none;
    border-left: var(--active-rule) solid transparent;
    color: var(--muted);
    text-align: left;
    padding: 6px 10px;
    border-radius: 0;
    cursor: pointer;
    font-size: var(--fs-body);
  }
  .navitem:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .navitem.active {
    background: var(--surface-2);
    border-left-color: var(--accent);
    color: var(--text);
    font-weight: var(--fw-medium);
  }
  /* Routines and Mindset leave the journal: links, set apart from the views. */
  a.navitem {
    text-decoration: none;
    box-sizing: border-box;
  }
  .navitem.daily {
    margin-top: var(--space-3);
  }
  /* Fixed icon box so every label starts on the same optical column. */
  .nicon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 16px;
    height: 16px;
    flex-shrink: 0;
    color: var(--faint);
  }
  .navitem:hover .nicon {
    color: var(--muted);
  }
  .navitem.active .nicon {
    color: var(--text-link);
  }
  .nlabel {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Counter pill: reads as a value, not as a label — mono, outlined, never filled. */
  .badge {
    margin-left: auto;
    flex-shrink: 0;
    min-width: 18px;
    padding: 1px 5px;
    border: var(--hairline) solid var(--border-control);
    color: var(--dim);
    font-size: var(--fs-metric-label);
    letter-spacing: 0.06em;
    text-align: center;
    font-family: var(--mono);
  }
  /* Takes the sidebar's leftover height so its list can scroll inside it. */
  .cat-section {
    border-top: 0.5px solid var(--border);
    padding-top: var(--space-3);
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .cat-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-shrink: 0;
    font-family: var(--mono);
    font-size: var(--fs-section);
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--dim);
    margin-bottom: var(--space-2);
  }
  .add {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-md);
  }
  .add:hover {
    color: var(--text);
  }
  /* The create form sits above the scroll area, not inside it. */
  .cat-add {
    flex-shrink: 0;
  }
  .cat-add input {
    width: 100%;
    margin-bottom: var(--space-2);
  }
  .cat-create {
    width: 100%;
    background: transparent;
    color: var(--text);
    border: var(--hairline) solid var(--border-control);
    border-radius: 0;
    padding: 6px var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    font-weight: var(--fw-medium);
    cursor: pointer;
    margin-bottom: var(--space-2);
  }
  .cat-create:hover {
    background: var(--surface-2);
  }
  .cat-create:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  /* Only the categories scroll — a long list can't push the nav off the panel.
     The scrollbar is thin and recessive (theme), so keep a little right padding:
     it must not sit on top of the row actions. */
  .cat-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    /* Floor rather than 0: on a short viewport the list keeps a few rows and the
       sidebar takes over the scrolling instead of collapsing it away. */
    min-height: 120px;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding-right: 2px;
  }
  .cat-list li {
    display: flex;
    align-items: center;
    gap: 2px;
    border-radius: 0;
    border-left: 1.5px solid transparent;
  }
  .cat-list li.dragging {
    opacity: 0.5;
  }
  .cat-list li.dragover {
    border-left-color: var(--accent);
    background: var(--surface-2);
  }
  .handle {
    cursor: grab;
    font-size: var(--text-base);
    padding: 0 2px;
    flex-shrink: 0;
    user-select: none;
  }
  .cat-list li:hover .handle {
    color: var(--muted);
  }
  .cat {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    border: none;
    color: var(--muted);
    text-align: left;
    padding: 6px var(--space-2);
    border-radius: 0;
    cursor: pointer;
    font-size: var(--fs-body);
  }
  .cat:hover {
    background: var(--surface-2);
  }
  .cat.active {
    color: var(--text);
    font-weight: var(--fw-medium);
  }
  /* Identity marker, not a control: the colour is set in the category's edit modal. */
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
    display: inline-block;
  }
  .def {
    font-family: var(--mono);
    font-size: 9px;
    letter-spacing: 0.08em;
    color: var(--faint);
    text-transform: uppercase;
  }
  .cat-actions {
    display: flex;
    opacity: 0;
  }
  .cat-list li:hover .cat-actions {
    opacity: 1;
  }
  .mini {
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
    padding: 2px var(--space-1);
  }
  .mini:hover {
    color: var(--text);
  }
  .content {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }
  .content-head {
    padding: var(--space-6) var(--space-6) 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .content-head h1 {
    font-size: var(--fs-page-title);
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
  }
  .scope {
    color: var(--dim);
    font-weight: var(--fw-normal);
    font-size: var(--fs-body);
  }
  .head-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .cur-select {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .cur-select :global(.dd) {
    text-transform: none;
    letter-spacing: normal;
    min-width: 84px;
  }
  .content-body {
    padding: var(--space-6) var(--space-6) var(--space-8);
  }
  .mobile-selector { display: none; }
  .mobile-move { display: none; }
  /* Narrower than the desktop baseline, the head actions wrap under the title instead of
     pushing the pane sideways (the rail still takes 260 px on a tablet). */
  @media (max-width: 1099px) {
    .content-head { flex-wrap: wrap; }
    .head-actions { flex-wrap: wrap; }
  }
  /* Touch: no hover to reveal the row actions and no HTML drag to reorder. */
  @media (max-width: 1099px) and (pointer: coarse) {
    .cat-actions { opacity: 1; }
    .mobile-move { display: flex; }
  }
  @media (max-width: 767px) {
    .cat-actions { opacity: 1; }
    .mobile-move { display: flex; }
    .handle { display: none; }
    .cat { min-height: 44px; min-width: 0; overflow-wrap: anywhere; }
    .def { white-space: nowrap; }
    .mini { min-width: 36px; min-height: 44px; display: inline-flex; align-items: center; justify-content: center; }
    .mini:disabled { opacity: 0.35; cursor: default; }
    .journal-module { display: flex; flex-direction: column; min-width: 0; }
    .mobile-selector { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); min-width: 0; min-height: 44px; padding: var(--space-2) var(--space-4); border: 0; border-bottom: var(--hairline) solid var(--border); background: var(--surface); color: var(--text); text-align: left; }
    .mobile-selector span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .sidebar { display: none; flex: 0 1 auto; max-height: min(55dvh, 460px); border-right: 0; border-bottom: var(--hairline) solid var(--border); }
    .sidebar.mobile-open { display: flex; }
    .navitem { min-height: 44px; }
    .content { flex: 1; min-width: 0; }
    .content-head { flex-wrap: wrap; padding: var(--space-4) var(--space-4) 0; }
    .head-actions { flex-wrap: wrap; }
    .content-body { min-width: 0; padding: var(--space-4) var(--space-4) calc(var(--space-8) + 64px); }
  }

  /* Design V2: the drag handle is a control, 3:1 at least. */
  :global(:root) .handle {
    color: var(--text-muted);
  }
</style>
