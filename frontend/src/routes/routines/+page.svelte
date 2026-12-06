<script>
  // Board — the day view of the Routines module.
  //
  // Pick a date (default today); the board shows the templates due that date, grouped by
  // category, with per-step checkboxes, a day progress bar and a 14-day consistency strip.
  // A step carrying a note or a link says so and unfolds it on click — the *how* sits one
  // click behind the *what*, so a ticked-through checklist stays fast but never loses the
  // detail behind a step.
  //
  // Authoring lives on the Templates page; this page only ticks. Empty board points there.
  import { onMount } from 'svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import ModuleNav from '$lib/ui/ModuleNav.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ConsistencyModal from '$lib/ui/ConsistencyModal.svelte';
  import HeroBand from '$lib/ui/HeroBand.svelte';
  import { WEEKDAYS, periodRange } from '$lib/ui/consistency.js';
  import {
    traderApi,
    fmtLocal,
    todayStr,
    parseLocal,
    periodStats
  } from '$lib/modules/routines/api.js';
  import { t, locale } from '$lib/i18n';
  import { pref } from '$lib/prefs.svelte.js';

  // A link from another module (the journal's day report) names the day to open on.
  const askedDate = new URLSearchParams(location.search).get('date');
  let date = $state(/^\d{4}-\d{2}-\d{2}$/.test(askedDate ?? '') ? askedDate : todayStr());
  let board = $state(null);
  let error = $state('');
  let loading = $state(false);
  let expanded = $state(new Set()); // item ids whose note/link is unfolded

  const NAV_LINKS = [
    { href: '/routines', icon: 'check-square', key: 'routines.nav.board' },
    { href: '/routines/templates', icon: 'clipboard-list', key: 'routines.nav.templates' }
  ];
  const PERIODS = ['week', 'month', 'year'];
  let period = $state('week');
  let showConsistency = $state(false);

  // Category ids the user has folded away. Persisted so the board opens the way it was left.
  const COLLAPSE_KEY = 'routines.board.collapsed';
  const collapsedPref = pref(COLLAPSE_KEY, []);
  const collapsed = $derived(new Set(Array.isArray(collapsedPref.value) ? collapsedPref.value : []));

  function shiftDate(days) {
    const d = parseLocal(date);
    d.setDate(d.getDate() + days);
    date = fmtLocal(d);
  }

  function load() {
    loading = true;
    error = '';
    traderApi
      .board(date)
      .then((r) => (board = r))
      .catch((e) => (error = e.message))
      .finally(() => (loading = false));
  }
  $effect(() => {
    date; // re-load whenever the date changes
    load();
  });

  // Day progress across every due step.
  let progress = $derived.by(() => {
    const items = (board?.routines ?? []).flatMap((r) => r.items);
    const done = items.filter((i) => i.checked).length;
    return { done, total: items.length, pct: items.length ? (done / items.length) * 100 : 0 };
  });

  // Grouped by category, in category order, with uncategorised last — the same structure
  // as the Templates page, so a routine sits in the same place on both.
  let groups = $derived.by(() => {
    const cats = board?.categories ?? [];
    const byCat = new Map(cats.map((c) => [c.id, []]));
    const loose = [];
    for (const r of board?.routines ?? []) {
      const bucket = byCat.get(r.category_id);
      if (bucket) bucket.push(r);
      else loose.push(r);
    }
    const out = cats
      .map((c) => ({ category: c, routines: byCat.get(c.id) ?? [] }))
      .filter((g) => g.routines.length > 0);
    if (loose.length > 0) out.push({ category: null, routines: loose });
    return out;
  });

  // Consistency over the chosen period, counted from the day marks (not from ticks — a
  // day counts because the trader says it did, see ConsistencyModal).
  let stats = $derived(periodStats(board?.marks ?? [], period, parseLocal(date)));

  // The bar's one-click verdict for the selected day: claim it, or take the claim back.
  async function markRoutineDone() {
    const next = board.mark === 'full' ? null : 'full';
    const before = board.mark;
    board = { ...board, mark: next, marks: applyMark(board.marks, date, next) };
    try {
      await traderApi.setMark(date, next);
    } catch (e) {
      error = e.message;
      board = { ...board, mark: before, marks: applyMark(board.marks, date, before) };
    }
  }

  function applyMark(marks, day, mark) {
    const rest = (marks ?? []).filter((m) => m.day !== day);
    return mark ? [...rest, { day, mark }] : rest;
  }

  const dayLabel = $derived(
    parseLocal(date).toLocaleDateString($locale, {
      weekday: 'long',
      day: 'numeric',
      month: 'long'
    })
  );

  async function toggleItem(item) {
    item.checked = !item.checked; // optimistic
    item.checked_at = item.checked ? new Date().toISOString() : null;
    try {
      await traderApi.checkItem(item.id, date, item.checked);
      // The strip is server-derived; a first tick on a fresh day has to come back from it.
      const dates = new Set(board.tick_dates ?? []);
      if (item.checked) dates.add(date);
      board = { ...board, tick_dates: [...dates] };
    } catch (e) {
      error = e.message;
      load();
    }
  }

  function toggleNote(id) {
    // A Set in a $state rune must be reassigned to trigger reactivity.
    const next = new Set(expanded);
    next.has(id) ? next.delete(id) : next.add(id);
    expanded = next;
  }

  // Keys (category id or routine id) with a bulk tick in flight, so a double-click can't
  // fire two passes over the same items.
  let busyGroups = $state(new Set());

  /// Tick (or untick) a whole set of steps at once — the "I ran this" gesture, used by
  /// both the category header and each routine. Only the items that actually change are
  /// sent; the rest cost nothing.
  async function bulkCheck(key, items, target) {
    const pending = items.filter((i) => i.checked !== target);
    if (pending.length === 0) return;

    busyGroups = new Set(busyGroups).add(key);
    const now = target ? new Date().toISOString() : null;
    for (const i of pending) {
      i.checked = target; // optimistic
      i.checked_at = now;
    }
    try {
      await Promise.all(pending.map((i) => traderApi.checkItem(i.id, date, target)));
      const dates = new Set(board.tick_dates ?? []);
      if (target) dates.add(date);
      board = { ...board, tick_dates: [...dates] };
    } catch (e) {
      error = e.message;
      load(); // one failed write leaves the set half-ticked — refetch the truth
    } finally {
      const n = new Set(busyGroups);
      n.delete(key);
      busyGroups = n;
    }
  }

  const toggleGroupDone = (group, allDone) =>
    bulkCheck(
      group.category?.id ?? 'none',
      group.routines.flatMap((r) => r.items),
      !allDone
    );

  const toggleRoutineDone = (routine, allDone) =>
    bulkCheck(routine.id, routine.items, !allDone);

  /// Time the routine became fully ticked (its last tick), or null while a step is open.
  function completedAt(routine) {
    const items = routine.items;
    if (items.length === 0 || items.some((i) => !i.checked || !i.checked_at)) return null;
    const last = items.reduce((m, i) => (i.checked_at > m ? i.checked_at : m), '');
    return new Date(last).toLocaleTimeString($locale, { hour: '2-digit', minute: '2-digit' });
  }

  // Copy the template (steps only, no ticks) as a one-off on the viewed day, so the copy
  // lives on this day only. A recurring copy is the Templates page's duplicate.
  async function duplicateRoutine(routine) {
    try {
      await traderApi.duplicateRoutine(routine.id, `${routine.name} (copy)`, date);
      load();
    } catch (e) {
      error = e.message;
    }
  }

  // ── Quick tasks ──
  // One-off to-dos next to the recurring checklists. The board sends the open ones plus
  // those ticked on the viewed date, already sorted (open first, then priority, then due).
  const PRIORITIES = ['low', 'normal', 'high'];
  let newTitle = $state('');
  let newPriority = $state('normal');
  let newDue = $state('');
  let adding = $state(false);

  const openTasks = $derived((board?.tasks ?? []).filter((x) => !x.done).length);

  const nextPriority = (p) => PRIORITIES[(PRIORITIES.indexOf(p) + 1) % PRIORITIES.length];
  const priorityLabel = (p) =>
    $t(`routines.tasks.priority${p.charAt(0).toUpperCase()}${p.slice(1)}`);

  async function addTask(e) {
    e.preventDefault();
    const title = newTitle.trim();
    if (!title || adding) return;
    adding = true;
    try {
      const task = await traderApi.addTask({
        title,
        priority: newPriority,
        due_date: newDue || null
      });
      board = { ...board, tasks: [...(board.tasks ?? []), task] };
      newTitle = '';
      newPriority = 'normal';
      newDue = '';
    } catch (err) {
      error = err.message;
    } finally {
      adding = false;
    }
  }

  async function patchTask(task, patch) {
    Object.assign(task, patch); // optimistic
    try {
      await traderApi.updateTask(task.id, patch);
    } catch (err) {
      load(); // refetch the truth; load() clears the error, so set it after
      error = err.message;
    }
  }

  async function deleteTask(task) {
    board = { ...board, tasks: board.tasks.filter((x) => x.id !== task.id) };
    try {
      await traderApi.deleteTask(task.id);
    } catch (err) {
      load(); // refetch the truth; load() clears the error, so set it after
      error = err.message;
    }
  }

  const fmtDue = (iso) =>
    parseLocal(iso).toLocaleDateString($locale, { day: 'numeric', month: 'short' });

  function toggleGroup(key) {
    const next = new Set(collapsed);
    next.has(key) ? next.delete(key) : next.add(key);
    // Folding is a per-user habit ("I never look at post-market before the close"), so it
    // outlives the page: without this a reload undoes every fold.
    collapsedPref.value = [...next];
  }
  const groupKeys = $derived(groups.map((g) => g.category?.id ?? 'none'));
  const allCollapsed = $derived(groupKeys.length > 0 && groupKeys.every((k) => collapsed.has(k)));
  function toggleAllGroups() {
    const next = new Set(collapsed);
    for (const k of groupKeys) allCollapsed ? next.delete(k) : next.add(k);
    collapsedPref.value = [...next];
  }
  // The hero band reads the day at a glance: the session ring (one segment per phase,
  // sized by its steps, the done part lit), the phase bars, the week strip and the
  // day verdict. Phases take the ring colours in board order (DESIGN.md §5).
  const RING = ['var(--ring-pre)', 'var(--ring-session)', 'var(--ring-post)'];
  const phaseColor = (i, g) => RING[i] ?? g.category?.color ?? 'var(--data-3)';

  const groupTally = (g) => {
    const items = g.routines.flatMap((r) => r.items);
    return { done: items.filter((i) => i.checked).length, total: items.length };
  };

  // Ring geometry: r 56 in a 150 box, a 6-unit gap before each segment (the first one
  // sits under the notch at twelve o'clock).
  const R = 56;
  const CIRC = 2 * Math.PI * R;
  const GAP = 6;
  const ring = $derived.by(() => {
    const parts = groups.map((g, i) => ({ ...groupTally(g), color: phaseColor(i, g) }));
    const total = parts.reduce((n, p) => n + p.total, 0);
    if (total === 0) return [];
    const usable = CIRC - GAP * parts.length;
    let at = GAP / 2;
    return parts.map((p) => {
      const len = (usable * p.total) / total;
      const seg = { color: p.color, start: at, len, lit: p.total ? (len * p.done) / p.total : 0 };
      at += len + GAP;
      return seg;
    });
  });

  // The week of the viewed date, Monday first, with each day's verdict.
  const week = $derived.by(() => {
    const [from] = periodRange('week', parseLocal(date));
    const marks = new Map((board?.marks ?? []).map((m) => [m.day, m.mark]));
    return WEEKDAYS.map((w) => {
      const d = new Date(from.getFullYear(), from.getMonth(), from.getDate() + w.index);
      const day = fmtLocal(d);
      return {
        day,
        mark: marks.get(day) ?? null,
        letter: d.toLocaleDateString($locale, { weekday: 'narrow' }),
        title: d.toLocaleDateString($locale, { weekday: 'long', day: 'numeric', month: 'long' })
      };
    });
  });

  const isMac = typeof navigator !== 'undefined' && /Mac|iP(hone|ad|od)/.test(navigator.platform);
  const enterKey = isMac ? '⌘↵' : 'Ctrl ↵';

  const overdueTasks = $derived(
    (board?.tasks ?? []).filter((x) => !x.done && x.due_date && x.due_date < date).length
  );
  const daysLate = (iso) => Math.round((parseLocal(date) - parseLocal(iso)) / 86400000);

  // Keyboard: J / K move between steps, X ticks the focused one, Shift+X its whole
  // phase, H unfolds its how, T jumps to today, Cmd/Ctrl+Enter marks the day.
  let boardEl = $state(null);
  function steps() {
    return [...(boardEl?.querySelectorAll('input[data-step]') ?? [])];
  }
  function onKey(e) {
    if (!board || e.defaultPrevented) return;
    const tgt = e.target;
    const typing =
      tgt instanceof HTMLElement &&
      (tgt.isContentEditable ||
        tgt.tagName === 'TEXTAREA' ||
        tgt.tagName === 'SELECT' ||
        (tgt.tagName === 'INPUT' && tgt.type !== 'checkbox'));
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
      e.preventDefault();
      markRoutineDone();
      return;
    }
    if (typing || e.metaKey || e.ctrlKey || e.altKey) return;
    const key = e.key.toLowerCase();
    const list = steps();
    const at = list.indexOf(document.activeElement);
    const focused = at >= 0 ? list[at] : null;
    if (key === 'j' || key === 'k') {
      if (list.length === 0) return;
      e.preventDefault();
      const next = at < 0 ? 0 : Math.min(list.length - 1, Math.max(0, at + (key === 'j' ? 1 : -1)));
      list[next].focus();
    } else if (key === 'x' && focused) {
      e.preventDefault();
      if (e.shiftKey) {
        const g = groups.find((x) => String(x.category?.id ?? 'none') === focused.dataset.group);
        if (g) {
          const tally = groupTally(g);
          toggleGroupDone(g, tally.total > 0 && tally.done === tally.total);
        }
      } else focused.click();
    } else if (key === 'h' && focused) {
      const item = board.routines.flatMap((r) => r.items).find((i) => String(i.id) === focused.dataset.step);
      if (item?.note) {
        e.preventDefault();
        toggleNote(item.id);
      }
    } else if (key === 't' && !e.shiftKey) {
      e.preventDefault();
      date = todayStr();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

{#snippet band()}
  <HeroBand label={$t('routines.page.title')}>
    <svg
      class="ring"
      role="img"
      aria-label={$t('routines.page.ringLabel', { day: dayLabel, done: progress.done, total: progress.total })}
      width="132"
      height="132"
      viewBox="0 0 150 150"
    >
      <g transform="rotate(-90 75 75)" fill="none" stroke-width="16">
        {#if ring.length === 0}
          <circle cx="75" cy="75" r={R} class="ring-empty" />
        {/if}
        {#each ring as seg, i (i)}
          <circle cx="75" cy="75" r={R} style:stroke={seg.color} stroke-opacity="0.32" stroke-dasharray="{seg.len} {CIRC}" stroke-dashoffset={-seg.start} />
          {#if seg.lit > 0}
            <circle cx="75" cy="75" r={R} style:stroke={seg.color} stroke-dasharray="{seg.lit} {CIRC}" stroke-dashoffset={-seg.start} />
          {/if}
        {/each}
      </g>
      <path d="M75,11 L69,25 L81,25Z" class="ring-notch" />
      <text x="75" y="76" text-anchor="middle" class="ring-num">{progress.done}/{progress.total}</text>
      <text x="75" y="94" text-anchor="middle" class="ring-unit">{$t('routines.page.steps')}</text>
    </svg>

    <div class="band-col hb-day">
      <div class="band-label">{$t('routines.page.title')}</div>
      <h1 class="hb-title">{dayLabel}</h1>
      {#if groups.length > 0}
        <div class="phases">
          {#each groups as g, gi (g.category?.id ?? 'none')}
            {@const tally = groupTally(g)}
            <div class="phase">
              <div class="phase-row">
                <span class="phase-sq" style:background={phaseColor(gi, g)} aria-hidden="true"></span>
                <span class="phase-name">{g.category?.name ?? $t('routines.templates.uncategorised')}</span>
                <span class="phase-n">{tally.done}/{tally.total}</span>
              </div>
              <div class="phase-bar">
                <div style:width="{tally.total ? (tally.done / tally.total) * 100 : 0}%" style:background={phaseColor(gi, g)}></div>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="band-col hb-week">
      <div class="hb-week-head">
        <span class="band-label">{$t('routines.consistency.title')}</span>
        <div class="bseg" role="group" aria-label={$t('routines.period.label')}>
          {#each PERIODS as p (p)}
            <button class:on={period === p} aria-pressed={period === p} onclick={() => (period = p)}>
              {$t(`routines.period.${p}`)}
            </button>
          {/each}
        </div>
      </div>
      <div class="strip">
        {#each week as d (d.day)}
          <button
            class="sday {d.mark ?? ''}"
            class:cur={d.day === date}
            title={d.title}
            aria-label={d.title}
            aria-current={d.day === date ? 'date' : undefined}
            onclick={() => (date = d.day)}
          ></button>
        {/each}
      </div>
      <div class="strip letters" aria-hidden="true">
        {#each week as d (d.day)}<span class:cur={d.day === date}>{d.letter}</span>{/each}
      </div>
      <div class="hb-week-foot">
        <button class="tally2" onclick={() => (showConsistency = true)}>
          <span class="mono">{stats.done}/{stats.total}</span>
          {$t('routines.period.daysDone')}
        </button>
        <button
          class="btn mint"
          class:on={board.mark === 'full'}
          onclick={markRoutineDone}
          title={$t('routines.page.markRoutineDoneHint')}
        >
          {#if board.mark === 'full'}<Icon name="check-circle" size={13} />{/if}
          {board.mark === 'full' ? $t('routines.page.routineDone') : $t('routines.page.markRoutineDone')}
          <span class="kbd">{enterKey}</span>
        </button>
      </div>
    </div>
  </HeroBand>
{/snippet}

{#snippet tasks()}
  <section class="tasks">
    <h2 class="thead">
      {$t('routines.tasks.title')}
      {#if openTasks > 0}
        <span class="gcount">{[
            $t('routines.tasks.openCount', { n: openTasks }),
            overdueTasks > 0 ? $t('routines.tasks.overdueCount', { n: overdueTasks }) : null
          ].filter(Boolean).join(' · ')}</span>
      {/if}
    </h2>
    <!-- One frame for the whole add row: the priority dot, the title and the date sit
         inside it borderless, so the row reads as a single control. -->
    <form class="tadd" onsubmit={addTask}>
      <button
        type="button"
        class="pri {newPriority}"
        onclick={() => (newPriority = nextPriority(newPriority))}
        title={$t('routines.tasks.priorityHint', { level: priorityLabel(newPriority) })}
        aria-label={$t('routines.tasks.priorityHint', { level: priorityLabel(newPriority) })}
      ></button>
      <input
        class="ttitle-in"
        type="text"
        bind:value={newTitle}
        placeholder={$t('routines.tasks.addPlaceholder')}
        aria-label={$t('routines.tasks.addPlaceholder')}
        disabled={adding}
      />
      <input
        class="tdue-in"
        type="date"
        bind:value={newDue}
        title={$t('routines.tasks.dueDate')}
        aria-label={$t('routines.tasks.dueDate')}
      />
      <!-- Also what makes Enter submit: with two fields, implicit submission needs one. -->
      <button
        type="submit"
        class="tsubmit"
        disabled={adding || !newTitle.trim()}
        title={$t('common.add')}
        aria-label={$t('common.add')}
      >
        <span class="kbd">↵</span>
      </button>
    </form>
    {#if (board.tasks ?? []).length > 0}
      <ul class="tlist">
        {#each board.tasks as task (task.id)}
          {@const overdue = !task.done && task.due_date && task.due_date < date}
          <li class="task">
            <label class="v2task" class:done={task.done}>
              <input
                type="checkbox"
                checked={task.done}
                onchange={() => patchTask(task, { done: !task.done })}
              />
              <span class="tbody">
                <span class="ttl">{task.title}</span>
                {#if task.due_date}
                  <span class="tdue" class:overdue title={$t('routines.tasks.dueOn', { date: task.due_date })}>
                    {overdue
                      ? `${fmtDue(task.due_date)} · ${$t('routines.tasks.daysLate', { n: daysLate(task.due_date) })}`
                      : fmtDue(task.due_date)}
                  </span>
                {/if}
              </span>
            </label>
            <button
              type="button"
              class="pchip {task.priority}"
              disabled={task.done}
              onclick={() => patchTask(task, { priority: nextPriority(task.priority) })}
              title={$t('routines.tasks.priorityHint', { level: priorityLabel(task.priority) })}
            >
              {priorityLabel(task.priority)}
            </button>
            <button
              type="button"
              class="tdel"
              onclick={() => deleteTask(task)}
              title={$t('common.delete')}
              aria-label={$t('common.delete')}
            >
              <Icon name="trash" size={12} />
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/snippet}

{#snippet groupList()}
  <div class="groups" bind:this={boardEl}>
    {#each groups as g, gi (g.category?.id ?? 'none')}
      {@const key = g.category?.id ?? 'none'}
      {@const open = !collapsed.has(key)}
      {@const gdone = g.routines.reduce((n, r) => n + r.items.filter((i) => i.checked).length, 0)}
      {@const gtotal = g.routines.reduce((n, r) => n + r.items.length, 0)}
      <section class="group">
        <h2 class="ghead">
          <button
            class="gtoggle"
            onclick={() => toggleGroup(key)}
            aria-expanded={open}
            aria-controls="group-{key}"
          >
            <Icon name={open ? 'chevron-down' : 'chevron-right'} size={13} />
            <span
              class="dot"
              style:background={phaseColor(gi, g)}
              aria-hidden="true"
            ></span>
            {g.category?.name ?? $t('routines.templates.uncategorised')}
            <!-- Collapsed groups still report their progress, so folding one away never
                 hides whether it is finished. -->
            <span class="gcount" class:done={gtotal > 0 && gdone === gtotal}>{gdone}/{gtotal}</span>
          </button>
          <!-- Outside the fold control: ticking a whole phase off must not also collapse it. -->
          {#if gtotal > 0}
            <button
              class="gall"
              class:on={gdone === gtotal}
              disabled={busyGroups.has(key)}
              onclick={() => toggleGroupDone(g, gdone === gtotal)}
              title={gdone === gtotal
                ? $t('routines.page.uncheckCategoryHint')
                : $t('routines.page.checkCategoryHint')}
            >
              <Icon name={gdone === gtotal ? 'check-circle' : 'check'} size={13} />
              {gdone === gtotal
                ? $t('routines.page.uncheckCategory')
                : $t('routines.page.checkCategory')}
              <span class="kbd">⇧X</span>
            </button>
          {/if}
          {#if gi === 0 && groups.length > 1}
            <button class="gall gfold" onclick={toggleAllGroups}>
              <Icon name={allCollapsed ? 'chevron-down' : 'chevron-up'} size={13} />
              {allCollapsed ? $t('routines.page.expandAll') : $t('routines.page.collapseAll')}
            </button>
          {/if}
        </h2>

        {#if open}
        <div class="glist" id="group-{key}">
        {#each g.routines as r (r.id)}
          {@const done = r.items.filter((i) => i.checked).length}
          {@const doneAt = completedAt(r)}
          <div
            class="routine"
            class:complete={r.items.length > 0 && done === r.items.length}
            style:--cat={g.category?.color || 'var(--border)'}
          >
            <div class="rhead">
              <h3>{r.name}</h3>
              {#if doneAt}
                <span class="rdone" title={$t('routines.page.completedAt', { time: doneAt })}>
                  <Icon name="clock" size={12} />
                  {doneAt}
                </span>
              {/if}
              <span class="rcount">{done}/{r.items.length}</span>
              {#if r.items.length > 0}
                <button
                  class="rall"
                  class:on={done === r.items.length}
                  disabled={busyGroups.has(r.id)}
                  onclick={() => toggleRoutineDone(r, done === r.items.length)}
                  title={done === r.items.length
                    ? $t('routines.page.uncheckCategoryHint')
                    : $t('routines.page.checkCategoryHint')}
                >
                  <Icon name={done === r.items.length ? 'check-circle' : 'check'} size={12} />
                  {done === r.items.length
                    ? $t('routines.page.uncheckCategory')
                    : $t('routines.page.checkCategory')}
                </button>
              {/if}
              <a
                class="edit"
                href="/routines/templates"
                title={$t('routines.page.editInTemplates')}
                aria-label={$t('routines.page.editInTemplates')}
              >
                <Icon name="pencil" size={13} />
              </a>
              <button
                class="edit"
                onclick={() => duplicateRoutine(r)}
                title={$t('routines.templates.duplicate')}
                aria-label={$t('routines.templates.duplicate')}
              >
                <Icon name="copy" size={13} />
              </button>
            </div>

            {#if r.description}
              <p class="rdesc">{r.description}</p>
            {/if}

            <ul>
              {#each r.items as item (item.id)}
                <li>
                  <div class="itemrow">
                    <label class:done={item.checked}>
                      <input
                        type="checkbox"
                        checked={item.checked}
                        onchange={() => toggleItem(item)}
                        data-step={item.id}
                        data-group={key}
                      />
                      <span>{item.label}</span>
                    </label>
                    {#if item.url}
                      <a
                        class="ilink"
                        href={item.url}
                        target="_blank"
                        rel="noopener noreferrer nofollow"
                        title={item.link_label || item.url}
                      >
                        <Icon name="external-link" size={12} />
                        {item.link_label || $t('routines.templates.openLink')}
                      </a>
                    {/if}
                    {#if item.note}
                      <button
                        class="inote"
                        onclick={() => toggleNote(item.id)}
                        aria-expanded={expanded.has(item.id)}
                        aria-controls="note-{item.id}"
                      >
                        <Icon
                          name={expanded.has(item.id) ? 'chevron-down' : 'chevron-right'}
                          size={12}
                        />
                        {$t('routines.page.how')}
                      </button>
                    {/if}
                  </div>
                  {#if item.note && expanded.has(item.id)}
                    <!-- Sanitised server-side at write time (ammonia allowlist). -->
                    <div class="notebody" id="note-{item.id}">{@html item.note}</div>
                  {/if}
                </li>
              {/each}
            </ul>
          </div>
        {/each}
        </div>
        {/if}
      </section>
    {/each}
  </div>
{/snippet}

<div class="page v2">
  <div class="toolbar">
    <ModuleNav links={NAV_LINKS} label="routines.nav.label" />
    <div class="datenav">
      <button class="btn pill square" onclick={() => shiftDate(-1)} aria-label={$t('routines.page.previousDay')}>
        <Icon name="chevron-left" size={15} />
      </button>
      <input class="dpick" type="date" bind:value={date} aria-label={dayLabel} />
      <button class="btn pill square" onclick={() => shiftDate(1)} aria-label={$t('routines.page.nextDay')}>
        <Icon name="chevron-right" size={15} />
      </button>
      <button class="btn pill" onclick={() => (date = todayStr())}>
        {$t('routines.page.today')} <span class="kbd">T</span>
      </button>
    </div>
  </div>

  <ErrorText error={error} copyable />

  {#if board}
    {@render band()}

    {#if board.routines.length === 0}
      <EmptyState
        icon="check-square"
        title={$t('routines.page.noRoutinesDue')}
        description={$t('routines.page.emptyBoardHint')}
      >
        {#snippet action()}
          <a class="btn primary link" href="/routines/templates">
            {$t('routines.page.goToTemplates')}
          </a>
        {/snippet}
      </EmptyState>
    {/if}

    <div class="cols">
      {@render groupList()}
      <aside class="side">
        {@render tasks()}
        <div class="hints">
          <span><span class="kbd">J</span> <span class="kbd">K</span> {$t('routines.kbd.move')}</span>
          <span><span class="kbd">X</span> {$t('routines.kbd.check')}</span>
          <span><span class="kbd">⇧X</span> {$t('routines.kbd.checkGroup')}</span>
          <span><span class="kbd">H</span> {$t('routines.kbd.how')}</span>
        </div>
      </aside>
    </div>
  {:else if loading}
    <div class="sk-board" aria-busy="true">
      <Skeleton rows={4} height="2.4rem" gap="var(--space-3)" />
    </div>
  {/if}
</div>

<ConsistencyModal
  bind:open={showConsistency}
  marks={board?.marks ?? []}
  setMark={traderApi.setMark}
  title={$t('routines.consistency.title')}
  onchanged={(next) => (board = { ...board, marks: next, mark: next.find((m) => m.day === date)?.mark ?? null })}
/>

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: var(--space-6);
    gap: var(--space-4);
    overflow-y: auto;
  }

  .datenav {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .btn {
    background: var(--surface-2);
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-1) var(--space-3);
    color: var(--text);
    font-size: var(--text-base);
    cursor: pointer;
  }
  .btn.primary {
    border-color: var(--border-control);
    font-weight: var(--fw-medium);
  }
  /* The empty-state CTA is a link that has to read as the page's primary button. */
  /* An <a> styled as a button: keep the global .btn layer's inline-flex centring, or the
     label sits at the top of the box with the padding pooled underneath. */
  .btn.link {
    text-decoration: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  /* ── Quick tasks ── */
  .tasks {
    display: flex;
    flex-direction: column;
  }
  .thead {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
  }
  .tadd {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .tadd:focus-within {
    border-color: var(--accent);
  }
  /* Borderless inside the row's frame: the form owns the hairline and the focus color. */
  .ttitle-in,
  .tdue-in {
    background: transparent;
    border: none;
    box-shadow: none;
    padding: 0;
    min-width: 0;
  }
  .ttitle-in {
    flex: 1;
  }
  .tdue-in {
    flex: none;
    color: var(--muted);
  }
  .ttitle-in:focus,
  .tdue-in:focus {
    box-shadow: none;
  }
  .tsubmit,
  .tdel {
    flex: none;
    display: inline-flex;
    align-items: center;
    background: transparent;
    border: none;
    border-radius: var(--radius);
    padding: var(--space-1);
    color: var(--muted);
    cursor: pointer;
  }
  .tsubmit:hover:not(:disabled) {
    color: var(--text);
  }
  .tsubmit:disabled {
    opacity: 0.4;
    cursor: default;
  }

  /* Priority is a dot that cycles low, normal, high on click: one glance, one click,
     no menu for a three-way choice. */
  .pri {
    flex: none;
    width: 10px;
    height: 10px;
    padding: 0;
    border-radius: 50%;
    border: 1.5px solid var(--muted);
    background: transparent;
    cursor: pointer;
  }
  .pri.normal {
    border-color: var(--amber);
    background: color-mix(in srgb, var(--amber) 35%, transparent);
  }
  .pri.high {
    border-color: var(--red);
    background: var(--red);
  }
  .pri:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .tlist {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }
  .task {
    display: flex;
  }
  .task label {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    font-size: var(--text-base);
    cursor: pointer;
    padding: 2px 0;
  }
  .task label.done span {
    color: var(--muted);
    text-decoration: line-through;
  }
  .tdue {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    white-space: nowrap;
  }

  .groups {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .group {
    display: flex;
    flex-direction: column;
  }
  .ghead {
    display: flex;
    align-items: center;
  }
  /* The whole heading is the fold control — a category title is a big, obvious target,
     and there is nothing else to click on that row. */
  .gtoggle {
    display: flex;
    align-items: center;
    background: transparent;
    border: none;
    padding: var(--space-1) var(--space-2) var(--space-1) 0;
    margin-left: calc(var(--space-2) * -1);
    padding-left: var(--space-2);
    border-radius: var(--radius);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .gtoggle:hover {
    background: var(--surface-2);
  }
  .gcount {
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }
  /* Always visible, at both levels: a bulk tick you have to hover to discover is a bulk
     tick nobody uses. Kept as a hairline chip so a row of them still reads quieter than
     the checkboxes underneath. */
  .gall,
  .rall {
    display: inline-flex;
    align-items: center;
    flex: none;
    white-space: nowrap;
    cursor: pointer;
  }
  .gall:hover:not(:disabled),
  .rall:hover:not(:disabled) {
    border-color: var(--border-control);
  }
  .gall.on,
  .rall.on {
    border-color: var(--green);
  }
  .gall:disabled,
  .rall:disabled {
    cursor: progress;
  }
  .glist {
    display: flex;
    flex-direction: column;
  }
  .dot {
    flex: none;
  }

  .routine {
    border-left: 2px solid var(--cat);
  }
  .routine.complete {
    border-color: var(--green);
    border-left-color: var(--green);
  }
  .rhead {
    display: flex;
    align-items: center;
  }
  .rhead h3 {
    flex: 1;
    min-width: 0;
  }
  .rdone {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    white-space: nowrap;
  }
  .rcount {
    border-radius: var(--radius);
  }
  .edit {
    display: inline-flex;
    padding: 2px;
    background: none;
    border: 0;
    cursor: pointer;
  }

  .routine ul {
    list-style: none;
    margin-top: var(--space-2);
    display: flex;
    flex-direction: column;
  }
  .itemrow {
    display: flex;
  }
  .routine label {
    display: flex;
    cursor: pointer;
    padding: 2px 0;
  }
  .routine label.done span {
    color: var(--muted);
    text-decoration: line-through;
  }

  .ilink,
  .inote {
    background: transparent;
    border: none;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    text-decoration: none;
  }
  .ilink:hover,
  .inote:hover {
    color: var(--text-link);
  }

  .notebody {
    font-size: var(--text-sm);
  }
  .notebody :global(p) {
    margin: 0 0 var(--space-1);
  }
  .notebody :global(p:last-child) {
    margin-bottom: 0;
  }
  .notebody :global(ul),
  .notebody :global(ol) {
    margin: 0;
    padding-left: var(--space-4);
  }
  .notebody :global(a) {
    color: var(--text-link);
  }
  @media (max-width: 767px) {
    .ghead { flex-wrap: wrap; gap: var(--space-1); }
    .gtoggle { min-width: 0; text-align: left; overflow-wrap: anywhere; }
    .gall { margin-left: 0; }
    .gall,
    .rall { min-height: 44px; white-space: normal; }
    .rhead { flex-wrap: wrap; }
    .rhead h3 { flex: 1 1 100%; overflow-wrap: anywhere; }
    .edit { min-width: 44px; min-height: 44px; align-items: center; justify-content: center; margin-left: auto; }
    .routine label { min-height: 44px; align-items: center; overflow-wrap: anywhere; }
    .ilink,
    .inote { min-height: 44px; }
    .ilink { max-width: 100%; overflow-wrap: anywhere; }
    .notebody { margin-left: var(--space-4); overflow-wrap: anywhere; }
    .tadd { flex-wrap: wrap; }
    .ttitle-in { flex: 1 1 60%; min-height: 44px; }
    .task label { min-height: 44px; align-items: center; overflow-wrap: anywhere; }
    .tsubmit,
    .tdel { min-width: 44px; min-height: 44px; justify-content: center; }
    .pri { width: 14px; height: 14px; }
  }

  /* Room under the last card for the floating search and assistant shortcuts. */
  @media (max-width: 767px) {
    .page {
      padding-bottom: calc(80px + env(safe-area-inset-bottom));
    }
  }

  /* ══ Design V2 (trading-routines.html) ══ */
  .page.v2 {
    padding: var(--space-3);
    gap: 0;
  }
  .page.v2 > :global(*) {
    flex-shrink: 0;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    margin-bottom: var(--space-3);
  }
  .toolbar :global(.modnav) {
    margin: 0;
  }
  .toolbar .datenav {
    margin-left: auto;
    gap: 6px;
  }
  .dpick {
    height: var(--pill-h);
    width: auto;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }

  /* Hero band */
  .ring {
    flex: none;
  }
  .ring-empty {
    stroke: var(--border-band);
  }
  .ring-notch {
    fill: var(--bg-band);
  }
  .ring-num {
    font-family: var(--font-mono);
    font-size: 24px;
    font-weight: var(--weight-medium);
    fill: var(--text-on-band);
  }
  .ring-unit {
    font-size: 11px;
    fill: var(--text-on-band-accent);
  }
  .band-col.hb-day {
    align-self: center;
  }
  .hb-title {
    margin: 2px 0 var(--space-3);
    font-size: var(--text-28);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.025em;
    line-height: 1.15;
    color: var(--text-on-band);
  }
  .phases {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px var(--space-6);
    max-width: 460px;
  }
  .phase-row {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-bottom: 5px;
    font-size: 12.5px;
  }
  .phase-sq {
    width: 9px;
    height: 9px;
    border-radius: 2px;
    flex: none;
  }
  .phase-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .phase-n {
    margin-left: auto;
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    color: var(--text-on-band-accent);
  }
  .phase-bar {
    height: 4px;
    border-radius: 2px;
    background: var(--border-band);
    overflow: hidden;
  }
  .phase-bar > div {
    height: 100%;
    transition: width var(--dur-base) var(--ease-out);
  }
  .band-col.hb-week {
    flex: 0 1 320px;
    min-width: 240px;
    align-self: center;
  }
  .hb-week-head {
    display: flex;
    align-items: center;
    margin-bottom: 10px;
  }
  .bseg {
    margin-left: auto;
    display: inline-flex;
    padding: 2px;
    border-radius: 8px;
    background: var(--bg-band-raised);
  }
  .bseg button {
    height: 20px;
    padding: 0 7px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-on-band-muted);
    font-size: var(--text-11);
    cursor: pointer;
  }
  .bseg button.on {
    background: var(--accent);
    color: var(--accent-fg);
  }
  .strip {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 5px;
    margin-bottom: 6px;
  }
  .sday {
    height: 26px;
    padding: 0;
    border: none;
    border-radius: 6px;
    background: var(--bg-band-raised);
    cursor: pointer;
  }
  .sday.full {
    background: color-mix(in srgb, var(--accent) 55%, var(--bg-band));
  }
  .sday.action {
    background: color-mix(in srgb, var(--otw-amber) 55%, var(--bg-band));
  }
  .sday.cur {
    box-shadow: inset 0 -3px 0 var(--accent);
  }
  .strip.letters {
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-on-band-muted);
    text-align: center;
  }
  .strip.letters .cur {
    color: var(--text-on-band);
  }
  .hb-week-foot {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: var(--space-3);
  }
  .tally2 {
    padding: 2px 4px;
    margin-left: -4px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-on-band-accent);
    font-size: 12.5px;
    cursor: pointer;
  }
  .tally2:hover {
    background: var(--bg-band-raised);
  }
  .hb-week-foot :global(.btn.mint) {
    margin-left: auto;
  }
  .hb-week-foot :global(.btn.mint.on) {
    background: var(--bg-band-raised);
    color: var(--text-on-band-accent);
  }

  /* Phases and routines */
  .cols {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: flex-start;
  }
  .page.v2 .groups {
    flex: 999 1 560px;
    gap: 0;
  }
  .page.v2 .group {
    gap: 0;
  }
  .page.v2 .ghead {
    gap: 10px;
    margin: 22px 2px 10px;
    font-size: 17px;
    font-weight: var(--weight-semibold);
    letter-spacing: -0.015em;
  }
  .page.v2 .gtoggle {
    gap: 10px;
  }
  .page.v2 .gtoggle :global(svg) {
    color: var(--text-muted);
  }
  .page.v2 .dot {
    width: 12px;
    height: 12px;
    border-radius: 3px;
  }
  .page.v2 .gcount {
    font-family: var(--font-mono);
    font-size: var(--text-13);
    color: var(--text-muted);
  }
  .page.v2 .gcount.done {
    color: var(--up);
  }
  .page.v2 .gall,
  .page.v2 .rall {
    height: 26px;
    padding: 0 var(--space-2);
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
    gap: 6px;
  }
  .page.v2 .gall {
    margin-left: auto;
  }
  .page.v2 .gall + .gfold {
    margin-left: 0;
  }
  .page.v2 .gall :global(svg) {
    display: none;
  }
  .page.v2 .gall:hover:not(:disabled),
  .page.v2 .rall:hover:not(:disabled) {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  .page.v2 .gall.on,
  .page.v2 .rall.on {
    color: var(--up);
  }
  .page.v2 .glist {
    gap: var(--space-2);
  }
  .page.v2 .routine {
    padding: 0;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    overflow: hidden;
  }
  .page.v2 .rhead {
    gap: 10px;
    padding: 14px var(--space-4) var(--space-2);
  }
  .page.v2 .rhead h3 {
    font-size: 14px;
    font-weight: var(--weight-semibold);
  }
  .page.v2 .rcount {
    padding: 0;
    background: none;
    font-family: var(--font-mono);
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  .page.v2 .routine.complete .rcount,
  .page.v2 .rdone {
    color: var(--up);
  }
  .page.v2 .rdone {
    font-family: var(--font-mono);
    font-size: var(--text-12);
  }
  .page.v2 .edit {
    color: var(--text-muted);
    border-radius: 6px;
  }
  .page.v2 .edit:hover {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  .page.v2 .rdesc {
    margin: -6px var(--space-4) var(--space-2);
    font-size: 12.5px;
    color: var(--text-muted);
  }
  .page.v2 .routine ul {
    margin: 0;
    gap: 0;
  }
  .page.v2 .routine li {
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  .page.v2 .routine li:last-child {
    box-shadow: none;
  }
  .page.v2 .itemrow {
    align-items: center;
    gap: var(--space-3);
    min-height: 44px;
    padding: 0 var(--space-4);
    flex-wrap: nowrap;
  }
  .page.v2 .itemrow:hover {
    background: var(--bg-subtle);
  }
  .page.v2 .routine label {
    flex: 1;
    min-width: 0;
    align-items: center;
    gap: var(--space-3);
    font-size: 13.5px;
  }
  .page.v2 input[type='checkbox'] {
    width: 16px;
    height: 16px;
    margin: 0;
    flex: none;
    accent-color: var(--text-link);
  }
  .page.v2 .ilink,
  .page.v2 .inote {
    flex: none;
    padding: 2px var(--space-2);
    border-radius: 6px;
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .page.v2 .ilink {
    color: var(--text-secondary);
  }
  .page.v2 .ilink:hover {
    background: var(--bg-subtle);
  }
  .page.v2 .inote {
    color: var(--text-link);
    background: var(--channel-1-bg);
  }
  .page.v2 .inote :global(svg) {
    display: none;
  }
  .page.v2 .notebody {
    margin: 0 var(--space-4) 10px 44px;
    padding-left: var(--space-3);
    border-left: none;
    box-shadow: inset 2px 0 0 var(--border);
    color: var(--text-secondary);
  }

  /* Side column: quick tasks and the keyboard legend */
  .side {
    flex: 1 1 300px;
    max-width: 380px;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin-top: 22px;
  }
  .page.v2 .tasks {
    gap: 0;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    overflow: hidden;
  }
  .page.v2 .thead {
    margin: 0;
    padding: 14px var(--space-4) 10px;
    font-size: 14px;
    font-weight: var(--weight-semibold);
  }
  .page.v2 .thead .gcount {
    font-family: inherit;
    font-size: var(--text-12);
    font-weight: var(--weight-regular);
  }
  .page.v2 .tadd {
    height: 38px;
    margin: 0 var(--space-3) var(--space-2);
    padding: 0 var(--space-1) 0 var(--space-3);
    border: none;
    border-radius: 10px;
    background: var(--bg-sunken);
    transition: background-color var(--dur-fast) ease, transform var(--dur-fast) ease;
  }
  .page.v2 .tadd:focus-within {
    background: var(--focus-bg);
    transform: scale(var(--focus-scale));
  }
  .page.v2 .ttitle-in {
    font-size: var(--text-13);
  }
  .page.v2 .tdue-in {
    width: 7.5rem;
    font-size: var(--text-12);
  }
  .page.v2 .ttitle-in:focus,
  .page.v2 .tdue-in:focus {
    background: transparent;
    transform: none;
  }
  .page.v2 .tsubmit {
    padding: 0 var(--space-1);
  }
  .page.v2 .tsubmit:hover:not(:disabled) {
    background: transparent;
  }
  .page.v2 .tlist {
    gap: 0;
  }
  .page.v2 .task {
    gap: 10px;
    min-height: 44px;
    padding: 10px var(--space-4);
    align-items: flex-start;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  .page.v2 .task:last-child {
    box-shadow: none;
  }
  .page.v2 .task:hover {
    background: var(--bg-subtle);
  }
  .page.v2 .task .v2task {
    align-items: flex-start;
    gap: var(--space-3);
    padding: 0;
  }
  .page.v2 .task .v2task input {
    margin-top: 2px;
  }
  .tbody {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: 13.5px;
  }
  .v2task.done .ttl {
    color: var(--text-muted);
    text-decoration: line-through;
  }
  .page.v2 .tdue {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-muted);
  }
  .page.v2 .tdue.overdue {
    color: var(--down);
  }
  .pchip {
    flex: none;
    padding: 0 6px;
    border: none;
    border-radius: 5px;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
    text-transform: capitalize;
    cursor: pointer;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
  }
  .pchip.normal {
    background: var(--channel-1-bg);
    color: var(--channel-1-fg);
  }
  .pchip.high {
    background: var(--bg-active);
    color: var(--text-on-band-accent);
  }
  .pchip:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .page.v2 .tdel {
    margin-top: -2px;
    color: var(--text-muted);
  }
  .page.v2 .tdel:hover {
    color: var(--down);
  }
  .hints {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
    padding: var(--space-1);
    font-size: var(--text-12);
    color: var(--text-secondary);
  }
  @media (max-width: 767px) {
    .side {
      max-width: none;
    }
    /* The add row wraps on a phone: a fixed height would hide the date and Add under the card's clip. */
    .page.v2 .tadd {
      height: auto;
      min-height: 38px;
      padding-block: var(--space-1);
    }
    .hints {
      display: none;
    }
    .toolbar .datenav {
      margin-left: 0;
    }
    .phases {
      grid-template-columns: minmax(0, 1fr);
    }
    .hb-week {
      min-width: 0;
      flex-basis: 100%;
    }
  }
</style>
