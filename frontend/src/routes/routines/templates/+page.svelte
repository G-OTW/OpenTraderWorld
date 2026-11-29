<script>
  // Templates — the authoring half of the Routines module.
  //
  // Two panes: categories on the left, the selected category's templates on the right.
  // A trading day is structured by phase (pre-market, in session, post-mortem, week
  // review…), so the category list is the page's spine — picking one narrows the right
  // pane instead of scrolling through every template at once. Each category carries its
  // template count as a badge, so the shape of the library is readable without clicking.
  //
  // "All" stays available as the first entry, and it is the only view that groups: it
  // prints a category heading before each run so a flat read is still organised.
  //
  // Categories are managed inline here rather than in a settings screen — they exist only
  // to organise templates, so they belong next to them.
  import { onMount } from 'svelte';
  import ModuleNav from '$lib/ui/ModuleNav.svelte';
  import TemplateEditor from '$lib/modules/routines/TemplateEditor.svelte';
  import CategoryManager from '$lib/ui/CategoryManager.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { pref } from '$lib/prefs.svelte.js';
  import {
    traderApi,
    describeSchedule,
    describeWindow,
    nextOccurrences
  } from '$lib/modules/routines/api.js';
  import { t, locale } from '$lib/i18n';

  const NAV_LINKS = [
    { href: '/routines', icon: 'check-square', key: 'routines.nav.board' },
    { href: '/routines/templates', icon: 'clipboard-list', key: 'routines.nav.templates' }
  ];

  let rows = $state([]); // [{ routine, items }]
  let categories = $state([]);
  let loading = $state(true);
  let error = $state('');

  let showEditor = $state(false);
  let editingId = $state(null);
  let presetCategoryId = $state(null);
  let showCategories = $state(false);

  // 'all' | a category id | 'none' (uncategorised)
  let selected = $state('all');
  let search = $state('');
  let expanded = $state(new Set()); // template ids whose checklist is unfolded

  onMount(load);

  async function load() {
    loading = true;
    error = '';
    try {
      const r = await traderApi.listRoutines();
      rows = r.routines;
      categories = r.categories;
      // A category deleted elsewhere must not leave the page filtered to nothing.
      if (selected !== 'all' && selected !== 'none' && !categories.some((c) => c.id === selected)) {
        selected = 'all';
      }
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  // Search spans everything a template is made of — its name, its description and its
  // steps — so "max loss" finds the template containing that step, not just one named it.
  // It applies before the category split, so the sidebar counts reflect what a search
  // actually leaves behind rather than advertising rows the right pane won't show.
  const searched = $derived.by(() => {
    const q = search.trim().toLowerCase();
    if (!q) return rows;
    return rows.filter(({ routine, items }) =>
      [routine.name, routine.description, ...items.map((i) => i.label)]
        .filter(Boolean)
        .join(' ')
        .toLowerCase()
        .includes(q)
    );
  });

  const countFor = (id) =>
    searched.filter(({ routine }) =>
      id === 'none' ? !routine.category_id : routine.category_id === id
    ).length;

  const looseCount = $derived(countFor('none'));

  // The sidebar: All, every category, then Uncategorised when anything landed there.
  const sideItems = $derived.by(() => {
    const out = [
      { id: 'all', name: $t('routines.templates.allCategories'), color: '', count: searched.length }
    ];
    for (const c of categories) {
      out.push({ id: c.id, name: c.name, color: c.color, count: countFor(c.id) });
    }
    if (looseCount > 0) {
      out.push({
        id: 'none',
        name: $t('routines.templates.uncategorised'),
        color: '',
        count: looseCount
      });
    }
    return out;
  });

  const catById = $derived(new Map(categories.map((c) => [c.id, c])));

  // The right pane. On "All" it is grouped with a heading per category; on a single
  // category it is one flat run, since the heading would just repeat the sidebar.
  const panes = $derived.by(() => {
    if (selected === 'all') {
      const out = [];
      for (const c of categories) {
        const list = searched.filter(({ routine }) => routine.category_id === c.id);
        if (list.length > 0) out.push({ category: c, rows: list });
      }
      const loose = searched.filter(({ routine }) => !routine.category_id);
      if (loose.length > 0) out.push({ category: null, rows: loose });
      return out;
    }
    const list = searched.filter(({ routine }) =>
      selected === 'none' ? !routine.category_id : routine.category_id === selected
    );
    return [{ category: catById.get(selected) ?? null, rows: list, flat: true }];
  });

  const visibleCount = $derived(panes.reduce((n, p) => n + p.rows.length, 0));
  const selectedName = $derived(
    selected === 'all'
      ? $t('routines.templates.allCategories')
      : selected === 'none'
        ? $t('routines.templates.uncategorised')
        : (catById.get(selected)?.name ?? '')
  );

  function openNew(categoryId = null) {
    editingId = null;
    // Creating from inside a category pre-selects it — the obvious intent.
    presetCategoryId =
      categoryId ?? (selected !== 'all' && selected !== 'none' ? selected : null);
    showEditor = true;
  }
  function openEdit(id) {
    editingId = id;
    presetCategoryId = null;
    showEditor = true;
  }

  function toggleExpand(id) {
    // A Set in a $state rune must be reassigned to trigger reactivity.
    const next = new Set(expanded);
    next.has(id) ? next.delete(id) : next.add(id);
    expanded = next;
  }

  async function toggleActive(routine) {
    try {
      await traderApi.updateRoutine(routine.id, { active: !routine.active });
      await load();
    } catch (e) {
      error = e.message;
    }
  }

  async function duplicate(routine) {
    try {
      await traderApi.duplicateRoutine(routine.id, `${routine.name} (copy)`);
      await load();
    } catch (e) {
      error = e.message;
    }
  }

  // Deleting a template takes its tick history with it.
  let confirmOpen = $state(false);
  let pendingDelete = $state(null);

  function del(routine) {
    pendingDelete = routine;
    confirmOpen = true;
  }
  async function confirmDelete() {
    const r = pendingDelete;
    pendingDelete = null;
    if (!r) return;
    try {
      await traderApi.deleteRoutine(r.id);
      await load();
    } catch (e) {
      error = e.message;
    }
  }

  // ── Drag & drop reorder ──
  // Position is one global order (the board and "All" both follow it), so a move splices
  // the full list and sends every id. A drop only lands inside the dragged card's own
  // category: crossing a heading would reorder rows the regrouped view then splits apart.
  // A search hides rows, so reordering waits until it is cleared.
  const canReorder = $derived(!search.trim());
  let dragId = $state(null);
  let dropId = $state(null);

  const catOf = (id) => rows.find((r) => r.routine.id === id)?.routine.category_id ?? null;

  function onDragStart(e, routine) {
    dragId = routine.id;
    e.dataTransfer.effectAllowed = 'move';
  }
  function onDragOver(e, routine) {
    if (!dragId || dragId === routine.id || catOf(dragId) !== (routine.category_id ?? null)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    dropId = routine.id;
  }
  function onDragEnd() {
    dragId = null;
    dropId = null;
  }
  function onDrop(e, target) {
    e.preventDefault();
    const from = dragId;
    dragId = null;
    dropId = null;
    if (from && target) moveTo(from, target.id);
  }

  async function moveTo(from, to) {
    if (from === to) return;
    const list = [...rows];
    const fromIdx = list.findIndex((r) => r.routine.id === from);
    const toIdx = list.findIndex((r) => r.routine.id === to);
    if (fromIdx < 0 || toIdx < 0) return;
    const [moved] = list.splice(fromIdx, 1);
    list.splice(toIdx, 0, moved);
    rows = list; // optimistic
    try {
      await traderApi.reorderRoutines(list.map((r) => r.routine.id));
    } catch (err) {
      await load(); // load() clears the error, so it is set after the refetch
      error = err.message;
    }
  }

  // Category groups fold like the board's, persisted per user; the key is the category
  // id, or 'none' for the uncategorised run.
  const collapsedPref = pref('routines.templates.collapsed', []);
  const collapsed = $derived(
    new Set(Array.isArray(collapsedPref.value) ? collapsedPref.value : [])
  );
  function toggleGroup(key) {
    const next = new Set(collapsed);
    next.has(key) ? next.delete(key) : next.add(key);
    collapsedPref.value = [...next];
  }

  // Step notes ("How") open one at a time per step, as on the board.
  let openNotes = $state(new Set());
  function toggleNote(id) {
    const next = new Set(openNotes);
    next.has(id) ? next.delete(id) : next.add(id);
    openNotes = next;
  }

  // One date format from the app locale: the schedule and window helpers print ISO dates,
  // so their date params are formatted here before the translation fills them in.
  function fmtDate(iso) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(iso ?? '')) return iso;
    return new Date(`${iso}T00:00:00`).toLocaleDateString($locale, {
      day: 'numeric',
      month: 'short',
      year: 'numeric'
    });
  }
  const trDates = (key, p) => {
    if (!p) return $t(key);
    const q = { ...p };
    for (const k of ['date', 'from', 'to']) if (q[k]) q[k] = fmtDate(q[k]);
    return $t(key, q);
  };

  function fmtNext(iso) {
    return new Date(`${iso}T00:00:00`).toLocaleDateString($locale, {
      weekday: 'short',
      day: 'numeric',
      month: 'short'
    });
  }
</script>

{#snippet v2page()}
  <div class="toolbar">
    <ModuleNav links={NAV_LINKS} label="routines.nav.label" />
    <h1>{$t('routines.templates.title')}</h1>
    {#if !loading}<span class="chip">{rows.length}</span>{/if}
    <span class="tacts">
      <button class="tbtn" onclick={() => (showCategories = true)}>
        <Icon name="tag" size={14} /> {$t('routines.templates.manageCategories')}
      </button>
      <button class="tbtn primary" onclick={() => openNew()}>
        <Icon name="plus" size={14} /> {$t('routines.templates.newTemplate')}
      </button>
    </span>
  </div>

  <ErrorText error={error} copyable />

  {#if loading}
    <Skeleton rows={5} height="3rem" gap="var(--space-3)" />
  {:else if rows.length === 0}
    <EmptyState
      icon="clipboard-list"
      title={$t('routines.templates.emptyTitle')}
      description={$t('routines.templates.emptyBody')}
    >
      {#snippet action()}
        <button class="tbtn primary" onclick={() => openNew()}>
          {$t('routines.templates.newTemplate')}
        </button>
      {/snippet}
    </EmptyState>
  {:else}
    <div class="vlayout">
      <aside class="vside">
        <label class="tsearch">
          <Icon name="search" size={14} />
          <input
            type="search"
            placeholder={$t('routines.templates.searchPlaceholder')}
            aria-label={$t('routines.templates.searchPlaceholder')}
            bind:value={search}
          />
        </label>

        <nav class="catnav" aria-label={$t('routines.templates.manageCategories')}>
          {#each sideItems as c, ci (c.id)}
            <button
              class="vcat"
              class:on={selected === c.id}
              class:muted={c.count === 0}
              aria-current={selected === c.id ? 'true' : undefined}
              onclick={() => (selected = c.id)}
            >
              {#if c.id === 'all'}
                <span class="allic" aria-hidden="true"><Icon name="list" size={13} /></span>
              {:else}
                <span class="vdot" style:background={c.color || 'var(--text-muted)'} aria-hidden="true"></span>
              {/if}
              <span class="cname">{c.name}</span>
              <span class="vcount">{c.count}</span>
            </button>
            {#if ci === 0}<span class="hair" aria-hidden="true"></span>{/if}
          {/each}
          <span class="hair" aria-hidden="true"></span>
          <button class="vcat manage" onclick={() => (showCategories = true)}>
            <Icon name="tag" size={14} /> {$t('routines.templates.manageCategories')}
          </button>
        </nav>
      </aside>

      <div class="vmain">
        <div class="vhead">
          <h2>{selectedName}</h2>
          <span class="vmcount">{$t('routines.templates.steps2', { n: visibleCount })}</span>
        </div>

        {#if visibleCount === 0}
          <p class="vnores">
            {#if search}
              {$t('routines.templates.noMatches', { q: search })}
            {:else}
              {$t('routines.templates.categoryEmpty')}
            {/if}
          </p>
        {/if}

        {#each panes as pane (pane.category?.id ?? 'none')}
          {@const key = pane.category?.id ?? 'none'}
          {@const open = pane.flat || !collapsed.has(key)}
          {@const color = pane.category?.color || 'var(--text-muted)'}
          {#if pane.rows.length > 0}
            <section class="group">
              {#if !pane.flat}
                <h3 class="ghead">
                  <button
                    class="gtoggle"
                    onclick={() => toggleGroup(key)}
                    aria-expanded={open}
                    aria-controls="tgroup-{key}"
                  >
                    <Icon name={open ? 'chevron-down' : 'chevron-right'} size={13} />
                    <span class="sq" style:background={color} aria-hidden="true"></span>
                    <span class="gname">{pane.category?.name ?? $t('routines.templates.uncategorised')}</span>
                    <span class="gcount">{pane.rows.length}</span>
                  </button>
                </h3>
              {/if}

              {#if open}
                <div class="tsurf" id="tgroup-{key}" style:--cat={color}>
                  {#each pane.rows as { routine, items }, i (routine.id)}
                    {@const next = nextOccurrences(routine, new Date(), 3)}
                    {@const win = describeWindow(routine, trDates)}
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <article
                      class="trow"
                      class:paused={!routine.active}
                      class:dragging={dragId === routine.id}
                      class:drop-target={dropId === routine.id}
                      draggable={canReorder}
                      ondragstart={(e) => onDragStart(e, routine)}
                      ondragover={(e) => canReorder && onDragOver(e, routine)}
                      ondrop={(e) => canReorder && onDrop(e, routine)}
                      ondragend={onDragEnd}
                    >
                      <span class="vgrip" class:off={!canReorder} title={canReorder ? $t('routines.templates.dragToReorder') : undefined} aria-hidden="true">
                        {#if canReorder}<Icon name="grip-vertical" size={14} />{/if}
                      </span>
                      <button
                        class="ib xp"
                        onclick={() => toggleExpand(routine.id)}
                        aria-expanded={expanded.has(routine.id)}
                        aria-controls="steps-{routine.id}"
                        aria-label={routine.name}
                      >
                        <Icon name={expanded.has(routine.id) ? 'chevron-down' : 'chevron-right'} size={14} />
                      </button>

                      <div class="tbody">
                        <div class="tline">
                          <button class="vname" onclick={() => toggleExpand(routine.id)} tabindex="-1">{routine.name}</button>
                          <span class="chip">{$t('routines.templates.steps', { n: items.length })}</span>
                          {#if !routine.active}
                            <span class="chip warn">{$t('routines.templates.paused')}</span>
                          {/if}
                        </div>
                        {#if routine.description}
                          <div class="vdesc">{routine.description}</div>
                        {/if}
                        <div class="vmeta">
                          <span class="vsched">
                            <Icon name="repeat" size={13} />
                            {describeSchedule(routine, trDates)}
                          </span>
                          {#if win}<span class="win">{win}</span>{/if}
                          {#if routine.active && next.length > 0}
                            <span class="sep" aria-hidden="true"></span>
                            <span class="win">{$t('routines.templates.next')}</span>
                            {#each next as d (d)}<span class="dchip">{fmtNext(d)}</span>{/each}
                          {/if}
                        </div>

                        {#if expanded.has(routine.id)}
                          <div class="steps" id="steps-{routine.id}">
                            {#if routine.notes}
                              <!-- Sanitised server-side at write time (ammonia allowlist). -->
                              <div class="vnotes">{@html routine.notes}</div>
                            {/if}
                            <ol>
                              {#each items as it, n (it.id)}
                                <li>
                                  <div class="vsline">
                                    <span class="vsn">{String(n + 1).padStart(2, '0')}</span>
                                    <span class="vstext">{it.label}</span>
                                    {#if it.url}
                                      <a href={it.url} target="_blank" rel="noopener noreferrer nofollow">
                                        <Icon name="external-link" size={11} />
                                        {it.link_label || $t('routines.templates.openLink')}
                                      </a>
                                    {/if}
                                    {#if it.note}
                                      <button
                                        class="chip how"
                                        onclick={() => toggleNote(it.id)}
                                        aria-expanded={openNotes.has(it.id)}
                                        aria-controls="tnote-{it.id}"
                                      >
                                        {$t('routines.page.how')}
                                      </button>
                                    {/if}
                                  </div>
                                  {#if it.note && openNotes.has(it.id)}
                                    <div class="vsnote" id="tnote-{it.id}">{@html it.note}</div>
                                  {/if}
                                </li>
                              {/each}
                            </ol>
                          </div>
                        {/if}
                      </div>

                      <span class="acts">
                        <!-- Touch has no reliable drag: the same move by tap, one step at a time. -->
                        {#if canReorder}
                          <button
                            class="ib move"
                            disabled={i === 0}
                            title={$t('dashboard.moveUp')}
                            aria-label="{$t('dashboard.moveUp')}: {routine.name}"
                            onclick={() => moveTo(routine.id, pane.rows[i - 1].routine.id)}
                          >
                            <Icon name="arrow-up" size={15} />
                          </button>
                          <button
                            class="ib move"
                            disabled={i === pane.rows.length - 1}
                            title={$t('dashboard.moveDown')}
                            aria-label="{$t('dashboard.moveDown')}: {routine.name}"
                            onclick={() => moveTo(routine.id, pane.rows[i + 1].routine.id)}
                          >
                            <Icon name="arrow-down" size={15} />
                          </button>
                        {/if}
                        <button
                          class="ib"
                          title={routine.active ? $t('routines.templates.pause') : $t('routines.templates.resume')}
                          aria-label={routine.active ? $t('routines.templates.pause') : $t('routines.templates.resume')}
                          onclick={() => toggleActive(routine)}
                        >
                          <Icon name={routine.active ? 'eye' : 'eye-off'} size={15} />
                        </button>
                        <button class="ib" title={$t('routines.templates.duplicate')} aria-label={$t('routines.templates.duplicate')} onclick={() => duplicate(routine)}>
                          <Icon name="copy" size={15} />
                        </button>
                        <button class="ib" title={$t('common.edit')} aria-label={$t('common.edit')} onclick={() => openEdit(routine.id)}>
                          <Icon name="pencil" size={15} />
                        </button>
                        <button class="ib del" title={$t('common.delete')} aria-label={$t('common.delete')} onclick={() => del(routine)}>
                          <Icon name="trash" size={15} />
                        </button>
                      </span>
                    </article>
                  {/each}
                </div>
              {/if}
            </section>
          {/if}
        {/each}
      </div>
    </div>
  {/if}
{/snippet}

<div class="page v2">
  {@render v2page()}
</div>

<TemplateEditor
  bind:open={showEditor}
  routineId={editingId}
  {categories}
  {presetCategoryId}
  onsaved={load}
/>

<CategoryManager bind:open={showCategories} {categories} api={traderApi} onsaved={load} />

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('routines.editor.deleteTemplate')}
  message={$t('routines.editor.confirmDelete')}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={confirmDelete}
  oncancel={() => (pendingDelete = null)}
/>

<style>
  .page {
    height: 100%;
    padding: var(--space-6);
    overflow-y: auto;
  }

  .cname {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Room under the last card for the floating search and assistant shortcuts. */
  @media (max-width: 767px) {
    .page {
      padding-bottom: calc(80px + env(safe-area-inset-bottom));
    }
  }

  /* ── Design (ProjectSpecs/design/otw/routines-templates/TEMPLATES.md) ── */
  .page.v2 {
    padding: var(--space-3);
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    margin-bottom: 14px;
  }
  .toolbar :global(.modnav) {
    margin: 0;
  }
  .toolbar h1 {
    margin: 0 0 0 6px;
    font-size: 22px;
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-title);
    color: var(--text-primary);
  }
  .tacts {
    margin-left: auto;
    display: inline-flex;
    gap: 6px;
  }
  .tbtn {
    font: inherit;
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    height: 32px;
    padding: 0 var(--space-3);
    border: 0;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--ring-surface);
    display: inline-flex;
    align-items: center;
    gap: 7px;
    cursor: pointer;
  }
  .tbtn:hover {
    background: var(--bg-subtle);
  }
  .tbtn.primary {
    background: var(--primary);
    color: var(--primary-fg);
    box-shadow: none;
  }
  .tbtn.primary :global(svg) {
    color: var(--accent);
  }
  .tbtn.primary:hover {
    background: var(--primary);
    filter: brightness(1.15);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
    padding: 0 6px;
    border-radius: 5px;
    color: var(--neutral-chip);
    background: var(--neutral-chip-bg);
    white-space: nowrap;
    flex: none;
  }
  .chip.warn {
    color: var(--warn);
    background: var(--warn-bg);
  }

  .vlayout {
    display: flex;
    gap: var(--space-3);
    align-items: flex-start;
  }
  .vside {
    flex: 0 0 232px;
    position: sticky;
    top: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .tsearch {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 36px;
    padding: 0 10px;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-muted);
    transition:
      background-color var(--dur-fast) ease,
      transform var(--dur-fast) ease;
  }
  .tsearch:focus-within {
    background: var(--field-bg-focus);
    color: var(--field-accent);
    transform: scale(var(--focus-scale));
  }
  .tsearch input,
  .tsearch input:focus {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0 !important;
    background: transparent !important;
    font: inherit;
    font-size: var(--text-13);
    color: var(--text-primary);
    caret-color: var(--field-accent);
  }
  .tsearch input::placeholder {
    color: var(--text-muted);
  }
  .catnav {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: var(--space-2);
    border-radius: 16px;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  .hair {
    height: 1px;
    margin: 6px;
    background: var(--border-subtle);
  }
  .vcat {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 32px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
  }
  .vcat:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  .vcat.on {
    background: var(--otw-frost);
    color: var(--otw-abyss);
    font-weight: var(--weight-semibold);
  }
  .vcat.muted:not(.on) {
    color: var(--text-muted);
  }
  .allic {
    display: inline-flex;
    color: var(--text-link);
  }
  .vdot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex: none;
  }
  .vcount {
    margin-left: auto;
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
  }

  .vmain {
    flex: 1;
    min-width: 0;
  }
  .vhead {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin: 2px var(--space-1) var(--space-3);
  }
  .vhead h2 {
    margin: 0;
    font-size: var(--text-16);
    font-weight: var(--weight-semibold);
  }
  .vmcount {
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  .vnores {
    margin: 0 0 var(--space-4);
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-muted);
  }

  .group {
    margin-bottom: var(--space-4);
  }
  .ghead {
    margin: 0 var(--space-1) var(--space-2);
  }
  .gtoggle {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: 2px var(--space-1);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    cursor: pointer;
  }
  .gtoggle :global(svg) {
    color: var(--text-muted);
  }
  .gtoggle:hover {
    background: var(--bg-sunken);
  }
  .sq {
    width: 10px;
    height: 10px;
    border-radius: 3px;
    flex: none;
  }
  .gname {
    font-size: 15px;
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
  }
  .gcount {
    font-family: var(--font-mono);
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  /* One surface per category, the category colour as a 3px line inside its left edge. */
  .tsurf {
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow:
      var(--ring-surface),
      inset 3px 0 0 var(--cat);
    overflow: hidden;
  }
  .trow {
    display: grid;
    grid-template-columns: 20px 22px minmax(0, 1fr) auto;
    gap: 0 var(--space-2);
    align-items: start;
    padding: 14px var(--space-3) 14px 10px;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  .trow:last-child {
    box-shadow: none;
  }
  .trow:hover {
    background: var(--bg-subtle);
  }
  .trow.paused .tbody {
    opacity: 0.62;
  }
  .trow[draggable='true'] {
    cursor: grab;
  }
  .trow.dragging {
    opacity: 0.5;
  }
  .trow.drop-target {
    background: var(--bg-selected);
    box-shadow: inset 0 2px 0 var(--otw-teal);
  }
  .vgrip {
    display: inline-flex;
    padding-top: 3px;
    padding-left: 3px;
    color: var(--chart-zero);
  }
  .ib {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }
  .ib:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  .ib.xp {
    width: 22px;
    height: 22px;
    margin-top: 1px;
  }
  .ib.del {
    color: var(--down);
  }
  .ib:disabled {
    opacity: 0.35;
    pointer-events: none;
  }
  .ib.move {
    display: none;
  }
  .tbody {
    min-width: 0;
  }
  .tline {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
    min-height: 24px;
  }
  .vname {
    padding: 0;
    border: 0;
    background: transparent;
    font: inherit;
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    color: var(--text-primary);
    text-align: left;
    cursor: pointer;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .vdesc {
    margin-top: 2px;
    font-size: 12.5px;
    color: var(--text-muted);
  }
  .vmeta {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
    margin-top: var(--space-2);
    font-size: 12.5px;
  }
  .vsched {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-link);
    font-weight: var(--weight-medium);
  }
  .win {
    color: var(--text-muted);
  }
  .sep {
    width: 1px;
    height: 14px;
    margin: 0 2px;
    background: var(--border);
  }
  .dchip {
    font-family: var(--font-mono);
    font-size: var(--text-11);
    line-height: 20px;
    padding: 0 6px;
    border-radius: 5px;
    color: var(--text-secondary);
    background: var(--bg-sunken);
    white-space: nowrap;
  }
  .acts {
    display: inline-flex;
    gap: 2px;
  }

  /* Expanded: the steps in a sunken panel. */
  .steps {
    margin: var(--space-3) 0 2px;
    padding: 6px;
    border-radius: 10px;
    background: var(--bg-subtle);
  }
  .trow:hover .steps {
    background: var(--bg-surface);
  }
  .vnotes {
    padding: 6px var(--space-2) var(--space-2);
    font-size: var(--text-13);
    color: var(--text-muted);
  }
  .vnotes :global(p) {
    margin: 0 0 var(--space-1);
  }
  .vnotes :global(ul),
  .vnotes :global(ol) {
    margin: 0;
    padding-left: var(--space-4);
  }
  .vnotes :global(a) {
    color: var(--text-link);
  }
  .steps ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .steps li {
    padding: 0 var(--space-2);
    border-radius: 7px;
  }
  .vsline {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 34px;
  }
  .vsn {
    flex: none;
    width: 16px;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    color: var(--text-muted);
  }
  .vstext {
    min-width: 0;
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  .vsline a {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: var(--text-12);
    color: var(--text-link);
    text-decoration: none;
  }
  .vsline a:hover {
    text-decoration: underline;
  }
  .chip.how {
    margin-left: auto;
    border: 0;
    cursor: pointer;
    color: var(--otw-abyss);
    background: var(--otw-frost);
  }
  .vsnote {
    padding: 0 0 var(--space-2) 26px;
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  .vsnote :global(p) {
    margin: 0;
  }
  .vsnote :global(ul),
  .vsnote :global(ol) {
    margin: 0;
    padding-left: var(--space-4);
  }

  /* Dark: frost fills read as deep teal with the mint ink (same pairs as the rail). */
  :global([data-theme='dark']) .vcat.on,
  :global([data-theme='dark']) .chip.how {
    background: var(--bg-selected);
    color: var(--text-on-band-accent);
  }
  :global([data-theme='dark']) .tbtn.primary :global(svg) {
    color: inherit;
  }
  :global([data-theme='dark']) .vcat.on .vcount {
    color: var(--text-on-band-accent);
  }

  /* Touch: the tap move buttons replace the drag grip; 44px targets. */
  @media (max-width: 767px), (hover: none) and (max-width: 1099px) {
    .vgrip {
      visibility: hidden;
    }
    .ib.move {
      display: inline-flex;
    }
  }
  @media (max-width: 900px) {
    .vlayout {
      flex-direction: column;
      align-items: stretch;
    }
    .vside {
      position: static;
      flex: none;
    }
    .catnav {
      flex-direction: row;
      flex-wrap: wrap;
    }
    .catnav .hair {
      display: none;
    }
    .vcat {
      min-height: 44px;
    }
    .trow {
      grid-template-columns: 0 22px minmax(0, 1fr);
    }
    .acts {
      grid-column: 2 / -1;
      justify-content: flex-end;
      flex-wrap: wrap;
    }
    .ib {
      width: 44px;
      height: 44px;
    }
    .ib.xp {
      width: 22px;
      height: 44px;
      margin-top: -10px;
    }
    .tacts {
      margin-left: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .tsearch:focus-within {
      transform: none;
    }
  }
</style>
