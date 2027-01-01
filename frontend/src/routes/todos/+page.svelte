<script>
  // ToDo module. A task list with a check-to-complete design: open tasks first, then a
  // collapsed "done" section. Add/edit via a modal form.
  import { onMount } from 'svelte';
  import { todosApi, fmtDate, dueState } from '$lib/modules/todos/api.js';
  import TodoForm from '$lib/modules/todos/TodoForm.svelte';
  import Timeline from '$lib/modules/todos/Timeline.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import QuickReminderButton from '$lib/modules/remindme/QuickReminderButton.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { t } from '$lib/i18n';
  import { pref } from '$lib/prefs.svelte.js';
  import '$lib/modules/todos/todos-v2.css';

  let todos = $state([]);
  let loading = $state(true);

  let showForm = $state(false);
  let editing = $state(null);
  let showDone = $state(false);

  let statusFilter = $state('all'); // all | pending | done | overdue
  const statusFilters = ['all', 'pending', 'done', 'overdue'];
  let catFilter = $state('all'); // 'all' or a specific category
  let sortDir = $state('asc'); // due-date sort: 'asc' (soonest first) | 'desc'
  // Timeline selection: null | { level: 'year'|'month'|'day', y, m?, d? }
  let range = $state(null);

  // Timeline visibility, remembered across visits. Shown unless explicitly hidden.
  const TIMELINE_KEY = 'otw.todos.timeline';
  const timelinePref = pref(TIMELINE_KEY, true);
  const showTimeline = $derived(timelinePref.value !== false);
  function toggleTimeline() {
    timelinePref.value = !showTimeline;
    // Hiding the rail drops its filter, otherwise the list stays narrowed by a
    // selection the user can no longer see or clear.
    if (!showTimeline) range = null;
  }

  onMount(async () => {
    await reload();
    loading = false;
  });

  async function reload() {
    todos = await todosApi.list();
  }

  // Distinct, sorted category labels present across tasks (non-empty).
  const categories = $derived(
    [...new Set(todos.map((t) => (t.category || '').trim()).filter(Boolean))].sort()
  );

  const matchesCat = (t) => catFilter === 'all' || (t.category || '').trim() === catFilter;

  // Timeline range. An undated task is out as soon as a period is picked — it belongs to
  // no point on the axis, so showing it under "March" would be a lie.
  function matchesRange(t) {
    if (range === null) return true;
    if (!t.due_date) return false;
    const [y, m, d] = t.due_date.split('-').map(Number);
    if (y !== range.y) return false;
    if (range.level === 'year') return true;
    if (m !== range.m) return false;
    return range.level === 'month' || d === range.d;
  }

  // Sort by due date; tasks with no due date sort last regardless of direction.
  function byDue(a, b) {
    const av = a.due_date ?? '';
    const bv = b.due_date ?? '';
    if (!av && !bv) return 0;
    if (!av) return 1;
    if (!bv) return -1;
    return sortDir === 'asc' ? av.localeCompare(bv) : bv.localeCompare(av);
  }

  const isOverdue = (t) => dueState(t.due_date) === 'overdue';
  const overdue = $derived(statusFilter === 'overdue');
  const matchesOverdue = (t) => !overdue || isOverdue(t);

  const open = $derived(
    todos.filter((t) => !t.done && matchesCat(t) && matchesOverdue(t) && matchesRange(t)).sort(byDue)
  );
  const done = $derived(
    todos.filter((t) => t.done && matchesCat(t) && matchesOverdue(t) && matchesRange(t)).sort(byDue)
  );

  // Overdue spans both pending and done; only Pending/Done hide the other section.
  const showOpen = $derived(statusFilter !== 'done');
  const showDoneSection = $derived(statusFilter !== 'pending');
  // Auto-expand the done list when the filter is Done or Overdue.
  const doneExpanded = $derived(statusFilter === 'done' || overdue || showDone);

  // Ids of tasks whose note is unfolded. A Set in a $state rune must be reassigned to
  // trigger, so toggling builds a new one.
  let expanded = $state(new Set());
  function toggleNote(id) {
    const next = new Set(expanded);
    if (!next.delete(id)) next.add(id);
    expanded = next;
  }

  function openAdd() {
    editing = null;
    showForm = true;
  }
  function openEdit(t) {
    editing = t;
    showForm = true;
  }

  // Returns the saved task (with id) so the form can pre-link a reminder after create.
  async function save(payload, { keepOpen = false } = {}) {
    let saved;
    if (editing) {
      await todosApi.update(editing.id, payload);
      saved = { ...editing, ...payload };
    } else {
      saved = await todosApi.add(payload);
    }
    if (!keepOpen) showForm = false;
    else editing = saved; // promote create → edit so further saves update in place
    await reload();
    return saved;
  }

  async function toggle(t) {
    await todosApi.setDone(t.id, !t.done);
    await reload();
  }

  // Deleting a task is not undoable — ConfirmModal, not the browser's confirm().
  let confirmOpen = $state(false);
  let pendingDelete = $state(null);

  function del(task) {
    pendingDelete = task;
    confirmOpen = true;
  }

  async function confirmDelete() {
    const task = pendingDelete;
    pendingDelete = null;
    if (!task) return;
    await todosApi.remove(task.id);
    await reload();
  }

  function dueLabelFor(ds) {
    if (ds === 'overdue') return $t('todos.due.overdue');
    if (ds === 'today') return $t('todos.due.today');
    if (ds === 'soon') return $t('todos.due.soon');
    return '';
  }

  // A translated sentence with its figures set apart, so they read in mono.
  const numParts = (text) =>
    text
      .split(/(\d+)/)
      .filter((p) => p !== '')
      .map((p) => ({ text: p, num: /^\d+$/.test(p) }));
  const summaryParts = $derived(numParts($t('todos.summary', { open: open.length, done: done.length })));

  function statusLabel(f) {
    if (f === 'all') return $t('todos.filter.all');
    if (f === 'pending') return $t('todos.filter.pending');
    if (f === 'done') return $t('todos.filter.done');
    return $t('todos.filter.overdue');
  }
