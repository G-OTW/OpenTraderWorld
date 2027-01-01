<script>
  import Icon from '$lib/ui/Icon.svelte';
  import { onMount, onDestroy } from 'svelte';
  import { newsApi } from '$lib/modules/news/api.js';
  import { settingsApi } from '$lib/settings/api.js';
  import FeedForm from '$lib/modules/news/FeedForm.svelte';
  import PickSelect from '$lib/modules/news/PickSelect.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import { copyLog } from '$lib/ui/copyLog.js';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import { relativeTime } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import '$lib/modules/news/news-v2.css';

  let feeds = $state([]); // sources of the selected dashboard
  let mobileSourcesOpen = $state(false);
  let quotas = $state({}); // feed id → request-quota usage (tracked API sources only)
  let items = $state([]);
  // Display timezone from Settings → Defaults ('' = browser-local fallback).
  let timezone = $state('');
  let sourceNames = $state([]);
  let sourceTypes = $state([]);

  // Dashboards
  let dashboards = $state([]);
  let selectedId = $state(''); // currently viewed dashboard
  const selected = $derived(dashboards.find((d) => d.id === selectedId) || null);
  const favorites = $derived(dashboards.filter((d) => d.favorite));
  let showDashMenu = $state(false);

  // Sidebar feed search — filters the left-hand feed list only, by name.
  // Independent from the news-item filters on the right.
  let feedQuery = $state('');
  let kindFilter = $state(''); // '' | 'api' | 'rss'
  let sortBy = $state('name'); // 'name' | 'count'
  let sortDir = $state(1); // 1 = ascending, -1 = reversed
  const filteredFeeds = $derived.by(() => {
    let out = feeds;
    const q = feedQuery.trim().toLowerCase();
    if (q) out = out.filter((f) => (f.name || '').toLowerCase().includes(q));
    if (kindFilter) out = out.filter((f) => f.kind === kindFilter);
    out = [...out].sort((a, b) => {
      const c =
        sortBy === 'count'
          ? (a.item_count || 0) - (b.item_count || 0)
          : (a.name || '').localeCompare(b.name || '', undefined, { sensitivity: 'base' });
      return c * sortDir;
    });
    return out;
  });

  let refreshingAll = $state(false);

  // Filters
  let q = $state('');
  let fSourceNames = $state([]); // multi-select; empty = all sources
  let fSourceType = $state('');
  let fSince = $state('');
  let fUntil = $state('');
  let advanced = $state(false);
  let showSourceMenu = $state(false);
  let viewMode = $state('full'); // 'full' | 'line' (compact: 2-line items)

  function toggleSource(name) {
    fSourceNames = fSourceNames.includes(name)
      ? fSourceNames.filter((n) => n !== name)
      : [...fSourceNames, name];
    applyFilters();
  }

  // ── UI preferences (a user preference, kept in the database) ──
  // Visual + filter state survives a page refresh. Dashboards/sources
  // themselves live in the DB; this is only the view configuration.
  const PREFS_KEY = 'otw.news.prefs.v1';
  let prefsLoaded = false; // gate the save effect until after we restore
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the view is never echoed back as a write.
  let stored = '';

  /** Applies the stored view and filters; returns the stored dashboard id ('' if none). */
  function loadPrefs(p = getPref(PREFS_KEY, {})) {
    p = p && typeof p === 'object' ? p : {};
    if (p.viewMode === 'full' || p.viewMode === 'line') viewMode = p.viewMode;
    if (typeof p.autoRefresh === 'boolean') autoRefresh = p.autoRefresh;
    if (typeof p.advanced === 'boolean') advanced = p.advanced;
    if (['', 'rss', 'api'].includes(p.kindFilter)) kindFilter = p.kindFilter;
    if (p.sortBy === 'name' || p.sortBy === 'count') sortBy = p.sortBy;
    if (p.sortDir === 1 || p.sortDir === -1) sortDir = p.sortDir;
    if (typeof p.q === 'string') q = p.q;
    if (typeof p.fSourceType === 'string') fSourceType = p.fSourceType;
    if (typeof p.fSince === 'string') fSince = p.fSince;
    if (typeof p.fUntil === 'string') fUntil = p.fUntil;
    if (Array.isArray(p.fSourceNames)) {
      const names = p.fSourceNames.filter((x) => typeof x === 'string');
      if (JSON.stringify(names) !== JSON.stringify(fSourceNames)) fSourceNames = names;
    }
    return typeof p.selectedId === 'string' ? p.selectedId : ''; // restored last-open dashboard
  }

  const prefsSnapshot = () => ({
    viewMode,
    autoRefresh,
    advanced,
    kindFilter,
    sortBy,
    sortDir,
    q,
    fSourceType,
    fSince,
    fUntil,
    fSourceNames: [...fSourceNames],
    selectedId
  });

  // The stored view may arrive from the server after the page restored it. It only
  // arrives when nothing was written here first (a local write wins), so it applies as is:
  // the filters, then the dashboard it names, and the items they select.
  $effect(() =>
    onPref(PREFS_KEY, (p) => {
      if (!prefsLoaded) return; // the restore in onMount reads it itself
      const before = JSON.stringify(prefsSnapshot());
      const id = loadPrefs(p);
      if (id && id !== selectedId && dashboards.some((d) => d.id === id)) selectedId = id;
      stored = JSON.stringify(prefsSnapshot());
      if (stored !== before) Promise.all([loadFeeds(), loadItems()]).catch(() => {});
    })
  );

  // Persist on any change once initial load is done. Reading each value here
  // registers it as a dependency of the effect.
  $effect(() => {
    const snapshot = prefsSnapshot();
    if (!prefsLoaded) return;
    const json = JSON.stringify(snapshot);
    if (json === stored) return;
    stored = json;
    setPref(PREFS_KEY, snapshot);
  });

  // Feed form modal. `feedKind` / `feedSaving` mirror the form (the V2 head tile and footer read
  // them); `feedForm` is the form instance whose save() the V2 footer calls.
  let showForm = $state(false);
  let editingFeed = $state(null);
  let feedKind = $state('rss');
  let feedSaving = $state(false);
  let feedForm = $state(null);

  // Live updates
  let liveCount = $state(0); // new items arrived since last load
  let es;

  // Periodic auto-refresh: while the tab is visible, reload the current
  // dashboard's items + sources every AUTO_REFRESH_MS. Paused when hidden (no
  // point polling a backgrounded tab) and skipped while a modal is open so it
  // doesn't fight with the user. Independent from the SSE "new items" pill.
  const AUTO_REFRESH_MS = 60_000;
  let autoRefresh = $state(true);
  let autoTimer;

  function modalOpen() {
    return showForm || promptOpen || confirmOpen;
  }
  async function autoTick() {
    if (!autoRefresh || document.hidden || modalOpen() || !selectedId) return;
    await Promise.all([loadItems(), loadFeeds()]);
  }

  // V2 shows skeletons until the first load settles (succeeded or not), then the real states.
  let booted = $state(false);
  onMount(async () => {
    try {
      const first = getPref(PREFS_KEY, {});
      const firstId = loadPrefs(first);
      // Load the configured display timezone (non-fatal if it fails).
      settingsApi
        .getDefaults()
        .then((d) => (timezone = d.default_timezone || ''))
        .catch(() => {});
      await loadDashboards();
      // The server's copy may have replaced the browser's while the list loaded.
      const latest = getPref(PREFS_KEY, {});
      const lastId = latest === first ? firstId : loadPrefs(latest);
      // Reopen the last-viewed dashboard if it still exists; otherwise fall back
      // to the default (or the first one).
      selectedId =
        (lastId && dashboards.some((d) => d.id === lastId) && lastId) ||
        (dashboards.find((d) => d.is_default) || dashboards[0])?.id ||
        '';
      // The restored view is what the preference holds: not written back.
      stored = JSON.stringify(prefsSnapshot());
      prefsLoaded = true; // enable persistence now that restore is complete
      await Promise.all([loadFeeds(), loadItems(), loadSources()]);
      es = newsApi.stream(() => {
        // A poll produced new items — show a "new items" pill; user clicks to load.
        liveCount += 1;
      });
      autoTimer = setInterval(autoTick, AUTO_REFRESH_MS);
    } finally {
      booted = true;
    }
  });
  onDestroy(() => {
    es?.close();
    clearInterval(autoTimer);
  });

  async function loadDashboards() {
    dashboards = await newsApi.listDashboards();
  }
  async function loadFeeds() {
    feeds = selectedId ? await newsApi.dashboardSources(selectedId) : [];
    // Quota usage rides along with every source refresh; non-fatal if it fails.
    newsApi
      .quotas()
      .then((q) => (quotas = q))
      .catch(() => {});
  }
  async function loadSources() {
    const s = await newsApi.sources();
    sourceNames = s.source_names;
    sourceTypes = s.source_types;
  }
  // Infinite scroll: 200 per page, keyset cursor on the last item's
  // (sort_key, id). `loadItems` (re)loads page 1; `loadMore` appends the next.
  const PAGE = 200;
  let hasMore = $state(false);
  let loadingMore = $state(false);

  // Svelte action: call `cb` whenever the node enters the viewport (rootMargin
  // pre-loads a bit before the user actually hits the bottom).
  function onVisible(node, cb) {
    const io = new IntersectionObserver(
      (entries) => entries[0]?.isIntersecting && cb(),
      { root: null, rootMargin: '400px' }
    );
    io.observe(node);
    return { destroy: () => io.disconnect() };
  }

  function baseFilter() {
    return {
      q,
      source_names: fSourceNames.join(','),
      source_type: fSourceType,
      dashboard_id: selectedId,
      since: fSince ? new Date(fSince).toISOString() : '',
      until: fUntil ? new Date(fUntil).toISOString() : '',
      limit: PAGE
    };
  }
  async function loadItems() {
    const page = await newsApi.listItems(baseFilter());
    items = page;
    hasMore = page.length === PAGE;
    liveCount = 0;
  }
  async function loadMore() {
    if (loadingMore || !hasMore || items.length === 0) return;
    loadingMore = true;
    try {
      const last = items[items.length - 1];
      const page = await newsApi.listItems({
        ...baseFilter(),
        before_key: last.sort_key,
        before_id: last.id
      });
      items = [...items, ...page];
      hasMore = page.length === PAGE;
    } finally {
      loadingMore = false;
    }
  }

  // ── Dashboard actions ──
  async function selectDashboard(id) {
    selectedId = id;
    showDashMenu = false;
    await Promise.all([loadFeeds(), loadItems()]);
  }
  // Prompt + confirm dialogs (replace native prompt()/confirm()).
  let promptOpen = $state(false);
  let promptTitle = $state('');
  let promptFields = $state([]);
  let promptConfirmLabel = $state('OK');
  let onPromptConfirm = $state(() => {});

  let confirmOpen = $state(false);
  let confirmTitle = $state('');
  let confirmMessage = $state('');
  let confirmLabel = $state('OK');
  let confirmDanger = $state(false);
  let onConfirmYes = $state(() => {});

  function askPrompt({ title, label, value = '', placeholder = '', confirmLabel: cl = 'OK' }, onconfirm) {
    promptTitle = title;
    promptFields = [{ key: 'name', label, value, placeholder, required: true }];
    promptConfirmLabel = cl;
    onPromptConfirm = onconfirm;
    promptOpen = true;
  }
  function askConfirm({ title, message, confirmLabel: cl = 'OK', danger = false }, onyes) {
    confirmTitle = title;
    confirmMessage = message;
    confirmLabel = cl;
    confirmDanger = danger;
    onConfirmYes = onyes;
    confirmOpen = true;
  }

  function newDashboard() {
    askPrompt(
      {
        title: $t('news.dashboard.newTitle'),
        label: $t('news.dashboard.nameLabel'),
        placeholder: $t('news.dashboard.namePlaceholder'),
        confirmLabel: $t('news.dashboard.create')
      },
      async ({ name }) => {
        const d = await newsApi.createDashboard(name.trim());
        await loadDashboards();
        await selectDashboard(d.id);
      }
    );
  }
  async function toggleStarted(d) {
    await newsApi.updateDashboard(d.id, { started: !d.started });
    await loadDashboards();
  }
  async function toggleFavorite(d) {
    await newsApi.updateDashboard(d.id, { favorite: !d.favorite });
    await loadDashboards();
  }
  async function makeDefault(d) {
    await newsApi.setDefaultDashboard(d.id);
    await loadDashboards();
  }

  // ── Favourite-strip drag & drop ──
  // `position` is a plain i32 server-side, so a drop renumbers the whole list
  // 0..n-1 and patches only the rows whose index actually moved.
  let dragId = $state(null);
  let dropId = $state(null);

  function onDragStart(e, d) {
    dragId = d.id;
    e.dataTransfer.effectAllowed = 'move';
  }
  function onDragOver(e, d) {
    if (!dragId || dragId === d.id) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    dropId = d.id;
  }
  function onDragEnd() {
    dragId = null;
    dropId = null;
  }
  async function onDrop(e, target) {
    e.preventDefault();
    const from = dragId;
    dragId = null;
    dropId = null;
    if (!from || from === target.id) return;

    const list = [...dashboards];
    const fromIdx = list.findIndex((d) => d.id === from);
    const toIdx = list.findIndex((d) => d.id === target.id);
    if (fromIdx < 0 || toIdx < 0) return;
    const [moved] = list.splice(fromIdx, 1);
    list.splice(toIdx, 0, moved);
    dashboards = list.map((d, i) => ({ ...d, position: i })); // optimistic

    const changed = list.map((d, i) => ({ d, i })).filter(({ d, i }) => d.position !== i);
    try {
      await Promise.all(changed.map(({ d, i }) => newsApi.updateDashboard(d.id, { position: i })));
    } finally {
      await loadDashboards();
    }
  }
  function renameDashboard(d) {
    askPrompt(
      {
        title: $t('news.dashboard.renameTitle'),
        label: $t('news.dashboard.nameLabel'),
        value: d.name,
        confirmLabel: $t('news.dashboard.rename')
      },
      async ({ name }) => {
        const nm = name.trim();
        if (!nm || nm === d.name) return;
        await newsApi.updateDashboard(d.id, { name: nm });
        await loadDashboards();
      }
    );
  }
  function removeDashboard(d) {
    askConfirm(
      {
        title: $t('news.dashboard.deleteTitle'),
        message: $t('news.dashboard.deleteMessage', { name: d.name }),
        confirmLabel: $t('news.dashboard.delete'),
        danger: true
      },
      async () => {
        await newsApi.deleteDashboard(d.id);
        await loadDashboards();
        if (selectedId === d.id) {
          selectedId = (dashboards.find((x) => x.is_default) || dashboards[0])?.id || '';
          await Promise.all([loadFeeds(), loadItems()]);
        }
      }
    );
  }
  async function refreshDashboard() {
    if (!selectedId) return;
    refreshingAll = true;
    try {
      await newsApi.refreshDashboard(selectedId);
      await Promise.all([loadItems(), loadFeeds(), loadSources()]);
    } finally {
      refreshingAll = false;
    }
  }

  function applyFilters() {
    loadItems();
  }
  function clearFilters() {
    q = fSourceType = fSince = fUntil = '';
    fSourceNames = [];
    loadItems();
  }

  // ── Feed actions ──
  function newFeed() {
    editingFeed = null;
    feedKind = 'rss';
    feedSaving = false;
    showForm = true;
  }
  function editFeed(f) {
    editingFeed = f;
    feedKind = f.kind || 'rss';
    feedSaving = false;
    showForm = true;
  }
  async function onSaved() {
    showForm = false;
    await Promise.all([loadFeeds(), loadSources(), loadDashboards()]);
  }
  async function refresh(f) {
    f._refreshing = true;
    feeds = [...feeds];
    try {
      await newsApi.refreshFeed(f.id);
      await Promise.all([loadItems(), loadFeeds(), loadSources()]);
    } finally {
      f._refreshing = false;
      feeds = [...feeds];
    }
  }
  // Remove a source from the current dashboard. If it lives in no other
  // dashboard, offer to delete it (and its items) entirely.
  function removeFeed(f) {
    if (!selectedId) return;
    askConfirm(
      {
        title: $t('news.feed.removeTitle'),
        message: $t('news.feed.removeMessage', { name: f.name || $t('news.feed.unnamed') }),
        confirmLabel: $t('news.feed.remove'),
        danger: true
      },
      async () => {
        await newsApi.removeDashboardSource(selectedId, f.id);
        await Promise.all([loadFeeds(), loadItems(), loadDashboards()]);
      }
    );
  }

  function fmtDate(s) {
    if (!s) return '';
    const d = new Date(s);
    // Render in the timezone configured in Settings → Defaults; fall back to the
    // browser's own zone if none is set or it's invalid.
    const opts = { dateStyle: 'medium', timeStyle: 'short' };
    if (timezone) opts.timeZone = timezone;
    try {
      return d.toLocaleString(undefined, opts);
    } catch {
      // Bad/unknown timezone string — degrade to browser-local.
      return d.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
    }
  }
  // Errors about the response shape (bad JSON / items_path / RSS) are tagged
  // "format:" by the backend. Hide those until the feed has actually fetched
  // something at least once — they're just config-in-progress noise before
  // then. Hard errors (network, HTTP) are never tagged and always show.
  // The "format:" marker is internal; strip it from whatever we display.
  function displayError(f) {
    const e = f.last_error;
    if (!e) return '';
    const isFormat = e.startsWith('format:');
    if (isFormat && !f.last_fetched_at) return '';
    return isFormat ? e.slice('format:'.length).trim() : e;
  }

  // Compact relative time, e.g. "3m ago". relativeTime() returns an i18n key plus its
  // params rather than text, so the shared helper stays free of translations.
  // The one call site is guarded by {:else if f.last_success_at}, so `s` is never null.
  function timeSince(s) {
    const r = relativeTime(s);
    return $t(r.key, r.params);
  }
  // Items carry no colour of their own: the dot comes from the source they were
  // fetched by, which is always one of the current dashboard's sources.
  const colorByFeed = $derived(new Map(feeds.map((f) => [f.id, f.color])));
  function feedColor(id) {
    return colorByFeed.get(id) || '';
  }

  function host(url) {
    try {
      return new URL(url).hostname.replace(/^www\./, '');
    } catch {
      return '';
    }
  }

  // Request-quota display for tracked API sources: fill percent (null = unlimited,
  // no bar to fill) and a "used / max · period" label.
  function quotaPct(q) {
    if (q.max_requests == null) return null;
    return Math.min(100, Math.round((q.used / Math.max(q.max_requests, 1)) * 100));
  }
  function quotaLabel(q) {
    const per = $t(`common.period.${q.period}`);
    const max = q.max_requests == null ? '∞' : q.max_requests;
    return `${q.used} / ${max} · ${per}`;
  }
