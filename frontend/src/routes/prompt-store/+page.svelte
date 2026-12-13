<script>
  // PromptStore module. A grid of prompt vignettes (name, tags, last-saved). A top
  // search bar filters by name/tag/body; quick filters isolate thumbs-up / thumbs-down
  // prompts. Each vignette carries thumb voting and edit / duplicate / delete quick
  // actions. The "+" (or Edit) opens a modal editor with tag chips and (when editing
  // an existing prompt) its version history with rollback. View/filter state is
  // persisted per-browser.
  import Icon from '$lib/ui/Icon.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import PromptForm from '$lib/modules/prompt-store/PromptForm.svelte';
  import VersionHistory from '$lib/modules/prompt-store/VersionHistory.svelte';
  import { promptsApi, fmtDate } from '$lib/modules/prompt-store/api.js';
  import { t, intlLocale } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import { onMount } from 'svelte';
  import '$lib/modules/prompt-store/prompts-v2.css';

  // Max tag chips shown on a vignette before collapsing into a "+N" badge.
  const TAG_LIMIT = 3;

  let prompts = $state([]);
  let allTags = $state([]);
  let loading = $state(true);

  let search = $state('');
  let vote = $state('all'); // 'all' | 'up' | 'down'
  let tagFilter = $state('all'); // 'all' or a tag string

  let showForm = $state(false);
  let editing = $state(null);

  let showHistory = $state(false);

  let confirmOpen = $state(false);
  let pendingDelete = $state(null);

  // ── Persisted view prefs ──
  const PREFS_KEY = 'otw.prompt-store.prefs.v1';
  let prefsLoaded = false;
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the view is never echoed back as a write.
  let stored = '';

  function loadPrefs(p) {
    p = p && typeof p === 'object' ? p : {};
    if (typeof p.search === 'string') search = p.search;
    if (p.vote === 'all' || p.vote === 'up' || p.vote === 'down') vote = p.vote;
    if (typeof p.tagFilter === 'string') tagFilter = p.tagFilter;
  }
  function checkTag() {
    if (tagFilter !== 'all' && !allTags.includes(tagFilter)) tagFilter = 'all';
  }

  // The stored view may arrive from the server after the page restored it. It only
  // arrives when nothing was written here first (a local write wins), so it applies as is.
  $effect(() =>
    onPref(PREFS_KEY, (p) => {
      if (!prefsLoaded) return; // the restore in onMount reads it itself
      loadPrefs(p);
      checkTag();
      stored = JSON.stringify({ search, vote, tagFilter });
    })
  );
  $effect(() => {
    const snapshot = { search, vote, tagFilter };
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
    checkTag();
    stored = JSON.stringify({ search, vote, tagFilter });
    prefsLoaded = true;
    loading = false;
  });

  async function reload() {
    [prompts, allTags] = await Promise.all([promptsApi.list(), promptsApi.tags()]);
  }

  const filtered = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return prompts.filter((p) => {
      if (vote === 'up' && p.vote !== 1) return false;
      if (vote === 'down' && p.vote !== -1) return false;
      if (tagFilter !== 'all' && !p.tags.includes(tagFilter)) return false;
      if (!q) return true;
      return (
        p.name.toLowerCase().includes(q) ||
        p.tags.some((tg) => tg.toLowerCase().includes(q)) ||
        p.body.toLowerCase().includes(q)
      );
    });
  });

  const upCount = $derived(prompts.filter((p) => p.vote === 1).length);
  const downCount = $derived(prompts.filter((p) => p.vote === -1).length);

  // ── Actions ──
  function openAdd() {
    editing = null;
    showForm = true;
  }
  function openEdit(p) {
    editing = p;
    showForm = true;
  }
  async function submitPrompt(input) {
    if (editing) await promptsApi.update(editing.id, input);
    else await promptsApi.add(input);
    showForm = false;
    editing = null;
    await reload();
  }
  // Open the version-history modal (on top of the form) for the prompt being edited.
  function openHistory() {
    showHistory = true;
  }
  // After a rollback: refresh the grid and re-point `editing` at the updated prompt so
  // the still-open form shows the restored content.
  async function afterRollback(updated) {
    showHistory = false;
    await reload();
    if (updated) editing = prompts.find((p) => p.id === updated.id) ?? updated;
  }
  async function toggleVote(p, dir) {
    const next = p.vote === dir ? 0 : dir; // clicking the active thumb clears it
    await promptsApi.setVote(p.id, next);
    p.vote = next; // optimistic; list order unaffected by vote
  }
  async function duplicate(p) {
    await promptsApi.duplicate(p.id);
    await reload();
  }
  function askDelete(p) {
    pendingDelete = p;
    confirmOpen = true;
  }
  async function confirmDelete() {
    if (!pendingDelete) return;
    await promptsApi.remove(pendingDelete.id);
    pendingDelete = null;
    await reload();
  }

  // Saved date as digits (dd/mm/yyyy in day-first locales).
  function savedDate(iso) {
    const d = iso ? new Date(iso) : null;
    if (!d || isNaN(d)) return fmtDate(iso);
    return d.toLocaleDateString($intlLocale, { day: '2-digit', month: '2-digit', year: 'numeric' });
  }

  async function copyBody(p) {
    try {
      await navigator.clipboard.writeText(p.body);
    } catch {
      /* clipboard unavailable: silent */
    }
  }