</script>

<div class="todos">
  <header class="head">
    <div class="title">
      <h1>{$t('todos.title')}</h1>
      <span class="sub">{#each summaryParts as p, i (i)}{#if p.num}<span class="num">{p.text}</span>{:else}{p.text}{/if}{/each}</span>
    </div>
    <div class="head-actions">
      <button
        class="icon tl-toggle"
        class:on={showTimeline}
        onclick={toggleTimeline}
        title={showTimeline ? $t('todos.timeline.hide') : $t('todos.timeline.show')}
        aria-label={showTimeline ? $t('todos.timeline.hide') : $t('todos.timeline.show')}
        aria-pressed={showTimeline}
      >
        <Icon name="timeline" size={15} />
      </button>
      <QuickReminderButton title={$t('todos.addReminder')} />
      <button class="primary" onclick={openAdd}><Icon name="plus" size={15} /> {$t('todos.addTask')}</button>
    </div>
  </header>

  {#if loading}
    <!-- A list of checkbox rows, so the skeleton is a stack of rows at the list's spacing. -->
    <ul class="list" aria-busy="true">
      {#each Array.from({ length: 5 }, (_, i) => i) as i (i)}
        <li class="sk-item">
          <Skeleton circle size="20px" />
          <Skeleton height="1rem" width="55%" />
        </li>
      {/each}
    </ul>
  {:else if todos.length === 0}
    <EmptyState icon="check-square" title={$t('todos.emptyTitle')} description={$t('todos.emptyBody')}>
      {#snippet action()}
        <button class="primary" onclick={openAdd}><Icon name="plus" size={15} /> {$t('todos.addTask')}</button>
      {/snippet}
    </EmptyState>
  {:else}
    {@render filtersV2()}
    <div class="split">
      <div class="main">
    {#if showOpen}
    <ul class="list">
      {#each open as td (td.id)}
        {@const ds = dueState(td.due_date)}
        <li class="item" data-due={ds}>
          <button class="check" onclick={() => toggle(td)} aria-label={$t('todos.markDone')}></button>
          {#if td.details}
            <!-- With a note the body is the disclosure control; without one it stays inert. -->
            <button
              class="body as-button"
              onclick={() => toggleNote(td.id)}
              aria-expanded={expanded.has(td.id)}
              aria-controls="note-{td.id}"
            >
              <div class="row1">
                <span class="name">{td.name}</span>
                {#if td.due_date}{@render due(td, ds)}{/if}
              </div>
              <span class="meta">
                {#if td.category}<span class="badge cat-tag">{td.category}</span>{/if}
                <span class="note-hint">
                  <Icon name={expanded.has(td.id) ? 'chevron-down' : 'chevron-right'} size={12} />
                  {$t('todos.note')}
                </span>
              </span>
              {#if expanded.has(td.id)}
                <p class="details" id="note-{td.id}">{td.details}</p>
              {/if}
            </button>
          {:else}
            <div class="body">
              <div class="row1">
                <span class="name">{td.name}</span>
                {#if td.due_date}{@render due(td, ds)}{/if}
              </div>
              {#if td.category}<span class="badge cat-tag">{td.category}</span>{/if}
            </div>
          {/if}
          <div class="actions">
            <button class="icon" title={$t('todos.edit')} onclick={() => openEdit(td)}><Icon name="pencil" size={14} /></button>
            <button class="icon danger-hover" title={$t('todos.delete')} onclick={() => del(td)}><Icon name="trash" size={14} /></button>
          </div>
        </li>
      {/each}
    </ul>
    {/if}

    {#if showDoneSection && done.length > 0}
      {#if statusFilter !== 'done'}
        <button class="done-toggle" onclick={() => (showDone = !showDone)}>
          <Icon name={showDone ? 'chevron-down' : 'chevron-right'} size={13} />
          <span>{#each numParts($t('todos.doneCount', { count: done.length })) as p, i (i)}{#if p.num}<span class="num">{p.text}</span>{:else}{p.text}{/if}{/each}</span>
        </button>
      {/if}
      {#if doneExpanded}
        <ul class="list done-list">
          {#each done as td (td.id)}
            <li class="item done">
              <button class="check checked" onclick={() => toggle(td)} aria-label={$t('todos.markNotDone')}><Icon name="check" size={12} /></button>
              <div class="body">
                <div class="row1"><span class="name">{td.name}</span></div>
                {#if td.category}<span class="badge cat-tag">{td.category}</span>{/if}
              </div>
              <div class="actions">
                <button class="icon danger-hover" title={$t('todos.delete')} onclick={() => del(td)}><Icon name="trash" size={14} /></button>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}

    {#if open.length === 0 && done.length === 0}
      <p class="no-match">{$t('todos.noMatch')}</p>
    {/if}
      </div>

      {#if showTimeline}
        <Timeline {todos} bind:range />
      {/if}
    </div>
  {/if}
</div>

{#snippet due(td, ds)}
  <!-- Each part its own item so the separators keep even gaps. -->
  <span class="due" data-due={ds}>
    {#if dueLabelFor(ds)}<b>{dueLabelFor(ds)}</b><span class="sep" aria-hidden="true">·</span>{/if}<span>{fmtDate(td.due_date)}</span>{#if td.due_time}<span class="sep" aria-hidden="true">·</span><span>{td.due_time}</span>{/if}
  </span>
{/snippet}

<!-- Status tabs, category tabs and the sort field on one row above both columns. -->
{#snippet filtersV2()}
  <div class="td-filters">
    <div class="td-tabs" role="group">
      {#each statusFilters as f}
        <button
          class="td-tab"
          class:overdue={f === 'overdue'}
          class:active={statusFilter === f}
          aria-pressed={statusFilter === f}
          onclick={() => (statusFilter = f)}
        >
          {statusLabel(f)}
        </button>
      {/each}
    </div>
    {#if categories.length > 0}
      <div class="td-tabs cat" role="group">
        <button class="td-tab" class:active={catFilter === 'all'} aria-pressed={catFilter === 'all'} onclick={() => (catFilter = 'all')}>
          {$t('todos.allCategories')}
        </button>
        {#each categories as c}
          <button class="td-tab" class:active={catFilter === c} aria-pressed={catFilter === c} onclick={() => (catFilter = c)}>
            {c}
          </button>
        {/each}
      </div>
    {/if}
    <button
      class="td-sort"
      onclick={() => (sortDir = sortDir === 'asc' ? 'desc' : 'asc')}
      title={$t('todos.sortByDueDate')}
    >
      <Icon name="arrow-up-down" size={14} />
      <span class="td-sort-lab">{$t('todos.sort')}</span>
      <span class="td-sort-val">{$t('todos.date')} <Icon name={sortDir === 'asc' ? 'arrow-up' : 'arrow-down'} size={13} /></span>
    </button>
  </div>
{/snippet}

<Modal bind:open={showForm} title={editing ? $t('todos.form.editTitle') : $t('todos.form.newTitle')} size="md">
  <TodoForm initial={editing} {categories} onsubmit={save} oncancel={() => (showForm = false)} />
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('todos.delete')}
  message={pendingDelete ? $t('todos.confirmDelete', { name: pendingDelete.name }) : ''}
  confirmLabel={$t('todos.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={confirmDelete}
  oncancel={() => (pendingDelete = null)}
/>

<style>
  .todos {
    height: 100%;
    overflow-y: auto;
    padding: var(--space-6);
    max-width: 1000px;
    margin: 0 auto;
    width: 100%;
  }
  /* Task column + timeline rail. The rail is fixed-width, the list takes the rest. */
  .split {
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
  }
  .main {
    flex: 1;
    min-width: 0;
  }
  /* Base button.icon styling is global; only the pressed state is local. */
  .tl-toggle.on {
    color: var(--text-link);
    border-color: var(--accent);
  }
  .no-match {
    padding: var(--space-6) 0;
    text-align: center;
    font-size: var(--text-sm);
    color: var(--muted);
  }
  @media (max-width: 900px) {
    .split {
      flex-direction: column-reverse;
    }
    .main {
      width: 100%;
    }
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--space-4);
  }
  .title {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
  }
  h1 {
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
  }
  .sub {
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .head-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .cat-tag {
    margin-top: var(--space-1);
  }
  /* Inside .meta the row already carries the offset. */
  .meta .cat-tag {
    margin-top: 0;
  }
  .sk-item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) 0;
  }
  /* The title bone's Skeleton root is a flex item with no width of its own: let it take the
     row, or its percentage width resolves against zero and the bone disappears. */
  .sk-item > :global(.stack:last-child) {
    flex: 1 1 auto;
    min-width: 0;
  }
  .list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .item {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-3);
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    border-left: 1.5px solid var(--border);
  }
  .item[data-due='overdue'] {
    border-left-color: var(--red);
  }
  .item[data-due='today'] {
    border-left-color: var(--amber);
  }
  .item[data-due='soon'] {
    border-left-color: var(--accent);
  }
  .check {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    margin-top: 2px;
    border-radius: 0;
    border: 2px solid var(--border);
    background: transparent;
    cursor: pointer;
  }
  /* The tick is only ever drawn on the green fill, so its ink belongs here.
     White measured 3.5:1 light / 2.3:1 dark on --green; the dark ink clears both. */
  .check.checked {
    background: var(--green);
    color: var(--green-contrast);
    border-color: var(--green);
  }
  .body {
    flex: 1;
    min-width: 0;
  }
  /* The disclosure variant must be visually indistinguishable from the plain body. */
  .body.as-button {
    display: block;
    padding: 0;
    background: transparent;
    border: none;
    font: inherit;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-1);
  }
  .note-hint {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .body.as-button:hover .note-hint {
    color: var(--text);
  }
  .row1 {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .name {
    font-weight: var(--fw-medium);
    font-size: var(--text-base);
  }
  .done .name {
    text-decoration: line-through;
    color: var(--muted);
  }
  .due {
    flex: none;
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .due[data-due='overdue'] {
    color: var(--red);
  }
  .due[data-due='today'] {
    color: var(--amber-text, var(--amber));
  }
  .details {
    margin-top: var(--space-1);
    font-size: var(--text-sm);
    color: var(--muted);
    white-space: pre-wrap;
  }
  .actions {
    display: flex;
    gap: 2px;
  }
  .done-toggle {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-top: var(--space-4);
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: var(--space-2) 0;
  }
  .done-list {
    margin-top: var(--space-2);
    opacity: 0.75;
  }
  @media (max-width: 767px) {
    .todos {
      padding: var(--space-4) var(--space-4) 80px;
    }
    .head,
    .title,
    .head-actions {
      flex-wrap: wrap;
      gap: var(--space-2);
    }
    .title {
      flex: 1 1 100%;
      display: block;
    }
    .title .sub {
      display: block;
    }
    .head-actions :global(button) {
      min-height: 44px;
    }
    .item {
      display: grid;
      grid-template-columns: 44px minmax(0, 1fr);
      gap: var(--space-2);
    }
    .item .check {
      grid-column: 1;
      grid-row: 1;
      width: 44px;
      height: 44px;
      margin-top: 0;
    }
    .item .body {
      grid-column: 2;
      grid-row: 1;
      width: 100%;
    }
    .row1 {
      flex-direction: column;
      align-items: flex-start;
      gap: 3px;
    }
    .name,
    .due {
      overflow-wrap: anywhere;
    }
    .item .actions {
      grid-column: 2;
      grid-row: 2;
      justify-content: flex-end;
    }
    .item .actions :global(button) {
      min-width: 44px;
      min-height: 44px;
    }
  }
</style>
