<script>
  import { untrack } from 'svelte';
  import Icon from '$lib/ui/Icon.svelte';
  // PnL Calendar — classic month-grid heatmap of daily realized PnL. Green/red cells
  // scaled to the month's largest |day|, a weekly-total column, and click-through to
  // that day's trades. Read-side only: pulls the pre-aggregated daily buckets from
  // /journal/calendar (same filter set as the breakdown) and lays them onto a Monday-
  // first month grid entirely on the client. No schema change.
  import { journalApi, fmtSignedMoney } from './api.js';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref, pref } from '$lib/prefs.svelte.js';
  import { dayBases, pctOf, fmtSignedPct } from './pnlpct.js';
  import { mindsetApi } from '$lib/modules/mindset/api.js';
  import { MINDSET_PREF, mindsetByDate, mindsetCell } from './mindsetDays.js';

  let {
    categoryId = '',
    // Bumped by the page when a routine is created or deleted, so the dots follow.
    routinesVersion = 0,
    displayCurrency = 'USD',
    // 'YYYY-MM-DD' to open on that day's month — set when coming back from its trades.
    initialDay = '',
    // Called with a 'YYYY-MM-DD' string when the user clicks through to a day's trades.
    onviewday = () => {},
    // Days handed in by another module (a robot's book), in the same shape the journal's
    // calendar route answers: `[{ date, net_pnl, trades, wins, losses }]`. When given, nothing
    // is fetched and no routine is read.
    days = null,
    // Where the month cursor is remembered: another module keeps its own.
    monthKey = 'otw.journal.calendar.month.v1',
    // Capital the handed-in `days` are measured against in percent (the journal's own
    // calendar reads it from its route).
    capital = 0
  } = $props();

  const signedMoney = (n) => fmtSignedMoney(n, displayCurrency);
  // Dense cells show a whole-currency signed figure (no cents) to stay legible; the
  // tooltip carries the full-precision value.
  const compact = (n) => fmtSignedMoney(n, displayCurrency, 0);

  // ── Unit (a user preference): amounts in the display currency, or percent of the
  // capital carried into the day (invested capital plus the PnL realized before). ──
  const unitPref = pref('otw.journal.calendar.unit.v1', 'money');
  const pct = $derived(unitPref.value === 'pct');

  // ── Month cursor (a user preference) ──
  // Read once: a calendar does not move its cursor to another key while it is open.
  const MONTH_KEY = untrack(() => monthKey);
  const now = new Date();
  let cursor = $state({ year: now.getFullYear(), month: now.getMonth() }); // month 0-11
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring the month is never echoed back as a write.
  let stored = '';

  function applyCursor(p) {
    const valid = p && Number.isInteger(p.year) && p.month >= 0 && p.month <= 11;
    if (valid && (p.year !== cursor.year || p.month !== cursor.month)) cursor = { year: p.year, month: p.month };
    stored = JSON.stringify(cursor);
  }

  (function loadCursor() {
    applyCursor(getPref(MONTH_KEY, null));
    // Coming back from a day's trade list wins over the persisted month: the user is
    // returning to a specific place, not reopening the calendar.
    if (initialDay) {
      const [y, m] = initialDay.split('-').map(Number);
      if (y && m >= 1 && m <= 12) cursor = { year: y, month: m - 1 };
    }
  })();
  // The stored month may arrive from the server after the calendar opened.
  $effect(() => onPref(MONTH_KEY, applyCursor));
  $effect(() => {
    const json = JSON.stringify(cursor);
    if (json === stored) return;
    stored = json;
    setPref(MONTH_KEY, JSON.parse(json));
  });

  function shiftMonth(delta) {
    let y = cursor.year;
    let m = cursor.month + delta;
    if (m < 0) {
      m = 11;
      y -= 1;
    } else if (m > 11) {
      m = 0;
      y += 1;
    }
    cursor = { year: y, month: m };
  }
  function goToday() {
    const d = new Date();
    cursor = { year: d.getFullYear(), month: d.getMonth() };
  }

  const isCurrentMonth = $derived(
    cursor.year === now.getFullYear() && cursor.month === now.getMonth()
  );

  const MONTH_NAMES = [
    'journal.calendar.month.jan', 'journal.calendar.month.feb', 'journal.calendar.month.mar', 'journal.calendar.month.apr',
    'journal.calendar.month.may', 'journal.calendar.month.jun', 'journal.calendar.month.jul', 'journal.calendar.month.aug',
    'journal.calendar.month.sep', 'journal.calendar.month.oct', 'journal.calendar.month.nov', 'journal.calendar.month.dec'
  ];
  // Monday-first weekday headers.
  const WEEKDAYS = [
    'journal.calendar.weekday.mon', 'journal.calendar.weekday.tue', 'journal.calendar.weekday.wed', 'journal.calendar.weekday.thu',
    'journal.calendar.weekday.fri', 'journal.calendar.weekday.sat', 'journal.calendar.weekday.sun'
  ];

  const monthLabel = $derived(`${$t(MONTH_NAMES[cursor.month])} ${cursor.year}`);

  // ── Data ──
  // The endpoint returns the whole (filtered) history; we key days by date and slice the
  // visible month client-side, so navigating months costs nothing after the first load.
  let byDate = $state(new Map()); // 'YYYY-MM-DD' -> { net_pnl, trades, wins, losses }
  let invested = $state(0);
  let loading = $state(true);
  let loadError = $state('');
  // The page mounts the calendar before it restores the book, so a first read for "all
  // books" can still be in flight when the book's own read starts. Only the latest read
  // may land: an older, slower answer would paint another scope's days.
  let readSeq = 0;

  $effect(() => {
    const seq = ++readSeq;
    if (days) {
      byDate = new Map(days.map((d) => [d.date, d]));
      invested = capital;
      loading = false;
      loadError = '';
      return;
    }
    const filter = { category_id: categoryId || undefined };
    loading = true;
    loadError = '';
    journalApi
      .calendar(filter)
      .then((r) => {
        if (seq !== readSeq) return;
        const m = new Map();
        for (const d of r.days ?? []) m.set(d.date, d);
        byDate = m;
        invested = r.invested_capital ?? 0;
      })
      .catch((e) => {
        if (seq !== readSeq) return;
        loadError = e?.message ?? 'failed to load calendar';
      })
      .finally(() => {
        if (seq === readSeq) loading = false;
      });
  });

  // Equity carried into each traded day: the base its percent is read against. A week or
  // a month is read against the equity carried into its first traded day.
  const bases = $derived(dayBases([...byDate.values()], invested));
  const dayPct = (date, net) => pctOf(net, bases.get(date));

  const pad = (n) => String(n).padStart(2, '0');
  const iso = (y, m, d) => `${y}-${pad(m + 1)}-${pad(d)}`;

  const todayIso = iso(now.getFullYear(), now.getMonth(), now.getDate());

  // ── Routines ──
  // Which routines this book runs is a journal link; whether one was performed is the
  // Trading routines module's own tick, and its recurrence decides which days it is
  // even owed on. So the server answers one question per month: what was due each day,
  // and what was done. Nothing about routines is derived here.
  let statusByDate = $state(new Map()); // 'YYYY-MM-DD' -> [{link_id, routine_id, name, done}]

  $effect(() => {
    routinesVersion; // re-read when the page attaches or detaches a routine
    const { year, month } = cursor;
    if (!categoryId) {
      statusByDate = new Map();
      return;
    }
    const from = iso(year, month, 1);
    const to = iso(year, month, new Date(year, month + 1, 0).getDate());
    journalApi
      .routineStatus(categoryId, from, to)
      .then((days) => {
        const m = new Map();
        for (const d of days ?? []) m.set(d.date, d.routines);
        statusByDate = m;
      })
      .catch(() => (statusByDate = new Map()));
  });

  const hasRoutines = $derived(statusByDate.size > 0);

  // The dot is about the day that was traded: a routine skipped on a day with no trade
  // is not a miss. With a trade, all done is green, none done is red, and a mix is
  // amber. A day owing no routine gets no dot at all.
  function dotState(date, hasTrade) {
    const rows = statusByDate.get(date) ?? [];
    if (rows.length === 0) return null;
    const done = rows.filter((r) => r.done).length;
    const tone = !hasTrade ? 'none' : done === rows.length ? 'done' : done === 0 ? 'miss' : 'partial';
    return { tone, done, total: rows.length, hasTrade, rows };
  }

  // A routine's own mark inside the hover card follows the same reading.
  const rowTone = (row, hasTrade) => (row.done ? 'done' : hasTrade ? 'miss' : 'none');

  // ── Mindset ──
  // The check-ins this book reads are a preference per book, picked from the page; the
  // answers and their score belong to the Mindset module. Read per visible month.
  const mindPicks = pref(MINDSET_PREF, {});
  const mindIds = $derived(categoryId ? (mindPicks.value?.[categoryId] ?? []) : []);
  let mindRead = $state({ templates: [], byDate: new Map() });

  $effect(() => {
    const ids = mindIds;
    const { year, month } = cursor;
    if (ids.length === 0) {
      mindRead = { templates: [], byDate: new Map() };
      return;
    }
    const from = iso(year, month, 1);
    const to = iso(year, month, new Date(year, month + 1, 0).getDate());
    mindsetApi
      .history(from, to)
      .then((h) => (mindRead = mindsetByDate(h, ids)))
      .catch(() => (mindRead = { templates: [], byDate: new Map() }));
  });

  const hasMindset = $derived(mindRead.templates.length > 0);

  // ── Day panel ──
  // Read-only: the tick belongs to the Trading routines module, and duplicating it here
  // would give the same habit two truths.
  let dayOpen = $state(false);
  let dayDate = $state('');
  const dayRows = $derived(dayDate ? (statusByDate.get(dayDate) ?? []) : []);
  const dayTraded = $derived(dayDate ? !!byDate.get(dayDate) : false);

  function openDay(date) {
    dayDate = date;
    dayOpen = true;
  }

  // ── Month grid ──
  // Rows of 7 cells, Monday-first, with leading/trailing blanks. Each real cell carries
  // its date + the day's bucket (or null for a no-trade day). A trailing "week total" is
  // computed per row.
  const grid = $derived.by(() => {
    const { year, month } = cursor;
    const first = new Date(year, month, 1);
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    // JS getDay(): 0=Sun..6=Sat → Monday-first offset.
    const lead = (first.getDay() + 6) % 7;

    const cells = [];
    for (let i = 0; i < lead; i++) cells.push(null);
    for (let d = 1; d <= daysInMonth; d++) {
      const key = iso(year, month, d);
      cells.push({ day: d, date: key, bucket: byDate.get(key) ?? null });
    }
    while (cells.length % 7 !== 0) cells.push(null);

    const weeks = [];
    for (let i = 0; i < cells.length; i += 7) {
      const row = cells.slice(i, i + 7);
      let total = 0;
      let has = false;
      let first = null;
      for (const c of row) {
        if (c?.bucket) {
          total += c.bucket.net_pnl;
          has = true;
          first ??= c.date;
        }
      }
      weeks.push({ cells: row, total, has, pct: first ? dayPct(first, total) : null });
    }
    return weeks;
  });

  // Largest |net| across the visible month — the scale for colour intensity, so a quiet
  // month still shows contrast and a big month doesn't blow out every cell.
  const monthMax = $derived.by(() => {
    let max = 0;
    for (const w of grid) {
      for (const c of w.cells) {
        if (c?.bucket) max = Math.max(max, Math.abs(c.bucket.net_pnl));
      }
    }
    return max;
  });

  // Cell tint by |net| / monthMax. Zero (scratch) days stay neutral.
  function cellStyle(net) {
    if (!net || monthMax === 0) return '';
    const frac = Math.min(1, Math.abs(net) / monthMax);
    // Wins in three mint steps by size, losses one soft red.
    if (net < 0) return 'background: var(--down-bg);';
    const step = frac < 1 / 3 ? 0 : frac < 2 / 3 ? 14 : 28;
    return `background: color-mix(in srgb, var(--up) ${step}%, var(--up-bg));`;
  }

  // ── Month summary (visible-month totals) ──
  const summary = $derived.by(() => {
    let net = 0;
    let trades = 0;
    let wins = 0;
    let losses = 0;
    let green = 0;
    let red = 0;
    let first = null;
    for (const w of grid) {
      for (const c of w.cells) {
        if (!c?.bucket) continue;
        first ??= c.date;
        net += c.bucket.net_pnl;
        trades += c.bucket.trades;
        wins += c.bucket.wins;
        losses += c.bucket.losses;
        if (c.bucket.net_pnl > 0) green += 1;
        else if (c.bucket.net_pnl < 0) red += 1;
      }
    }
    const decided = wins + losses;
    return {
      net,
      pct: first ? dayPct(first, net) : null,
      trades,
      green,
      red,
      winRate: decided > 0 ? (wins / decided) * 100 : null
    };
  });


  function cellTitle(c) {
    if (!c?.bucket) return '';
    const b = c.bucket;
    return `${c.date} · ${signedMoney(b.net_pnl)} · ${fmtSignedPct(dayPct(c.date, b.net_pnl))} · ${$t('journal.calendar.cell.trades', { count: b.trades })}`;
  }
