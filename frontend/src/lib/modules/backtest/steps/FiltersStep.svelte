<script>
  // Step 3 — when the strategy is allowed to open. Two kinds of rule: the clock (offset,
  // weekdays, intraday sessions) and the calendar (only / never these dates).
  //
  // Filters gate entries only: exits, stops and take-profits keep running on every bar, so a
  // rule here can never trap an open position. They also never trim bars, so switching one on
  // leaves every indicator reading exactly what it read before.
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import { t } from '$lib/i18n';
  import { filtersActive } from '../api.js';
  import { DAY_KEYS, tzLabel, filtersSummary } from '../summary.js';
  import './form.css';

  // `timeframe` is only used to warn: an intraday session means nothing on daily bars, where
  // every timestamp sits at midnight.
  let { settings = $bindable(), timeframe = '' } = $props();

  const f = $derived(settings.filters);
  const active = $derived(filtersActive(f));
  const preview = $derived(filtersSummary(settings, $t));
  const coarse = $derived(/^\d+(d|w|mo|M)$/.test(timeframe));
  const sessionOnDaily = $derived(coarse && f.sessions.length > 0);
  // Only the signal engine scales into positions (block adds); a DCA plan pauses buying in a
  // closed window and never flattens, so neither outside-window choice applies there.
  const isSignals = $derived((settings.kind ?? 'signals') === 'signals');
  const isDca = $derived(settings.kind === 'dca');

  // Whole hours plus the half/quarter offsets that real exchanges sit on.
  const TZ_MINUTES = [
    -720, -660, -600, -570, -540, -480, -420, -360, -300, -240, -210, -180, -120, -60, 0, 60, 120,
    180, 210, 240, 270, 300, 330, 345, 360, 390, 420, 480, 525, 540, 570, 600, 630, 660, 720, 765,
    780, 840
  ];
  // Named zones (daylight saving followed) first, then the fixed offsets. One picker over both:
  // a zone name sets `timezone`, an offset clears it and sets `tz_offset_min`.
  const ZONES = (() => {
    try {
      return typeof Intl.supportedValuesOf === 'function' ? Intl.supportedValuesOf('timeZone') : [];
    } catch {
      return [];
    }
  })();
  const tzOptions = $derived([
    ...(ZONES.length ? [{ value: '#zones', label: $t('backtest.filters.tzZones'), header: true }] : []),
    ...ZONES.map((z) => ({ value: z, label: z })),
    { value: '#fixed', label: $t('backtest.filters.tzFixed'), header: true },
    ...TZ_MINUTES.map((m) => ({ value: `off:${m}`, label: tzLabel(m) }))
  ]);
  const tzValue = $derived(f.timezone ? f.timezone : `off:${f.tz_offset_min ?? 0}`);
  function pickTz(v) {
    if (typeof v !== 'string' || v.startsWith('#')) return;
    if (v.startsWith('off:')) {
      f.timezone = '';
      f.tz_offset_min = Number(v.slice(4));
    } else {
      f.timezone = v;
    }
  }

  const WEEK = [1, 2, 3, 4, 5, 6, 7];
  const selected = (d) => (f.weekdays ?? []).includes(d);
  function toggleDay(d) {
    const set = new Set(f.weekdays ?? []);
    if (set.has(d)) set.delete(d);
    else set.add(d);
    f.weekdays = [...set].sort((a, b) => a - b);
  }

  const addSession = () => (f.sessions = [...f.sessions, { from: '09:30', to: '16:00' }]);
  const dropSession = (i) => (f.sessions = f.sessions.filter((_, k) => k !== i));

  const addDate = (key) => (f[key] = [...f[key], { from: '', to: null }]);
  const dropDate = (key, i) => (f[key] = f[key].filter((_, k) => k !== i));
  // An empty end date means "that one day", which is a null in the payload, not "".
  const setEnd = (key, i, v) => (f[key][i].to = v || null);

  const clearAll = () => {
    f.weekdays = [];
    f.sessions = [];
    f.include_dates = [];
    f.exclude_dates = [];
  };
</script>

