<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Community Docs. A library of community-authored docs synced from the website and kept
  // available offline.
  //
  // Left pane: the user's favorited docs (persistent — only the user removes them). Its search
  // filters favorites only; its refresh button reloads all docs from the website feed
  // without ever removing favorites.
  //
  // Center pane: a browser with three states — (1) category cards, (2) the docs in a chosen
  // category, (3) the selected doc's reader with a back button. Its search matches categories
  // AND docs at once, with results grouped by category. Docs render as cards or as a dense
  // list (`display`, persisted per-browser); categories are always cards.
  //
  // Bodies render with {@html}. They are ammonia-sanitised server-side on every write path
  // (community_docs_api::clean_doc) — the upstream site is not treated as trusted, so a
  // compromised feed cannot ship script into this origin.
  import { onMount } from 'svelte';
  import { communityDocsApi, groupByCategory } from '$lib/modules/community-docs/api.js';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import '$lib/modules/community-docs/docs-v2.css';

  let docs = $state([]); // all docs (summaries)
  let favorites = $state([]); // favorited summaries, recency order
  let loading = $state(true);
  let refreshing = $state(false);
  let refreshError = $state('');

  // Center pane state machine: 'categories' | 'category' | 'doc'.
  let view = $state('categories');
  let activeCategory = $state(null);
  let centerSearch = $state('');

  // Reader.
  let current = $state(null); // full doc (with body)
  let loadingDoc = $state(false);

  // Left pane.
  let favSearch = $state('');

  // Doc display mode — 'card' | 'list'. Persisted per-browser; categories ignore it.
  let display = $state('card');
  // Name sort for categories and a category's docs: '' keeps the library order, 'asc' A to Z,
  // 'desc' Z to A. Persisted with the display mode.
  let sortDir = $state('');
  const PREFS_KEY = 'otw.communityDocs.prefs.v1';
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the view is never echoed back as a write.
  let stored = '';
  function applyDisplay(p) {
    if (p?.display === 'card' || p?.display === 'list') display = p.display;
    if (p?.sortDir === '' || p?.sortDir === 'asc' || p?.sortDir === 'desc') sortDir = p.sortDir;
    stored = JSON.stringify({ display, sortDir });
  }
  applyDisplay(getPref(PREFS_KEY, {}));
  // The stored mode may arrive from the server after the page opened.
  $effect(() => onPref(PREFS_KEY, applyDisplay));

  $effect(() => {
    const snapshot = { display, sortDir };
    const json = JSON.stringify(snapshot);
    if (json === stored) return;
    stored = json;
    setPref(PREFS_KEY, snapshot);
  });

  onMount(async () => {
    const neverRefreshed = await load();
    // Fresh install: the library holds only the migration's starter docs, so pull the
    // website feed once automatically instead of waiting for a manual refresh. Best-effort:
    // an offline instance still gets the page, and tries again on the next visit.
    if (neverRefreshed) await refresh({ quiet: true });
    loading = false;
  });

  /** Loads both panes; true while the website feed has never been pulled. */
  async function load() {
    const [lib, favs] = await Promise.all([communityDocsApi.library(), communityDocsApi.favorites()]);
    docs = lib.docs;
    favorites = favs;
    return !lib.last_refresh;
  }

  /** `quiet` is the automatic first pull: a failure there leaves no error behind. */
  async function refresh({ quiet = false } = {}) {
    refreshing = true;
    refreshError = '';
    try {
      // Reloads docs from upstream; favorites are untouched server-side. We re-pull both so
      // the panes reflect any new/updated docs.
      await communityDocsApi.refresh();
      await load();
      if (current) current = await communityDocsApi.get(current.slug).catch(() => null);
    } catch (e) {
      if (!quiet) refreshError = e?.message ?? $t('communityDocs.refreshFailed');
    } finally {
      refreshing = false;
    }
  }

  // ---- Left pane: favorites grouped by category, filtered by favSearch (favorites only) ----
  let collapsed = $state(new Set()); // category names the user has collapsed

  // A doc's categories as a non-empty list; empty falls back to a single "Uncategorized".
  const uncategorizedLabel = $derived($t('communityDocs.uncategorized'));
  const docCats = (d) => (d.categories?.length ? d.categories : [uncategorizedLabel]);
  // For sorting/search: the doc's categories joined into one searchable string.
  const catText = (d) => docCats(d).join(' ');

  const favGroups = $derived.by(() => {
    const q = favSearch.trim().toLowerCase();
    const list = q
      ? favorites.filter(
          (d) =>
            d.title.toLowerCase().includes(q) ||
            (d.summary || '').toLowerCase().includes(q) ||
            catText(d).toLowerCase().includes(q)
        )
      : favorites;
    // Group by category, alphabetical by category then title for a stable rail.
    return groupByCategory(
      [...list].sort(
        (a, b) => catText(a).localeCompare(catText(b)) || a.title.localeCompare(b.title)
      )
    );
  });

  function toggleGroup(cat) {
    const next = new Set(collapsed);
    if (next.has(cat)) next.delete(cat);
    else next.add(cat);
    collapsed = next;
  }

  // ---- Center pane search: matches categories + docs, grouped by category ----
  const centerGroups = $derived.by(() => {
    const q = centerSearch.trim().toLowerCase();
    if (!q) return [];
    const matched = docs.filter((d) => {
      const cat = catText(d).toLowerCase();
      return (
        cat.includes(q) ||
        d.title.toLowerCase().includes(q) ||
        (d.summary || '').toLowerCase().includes(q)
      );
    });
    return groupByCategory(matched);
  });

  // Category cards for the default browse view. `sample` is the first few doc titles —
  // a card that names what is inside beats a card that only counts it.
  const CAT_PREVIEW = 3;
  function byName(list, key) {
    if (!sortDir) return list;
    const out = [...list].sort((a, b) => String(key(a)).localeCompare(String(key(b)), undefined, { sensitivity: 'base' }));
    return sortDir === 'desc' ? out.reverse() : out;
  }
  const nextSort = { '': 'asc', asc: 'desc', desc: '' };
  const categoryCards = $derived.by(() =>
    byName(groupByCategory(docs), (g) => g.category).map((g) => ({
      category: g.category,
      count: g.docs.length,
      sample: g.docs.slice(0, CAT_PREVIEW).map((d) => d.title),
      // The same docs with their slug: on V2 each title opens its doc.
      docs: g.docs.slice(0, CAT_PREVIEW).map((d) => ({ slug: d.slug, title: d.title }))
    }))
  );

  const categoryDocs = $derived.by(() =>
    activeCategory ? byName(docs.filter((d) => docCats(d).includes(activeCategory)), (d) => d.title) : []
  );

  function openCategory(cat) {
    activeCategory = cat;
    view = 'category';
  }

  async function openDoc(slug) {
    loadingDoc = true;
    view = 'doc';
    try {
      current = await communityDocsApi.get(slug);
    } finally {
      loadingDoc = false;
    }
  }

  // Back button target: from a doc, go to its category listing if we arrived via one,
  // else back to categories; from a category listing, go to categories.
  function goBack() {
    if (view === 'doc') {
      view = activeCategory ? 'category' : 'categories';
      current = null;
    } else if (view === 'category') {
      view = 'categories';
      activeCategory = null;
    }
  }

  async function toggleFavorite(doc) {
    const next = !doc.favorited;
    await communityDocsApi.setFavorite(doc.slug, next);
    if (current && current.slug === doc.slug) current = { ...current, favorited: next };
    // Refresh both panes' favorite state cheaply.
    docs = docs.map((d) => (d.slug === doc.slug ? { ...d, favorited: next } : d));
    if (next) {
      const summary = docs.find((d) => d.slug === doc.slug);
      if (summary && !favorites.some((f) => f.slug === doc.slug))
        favorites = [{ ...summary, favorited: true }, ...favorites];
    } else {
      favorites = favorites.filter((f) => f.slug !== doc.slug);
    }
  }

  const fmtDate = (iso) => {
    try {
      return new Date(iso).toLocaleDateString();
    } catch {
      return '';
    }
  };