</script>

<div class="cal">
  <header class="cal-head">
    <div class="nav">
      <button class="navbtn" onclick={() => shiftMonth(-1)} title={$t('journal.calendar.prevMonth')} aria-label={$t('journal.calendar.prevMonth')}>
        <Icon name="chevron-left" size={18} />
      </button>
      <h2 class="month">{monthLabel}</h2>
      <button class="navbtn" onclick={() => shiftMonth(1)} title={$t('journal.calendar.nextMonth')} aria-label={$t('journal.calendar.nextMonth')}>
        <Icon name="chevron-right" size={18} />
      </button>
      {#if !isCurrentMonth}
        <button class="today" onclick={goToday}>{$t('journal.calendar.today')}</button>
      {/if}
      <div class="unit" role="group" aria-label={$t('journal.pnlUnit.group')}>
        <button class:active={!pct} aria-pressed={!pct} onclick={() => (unitPref.value = 'money')}>{displayCurrency}</button>
        <button class:active={pct} aria-pressed={pct} onclick={() => (unitPref.value = 'pct')}>%</button>
      </div>
    </div>

    <div class="summary">
      <span class="sum net" class:pos={summary.net > 0} class:neg={summary.net < 0}>
        {pct ? fmtSignedPct(summary.pct) : signedMoney(summary.net)}
      </span>
      <span class="sum-sub">
        {$t('journal.calendar.summary.days', { green: summary.green, red: summary.red })}
        · {$t('journal.calendar.summary.trades', { count: summary.trades })}
        {#if summary.winRate != null}· {summary.winRate.toFixed(0)}% {$t('journal.calendar.summary.win')}{/if}
      </span>
    </div>
  </header>

  {#if loading}
    <div class="skeleton"><Skeleton height="340px" /></div>
  {:else if loadError}
    <div class="err">{loadError}</div>
  {:else}
    <div class="grid" role="grid" aria-label={monthLabel}>
      <div class="row head" role="row">
        {#each WEEKDAYS as w}
          <div class="wd" role="columnheader">{$t(w)}</div>
        {/each}
        <div class="wd wt-head" role="columnheader">{$t('journal.calendar.weekTotal')}</div>
      </div>

      {#each grid as week}
        <div class="row" role="row">
          {#each week.cells as c}
            {#if c}
              <!-- The routine dot is its own control, so the cell button holds only the
                   day's trades and the two clicks never fight over the same target. -->
              <div class="cellwrap" role="gridcell">
                <button
                  class="cell"
                  class:today={c.date === todayIso}
                  class:has={!!c.bucket}
                  style={cellStyle(c.bucket?.net_pnl)}
                  title={cellTitle(c)}
                  disabled={!c.bucket}
                  onclick={() => c.bucket && onviewday(c.date)}
                >
                  <span class="daynum">{c.day}</span>
                  {#if c.bucket}
                    <span class="pnl" class:pos={c.bucket.net_pnl > 0} class:neg={c.bucket.net_pnl < 0}>
                      {c.bucket.net_pnl === 0 ? $t('journal.calendar.scratch') : pct ? fmtSignedPct(dayPct(c.date, c.bucket.net_pnl)) : compact(c.bucket.net_pnl)}
                    </span>
                    <span class="tcount">{$t('journal.calendar.cell.trades', { count: c.bucket.trades })}</span>
                  {/if}
                </button>
                {#if hasMindset && mindsetCell(mindRead, c.date, !!c.bucket)}
                  {@const ms = mindsetCell(mindRead, c.date, !!c.bucket)}
                  <!-- The badge opens that day's check-in: answering belongs to Mindset. -->
                  <a
                    class="mscore {ms.tone}"
                    href="/mindset?date={c.date}"
                    aria-label={$t('journal.mindset.dayTitle', { date: c.date })}
                  >
                    {ms.done === 0 ? $t('journal.mindset.missed') : (ms.score ?? '·')}
                  </a>
                  <div class="rcard mcard" aria-hidden="true">
                    <span class="rhead">
                      {ms.score == null
                        ? $t('journal.mindset.cardTitle', { done: ms.done, total: ms.total })
                        : $t('journal.mindset.cardScore', { score: ms.score, done: ms.done, total: ms.total })}
                    </span>
                    {#each ms.rows as row (row.id)}
                      <span class="rrow">
                        <span class="dot {row.done ? 'done' : ms.tone === 'none' ? 'none' : 'miss'}"></span>{row.name}
                      </span>
                    {/each}
                  </div>
                {/if}
                {#if dotState(c.date, !!c.bucket)}
                  {@const st = dotState(c.date, !!c.bucket)}
                  <button
                    class="rdot {st.tone}"
                    onclick={() => openDay(c.date)}
                    aria-label={$t('journal.routines.dayTitle', { date: c.date })}
                  ></button>
                  <!-- Hover reads the day routine by routine: the cell dot is only
                       their summary, and several routines share one dot. -->
                  <div class="rcard" aria-hidden="true">
                    <span class="rhead">
                      {$t('journal.routines.dotTitle', { done: st.done, total: st.total })}
                    </span>
                    {#each st.rows as row (row.link_id)}
                      <span class="rrow">
                        <span class="dot {rowTone(row, st.hasTrade)}"></span>{row.name}
                      </span>
                    {/each}
                  </div>
                {/if}
              </div>
            {:else}
              <div class="cell blank" role="gridcell" aria-hidden="true"></div>
            {/if}
          {/each}
          <div class="cell wtotal" class:pos={week.total > 0} class:neg={week.total < 0} role="gridcell">
            {#if week.has}
              <span class="wt-label">{$t('journal.calendar.weekTotal')}</span>
              <span class="wt-val">{pct ? fmtSignedPct(week.pct) : signedMoney(week.total)}</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    <p class="legend">
      <span class="sw neg"></span>{$t('journal.calendar.legend.loss')}
      <span class="sw zero"></span>{$t('journal.calendar.legend.scratch')}
      <span class="sw pos"></span>{$t('journal.calendar.legend.win')}
      {#if hasRoutines}
        <span class="dot none"></span>{$t('journal.routines.legend.none')}
        <span class="dot miss"></span>{$t('journal.routines.legend.miss')}
        <span class="dot partial"></span>{$t('journal.routines.legend.partial')}
        <span class="dot done"></span>{$t('journal.routines.legend.done')}
      {/if}
      {#if hasMindset}
        <span class="mscore legend-ms done">72</span>{$t('journal.mindset.legend.score')}
        <span class="mscore legend-ms miss">{$t('journal.mindset.missed')}</span>{$t('journal.mindset.legend.missed')}
      {/if}
      <span class="legend-hint">{$t('journal.calendar.legend.hint')}</span>
    </p>
  {/if}
</div>

<!-- One day's routines: tick what was performed. Nothing else edits a check. -->
<Modal bind:open={dayOpen} title={$t('journal.routines.dayTitle', { date: dayDate })} size="sm" fit>
  <div class="dayp">
    {#if dayRows.length === 0}
      <p class="muted">{$t('journal.routines.noneToday')}</p>
    {:else}
      {#each dayRows as row (row.link_id)}
        <span class="drow">
          <span class="dot {rowTone(row, dayTraded)}"></span>
          <span class="dname">{row.name}</span>
          <span class="dstate">
            {row.done ? $t('journal.routines.done') : $t('journal.routines.notDone')}
          </span>
        </span>
      {/each}
      <p class="muted">{$t('journal.routines.tickHint')}</p>
    {/if}
  </div>
</Modal>

<style>
  .dayp {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .drow {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: var(--space-2);
  }
  .dname {
    font-size: var(--text-sm);
  }
  .dstate {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
    font-size: var(--text-sm);
    margin: 0;
  }
  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    display: inline-block;
    background: var(--border-control);
  }
  .dot.partial {
    background: var(--amber);
  }
  .dot.miss {
    background: var(--red);
  }
  .dot.done {
    background: var(--green);
  }
  .legend .dot {
    margin-left: var(--space-3);
    margin-right: 2px;
  }

  .cal {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .cal-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
  }
  .nav {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .navbtn {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    background: var(--surface);
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    color: var(--text);
    cursor: pointer;
  }
  .navbtn:hover {
    background: var(--surface-2);
  }
  .month {
    font-family: var(--mono);
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
    min-width: 9.5rem;
    text-align: center;
  }
  .today {
    display: inline-flex;
    align-items: center;
    height: 30px;
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    color: var(--muted);
    padding: var(--space-1) 10px;
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .today:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  /* Currency / percent switch: one frame, the active side filled. Same height as the
     month buttons, set apart from them. */
  .unit {
    display: inline-flex;
    height: 30px;
    margin-left: var(--space-4);
    border: 0.5px solid var(--border-control);
  }
  .unit button {
    background: transparent;
    border: none;
    border-left: 0.5px solid var(--border-control);
    border-radius: 0;
    color: var(--muted);
    padding: var(--space-1) 10px;
    font: inherit;
    font-size: var(--text-sm);
    line-height: 1.4;
    cursor: pointer;
  }
  .unit button:first-child {
    border-left: none;
  }
  .unit button:hover {
    color: var(--text);
  }
  .unit button.active {
    background: var(--surface-3);
    color: var(--text);
  }
  .summary {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
  }
  .sum.net {
    font-family: var(--mono);
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
  }
  .sum.net.pos {
    color: var(--green);
  }
  .sum.net.neg {
    color: var(--red);
  }
  .sum-sub {
    font-size: var(--text-sm);
    color: var(--muted);
  }

  /* Continuous filet grid: cells on --bg, separated by 0.5px hairlines (gap on a
     --border backing). */
  .grid {
    display: flex;
    flex-direction: column;
    gap: 0.5px;
    background: var(--border);
    border: 0.5px solid var(--border);
  }
  .row {
    display: grid;
    grid-template-columns: repeat(7, 1fr) 1.15fr;
    gap: 0.5px;
    background: var(--border);
  }
  .row.head {
    gap: 0.5px;
  }
  .wd {
    font-family: var(--mono);
    font-size: 0.68rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--dim);
    text-align: center;
    padding: var(--space-1) 0;
    background: var(--bg);
    font-weight: var(--fw-normal);
  }
  .wt-head {
    text-align: right;
    padding-right: var(--space-1);
  }

  /* The wrapper is the grid item so the routine dot can sit over the cell without
     nesting a button inside one. */
  .cellwrap {
    position: relative;
    display: flex;
    background: var(--bg);
  }
  .cellwrap .cell {
    flex: 1;
    min-width: 0;
  }
  .rdot {
    position: absolute;
    right: 5px;
    bottom: 5px;
    width: 9px;
    height: 9px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--border-control);
    cursor: pointer;
    transition: transform var(--dur-fast) var(--ease);
  }
  .rdot:hover {
    transform: scale(1.35);
  }
  .rdot.partial {
    background: var(--amber);
  }
  .rdot.miss {
    background: var(--red);
  }
  .rdot.done {
    background: var(--green);
  }

  /* The hover card is drawn from the cell, not from a title attribute: it has to name
     each routine and show its own state. It sits above the neighbouring cells and never
     takes the pointer, so moving onto it does not steal the dot's hover. */
  .rcard {
    position: absolute;
    right: 2px;
    bottom: 18px;
    z-index: 5;
    display: none;
    flex-direction: column;
    gap: 2px;
    min-width: 10rem;
    max-width: 15rem;
    padding: var(--space-2);
    background: var(--surface);
    border: 0.5px solid var(--border-control);
    box-shadow: var(--shadow-2);
    pointer-events: none;
    text-align: left;
  }
  .rdot:hover ~ .rcard:not(.mcard),
  .rdot:focus-visible ~ .rcard:not(.mcard),
  .mscore:hover + .mcard,
  .mscore:focus-visible + .mcard {
    display: flex;
  }
  .mcard {
    top: 22px;
    bottom: auto;
  }

  /* Mindset badge: the day's check-in score, top right of the cell. The number reads in
     the text colour; amber when part of the picked check-ins is missing on a traded day,
     red when none was filled. */
  .mscore {
    position: absolute;
    top: 4px;
    right: 5px;
    padding: 0 var(--space-1);
    font-family: var(--mono);
    font-size: 0.62rem;
    line-height: 1.5;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    background: var(--surface-2);
    border: 0.5px solid var(--border-control);
    text-decoration: none;
  }
  .mscore:hover {
    border-color: var(--accent);
  }
  .mscore.none {
    color: var(--muted);
  }
  .mscore.partial {
    color: var(--amber-text, var(--amber));
    border-color: color-mix(in srgb, var(--amber) 60%, transparent);
  }
  .mscore.miss {
    color: var(--red);
    border-color: color-mix(in srgb, var(--red) 60%, transparent);
  }
  .legend .legend-ms {
    position: static;
    margin-left: var(--space-3);
  }
  .rhead,
  .rnone {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .rrow {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--text-sm);
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .rrow .dot {
    flex: none;
  }

  .cell {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
    min-height: 74px;
    padding: 6px var(--space-2);
    background: var(--bg);
    border-radius: 0;
    text-align: left;
    color: var(--text);
    font: inherit;
    overflow: hidden;
  }
  .cell.blank {
    background: var(--bg);
  }
  button.cell.has {
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease);
  }
  button.cell.has:hover {
    background: var(--surface-2);
  }
  button.cell:disabled {
    cursor: default;
  }
  .cell.today {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  .daynum {
    font-family: var(--mono);
    font-size: 0.72rem;
    color: var(--dim);
    font-variant-numeric: tabular-nums;
  }
  .cell.today .daynum {
    color: var(--text-link);
    font-weight: var(--fw-medium);
  }
  .pnl {
    font-family: var(--mono);
    font-size: var(--text-sm);
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
    margin-top: auto;
  }
  .pnl.pos {
    color: var(--green);
  }
  .pnl.neg {
    color: var(--red);
  }
  .tcount {
    font-size: 0.62rem;
    color: var(--muted);
  }

  .wtotal {
    align-items: flex-end;
    justify-content: center;
    background: var(--surface-2);
    min-height: 74px;
  }
  .wt-label {
    font-family: var(--mono);
    font-size: 0.6rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--dim);
  }
  .wt-val {
    font-family: var(--mono);
    font-size: var(--text-sm);
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
  }
  .wtotal.pos .wt-val {
    color: var(--green);
  }
  .wtotal.neg .wt-val {
    color: var(--red);
  }

  .legend {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
    color: var(--muted);
    flex-wrap: wrap;
  }
  .sw {
    display: inline-block;
    width: 12px;
    height: 12px;
    border-radius: 0;
    border: 0.5px solid var(--border);
  }
  .sw:not(:first-child) {
    margin-left: var(--space-3);
  }
  .sw.neg {
    background: color-mix(in srgb, var(--red) 55%, transparent);
  }
  .sw.zero {
    background: var(--surface);
  }
  .sw.pos {
    background: color-mix(in srgb, var(--green) 55%, transparent);
  }
  .legend-hint {
    margin-left: auto;
    font-style: italic;
  }

  .err {
    color: var(--red);
    padding: var(--space-4);
  }
  .skeleton {
    padding: var(--space-2) 0;
  }

  @media (max-width: 640px) {
    .cell,
    .wtotal {
      min-height: 58px;
      padding: var(--space-1) 5px;
    }
    .tcount {
      display: none;
    }
    /* Seven days plus the week total cannot hold a signed amount each at phone width: the
       month keeps its shape and scrolls inside its own frame, the page does not. */
    .grid {
      overflow-x: auto;
    }
    .row {
      min-width: 30rem;
    }
  }
</style>
