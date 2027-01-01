<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Goals module. Cards show name, progress bar (reached-points / total), and deadline.
  // Clicking a card opens a detail modal with the full KPI breakdown and a quick way to
  // tick KPIs done (which advances the progress bar).
  import { onMount } from 'svelte';
  import { goalsApi, progressPct, fmtDate, daysLeft, status } from '$lib/modules/goals/api.js';
  import { fmtMetric, isJournalKpi, metricOf } from '$lib/modules/goals/journal.js';
  import GoalForm from '$lib/modules/goals/GoalForm.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import QuickReminderButton from '$lib/modules/remindme/QuickReminderButton.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { t } from '$lib/i18n';
  // Design V2 look for this page and the Statistics page.
  import '$lib/modules/goals/goals-v2.css';

  let goals = $state([]);
  let loading = $state(true);

  let showForm = $state(false);
  let editing = $state(null);
  let detail = $state(null); // the goal shown in the detail modal

  onMount(async () => {
    await reload();
    loading = false;
  });

  async function reload() {
    goals = await goalsApi.list();
    // Keep the open detail modal in sync with reloaded data.
    if (detail) detail = goals.find((g) => g.id === detail.id) ?? null;
  }

  function openAdd() {
    editing = null;
    showForm = true;
  }
  function openEdit(g) {
    editing = g;
    showForm = true;
    detail = null;
  }

  // Returns the saved goal (with id) so the form can pre-link a reminder after create.
  async function save(payload, { keepOpen = false } = {}) {
    let saved;
    if (editing) {
      await goalsApi.update(editing.id, payload);
      saved = { ...editing, ...payload };
    } else {
      saved = await goalsApi.add(payload);
    }
    if (!keepOpen) showForm = false;
    else editing = saved; // promote create → edit so further saves update in place
    await reload();
    return saved;
  }

  // Deleting a goal takes its KPIs with it and is not undoable, so it goes through
  // ConfirmModal rather than the browser's confirm().
  let confirmOpen = $state(false);
  let pendingDelete = $state(null);

  function del(g) {
    pendingDelete = g;
    confirmOpen = true;
  }

  async function confirmDelete() {
    const g = pendingDelete;
    pendingDelete = null;
    if (!g) return;
    await goalsApi.remove(g.id);
    detail = null;
    await reload();
  }

  // ── Drag & drop reorder (manual mode only) ──
  let dragId = $state(null);
  let dropId = $state(null);

  function onDragStart(e, g) {
    dragId = g.id;
    e.dataTransfer.effectAllowed = 'move';
  }
  function onDragOver(e, g) {
    if (!dragId || dragId === g.id) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    dropId = g.id;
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

    const list = [...goals];
    const fromIdx = list.findIndex((g) => g.id === from);
    const toIdx = list.findIndex((g) => g.id === target.id);
    if (fromIdx < 0 || toIdx < 0) return;
    const [moved] = list.splice(fromIdx, 1);
    list.splice(toIdx, 0, moved);
    goals = list; // optimistic

    const i = list.findIndex((g) => g.id === from);
    const prev = list[i - 1];
    const next = list[i + 1];
    let pos;
    if (!prev) pos = (next?.position ?? 1) - 1;
    else if (!next) pos = (prev.position ?? 0) + 1;
    else pos = (prev.position + next.position) / 2;

    try {
      await goalsApi.setPosition(from, pos);
    } finally {
      await reload();
    }
  }

  // Toggle a KPI's reached flag from the detail modal and persist.
  async function toggleKpi(g, i) {
    const kpis = g.kpis.map((k, idx) => (idx === i ? { ...k, reached: !k.reached } : k));
    await saveKpis(g, kpis);
  }

  // Increment/decrement a KPI's current value by `delta` and persist.
  // Auto-mark reached once current meets/exceeds target (and unmark if it drops below).
  async function bumpKpi(g, i, delta) {
    const kpis = g.kpis.map((k, idx) => {
      if (idx !== i) return k;
      const current = (Number(k.current) || 0) + delta;
      const target = Number(k.target);
      const reached = Number.isFinite(target) ? current >= target : k.reached;
      return { ...k, current, reached };
    });
    await saveKpis(g, kpis);
  }

  async function saveKpis(g, kpis) {
    await goalsApi.update(g.id, {
      name: g.name,
      deadline: g.deadline,
      details: g.details,
      category: g.category,
      color: g.color,
      kpis
    });
    await reload();
  }

  const pct = (g) => progressPct(g.kpis);

  let filter = $state('all'); // all | open | reached | overdue
  const filters = ['all', 'open', 'reached', 'overdue'];
  let catFilter = $state('all'); // 'all' or a specific category
  // 'manual' (drag-to-reorder, server position) | 'asc'/'desc' (by deadline).
  let sortMode = $state('manual');

  // Sort by deadline; goals with no deadline sort last regardless of direction.
  function byDeadline(a, b) {
    const av = a.deadline ?? '';
    const bv = b.deadline ?? '';
    if (!av && !bv) return 0;
    if (!av) return 1;
    if (!bv) return -1;
    return sortMode === 'asc' ? av.localeCompare(bv) : bv.localeCompare(av);
  }

  // Drag-to-reorder is only meaningful in manual order and when the full,
  // unfiltered list is shown (so positions map 1:1 to the visible cards).
  const canReorder = $derived(sortMode === 'manual' && filter === 'all' && catFilter === 'all');

  // Distinct, sorted category labels present across goals (non-empty).
  const categories = $derived(
    [...new Set(goals.map((g) => (g.category || '').trim()).filter(Boolean))].sort()
  );

  // Status counts respect the active category filter so the numbers match what's shown.
  const counts = $derived.by(() => {
    const c = { all: 0, open: 0, reached: 0, overdue: 0 };
    for (const g of goals) {
      if (catFilter !== 'all' && (g.category || '').trim() !== catFilter) continue;
      c.all++;
      c[status(g)]++;
    }
    return c;
  });

  const shown = $derived.by(() => {
    const list = goals.filter(
      (g) =>
        (filter === 'all' || status(g) === filter) &&
        (catFilter === 'all' || (g.category || '').trim() === catFilter)
    );
    // Manual mode keeps the server-provided position order; otherwise sort by deadline.
    return sortMode === 'manual' ? list : [...list].sort(byDeadline);
  });

  function statusLabel(f) {
    if (f === 'all') return $t('goals.filter.all');
    if (f === 'open') return $t('goals.filter.open');
    if (f === 'reached') return $t('goals.filter.reached');
    return $t('goals.filter.overdue');
  }

  function deadlineTag(g) {
    const d = daysLeft(g.deadline);
    if (d === null) return null;
    if (d < 0) return { txt: $t('goals.deadline.overdue', { days: -d }), cls: 'overdue', key: 'goals.deadline.overdue', n: -d };
    if (d === 0) return { txt: $t('goals.deadline.today'), cls: 'today' };
    if (d <= 7) return { txt: $t('goals.deadline.soon', { days: d }), cls: 'soon', key: 'goals.deadline.soon', n: d };
    return { txt: fmtDate(g.deadline), cls: '', date: true };
  }
