<script>
  import Icon from '$lib/ui/Icon.svelte';
  // FinanceDatabase module. Two tabs:
  //  - Search: live full-text/fuzzy search over ~300k instruments, filterable by asset type;
  //    each result can be saved to favorites (optionally into a folder).
  //  - Favorites: saved instruments grouped by folder, with folder management.
  // The catalog is bulk-loaded on first install; until then we show an install gate that
  // polls /findb/status while the import runs in the background.
  import { onMount, onDestroy } from 'svelte';
  import {
    findbApi,
    ASSET_TYPES,
    SORTS,
    filtersFor,
    typeLabel,
    debounce
  } from '$lib/modules/findb/api.js';
  import Button from '$lib/ui/Button.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import ComboSelect from '$lib/ui/ComboSelect.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import InstrumentActions from '$lib/instruments/InstrumentActions.svelte';
  import { findbAssetType } from '$lib/instruments/resolve.js';
  import { t } from '$lib/i18n';
  import { fmtNum } from '$lib/format.js';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import '$lib/modules/findb/findb-v2.css';

  // Page header with segmented tabs and the catalog status surface, the details cell split
  // into exchange chip, currency and the rest.
  const viewTabs = $derived([
    { id: 'search', label: $t('findb.tabs.search'), icon: 'search' },
    { id: 'favorites', label: $t('findb.tabs.favorites'), icon: 'star', count: favorites.length || null }
  ]);
  // A translated line split around its figure, so the figure can sit in mono: "{count}
  // instruments" gives ['', 'instruments'].
  const around = (line) => line.split('\u0000').map((x) => x.trim());
  const countParts = $derived(around($t('findb.header.instrumentCount', { count: '\u0000' })));
  const snapParts = $derived(around($t('findb.header.snapshot', { version: '\u0000' })));
  // "40+ results for “AAL”": the figure in mono, the words around it from the translations.
  const countLine = $derived.by(() => {
    const [pre, post] = around(
      $t('findb.search.resultCount', { count: '\u0000', plus: '', s: results.length === 1 ? '' : 's' })
    );
    const query = q.trim();
    const tail = [post, query ? $t('findb.search.resultsFor', { q: query }) : ''].filter(Boolean);
    return { pre: pre ? `${pre} ` : '', post: tail.map((x) => ` ${x}`).join('') };
  });
  const detailsRest = (r) => [r.country, r.sector, r.category].filter(Boolean).join(' · ');

  // Facets rendered as a searchable combobox (long value lists); others stay plain selects.
  const COMBO_FILTERS = new Set(['exchange', 'currency']);

  const PAGE = 40;

  // UI state we keep across reloads (which tab, which favorites folder), a user preference.
  const UI_KEY = 'findb.ui';
  const savedUi = () => {
    const v = getPref(UI_KEY, {});
    return v && typeof v === 'object' ? v : {};
  };
  const uiTab = (v) => (v.tab === 'favorites' ? 'favorites' : 'search');
  const uiFolder = (v) => v.folder ?? '';

  let meta = $state({ installed: false, importing: false, count: 0, version: '' });
  let loading = $state(true);
  // Catalog snapshot check: the dataset has its own release cycle, so the header offers a
  // one-click update when the publisher has a newer snapshot than the installed one.
  let snapshot = $state(null); // last /findb/update-check payload, null until checked
  let checking = $state(false);
  let checkFailed = $state(false);
  let tab = $state(uiTab(savedUi())); // 'search' | 'favorites'

  // search state
  let q = $state('');
  let type = $state('');
  let sort = $state('relevance');
  let filters = $state({}); // { exchange, currency, country, sector, industry, category, family }
  let facetCache = $state({}); // key -> distinct values (scoped to current type)
  let results = $state([]);
  let searching = $state(false); // initial load of a new query
  let loadingMore = $state(false);
  let hasMore = $state(false);
  let offset = $state(0);
  let sentinel = $state(null); // IntersectionObserver target at the list bottom
  let observer;

  // Filters relevant for the current asset type (universal + contextual).
  const activeFilters = $derived(filtersFor(type));

  // favorites + folders
  let favorites = $state([]);
  let folders = $state([]);
  // Selected folder in the favorites left pane: a folder id, '' = All, or 'unfiled'.
  let selectedFolder = $state(uiFolder(savedUi()));
  // Favorites are rendered incrementally (the list can be large). Show this many, grow on scroll.
  const FAV_PAGE = 50;
  let favLimit = $state(FAV_PAGE);
  let favSentinel = $state(null);
  let favObserver;

  // save-to-folder modal
  let saving = $state(null); // the instrument being saved
  let saveFolder = $state(''); // selected folder id, '' = Unfiled, '__new__' = create one
  let saveNote = $state('');
  let saveNewFolder = $state(''); // name for an inline new folder (when saveFolder === '__new__')

  // folder editor
  let folderModal = $state(false);
  let editingFolder = $state(null);
  let folderName = $state('');

  let pollTimer;

  onMount(async () => {
    await refreshStatus();
    if (meta.installed) await loadFavorites();
    loading = false;
    // Cheap: the server caches the publisher's answer for 6 h.
    if (meta.installed && !meta.importing) checkUpdate(false);
  });
  onDestroy(() => {
    clearInterval(pollTimer);
    observer?.disconnect();
    favObserver?.disconnect();
  });

  async function refreshStatus() {
    meta = await findbApi.status();
    if (meta.importing && !pollTimer) {
      pollTimer = setInterval(async () => {
        meta = await findbApi.status();
        if (!meta.importing) {
          clearInterval(pollTimer);
          pollTimer = null;
          if (meta.installed) {
            await loadFavorites();
            checkUpdate(false);
          }
        }
      }, 1500);
    }
  }

  async function install() {
    try {
      await findbApi.install();
      snapshot = null;
    } catch {
      // Refused (demo sandbox) or already running: say so rather than reject silently.
      checkFailed = true;
    }
    await refreshStatus();
  }

  // `force` = the user asked, so bypass the server-side cache. A silent check on mount that
  // fails leaves the plain "check for updates" link: only an explicit click reports trouble.
  async function checkUpdate(force = true) {
    checking = true;
    checkFailed = false;
    try {
      snapshot = await findbApi.updateCheck(force);
    } catch {
      checkFailed = force;
    } finally {
      checking = false;
    }
  }

  async function loadFavorites() {
    [favorites, folders] = await Promise.all([findbApi.listFavorites(), findbApi.listFolders()]);
  }

  // Current query params (everything except paging), for both first page and load-more.
  function baseParams() {
    return { q: q.trim(), type, sort, ...activeOnly(filters) };
  }
  // Drop empty filter values so we only send set ones.
  function activeOnly(obj) {
    const out = {};
    for (const [k, v] of Object.entries(obj)) if (v) out[k] = v;
    return out;
  }
  // True when there is anything to search/browse (a term or any filter set).
  const hasCriteria = $derived(!!q.trim() || type || Object.values(filters).some(Boolean));

  // Run a fresh search (resets paging). Debounced for the text box.
  async function firstPage() {
    if (!hasCriteria) {
      results = [];
      hasMore = false;
      return;
    }
    searching = true;
    offset = 0;
    try {
      const r = await findbApi.search({ ...baseParams(), limit: PAGE, offset: 0 });
      results = r.results;
      hasMore = r.has_more;
      offset = r.results.length;
    } finally {
      searching = false;
    }
  }
  const runSearch = debounce(firstPage, 250);

  async function loadMore() {
    if (loadingMore || !hasMore) return;
    loadingMore = true;
    try {
      const r = await findbApi.search({ ...baseParams(), limit: PAGE, offset });
      results = [...results, ...r.results];
      hasMore = r.has_more;
      offset += r.results.length;
    } finally {
      loadingMore = false;
    }
  }

  function onInput() {
    runSearch();
  }

  // Re-search immediately when type / sort / filters change.
  $effect(() => {
    // touch dependencies
    type;
    sort;
    JSON.stringify(filters);
    firstPage();
  });

  // When the asset type changes, drop contextual filters that no longer apply and
  // refresh the dropdown options for the ones that remain.
  $effect(() => {
    const allowed = new Set(activeFilters.map((f) => f.key));
    const next = {};
    for (const [k, v] of Object.entries(filters)) if (allowed.has(k)) next[k] = v;
    if (Object.keys(next).length !== Object.keys(filters).length) filters = next;
    // Only once the catalog is in: facets fetched against an empty table cache an empty
    // list, and the install can finish while this page is open (the gate polls).
    if (meta.installed) loadFacets();
  });

  // Lazy-load distinct values for each active filter (scoped to the current type).
  async function loadFacets() {
    for (const f of activeFilters) {
      const cacheKey = `${f.key}:${type}`;
      if (facetCache[cacheKey]) continue;
      try {
        const values = await findbApi.facet(f.key, type);
        facetCache = { ...facetCache, [cacheKey]: values };
      } catch {
        /* ignore */
      }
    }
  }
  const facetValues = (key) => facetCache[`${key}:${type}`] ?? [];

  // Infinite scroll: observe a sentinel near the list bottom.
  $effect(() => {
    if (!sentinel) return;
    observer?.disconnect();
    observer = new IntersectionObserver(
      (entries) => {
        if (entries[0].isIntersecting) loadMore();
      },
      { rootMargin: '300px' }
    );
    observer.observe(sentinel);
    return () => observer?.disconnect();
  });

  // Drop a restored folder id that no longer exists (deleted in another session).
  $effect(() => {
    if (
      selectedFolder &&
      selectedFolder !== 'unfiled' &&
      folders.length &&
      !folders.some((f) => f.id === selectedFolder)
    )
      selectedFolder = '';
  });

  // Persist tab + selected folder so a refresh returns to the same view. Unchanged state
  // writes nothing, so the defaults shown before the server answers never overwrite it.
  $effect(() => {
    const v = savedUi();
    if (tab === uiTab(v) && selectedFolder === uiFolder(v)) return;
    setPref(UI_KEY, { tab, folder: selectedFolder });
  });
  // The server's copy can arrive after the first paint (another browser changed it).
  $effect(() =>
    onPref(UI_KEY, () => {
      const v = savedUi();
      tab = uiTab(v);
      selectedFolder = uiFolder(v);
    })
  );

  // Set of favorited instrument ids, for the star toggle on results. A favorite whose symbol
  // left the catalog has no id (null) and matches nothing — skip it.
  const favIds = $derived(new Set(favorites.map((f) => f.instrument_id).filter((id) => id != null)));

  // Folder picker in the save modal: Unfiled, then the folders, then "New folder…".
  const folderOptions = $derived([
    { value: '', label: $t('findb.folders.unfiled') },
    ...folders.map((f) => ({ value: f.id, label: f.name })),
    { value: '__new__', label: $t('findb.folders.newInline') }
  ]);

  function openSave(inst) {
    saving = inst;
    const existing = favorites.find((f) => f.instrument_id === inst.id);
    saveFolder = existing?.folder_id ?? '';
    saveNote = existing?.note ?? '';
    saveNewFolder = '';
  }

  async function confirmSave() {
    // When "New folder…" is picked, create it first and file the favorite into it.
    let folderId = saveFolder || null;
    if (saveFolder === '__new__') {
      const name = saveNewFolder.trim();
      if (!name) return;
      const folder = await findbApi.addFolder({ name, color: '' });
      folderId = folder.id;
    }
    await findbApi.addFavorite({
      instrument_id: saving.id,
      folder_id: folderId,
      note: saveNote
    });
    saving = null;
    await loadFavorites();
  }

  async function unfav(instrumentId) {
    const f = favorites.find((x) => x.instrument_id === instrumentId);
    if (f) {
      await findbApi.removeFavorite(f.id);
      await loadFavorites();
    }
  }

  async function removeFav(id) {
    await findbApi.removeFavorite(id);
    await loadFavorites();
  }

  // --- folders ---
  function openFolder(f = null) {
    editingFolder = f;
    folderName = f?.name ?? '';
    folderModal = true;
  }
  async function saveFolderForm() {
    const payload = { name: folderName.trim(), color: '' };
    if (!payload.name) return;
    if (editingFolder) await findbApi.updateFolder(editingFolder.id, payload);
    else await findbApi.addFolder(payload);
    folderModal = false;
    await loadFavorites();
  }
  let deletingFolder = $state(null); // folder pending delete-confirm
  function delFolder(f) {
    deletingFolder = f;
  }
  async function confirmDelFolder() {
    const f = deletingFolder;
    deletingFolder = null;
    if (!f) return;
    await findbApi.removeFolder(f.id);
    if (selectedFolder === f.id) selectedFolder = '';
    await loadFavorites();
  }

  // Count of favorites per folder id, plus the unfiled bucket, for the left-pane badges.
  const counts = $derived.by(() => {
    const valid = new Set(folders.map((f) => f.id));
    const c = { unfiled: 0 };
    for (const f of folders) c[f.id] = 0;
    for (const fav of favorites) {
      if (fav.folder_id && valid.has(fav.folder_id)) c[fav.folder_id]++;
      else c.unfiled++;
    }
    return c;
  });

  // The folder object currently selected (null for All / Unfiled pseudo-folders).
  const activeFolder = $derived(folders.find((f) => f.id === selectedFolder) ?? null);

  // Favorites shown in the right pane for the current left-pane selection.
  const paneItems = $derived.by(() => {
    const valid = new Set(folders.map((f) => f.id));
    if (selectedFolder === '') return favorites;
    if (selectedFolder === 'unfiled')
      return favorites.filter((f) => !f.folder_id || !valid.has(f.folder_id));
    return favorites.filter((f) => f.folder_id === selectedFolder);
  });

  // Reset the incremental window whenever the visible set changes (folder switch, add/remove).
  $effect(() => {
    paneItems.length;
    selectedFolder;
    favLimit = FAV_PAGE;
  });
  const favShown = $derived(paneItems.slice(0, favLimit));
  const favHasMore = $derived(favLimit < paneItems.length);

  // Infinite scroll for favorites: grow the window when the bottom sentinel comes into view.
  $effect(() => {
    if (!favSentinel) return;
    favObserver?.disconnect();
    favObserver = new IntersectionObserver(
      (entries) => {
        if (entries[0].isIntersecting) favLimit += FAV_PAGE;
      },
      { rootMargin: '300px' }
    );
    favObserver.observe(favSentinel);
    return () => favObserver?.disconnect();
  });
