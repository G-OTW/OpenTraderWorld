<script>
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  // Time Tracker module. Timer cards with play/stop (server-side running state), live
  // elapsed, budget alerts, and hourly-rate value. A resume prompt offers to revert a
  // timer that kept running while the browser was closed. Breakdown by day/week/month.
  import { onMount, onDestroy } from 'svelte';
  import {
    timeApi,
    fmtDuration,
    fmtHours,
    fmtMoney,
    budgetLevel,
    CURRENCIES
  } from '$lib/modules/time/api.js';
  import {
    fmtDateTime,
    entrySeconds,
    localInputToRfc3339
  } from '$lib/modules/time/api.js';
  import ProjectForm from '$lib/modules/time/ProjectForm.svelte';
  import BucketChart from '$lib/modules/time/BucketChart.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import QuickReminderButton from '$lib/modules/remindme/QuickReminderButton.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import { timerPins, isPinned, togglePin, syncProjects } from '$lib/modules/time/pins.svelte.js';
  import '$lib/modules/time/time-v2.css';

  let projects = $state([]);
  let state = $state({ display_currency: 'USD', any_running: false, last_seen_at: null });
  let loading = $state(true);
  let view = $state('timers'); // timers | breakdown

  // A live clock that ticks every second so running cards update; `now` drives elapsed.
  let now = $state(Date.now());
  // Client timestamp captured each time project data is loaded. `tracked_seconds` is the
  // truth at this instant, so running cards tick forward smoothly as `now - loadedAt`.
  let loadedAt = $state(Date.now());
  let tick;
  let heartbeatTimer;

  // Resume prompt: shown when a timer was still running and the app was away a while.
  let showResume = $state(false);

  let showForm = $state(false);
  let editing = $state(null);

  // Selected timer + its saved ranges (shown in the details section below the cards).
  let selectedId = $state(null);
  let entries = $state([]);
  let entriesLoading = $state(false);
  const selected = $derived(projects.find((p) => p.id === selectedId) ?? null);

  // Add-range form. Either an explicit end, or a duration (hours/minutes) from the start.
  let arStart = $state('');
  let arEnd = $state('');
  let arHours = $state('');
  let arMinutes = $state('');
  let arMode = $state('end'); // 'end' | 'duration'
  let arNote = $state('');
  let arError = $state('');
  let arSaving = $state(false);

  async function selectProject(p) {
    if (selectedId === p.id) {
      selectedId = null; // clicking the open card collapses it
      return;
    }
    selectedId = p.id;
    resetAddRange();
    await loadEntries();
  }

  async function loadEntries() {
    if (!selectedId) return;
    entriesLoading = true;
    entries = await timeApi.listEntries(selectedId, 200);
    entriesLoading = false;
  }

  function resetAddRange() {
    arStart = '';
    arEnd = '';
    arHours = '';
    arMinutes = '';
    arNote = '';
    arError = '';
  }

  async function addRange() {
    arError = '';
    const started_at = localInputToRfc3339(arStart);
    if (!started_at) {
      arError = $t('time.details.errPickStart');
      return;
    }
    const body = { started_at, note: arNote || undefined };
    if (arMode === 'end') {
      const ended_at = localInputToRfc3339(arEnd);
      if (!ended_at) {
        arError = $t('time.details.errPickEnd');
        return;
      }
      if (new Date(ended_at) <= new Date(started_at)) {
        arError = $t('time.details.errEndAfterStart');
        return;
      }
      body.ended_at = ended_at;
    } else {
      const secs = (Number(arHours) || 0) * 3600 + (Number(arMinutes) || 0) * 60;
      if (!(secs > 0)) {
        arError = $t('time.details.errDurationPositive');
        return;
      }
      body.duration_seconds = secs;
    }
    arSaving = true;
    try {
      await timeApi.createEntry(selectedId, body);
      resetAddRange();
      await Promise.all([loadEntries(), load()]); // refresh entries + the card's total
    } catch (e) {
      arError = e.message ?? $t('time.details.errAddRange');
    } finally {
      arSaving = false;
    }
  }

  // Confirm modals (no native alerts).
  let confirmEntry = $state(null); // entry pending deletion
  let confirmProject = $state(null); // project pending deletion

  function delEntry(en) {
    confirmEntry = en;
  }
  async function confirmDelEntry() {
    const en = confirmEntry;
    confirmEntry = null;
    await timeApi.deleteEntry(en.id);
    await Promise.all([loadEntries(), load()]);
  }

  // Breakdown state.
  let bd = $state(null);
  let bBucket = $state('day');
  let bProject = $state('');
  let bCategory = $state('');
  let bSince = $state('');
  let bUntil = $state('');
  // Chart metric: 'time' (hours) or 'cost' (value at each project's rate, display currency).
  let bMetric = $state('time');
  // Chart coloring: 'single' (one accent color) or 'multi' (one stacked segment per project).
  let bColor = $state('single');

  const categories = $derived([
    ...new Set(projects.map((p) => p.category).filter(Boolean))
  ]);

  // ── UI state (a user preference, kept in the database) ──
  // Active tab, the open timer card, and the breakdown filters survive a refresh.
  const PREFS_KEY = 'otw.time.prefs.v1';
  let prefsLoaded = false; // gate the save effect until after we restore
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the view is never echoed back as a write.
  let stored = '';

  /** Applies the stored tab and filters; returns the stored open card id, or null. */
  function loadPrefs(p) {
    p = p && typeof p === 'object' ? p : {};
    if (p.view === 'timers' || p.view === 'breakdown') view = p.view;
    if (['day', 'week', 'month'].includes(p.bBucket)) bBucket = p.bBucket;
    if (typeof p.bProject === 'string') bProject = p.bProject;
    if (typeof p.bCategory === 'string') bCategory = p.bCategory;
    if (typeof p.bSince === 'string') bSince = p.bSince;
    if (typeof p.bUntil === 'string') bUntil = p.bUntil;
    if (p.bMetric === 'time' || p.bMetric === 'cost') bMetric = p.bMetric;
    if (p.bColor === 'single' || p.bColor === 'multi') bColor = p.bColor;
    return Number.isInteger(p.selectedId) ? p.selectedId : null; // open timer card
  }
  const prefsSnapshot = () => ({ view, bBucket, bProject, bCategory, bSince, bUntil, bMetric, bColor, selectedId });

  // The stored view may arrive from the server after the page restored it. It only
  // arrives when nothing was written here first (a local write wins), so it applies as is.
  $effect(() =>
    onPref(PREFS_KEY, (p) => {
      if (!prefsLoaded) return; // the restore in onMount reads it itself
      const id = loadPrefs(p);
      if (id != null && id !== selectedId && projects.some((x) => x.id === id)) {
        selectedId = id;
        loadEntries();
      }
      stored = JSON.stringify(prefsSnapshot());
    })
  );

  // Persist on any change once initial load is done.
  $effect(() => {
    const snapshot = prefsSnapshot();
    if (!prefsLoaded) return;
    const json = JSON.stringify(snapshot);
    if (json === stored) return;
    stored = json;
    setPref(PREFS_KEY, snapshot);
  });

  onMount(async () => {
    const first = getPref(PREFS_KEY, {});
    const firstId = loadPrefs(first);
    await load();
    loading = false;
    // The server's copy may have replaced the browser's while the timers loaded.
    const latest = getPref(PREFS_KEY, {});
    const restoredId = latest === first ? firstId : loadPrefs(latest);
    // Reopen the previously selected card if it still exists.
    if (restoredId != null && projects.some((p) => p.id === restoredId)) {
      selectedId = restoredId;
      loadEntries();
    }
    // The restored view is what the preference holds: not written back.
    stored = JSON.stringify(prefsSnapshot());
    prefsLoaded = true;
    // If a timer is running and we were away > 2 min, offer to revert.
    if (state.any_running && state.last_seen_at) {
      const awayMs = Date.now() - new Date(state.last_seen_at).getTime();
      if (awayMs > 2 * 60 * 1000) showResume = true;
    }
    await timeApi.heartbeat();
    tick = setInterval(() => (now = Date.now()), 1000);
    // Heartbeat every 60s while open so "last seen" stays current for the revert flow.
    heartbeatTimer = setInterval(() => timeApi.heartbeat(), 60 * 1000);
  });

  onDestroy(() => {
    clearInterval(tick);
    clearInterval(heartbeatTimer);
  });

  async function load() {
    [projects, state] = await Promise.all([timeApi.listProjects(), timeApi.getState()]);
    // Anchor live timers to this load: tracked_seconds is the truth as of now.
    loadedAt = Date.now();
    syncProjects(projects, loadedAt); // the top-bar chip follows this page
  }

  // Card kebab menu: the id of the card whose menu is open.
  let menuFor = $state(null);
  function onWindowClick(e) {
    if (menuFor && !e.target.closest?.('.card-actions.open')) menuFor = null;
  }
  function onWindowKey(e) {
    if (menuFor && e.key === 'Escape') menuFor = null;
  }

  // A timer started or stopped from the top-bar chip: reload the cards.
  let seenRev = timerPins.rev;
  $effect(() => {
    const rev = timerPins.rev;
    if (rev === seenRev) return;
    seenRev = rev;
    load();
  });

  // ── Drag & drop reorder ──
  // dragId = card being dragged; dropId = card currently hovered as drop target.
  let dragId = $state(null);
  let dropId = $state(null);

  function onDragStart(e, p) {
    dragId = p.id;
    e.dataTransfer.effectAllowed = 'move';
  }
  function onDragOver(e, p) {
    if (!dragId || dragId === p.id) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    dropId = p.id;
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

    // Reorder locally, then persist the moved card's new position as the midpoint
    // between its new neighbours (halved below the first / +1 above the last).
    const list = [...projects];
    const fromIdx = list.findIndex((p) => p.id === from);
    const toIdx = list.findIndex((p) => p.id === target.id);
    if (fromIdx < 0 || toIdx < 0) return;
    const [moved] = list.splice(fromIdx, 1);
    list.splice(toIdx, 0, moved);
    projects = list; // optimistic

    const i = list.findIndex((p) => p.id === from);
    const prev = list[i - 1];
    const next = list[i + 1];
    let pos;
    if (!prev) pos = (next?.position ?? 1) - 1;
    else if (!next) pos = (prev.position ?? 0) + 1;
    else pos = (prev.position + next.position) / 2;

    try {
      await timeApi.setPosition(from, pos);
    } finally {
      await load();
    }
  }

  // Elapsed seconds for a card. `tracked_seconds` (closed + running, server-computed) is
  // accurate as of `loadedAt`; for a running timer we simply tick forward by the elapsed
  // wall-clock since load. Using a single fixed anchor (no per-render Date.now()) keeps the
  // display smooth and monotonic.
  function liveSeconds(p) {
    if (!p.running) return p.tracked_seconds;
    return p.tracked_seconds + Math.max(now - loadedAt, 0) / 1000;
  }

  async function toggle(p) {
    if (p.running) await timeApi.stop(p.id);
    else await timeApi.start(p.id);
    await load();
  }

  async function resumeKeep() {
    showResume = false;
  }
  async function resumeRevert() {
    await timeApi.revert();
    showResume = false;
    await load();
  }

  function openAdd() {
    editing = null;
    showForm = true;
  }
  function openEdit(p) {
    editing = p;
    showForm = true;
  }
  async function save(payload) {
    if (editing) await timeApi.updateProject(editing.id, payload);
    else await timeApi.addProject(payload);
    showForm = false;
    await load();
  }
  function del(p) {
    confirmProject = p;
  }
  async function confirmDelProject() {
    const p = confirmProject;
    confirmProject = null;
    if (selectedId === p.id) selectedId = null;
    await timeApi.deleteProject(p.id);
    await load();
  }

  // Breakdown fetch.
  const bFilter = $derived({
    bucket: bBucket,
    project_id: bProject,
    category: bCategory,
    since: bSince,
    until: bUntil
  });
  $effect(() => {
    if (view !== 'breakdown') return;
    const f = bFilter;
    timeApi.breakdown(f).then((d) => (bd = d));
  });

  // ── Per-timer ranking (below the totals) ──
  // The breakdown already carries each project's hours and value for the filtered window;
  // the list just re-sorts them. Sorting by cost puts unrated timers last (value 0).
  let bSort = $state('hours'); // 'hours' | 'cost'
  const rankedProjects = $derived(
    [...(bd?.projects ?? [])].sort((a, b) =>
      bSort === 'cost' ? b.value - a.value || b.hours - a.hours : b.hours - a.hours
    )
  );
  const rankTop = $derived(
    rankedProjects.reduce((mx, p) => Math.max(mx, bSort === 'cost' ? p.value : p.hours), 0)
  );

  // Drill-down: the runs behind one timer, over the same window as the breakdown.
  let openProject = $state(null); // project id, or null
  let runs = $state([]);
  let runsLoading = $state(false);

  async function toggleRuns(p) {
    if (openProject === p.id) {
      openProject = null;
      return;
    }
    openProject = p.id;
    runs = [];
    runsLoading = true;
    try {
      const r = await timeApi.listEntries(p.id, 500, { since: bSince, until: bUntil });
      if (openProject === p.id) runs = r;
    } finally {
      runsLoading = false;
    }
  }

  // Changing the filters invalidates whatever run list is open.
  $effect(() => {
    void bFilter;
    openProject = null;
    runs = [];
  });

  // Display-currency rate implied by the breakdown (value = hours × converted rate), so a
  // run's cost needs no second FX round-trip. 0 for a timer with no rate.
  const openRate = $derived.by(() => {
    const p = rankedProjects.find((x) => x.id === openProject);
    return p && p.hours > 0 ? p.value / p.hours : 0;
  });

  const cur = $derived(state.display_currency);
  async function setCurrency(v) {
    state = await timeApi.updateSettings({ display_currency: v });
    if (view === 'breakdown') bd = await timeApi.breakdown(bFilter);
  }

  function budgetPct(p) {
    if (!p.time_budget_hours) return null;
    return Math.min((liveSeconds(p) / 3600 / p.time_budget_hours) * 100, 100);
  }
  function rawPct(p) {
    if (!p.time_budget_hours) return 0;
    return (liveSeconds(p) / 3600 / p.time_budget_hours) * 100;
  }
  function rateValue(p) {
    if (!p.hourly_rate) return null;
    return (liveSeconds(p) / 3600) * p.hourly_rate;
  }
  // Cost of a single entry at the selected project's hourly rate.
  function entryCost(en) {
    if (!selected?.hourly_rate) return null;
    return (entrySeconds(en) / 3600) * selected.hourly_rate;
  }
  // Show the Cost column only when the selected project has an hourly rate.
  const showCost = $derived(!!selected?.hourly_rate);