</script>

<div class="page prompts-module">
  <header class="top">
    <div class="ttl">
      <h1>{$t('promptStore.title')}</h1>
      {#if !loading}
        <span class="count"><span class="num">{prompts.length}</span> {prompts.length === 1 ? $t('promptStore.countOne') : $t('promptStore.countMany')}</span>
      {/if}
    </div>
    <div class="tools">
      <label class="searchbox solo-field">
        <Icon name="search" size={14} />
        <input class="search" type="search" placeholder={$t('promptStore.searchPlaceholder')} aria-label={$t('promptStore.searchPlaceholder')} bind:value={search} />
      </label>
      <div class="seg" role="group" aria-label={$t('promptStore.filter.label')}>
        <button class:active={vote === 'all'} aria-pressed={vote === 'all'} onclick={() => (vote = 'all')}>{$t('promptStore.filter.all')}</button>
        <button class:active={vote === 'up'} aria-pressed={vote === 'up'} onclick={() => (vote = 'up')} title={$t('promptStore.filter.up')} aria-label={$t('promptStore.filter.up')}>
          <Icon name="thumbs-up" size={13} /> <span class="cnt">{upCount}</span>
        </button>
        <button class:active={vote === 'down'} aria-pressed={vote === 'down'} onclick={() => (vote = 'down')} title={$t('promptStore.filter.down')} aria-label={$t('promptStore.filter.down')}>
          <Icon name="thumbs-down" size={13} /> <span class="cnt">{downCount}</span>
        </button>
      </div>
      <button class="primary add" onclick={openAdd}><Icon name="plus" size={14} /> {$t('promptStore.addPrompt')}</button>
    </div>
  </header>

  {#if allTags.length}
    <nav class="tag-rail" aria-label={$t('promptStore.tags')}>
      <button class="pill" class:active={tagFilter === 'all'} aria-pressed={tagFilter === 'all'} onclick={() => (tagFilter = 'all')}>
        {$t('promptStore.filter.allTags')}
      </button>
      {#each allTags as tg}
        <button class="pill" class:active={tagFilter === tg} aria-pressed={tagFilter === tg} onclick={() => (tagFilter = tagFilter === tg ? 'all' : tg)}>
          <Icon name="tag" size={11} /> {tg}
        </button>
      {/each}
    </nav>
  {/if}

  {#if loading}
    <!-- Skeleton cards hold the grid's shape while the prompts load. -->
    <div class="grid sk-grid" aria-busy="true" aria-label={$t('common.loading')}>
      {#each Array.from({ length: 3 }, (_, i) => i) as i (i)}
        <div class="sk-card">
          <Skeleton height="1.1rem" width="60%" />
          <Skeleton height="5.4rem" />
          <Skeleton height="0.8rem" width="35%" />
        </div>
      {/each}
    </div>
  {:else if !filtered.length}
    <div class="states">
      {#if prompts.length}
        <EmptyState icon="search" compact title={$t('promptStore.noneMatch')} />
      {:else}
        <EmptyState icon="message-square-text" title={$t('promptStore.empty')}>
          {#snippet action()}
            <button class="primary add-empty" onclick={openAdd}><Icon name="plus" size={14} /> {$t('promptStore.addPrompt')}</button>
          {/snippet}
        </EmptyState>
      {/if}
    </div>
  {:else}
    <div class="grid">
      {#each filtered as p (p.id)}
        <article class="card" class:up={p.vote === 1} class:down={p.vote === -1}>
          <div class="card-head">
            <h3 title={p.name}>{p.name}</h3>
            <div class="row-actions">
              <button class="icon" title={$t('promptStore.edit')} aria-label={$t('promptStore.edit')} onclick={() => openEdit(p)}><Icon name="pencil" size={14} /></button>
              <button class="icon" title={$t('promptStore.duplicate')} aria-label={$t('promptStore.duplicate')} onclick={() => duplicate(p)}><Icon name="copy-plus" size={14} /></button>
              <button class="icon danger" title={$t('promptStore.delete')} aria-label={$t('promptStore.delete')} onclick={() => askDelete(p)}><Icon name="trash" size={14} /></button>
            </div>
          </div>

          <button class="preview" onclick={() => openEdit(p)} title={$t('promptStore.openToEdit')}>
            {p.body || $t('promptStore.emptyBody')}
          </button>

          {#if p.tags.length}
            <div class="tags">
              {#each p.tags.slice(0, TAG_LIMIT) as tg}
                <button class="tag" onclick={() => (tagFilter = tg)}>{tg}</button>
              {/each}
              {#if p.tags.length > TAG_LIMIT}
                <span class="tag more" title={p.tags.slice(TAG_LIMIT).join(', ')}>
                  {$t('promptStore.moreTags', { n: p.tags.length - TAG_LIMIT })}
                </span>
              {/if}
            </div>
          {/if}

          <div class="card-foot">
            <div class="votes">
              <button class="vote" class:on={p.vote === 1} onclick={() => toggleVote(p, 1)} title={$t('promptStore.thumbUp')} aria-label={$t('promptStore.thumbUp')} aria-pressed={p.vote === 1}>
                <Icon name="thumbs-up" size={14} />
              </button>
              <button class="vote" class:on={p.vote === -1} onclick={() => toggleVote(p, -1)} title={$t('promptStore.thumbDown')} aria-label={$t('promptStore.thumbDown')} aria-pressed={p.vote === -1}>
                <Icon name="thumbs-down" size={14} />
              </button>
              <button class="vote" onclick={() => copyBody(p)} title={$t('promptStore.copy')} aria-label={$t('promptStore.copy')}>
                <Icon name="copy" size={14} />
              </button>
            </div>
            <span class="saved" title={$t('promptStore.versionN', { n: p.version })}>
              {$t('promptStore.savedOn', { date: savedDate(p.updated_at) })}
            </span>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</div>

<Modal bind:open={showForm} title={editing ? $t('promptStore.editTitle') : $t('promptStore.addTitle')} size="md" shell>
  {#if showForm}
    <!-- Key on id+version so a rollback (which bumps version) remounts the form with the restored content. -->
    {#key `${editing?.id ?? 'new'}:${editing?.version ?? 0}`}
      <PromptForm
        initial={editing}
        {allTags}
        onsubmit={submitPrompt}
        onhistory={openHistory}
        oncancel={() => (showForm = false)}
      />
    {/key}
  {/if}
</Modal>

<Modal bind:open={showHistory} title={editing ? $t('promptStore.history.titleFor', { name: editing.name }) : $t('promptStore.history.title')} size="md" shell>
  {#if showHistory && editing}
    <VersionHistory prompt={editing} onrolledback={afterRollback} />
  {/if}
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('promptStore.deleteTitle')}
  message={pendingDelete ? $t('promptStore.confirmDelete', { name: pendingDelete.name }) : ''}
  confirmLabel={$t('promptStore.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  shell
  onconfirm={confirmDelete}
  oncancel={() => (pendingDelete = null)}
/>

<style>
  .page {
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    height: 100%;
    min-height: 0;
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
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
    color: var(--text);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .search {
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: var(--radius);
    color: var(--text);
    padding: 7px 10px;
    font: inherit;
    font-size: var(--text-base);
    min-width: 200px;
  }
  .search::placeholder {
    color: var(--dim);
  }
  .seg {
    display: inline-flex;
    border: 0.5px solid var(--border-control);
    border-radius: var(--radius);
    overflow: hidden;
  }
  .seg button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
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
  .primary {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  /* Filter tags as a continuous hairline band, no floating rounded pills.
     The band sits on the page ground and each pill draws its own filet, so the
     empty stretch after the last tag stays page-coloured. */
  .tag-rail {
    display: flex;
    gap: 0;
    overflow-x: auto;
    overflow-y: hidden;
    flex-shrink: 0;
    scrollbar-width: thin;
    border: 0.5px solid var(--border);
    background: var(--bg);
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    background: var(--bg);
    border: none;
    border-left: 1.5px solid transparent;
    border-right: 0.5px solid var(--border);
    color: var(--muted);
    border-radius: 0;
    padding: 5px var(--space-3);
    cursor: pointer;
    font-size: var(--text-xs);
    white-space: nowrap;
    flex-shrink: 0;
    transition: background-color var(--dur-fast) var(--ease);
  }
  .pill:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .pill.active {
    background: var(--surface-2);
    border-left-color: var(--accent);
    color: var(--text);
  }
  /* Detached cards: each one a surface tile on the page ground, spaced by a real
     gutter so the grid reads as cards and not as one flat sheet. */
  .grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-3);
    padding: 2px;
    overflow-y: auto;
    align-content: start;
  }
  .card {
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-left: 1.5px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-1);
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    transition:
      border-color var(--dur-fast) var(--ease),
      box-shadow var(--dur-fast) var(--ease);
  }
  .card:hover {
    border-color: var(--border-strong);
    box-shadow: var(--shadow-2);
  }
  .card.up,
  .card.up:hover {
    border-left-color: var(--green);
  }
  .card.down,
  .card.down:hover {
    border-left-color: var(--red);
  }

  @media (max-width: 900px) {
    .grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    /* The tag band wraps instead of scrolling sideways on touch widths. */
    .tag-rail {
      flex-wrap: wrap;
      overflow: visible;
    }
    .pill {
      flex-shrink: 1;
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }
  @media (max-width: 600px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .card-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .card h3 {
    margin: 0;
    font-size: 0.84rem;
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }
  .icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    width: 26px;
    height: 26px;
    border-radius: var(--radius);
  }
  .icon:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .icon.danger:hover {
    color: var(--red);
  }
  .preview {
    text-align: left;
    background: var(--surface-2);
    border: none;
    border-radius: var(--radius);
    color: var(--muted);
    padding: var(--space-2);
    cursor: pointer;
    font-family: var(--mono);
    font-size: var(--text-xs);
    line-height: 1.4;
    display: -webkit-box;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
    white-space: pre-wrap;
    word-break: break-word;
    min-height: 3.5em;
  }
  .preview:hover {
    color: var(--text);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .tag {
    background: var(--surface-2);
    color: var(--muted);
    border: none;
    border-radius: var(--radius);
    padding: 2px var(--space-2);
    font-size: 0.7rem;
    cursor: pointer;
  }
  .tag:hover {
    color: var(--text);
  }
  .tag.more {
    cursor: default;
  }
  .tag.more:hover {
    color: var(--muted);
  }
  .card-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    margin-top: auto;
    padding-top: 2px;
  }
  .votes {
    display: flex;
    gap: 2px;
  }
  .vote {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    width: 26px;
    height: 26px;
    border-radius: var(--radius);
  }
  .vote:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .vote.on {
    color: var(--text-link);
  }
  .saved {
    color: var(--dim);
    font-family: var(--mono);
    font-size: var(--text-xs);
    flex-shrink: 0;
  }
  @media (max-width: 767px) {
    .tag-rail {
      flex-wrap: wrap;
      overflow: visible;
    }
    .pill {
      min-height: 44px;
      flex-shrink: 1;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .grid {
      grid-auto-rows: max-content;
      padding-bottom: 80px;
    }
    .card {
      min-height: max-content;
    }
    .card-head {
      flex-wrap: wrap;
    }
    .card h3 {
      flex: 1 1 100%;
      overflow: visible;
      text-overflow: clip;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .row-actions {
      width: 100%;
      justify-content: flex-end;
    }
    .icon,
    .vote,
    .tag {
      min-width: 44px;
      min-height: 44px;
    }
    .preview {
      display: block;
      flex-shrink: 0;
      overflow: visible;
      -webkit-line-clamp: unset;
      line-clamp: unset;
      overflow-wrap: anywhere;
    }
    .card-foot { flex-wrap: wrap; }
    .search { flex: 1 1 100%; min-width: 0; }
    .tools { width: 100%; }
    .seg button,
    .tools .primary { min-height: 44px; }
    .saved {
      flex: 1 1 100%;
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }
</style>