</script>

<div class="findb findb-module">
  {#if loading}
    <div class="sk-page" aria-busy="true">
      <Skeleton rows={6} height="2.4rem" gap="var(--space-3)" />
    </div>
  {:else if !meta.installed}
    <!-- Install gate: a panel that states what the catalog is and what installing costs
         (size, one-time, offline afterwards), rather than a centered line of grey text. -->
    <div class="gate">
      <section class="gate-card">
        <header class="gate-head">
          <span class="gate-icon" aria-hidden="true"><Icon name="database" size={20} strokeWidth={1.5} /></span>
          <div>
            <p class="eyebrow">{$t('findb.gate.eyebrow')}</p>
            <h1>FinanceDatabase</h1>
          </div>
        </header>
        <p class="lead">{$t('findb.gate.description')}</p>

        <div class="stats">
          <div class="stat">
            <span class="v">{$t('findb.gate.statInstrumentsValue')}</span>
            <span class="l">{$t('findb.gate.statInstruments')}</span>
          </div>
          <div class="stat">
            <span class="v">{$t('findb.gate.statSizeValue')}</span>
            <span class="l">{$t('findb.gate.statSize')}</span>
          </div>
          <div class="stat">
            <span class="v">{$t('findb.gate.statOfflineValue')}</span>
            <span class="l">{$t('findb.gate.statOffline')}</span>
          </div>
        </div>

        <div class="gate-foot">
          {#if meta.importing}
            <div class="progress" role="status" aria-label={$t('findb.gate.importing')}>
              <span class="bar"></span>
            </div>
            <p class="importing">{$t('findb.gate.importing')}</p>
          {:else}
            <Button variant="primary" icon="download" onclick={install}>
              {$t('findb.gate.installButton')}
            </Button>
            <p class="fine">{$t('findb.gate.installHint')}</p>
          {/if}
        </div>

        <a
          class="src"
          href="https://github.com/JerBouma/FinanceDatabase"
          target="_blank"
          rel="noreferrer"
        >
          FinanceDatabase — JerBouma
          <Icon name="external-link" size={11} />
        </a>
      </section>
    </div>
  {:else}
    <PageHeader title={$t('findb.title')} inline={viewTabsSnip}>
      {#snippet actions()}
        <!-- Catalog status: count, snapshot, then what the update check has to say. The
             check stays one click away on the status itself, the update stays a button. -->
        <div class="db-status">
          <span class="db-cell">
            <Icon name="layers" size={14} strokeWidth={1.8} />
            {#if countParts[0]}<span class="db-mu">{countParts[0]}</span>{/if}<span class="db-num">{fmtNum(meta.count, 0)}</span>{#if countParts[1]}<span class="db-mu">{countParts[1]}</span>{/if}
          </span>
          <span class="db-cell">
            {#if snapParts[0]}<span class="db-mu">{snapParts[0]}</span>{/if}<span class="db-num db-strong">{meta.version}</span>{#if snapParts[1]}<span class="db-mu">{snapParts[1]}</span>{/if}
          </span>
          <span class="db-cell">
            {#if meta.importing}
              <span class="db-state db-mu">{$t('findb.update.importing')}</span>
            {:else if snapshot?.update_available}
              <button class="db-state warn" onclick={install}>
                <Icon name="download" size={13} />{$t('findb.update.available', { version: snapshot.latest })}
              </button>
            {:else if checking}
              <span class="db-state db-mu">{$t('findb.update.checking')}</span>
            {:else if checkFailed || (snapshot && !snapshot.latest)}
              <button class="db-state warn" onclick={() => checkUpdate()}>
                <span class="db-dot" aria-hidden="true"></span>{$t('findb.update.unavailable')}
              </button>
            {:else if snapshot}
              <button class="db-state up" onclick={() => checkUpdate()}>
                <span class="db-dot" aria-hidden="true"></span>{$t('findb.update.upToDate')}
              </button>
            {:else}
              <button class="db-state" onclick={() => checkUpdate()}>{$t('findb.update.check')}</button>
            {/if}
          </span>
        </div>
      {/snippet}
    </PageHeader>
    {#snippet viewTabsSnip()}
      <Tabs tabs={viewTabs} bind:value={tab} ariaLabel={$t('findb.title')} variant="seg" />
    {/snippet}

    {#if tab === 'search'}
      <!-- Query, pickers, filters and the result count share one surface. -->
      <section class="db-search">
      <div class="search-controls">
          <label class="db-q solo-field">
            <Icon name="search" size={17} />
            <input
              class="search"
              placeholder={$t('findb.search.placeholder')}
              aria-label={$t('findb.search.placeholder')}
              bind:value={q}
              oninput={onInput}
            />
          </label>
          <div class="db-pick big">
            <span class="db-lbl">{$t('findb.search.type')}</span>
            <Dropdown bind:value={type} options={ASSET_TYPES} ariaLabel={$t('findb.search.assetType')} />
          </div>
          <div class="db-pick big">
            <span class="db-lbl">{$t('findb.search.sort')}</span>
            <Dropdown bind:value={sort} options={SORTS} ariaLabel={$t('findb.search.sortBy')} />
          </div>
      </div>

      <div class="filters">
        {#each activeFilters as f (f.key)}
          {#if COMBO_FILTERS.has(f.key)}
            <div class="db-pick" class:set={filters[f.key]}>
              <span class="db-lbl">{f.label}</span>
              {@render comboFilter(f)}
            </div>
          {:else}
            <div class="facet db-pick" class:set={filters[f.key]}>
              <span class="db-lbl">{f.label}</span>
              <Dropdown
                value={filters[f.key] ?? ''}
                onpick={(v) => (filters = { ...filters, [f.key]: v })}
                ariaLabel={f.label}
                options={[
                  { value: '', label: $t('findb.search.any') },
                  ...facetValues(f.key).map((v) => ({ value: v, label: v }))
                ]}
              />
            </div>
          {/if}
        {/each}
        {#if Object.values(filters).some(Boolean)}
          <button class="link" onclick={() => (filters = {})}>{$t('findb.search.clearFilters')}</button>
        {/if}
        {#if hasCriteria && !searching && results.length}
          <span class="db-count" role="status">{countLine.pre}<span class="db-num db-strong">{results.length}{hasMore ? '+' : ''}</span>{countLine.post}</span>
        {/if}
      </div>
      </section>
      {#snippet comboFilter(f)}
        <ComboSelect
          label={f.label}
          options={facetValues(f.key)}
          value={filters[f.key] ?? ''}
          anyText={$t('findb.search.any')}
          placeholder={$t('findb.search.searchFilterPlaceholder', { label: f.label.toLowerCase() })}
          onchange={(v) => (filters = { ...filters, [f.key]: v })}
        />
      {/snippet}

      {#if !hasCriteria || searching || results.length === 0}
        <!-- The empty, loading and no-match states on the table card (shared EmptyState and
             Skeleton). -->
        <div class="db-card">
          {#if !hasCriteria}
            <EmptyState icon="search" description={$t('findb.search.hint')} />
          {:else if searching}
            <div class="db-loading" role="status" aria-busy="true" aria-label={$t('findb.search.searching')}>
              <Skeleton rows={6} height="2.4rem" gap="var(--space-2)" />
            </div>
          {:else}
            <EmptyState icon="search" description={$t('findb.search.noMatches')} />
          {/if}
        </div>
      {:else}
        <div class="tbl scroll">
          <div class="row head">
            <span>{$t('findb.table.symbol')}</span>
            <span>{$t('findb.table.type')}</span>
            <span>{$t('findb.table.name')}</span>
            <span>{$t('findb.table.exchangeDetails')}</span>
            <span></span>
          </div>
          {#each results as r (r.id)}
            {@const details = [r.exchange, r.currency, r.country, r.sector, r.category]
              .filter(Boolean)
              .join(' · ')}
            <div class="row">
              <strong class="c-sym" title={r.symbol}>{r.symbol}</strong>
              <span class="tag" title={typeLabel(r.asset_type)}>{typeLabel(r.asset_type)}</span>
              <span class="c-name" title={r.name}>{r.name}</span>
              <span class="c-sub db-details" title={details}>
                {#if r.exchange}<span class="db-exch">{r.exchange}</span>{/if}
                {#if r.currency}<span class="db-cur">{r.currency}</span>{/if}
                {#if detailsRest(r)}<span class="db-rest">{detailsRest(r)}</span>{/if}
              </span>
              <span class="c-acts">
                <InstrumentActions symbol={r.symbol} name={r.name} assetType={findbAssetType(r.asset_type)} shell />
                {#if favIds.has(r.id)}
                  <button class="star on" title={$t('findb.favorites.editFavorite')} aria-label={$t('findb.favorites.editFavorite')} aria-pressed="true" onclick={() => openSave(r)}><Icon name="star" size={14} /></button>
                {:else}
                  <button class="star" title={$t('findb.favorites.saveToFavorites')} aria-label={$t('findb.favorites.saveToFavorites')} aria-pressed="false" onclick={() => openSave(r)}><Icon name="star" size={14} /></button>
                {/if}
              </span>
            </div>
          {/each}
          {#if hasMore}
            <div bind:this={sentinel} class="sentinel">
              {loadingMore ? $t('findb.search.loadingMore') : ''}
            </div>
          {/if}
        </div>
      {/if}
    {:else if favorites.length === 0}
      <!-- Favorites: empty -->
      <div class="db-card">
        <EmptyState icon="star" description={$t('findb.favorites.empty')}>
          {#snippet action()}
            <Button icon="folder-plus" onclick={() => openFolder()}>{$t('findb.folders.newTitle')}</Button>
          {/snippet}
        </EmptyState>
      </div>
    {:else}
      <!-- Favorites: folder left pane + detail right pane -->
      <div class="mobile-folders">
        <label for="mobile-folder">{$t('findb.folders.title')}</label>
        <select id="mobile-folder" bind:value={selectedFolder}>
          <option value="">{$t('findb.folders.all')} ({favorites.length})</option>
          {#each folders as f (f.id)}
            <option value={f.id}>{f.name} ({counts[f.id] ?? 0})</option>
          {/each}
          {#if counts.unfiled > 0}<option value="unfiled">{$t('findb.folders.unfiled')} ({counts.unfiled})</option>{/if}
        </select>
        <button class="db-own" onclick={() => openFolder()}>{$t('findb.folders.newFolder')}</button>
      </div>
      <div class="fav-layout">
        <div class="fav-col">
          <div class="pane-head">
            <h3>{$t('findb.folders.title')}</h3>
            <button class="link db-ghost" onclick={() => openFolder()}><Icon name="plus" size={13} />{$t('findb.folders.new')}</button>
          </div>
          <aside class="folder-pane">
          <button
            class="folder-item db-own"
            class:active={selectedFolder === ''}
            aria-current={selectedFolder === '' ? 'true' : undefined}
            onclick={() => (selectedFolder = '')}
          >
            <Icon name="layers" size={15} strokeWidth={1.8} />
            <span class="fi-name">{$t('findb.folders.all')}</span>
            <span class="fi-count">{favorites.length}</span>
          </button>
          {#each folders as f (f.id)}
            <button
              class="folder-item db-own"
              class:active={selectedFolder === f.id}
              aria-current={selectedFolder === f.id ? 'true' : undefined}
              onclick={() => (selectedFolder = f.id)}
            >
              <Icon name="folder" size={15} strokeWidth={1.8} />
              <span class="fi-name" title={f.name}>{f.name}</span>
              <span class="fi-count">{counts[f.id] ?? 0}</span>
            </button>
          {/each}
          {#if counts.unfiled > 0}
            <button
              class="folder-item db-own"
              class:active={selectedFolder === 'unfiled'}
              aria-current={selectedFolder === 'unfiled' ? 'true' : undefined}
              onclick={() => (selectedFolder = 'unfiled')}
            >
              <Icon name="inbox" size={15} strokeWidth={1.8} />
              <span class="fi-name">{$t('findb.folders.unfiled')}</span>
              <span class="fi-count">{counts.unfiled}</span>
            </button>
          {/if}
          </aside>
        </div>

        <div class="fav-detail">
          <div class="detail-head">
            <Icon name={selectedFolder === '' ? 'layers' : selectedFolder === 'unfiled' ? 'inbox' : 'folder'} size={16} strokeWidth={1.8} />
            <h3>
              {#if selectedFolder === ''}{$t('findb.folders.allFavorites')}
              {:else if selectedFolder === 'unfiled'}{$t('findb.folders.unfiled')}
              {:else}{activeFolder?.name ?? ''}{/if}
            </h3>
            <span class="db-chip">{paneItems.length}</span>
            {#if activeFolder}
              <span class="folder-actions">
                <button class="link db-ghost" onclick={() => openFolder(activeFolder)}><Icon name="pencil" size={13} />{$t('findb.folders.renameAction')}</button>
                <button class="link db-ghost danger" onclick={() => delFolder(activeFolder)}><Icon name="trash" size={13} />{$t('findb.folders.deleteFolder')}</button>
              </span>
            {/if}
          </div>
          {#if paneItems.length === 0}
            <p class="muted small">{$t('findb.folders.emptyState')}</p>
          {:else}
            <div class="tbl scroll">
              <div class="row head">
                <span>{$t('findb.table.symbol')}</span>
                <span>{$t('findb.table.type')}</span>
                <span>{$t('findb.table.name')}</span>
                <span>{$t('findb.table.note')}</span>
                <span></span>
              </div>
              {#each favShown as f (f.id)}
                {@const gone = f.instrument_id == null}
                <div class="row" class:gone>
                  <strong class="c-sym" title={f.symbol}>{f.symbol}</strong>
                  <span class="tag" title={typeLabel(f.asset_type)}>{typeLabel(f.asset_type)}</span>
                  <!-- The catalog is a snapshot: a symbol can leave it. The favorite stays (it
                       returns by itself if a later snapshot lists it again) but has no instrument
                       to edit — only to drop. -->
                  <span class="c-name" title={gone ? $t('findb.favorites.missing') : f.name}>
                    {gone ? $t('findb.favorites.missing') : f.name}
                  </span>
                  <span class="c-sub muted" title={f.note ?? ''}>{f.note ?? ''}</span>
                  <span class="c-acts">
                    {#if gone}
                      <button class="star danger" title={$t('findb.favorites.missingRemove')} aria-label={$t('findb.favorites.missingRemove')} onclick={() => removeFav(f.id)}><Icon name="trash" size={14} /></button>
                    {:else}
                      <InstrumentActions symbol={f.symbol} name={f.name} assetType={findbAssetType(f.asset_type)} shell />
                      <button class="star on" title={$t('findb.favorites.editFavorite')} aria-label={$t('findb.favorites.editFavorite')} aria-pressed="true" onclick={() => openSave({ id: f.instrument_id, symbol: f.symbol })}><Icon name="star" size={14} /></button>
                    {/if}
                  </span>
                </div>
              {/each}
              {#if favHasMore}
                <div bind:this={favSentinel} class="sentinel">{$t('findb.search.loadingMore')}</div>
              {/if}
            </div>
          {/if}
        </div>
      </div>
    {/if}
  {/if}
</div>

<!-- Save-to-favorites modal -->
{#if saving}
  <Modal
    open={true}
    title={$t('findb.saveModal.title', { symbol: saving.symbol })}
    size="md"
    shell
    footer={saveFoot}
    onclose={() => (saving = null)}
  >
    <div class="form findb-modal">
      <div class="field">
        <span>{$t('findb.saveModal.folder')}</span>
        <Dropdown
          bind:value={saveFolder}
          options={folderOptions}
          ariaLabel={$t('findb.saveModal.folder')}
        />
      </div>
      {#if saveFolder === '__new__'}
        <label class="field">
          <span>{$t('findb.saveModal.newFolderName')}</span>
          <!-- svelte-ignore a11y_autofocus -->
          <input bind:value={saveNewFolder} autofocus placeholder={$t('findb.saveModal.folderNamePlaceholder')} />
        </label>
      {/if}
      <label class="field">
        <span>{$t('findb.saveModal.note')}</span>
        <input bind:value={saveNote} placeholder={$t('findb.saveModal.notePlaceholder')} />
      </label>
    </div>
  </Modal>
{/if}
<!-- Footers: the actions on the shell's footer band, shared Button. -->
{#snippet saveFoot()}
  <Button variant="ghost" onclick={() => (saving = null)}>{$t('common.cancel')}</Button>
  <Button variant="primary" onclick={confirmSave} disabled={saveFolder === '__new__' && !saveNewFolder.trim()}>
    {$t('common.save')}
  </Button>
{/snippet}
{#snippet folderFoot()}
  <Button variant="ghost" onclick={() => (folderModal = false)}>{$t('common.cancel')}</Button>
  <Button variant="primary" onclick={saveFolderForm}>{$t('common.save')}</Button>
{/snippet}

<!-- Folder editor -->
{#if folderModal}
  <Modal
    open={true}
    title={editingFolder ? $t('findb.folders.renameTitle') : $t('findb.folders.newTitle')}
    size="sm"
    fit
    shell
    footer={folderFoot}
    onclose={() => (folderModal = false)}
  >
    <label class="field findb-modal">
      <span>{$t('findb.saveModal.name')}</span>
      <input bind:value={folderName} autofocus placeholder={$t('findb.saveModal.folderNamePlaceholder')} />
    </label>
  </Modal>
{/if}

<!-- Delete-folder confirmation -->
<ConfirmModal
  open={!!deletingFolder}
  title={$t('findb.folders.deleteTitle')}
  message={deletingFolder
    ? $t('findb.folders.deleteMessage', { name: deletingFolder.name })
    : ''}
  confirmLabel={$t('findb.folders.delete')}
  danger
  shell
  onconfirm={confirmDelFolder}
  oncancel={() => (deletingFolder = null)}
/>

<style>
  .sk-page {
    padding: var(--space-4);
  }
  .findb {
    padding: var(--space-4);
    max-width: 1032px;
    margin: 0 auto;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--text-base);
  }
  /* --- install gate --- */
  .gate {
    display: flex;
    justify-content: center;
    padding: var(--space-8) var(--space-4);
  }
  .gate-card {
    width: 100%;
    max-width: 560px;
    background: var(--surface);
    border: var(--hairline) solid var(--border);
  }
  .gate-head {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-6) var(--space-6) var(--space-4);
  }
  .gate-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    width: 40px;
    height: 40px;
    background: var(--surface-2);
    border: var(--hairline) solid var(--border);
    color: var(--text-link);
  }
  .eyebrow {
    margin: 0 0 var(--space-1);
    font-family: var(--mono);
    font-size: var(--fs-section);
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--dim);
  }
  .gate h1 {
    margin: 0;
    font-size: var(--fs-page-title);
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
  }
  .lead {
    margin: 0;
    padding: 0 var(--space-6) var(--space-6);
    max-width: 54ch;
    color: var(--dim);
    font-size: var(--text-sm);
    line-height: var(--lh-base);
  }
  /* What installing actually costs, as metric cells rather than a sentence. */
  .stats {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border-top: var(--hairline) solid var(--border);
    border-bottom: var(--hairline) solid var(--border);
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--pad-metric);
    min-width: 0;
  }
  .stat + .stat {
    border-left: var(--hairline) solid var(--border);
  }
  .stat .v {
    font-family: var(--mono);
    font-size: var(--fs-metric-value);
    color: var(--text);
  }
  .stat .l {
    font-size: var(--fs-metric-label);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--dim);
  }
  .gate-foot {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-6);
  }
  .fine {
    margin: 0;
    max-width: 54ch;
    color: var(--faint);
    font-size: var(--fs-desc);
    line-height: var(--lh-base);
  }
  /* Import has no server-side progress figure: an honest indeterminate sweep. */
  .progress {
    width: 100%;
    height: 2px;
    background: var(--surface-2);
    overflow: hidden;
  }
  .progress .bar {
    display: block;
    width: 32%;
    height: 100%;
    background: var(--accent);
    animation: sweep 1.5s var(--ease) infinite;
  }
  @keyframes sweep {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(320%);
    }
  }
  .importing {
    margin: 0;
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .src {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-3) var(--space-6);
    border-top: var(--hairline) solid var(--border);
    color: var(--faint);
    font-size: var(--fs-desc);
    text-decoration: none;
  }
  .src:hover {
    color: var(--muted);
  }
  .search-controls {
    display: flex;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  .search {
    flex: 1;
  }
  /* The two pickers keep a fixed width so the text box takes the rest of the row. */
  .search-controls > :global(.dd) {
    width: 160px;
    flex-shrink: 0;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
    margin-bottom: var(--space-4);
  }
  .facet {
    width: 200px;
  }
  /* A set facet keeps the accent rule the native select carried. */
  .facet.set :global(.trigger) {
    border-left: 1.5px solid var(--accent);
    color: var(--text);
  }
  .scroll {
    max-height: calc(100vh - 240px);
    overflow-y: auto;
    padding-right: var(--space-1);
  }
  .sentinel {
    display: block;
    text-align: center;
    color: var(--muted);
    background: none;
    border: none;
    padding: var(--space-3);
    font-size: var(--text-base);
    min-height: 1px;
  }
  /* Shared instrument table: one grid template drives header + rows so columns align.
     Long Name/Details cells truncate with ellipsis; full text shows on hover (title). */
  /* Continuous instrument table: rows share hairline filets, no gaps, no radius. */
  .tbl {
    --tbl-cols: 110px 64px minmax(0, 1.4fr) minmax(0, 1fr) 144px;
    display: flex;
    flex-direction: column;
    gap: 0;
    border: 0.5px solid var(--border);
  }
  .row {
    display: grid;
    grid-template-columns: var(--tbl-cols);
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    background: var(--bg);
    border-bottom: 0.5px solid var(--border);
    border-radius: 0;
    transition: background-color var(--dur-fast) var(--ease);
  }
  .row:last-child {
    border-bottom: none;
  }
  .row:not(.head):hover {
    background: var(--surface-2);
  }
  .row > * {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row.head {
    position: sticky;
    top: 0;
    /* Above the rows it scrolls under, below the filter menus that open over the table
       (--z-sticky would outrank the dropdown popovers). */
    z-index: 1;
    background: var(--surface-2);
    color: var(--dim);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }
  .c-sym {
    font-family: var(--mono);
    font-weight: var(--fw-medium);
  }
  .c-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .c-sub {
    font-size: var(--text-sm);
  }
  .tag {
    font-size: var(--text-xs);
    text-transform: uppercase;
    color: var(--muted);
    border: 0.5px solid var(--border);
    border-radius: 0;
    padding: 0 var(--space-1);
    justify-self: start;
    overflow: visible;
  }
  /* Chart, watchlist and download beside the star: the row's way out to the other modules. */
  .row > .c-acts {
    display: inline-flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-1);
    overflow: visible;
  }
  .star {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 26px;
    padding: 0 var(--space-2);
    background: none;
    border: none;
    font-size: var(--text-lg);
    color: var(--muted);
    cursor: pointer;
  }
  .star.on {
    color: var(--text-link);
  }
  .star.danger {
    color: var(--red);
  }
  /* A favorite the current snapshot no longer lists: kept, but visibly inert. */
  .row.gone .c-sym,
  .row.gone .tag {
    opacity: 0.55;
  }
  .row.gone .c-name {
    color: var(--muted);
    font-style: italic;
  }
  .fav-layout {
    display: grid;
    grid-template-columns: 220px 1fr;
    gap: var(--space-4);
    align-items: start;
  }
  .mobile-folders { display: none; }
  .folder-pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    border: 0.5px solid var(--border);
    border-radius: 0;
    padding: var(--space-2);
    background: var(--bg);
  }
  .fav-col {
    min-width: 0;
  }
  .fav-detail {
    min-width: 0;
  }
  .folder-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    border-left: 1.5px solid transparent;
    border-radius: 0;
    color: var(--muted);
    padding: var(--space-2) var(--space-3);
    cursor: pointer;
  }
  .folder-item:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .folder-item.active {
    background: var(--surface-2);
    border-left-color: var(--accent);
    color: var(--text);
  }
  .fi-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fi-count {
    font-size: var(--text-xs);
    color: var(--muted);
    font-family: var(--mono);
    flex-shrink: 0;
  }
  /* Folder-pane header: a sibling above the folder card, mirroring .detail-head so the
     card's top border lines up with the favorites table's top border. */
  .pane-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }
  .pane-head h3,
  .detail-head h3 {
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
  }
  .detail-head {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }
  .folder-actions {
    display: flex;
    gap: var(--space-2);
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 0;
  }
  .link.danger {
    color: var(--red);
  }
  /* Modal form: labels stay with their own control, fields keep their distance. */
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .form .field {
    gap: var(--space-2);
  }
  /* `.db-state` and `.db-own`: buttons the V2 sheet (findb-v2.css) styles on its own. */
  button:not(.primary):not(.star):not(.link):not(.tabs button):not(.db-state):not(.db-own) {
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    color: var(--text);
    padding: var(--space-2) var(--space-3);
    cursor: pointer;
  }
  button:not(.primary):not(.star):not(.link):not(.tabs button):not(.db-state):not(.db-own):hover {
    background: var(--surface-2);
  }
  .star.on :global(svg) {
    fill: currentColor;
  }
  @media (max-width: 767px) {
    .mobile-folders {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: var(--space-2);
      margin-bottom: var(--space-3);
    }
    .mobile-folders label { width: 100%; }
    .mobile-folders select { flex: 1; min-width: 0; min-height: 44px; }
    .mobile-folders button { min-height: 44px; }
    .fav-layout { grid-template-columns: minmax(0, 1fr); }
    .fav-col { display: none; }
    .search-controls { flex-wrap: wrap; }
    .search-controls .search { flex-basis: 100%; min-width: 0; min-height: 44px; }
    .search-controls > :global(.dd) { width: calc(50% - var(--space-2) / 2); min-width: 0; }
    .facet { max-width: 100%; }
    .tbl .row.head { display: none; }
    .tbl .row:not(.head) {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: var(--space-1) var(--space-2);
      min-width: 0;
    }
    .tbl .row .c-sym { grid-column: 1; grid-row: 1; }
    .tbl .row .tag { grid-column: 1; grid-row: 2; }
    .tbl .row .c-name { grid-column: 1; grid-row: 3; white-space: normal; overflow-wrap: anywhere; }
    .tbl .row .c-sub { grid-column: 1 / -1; grid-row: 4; white-space: normal; overflow-wrap: anywhere; }
    .tbl .row .c-acts { grid-column: 2; grid-row: 1 / 4; }
    .tbl .row .star { min-width: 44px; min-height: 44px; }
    .detail-head { flex-wrap: wrap; align-items: center; }
    .detail-head h3 { min-width: 0; overflow-wrap: anywhere; }
    .folder-actions .link { min-height: 44px; padding: 0 var(--space-2); }
  }
</style>
