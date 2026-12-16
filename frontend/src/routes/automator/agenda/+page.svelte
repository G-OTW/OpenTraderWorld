<script>
  // The agenda: what is going to run, and when. Occurrences are materialized server-side,
  // so the calendar shows the same instants the scheduler will act on rather than a second
  // implementation of the timezone maths.
  import { onMount, onDestroy } from 'svelte';
  import {
    Calendar,
    dayGridPlugin,
    timeGridPlugin,
    classicTheme,
    fcClassHooks
  } from '$lib/modules/calendar/fullcalendar.js';
  import Icon from '$lib/ui/Icon.svelte';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import ModuleNav from '$lib/ui/ModuleNav.svelte';
  import Select from '$lib/ui/Select.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { automatorApi, NAV_LINKS } from '$lib/modules/automator/api.js';
  import '$lib/modules/automator/automator-v2.css';
  import { t, locale } from '$lib/i18n';

  let el = $state(null);
  let cal = null;
  let error = $state('');
  let truncated = $state(false);
  let workflows = $state([]);
  let filter = $state('');
  let range = $state(null);
  let title = $state('');
  let view = $state('dayGridMonth');
  let loading = $state(true);
  let count = $state(0);
  let timezone = $state('');
  let requestId = 0;

  // Workflow colour is stable across navigation and filtering; colour never carries text.
  function tone(id) {
    return [...id].reduce((hash, char) => (hash * 31 + char.charCodeAt(0)) >>> 0, 0) % 4;
  }

  function span(className, text) {
    const node = document.createElement('span');
    node.className = className;
    node.textContent = text;
    return node;
  }

  function eventContent(info) {
    const box = document.createElement('div');
    box.className = 'run-content';
    box.append(span('run-name', info.event.title), span('run-time', info.timeText));
    return { domNodes: [box] };
  }

  onMount(() => {
    timezone = Intl.DateTimeFormat().resolvedOptions().timeZone;
    cal = new Calendar(el, {
      plugins: [classicTheme, dayGridPlugin, timeGridPlugin],
      ...fcClassHooks,
      initialView: 'dayGridMonth',
      headerToolbar: false,
      borderless: true, // the panel draws the frame
      height: '100%',
      firstDay: 1,
      nowIndicator: true,
      fixedWeekCount: false,
      // The "+N more" popover mounts in <body>: its own class carries the agenda styles to it.
      popoverClass: 'fc-popover otw-agenda-popover',
      allDaySlot: false,
      slotMinHeight: 40, // px per half hour: a run's name and time fit in its block
      dayMaxEvents: 2,
      eventDisplay: 'block',
      eventTimeFormat: { hour: '2-digit', minute: '2-digit', hour12: false },
      displayEventEnd: false,
      eventContent,
      eventDidMount: ({ el, event }) => {
        el.title = `${event.title} · ${event.start?.toLocaleString($locale)} (${timezone})`;
      },
      datesSet: (info) => {
        title = info.view.title;
        view = info.view.type;
        range = { from: info.start.toISOString(), to: info.end.toISOString() };
        refresh();
      }
    });
    cal.render();
  });

  onDestroy(() => {
    requestId += 1;
    cal?.destroy();
    cal = null;
  });

  async function refresh() {
    if (!range) return;
    const id = ++requestId;
    loading = true;
    error = '';
    try {
      const r = await automatorApi.agenda(range.from, range.to, filter || null);
      if (id !== requestId || !cal) return;
      truncated = !!r.truncated;
      count = (r.events ?? []).filter((e) =>
        new Date(e.at) >= cal.view.currentStart && new Date(e.at) < cal.view.currentEnd
      ).length;
      cal.batchRendering(() => {
        cal.removeAllEvents();
        cal.getEventSources().forEach((source) => source.remove());
        cal.addEventSource(
          (r.events ?? []).map((e) => ({
            title: e.workflow,
            start: e.at,
            allDay: false,
            url: `/automator/${e.workflow_id}`,
            className: `agenda-run run-tone-${tone(e.workflow_id)}`
          }))
        );
      });
    } catch (e) {
      if (id !== requestId || !cal) return;
      error = e.message;
      cal.removeAllEvents();
      count = 0;
      truncated = false;
    } finally {
      if (id === requestId) loading = false;
    }
  }

  // The filter list comes from the schedules call, which the agenda does not return.
  onMount(async () => {
    try {
      const r = await automatorApi.schedules();
      workflows = r.workflows ?? [];
    } catch {
      workflows = [];
    }
  });

  const options = $derived([
    { value: '', label: $t('automator.agenda.allWorkflows') },
    ...workflows.map((w) => ({ value: w.id, label: w.name }))
  ]);

  function move(direction) {
    if (direction < 0) cal?.prev();
    else cal?.next();
  }

  function today() {
    cal?.today();
  }

  function setView(next) {
    cal?.changeView(next);
  }