</script>

<div class="news-module">
  <button class="mobile-selector" aria-expanded={mobileSourcesOpen} aria-controls="news-sources"
    onclick={() => mobileSourcesOpen = !mobileSourcesOpen}>
    <span>{$t('news.sidebar.feeds')} · {selected?.name || $t('news.dashboard.none')}</span>
    <Icon name={mobileSourcesOpen ? 'chevron-up' : 'chevron-down'} size={16} />
  </button>
  <!-- Sidebar: feeds management -->
  <aside id="news-sources" class="sidebar" class:mobile-open={mobileSourcesOpen}>
    <div class="side-head">
      <!-- The sources of the open group, counted, with the main creation action. -->
      <span class="nw-st">{$t('news.sidebar.sources')}</span>
      <span class="nw-cnt">{feeds.length}</span>
      <button class="nw-add" onclick={newFeed} title={$t('news.sidebar.addSource')}>
        <Icon name="plus" size={13} />{$t('news.feed.addSource')}
      </button>
    </div>

    <!-- All dashboards: dropdown with status + per-dashboard controls. -->
    <div class="dash-picker" use:clickOutside={() => (showDashMenu = false)}>
      <button class="dash-current" title={selected?.name || ''} onclick={() => (showDashMenu = !showDashMenu)}>
        <span class="dot" class:on={selected?.started}></span>
        <span class="dash-name">{selected?.name || $t('news.dashboard.none')}</span>
        <span class="caret"><Icon name="chevron-down" size={12} /></span>
      </button>
      {#if selected}
        <button
          class="play"
          class:on={selected.started}
          onclick={() => toggleStarted(selected)}
          title={selected.started ? $t('news.dashboard.stopPolling') : $t('news.dashboard.startPolling')}
        ><Icon name={selected.started ? 'pause' : 'play'} size={13} /></button>
      {/if}
      {#if showDashMenu}
        <div class="dash-menu">
          {#each dashboards as d (d.id)}
            <div class="dash-row" class:active={d.id === selectedId}>
              <button class="dash-pick" title={d.name} onclick={() => selectDashboard(d.id)}>
                <span class="dot" class:on={d.started}></span>
                <span class="dash-name">{d.name}</span>
                {#if d.is_default}<span class="badge">{$t('news.dashboard.default')}</span>{/if}
                <span class="count">{d.source_count}</span>
              </button>
              <div class="dash-row-actions">
                <button onclick={() => toggleStarted(d)} title={d.started ? $t('news.dashboard.stop') : $t('news.dashboard.start')}><Icon name={d.started ? 'pause' : 'play'} size={13} /></button>
                <button onclick={() => toggleFavorite(d)} title={d.favorite ? $t('news.dashboard.unfavorite') : $t('news.dashboard.favorite')}><span class:fav={d.favorite}><Icon name="star" size={13} /></span></button>
                <button onclick={() => makeDefault(d)} disabled={d.is_default} title={$t('news.dashboard.setDefault')}><Icon name="home" size={13} /></button>
                <button onclick={() => renameDashboard(d)} title={$t('news.dashboard.rename')}><Icon name="pencil" size={14} /></button>
                <button onclick={() => removeDashboard(d)} title={$t('news.dashboard.deleteTitle')}><Icon name="trash" size={14} /></button>
              </div>
            </div>
          {/each}
          <button class="dash-new" onclick={newDashboard}><Icon name="plus" size={13} /> {$t('news.dashboard.newDashboard')}</button>
        </div>
      {/if}
    </div>

    <div class="feed-search solo-field">
      <Icon name="search" size={13} />
      <input placeholder={$t('news.sidebar.filterFeeds')} aria-label={$t('news.sidebar.filterFeeds')} bind:value={feedQuery} />
      {#if feedQuery}
        <button class="clear-feed-q" onclick={() => (feedQuery = '')} title={$t('common.clear')}><Icon name="x" size={13} /></button>
      {/if}
    </div>
    <div class="feed-controls">
      <!-- The type filter as a segmented track (Add source sits in the panel head). -->
      <div class="nw-seg" role="group" aria-label={$t('news.filters.type')}>
        {#each [['', $t('news.sidebar.all')], ['rss', 'RSS'], ['api', 'API']] as [v, label] (v)}
          <button class:on={kindFilter === v} aria-pressed={kindFilter === v} onclick={() => (kindFilter = v)}>{label}</button>
        {/each}
      </div>
      <div class="sort-controls">
        <PickSelect
          bind:value={sortBy}
          title={$t('news.sidebar.sortBy')}
          options={[
            { value: 'name', label: $t('news.sidebar.sortName') },
            { value: 'count', label: $t('news.sidebar.sortItems') }
          ]}
        />
        <button
          class="dir"
          onclick={() => (sortDir = -sortDir)}
          aria-label={$t('news.sidebar.sortBy')}
          title={sortBy === 'count'
            ? sortDir === 1 ? $t('news.sidebar.fewestFirst') : $t('news.sidebar.mostFirst')
            : sortDir === 1 ? 'A–Z' : 'Z–A'}
        >
          {sortBy === 'count' ? (sortDir === 1 ? '↑' : '↓') : sortDir === 1 ? 'A→Z' : 'Z→A'}
        </button>
      </div>
    </div>
    <div class="feed-list">
      {#each filteredFeeds as f (f.id)}
        {@const err = displayError(f)}
        <div class="feed">
          <div class="feed-main">
            {#if f.color}<span class="src-dot" style:background={f.color}></span>{/if}
            <span class="kind {f.kind}"><Icon name={f.kind === 'rss' ? 'rss' : 'code'} size={10} strokeWidth={2.2} />{f.kind}</span>
            <span class="feed-name">{f.name || $t('news.feed.unnamed')}</span>
            <span class="item-count" title={$t('news.feed.itemCount', { count: f.item_count, s: f.item_count === 1 ? '' : 's' })}>{f.item_count}</span>
          </div>
          <!-- Deliberately not <ErrorText>: this is one of three mutually exclusive status
               lines on a feed row, truncated to fit. Giving every row in a 20-feed list
               role="alert" would make the sidebar shout on each render. -->
          {#if err}
            <div class="feed-error" title={$t('news.feed.errorTitle', { err })} use:copyLog={err}><Icon name="alert-triangle" size={12} /> <span class="nw-errtxt">{err}</span></div>
          {:else if f.last_success_at}
            <div class="feed-ok" title={$t('news.feed.updatedTitle', { date: fmtDate(f.last_success_at) })}><Icon name="check" size={12} /> {$t('news.feed.updatedAgo', { time: timeSince(f.last_success_at) })}</div>
          {:else}
            <div class="feed-pending">{$t('news.feed.neverFetched')}</div>
          {/if}
          {#if f.kind === 'api' && quotas[f.id]}
            {@const qta = quotas[f.id]}
            {@const pct = quotaPct(qta)}
            <div
              class="feed-quota"
              title={$t('news.feed.quotaTitle', { usage: quotaLabel(qta) })}
            >
              {#if pct != null}
                <div class="qbar">
                  <div class="qfill" class:warn={pct >= 70} class:over={pct >= 90} style:width="{pct}%"></div>
                </div>
              {/if}
              <span class="qtext">{qta.used} / {qta.max_requests == null ? '∞' : qta.max_requests}</span>
              <span class="qper">{$t(`common.period.${qta.period}`)}</span>
            </div>
          {/if}
          <div class="feed-actions">
            <button onclick={() => refresh(f)} disabled={f._refreshing} title={$t('news.feed.refreshNow')}><span class="nw-spin" class:on={f._refreshing}><Icon name="refresh-cw" size={13} /></span></button>
            <button onclick={() => editFeed(f)} title={$t('news.feed.edit')}><Icon name="pencil" size={14} /></button>
            <button onclick={() => removeFeed(f)} title={$t('news.feed.removeTitle')}><Icon name="trash" size={14} /></button>
          </div>
        </div>
      {/each}
      {#if !booted}
        <div class="nw-skel-src"><Skeleton rows={3} height="64px" gap="var(--space-2)" /></div>
      {:else if !selectedId}
        <EmptyState icon="news" description={$t('news.sidebar.noDashboard')} compact />
      {:else if feeds.length === 0}
        <EmptyState icon="rss" description={$t('news.sidebar.noSources')} compact />
      {:else if filteredFeeds.length === 0}
        <EmptyState icon="search" description={$t('news.sidebar.noFeedsMatch', { query: feedQuery })} compact />
      {/if}
    </div>
  </aside>

  <!-- Main: news items + filters -->
  <main class="workarea">
    <!-- Favorited dashboards: always-present strip above the filters. -->
    <!-- This strip is the page header: title, the favourite groups as tabs with the
         + at their end, then Auto-refresh and Refresh all on the right. -->
    <div class="fav-strip">
      <h1 class="nw-title">{$t('news.page.title')}</h1>
      <div class="fav-scroll" role="group" aria-label={$t('news.page.groups')}>
        {#each favorites as d (d.id)}
          <button
            class="fav-tag"
            class:active={d.id === selectedId}
            aria-current={d.id === selectedId ? 'true' : undefined}
            class:dragging={d.id === dragId}
            class:drop={d.id === dropId}
            draggable="true"
            ondragstart={(e) => onDragStart(e, d)}
            ondragover={(e) => onDragOver(e, d)}
            ondrop={(e) => onDrop(e, d)}
            ondragend={onDragEnd}
            onclick={() => selectDashboard(d.id)}
            title={d.started ? $t('news.dashboard.started') : $t('news.dashboard.stopped')}
          >
            <span class="dot" class:on={d.started}></span><span class="gn">{d.name}</span>
          </button>
        {/each}
        <button class="fav-add" onclick={newDashboard} title={$t('news.dashboard.newDashboard')} aria-label={$t('news.dashboard.newDashboard')}><Icon name="plus" size={14} /></button>
      </div>
      <!-- Touch alternative to dragging a favourite: move the open one by one place. It
           runs the same drop handler, so the order is saved exactly as a drag saves it. -->
      {#if selected?.favorite && favorites.length > 1}
        {@const at = favorites.findIndex((d) => d.id === selected.id)}
        <div class="fav-move">
          <button
            disabled={at <= 0}
            aria-label={`${$t('histviz.chart.panLeft')}: ${selected.name}`}
            onclick={() => { dragId = selected.id; onDrop({ preventDefault() {} }, favorites[at - 1]); }}
          ><Icon name="chevron-left" size={14} /> {$t('histviz.chart.panLeft')}</button>
          <button
            disabled={at >= favorites.length - 1}
            aria-label={`${$t('histviz.chart.panRight')}: ${selected.name}`}
            onclick={() => { dragId = selected.id; onDrop({ preventDefault() {} }, favorites[at + 1]); }}
          >{$t('histviz.chart.panRight')} <Icon name="chevron-right" size={14} /></button>
        </div>
      {/if}
      <span class="nw-hr">
        <label class="nw-auto" title={autoRefresh ? $t('news.filters.autoOnHint') : $t('news.filters.autoOffHint')}>
          <input type="checkbox" role="switch" class="nw-sw" bind:checked={autoRefresh} />
          {$t('news.page.autoRefresh')}
        </label>
        <button
          class="nw-btn"
          onclick={refreshDashboard}
          disabled={refreshingAll || !selectedId}
          title={$t('news.sidebar.refreshDashboard')}
        ><span class="nw-spin" class:on={refreshingAll}><Icon name="refresh-cw" size={14} /></span>{$t('news.page.refreshAll')}</button>
      </span>
    </div>

    <!-- One surface around both filter rows. -->
    <div class="filter-surface">
    <div class="filters">
      <label class="nw-search solo-field">
        <Icon name="search" size={14} />
        <input class="search" placeholder={$t('news.filters.searchPlaceholder')} aria-label={$t('news.filters.searchPlaceholder')} bind:value={q} onkeydown={(e) => e.key === 'Enter' && applyFilters()} />
        {#if q}
          <button class="nw-clr" onclick={() => { q = ''; applyFilters(); }} title={$t('common.clear')} aria-label={$t('common.clear')}><Icon name="x" size={13} /></button>
        {/if}
      </label>
      <div class="nw-fld">
        <span class="nw-lbl">{$t('news.filters.type')}</span>
        <PickSelect
          bind:value={fSourceType}
          onchange={applyFilters}
          title={$t('news.filters.allTypes')}
          options={[{ value: '', label: $t('news.filters.allTypes') }, ...sourceTypes.map((s) => ({ value: s, label: s }))]}
        />
      </div>

      <!-- Multi-select sources: checkboxes in a dropdown. -->
      <div class="src-picker nw-fld" use:clickOutside={() => (showSourceMenu = false)}>
        <span class="nw-lbl">{$t('news.filters.source')}</span>
        <button class="src-toggle" onclick={() => (showSourceMenu = !showSourceMenu)}>
          {fSourceNames.length === 0
            ? $t('news.filters.allSources')
            : fSourceNames.length === 1
              ? fSourceNames[0]
              : $t('news.filters.nSources', { count: fSourceNames.length })}
          <span class="caret"><Icon name="chevron-down" size={12} /></span>
        </button>
        {#if showSourceMenu}
          <div class="src-menu">
            {#if fSourceNames.length}
              <button class="src-clear" onclick={() => { fSourceNames = []; applyFilters(); }}>{$t('news.filters.clearSelection')}</button>
            {/if}
            {#each sourceNames as n}
              <label class="src-opt">
                <input type="checkbox" checked={fSourceNames.includes(n)} onchange={() => toggleSource(n)} />
                <span>{n}</span>
              </label>
            {/each}
            {#if sourceNames.length === 0}
              <p class="src-empty">{$t('news.filters.noSourcesYet')}</p>
            {/if}
          </div>
        {/if}
      </div>

      <button class="apply" onclick={applyFilters}><Icon name="filter" size={13} />{$t('news.filters.filter')}</button>
      <button class="link" onclick={() => (advanced = !advanced)}>{advanced ? $t('news.filters.simple') : $t('news.filters.advanced')}</button>
      {#if !advanced}
        <button class="link clear" onclick={clearFilters}>{$t('common.clear')}</button>
      {/if}
    </div>

    {#if advanced}
      <div class="filters adv">
        <label class="solo-field"><Icon name="calendar" size={13} />{$t('news.filters.from')} <input type="datetime-local" bind:value={fSince} onchange={applyFilters} /></label>
        <label class="solo-field">{$t('news.filters.to')} <input type="datetime-local" bind:value={fUntil} onchange={applyFilters} /></label>
        <button class="link clear" onclick={clearFilters}>{$t('common.clear')}</button>
      </div>
    {/if}
    </div>

    {#if liveCount > 0}
      <button class="live-pill" onclick={loadItems}><Icon name="arrow-up" size={12} /> {$t('news.filters.updatesClickToLoad', { count: liveCount, s: liveCount > 1 ? 's' : '' })}</button>
    {/if}

    <!-- Result line: count and order on the left, density next to the list it changes. -->
    <div class="nw-result">
      <span class="nw-rcount" class:nw-pending={!booted}>
        <span class="nw-rn">{items.length}{hasMore ? '+' : ''}</span>
        {items.length === 1 && !hasMore ? $t('news.list.resultOne') : $t('news.list.resultMany')} · {$t('news.list.newestFirst')}
      </span>
      <div class="nw-seg nw-density" role="group" aria-label={$t('news.list.density')}>
        <button class:on={viewMode === 'line'} aria-pressed={viewMode === 'line'} onclick={() => (viewMode = 'line')}>
          <Icon name="menu" size={13} />{$t('news.list.compact')}
        </button>
        <button class:on={viewMode === 'full'} aria-pressed={viewMode === 'full'} onclick={() => (viewMode = 'full')}>
          <Icon name="rows" size={13} />{$t('news.list.withSummary')}
        </button>
      </div>
    </div>

    <div class="items" class:line={viewMode === 'line'}>
      {#each items as it (it.id)}
        {@const rowLink = !!it.url}
        <!-- The whole row is the link to the article's website (new tab). -->
        <svelte:element
          this={rowLink ? 'a' : 'article'}
          class="item"
          href={rowLink ? it.url : undefined}
          target={rowLink ? '_blank' : undefined}
          rel={rowLink ? 'noreferrer noopener' : undefined}
          title={rowLink ? $t('news.list.opensSite') : undefined}
        >
          <div class="item-head">
            {#if feedColor(it.feed_id)}<span class="src-dot" style:background={feedColor(it.feed_id)}></span>{/if}
            <span class="src">{it.source_name}</span>
            <span class="type {it.source_type}">{it.source_type}</span>
            {#if rowLink}<span class="nw-go" aria-hidden="true">{$t('news.list.open')}<Icon name="external-link" size={12} /></span>{/if}
            <span class="when">{fmtDate(it.published_at) || fmtDate(it.fetched_at)}</span>
          </div>
          <span class="title">{it.title || $t('news.item.untitled')}</span>
          {#if viewMode === 'full'}
            {#if it.summary}<p class="summary">{it.summary}</p>{/if}
            {#if it.url}<span class="host">{host(it.url)}</span>{/if}
          {/if}
        </svelte:element>
      {/each}
      {#if !booted}
        <!-- First load: rows of the feed's shape, not a spinner. -->
        <div class="nw-skel">
          {#each [0, 1, 2, 3, 4, 5] as k (k)}
            <div class="nw-skel-row"><Skeleton height="12px" width="30%" /><Skeleton height="16px" width={k % 2 ? '58%' : '76%'} /></div>
          {/each}
        </div>
      {:else if items.length === 0}
        <!-- No result: what is missing and the one action that fixes it. -->
        {#if !selectedId}
          <EmptyState icon="news" title={$t('news.dashboard.none')} description={$t('news.sidebar.noDashboard')}>
            {#snippet action()}<button class="primary" onclick={newDashboard}><Icon name="plus" size={13} />{$t('news.dashboard.newDashboard')}</button>{/snippet}
          </EmptyState>
        {:else if feeds.length === 0}
          <EmptyState icon="rss" title={$t('news.item.noneMatch')} description={$t('news.sidebar.noSources')}>
            {#snippet action()}<button class="primary" onclick={newFeed}><Icon name="plus" size={13} />{$t('news.feed.addSource')}</button>{/snippet}
          </EmptyState>
        {:else}
          <EmptyState icon="search" title={$t('news.item.noneMatch')} description={$t('news.item.addAndRefreshHint')} />
        {/if}
      {:else if hasMore}
        <!-- Sentinel: when it scrolls into view, fetch the next page. -->
        <div class="sentinel" use:onVisible={loadMore}>
          {loadingMore ? $t('common.loading') : ''}
        </div>
      {:else}
        <p class="end">{$t('news.list.end')} · <span class="nw-rn">{items.length}</span> {items.length === 1 ? $t('news.list.articleOne') : $t('news.list.articleMany')}</p>
      {/if}
    </div>
  </main>
</div>

<!-- The shared modal shell, a type tile in the head, Cancel / Save feed in its footer. -->
{#snippet feedHead()}
  <div class="nw-mhead">
    <span class="nw-mic"><Icon name={feedKind === 'api' ? 'code' : 'rss'} size={16} /></span>
    <h3>{editingFeed ? $t('news.feed.editSource') : $t('news.feed.addSource')}</h3>
  </div>
{/snippet}
{#snippet feedFoot()}
  <button class="ghost nw-cancel" onclick={() => (showForm = false)}>{$t('common.cancel')}</button>
  <button class="primary" onclick={() => feedForm?.save()} disabled={feedSaving}>{feedSaving ? $t('common.saving') : $t('news.feedForm.saveFeed')}</button>
{/snippet}
<Modal
  bind:open={showForm}
  size="lg"
  shell
  head={feedHead}
  footer={feedFoot}
  title={editingFeed ? $t('news.feed.editSource') : $t('news.feed.addSource')}
>
  <FeedForm
    bind:this={feedForm}
    bind:kind={feedKind}
    bind:saving={feedSaving}
    feed={editingFeed}
    dashboardId={selectedId}
    onsaved={onSaved}
  />
</Modal>

<PromptModal
  bind:open={promptOpen}
  title={promptTitle}
  fields={promptFields}
  confirmLabel={promptConfirmLabel}
  onconfirm={(v) => onPromptConfirm(v)}
/>

<ConfirmModal
  bind:open={confirmOpen}
  title={confirmTitle}
  message={confirmMessage}
  confirmLabel={confirmLabel}
  danger={confirmDanger}
  onconfirm={() => onConfirmYes()}
/>

<style>
  .news-module {
    display: grid;
    grid-template-columns: 300px 1fr;
    height: 100%;
    min-height: 0;
  }
  .mobile-selector { display: none; }
  /* Wrappers (filter surface, search field, framed pickers), laid out by news-v2.css. */
  .filter-surface,
  .nw-search,
  .nw-fld:not(.src-picker) {
    display: contents;
  }
  /* Shown on phones and touch screens only, where dragging a tag is not dependable. */
  .fav-move { display: none; gap: 6px; flex: none; }
  .fav-move button { display: inline-flex; align-items: center; justify-content: center; gap: var(--space-1); flex: 1; min-height: 44px; padding: 0 var(--space-3); background: transparent; border: 0.5px solid var(--border-control); border-radius: var(--radius); color: var(--muted); font-size: var(--text-sm); cursor: pointer; }
  .fav-move button:disabled { opacity: 0.45; cursor: default; }
  @media (max-width: 767px), (pointer: coarse) and (max-width: 1099px) {
    .fav-strip { flex-wrap: wrap; }
    .fav-move { display: flex; flex: 1 1 100%; }
  }
  .sidebar {
    border-right: 1px solid var(--border);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .side-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--border);
    font-size: var(--text-xs);
    font-family: var(--mono);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--dim);
  }

  /* ── Dashboards ── */
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--red);
    flex-shrink: 0;
    display: inline-block;
  }
  .dot.on {
    background: var(--green);
  }
  /* Per-source identifying colour, on the sidebar row and on each of its items. */
  .src-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
    display: inline-block;
  }
  .fav-strip {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: var(--space-2) var(--space-4);
    border-bottom: 1px solid var(--border);
    background: var(--surface);
    flex-shrink: 0;
    min-width: 0;
  }
  /* The + stays pinned left; only the tags scroll, however many there are. */
  .fav-scroll {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    min-width: 0;
    flex: 1;
    scrollbar-width: thin;
  }
  .fav-add {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    background: transparent;
    border: 0.5px dashed var(--border-control);
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    padding: var(--space-1) var(--space-2);
  }
  .fav-add:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .fav-tag {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
    background: var(--bg);
    border: 0.5px solid var(--border-control);
    border-left: 1.5px solid transparent;
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-xs);
    padding: var(--space-1) 10px;
    white-space: nowrap;
    transition: background-color var(--dur-fast) var(--ease);
  }
  .fav-tag:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .fav-tag.active {
    border-left-color: var(--accent);
    color: var(--text);
    background: var(--surface-2);
  }
  .fav-tag.dragging {
    opacity: 0.4;
  }
  .fav-tag.drop {
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .dash-picker {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-2) 0;
  }
  .dash-current {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 6px var(--space-2);
    min-width: 0;
  }
  .dash-current .dash-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
    text-align: left;
  }
  .dash-current .caret {
    color: var(--muted);
  }
  .play {
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 6px 9px;
  }
  .play.on {
    color: var(--green);
    border-color: var(--green);
  }
  .play:hover {
    color: var(--text);
  }
  .play:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .dash-menu {
    position: absolute;
    top: 100%;
    left: var(--space-2);
    right: var(--space-2);
    z-index: var(--z-dropdown);
    margin-top: var(--space-1);
    background: var(--surface);
    border: 1px solid var(--border-control);
    border-radius: var(--radius);
    max-height: 60vh;
    overflow-y: auto;
    padding: var(--space-1);
  }
  .dash-row {
    display: flex;
    align-items: center;
    border-radius: var(--radius);
    border-left: 1.5px solid transparent;
  }
  .dash-row.active {
    background: var(--surface-2);
    border-left-color: var(--accent);
  }
  .dash-pick {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    border: none;
    color: var(--text);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 6px 6px;
    min-width: 0;
  }
  .dash-pick .dash-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .badge {
    font-size: 9px;
    font-family: var(--mono);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--faint);
  }
  .dash-pick .count {
    margin-left: auto;
    font-size: var(--text-xs);
    color: var(--muted);
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .dash-row-actions {
    display: flex;
    gap: 0;
    padding-right: var(--space-1);
  }
  .dash-row-actions button {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-xs);
    padding: 3px var(--space-1);
    border-radius: var(--radius);
  }
  .dash-row-actions button:hover:not(:disabled) {
    color: var(--text);
    background: var(--bg);
  }
  .dash-row-actions button:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .dash-new {
    width: 100%;
    text-align: left;
    background: transparent;
    border: none;
    border-top: 1px solid var(--border);
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    margin-top: var(--space-1);
    padding: var(--space-2) 6px var(--space-1);
  }
  .dash-new:hover {
    color: var(--text);
  }
  .feed-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-2) 0;
  }
  .sort-controls {
    display: flex;
    gap: 2px;
  }
  .dir {
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-xs);
    padding: 3px var(--space-2);
  }
  .dir:hover {
    color: var(--text);
  }
  .feed-search {
    position: relative;
    padding: var(--space-2) var(--space-2) 0;
  }
  .feed-search input {
    width: 100%;
  }
  .clear-feed-q {
    position: absolute;
    right: calc(var(--space-2) + 6px);
    top: calc(var(--space-2) + 6px);
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-xs);
    padding: 0;
  }
  .clear-feed-q:hover {
    color: var(--text);
  }
  .feed-list {
    overflow-y: auto;
    padding: var(--space-2);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .feed {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-2);
    background: var(--bg);
  }
  .feed.disabled {
    opacity: 0.55;
  }
  .feed-main {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .feed-name {
    color: var(--text);
    font-size: var(--text-base);
    font-weight: var(--fw-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item-count {
    margin-left: auto;
    flex-shrink: 0;
    font-size: var(--text-xs);
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    color: var(--muted);
    background: var(--surface-2);
    border-radius: var(--radius);
    padding: 0 6px;
    min-width: 18px;
    text-align: center;
  }
  .kind {
    font-size: var(--text-xs);
    text-transform: uppercase;
    padding: 1px 5px;
    border-radius: var(--radius);
    background: var(--surface-2);
    color: var(--muted);
  }
  /* Feed type is categorical identity, not status. The old raw hues were written for the
     dark-only app: as small uppercase text on --surface-2 they measured 2.2:1 (amber) and
     3.7:1 (blue) once the light theme existed. --amber-ink and --accent clear 4.5:1 in both. */
  .kind.rss {
    color: var(--amber-ink);
  }
  .kind.api {
    color: var(--muted);
  }
  .feed-error {
    color: var(--red);
    font-size: var(--text-xs);
    margin-top: var(--space-1);
  }
  .feed-ok {
    color: var(--muted);
    font-size: var(--text-xs);
    margin-top: var(--space-1);
  }
  .feed-pending {
    color: var(--muted);
    font-size: var(--text-xs);
    margin-top: var(--space-1);
    font-style: italic;
  }
  /* ── Request-quota bar (tracked API sources) ── */
  .feed-quota {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 5px;
  }
  .qbar {
    flex: 1;
    height: 4px;
    border-radius: var(--radius);
    background: var(--surface-2);
    overflow: hidden;
  }
  .qfill {
    height: 100%;
    border-radius: var(--radius);
    background: var(--green);
    transition: width 0.2s ease;
  }
  .qfill.warn {
    background: var(--amber);
  }
  .qfill.over {
    background: var(--red);
  }
  .qtext {
    flex-shrink: 0;
    font-size: var(--text-xs);
    color: var(--muted);
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .feed-actions {
    display: flex;
    gap: 2px;
    margin-top: 6px;
  }
  .feed-actions button {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 2px 5px;
    border-radius: var(--radius);
  }
  .feed-actions button:hover {
    color: var(--text);
    background: var(--surface-2);
  }

  .workarea {
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--border);
  }
  .filters.adv {
    background: var(--surface);
  }
  .filters.adv label {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .search {
    flex: 0 1 240px;
    min-width: 140px;
  }
  .apply {
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    color: var(--text);
    font-weight: var(--fw-medium);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 6px var(--space-3);
  }
  .apply:hover {
    background: var(--surface-2);
  }
  .link {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
  }
  .link:hover {
    color: var(--text);
  }
  .src-picker {
    position: relative;
  }
  .src-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 6px var(--space-2);
    max-width: 180px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .src-toggle .caret {
    color: var(--muted);
    margin-left: auto;
  }
  .src-menu {
    position: absolute;
    top: 100%;
    left: 0;
    z-index: var(--z-dropdown);
    margin-top: var(--space-1);
    min-width: 200px;
    max-height: 50vh;
    overflow-y: auto;
    background: var(--surface);
    border: 1px solid var(--border-control);
    border-radius: var(--radius);
    padding: var(--space-1);
  }
  .src-opt {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 5px 6px;
    border-radius: var(--radius);
    cursor: pointer;
    color: var(--text);
    font-size: var(--text-sm);
  }
  .src-opt:hover {
    background: var(--surface-2);
  }
  .src-opt input {
    width: auto;
    margin: 0;
  }
  .src-clear {
    width: 100%;
    text-align: left;
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--border);
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 5px 6px 7px;
    margin-bottom: var(--space-1);
  }
  .src-clear:hover {
    color: var(--text);
  }
  .src-empty {
    color: var(--muted);
    font-size: var(--text-sm);
    padding: 6px;
    margin: 0;
  }
  .live-pill {
    align-self: center;
    margin: 10px auto 0;
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    color: var(--text);
    font-weight: var(--fw-medium);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 5px 14px;
  }
  .live-pill:hover {
    background: var(--surface-2);
  }
  /* Continuous list: rows separated by hairline filets, no floating cards. */
  .items {
    overflow-y: auto;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }
  .item {
    border: none;
    border-bottom: 0.5px solid var(--border);
    border-radius: var(--radius);
    padding: 14px var(--space-4);
    background: var(--bg);
    transition: background-color var(--dur-fast) var(--ease);
  }
  .item:hover {
    background: var(--surface-2);
  }
  .item-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-1);
  }
  .src {
    color: var(--dim);
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
  }
  .type {
    font-size: var(--text-xs);
    text-transform: uppercase;
    padding: 1px 5px;
    border-radius: var(--radius);
    background: var(--surface-2);
    color: var(--muted);
  }
  .when {
    color: var(--dim);
    font-family: var(--mono);
    font-size: var(--text-xs);
    margin-left: auto;
  }
  .title {
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
    text-decoration: none;
    display: block;
  }
  .summary {
    color: var(--muted);
    font-size: var(--text-base);
    margin: 6px 0 0;
    line-height: 1.5;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .host {
    color: var(--dim);
    font-family: var(--mono);
    font-size: var(--text-xs);
    margin-top: 6px;
    display: inline-block;
  }

  /* Compact "line" view: 2 lines — meta (source/type/date) + title only. */
  .items.line {
    gap: var(--space-1);
  }
  .items.line .item {
    padding: 7px var(--space-3);
  }
  .items.line .item-head {
    margin-bottom: 2px;
  }
  .items.line .title {
    font-size: var(--text-base);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sentinel {
    min-height: 1px;
    text-align: center;
    color: var(--muted);
    font-size: var(--text-sm);
    padding: var(--space-2) 0;
  }
  .end {
    text-align: center;
    color: var(--muted);
    font-size: var(--text-xs);
    opacity: 0.6;
    padding: var(--space-2) 0 0;
  }
  .fav {
    color: var(--amber-text, var(--amber));
    display: inline-flex;
  }
  .fav :global(svg) {
    fill: currentColor;
  }
  @media (max-width: 767px) {
    .news-module { display: flex; flex-direction: column; min-width: 0; }
    .mobile-selector { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); min-width: 0; min-height: 44px; padding: var(--space-2) var(--space-4); border: 0; border-bottom: var(--hairline) solid var(--border); background: var(--surface); color: var(--text); text-align: left; }
    .mobile-selector span { min-width: 0; overflow-wrap: anywhere; white-space: normal; }
    .sidebar { display: none; width: 100%; flex: 0 1 auto; max-height: min(55dvh, 460px); border-right: 0; border-bottom: var(--hairline) solid var(--border); }
    .sidebar.mobile-open { display: flex; }
    /* One scroller for the whole module: on a short (landscape) screen the strip and
       filters would otherwise be clipped above a sliver of items. */
    .news-module { overflow-y: auto; }
    .sidebar { flex: none; }
    .workarea { flex: 1 0 auto; min-width: 0; min-height: auto; overflow: visible; }
    .items { overflow: visible; }
    .fav-strip { flex-wrap: wrap; }
    .fav-add { min-width: 44px; min-height: 44px; }
    .fav-scroll { flex: 1 1 100%; flex-wrap: wrap; overflow: visible; }
    .fav-tag { max-width: 100%; min-height: 44px; flex-shrink: 1; white-space: normal; overflow-wrap: anywhere; }
    .dash-current, .play, .dir, .feed-actions button, .dash-row-actions button, .dash-new, .link, .apply { min-height: 44px; }
    .play, .dir, .feed-actions button, .dash-row-actions button { min-width: 44px; }
    .dash-row { flex-wrap: wrap; }
    .filters.adv label { flex: 1 1 100%; }
    .filters.adv input { flex: 1; min-width: 0; }
    .src-menu { max-width: calc(100vw - 2 * var(--space-3)); }
    .src-opt { min-height: 44px; overflow-wrap: anywhere; }
    .filters { gap: var(--space-2); padding: var(--space-3); }
    .search { min-width: min(100%, 140px); flex: 1 1 100%; }
    .items { padding-bottom: calc(var(--space-4) + 64px); }
    .feed-controls { flex-wrap: wrap; }
    .feed-search input { min-height: 44px; padding-right: 44px; }
    .clear-feed-q { top: var(--space-2); right: var(--space-2); display: inline-flex; align-items: center; justify-content: center; width: 44px; height: 44px; }
  }
</style>
