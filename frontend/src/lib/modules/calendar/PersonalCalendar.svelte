<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Personal calendar built on FullCalendar with year (multi-month) / month / week /
  // day views and zoom-in/out controls. Events are fetched per visible range and
  // CRUD'd through the parent via callbacks.
  import { onMount, onDestroy } from 'svelte';
  import {
    Calendar,
    dayGridPlugin,
    timeGridPlugin,
    multiMonthPlugin,
    interactionPlugin,
    classicTheme,
    fcClassHooks
  } from './fullcalendar.js';
  import { t } from '$lib/i18n';
  import { pref } from '$lib/prefs.svelte.js';

  let {
    // FullCalendar event objects (already mapped via toFcEvent).
    events = [],
    // (start ISO, end ISO) -> void  — called when the visible range changes.
    onrange = () => {},
    // (event) -> void  — clicked an existing event.
    oneventclick = () => {},
    // ({ startStr, endStr, allDay }) -> void  — selected an empty slot/day.
    onselect = () => {},
    // (event) -> void  — dragged/resized an existing event.
    onchange = () => {}
  } = $props();

  // Zoom ladder, coarse -> fine.
  const VIEWS = [
    { view: 'multiMonthYear', labelKey: 'calendar.toolbar.year' },
    { view: 'dayGridMonth', labelKey: 'calendar.toolbar.month' },
    { view: 'timeGridWeek', labelKey: 'calendar.toolbar.week' },
    { view: 'timeGridDay', labelKey: 'calendar.toolbar.day' }
  ];
  // The chosen view (Year/Month/Week/Day), a user preference kept across reloads.
  const VIEW_KEY = 'otw.calendar.viewIndex';
  const viewPref = pref(VIEW_KEY, 1); // default: Month
  const viewIndex = $derived.by(() => {
    const n = Number(viewPref.value);
    return Number.isInteger(n) && n >= 0 && n < VIEWS.length ? n : 1;
  });

  let el;
  let cal;

  onMount(() => {
    cal = new Calendar(el, {
      plugins: [classicTheme, dayGridPlugin, timeGridPlugin, multiMonthPlugin, interactionPlugin],
      ...fcClassHooks,
      initialView: VIEWS[viewIndex].view,
      headerToolbar: false, // we render our own controls
      borderless: true, // the host draws the frame
      height: '100%',
      firstDay: 1,
      nowIndicator: true,
      slotMinHeight: 38, // px per half hour
      selectable: true,
      editable: true,
      dayMaxEvents: true,
      multiMonthMaxColumns: 3,
      ...V2_TIME,
      events,
      datesSet: (info) => onrange(info.start.toISOString(), info.end.toISOString()),
      eventClick: (info) => oneventclick(info.event),
      select: (info) => onselect({ startStr: info.startStr, endStr: info.endStr, allDay: info.allDay }),
      eventDrop: (info) => onchange(info.event),
      eventResize: (info) => onchange(info.event),
      // Source class (event, reminder, todo, goal) for the event colours.
      // The "+N more" popover mounts in <body>: its own class carries the calendar styles to it.
      popoverClass: 'fc-popover otw-cal-popover',
      eventClass: (arg) => `${fcClassHooks.eventClass} otw-src-${arg.event.extendedProps?.source || 'event'}`
    });
    cal.render();
    syncTitle();
  });

  onDestroy(() => cal?.destroy());

  // Event times read on the 24-hour clock in mono (20:10). Display only: the stored times and
  // the time zone do not change.
  const CLOCK_24 = { hour: '2-digit', minute: '2-digit', hour12: false };
  const V2_TIME = { eventTimeFormat: CLOCK_24, slotHeaderFormat: CLOCK_24 };

  // Re-feed events whenever the parent updates them.
  $effect(() => {
    if (!cal) return;
    cal.removeAllEvents();
    cal.addEventSource(events);
  });

  let title = $state('');
  // The title split on its numbers, so the year and days can be set in mono.
  const titleParts = $derived(
    title.split(/(\d+)/).filter(Boolean).map((text) => ({ text, num: /^\d+$/.test(text) }))
  );
  function syncTitle() {
    title = cal?.view?.title ?? '';
  }

  function setView(i) {
    viewPref.value = i;
  }

  // Follows the preference, also when the server's value arrives after mount.
  $effect(() => {
    const view = VIEWS[viewIndex].view;
    if (!cal || cal.view?.type === view) return;
    cal.changeView(view);
    syncTitle();
  });
  function zoomIn() {
    if (viewIndex < VIEWS.length - 1) setView(viewIndex + 1);
  }
  function zoomOut() {
    if (viewIndex > 0) setView(viewIndex - 1);
  }
  function prev() {
    cal.prev();
    syncTitle();
  }
  function next() {
    cal.next();
    syncTitle();
  }
  function today() {
    cal.today();
    syncTitle();
  }