</script>

<svelte:window onclick={onWindowClick} onkeydown={onWindowKey} />

<div class="time time-module">
  <header class="head">
    <div class="title">
      <h1>{$t('time.title')}</h1>
      <nav class="tabs">
        <button class:active={view === 'timers'} aria-pressed={view === 'timers'} onclick={() => (view = 'timers')}>{$t('time.tabs.timers')}</button>
        <button class:active={view === 'breakdown'} aria-pressed={view === 'breakdown'} onclick={() => (view = 'breakdown')}>{$t('time.tabs.breakdown')}</button>
      </nav>
    </div>
    <div class="head-right">
      <div class="cur-select">
        <span>{$t('time.display')}</span>
        <Dropdown
          value={cur}
          onpick={setCurrency}
          ariaLabel={$t('time.display')}
          options={CURRENCIES.map((c) => ({ value: c, label: c }))}
        />
      </div>
      <QuickReminderButton title={$t('time.addReminder')} />
      {#if view === 'timers'}
        <button class="primary" onclick={openAdd}><Icon name="plus" size={15} /> {$t('time.addProject')}</button>
      {/if}
    </div>
  </header>

  {#if showResume}
    <div class="resume">
      <span>
        <Icon name="clock" size={14} /> {$t('time.resume.body', { time: fmtDateTime(state.last_seen_at) })}
      </span>
      <div class="resume-actions">
        <button class="ghost" onclick={resumeKeep}>{$t('time.resume.keep')}</button>
        <button class="primary" onclick={resumeRevert}>{$t('time.resume.revert')}</button>
      </div>
    </div>
  {/if}

  {#if loading}
    <!-- Timer cards, so the skeleton is a grid of card shapes. -->
    <div class="cards" aria-busy="true">
      {#each Array.from({ length: 4 }, (_, i) => i) as i (i)}
        <div class="sk-card">
          <Skeleton height="1.1rem" width="55%" />
          <Skeleton height="1.8rem" width="40%" />
          <Skeleton height="0.8rem" width="70%" />
        </div>
      {/each}
    </div>
  {:else if view === 'timers'}
    {#if projects.length === 0}
      <EmptyState icon="timer" title={$t('time.emptyTitle')} description={$t('time.emptyBody')}>
        {#snippet action()}
          <button class="primary" onclick={openAdd}><Icon name="plus" size={15} /> {$t('time.addProject')}</button>
        {/snippet}
      </EmptyState>
    {:else}
      <div class="cards">
        {#each projects as p, i (p.id)}
          {@const level = budgetLevel(liveSeconds(p) / 3600, p.time_budget_hours)}
          <div
            class="card"
            class:selected={selectedId === p.id}
            class:dragging={dragId === p.id}
            class:drop-target={dropId === p.id}
            style:border-top-color={p.color || 'var(--accent)'}
            style:--tt-color={p.color || 'var(--accent)'}
            role="button"
            tabindex="0"
            draggable="true"
            ondragstart={(e) => onDragStart(e, p)}
            ondragover={(e) => onDragOver(e, p)}
            ondrop={(e) => onDrop(e, p)}
            ondragend={onDragEnd}
            onclick={() => selectProject(p)}
            onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && selectProject(p)}
          >
            <div class="card-head">
              <div class="names">
                <span class="pname">{p.name}</span>
                {#if p.category}<span class="cat">{p.category}</span>{/if}
              </div>
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
              <div class="card-actions" class:open={menuFor === p.id} onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
                <button
                  class="icon kebab"
                  class:on={isPinned(p.id)}
                  title={isPinned(p.id) ? `${$t('time.actions')} (${$t('time.pin.pinned')})` : $t('time.actions')}
                  aria-label={`${$t('time.actions')}: ${p.name}`}
                  aria-haspopup="menu"
                  aria-expanded={menuFor === p.id}
                  onclick={() => (menuFor = menuFor === p.id ? null : p.id)}
                >
                  {#if isPinned(p.id)}<Icon name="pin" size={13} />{/if}
                  <Icon name="more-vertical" size={15} />
                </button>
                {#if menuFor === p.id}
                  <div class="card-menu" role="menu">
                    <button role="menuitem" class:on={isPinned(p.id)} onclick={() => ((menuFor = null), togglePin(p.id))}>
                      <Icon name="pin" size={14} />{isPinned(p.id) ? $t('time.pin.unpin') : $t('time.pin.pin')}
                    </button>
                    <button role="menuitem" onclick={() => ((menuFor = null), openEdit(p))}>
                      <Icon name="pencil" size={14} />{$t('time.edit')}
                    </button>
                    <button role="menuitem" class="danger" onclick={() => ((menuFor = null), del(p))}>
                      <Icon name="trash" size={14} />{$t('time.delete')}
                    </button>
                  </div>
                {/if}
              </div>
            </div>

            <div class="elapsed {p.running ? 'running' : ''}">{fmtDuration(liveSeconds(p))}</div>

            <button
              class="toggle {p.running ? 'stop' : 'play'}"
              onclick={(e) => (e.stopPropagation(), toggle(p))}
            >
              {#if p.running}<Icon name="pause" size={13} /> {$t('time.stop')}{:else}<Icon name="play" size={13} /> {$t('time.start')}{/if}
            </button>

            {#if p.time_budget_hours}
              <div class="budget {level}">
                <div class="bar"><div class="fill" style:width={`${budgetPct(p)}%`}></div></div>
                <span class="budget-label">
                  {fmtHours(liveSeconds(p) / 3600)} / {fmtHours(p.time_budget_hours)}
                  ({rawPct(p).toFixed(0)}%)
                  {#if level === 'over'}— {$t('time.budget.over')}{:else if level === 'high'}— {$t('time.budget.high')}{:else if level === 'warn'}— {$t('time.budget.warn')}{/if}
                </span>
              </div>
            {/if}

            <div class="meta">
              {#if p.hourly_rate}
                <span class="rate">{fmtMoney(rateValue(p), p.rate_currency)}</span>
              {/if}
              {#if p.planned_end}
                <span class="due">{$t('time.due', { date: p.planned_end })}</span>
              {/if}
            </div>

            <!-- Touch screens: the drag reorder by tap, through the same drop handler. -->
            <div class="card-move">
              <button
                disabled={i === 0}
                onclick={(e) => (e.stopPropagation(), (dragId = p.id), onDrop(e, projects[i - 1]))}
                onkeydown={(e) => e.stopPropagation()}
                aria-label={`${$t('dashboard.moveUp')}: ${p.name}`}
              >
                <Icon name="arrow-up" size={14} /> {$t('dashboard.moveUp')}
              </button>
              <button
                disabled={i === projects.length - 1}
                onclick={(e) => (e.stopPropagation(), (dragId = p.id), onDrop(e, projects[i + 1]))}
                onkeydown={(e) => e.stopPropagation()}
                aria-label={`${$t('dashboard.moveDown')}: ${p.name}`}
              >
                <Icon name="arrow-down" size={14} /> {$t('dashboard.moveDown')}
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}

    {#if selected}
      <section class="details">
        <div class="details-head">
          <h2>
            <span class="dot" style:background={selected.color || 'var(--accent)'}></span>
            {$t('time.details.title', { name: selected.name })}
          </h2>
          <button class="ghost close" onclick={() => (selectedId = null)} title={$t('time.details.close')}><Icon name="x" size={13} /></button>
        </div>

        <form class="add-range" onsubmit={(e) => (e.preventDefault(), addRange())}>
          <div class="ar-row">
            <label class="ar-field">
              <span>{$t('time.details.start')}</span>
              <input type="datetime-local" bind:value={arStart} />
            </label>

            <div class="ar-mode">
              <div class="seg" role="group" aria-label={$t('time.details.rangeEndMode')}>
                <button type="button" class:active={arMode === 'end'} onclick={() => (arMode = 'end')}>{$t('time.details.endTime')}</button>
                <button type="button" class:active={arMode === 'duration'} onclick={() => (arMode = 'duration')}>{$t('time.details.duration')}</button>
              </div>
              {#if arMode === 'end'}
                <label class="ar-field">
                  <span>{$t('time.details.end')}</span>
                  <input type="datetime-local" bind:value={arEnd} />
                </label>
              {:else}
                <div class="ar-dur">
                  <label class="ar-field sm"><span>{$t('time.details.hours')}</span><input type="number" min="0" step="1" bind:value={arHours} placeholder="3" /></label>
                  <label class="ar-field sm"><span>{$t('time.details.min')}</span><input type="number" min="0" max="59" step="1" bind:value={arMinutes} placeholder="0" /></label>
                </div>
              {/if}
            </div>

            <label class="ar-field grow">
              <span>{$t('time.details.noteOptional')}</span>
              <input type="text" bind:value={arNote} placeholder={$t('time.details.notePlaceholder')} />
            </label>

            <button class="primary add-btn" type="submit" disabled={arSaving}>
              {arSaving ? $t('time.details.adding') : $t('time.details.addRange')}
            </button>
          </div>
          {#if arError}<p class="ar-error">{arError}</p>{/if}
        </form>

        <div class="entries-wrap">
          {#if entriesLoading}
            <p class="muted">{$t('time.details.loadingRanges')}</p>
          {:else if entries.length === 0}
            <p class="muted">{$t('time.details.noRanges')}</p>
          {:else}
            <table class="tbl entries">
              <thead>
                <tr>
                  <th>{$t('time.details.start')}</th>
                  <th>{$t('time.details.end')}</th>
                  <th class="num">{$t('time.details.duration')}</th>
                  {#if showCost}<th class="num">{$t('time.details.cost')}</th>{/if}
                  <th>{$t('time.details.note')}</th>
                  <th></th>
                </tr>
              </thead>
              <tbody>
                {#each entries as en (en.id)}
                  <tr>
                    <td data-label={$t('time.details.start')}>{fmtDateTime(en.started_at)}</td>
                    <td data-label={$t('time.details.end')}>{en.ended_at ? fmtDateTime(en.ended_at) : $t('time.details.running')}</td>
                    <td class="num" data-label={$t('time.details.duration')}>{fmtDuration(entrySeconds(en))}</td>
                    {#if showCost}<td class="num" data-label={$t('time.details.cost')}>{fmtMoney(entryCost(en), selected.rate_currency)}</td>{/if}
                    <td class="note" data-label={$t('time.details.note')}>{en.note || '—'}</td>
                    <td class="row-actions">
                      {#if en.ended_at}
                        <button class="icon" title={$t('time.details.deleteRange')} onclick={() => delEntry(en)}><Icon name="trash" size={14} /></button>
                      {/if}
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
        </div>
      </section>
    {/if}
  {:else}
    <section class="filters">
      <Dropdown
        bind:value={bBucket}
        ariaLabel={$t('time.breakdown.byDay')}
        options={[
          { value: 'day', label: $t('time.breakdown.byDay') },
          { value: 'week', label: $t('time.breakdown.byWeek') },
          { value: 'month', label: $t('time.breakdown.byMonth') }
        ]}
      />
      <Dropdown
        bind:value={bProject}
        ariaLabel={$t('time.breakdown.allProjects')}
        options={[
          { value: '', label: $t('time.breakdown.allProjects') },
          ...projects.map((p) => ({ value: p.id, label: p.name }))
        ]}
      />
      <Dropdown
        bind:value={bCategory}
        ariaLabel={$t('time.breakdown.allCategories')}
        options={[
          { value: '', label: $t('time.breakdown.allCategories') },
          ...categories.map((c) => ({ value: c, label: c }))
        ]}
      />
      <label class="date">{$t('time.breakdown.from')} <input type="date" bind:value={bSince} /></label>
      <label class="date">{$t('time.breakdown.to')} <input type="date" bind:value={bUntil} /></label>
    </section>

    <section class="bd">
      <div class="card chart-card">
        <div class="chart-head">
          <h3>
            {bMetric === 'cost' ? $t('time.breakdown.trackedCost') : $t('time.breakdown.trackedHours')}
            {#if bMetric === 'cost'}<span class="cur">({cur})</span>{/if}
          </h3>
          <div class="chart-toggles">
            <div class="seg" role="group" aria-label={$t('time.breakdown.chartMetric')}>
              <button class:active={bMetric === 'time'} onclick={() => (bMetric = 'time')}>{$t('time.breakdown.metricTime')}</button>
              <button class:active={bMetric === 'cost'} onclick={() => (bMetric = 'cost')}>{$t('time.breakdown.metricCost')}</button>
            </div>
            <div class="seg" role="group" aria-label={$t('time.breakdown.chartColoring')}>
              <button class:active={bColor === 'single'} onclick={() => (bColor = 'single')}>{$t('time.breakdown.overall')}</button>
              <button class:active={bColor === 'multi'} onclick={() => (bColor = 'multi')}>{$t('time.breakdown.perProject')}</button>
            </div>
          </div>
        </div>
        <BucketChart
          points={bd?.points ?? []}
          projects={bd?.projects ?? []}
          metric={bMetric}
          color={bColor}
          currency={cur}
        />
      </div>
      <div class="rail">
        <div class="stat big">
          <span class="lbl">{$t('time.breakdown.totalHours')}</span>
          <strong>{fmtHours(bd?.total_hours)}</strong>
        </div>
        <div class="stat big">
          <span class="lbl">{$t('time.breakdown.value')} <span class="cur">({cur})</span></span>
          <strong>{fmtMoney(bd?.total_value, cur)}</strong>
        </div>
      </div>

      <div class="card rank-card">
        <div class="chart-head">
          <h3>{$t('time.breakdown.byTimer')}</h3>
          <div class="seg" role="group" aria-label={$t('time.breakdown.rankBy')}>
            <button class:active={bSort === 'hours'} onclick={() => (bSort = 'hours')}>{$t('time.breakdown.totalHours')}</button>
            <button class:active={bSort === 'cost'} onclick={() => (bSort = 'cost')}>{$t('time.breakdown.totalCost')}</button>
          </div>
        </div>

        {#if rankedProjects.length === 0}
          <p class="muted">{$t('time.chart.empty')}</p>
        {:else}
          <table class="tbl rank">
            <thead>
              <tr>
                <th>{$t('time.breakdown.timer')}</th>
                <th class="num">{$t('time.breakdown.totalHours')}</th>
                <th class="num">{$t('time.breakdown.totalCost')} <span class="cur">({cur})</span></th>
                <th class="num">{$t('time.breakdown.share')}</th>
              </tr>
            </thead>
            <tbody>
              {#each rankedProjects as p (p.id)}
                <tr class="rank-row" class:open={openProject === p.id}>
                  <td>
                    <button class="name" onclick={() => toggleRuns(p)} aria-expanded={openProject === p.id}>
                      <Icon name={openProject === p.id ? 'chevron-down' : 'chevron-right'} size={13} />
                      <span class="dot" style:background={p.color || 'var(--accent)'}></span>
                      {p.name}
                    </button>
                  </td>
                  <td class="num">{fmtHours(p.hours)}</td>
                  <td class="num">{fmtMoney(p.value, cur)}</td>
                  <td class="num">
                    <span class="share">
                      <span
                        class="share-fill"
                        style:width="{rankTop > 0 ? ((bSort === 'cost' ? p.value : p.hours) / rankTop) * 100 : 0}%"
                        style:background={p.color || 'var(--accent)'}
                      ></span>
                    </span>
                  </td>
                </tr>
                {#if openProject === p.id}
                  <tr class="runs-row">
                    <td colspan="4">
                      {#if runsLoading}
                        <p class="muted">{$t('time.details.loadingRanges')}</p>
                      {:else if runs.length === 0}
                        <p class="muted">{$t('time.details.noRanges')}</p>
                      {:else}
                        <table class="tbl runs">
                          <thead>
                            <tr>
                              <th>{$t('time.details.start')}</th>
                              <th>{$t('time.details.end')}</th>
                              <th class="num">{$t('time.details.duration')}</th>
                              <th class="num">{$t('time.details.cost')}</th>
                              <th>{$t('time.details.note')}</th>
                            </tr>
                          </thead>
                          <tbody>
                            {#each runs as r (r.id)}
                              <tr>
                                <td>{fmtDateTime(r.started_at)}</td>
                                <td>{r.ended_at ? fmtDateTime(r.ended_at) : $t('time.details.running')}</td>
                                <td class="num">{fmtDuration(entrySeconds(r))}</td>
                                <td class="num">{fmtMoney((entrySeconds(r) / 3600) * openRate, cur)}</td>
                                <td class="note">{r.note || '—'}</td>
                              </tr>
                            {/each}
                          </tbody>
                        </table>
                      {/if}
                    </td>
                  </tr>
                {/if}
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    </section>
  {/if}
</div>

<Modal bind:open={showForm} size="md" title={editing ? $t('time.form.editTitle') : $t('time.form.newTitle')}>
  <ProjectForm initial={editing} {categories} onsubmit={save} oncancel={() => (showForm = false)} />
</Modal>
<Modal open={!!confirmEntry} size="sm" fit variant="confirm" title={$t('time.details.deleteRangeTitle')} onclose={() => (confirmEntry = null)}>
  <div class="confirm time-modal">
    <p>{$t('time.details.confirmDeleteRange')}</p>
    <div class="confirm-actions modal-actions">
      <button class="ghost" onclick={() => (confirmEntry = null)}>{$t('common.cancel')}</button>
      <button class="danger" onclick={confirmDelEntry}>{$t('time.delete')}</button>
    </div>
  </div>
</Modal>

<Modal open={!!confirmProject} size="sm" fit variant="confirm" title={$t('time.confirmDeleteTitle')} onclose={() => (confirmProject = null)}>
  <div class="confirm time-modal">
    <p>{@html $t('time.confirmDeleteBody', { name: confirmProject?.name })}</p>
    <div class="confirm-actions modal-actions">
      <button class="ghost" onclick={() => (confirmProject = null)}>{$t('common.cancel')}</button>
      <button class="danger" onclick={confirmDelProject}>{$t('time.delete')}</button>
    </div>
  </div>
</Modal>

<style>
  .time {
    padding: var(--space-6);
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    height: 100%;
    overflow-y: auto;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .title {
    display: flex;
    align-items: center;
    gap: var(--space-6);
  }
  .title h1 {
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
  }
  .tabs {
    display: flex;
    gap: var(--space-1);
    border-bottom: 0.5px solid var(--border);
  }
  .tabs button {
    background: transparent;
    border: none;
    border-bottom: 1.5px solid transparent;
    color: var(--muted);
    padding: 6px var(--space-3);
    border-radius: 0;
    cursor: pointer;
    font-size: var(--text-base);
    margin-bottom: -1px;
  }
  .tabs button.active {
    color: var(--text);
    border-bottom-color: var(--accent);
    font-weight: var(--fw-medium);
  }
  .head-right {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .cur-select {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
  }
  .resume {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    background: color-mix(in srgb, var(--amber) 14%, transparent);
    border: 0.5px solid color-mix(in srgb, var(--amber) 45%, transparent);
    border-radius: var(--radius-lg);
    padding: var(--space-3) var(--space-4);
    font-size: var(--text-base);
  }
  .resume-actions {
    display: flex;
    gap: var(--space-2);
    flex-shrink: 0;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: var(--space-4);
  }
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
    border-top: 1.5px solid var(--accent);
    border-radius: var(--radius-lg);
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .card.dragging {
    opacity: 0.5;
  }
  .card.drop-target {
    outline: 2px dashed var(--accent);
    outline-offset: -2px;
  }
  .card-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .names {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .pname {
    font-weight: var(--fw-medium);
  }
  .cat {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .card-actions {
    position: relative;
    display: flex;
  }
  /* The kebab hides until hover, unless its menu is open or the timer is pinned: then it
     stays in view, highlighted, with the pin beside the dots. */
  .kebab {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    border-radius: var(--radius-sm);
  }
  .card-actions:not(.open) .kebab:not(.on) {
    opacity: 0;
  }
  .card:hover .card-actions .kebab {
    opacity: 1;
  }
  .kebab.on {
    color: var(--text-link);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }
  .card-actions.open .kebab {
    background: var(--surface-2);
  }
  .card-menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: var(--z-dropdown);
    min-width: 200px;
    padding: var(--space-1);
    display: flex;
    flex-direction: column;
    background: var(--surface-raised);
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius);
    box-shadow: var(--shadow-2);
  }
  .card-menu button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 7px 10px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
    text-align: left;
    cursor: pointer;
  }
  .card-menu button :global(svg) {
    color: var(--muted);
  }
  .card-menu button:hover {
    background: var(--surface-2);
  }
  .card-menu button.on :global(svg) {
    color: var(--text-link);
  }
  .card-menu button.danger,
  .card-menu button.danger :global(svg) {
    color: var(--red);
  }
  .card-move {
    display: none;
  }
  /* No hover on a touch screen: the card's edit and delete stay in view, and the drag
     reorder gets its Move up / Move down buttons. */
  @media (max-width: 1099px), (hover: none) {
    .card-actions:not(.open) .kebab:not(.on) {
      opacity: 1;
    }
    .card-move {
      display: flex;
      gap: var(--space-2);
    }
    .card-move button {
      flex: 1;
      min-width: 0;
      min-height: 44px;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: var(--space-1);
      border: 0.5px solid var(--border);
      border-radius: var(--radius);
      background: var(--surface);
      color: var(--text);
      cursor: pointer;
    }
    .card-move button:disabled {
      opacity: 0.45;
      cursor: default;
    }
  }
  .icon:hover {
    color: var(--text);
  }
  .elapsed {
    font-size: var(--text-xl);
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }
  .elapsed.running {
    color: var(--green);
  }
  .toggle {
    border: none;
    border-radius: var(--radius);
    padding: var(--space-2);
    cursor: pointer;
    font-weight: var(--fw-medium);
    font-size: var(--text-base);
  }
  .toggle.play {
    background: color-mix(in srgb, var(--green) 18%, transparent);
    color: var(--green);
  }
  .toggle.stop {
    background: color-mix(in srgb, var(--red) 18%, transparent);
    color: var(--red);
  }
  .budget {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .bar {
    height: 6px;
    background: var(--surface-2, var(--border));
    border-radius: 0;
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--muted);
    transition: width 0.5s ease;
  }
  .budget.warn .fill {
    background: var(--amber);
  }
  .budget.high .fill,
  .budget.over .fill {
    background: var(--red);
  }
  .budget-label {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .budget.over .budget-label,
  .budget.high .budget-label {
    color: var(--red);
  }
  .budget.warn .budget-label {
    color: var(--amber-text, var(--amber));
  }
  .meta {
    display: flex;
    justify-content: space-between;
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .rate {
    color: var(--green);
    font-weight: var(--fw-medium);
  }
  /* Breakdown */
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }
  .filters .date {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
  }
  .bd {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .card.chart-card h3 {
    font-size: var(--text-base);
    font-weight: var(--fw-medium);
    margin-bottom: var(--space-3);
  }
  .chart-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }
  .chart-head h3 {
    margin-bottom: 0;
  }
  .chart-toggles {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    justify-content: flex-end;
  }
  .rail {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: var(--space-3);
  }
  /* Per-timer ranking: a row per timer, expanding into its runs. */
  .rank-card h3 {
    font-size: var(--text-base);
    font-weight: var(--fw-medium);
  }
  table.rank {
    width: 100%;
  }
  table.rank .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  table.rank th .cur {
    text-transform: none;
  }
  .rank-row .name {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    background: none;
    border: none;
    padding: 0;
    color: var(--text);
    font-size: inherit;
    cursor: pointer;
    text-align: left;
  }
  .rank-row .name:hover {
    color: var(--text-link);
  }
  .rank-row .dot {
    width: 8px;
    height: 8px;
    display: inline-block;
    flex: none;
  }
  .rank-row.open {
    background: var(--surface-2);
  }
  /* Proportion of the ranked metric, relative to the biggest timer. */
  .share {
    display: inline-block;
    width: 84px;
    height: 6px;
    background: var(--surface-2, var(--border));
    overflow: hidden;
    vertical-align: middle;
  }
  .share-fill {
    display: block;
    height: 100%;
  }
  .runs-row > td {
    padding: 0 0 var(--space-3) var(--space-6);
    background: var(--surface-2);
  }
  table.runs {
    width: 100%;
    font-size: var(--text-sm);
  }
  table.runs .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  table.runs .note {
    white-space: normal;
    color: var(--muted);
  }
  .runs-row .muted {
    padding: var(--space-3) 0;
  }
  .stat {
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-3) var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .stat .lbl {
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .stat strong {
    font-size: var(--text-md);
  }
  .stat.big strong {
    font-size: var(--text-lg);
  }
  .cur {
    color: var(--muted);
    font-weight: var(--fw-normal);
    text-transform: none;
  }
  .empty {
    border: 0.5px dashed var(--border);
    border-radius: var(--radius-lg);
    padding: var(--space-8);
    text-align: center;
    color: var(--muted);
    font-size: var(--text-base);
  }
  .muted {
    color: var(--dim);
    font-size: var(--text-base);
  }

  /* Card selection */
  .card {
    cursor: pointer;
  }
  .card.selected {
    border-color: var(--accent);
    background: var(--surface-2);
  }

  /* Details section (selected timer's ranges) */
  .details {
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: var(--radius-lg);
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .details-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .details-head h2 {
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .details-head .dot {
    width: 10px;
    height: 10px;
    border-radius: 0;
    display: inline-block;
  }
  .close {
    padding: var(--space-1) var(--space-2);
  }

  .add-range {
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-3);
    background: var(--surface-2, var(--surface));
  }
  .ar-row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3);
  }
  .ar-field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .ar-field.grow {
    flex: 1;
    min-width: 160px;
  }
  .ar-field.sm {
    width: 72px;
  }
  .ar-mode {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .ar-dur {
    display: flex;
    gap: var(--space-2);
  }
  .seg {
    display: inline-flex;
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
    width: fit-content;
  }
  .seg button {
    background: transparent;
    border: none;
    color: var(--muted);
    padding: var(--space-1) 10px;
    font-size: var(--text-xs);
    cursor: pointer;
  }
  .seg button.active {
    background: var(--surface-2);
    color: var(--text);
  }
  .add-btn {
    height: 33px;
  }
  .ar-error {
    color: var(--red);
    font-size: var(--text-sm);
    margin-top: var(--space-2);
  }

  .entries-wrap {
    max-height: 320px;
    overflow-y: auto;
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
  }
  table.entries {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  table.entries th,
  table.entries td {
    text-align: left;
    padding: var(--space-2) var(--space-3);
    border-bottom: 0.5px solid var(--border);
    white-space: nowrap;
  }
  table.entries th {
    position: sticky;
    top: 0;
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
    background: var(--surface);
  }
  table.entries tbody tr:last-child td {
    border-bottom: none;
  }
  table.entries .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  table.entries .note {
    white-space: normal;
    color: var(--muted);
  }
  table.entries .row-actions {
    text-align: right;
  }
  .entries-wrap .muted {
    padding: var(--space-4);
  }

  .confirm p {
    font-size: var(--text-base);
    line-height: 1.5;
  }
  .confirm-actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-4);
  }
  @media (max-width: 767px) {
    .time { padding-bottom: 80px; }
    .head { align-items: flex-start; flex-wrap: wrap; gap: var(--space-3); }
    .title { width: 100%; flex-wrap: wrap; gap: var(--space-2); }
    .tabs { flex-wrap: wrap; }
    .tabs button { min-height: 44px; white-space: normal; }
    .head-right { width: 100%; flex-wrap: wrap; gap: var(--space-2); }
    .head-right button { min-height: 44px; white-space: normal; }
    .resume { align-items: flex-start; flex-wrap: wrap; }
    .resume-actions { flex-wrap: wrap; }
    .chart-head { align-items: flex-start; flex-wrap: wrap; }
    .chart-toggles { flex-wrap: wrap; justify-content: flex-start; }
    .cards { grid-template-columns: minmax(0, 1fr); }
    .names { min-width: 0; overflow-wrap: anywhere; }
    .card-actions .kebab, .close { min-width: 44px; min-height: 44px; justify-content: center; }
    .card-menu button { min-height: 44px; }
    .toggle { min-height: 44px; }
    .details { padding: var(--space-3); }
    .details-head h2 { min-width: 0; overflow-wrap: anywhere; }
    /* Add-range form: one field per line, the submit full width under them. */
    .ar-row { flex-direction: column; align-items: stretch; }
    .ar-field.grow { min-width: 0; }
    .ar-field input { width: 100%; min-width: 0; }
    .ar-dur .ar-field.sm { flex: 1; width: auto; }
    .seg button { min-height: 44px; }
    .add-btn { height: auto; min-height: 44px; }
    table.entries .row-actions .icon { min-width: 44px; min-height: 44px; }
    /* Phone: a time range reads as a card, each value under its column name. */
    .entries-wrap { max-height: min(60dvh, 480px); }
    table.entries, table.entries tbody { display: block; }
    table.entries thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
    table.entries tbody tr { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-2) var(--space-3); padding: var(--space-3); border-bottom: 0.5px solid var(--border); }
    table.entries tbody tr:last-child { border-bottom: none; }
    table.entries td { display: block; padding: 0; border: none; text-align: left; white-space: normal; overflow-wrap: anywhere; }
    table.entries .num { text-align: left; }
    table.entries td.note, table.entries td.row-actions { grid-column: 1 / -1; }
    table.entries td.row-actions { display: flex; justify-content: flex-end; }
    table.entries td.row-actions:empty { display: none; }
    table.entries td[data-label]::before { content: attr(data-label); display: block; font-size: 10px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); }
    .filters :global(.dd) { flex: 1 1 140px; }
    .filters .date { flex: 1 1 140px; }
    .filters .date input { min-width: 0; flex: 1; }
    table.rank th { white-space: normal; height: auto; padding: var(--space-1) var(--space-2); }
    table.rank td { padding: 0 var(--space-2); }
    .share { width: 48px; }
    .runs-row > td { padding-left: var(--space-2); }
  }
  /* Ranking below the desktop width: the table scrolls inside its card when the figures do
     not fit, and the drill-down runs scroll inside their row without widening it. */
  @media (max-width: 1099px) {
    table.rank { display: block; overflow-x: auto; }
    .rank-row .name { min-height: 44px; overflow-wrap: anywhere; }
    table.runs { display: block; overflow-x: auto; width: 0; min-width: 100%; }
  }
</style>