</script>

<!-- A translated sentence with its figure set apart, so the number can show in mono. -->
{#snippet figure(key, n, param = 'count')}
  {@const parts = $t(key, { [param]: '\u0000', s: n === 1 ? '' : 's' }).split('\u0000')}
  {parts[0]}<span data-num>{n}</span>{parts.slice(1).join(String(n))}
{/snippet}

{#snippet catFilters()}
  <div class="filters cat">
    <button class="chip" class:active={catFilter === 'all'} onclick={() => (catFilter = 'all')}>
      {$t('goals.allCategories')}
    </button>
    {#each categories as c}
      <button class="chip" class:active={catFilter === c} onclick={() => (catFilter = c)}>
        {c}
      </button>
    {/each}
  </div>
{/snippet}

<div class="goals goals-module">
  <header class="head">
    <div class="title">
      <h1>{$t('goals.title')}</h1>
      <span class="sub">{@render figure('goals.count', goals.length)}</span>
    </div>
    <div class="head-actions">
      <QuickReminderButton title={$t('goals.addReminder')} />
      <button class="primary add" onclick={openAdd}><Icon name="plus" size={15} /> {$t('goals.addGoal')}</button>
    </div>
  </header>

  {#if loading}
    <!-- A card grid, so the skeleton is a grid of cards — the page keeps its width and
         rhythm rather than collapsing to a line and snapping back. -->
    <div class="grid" aria-busy="true">
      {#each Array.from({ length: 6 }, (_, i) => i) as i (i)}
        <div class="sk-card">
          <Skeleton height="1.1rem" width="60%" />
          <Skeleton height="0.8rem" width="40%" />
          <Skeleton height="8px" />
        </div>
      {/each}
    </div>
  {:else if goals.length === 0}
    <EmptyState icon="target" title={$t('goals.emptyTitle')} description={$t('goals.emptyBody')}>
      {#snippet action()}
        <button class="primary" onclick={openAdd}><Icon name="plus" size={15} /> {$t('goals.addGoal')}</button>
      {/snippet}
    </EmptyState>
  {:else}
    <div class="toolbar">
      <div class="filters">
        {#each filters as f}
          <button class="chip" class:active={filter === f} onclick={() => (filter = f)}>
            {statusLabel(f)}
            <span class="chip-count" class:od={f === 'overdue'}>{counts[f]}</span>
          </button>
        {/each}
      </div>
      <!-- The category pill sits in the toolbar beside the status pill. -->
      {#if categories.length > 0}{@render catFilters()}{/if}
      <div class="toolbar-right">
        <button
          class="chip sort"
          onclick={() =>
            (sortMode = sortMode === 'manual' ? 'asc' : sortMode === 'asc' ? 'desc' : 'manual')}
          title={$t('goals.cycleOrder')}
        >
          <!-- A field-like control, same cycle: sort icon, "Sort", the order, a chevron. -->
          <Icon name="arrow-up-down" size={14} />
          <span class="sort-k">{$t('findb.search.sort')}</span>
          <span class="sort-v">{#if sortMode === 'manual'}{$t('goals.manual')}{:else}{$t('goals.date')} <Icon name={sortMode === 'asc' ? 'arrow-up' : 'arrow-down'} size={12} />{/if}</span>
          <Icon name="chevron-down" size={13} />
        </button>
        <a class="chip stats-link" href="/goals/stats" title={$t('goals.stats.title')}>
          <Icon name="pie-chart" size={12} /> {$t('goals.stats.title')}
        </a>
      </div>
    </div>

    {#if shown.length === 0}
      <!-- Filtered empty: the fix is to widen the filter, not to add a goal. -->
      <EmptyState icon="filter" compact title={$t('goals.noneForFilter', { filter: statusLabel(filter) })}>
        {#snippet action()}
          <button class="ghost" onclick={() => { filter = 'all'; catFilter = 'all'; }}>{$t('common.clear')}</button>
        {/snippet}
      </EmptyState>
    {:else}
    <div class="grid">
      {#each shown as g, i (g.id)}
        {@const tag = deadlineTag(g)}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex -->
        <article
          class="card {status(g)}"
          class:tinted={!!g.color}
          class:dragging={dragId === g.id}
          class:drop-target={dropId === g.id}
          style:--goal-color={g.color || null}
          onclick={() => (detail = g)}
          tabindex="0"
          draggable={canReorder}
          ondragstart={(e) => onDragStart(e, g)}
          ondragover={(e) => canReorder && onDragOver(e, g)}
          ondrop={(e) => canReorder && onDrop(e, g)}
          ondragend={onDragEnd}
        >
          <!-- Card: category chip on top, title, progress figure with its label, the bar,
               then a footer line with the deadline (icon + mono figure) and the metric count. -->
          {#if g.category}<div class="card-chips"><span class="cat-tag">{g.category}</span></div>{/if}
          <header class="card-head">
            <h3>{g.name}</h3>
            <span class="pct-row">
              <span class="pct" class:zero={pct(g) === 0} data-num>{pct(g)}%</span>
              <span class="pct-k">{$t('goals.stats.progress')}</span>
            </span>
          </header>
          <div class="bar"><div class="fill" style="width:{pct(g)}%"></div></div>
          <footer class="card-foot">
            {#if tag}
              <span class="deadline {tag.cls}">
                <Icon name={tag.date ? 'calendar' : 'clock'} size={13} />
                <span>{#if tag.key}{@render figure(tag.key, tag.n, 'days')}{:else if tag.date}<span data-num>{tag.txt}</span>{:else}{tag.txt}{/if}</span>
              </span>
            {:else}
              <span class="deadline muted"><Icon name="calendar" size={13} /> <span>{$t('goals.noDeadline')}</span></span>
            {/if}
            <span class="meta">
              <span class="kpi-count">{@render figure('goals.metricCount', g.kpis.length)}</span>
            </span>
          </footer>
          <!-- Touch has no reliable drag: the same reorder by tap, through the drop handler. -->
          {#if canReorder}
            <div class="reorder">
              <button
                type="button"
                class="chip"
                disabled={i === 0}
                aria-label="{$t('dashboard.moveUp')}: {g.name}"
                onclick={(e) => {
                  e.stopPropagation();
                  dragId = g.id;
                  onDrop(e, shown[i - 1]);
                }}
              >
                <Icon name="arrow-up" size={13} /> {$t('dashboard.moveUp')}
              </button>
              <button
                type="button"
                class="chip"
                disabled={i === shown.length - 1}
                aria-label="{$t('dashboard.moveDown')}: {g.name}"
                onclick={(e) => {
                  e.stopPropagation();
                  dragId = g.id;
                  onDrop(e, shown[i + 1]);
                }}
              >
                <Icon name="arrow-down" size={13} /> {$t('dashboard.moveDown')}
              </button>
            </div>
          {/if}
        </article>
      {/each}
    </div>
    {/if}
  {/if}
</div>

<!-- Detail modal -->
<Modal open={!!detail} title={detail?.name ?? ''} size="md" onclose={() => (detail = null)}>
  {#if detail}
    {@const tag = deadlineTag(detail)}
    <div class="detail goals-modal" class:tinted={!!detail.color} style:--goal-color={detail.color || null}>
      <div class="detail-top">
        <div class="bar big"><div class="fill" style="width:{pct(detail)}%"></div></div>
        <span class="pct big">{pct(detail)}%</span>
      </div>
      {#if tag}<p class="detail-deadline {tag.cls}"><Icon name={tag.date ? 'calendar' : 'clock'} size={13} /> <span>{tag.txt}</span></p>{/if}

      {#if detail.kpis.length > 0}
        <table class="tbl kpi-table">
          <thead>
            <tr><th>{$t('goals.detail.metric')}</th><th class="num">{$t('goals.detail.now')}</th><th class="num">{$t('goals.detail.target')}</th><th class="num">{$t('goals.detail.pts')}</th><th></th></tr>
          </thead>
          <tbody>
            {#each detail.kpis as k, i}
              <tr class:reached={k.reached}>
                {#if isJournalKpi(k)}
                  <!-- Filled in by the Trading Journal: read, never typed. -->
                  <td>
                    {$t(metricOf(k.source.metric)?.label ?? k.name)}
                    <span class="fed"><Icon name="bar-chart" size={11} /> {k.live?.state === 'unavailable'
                      ? $t('goals.journal.state.unavailable')
                      : [k.live?.category ?? $t('journal.page.categories.all'), k.live?.strategy].filter(Boolean).join(' · ')}</span>
                  </td>
                  <td class="num" data-label={$t('goals.detail.now')}>{fmtMetric(k.source, k.live?.value)}</td>
                  <td class="num" data-label={$t('goals.detail.target')}>{k.source.op === 'lte' ? '≤' : '≥'} {fmtMetric(k.source, k.target)}</td>
                  <td class="num" data-label={$t('goals.detail.pts')}>{k.points}</td>
                  <td class="num">{#if k.reached}<span class="fed-done" role="img" aria-label={$t('goals.filter.reached')}><Icon name="check" size={14} /></span>{/if}</td>
                {:else}
                <td>{k.name}</td>
                <td class="num" data-label={$t('goals.detail.now')}>
                  <div class="stepper">
                    <button class="step" onclick={() => bumpKpi(detail, i, -1)} aria-label={$t('goals.detail.decrement')}>−</button>
                    <span>{k.current}</span>
                    <button class="step" onclick={() => bumpKpi(detail, i, 1)} aria-label={$t('goals.detail.increment')}>+</button>
                  </div>
                </td>
                <td class="num" data-label={$t('goals.detail.target')}>{k.target}</td>
                <td class="num" data-label={$t('goals.detail.pts')}>{k.points}</td>
                <td class="num">
                  <button class="chk" class:on={k.reached} onclick={() => toggleKpi(detail, i)} aria-label={$t('goals.detail.toggleReached')}>
                    {#if k.reached}<Icon name="check" size={12} />{/if}
                  </button>
                </td>
                {/if}
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="muted">{$t('goals.detail.noMetrics')}</p>
      {/if}

      {#if detail.details}
        <div class="notes">
          <span class="lbl">{$t('goals.detail.details')}</span>
          <p>{detail.details}</p>
        </div>
      {/if}

      <div class="detail-actions modal-actions">
        <button class="ghost danger foot-start" onclick={() => del(detail)}>{$t('goals.delete')}</button>
        <button class="ghost" onclick={() => openEdit(detail)}>{$t('goals.edit')}</button>
      </div>
    </div>
  {/if}
</Modal>

<Modal bind:open={showForm} title={editing ? $t('goals.form.editTitle') : $t('goals.form.newTitle')} size="md">
  <GoalForm initial={editing} {categories} onsubmit={save} oncancel={() => (showForm = false)} />
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('goals.delete')}
  message={pendingDelete ? $t('goals.confirmDelete', { name: pendingDelete.name }) : ''}
  confirmLabel={$t('goals.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={confirmDelete}
  oncancel={() => (pendingDelete = null)}
/>

<style>
  .goals {
    height: 100%;
    overflow-y: auto;
    padding: var(--space-6);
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
  .muted {
    color: var(--dim);
  }
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-bottom: var(--space-4);
  }
  .toolbar .filters {
    margin-bottom: 0;
  }
  .toolbar-right {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex: none;
  }
  /* The stats link is a chip like its neighbour, so the anchor has to shed the
     browser's link styling to sit flush with the sort button. */
  .toolbar-right a.chip {
    text-decoration: none;
    color: inherit;
  }
  .chip-count {
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    opacity: 0.8;
  }
  /* Category chips: one row, scrolls sideways with no visible scrollbar. */
  .filters.cat {
    margin-top: calc(-1 * var(--space-2));
    flex-wrap: nowrap;
    overflow-x: auto;
    scrollbar-width: none; /* Firefox */
    -ms-overflow-style: none; /* IE/Edge */
  }
  .filters.cat::-webkit-scrollbar {
    display: none; /* Chrome/Safari */
  }
  .filters.cat .chip {
    flex: 0 0 auto;
  }
  .meta {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .cat-tag {
    background: var(--surface-2);
    border: 0.5px solid var(--border);
    border-radius: 0;
    padding: 1px var(--space-2);
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: var(--space-4);
  }
  /* A skeleton the shape of a goal card: title, sub-line, progress bar. */
  .sk-card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-4);
    border: 0.5px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .card {
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: var(--radius-lg);
    padding: var(--space-4);
    cursor: pointer;
    transition: border-color var(--dur-fast) var(--ease), background-color var(--dur-fast) var(--ease);
  }
  .card:hover {
    background: var(--surface-2);
  }
  .card[draggable='true'] {
    cursor: grab;
  }
  .card.dragging {
    opacity: 0.5;
  }
  .card.drop-target {
    outline: 2px dashed var(--accent);
    outline-offset: -2px;
  }
  /* Status borders: completed goals get a green edge, overdue ones a red edge. */
  .card.reached {
    border-left: 1.5px solid var(--green);
  }
  .card.overdue {
    border-left: 1.5px solid var(--red);
  }
  .card.reached:hover,
  .card.overdue:hover {
    background: var(--surface-2);
  }
  .card-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .card-head h3 {
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
  }
  .pct {
    font-size: var(--text-base);
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .bar {
    height: 8px;
    background: var(--surface-2);
    border-radius: 0;
    overflow: hidden;
  }
  .bar .fill {
    height: 100%;
    background: var(--green);
    border-radius: 0;
    transition: width 0.25s;
  }
  /* A goal's own colour paints its progress bar and its left edge. The reached/overdue
     edges above still win — status is the more urgent signal. */
  .tinted .bar .fill {
    background: var(--goal-color);
  }
  .card.tinted.open {
    border-left: 1.5px solid var(--goal-color);
  }
  .card-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: var(--space-3);
    font-size: var(--text-xs);
  }
  .deadline {
    color: var(--muted);
  }
  .deadline.overdue {
    color: var(--red);
  }
  .deadline.today {
    color: var(--amber-text, var(--amber));
  }
  .deadline.soon {
    color: var(--amber-text, var(--amber));
  }
  .kpi-count {
    color: var(--muted);
  }

  /* Detail modal */
  .detail {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .detail-top {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .bar.big {
    flex: 1;
    height: 12px;
  }
  .pct.big {
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .detail-deadline {
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .detail-deadline.overdue {
    color: var(--red);
  }
  .detail-deadline.today {
    color: var(--amber-text, var(--amber));
  }
  .kpi-table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-base);
  }
  .kpi-table th {
    text-align: left;
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    color: var(--muted);
    padding: var(--space-1) var(--space-2);
    border-bottom: 0.5px solid var(--border);
  }
  .kpi-table td {
    padding: 6px var(--space-2);
    border-bottom: 0.5px solid var(--border);
  }
  .kpi-table .num {
    text-align: right;
  }
  .kpi-table tr.reached td {
    color: var(--muted);
  }
  .fed {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .fed-done {
    color: var(--up);
  }
  .stepper {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    justify-content: flex-end;
  }
  .stepper span {
    min-width: 2.5ch;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .step {
    width: 20px;
    height: 20px;
    border-radius: var(--radius);
    border: 0.5px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font-size: var(--text-base);
    line-height: 1;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .step:hover {
    border-color: var(--border-control);
  }
  .chk {
    width: 22px;
    height: 22px;
    border-radius: 0;
    border: 1.5px solid var(--border-control);
    background: transparent;
    cursor: pointer;
    font-size: var(--text-xs);
  }
  /* The tick is only ever drawn on the green fill, so its ink belongs here.
     White measured 3.5:1 light / 2.3:1 dark on --green; the dark ink clears both. */
  .chk.on {
    background: var(--green);
    color: var(--green-contrast);
    border-color: var(--green);
  }
  .notes .lbl {
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
  }
  .notes p {
    margin-top: var(--space-1);
    font-size: var(--text-base);
    white-space: pre-wrap;
  }
  .detail-actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  .reorder {
    display: none;
  }
  @media (max-width: 767px), (hover: none) and (max-width: 1099px) {
    .reorder {
      display: flex;
      gap: var(--space-2);
      margin-top: var(--space-3);
    }
    .reorder .chip {
      flex: 1;
      justify-content: center;
      min-height: 44px;
    }
  }
  @media (max-width: 600px) {
    .goals {
      padding: var(--space-4);
    }
    .head {
      flex-wrap: wrap;
      gap: var(--space-3);
    }
    .toolbar {
      flex-wrap: wrap;
      align-items: flex-start;
    }
    .toolbar-right {
      flex: 1 1 100%;
    }
    .filters .chip,
    .toolbar-right .chip,
    .head-actions .primary {
      min-height: 44px;
    }
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
    .card-head h3 {
      min-width: 0;
      overflow-wrap: anywhere;
    }
    .card-foot {
      flex-wrap: wrap;
      gap: var(--space-2);
    }
    .meta {
      flex-wrap: wrap;
      min-width: 0;
    }
    .cat-tag {
      overflow-wrap: anywhere;
    }
    /* Each metric becomes a block: its name, then now (with the stepper), target,
       points and the reached box on one line, each figure labeled. */
    .kpi-table thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip: rect(0 0 0 0);
    }
    .kpi-table,
    .kpi-table tbody {
      display: block;
    }
    .kpi-table tr {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: var(--space-2) var(--space-3);
      padding: var(--space-2) 0;
      border-bottom: 0.5px solid var(--border);
    }
    .kpi-table td {
      padding: 0;
      border: 0;
    }
    .kpi-table td:first-child {
      flex: 1 1 100%;
      overflow-wrap: anywhere;
    }
    .kpi-table td:last-child {
      margin-left: auto;
    }
    .kpi-table td[data-label] {
      display: flex;
      align-items: center;
      gap: var(--space-1);
      font-variant-numeric: tabular-nums;
    }
    .kpi-table td[data-label]::before {
      content: attr(data-label);
      color: var(--muted);
      font-size: var(--text-xs);
      text-transform: uppercase;
      letter-spacing: 0.03em;
    }
    .step,
    .chk {
      width: 36px;
      height: 36px;
    }
    .detail-actions button {
      min-height: 44px;
    }
  }
</style>