</script>

<div class="page automator">
  <ModuleNav links={NAV_LINKS} label="automator.nav.label" />
  <PageHeader title={$t('automator.agenda.title')} subtitle={$t('automator.agenda.subtitle')}>
    {#snippet actions()}
      <div class="filter">
        <Select options={options} bind:value={filter} onpick={refresh} placeholder={$t('automator.agenda.allWorkflows')} />
      </div>
    {/snippet}
  </PageHeader>

  <ErrorText error={error} />
  {#if truncated}
    <p class="hint">{$t('automator.agenda.truncated')}</p>
  {/if}

  <section class="calendar-panel" aria-label={$t('automator.agenda.title')}>
    <div class="toolbar">
      <div class="period-title">
        <!-- The year set apart so it shows in mono. -->
        <h2 aria-live="polite">{#each title.split(/(\d+)/) as part, i (i)}{#if i % 2}<span class="yr">{part}</span>{:else}{part}{/if}{/each}</h2>
      </div>
      <div class="period-nav">
        <button class="today-button" onclick={today}>{$t('calendar.toolbar.today')}</button>
        <div class="arrow-group">
          <button
            class="icon-button"
            onclick={() => move(-1)}
            title={$t('calendar.toolbar.previous')}
            aria-label={$t('calendar.toolbar.previous')}
          >
            <Icon name="chevron-left" size={15} />
          </button>
          <button
            class="icon-button"
            onclick={() => move(1)}
            title={$t('calendar.toolbar.next')}
            aria-label={$t('calendar.toolbar.next')}
          >
            <Icon name="chevron-right" size={15} />
          </button>
        </div>
      </div>

      <div class="view-switch" role="group" aria-label={$t('automator.agenda.view')}>
        <button
          class:active={view === 'dayGridMonth'}
          aria-pressed={view === 'dayGridMonth'}
          onclick={() => setView('dayGridMonth')}
        >
          <Icon name="calendar-days" size={14} />
          {$t('calendar.toolbar.month')}
        </button>
        <button
          class:active={view === 'timeGridWeek'}
          aria-pressed={view === 'timeGridWeek'}
          onclick={() => setView('timeGridWeek')}
        >
          <Icon name="timeline" size={14} />
          {$t('calendar.toolbar.week')}
        </button>
        <!-- Phones: one day as a single column, the agenda that fits a narrow screen. -->
        <button
          class="mobile-day"
          class:active={view === 'timeGridDay'}
          aria-pressed={view === 'timeGridDay'}
          onclick={() => setView('timeGridDay')}
        >
          <Icon name="list" size={14} />
          {$t('calendar.toolbar.day')}
        </button>
      </div>
    </div>
    <div class="calendar-scroll" aria-busy={loading}>
      <!-- `fc` marks the host for the calendar rules; FullCalendar 7 no longer adds it. -->
      <div class="cal fc" class:loading bind:this={el}></div>
    </div>
    <footer class="calendar-footer">
      <span class="calendar-status" role="status">
        <span class="status-dot" class:busy={loading} class:failed={!!error}></span>
        {#if loading}{$t('common.loading')}
        {:else if error}{$t('automator.agenda.unavailable')}
        {:else if count === 0}{$t('automator.agenda.empty')}
        {:else}
          {@const parts = $t('automator.agenda.occurrences', { count: '\u0000' }).split('\u0000')}
          {parts[0]}<span class="count">{count}{truncated ? '+' : ''}</span>{parts.slice(1).join('')}
        {/if}
      </span>
      <span class="timezone" title={$t('automator.agenda.localTime')}>
        <Icon name="globe" size={13} strokeWidth={1.5} />{timezone}
      </span>
    </footer>
  </section>
</div>

<style>
  .page {
    width: 100%;
    max-width: 100vw;
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: var(--space-6);
    min-height: 0;
    min-width: 0;
  }
  .page :global(.modnav) {
    flex: none;
    overflow-x: auto;
  }
  .page :global(.modnav a) { flex: none; }
  .filter {
    min-width: 200px;
  }
  .hint {
    margin: 0 0 var(--space-2);
    font-size: var(--text-xs);
    color: var(--amber-ink, var(--amber));
  }

  /* The agenda is one working surface, not a loose FullCalendar table. */
  .calendar-panel {
    flex: 1;
    min-height: 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    container-type: inline-size;
  }

  .toolbar {
    flex: none;
    min-height: 82px;
    display: flex;
    align-items: center;
    gap: var(--space-6);
    padding: var(--space-4) var(--space-6);
    background: var(--surface);
    border-bottom: var(--hairline) solid var(--border);
  }

  h2 {
    margin: 0;
    color: var(--text);
    font-size: 21px;
    font-weight: var(--fw-medium);
    letter-spacing: -0.015em;
    line-height: var(--lh-tight);
    white-space: nowrap;
  }

  .period-title {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .period-nav,
  .arrow-group,
  .view-switch {
    display: flex;
    align-items: center;
  }
  .period-nav {
    justify-self: start;
    gap: var(--space-2);
  }
  .arrow-group,
  .view-switch {
    gap: 2px;
  }
  .view-switch {
    margin-left: auto;
    border-radius: var(--radius);
    background: var(--surface-2);
    padding: var(--space-1);
    border: 1px solid var(--border);
  }

  .icon-button,
  .today-button,
  .view-switch button {
    border: 0;
    color: var(--muted);
    background: transparent;
    font: inherit;
    font-size: var(--text-sm);
    line-height: 1;
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .icon-button {
    width: 34px;
    height: 32px;
    display: grid;
    place-items: center;
    padding: 0;
    border-radius: var(--radius-sm);
  }
  .today-button {
    height: 34px;
    padding: 0 var(--space-3);
    border: 1px solid var(--border-control);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
    font-weight: var(--fw-medium);
  }
  .view-switch button {
    min-height: 32px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
  }
  .icon-button:hover,
  .today-button:hover,
  .view-switch button:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .view-switch button.active {
    color: var(--text);
    background: var(--surface-raised);
    box-shadow: var(--shadow-1);
    font-weight: var(--fw-medium);
  }
  .icon-button:focus-visible,
  .today-button:focus-visible,
  .view-switch button:focus-visible {
    position: relative;
    z-index: 1;
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .calendar-scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
  }
  .cal {
    height: 100%;
    min-width: 980px;
    background: var(--surface);
    transition: opacity var(--dur-fast) var(--ease);
  }
  .cal.loading {
    opacity: 0.45;
    pointer-events: none;
  }
  .calendar-footer {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
    min-height: 44px;
    padding: var(--space-3) var(--space-6);
    border-top: 1px solid var(--border);
    color: var(--muted);
    font-size: var(--text-11);
  }
  .calendar-status,
  .timezone {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .timezone { color: var(--muted); }
  .status-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
  }
  .status-dot.busy { background: var(--dim); }
  .status-dot.failed { background: var(--red); }

  /* FullCalendar mounts on `.cal` itself, so the theme variables target the host node.
     `--fc-today-bg-color` is this page's own variable, read by the rules below. */
  .cal:global(.fc),
  :global(.otw-agenda-popover) {
    --fc-today-bg-color: color-mix(in srgb, var(--accent) 4%, var(--surface));
    --fc-classic-border: color-mix(in srgb, var(--border-control) 38%, var(--surface));
    --fc-classic-strong-border: var(--border-control);
    --fc-classic-background: var(--surface);
    --fc-classic-foreground: var(--text);
    --fc-classic-muted-foreground: var(--muted);
    --fc-classic-faint-foreground: var(--dim);
    --fc-classic-faint: color-mix(in srgb, var(--text) 3%, transparent);
    --fc-classic-muted: var(--surface-2);
    --fc-classic-strong: color-mix(in srgb, var(--text) 14%, transparent);
    --fc-classic-today: var(--fc-today-bg-color);
    --fc-classic-primary: var(--accent);
    --fc-classic-primary-foreground: var(--text);
    --fc-classic-event: color-mix(in srgb, var(--accent) 16%, var(--surface));
    --fc-classic-event-contrast: var(--text);
    --fc-classic-now: var(--red);
    color: var(--text);
    font-family: var(--font);
  }

  .cal:global(.fc) :global(a) {
    color: inherit;
    text-decoration: none;
  }

  /* Quiet weekday rail and calendar cells. */
  .cal:global(.fc) :global(.fc-col-header-cell) {
    height: 44px;
    vertical-align: middle;
    border-left-color: transparent;
    border-right-color: transparent;
    background: var(--surface);
    text-align: left;
  }
  .cal:global(.fc) :global(.fc-col-header-cell-cushion) {
    padding: 0 var(--space-4);
    color: var(--muted);
    font-size: var(--text-11);
    font-weight: var(--fw-medium);
    letter-spacing: 0.075em;
    text-transform: uppercase;
  }
  .cal:global(.fc) :global(.fc-daygrid-day),
  .cal:global(.fc) :global(.fc-timegrid-col) {
    background: var(--surface);
    transition: background var(--dur-fast) var(--ease);
  }
  .cal:global(.fc) :global(.fc-day-sat),
  .cal:global(.fc) :global(.fc-day-sun) {
    background: color-mix(in srgb, var(--surface-2) 28%, var(--surface));
  }
  .cal:global(.fc) :global(.fc-day-other) {
    background: color-mix(in srgb, var(--surface-2) 48%, var(--surface));
  }
  .cal:global(.fc) :global(.fc-daygrid-day:hover),
  .cal:global(.fc) :global(.fc-timegrid-col:hover) {
    background: var(--surface-hover);
  }
  .cal:global(.fc) :global(.fc-day-today) {
    background: var(--fc-today-bg-color) !important;
  }
  .cal:global(.fc) :global(.fc-daygrid-day-top) {
    flex-direction: row;
    justify-content: flex-start;
  }
  .cal:global(.fc) :global(.fc-daygrid-day-number) {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    margin: 10px 10px 6px;
    padding: 0;
    border-radius: 50%;
    color: var(--text);
    font-size: var(--text-12);
    line-height: 1;
    text-align: center;
  }
  .cal:global(.fc) :global(.fc-day-today .fc-daygrid-day-number) {
    background: var(--accent);
    color: var(--accent-contrast);
    font-weight: var(--fw-medium);
  }

  /* Upcoming runs read as compact records instead of loose coloured text. */
  :global(:is(.cal.fc, .otw-agenda-popover) .agenda-run) {
    --run-color: var(--accent);
    border: 1px solid color-mix(in srgb, var(--run-color) 15%, var(--surface));
    border-left: 2px solid color-mix(in srgb, var(--run-color) 75%, var(--surface));
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--run-color) 8%, var(--surface));
    color: var(--text);
    transition:
      background var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease);
  }
  :global(:is(.cal.fc, .otw-agenda-popover) .run-tone-1) { --run-color: var(--chart-1); }
  :global(:is(.cal.fc, .otw-agenda-popover) .run-tone-2) { --run-color: var(--chart-6); }
  :global(:is(.cal.fc, .otw-agenda-popover) .run-tone-3) { --run-color: var(--chart-7); }
  :global(:is(.cal.fc, .otw-agenda-popover) .agenda-run:hover) {
    border-color: color-mix(in srgb, var(--run-color) 55%, var(--surface));
    background: color-mix(in srgb, var(--run-color) 14%, var(--surface));
  }
  :global(:is(.cal.fc, .otw-agenda-popover) .fc-daygrid-event) {
    margin: 0 var(--space-2) 5px;
    padding: 6px var(--space-2);
  }
  :global(:is(.cal.fc, .otw-agenda-popover) .run-content) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    overflow: hidden;
    line-height: 1.35;
  }
  :global(:is(.cal.fc, .otw-agenda-popover) .run-time) {
    flex: none;
    color: var(--muted);
    font-family: var(--mono);
    font-size: 10px;
    font-variant-numeric: tabular-nums;
    font-weight: var(--fw-normal);
  }
  :global(:is(.cal.fc, .otw-agenda-popover) .run-name) {
    min-width: 0;
    color: var(--text);
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cal:global(.fc) :global(.fc-daygrid-more-link) {
    margin: 2px 10px;
    padding: 3px 6px;
    border-radius: var(--radius-sm);
    color: var(--muted);
    font-size: var(--text-11);
    font-weight: var(--fw-medium);
  }

  /* Week view keeps the same hierarchy, with restrained time rails and run blocks. */
  .cal:global(.fc) :global(.fc-timegrid-slot-minor) {
    border-top-style: dotted;
  }
  .cal:global(.fc) :global(.fc-timegrid-slot-label-cushion),
  .cal:global(.fc) :global(.fc-timegrid-axis-cushion) {
    color: var(--dim);
    font-family: var(--mono);
    font-size: 10px;
    font-variant-numeric: tabular-nums;
  }
  .cal:global(.fc) :global(.fc-v-event) {
    padding: 5px 7px;
  }
  .cal:global(.fc) :global(.fc-v-event .run-content) {
    flex-direction: column;
    align-items: flex-start;
    justify-content: flex-start;
    gap: 3px;
  }
  .cal:global(.fc) :global(.fc-v-event .run-name) { max-width: 100%; }
  .cal:global(.fc) :global(.fc-timegrid-now-indicator-line) {
    border-color: var(--red);
  }
  .cal:global(.fc) :global(.fc-timegrid-now-indicator-arrow) {
    border-color: var(--red);
    color: var(--red);
  }

  :global(:is(.cal.fc, .otw-agenda-popover) .fc-event:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  :global(.fc-popover.otw-agenda-popover) {
    overflow: hidden;
    background: var(--surface-raised);
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius);
    box-shadow: var(--shadow-2);
  }
  :global(:is(.cal.fc, .otw-agenda-popover) .fc-popover-header) {
    background: var(--surface-2);
    color: var(--text);
  }

  .view-switch .mobile-day {
    display: none;
  }

  @media (max-width: 760px) {
    .page {
      padding: var(--space-4);
    }
  }
  @media (max-width: 767px) {
    .page {
      overflow-y: auto;
      padding-bottom: 80px;
    }
    .calendar-panel {
      flex: 1 0 auto;
      min-height: 480px;
    }
    .view-switch .mobile-day {
      display: inline-flex;
    }
    .view-switch button,
    .today-button,
    .icon-button {
      min-height: 44px;
      min-width: 44px;
    }
    /* The "+N more" list opens inside the screen, not at the width of the month grid. */
    :global(.fc-popover.otw-agenda-popover) {
      max-width: calc(100vw - 2 * var(--space-4));
    }
    /* The day view is one column: it takes the screen width instead of the month grid's. */
    .cal:has(:global(.fc-timeGridDay-view)) {
      min-width: 0;
    }
  }

  @container (max-width: 780px) {
    .toolbar {
      flex-wrap: wrap;
      gap: var(--space-3);
      padding: var(--space-4);
    }
    .period-title {
      width: 100%;
    }
    .calendar-footer { padding: var(--space-3) var(--space-4); }
  }
  @container (max-width: 380px) {
    .view-switch button { padding: 0 var(--space-2); }
    .period-nav { gap: 2px; }
  }

  /* Design V2: FullCalendar fades other-month days to 30%, below AA: muted colour instead. */
  :global(:root) :global(.fc .fc-day-other .fc-daygrid-day-top) {
    opacity: 1;
  }
  :global(:root) .cal:global(.fc) :global(.fc-daygrid-day-number) {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  :global(:root) .cal:global(.fc) :global(.fc-day-other .fc-daygrid-day-number) {
    color: var(--text-muted);
  }
</style>