{#snippet previewStrip()}
  <div class="preview" class:on={active}>
    <Icon name={active ? 'filter' : 'clock'} size={13} />
    <span class="txt">{preview}</span>
    {#if active}
      <button type="button" class="clear" onclick={clearAll}>{$t('backtest.filters.clearAll')}</button>
    {/if}
  </div>
{/snippet}

<div class="bt-step">
  <!-- The window sentence is the status strip on top of the step. -->
  {@render previewStrip()}
  <div class="bt-block bt-sec">
    <div class="bt-sec-head">
      <span class="bt-cap">{$t('backtest.filters.windowCap')}</span>
      <p class="bt-sec-d">{$t('backtest.filters.tzNote')}</p>
    </div>
    <div class="bt-sec-body">

    <div class="row">
      <span class="lbl">{$t('backtest.filters.timezone')}</span>
      <div class="stack">
        <div class="tz">
          <Dropdown
            value={tzValue}
            onpick={pickTz}
            options={tzOptions}
            ariaLabel={$t('backtest.filters.timezone')}
            searchPlaceholder={$t('backtest.filters.timezone')}
          />
        </div>
      </div>
    </div>

    <div class="row">
      <span class="lbl">{$t('backtest.filters.days')}</span>
      <div class="days">
        {#each WEEK as d (d)}
          <button type="button" class="day" class:on={selected(d)} aria-pressed={selected(d)} onclick={() => toggleDay(d)}>
            {$t(`common.weekday.${DAY_KEYS[d - 1]}`)}
          </button>
        {/each}
        <button type="button" class="preset" onclick={() => (f.weekdays = [1, 2, 3, 4, 5])}>
          {$t('backtest.filters.weekdaysOnly')}
        </button>
        {#if f.weekdays?.length}
          <button type="button" class="preset" onclick={() => (f.weekdays = [])}>{$t('backtest.filters.everyDay')}</button>
        {/if}
      </div>
    </div>

    <div class="row">
      <span class="lbl">{$t('backtest.filters.sessions')}</span>
      <div class="stack">
        {#each f.sessions as _s, i (i)}
          <div class="line">
            <input type="time" bind:value={f.sessions[i].from} aria-label={$t('backtest.filters.sessionFrom')} />
            <span class="sep">→</span>
            <input type="time" bind:value={f.sessions[i].to} aria-label={$t('backtest.filters.sessionTo')} />
            <button type="button" class="kill" onclick={() => dropSession(i)} aria-label={$t('common.remove')}>
              <Icon name="trash" size={12} />
            </button>
          </div>
        {/each}
        <button type="button" class="add" onclick={addSession}>
          <Icon name="plus" size={11} /> {$t('backtest.filters.addSession')}
        </button>
        {#if sessionOnDaily}
          <p class="bt-warn">
            <Icon name="alert-triangle" size={12} />
            {$t('backtest.filters.sessionDaily', { tf: timeframe })}
          </p>
        {/if}
        <p class="bt-note">
          {f.sessions.length ? $t('backtest.filters.sessionNote') : $t('backtest.filters.sessionEmpty')}
        </p>
      </div>
    </div>
    </div>
  </div>

  <div class="bt-block bt-sec">
    <div class="bt-sec-head">
      <span class="bt-cap">{$t('backtest.filters.datesCap')}</span>
      <p class="bt-note bt-sec-d">{$t('backtest.filters.datesNote')}</p>
    </div>
    <div class="bt-sec-body">
    <div class="row">
      <span class="lbl">{$t('backtest.filters.only')}</span>
      <div class="stack">
        {#each f.include_dates as _d, i (i)}
          <div class="line">
            <input type="date" bind:value={f.include_dates[i].from} aria-label={$t('backtest.filters.dateFrom')} />
            <span class="sep">→</span>
            <input type="date" value={f.include_dates[i].to ?? ''} onchange={(e) => setEnd('include_dates', i, e.target.value)}
              aria-label={$t('backtest.filters.dateTo')} />
            <button type="button" class="kill" onclick={() => dropDate('include_dates', i)} aria-label={$t('common.remove')}>
              <Icon name="trash" size={12} />
            </button>
          </div>
        {/each}
        <button type="button" class="add" onclick={() => addDate('include_dates')}>
          <Icon name="plus" size={11} /> {$t('backtest.filters.addDate')}
        </button>
      </div>
    </div>

    <div class="row">
      <span class="lbl">{$t('backtest.filters.never')}</span>
      <div class="stack">
        {#each f.exclude_dates as _d, i (i)}
          <div class="line">
            <input type="date" bind:value={f.exclude_dates[i].from} aria-label={$t('backtest.filters.dateFrom')} />
            <span class="sep">→</span>
            <input type="date" value={f.exclude_dates[i].to ?? ''} onchange={(e) => setEnd('exclude_dates', i, e.target.value)}
              aria-label={$t('backtest.filters.dateTo')} />
            <button type="button" class="kill" onclick={() => dropDate('exclude_dates', i)} aria-label={$t('common.remove')}>
              <Icon name="trash" size={12} />
            </button>
          </div>
        {/each}
        <button type="button" class="add" onclick={() => addDate('exclude_dates')}>
          <Icon name="plus" size={11} /> {$t('backtest.filters.addDate')}
        </button>
      </div>
    </div>
    </div>
  </div>

  {#if active && !isDca}
    <div class="bt-block bt-sec">
      <div class="bt-sec-head">
        <span class="bt-cap">{$t('backtest.filters.outsideCap')}</span>
        <p class="bt-note bt-sec-d">{$t('backtest.filters.outsideNote')}</p>
      </div>
      <div class="bt-sec-body">
      <div class="bt-seg">
        <button class:on={f.on_window_end !== 'flat'} onclick={() => (f.on_window_end = 'hold')}>
          {$t('backtest.filters.hold')}
        </button>
        <button class:on={f.on_window_end === 'flat'} onclick={() => (f.on_window_end = 'flat')}>
          {$t('backtest.filters.flat')}
        </button>
      </div>
      {#if isSignals}
        <label class="bt-check">
          <input type="checkbox" class="bt-sw" role="switch" bind:checked={f.block_adds} />
          {$t('backtest.filters.blockAdds')}
        </label>
      {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  /* The window as one sentence, above the controls that write it. */
  .preview {
    display: flex;
    align-items: center;
    border-left: 2px solid var(--border);
  }
  .preview.on {
    border-left-color: var(--accent);
  }
  .preview .txt {
    flex: 1;
    min-width: 0;
  }
  .clear {
    background: transparent;
    border: none;
    cursor: pointer;
  }

  /* Label left, controls right: the rows line up whatever the control is. */
  .row {
    display: grid;
    align-items: start;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .sep {
    font-size: var(--text-xs);
  }

  .days {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
  }
  .day {
    cursor: pointer;
    transition: color var(--dur-fast) var(--ease), border-color var(--dur-fast) var(--ease);
  }
  .day.on {
    border-color: var(--accent);
  }
  .preset {
    background: transparent;
    border: none;
    cursor: pointer;
  }
  .preset:hover {
    color: var(--text);
  }

  .add {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    cursor: pointer;
  }
  .add:hover {
    border-style: solid;
    color: var(--text);
  }
  .kill {
    display: inline-flex;
    background: transparent;
    border: none;
    padding: var(--space-1);
    color: var(--muted);
    cursor: pointer;
  }

  /* ── Design V2: status strip on top, labels above their controls, days as toggle chips, ring
     buttons for the adds. */
  :global(:root) .preview {
    gap: 10px;
    padding: var(--space-3) var(--space-6);
    border: none;
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    background: var(--bg-selected);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  :global(:root) .preview :global(svg) {
    color: var(--text-link);
  }
  :global(:root) .preview.on {
    color: var(--text-primary);
  }
  :global(:root) .clear {
    height: 28px;
    padding: 0 9px;
    border-radius: 8px;
    color: var(--text-secondary);
    font-size: 12.5px;
    font-weight: var(--weight-medium);
    text-decoration: none;
  }
  :global(:root) .clear:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .row {
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
  }
  :global(:root) .lbl {
    padding-top: 0;
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) .tz {
    width: min(280px, 100%);
  }
  :global(:root) .line input {
    width: 160px;
  }
  :global(:root) .sep {
    color: var(--text-muted);
  }
  :global(:root) .days {
    gap: 6px;
  }
  :global(:root) .day {
    height: 30px;
    min-width: 46px;
    padding: 0 10px;
    border: none;
    border-radius: 8px;
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-size: 12.5px;
  }
  :global(:root) .day:hover {
    color: var(--text-primary);
  }
  :global(:root) .day.on {
    background: var(--bg-active);
    color: var(--text-on-active);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .preset {
    height: 30px;
    margin-left: var(--space-1);
    padding: 0 9px;
    border-radius: 8px;
    color: var(--text-primary);
    font-size: var(--text-13);
    text-decoration: none;
  }
  :global(:root) .preset:hover {
    background: var(--bg-sunken);
  }
  :global(:root) .add {
    height: 32px;
    gap: 7px;
    padding: 0 12px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--ring-surface);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .add:hover {
    background: var(--bg-subtle);
  }
  :global(:root) .kill {
    width: 28px;
    height: 28px;
    align-items: center;
    justify-content: center;
    border-radius: 8px;
  }
  :global(:root) .kill:hover {
    background: var(--bg-sunken);
    color: var(--down);
  }
  :global(:root) .stack:has(> .add:only-of-type) {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
  }

  @media (max-width: 720px) {
    .row {
      grid-template-columns: 1fr;
      gap: var(--space-1);
    }
    .lbl {
      padding-top: 0;
    }
  }
</style>