</script>

<div class="cal-wrap">
  <div class="toolbar">
    <div class="nav">
      <div class="seg">
        <button class="btn arrow" onclick={prev} title={$t('calendar.toolbar.previous')} aria-label={$t('calendar.toolbar.previous')}><Icon name="chevron-left" size={15} /></button>
        <button class="btn today" onclick={today}>{$t('calendar.toolbar.today')}</button>
        <button class="btn arrow" onclick={next} title={$t('calendar.toolbar.next')} aria-label={$t('calendar.toolbar.next')}><Icon name="chevron-right" size={15} /></button>
      </div>
      <span class="title">{#each titleParts as part, i (i)}{#if part.num}<span class="num">{part.text}</span>{:else}{part.text}{/if}{/each}</span>
    </div>
    <div class="zoom">
      <button class="btn round" onclick={zoomOut} disabled={viewIndex === 0} title={$t('calendar.toolbar.zoomOut')} aria-label={$t('calendar.toolbar.zoomOut')}><Icon name="minus" size={13} /></button>
      <div class="views">
        {#each VIEWS as v, i}
          <button class="chip" class:active={viewIndex === i} onclick={() => setView(i)}>
            {$t(v.labelKey)}
          </button>
        {/each}
      </div>
      <button
        class="btn round"
        onclick={zoomIn}
        disabled={viewIndex === VIEWS.length - 1}
        title={$t('calendar.toolbar.zoomIn')}
        aria-label={$t('calendar.toolbar.zoomIn')}><Icon name="plus" size={13} /></button
      >
    </div>
  </div>
  <!-- `fc` marks the host for the calendar rules; FullCalendar 7 no longer adds it. -->
  <div class="fc-host fc" bind:this={el}></div>
</div>

<style>
  .cal-wrap {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    gap: var(--space-4);
  }

  /* ── Toolbar ───────────────────────────────────────────────────────────── */
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .nav,
  .zoom {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .title {
    font-weight: var(--fw-medium);
    font-size: var(--text-md);
    letter-spacing: 0.01em;
    color: var(--text);
  }
  /* Segmented prev / today / next group — continuous filet bar. */
  .seg {
    display: inline-flex;
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: 0;
    gap: 0;
  }
  .seg .btn {
    border: none;
    background: transparent;
    border-radius: 0;
  }
  .seg .btn + .btn {
    border-left: 0.5px solid var(--border-control);
  }
  .btn {
    background: transparent;
    border: 0.5px solid var(--border-control);
    color: var(--text);
    border-radius: 0;
    padding: 7px var(--space-3);
    cursor: pointer;
    font-size: var(--text-base);
    line-height: 1;
    transition: background var(--dur-fast) var(--ease), border-color var(--dur-fast) var(--ease), color var(--dur-fast) var(--ease);
  }
  .btn:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text);
  }
  .btn:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .btn.arrow {
    font-size: var(--text-md);
    padding: 5px var(--space-3);
  }
  .btn.today {
    font-weight: var(--fw-medium);
  }
  .btn.round {
    width: 32px;
    height: 32px;
    padding: 0;
    display: grid;
    place-items: center;
    font-size: var(--text-md);
  }
  /* Zoom view picker: a continuous segmented filet bar. */
  .views {
    display: inline-flex;
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: 0;
    gap: 0;
  }
  .chip {
    background: transparent;
    border: none;
    border-radius: 0;
    color: var(--muted);
    cursor: pointer;
    padding: 6px var(--space-3);
    font-size: var(--text-base);
    line-height: 1;
    transition: background var(--dur-fast) var(--ease), color var(--dur-fast) var(--ease);
  }
  .chip:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .chip + .chip {
    border-left: 0.5px solid var(--border-control);
  }
  .chip.active {
    background: var(--surface-2);
    color: var(--text);
  }

  /* ── Calendar surface ──────────────────────────────────────────────────── */
  .fc-host {
    flex: 1;
    min-height: 0;
    background: var(--surface);
    border: 0.5px solid var(--border);
    border-radius: 0;
    padding: var(--space-4);
    overflow: auto;
  }

  /* ── Theming ────────────────────────────────────────────────────────────────
     The classic theme reads its colours from `--fc-classic-*`: map them to the app tokens
     on the host (the calendar mounts on `.fc-host` itself), then a handful of structural
     rules on the semantic classes `fullcalendar.js` attaches. `--fc-today-bg-color` and
     `--fc-event-text-color` are this file's own variables, read by the rules below. */
  .fc-host:global(.fc) {
    --fc-today-bg-color: color-mix(in srgb, var(--accent) 14%, transparent);
    /* Sits on a solid --accent fill: white is 2.9:1 on the dark theme's lavender. */
    --fc-event-text-color: var(--accent-contrast);
    --fc-classic-border: color-mix(in srgb, var(--border) 70%, transparent);
    --fc-classic-strong-border: var(--border);
    --fc-classic-background: var(--surface);
    --fc-classic-foreground: var(--text);
    --fc-classic-muted-foreground: var(--muted);
    --fc-classic-faint-foreground: var(--muted);
    --fc-classic-faint: color-mix(in srgb, var(--text) 3%, transparent);
    --fc-classic-muted: var(--surface-2);
    --fc-classic-strong: color-mix(in srgb, var(--text) 14%, transparent);
    --fc-classic-today: var(--fc-today-bg-color);
    --fc-classic-highlight: color-mix(in srgb, var(--accent) 18%, transparent);
    --fc-classic-primary: var(--accent);
    --fc-classic-primary-foreground: var(--fc-event-text-color);
    --fc-classic-event: var(--accent);
    --fc-classic-event-contrast: var(--fc-event-text-color);
    --fc-classic-now: var(--red);
    color: var(--text);
    font-family: var(--font);
  }

  .fc-host:global(.fc) :global(a) {
    color: inherit;
    text-decoration: none;
  }

  /* Column headers (Mon/Tue/…): quiet uppercase labels, no heavy underline. */
  .fc-host:global(.fc) :global(.fc-col-header-cell) {
    background: transparent;
    border-bottom-color: transparent;
    padding: 6px 0;
  }
  .fc-host:global(.fc) :global(.fc-col-header-cell-cushion) {
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    padding: var(--space-1) var(--space-2);
  }

  /* Day numbers: light weight, generous breathing room. */
  .fc-host:global(.fc) :global(.fc-daygrid-day-top) {
    flex-direction: row;
    justify-content: flex-start;
  }
  .fc-host:global(.fc) :global(.fc-daygrid-day-number) {
    color: var(--text);
    font-weight: var(--fw-medium);
    font-size: var(--text-sm);
    padding: 6px var(--space-2);
  }
  /* Today: a soft accent pill around the number rather than a flooded cell. */
  .fc-host:global(.fc) :global(.fc-day-today) {
    background: var(--fc-today-bg-color) !important;
  }
  /* The pill is a 14% accent *tint*, not solid accent — white on it measures 1.2:1 in
     the light theme (the number vanished). The accent itself clears 4.5:1 on its own
     tint in both themes, and keeps "today" reading as special. */
  .fc-host:global(.fc) :global(.fc-day-today .fc-daygrid-day-number) {
    color: var(--text-link);
    opacity: 1;
    font-weight: var(--fw-medium);
  }

  /* Hover affordance on month/week cells. */
  .fc-host:global(.fc) :global(.fc-daygrid-day:hover),
  .fc-host:global(.fc) :global(.fc-timegrid-col:hover) {
    background: color-mix(in srgb, var(--text) 3%, transparent);
  }

  /* Events: flat filet chips, no radius/shadow. */
  .fc-host:global(.fc) :global(.fc-event) {
    cursor: pointer;
    border: none;
    border-radius: 0;
    padding: 1px 0;
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    box-shadow: none;
    transition: opacity var(--dur-fast) var(--ease);
  }
  .fc-host:global(.fc) :global(.fc-event:hover) {
    opacity: 0.85;
  }
  .fc-host:global(.fc) :global(.fc-daygrid-event) {
    margin: 1px var(--space-1);
    padding: 2px 7px;
  }
  .fc-host:global(.fc) :global(.fc-h-event .fc-event-title),
  .fc-host:global(.fc) :global(.fc-timegrid-event .fc-event-title) {
    font-weight: var(--fw-medium);
  }
  /* Dot events (all-day in list rows) get an accent dot. */
  .fc-host:global(.fc) :global(.fc-daygrid-dot-event:hover) {
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }

  .fc-host:global(.fc) :global(.fc-daygrid-more-link) {
    color: var(--muted);
    font-weight: var(--fw-medium);
    font-size: var(--text-xs);
    margin: 0 var(--space-1);
  }

  /* Completed ToDo overlays: dimmed + struck through. */
  .fc-host:global(.fc) :global(.otw-overlay-done),
  :global(.otw-cal-popover .otw-overlay-done) {
    opacity: 0.55;
  }
  .fc-host:global(.fc) :global(.otw-overlay-done .fc-event-title),
  :global(.otw-cal-popover .otw-overlay-done .fc-event-title) {
    text-decoration: line-through;
  }

  /* ── Year (multi-month) view ─────────────────────────────────────────────── */
  .fc-host:global(.fc) :global(.fc-multiMonthYear-view) {
    background: transparent;
    border-color: transparent;
  }
  .fc-host:global(.fc) :global(.fc-multimonth-month) {
    padding: 0 var(--space-3) var(--space-6);
  }
  .fc-host:global(.fc) :global(.fc-multimonth-title) {
    color: var(--text);
    font-weight: var(--fw-medium);
    font-size: var(--text-md);
    padding: 0 0 var(--space-2);
    background: transparent;
  }
  /* Compact day numbers inside the year grid. */
  .fc-host:global(.fc) :global(.fc-multiMonthYear-view .fc-daygrid-day-number) {
    font-size: var(--text-xs);
    padding: 3px 5px;
  }

  /* ── Time grid (week / day) ──────────────────────────────────────────────── */
  .fc-host:global(.fc) :global(.fc-timegrid-slot-label-cushion),
  .fc-host:global(.fc) :global(.fc-timegrid-axis-cushion) {
    color: var(--muted);
    font-size: var(--text-xs);
  }
  /* Minor (half-hour) lines barely visible; major lines a touch stronger. */
  .fc-host:global(.fc) :global(.fc-timegrid-slot-minor) {
    border-top-style: none;
  }
  .fc-host:global(.fc) :global(.fc-timegrid-now-indicator-line) {
    border-color: var(--red);
  }
  .fc-host:global(.fc) :global(.fc-timegrid-now-indicator-arrow) {
    border-color: var(--red);
    color: var(--red);
  }

  /* Selection highlight when dragging across cells. */
  .fc-host:global(.fc) :global(.fc-highlight) {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }

  /* Popover (the "+N more" panel, mounted in <body>) themed to the app surface. */
  :global(.fc-popover.otw-cal-popover) {
    background: var(--surface-2);
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    box-shadow: none;
  }
  :global(.otw-cal-popover .fc-popover-header) {
    background: var(--surface);
    color: var(--text);
    border-radius: 0;
  }

  /* Thin, dark scrollbars to match the app chrome. */
  .fc-host::-webkit-scrollbar,
  .fc-host :global(::-webkit-scrollbar) {
    width: 9px;
    height: 9px;
  }
  .fc-host::-webkit-scrollbar-thumb,
  .fc-host :global(::-webkit-scrollbar-thumb) {
    background: var(--border);
    border-radius: 0;
  }
  .fc-host::-webkit-scrollbar-track,
  .fc-host :global(::-webkit-scrollbar-track) {
    background: transparent;
  }
  @media (max-width: 767px) {
    .nav {
      width: 100%;
      flex-wrap: wrap;
    }
    .seg .btn {
      min-width: 44px;
      min-height: 44px;
    }
    .zoom {
      display: grid;
      grid-template-columns: 44px minmax(0, 1fr) 44px;
      width: 100%;
      gap: var(--space-1);
    }
    .views {
      display: grid;
      grid-template-columns: repeat(4, minmax(0, 1fr));
      min-width: 0;
    }
    .chip {
      min-width: 0;
      min-height: 44px;
      padding: 6px 2px;
      white-space: normal;
      font-size: var(--text-sm);
    }
    .btn.round {
      width: 44px;
      height: 44px;
    }
    .fc-host {
      padding: var(--space-1);
    }
    .fc-host:global(.fc) :global(.fc-col-header-cell-cushion) {
      padding: 2px;
      font-size: 10px;
      letter-spacing: 0;
    }
    .fc-host:global(.fc) :global(.fc-daygrid-day-number) {
      padding: var(--space-1) 3px;
      font-size: var(--text-11);
    }
  }

  /* Day numbers in mono; other-month days muted at full opacity (AA). */
  :global(:root) .fc-host:global(.fc) :global(.fc-daygrid-day-number) {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    opacity: 1;
  }
  :global(:root) .fc-host:global(.fc) :global(.fc-day-other .fc-daygrid-day-number) {
    color: var(--text-muted);
    opacity: 1;
  }

  /* FullCalendar fades other-month days to 30%, below AA: muted colour instead. */
  :global(:root) :global(.fc .fc-day-other .fc-daygrid-day-top) {
    opacity: 1;
  }
</style>
