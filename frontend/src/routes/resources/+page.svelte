<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Resources module. A bookmarks library grouped by master categories. A left rail
  // selects "All" or a single category; the toolbar holds search, a gallery/card/list
  // display toggle, and an A–Z sort toggle. All view/filter state is persisted per-browser.
  import { onMount } from 'svelte';
  import { resourcesApi, linkHost, thumbFallback } from '$lib/modules/resources/api.js';
  import ResourceForm from '$lib/modules/resources/ResourceForm.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import '$lib/modules/resources/resources-v2.css';

  let categories = $state([]);
  let resources = $state([]);
  let loading = $state(true);

  let catFilter = $state('all'); // 'all' or a category id
  let search = $state('');
  const DISPLAYS = ['gallery', 'card', 'list'];
  let display = $state('card'); // 'gallery' (big thumbnails) | 'card' | 'list'
  let sortDir = $state('asc'); // 'asc' (A–Z) | 'desc' (Z–A)

  let showForm = $state(false);
  let editing = $state(null);

  let showCatForm = $state(false);
  let editingCat = $state(null);
  let catName = $state('');

  // ── UI preferences (a user preference, kept in the database) ──
  // View/filter state survives a refresh; resources/categories live in the DB.
  const PREFS_KEY = 'otw.resources.prefs.v1';
  let prefsLoaded = false; // gate the save effect until after we restore
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the view is never echoed back as a write.
  let stored = '';

  function loadPrefs(p) {
    p = p && typeof p === 'object' ? p : {};
    if (typeof p.catFilter === 'string') catFilter = p.catFilter;
    if (typeof p.search === 'string') search = p.search;
    if (DISPLAYS.includes(p.display)) display = p.display;
    if (p.sortDir === 'asc' || p.sortDir === 'desc') sortDir = p.sortDir;
  }
  // Restored category may have been deleted since; fall back to All.
  function checkCategory() {
    if (catFilter !== 'all' && !categories.some((c) => c.id === catFilter)) catFilter = 'all';
  }

  // The stored view may arrive from the server after the page restored it. It only
  // arrives when nothing was written here first (a local write wins), so it applies as is.
  $effect(() =>
    onPref(PREFS_KEY, (p) => {
      if (!prefsLoaded) return; // the restore in onMount reads it itself
      loadPrefs(p);
      checkCategory();
      stored = JSON.stringify({ catFilter, search, display, sortDir });
    })
  );

  $effect(() => {
    const snapshot = { catFilter, search, display, sortDir };
    if (!prefsLoaded) return;
    const json = JSON.stringify(snapshot);
    if (json === stored) return;
    stored = json;
    setPref(PREFS_KEY, snapshot);
  });

  onMount(async () => {
    const first = getPref(PREFS_KEY, {});
    loadPrefs(first);
    await reload();
    // The server's copy may have replaced the browser's while the lists loaded.
    const latest = getPref(PREFS_KEY, {});
    if (latest !== first) loadPrefs(latest);
    checkCategory();
    stored = JSON.stringify({ catFilter, search, display, sortDir });
    prefsLoaded = true;
    loading = false;
  });

  async function reload() {
    [categories, resources] = await Promise.all([
      resourcesApi.listCategories(),
      resourcesApi.list()
    ]);
  }

  const catName_ = (id) => categories.find((c) => c.id === id)?.name ?? '';

  const filtered = $derived.by(() => {
    const q = search.trim().toLowerCase();
    let out = resources.filter((r) => {
      if (catFilter !== 'all' && r.category_id !== catFilter) return false;
      if (!q) return true;
      return (
        r.name.toLowerCase().includes(q) ||
        (r.description || '').toLowerCase().includes(q) ||
        catName_(r.category_id).toLowerCase().includes(q)
      );
    });
    out = [...out].sort((a, b) => a.name.localeCompare(b.name));
    if (sortDir === 'desc') out.reverse();
    return out;
  });

  const countFor = (id) => resources.filter((r) => r.category_id === id).length;
  // The "+" is drawn as an icon: the label drops its leading "+ ".
  const bare = (s) => s.replace(/^\+\s*/, '');

  // ── Resources ──
  function openAdd() {
    if (!categories.length) {
      openAddCat();
      return;
    }
    editing = null;
    showForm = true;
  }
  function openEdit(r) {
    editing = r;
    showForm = true;
  }
  async function submitResource(input) {
    if (editing) await resourcesApi.update(editing.id, input);
    else await resourcesApi.add(input);
    showForm = false;
    editing = null;
    await reload();
  }
  // Two distinct destructive actions (a resource, or a category *and all its
  // resources*) share one dialog: `pending` carries the message plus the work to run.
  let confirmOpen = $state(false);
  let pending = $state(null); // { title, message, run }

  function askConfirm(title, message, run) {
    pending = { title, message, run };
    confirmOpen = true;
  }

  async function confirmPending() {
    const p = pending;
    pending = null;
    if (!p) return;
    await p.run();
  }

  function removeResource(r) {
    askConfirm(
      $t('resources.page.deleteResource'),
      $t('resources.page.confirmDeleteResource', { name: r.name }),
      async () => {
        await resourcesApi.remove(r.id);
        await reload();
      }
    );
  }

  // ── Categories ──
  function openAddCat() {
    editingCat = null;
    catName = '';
    showCatForm = true;
  }
  function openEditCat(c) {
    editingCat = c;
    catName = c.name;
    showCatForm = true;
  }
  async function submitCat() {
    const name = catName.trim();
    if (!name) return;
    if (editingCat) await resourcesApi.updateCategory(editingCat.id, { name });
    else await resourcesApi.addCategory({ name });
    showCatForm = false;
    editingCat = null;
    await reload();
  }
  function removeCat(c) {
    askConfirm(
      $t('resources.page.deleteCategory'),
      $t('resources.page.confirmDeleteCategory', { name: c.name }),
      async () => {
        await resourcesApi.removeCategory(c.id);
        if (catFilter === c.id) catFilter = 'all';
        await reload();
      }
    );
  }