</script>

<!-- A doc's categories: one sunken tag per category. -->
{#snippet docCatsLine(d)}
  <span class="doc-tags">
    {#each docCats(d) as cat (cat)}<span class="doc-tag">{cat}</span>{/each}
  </span>
{/snippet}

<!-- One doc list, two skins: cards (grid, 3-line summary) or rows (dense, one line).
     Used by the category listing and by every search-result group. -->
{#snippet docItems(list)}
  {#if display === 'card'}
    <div class="doc-grid">
      {#each list as d (d.slug)}
        <button class="doc-card" onclick={() => openDoc(d.slug)}>
          <span class="doc-head">
            <span class="doc-title">{d.title}</span>
            {#if d.favorited}<span class="doc-star"><Icon name="star" size={12} /></span>{/if}
          </span>
          {#if d.summary}<span class="doc-summary">{d.summary}</span>{/if}
          <span class="doc-foot">
            {@render docCatsLine(d)}
            <span class="doc-date">{fmtDate(d.synced_at)}</span>
          </span>
        </button>
      {/each}
    </div>
  {:else}
    <ul class="doc-list">
      {#each list as d (d.slug)}
        <li>
          <button class="doc-row" onclick={() => openDoc(d.slug)}>
            <span class="row-main">
              <span class="doc-title">{d.title}</span>
              {#if d.favorited}<span class="doc-star"><Icon name="star" size={12} /></span>{/if}
              {#if d.summary}<span class="doc-summary">{d.summary}</span>{/if}
            </span>
            <span class="row-meta">
              {@render docCatsLine(d)}
              <span class="doc-date">{fmtDate(d.synced_at)}</span>
            </span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
{/snippet}

<div class="page docs-module">
  {#if loading}
    <!-- The skeleton holds the page's shape (favorites sidebar, top bar, tiles). -->
    <div class="layout docs-sk" aria-busy="true" role="status" aria-label={$t('common.loading')}>
      <aside class="fav-pane">
        <Skeleton height="36px" />
        <div class="fav-list"><Skeleton rows={4} height="20px" gap="var(--space-3)" /></div>
      </aside>
      <section class="center">
        <Skeleton height="38px" width="70%" />
        <div class="cat-grid">
          {#each [0, 1, 2, 3, 4, 5] as i (i)}
            <div class="cat-tile">
              <Skeleton height="18px" width="45%" />
              <Skeleton rows={3} height="13px" gap="var(--space-3)" />
            </div>
          {/each}
        </div>
      </section>
    </div>
  {:else}
    <div class="layout">
      <!-- LEFT PANE: favorites (persistent) -->
      <aside class="fav-pane">
        <div class="fav-head">
          <label class="solo-field docs-field fav-field">
            <Icon name="search" size={14} />
            <input
              class="search sm"
              type="search"
              placeholder={$t('communityDocs.favorites.searchPlaceholder')}
              aria-label={$t('communityDocs.favorites.searchPlaceholder')}
              bind:value={favSearch}
            />
          </label>
          <button
            class="icon-btn"
            title={$t('communityDocs.favorites.reloadTitle')}
            onclick={() => refresh()}
            disabled={refreshing}
            aria-label={$t('communityDocs.favorites.refreshAriaLabel')}
          >
            <span class:spin={refreshing}><Icon name="refresh-cw" size={14} /></span>
          </button>
        </div>
        <ErrorText error={refreshError} compact />
        <div class="fav-list">
          <div class="fav-title">
            <Icon name="star" size={12} />
            <span>{$t('communityDocs.favorites.title')}</span>
            <span class="fav-title-count">{favorites.length}</span>
          </div>
          {#if !favGroups.length}
            <EmptyState
              compact
              icon={favSearch ? 'search' : 'star'}
              description={favSearch ? $t('communityDocs.favorites.noneMatch') : $t('communityDocs.favorites.emptyHint')}
            />
          {/if}
          {#each favGroups as g (g.category)}
            <div class="fav-group">
              <button
                class="fav-cat-row"
                aria-expanded={!collapsed.has(g.category)}
                onclick={() => toggleGroup(g.category)}
              >
                <span class="chev" class:open={!collapsed.has(g.category)}><Icon name="chevron-right" size={13} /></span>
                <span class="fav-cat-name">{g.category}</span>
                <span class="fav-cat-count">{g.docs.length}</span>
              </button>
              {#if !collapsed.has(g.category)}
                {#each g.docs as d (d.slug)}
                  <button
                    class="fav"
                    class:active={current?.slug === d.slug}
                    title={d.title}
                    onclick={() => openDoc(d.slug)}
                  >
                    {d.title}
                  </button>
                {/each}
              {/if}
            </div>
          {/each}
        </div>
      </aside>

      <!-- CENTER PANE: browse -->
      <section class="center">
        {#if view === 'doc'}
          <div class="center-top">
            <button class="back" onclick={goBack}><Icon name="arrow-left" size={14} />{$t('common.back')}</button>
          </div>
          {#if loadingDoc}
            <!-- The reader's shape while the doc loads. -->
            <div class="article docs-sk-article" aria-busy="true" role="status" aria-label={$t('common.loading')}>
              <div class="article-head">
                <Skeleton height="20px" width="72px" />
                <Skeleton height="30px" width="70%" />
                <Skeleton height="16px" width="85%" />
                <Skeleton height="13px" width="200px" />
              </div>
              <Skeleton rows={7} height="15px" gap="var(--space-3)" />
            </div>
          {:else if !current}
            <EmptyState icon="file-text" title={$t('communityDocs.reader.notFound')} />
          {:else}
            {@const synced = $t('communityDocs.reader.synced', { date: '\u0001' }).split('\u0001')}
            <article class="article">
              <div class="article-head">
                <div class="article-head-row">
                  {#each docCats(current) as cat (cat)}
                    <span class="tag">{cat}</span>
                  {/each}
                  <button
                    class="star"
                    class:on={current.favorited}
                    title={current.favorited ? $t('communityDocs.reader.removeFavorite') : $t('communityDocs.reader.addFavorite')}
                    aria-pressed={current.favorited}
                    onclick={() => toggleFavorite(current)}
                  >
                    <Icon name="star" size={13} /> {current.favorited ? $t('communityDocs.reader.favorited') : $t('communityDocs.reader.favorite')}
                  </button>
                </div>
                <h1>{current.title}</h1>
                {#if current.summary}<p class="lead">{current.summary}</p>{/if}
                <p class="meta">
                  <!-- Sync icon, the date in mono (split out of the translated sentence),
                       Source with the external-link icon. -->
                  <Icon name="refresh-cw" size={13} />
                  <span>{synced[0]}<span class="meta-date">{fmtDate(current.synced_at)}</span>{synced[1] ?? ''}</span>
                  {#if current.source_url}
                    <span class="meta-sep" aria-hidden="true">·</span>
                    <a href={current.source_url} target="_blank" rel="noopener">{$t('communityDocs.reader.source')}<Icon name="external-link" size={12} /></a>
                  {/if}
                </p>
              </div>
              <!-- eslint-disable-next-line svelte/no-at-html-tags -->
              <div class="content">{@html current.body}</div>
            </article>
          {/if}
        {:else}
          <div class="browse-head">
            <h1 class="docs-title">{$t('communityDocs.title')}</h1>
            <label class="solo-field docs-field browse-field">
              <Icon name="search" size={15} />
              <input
                class="search lg"
                type="search"
                placeholder={$t('communityDocs.browse.searchPlaceholder')}
                aria-label={$t('communityDocs.browse.searchPlaceholder')}
                bind:value={centerSearch}
              />
            </label>
            <div class="seg" role="group" aria-label={$t('communityDocs.browse.display')}>
              <button
                class:active={display === 'card'}
                aria-pressed={display === 'card'}
                title={$t('communityDocs.browse.cards')}
                aria-label={$t('communityDocs.browse.cards')}
                onclick={() => (display = 'card')}><Icon name="grid" size={13} /></button
              >
              <button
                class:active={display === 'list'}
                aria-pressed={display === 'list'}
                title={$t('communityDocs.browse.list')}
                aria-label={$t('communityDocs.browse.list')}
                onclick={() => (display = 'list')}><Icon name="list" size={13} /></button
              >
            </div>
            <button
              type="button"
              class="sort"
              class:on={sortDir}
              aria-pressed={!!sortDir}
              title={$t('communityDocs.browse.sortTitle')}
              onclick={() => (sortDir = nextSort[sortDir])}
            >
              <Icon name="arrow-up-down" size={13} />
              {sortDir === 'asc' ? $t('communityDocs.browse.sortAsc') : sortDir === 'desc' ? $t('communityDocs.browse.sortDesc') : $t('communityDocs.browse.sortDefault')}
            </button>
          </div>

          {#if centerSearch.trim()}
            <!-- Search results: grouped by category -->
            {#if !centerGroups.length}
              <EmptyState icon="search" title={$t('communityDocs.browse.noMatches', { query: centerSearch })} />
            {:else}
              {#each centerGroups as g (g.category)}
                <div class="result-group">
                  <h2 class="group-title">
                    <span>{g.category}</span><em>{g.docs.length}</em>
                  </h2>
                  {@render docItems(g.docs)}
                </div>
              {/each}
            {/if}
          {:else if view === 'category'}
            <!-- Docs in the chosen category -->
            <div class="center-top">
              <!-- Back names where it goes (the categories). -->
              <button class="back" onclick={goBack}><Icon name="arrow-left" size={14} />{$t('communityDocs.categories.title')}</button>
              <h2 class="cat-heading">{activeCategory}</h2>
              <span class="cat-heading-count">
                {$t('communityDocs.category.docCount', { count: categoryDocs.length, doc: categoryDocs.length === 1 ? $t('communityDocs.category.doc') : $t('communityDocs.category.docs') })}
              </span>
            </div>
            {#if !categoryDocs.length}
              <EmptyState icon="book-spread" title={$t('communityDocs.category.noDocs')} />
            {:else}
              {@render docItems(categoryDocs)}
            {/if}
          {:else}
            <!-- Default: the categories -->
            {#if categoryCards.length}
              <h2 class="docs-section">{$t('communityDocs.categories.title')}</h2>
            {/if}
            {#if !categoryCards.length}
              <EmptyState icon="book-spread" title={$t('communityDocs.category.noDocsYet')} />
            {:else if display === 'card'}
              <div class="cat-grid">
                {#each categoryCards as c (c.category)}
                  <!-- Tile: the head opens the category (and stretches over the whole tile),
                     each title opens its doc, "+n more" opens the category. -->
                  <section class="cat-tile">
                    <button class="cat-tile-head" onclick={() => openCategory(c.category)}>
                      <span class="cat-tile-id">
                        <span class="cat-name">{c.category}</span>
                        <span class="cat-tile-count">
                          <span class="num">{c.count}</span>
                          {c.count === 1 ? $t('communityDocs.category.doc') : $t('communityDocs.category.docs')}
                        </span>
                      </span>
                      <span class="cat-go"><Icon name="arrow-right" size={14} /></span>
                    </button>
                    <span class="cat-links">
                      {#each c.docs as d (d.slug)}
                        <button class="cat-link" title={d.title} onclick={() => openDoc(d.slug)}>{d.title}</button>
                      {/each}
                    </span>
                    {#if c.count > c.docs.length}
                      <button class="cat-more-link" onclick={() => openCategory(c.category)}>
                        {$t('communityDocs.category.more', { count: c.count - c.docs.length })}
                      </button>
                    {/if}
                  </section>
                {/each}
              </div>
            {:else}
              <ul class="cat-list">
                {#each categoryCards as c (c.category)}
                  <li>
                    <button class="cat-row" onclick={() => openCategory(c.category)}>
                      <span class="row-main">
                        <span class="cat-name">{c.category}</span>
                        <span class="cat-doc">{c.sample.join(' · ')}</span>
                      </span>
                      <span class="row-meta">
                        <span class="cat-foot">
                          <em>{c.count}</em>
                          {c.count === 1 ? $t('communityDocs.category.doc') : $t('communityDocs.category.docs')}
                        </span>
                        <span class="cat-go"><Icon name="arrow-right" size={14} /></span>
                      </span>
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
          {/if}
        {/if}
      </section>
    </div>
  {/if}
</div>

<style>
  .page {
    padding: var(--space-4);
    height: 100%;
  }
  .layout {
    display: flex;
    gap: var(--space-4);
    height: 100%;
    min-height: 0;
  }

  /* Left pane */
  .fav-pane {
    width: 260px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    border-right: 1px solid var(--border);
    padding-right: var(--space-4);
    min-height: 0;
  }
  /* Stretch, not center: the refresh button takes the search field's height so the
     two line up top and bottom. */
  .fav-head {
    display: flex;
    gap: var(--space-2);
    align-items: stretch;
  }
  .fav-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
    min-height: 0;
  }
  .fav-group {
    display: flex;
    flex-direction: column;
    gap: 1px;
    margin-bottom: var(--space-2);
  }
  .fav-cat-row {
    display: flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    border: none;
    border-radius: var(--radius);
    color: var(--muted);
    padding: 6px 6px;
    cursor: pointer;
    text-align: left;
    width: 100%;
  }
  .fav-cat-row:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .chev {
    display: inline-block;
    transition: transform 0.12s ease;
    font-size: var(--text-base);
    line-height: 1;
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .fav-cat-name {
    flex: 1;
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    font-weight: var(--fw-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fav-cat-count {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .fav {
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius);
    color: var(--text);
    padding: 6px 10px 6px 22px;
    cursor: pointer;
    text-align: left;
    font-size: var(--text-base);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fav:hover {
    background: var(--surface-2);
  }
  .fav.active {
    background: var(--surface-2);
    border-color: var(--border);
  }

  /* Center pane */
  .center {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    overflow-y: auto;
  }
  .browse-head {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: var(--space-2);
  }
  .center-top {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
  }
  .cat-heading {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .cat-heading-count {
    font-size: var(--text-xs);
    color: var(--dim);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  /* Card / list toggle — same segmented control as the other library pages. */
  .seg {
    display: inline-flex;
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
    flex-shrink: 0;
  }
  .seg button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--surface);
    border: none;
    color: var(--dim);
    padding: 10px var(--space-3);
    cursor: pointer;
  }
  .seg button:hover {
    color: var(--text);
  }
  .seg button.active {
    background: var(--surface-2);
    color: var(--text);
  }
  /* Name sort: one control that cycles library order, A to Z, Z to A. */
  .sort {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    flex-shrink: 0;
    padding: 9px var(--space-3);
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--dim);
    font: inherit;
    font-size: var(--text-sm);
    white-space: nowrap;
    cursor: pointer;
  }
  .sort:hover,
  .sort.on {
    color: var(--text);
  }
  .back {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    padding: 6px var(--space-3);
    font: inherit;
    font-size: var(--text-base);
    cursor: pointer;
  }
  .back:hover {
    background: var(--surface);
  }

  /* Search inputs. The label around each one is a V2 field frame (docs-v2.css); here it
     steps aside so the input lays out as before. */
  .docs-field {
    display: contents;
  }
  /* Search inputs */
  .search {
    background: var(--surface-2, var(--surface));
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    padding: 7px 10px;
    font: inherit;
  }
  .search.sm {
    font-size: var(--text-base);
    flex: 1;
    min-width: 0;
  }
  .search.lg {
    font-size: var(--text-md);
    padding: var(--space-3) var(--space-4);
    width: 100%;
    max-width: 620px;
  }

  .icon-btn {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    width: 36px;
    flex-shrink: 0;
    cursor: pointer;
    font-size: var(--text-md);
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .icon-btn:hover:not(:disabled) {
    background: var(--surface);
  }
  .icon-btn:disabled {
    opacity: 0.6;
    cursor: default;
  }
  .icon-btn .spin {
    display: inline-block;
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* Category grid. */
  .cat-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: var(--space-3);
  }
  .cat-name {
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
    line-height: var(--lh-tight);
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The arrow only shows the card is a door — it stays quiet until hover. */
  .cat-go {
    display: inline-flex;
    color: var(--faint);
    flex-shrink: 0;
    transition:
      color var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .cat-doc {
    font-size: var(--text-sm);
    color: var(--muted);
    line-height: var(--lh-base);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cat-foot {
    display: flex;
    align-items: baseline;
    gap: 5px;
    padding-top: var(--space-2);
    border-top: var(--hairline) solid var(--border);
    font-size: var(--text-xs);
    color: var(--dim);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .cat-foot em {
    font-family: var(--mono);
    font-style: normal;
    font-size: var(--text-sm);
    color: var(--text);
  }

  /* Category list — the dense skin of the same shelf: name, sample titles, count. */
  .cat-list {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: var(--hairline) solid var(--border);
  }
  .cat-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-4);
    width: 100%;
    background: transparent;
    border: none;
    border-bottom: var(--hairline) solid var(--border);
    border-left: var(--active-rule) solid transparent;
    color: var(--text);
    padding: 12px var(--space-3);
    cursor: pointer;
    text-align: left;
    transition:
      background-color var(--dur-fast) var(--ease),
      border-left-color var(--dur-fast) var(--ease);
  }
  .cat-row:hover {
    background: var(--surface-2);
    border-left-color: var(--accent);
  }
  .cat-row .cat-name {
    flex-shrink: 0;
  }
  /* In a row the sample titles are a trailing clause; the count rule loses its filet. */
  .cat-row .cat-doc {
    font-size: var(--text-xs);
    color: var(--faint);
  }
  .cat-row .cat-foot {
    padding-top: 0;
    border-top: none;
  }
  .cat-row .cat-go {
    align-self: center;
  }
  .cat-row:hover .cat-go {
    color: var(--text-link);
    transform: translateX(2px);
  }

  /* Doc cards — title, summary, then a meta rule (categories · sync date). */
  .doc-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: var(--space-3);
  }
  .doc-card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    background: var(--surface);
    border: var(--hairline) solid var(--border);
    border-left: var(--active-rule) solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    padding: var(--space-4);
    min-height: 150px;
    cursor: pointer;
    text-align: left;
    transition:
      background-color var(--dur-fast) var(--ease),
      border-left-color var(--dur-fast) var(--ease);
  }
  .doc-card:hover {
    background: var(--surface-2);
    border-left-color: var(--accent);
  }
  .doc-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .doc-star {
    display: inline-flex;
    color: var(--amber-text, var(--amber));
    flex-shrink: 0;
  }
  .doc-star :global(svg) {
    fill: currentColor;
  }
  .doc-foot {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    margin-top: auto;
    padding-top: var(--space-2);
    border-top: var(--hairline) solid var(--border);
    font-size: var(--text-xs);
    color: var(--dim);
  }
  .doc-date {
    font-family: var(--mono);
    flex-shrink: 0;
    color: var(--faint);
  }

  /* Doc list — the dense skin: one row per doc, title then summary on the same line. */
  .doc-list {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: var(--hairline) solid var(--border);
  }
  .doc-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-4);
    width: 100%;
    background: transparent;
    border: none;
    border-bottom: var(--hairline) solid var(--border);
    border-left: var(--active-rule) solid transparent;
    color: var(--text);
    padding: 10px var(--space-3);
    cursor: pointer;
    text-align: left;
    transition:
      background-color var(--dur-fast) var(--ease),
      border-left-color var(--dur-fast) var(--ease);
  }
  .doc-row:hover {
    background: var(--surface-2);
    border-left-color: var(--accent);
  }
  .row-main {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
  }
  .row-meta {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    flex-shrink: 0;
    font-size: var(--text-xs);
    color: var(--dim);
  }

  /* Search results grouping */
  .result-group {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-bottom: var(--space-6);
  }
  .group-title {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    color: var(--dim);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .group-title em {
    font-family: var(--mono);
    font-style: normal;
    color: var(--faint);
  }
  .doc-title {
    font-size: var(--text-base);
    font-weight: var(--fw-medium);
    line-height: var(--lh-tight);
    color: var(--text);
  }
  .doc-card .doc-title {
    font-size: var(--text-md);
  }
  .doc-summary {
    font-size: var(--text-sm);
    color: var(--muted);
    line-height: var(--lh-base);
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
  }
  /* In a row the summary is a trailing clause, never a second line. */
  .row-main .doc-summary {
    display: block;
    white-space: nowrap;
    font-size: var(--text-xs);
    min-width: 0;
  }
  .row-main .doc-title {
    flex-shrink: 0;
  }

  /* Reader */
  .article {
    max-width: 760px;
  }
  .article-head {
    margin-bottom: var(--space-4);
    padding-bottom: var(--space-3);
    border-bottom: 1px solid var(--border);
  }
  .article-head-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .tag {
    display: inline-block;
    background: var(--surface-2);
    color: var(--muted);
    border-radius: var(--radius);
    padding: 2px var(--space-2);
    font-size: var(--text-xs);
  }
  .star {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--muted);
    padding: 5px 10px;
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .star:hover {
    color: var(--text);
  }
  .star.on {
    color: var(--amber-text, var(--amber));
    border-color: var(--amber);
  }
  .article-head h1 {
    margin: var(--space-2) 0 0;
    font-size: var(--text-lg);
    color: var(--text);
  }
  .lead {
    margin: var(--space-2) 0 0;
    color: var(--muted);
    font-size: var(--text-md);
  }
  .meta {
    margin: var(--space-2) 0 0;
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .meta a {
    color: var(--text);
    text-decoration: none;
  }
  .meta a:hover {
    text-decoration: underline;
  }

  /* Rendered doc body. */
  .content {
    color: var(--text);
    font-size: var(--text-base);
    line-height: 1.65;
  }
  .content :global(h2) {
    font-size: var(--text-md);
    margin: var(--space-6) 0 var(--space-2);
    color: var(--text);
  }
  .content :global(h3) {
    font-size: var(--text-md);
    margin: var(--space-4) 0 var(--space-1);
    color: var(--text);
  }
  .content :global(p) {
    margin: var(--space-2) 0;
  }
  .content :global(ul),
  .content :global(ol) {
    margin: var(--space-2) 0;
    padding-left: var(--space-6);
  }
  .content :global(li) {
    margin: var(--space-1) 0;
  }
  .content :global(a) {
    color: var(--text);
  }
  .content :global(strong) {
    color: var(--text);
  }
  .content :global(table) {
    border-collapse: collapse;
    margin: var(--space-3) 0;
    font-size: var(--text-base);
  }
  .content :global(th),
  .content :global(td) {
    border: 1px solid var(--border);
    padding: 6px var(--space-3);
    text-align: left;
  }
  .content :global(th) {
    background: var(--surface-2);
    color: var(--muted);
    font-weight: var(--fw-medium);
  }
  .content :global(svg) {
    margin: var(--space-3) 0;
    color: var(--muted);
  }
  .content :global(img) {
    max-width: 100%;
    height: auto;
    border-radius: var(--radius);
  }
  .content :global(figure) {
    margin: var(--space-4) 0;
  }
  .content :global(figcaption) {
    margin-top: var(--space-1);
    color: var(--muted);
    font-size: var(--text-sm);
    line-height: 1.4;
  }
  /* Video embed: the poster is stored with the doc, the anchor opens the video on the
     provider's own site. Nothing is fetched when the doc is read, so it works offline. */
  .content :global(.otw-video) {
    max-width: 640px;
  }
  .content :global(.otw-video a) {
    position: relative;
    display: block;
    line-height: 0;
    overflow: hidden;
    border-radius: var(--radius);
    text-decoration: none;
  }
  .content :global(.otw-video img) {
    display: block;
    width: 100%;
    border-radius: 0;
  }
  .content :global(.otw-video a:has(img)::before) {
    content: '';
    position: absolute;
    top: 50%;
    left: 50%;
    width: 62px;
    height: 42px;
    transform: translate(-50%, -50%);
    border-radius: 10px;
    background: rgba(17, 17, 17, 0.72);
    transition: background 0.15s ease;
  }
  .content :global(.otw-video a:has(img)::after) {
    content: '';
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-38%, -50%);
    border-style: solid;
    border-width: 9px 0 9px 15px;
    border-color: transparent transparent transparent #fff;
  }
  .content :global(.otw-video a:hover:has(img)::before) {
    background: rgba(196, 32, 32, 0.92);
  }

  .star.on :global(svg) {
    fill: currentColor;
  }
  /* Below the desktop band the reader column is narrow: running text breaks long words and
     links, code and tables scroll inside their own block, and a list row wraps its title,
     summary and meta instead of running off the side. */
  @media (max-width: 1099px) {
    .content { overflow-wrap: anywhere; }
    .content :global(pre), .content :global(table) { display: block; max-width: 100%; overflow-x: auto; }
    .content :global(table) { overflow-wrap: normal; }
    .doc-row, .cat-row { flex-wrap: wrap; }
    .row-main { flex-wrap: wrap; flex: 1 1 auto; }
    .row-main .doc-title, .cat-row .cat-name { flex-shrink: 1; min-width: 0; overflow-wrap: anywhere; }
    .row-main .doc-summary, .cat-row .cat-doc { white-space: normal; overflow-wrap: anywhere; }
    .row-meta { flex-shrink: 1; min-width: 0; margin-left: auto; }
  }
  @media (max-width: 767px) {
    .back, .star, .seg button, .icon-btn { min-height: 44px; }
    .fav, .fav-cat-row { min-height: 44px; }
    .page { height: 100%; min-height: 0; overflow-y: auto; padding-bottom: calc(80px + env(safe-area-inset-bottom)); }
    .layout { height: auto; flex-direction: column; min-height: 0; }
    .fav-pane { width: 100%; flex: none; min-height: 0; padding: 0 0 var(--space-3); border-right: 0; border-bottom: 1px solid var(--border); }
    .fav-list { overflow: visible; }
    .fav-cat-name, .fav { overflow: visible; white-space: normal; overflow-wrap: anywhere; }
    .center { flex: none; overflow: visible; }
    .browse-head, .center-top, .article-head-row { flex-wrap: wrap; }
    .search { min-width: 0; max-width: 100%; }
    .cat-grid, .doc-grid { grid-template-columns: minmax(0, 1fr); }
    .cat-name, .cat-doc, .doc-title, .doc-summary { overflow: visible; white-space: normal; overflow-wrap: anywhere; text-overflow: clip; }
    .content :global(pre), .content :global(table) { display: block; max-width: 100%; overflow-x: auto; }
    .content :global(pre) { white-space: pre-wrap; overflow-wrap: anywhere; }
  }
</style>