</script>

<div class="page resources-module">
  <header class="top">
    <h1>{$t('resources.page.title')}</h1>
    <div class="tools">
      <label class="searchbox solo-field">
        <Icon name="search" size={14} />
        <input
          class="search"
          type="search"
          placeholder={$t('resources.page.searchPlaceholder')}
          aria-label={$t('resources.page.searchPlaceholder')}
          bind:value={search}
        />
      </label>
      <div class="seg" role="group" aria-label={$t('resources.page.display')}>
        <button class:active={display === 'gallery'} aria-pressed={display === 'gallery'} onclick={() => (display = 'gallery')}><Icon name="image" size={13} /> {$t('resources.page.gallery')}</button>
        <button class:active={display === 'card'} aria-pressed={display === 'card'} onclick={() => (display = 'card')}><Icon name="grid" size={13} /> {$t('resources.page.cards')}</button>
        <button class:active={display === 'list'} aria-pressed={display === 'list'} onclick={() => (display = 'list')}><Icon name="list" size={13} /> {$t('resources.page.list')}</button>
      </div>
      <button
        class="ghost sort"
        onclick={() => (sortDir = sortDir === 'asc' ? 'desc' : 'asc')}
        title={$t('resources.page.toggleSort')}
      >
        <Icon name="arrow-up-down" size={13} />
        {sortDir === 'asc' ? $t('resources.page.sortAsc') : $t('resources.page.sortDesc')}
      </button>
      <button class="primary add" onclick={openAdd}>
        <Icon name="plus" size={14} />{bare($t('resources.page.addResource'))}
      </button>
    </div>
  </header>

  {#if loading}
    <!-- Skeleton the card area; the rail is chrome that fills in with the data. -->
    <div class="cards" aria-busy="true">
      {#each Array.from({ length: 6 }, (_, i) => i) as i (i)}
        <div class="sk-card">
          <Skeleton height="1.1rem" width="70%" />
          <Skeleton height="0.8rem" width="90%" />
          <Skeleton height="0.8rem" width="45%" />
        </div>
      {/each}
    </div>
  {:else}
    <div class="body">
      <nav class="rail">
        <div class="rhead">
          <span class="rtitle">{$t('resources.page.categories')}</span>
          <button class="radd" onclick={openAddCat}><Icon name="plus" size={12} />{bare($t('resources.page.addCategory'))}</button>
        </div>
        <button class="cat" class:active={catFilter === 'all'} aria-current={catFilter === 'all' ? 'true' : undefined} onclick={() => (catFilter = 'all')}>
          <Icon name="bookmark" size={13} /><span>{$t('resources.page.all')}</span><em>{resources.length}</em>
        </button>
        <div class="rsep" role="separator"></div>
        {#each categories as c}
          <div class="cat-row" class:active={catFilter === c.id}>
            <button class="cat" aria-current={catFilter === c.id ? 'true' : undefined} onclick={() => (catFilter = c.id)}>
              <span>{c.name}</span><em>{countFor(c.id)}</em>
            </button>
            <div class="cat-actions">
              <button class="icon" title={$t('resources.page.editCategory')} onclick={() => openEditCat(c)}><Icon name="pencil" size={14} /></button>
              <button class="icon" title={$t('resources.page.deleteCategory')} onclick={() => removeCat(c)}><Icon name="trash" size={14} /></button>
            </div>
          </div>
        {/each}
      </nav>

      <section class="content">
        {#if !filtered.length}
          {#if search}
            <EmptyState icon="search" compact title={$t('resources.page.noneMatchSearch')}>
              {#snippet action()}
                <button class="ghost" onclick={() => (search = '')}>{$t('common.clear')}</button>
              {/snippet}
            </EmptyState>
          {:else}
            <EmptyState icon="book" title={$t('resources.page.noneYet')}>
              {#snippet action()}
                <button class="primary add-empty" onclick={openAdd}>
                  <Icon name="plus" size={14} />{bare($t('resources.page.addResource'))}
                </button>
              {/snippet}
            </EmptyState>
          {/if}
        {:else if display === 'gallery'}
          <div class="gallery">
            {#each filtered as r (r.id)}
              {@const fb = thumbFallback(r.name)}
              <article class="gcard" class:linked={!!r.link}>
                <!-- The whole picture is the link when there is one; without a link it is
                     just the tile, so it must not look clickable. -->
                <svelte:element
                  this={r.link ? 'a' : 'div'}
                  class="gthumb"
                  href={r.link || undefined}
                  target={r.link ? '_blank' : undefined}
                  rel={r.link ? 'noopener' : undefined}
                >
                  {#if r.thumb_url}
                    <img src={r.thumb_url} alt="" loading="lazy" />
                  {:else}
                    <span class="ph res-mono" style:--h={fb.hue}>{fb.initials}</span>
                  {/if}
                </svelte:element>
                <div class="gbody">
                  <div class="card-head">
                    <h3>
                      {#if r.link}<a href={r.link} target="_blank" rel="noopener">{r.name}</a>
                      {:else}{r.name}{/if}
                    </h3>
                    <div class="row-actions">
                      <button class="icon" title={$t('resources.page.editResource')} onclick={() => openEdit(r)}><Icon name="pencil" size={14} /></button>
                      <button class="icon" title={$t('resources.page.deleteResource')} onclick={() => removeResource(r)}><Icon name="trash" size={14} /></button>
                    </div>
                  </div>
                  {#if r.description}<p class="desc">{r.description}</p>{/if}
                  <div class="gfoot">
                    <span class="tag">{catName_(r.category_id)}</span>
                    {#if r.link}<a class="host" href={r.link} target="_blank" rel="noopener" title={linkHost(r.link)}>{linkHost(r.link)}</a>{/if}
                  </div>
                </div>
              </article>
            {/each}
          </div>
        {:else if display === 'card'}
          <div class="cards">
            {#each filtered as r (r.id)}
              <article class="card" class:linked={!!r.link}>
                <div class="card-head">
                  <h3>
                    {#if r.link}<a href={r.link} target="_blank" rel="noopener">{r.name}</a>
                    {:else}{r.name}{/if}
                  </h3>
                  <div class="row-actions">
                    <button class="icon" title={$t('resources.page.editResource')} onclick={() => openEdit(r)}><Icon name="pencil" size={14} /></button>
                    <button class="icon" title={$t('resources.page.deleteResource')} onclick={() => removeResource(r)}><Icon name="trash" size={14} /></button>
                  </div>
                </div>
                <span class="tag">{catName_(r.category_id)}</span>
                <!-- The description clamps to 2 lines: the full text stays on hover. -->
                {#if r.description}<p class="desc" title={r.description}>{r.description}</p>{/if}
                {#if r.link}<a class="host" href={r.link} target="_blank" rel="noopener" title={linkHost(r.link)}>{linkHost(r.link)}</a>{/if}
              </article>
            {/each}
          </div>
        {:else}
          <ul class="list">
            {#each filtered as r (r.id)}
              {@const fb = thumbFallback(r.name)}
              <li class:linked={!!r.link}>
                <div class="li-main">
                  <span class="li-mono res-mono" style:--h={fb.hue} aria-hidden="true">{fb.initials}</span>
                  <span class="li-name">
                    {#if r.link}<a href={r.link} target="_blank" rel="noopener">{r.name}</a>
                    {:else}{r.name}{/if}
                  </span>
                  <span class="tag">{catName_(r.category_id)}</span>
                  {#if r.description}<span class="desc">{r.description}</span>{/if}
                </div>
                <div class="row-actions">
                  {#if r.link}<a class="host" href={r.link} target="_blank" rel="noopener" title={linkHost(r.link)}>{linkHost(r.link)}</a>{/if}
                  <button class="icon" title={$t('resources.page.editResource')} onclick={() => openEdit(r)}><Icon name="pencil" size={14} /></button>
                  <button class="icon" title={$t('resources.page.deleteResource')} onclick={() => removeResource(r)}><Icon name="trash" size={14} /></button>
                </div>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    </div>
  {/if}
</div>

<Modal bind:open={showForm} title={editing ? $t('resources.page.editResourceTitle') : $t('resources.page.addResourceTitle')} size="md" shell>
  <ResourceForm
    initial={editing}
    {categories}
    defaultCategoryId={catFilter === 'all' ? null : catFilter}
    onsubmit={submitResource}
    oncancel={() => (showForm = false)}
  />
</Modal>

<Modal bind:open={showCatForm} title={editingCat ? $t('resources.page.editCategoryTitle') : $t('resources.page.addCategoryTitle')} size="sm" fit shell>
  <form
    class="cat-form"
    onsubmit={(e) => {
      e.preventDefault();
      submitCat();
    }}
  >
    <label class="field">
      <span>{$t('resources.form.name')}</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={catName} autofocus placeholder={$t('resources.page.categoryNamePlaceholder')} />
    </label>
    <div class="actions modal-actions">
      <button type="button" class="ghost" onclick={() => (showCatForm = false)}>{$t('common.cancel')}</button>
      <button type="submit" class="primary">{editingCat ? $t('common.save') : $t('resources.page.addCategory')}</button>
    </div>
  </form>
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  title={pending?.title ?? ''}
  message={pending?.message ?? ''}
  confirmLabel={pending?.title ?? ''}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={confirmPending}
  oncancel={() => (pending = null)}
/>

<style>
  .page {
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    height: 100%;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: var(--text-lg);
    color: var(--text);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  /* The label is the input's wrapper; resources-v2.css makes it the field. */
  .searchbox {
    display: contents;
  }
  .search {
    background: var(--surface-2, var(--surface));
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    padding: 7px 10px;
    font: inherit;
    font-size: var(--text-base);
    min-width: 180px;
  }
  .seg {
    display: inline-flex;
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }
  .seg button {
    background: var(--surface);
    border: none;
    color: var(--muted);
    padding: 7px 10px;
    cursor: pointer;
    font-size: var(--text-sm);
  }
  .seg button.active {
    background: var(--surface-2);
    color: var(--text);
  }
  .body {
    display: flex;
    gap: var(--space-4);
    flex: 1;
    min-height: 0;
  }
  .rail {
    width: 220px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    align-content: start;
    overflow-y: auto;
  }
  .rail > .cat,
  .cat-row {
    flex: 0 0 auto;
  }
  .cat-row {
    display: flex;
    align-items: center;
    border-radius: var(--radius);
  }
  .cat-row.active,
  .cat-row:hover {
    background: var(--surface-2);
  }
  .cat {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    background: transparent;
    border: none;
    color: var(--text);
    padding: var(--space-2) 10px;
    border-radius: var(--radius);
    cursor: pointer;
    font-size: var(--text-base);
    text-align: left;
  }
  .cat.active {
    background: var(--surface-2);
  }
  /* Standalone "All" button (not wrapped in a .cat-row) keeps its own hover. */
  .rail > .cat:hover {
    background: var(--surface-2);
  }
  .cat em {
    font-style: normal;
    color: var(--muted);
    font-size: var(--text-sm);
  }
  /* On hover, swap the count badge out for the edit/delete icons. */
  .cat-row:hover .cat em {
    display: none;
  }
  .cat-actions {
    display: none;
    gap: 2px;
    padding-right: var(--space-1);
  }
  .cat-row:hover .cat-actions {
    display: flex;
  }
  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: var(--space-3);
  }
  /* Gallery: the picture carries the item, so the tiles are wider than the cards and the
     text sits under a fixed 16:9 crop — a ragged grid of mismatched images reads as noise. */
  .gallery {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: var(--space-4);
  }
  .gcard {
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: var(--radius-lg, var(--radius));
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
  .gthumb {
    display: block;
    aspect-ratio: 16 / 9;
    background: var(--surface-2);
    border-bottom: 0.5px solid var(--border);
    overflow: hidden;
  }
  .gthumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform 0.2s ease;
  }
  a.gthumb:hover img {
    transform: scale(1.03);
  }
  /* No thumbnail: initials over a colour derived from the name, so the tile still has an
     identity instead of a grey hole. */
  .ph {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    font-size: var(--text-xl, var(--text-lg));
    font-weight: var(--fw-medium);
    color: hsl(var(--h) 50% 55%);
    background: hsl(var(--h) 45% 50% / 0.15);
  }
  .gbody {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
  }
  .gbody h3 {
    margin: 0;
    font-size: var(--text-md);
    color: var(--text);
  }
  .gbody h3 a {
    color: var(--text);
    text-decoration: none;
  }
  .gbody h3 a:hover {
    color: var(--muted);
  }
  .gbody .desc {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .gfoot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    margin-top: auto;
  }
  .sk-card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: 0.5px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .card {
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: var(--radius-lg, var(--radius));
    padding: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .card-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .card h3 {
    margin: 0;
    font-size: var(--text-md);
    color: var(--text);
  }
  .card h3 a,
  .li-name a {
    color: var(--text);
    text-decoration: none;
  }
  .card h3 a:hover,
  .li-name a:hover {
    color: var(--muted);
  }
  .tag {
    align-self: flex-start;
    background: var(--surface-2);
    color: var(--muted);
    border-radius: var(--radius);
    padding: 2px var(--space-2);
    font-size: var(--text-xs);
  }
  .desc {
    margin: 0;
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .host {
    color: var(--muted);
    font-size: var(--text-sm);
    text-decoration: none;
  }
  .host:hover {
    text-decoration: underline;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }
  .list li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: 10px var(--space-2);
    border-bottom: 0.5px solid var(--border);
  }
  .li-main {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    flex-wrap: wrap;
  }
  .li-name {
    font-size: var(--text-base);
    color: var(--text);
  }
  .li-main .desc {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 360px;
  }
  .row-actions {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    flex-shrink: 0;
  }
  .cat-form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  @media (max-width: 767px) {
    /* The page is its own scroller: .module-context clips, so a page taller than it must scroll here. */
    .page { height: 100%; overflow-y: auto; }
    .body { flex: none; flex-direction: column; min-height: auto; }
    .rail { width: 100%; flex: none; overflow: visible; }
    .content { flex: none; overflow: visible; }
    .search { width: 100%; min-width: 0; }
    .cat-row .cat-actions { display: flex; }
    .cat-row .cat em { display: none; }
    /* The gallery's 300 px tile floor would overflow a 320 px screen once the page
       padding is taken off: cap it at the column width. */
    .gallery { grid-template-columns: repeat(auto-fill, minmax(min(300px, 100%), 1fr)); }
    .cards { grid-template-columns: repeat(auto-fill, minmax(min(240px, 100%), 1fr)); }
    .card h3,
    .gbody h3,
    .li-name,
    .desc { overflow-wrap: anywhere; }
    .li-main .desc { max-width: 100%; white-space: normal; }
    .list li { flex-wrap: wrap; }
    .row-actions { flex-wrap: wrap; margin-left: auto; }
    .host { display: inline-flex; align-items: center; min-height: 44px; overflow-wrap: anywhere; min-width: 0; }
    .icon { min-width: 44px; min-height: 44px; }
    .cat { min-height: 44px; }
    .tools { width: 100%; }
    .tools .primary,
    .tools .ghost,
    .seg button { min-height: 44px; }
  }
  /* Touch screens have no hover: a category's edit and delete stay visible. */
  @media (max-width: 1099px) and (hover: none) {
    .cat-row .cat-actions { display: flex; }
    .cat-row .cat em { display: none; }
  }
</style>
