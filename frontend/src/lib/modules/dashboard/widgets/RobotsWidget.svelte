<script>
  // Trading robot widgets, each a `variant`. The fleet endpoint is the authority on every
  // figure (equity, P&L, open count, state); the open book comes from each robot's own
  // dashboard read, only for the robots the fleet says hold something; the messages come
  // from the robot inbox. Nothing new server-side.
  //
  // Config: { variant, robotId, limit }. `robotId` narrows to one robot; unset is the fleet.
  import { robotsApi } from '$lib/modules/robots/api.js';
  import { robotState, stateTone, countdown, fleetPnl } from '$lib/modules/robots/fleet.js';
  import { fmtMoney, fmtSignedMoney, fmtNum, ago } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import Icon from '$lib/ui/Icon.svelte';
  import WidgetState from './WidgetState.svelte';
  import Stat from './parts/Stat.svelte';
  import Donut from './parts/Donut.svelte';
  import RankBars from './parts/RankBars.svelte';
  import TrendChart from './parts/TrendChart.svelte';
  import { livePulse, LIVE } from '../live.svelte.js';

  let { item, editing } = $props();
  const variant = $derived(item.config?.variant ?? 'status');
  const limit = $derived(Math.max(1, Math.min(50, item.config?.limit ?? 8)));
  const robotId = $derived(item.config?.robotId || null);

  let fleet = $state.raw(null);
  let book = $state.raw(null);
  let events = $state.raw(null);
  let err = $state('');

  const needsEvents = $derived(variant === 'events');
  const live = livePulse(LIVE.robots);

  $effect(() => {
    live.n;
    if (editing) return;
    const ctl = new AbortController();
    robotsApi
      .fleet(ctl.signal)
      .then((d) => { fleet = d; err = ''; })
      .catch((e) => { if (e.name !== 'AbortError') err = e.message; });
    return () => ctl.abort();
  });

  $effect(() => {
    live.n;
    if (editing || !needsEvents) return;
    const session = robotId;
    let alive = true;
    robotsApi
      .events({ session })
      .then((d) => { if (alive) events = d ?? []; })
      .catch((e) => { if (alive) err = e.message; });
    return () => { alive = false; };
  });

  const all = $derived(fleet?.robots ?? []);
  const robots = $derived(robotId ? all.filter((r) => r.id === robotId) : all);
  const nameOf = (id) => all.find((r) => r.id === id)?.name ?? '—';

  // The open book: one dashboard read per robot holding something, refreshed with the fleet.
  const holders = $derived(robots.filter((r) => r.open > 0).map((r) => r.id).join(','));
  $effect(() => {
    if (editing || variant !== 'positions' || fleet === null) return;
    const ids = holders ? holders.split(',') : [];
    const ctl = new AbortController();
    Promise.all(ids.map((id) => robotsApi.dashboard(id, ctl.signal).then((d) => ({ id, positions: d?.positions ?? [] }))))
      .then((list) => {
        book = list.flatMap(({ id, positions }) =>
          positions.map((p) => ({ ...p, robot: id, currency: all.find((r) => r.id === id)?.currency ?? '' }))
        );
      })
      .catch((e) => { if (e.name !== 'AbortError') err = e.message; });
    return () => ctl.abort();
  });

  // One currency when every robot shown names the same one, else the figures stay bare.
  const ccy = $derived.by(() => {
    const set = new Set(robots.map((r) => r.currency || ''));
    return set.size === 1 ? [...set][0] : '';
  });
  const money = (v, c = ccy) => (v == null ? '—' : c ? fmtMoney(v, c) : fmtNum(v, 2));
  const signed = (v, c = ccy) =>
    v == null ? '—' : c ? fmtSignedMoney(v, c) : `${v > 0 ? '+' : v < 0 ? '−' : ''}${fmtNum(Math.abs(v), 2)}`;
  const tone = (v) => (v > 0 ? 'pos' : v < 0 ? 'neg' : '');
  const sum = (list, key) => list.reduce((n, r) => n + (Number.isFinite(r[key]) ? r[key] : 0), 0);

  // ── Status ────────────────────────────────────────────────────────────────
  const GROUPS = [
    { key: 'ok', color: 'var(--green)' },
    { key: 'warn', color: 'var(--amber)' },
    { key: 'bad', color: 'var(--red)' }
  ];
  const groups = $derived.by(() => {
    const c = { ok: 0, warn: 0, bad: 0 };
    for (const r of robots) c[stateTone(robotState(r)) || 'warn']++;
    return c;
  });
  const runningNow = $derived(robots.filter((r) => r.running).length);

  // ── P&L ───────────────────────────────────────────────────────────────────
  const pnl = $derived(fleetPnl(robots));
  const total = $derived(pnl.realized + (pnl.unrealized ?? 0));
  const curve = $derived(pnl.points.map((p) => ({ at: p.at, value: p.equity })));
  const today = $derived(sum(robots, 'today_pnl'));
  const ordersToday = $derived(sum(robots, 'orders_today'));
  const byRobot = $derived(
    robots
      .map((r) => {
        const v = (r.realized ?? 0) + (r.unrealized ?? 0);
        return { label: r.name, value: v, display: signed(v, r.currency), tone: tone(v) };
      })
      .sort((a, b) => b.value - a.value)
      .slice(0, limit)
  );

  // ── Errors ────────────────────────────────────────────────────────────────
  const troubled = $derived(
    robots
      .map((r) => ({ r, state: robotState(r) }))
      .filter(({ state }) => stateTone(state) === 'bad' || state === 'held' || state === 'degraded')
      .slice(0, limit)
  );

  const list = $derived(robots.slice(0, limit));
  const positions = $derived((book ?? []).slice(0, limit));
  const feed = $derived((events ?? []).slice(0, limit));
  // The inbox read stops at its page size; the fleet counts every unread message.
  const unseen = $derived(robotId ? sum(robots, 'unseen') : (fleet?.overview?.unseen ?? 0));

  const dotColor = (state) =>
    ({ ok: 'var(--green)', warn: 'var(--amber)', bad: 'var(--red)' })[stateTone(state)] ?? 'var(--dim)';

  const loading = $derived(
    fleet === null || (variant === 'positions' && book === null) || (needsEvents && events === null)
  );
</script>

<WidgetState {editing} error={err} {loading} preview={$t('dashboard.widgets.robots.preview')} rows={4}>
  {#if robots.length === 0}
    <p class="w-state">{$t('dashboard.widgets.robots.none')}</p>
  {:else if variant === 'status'}
    <div class="w-body">
      <Donut
        segments={GROUPS.map((g) => ({ label: $t(`dashboard.widgets.robots.group.${g.key}`), value: groups[g.key], color: g.color }))}
        center={String(robots.length)}
        centerLabel={$t('dashboard.widgets.robots.robots')}
        showPct={false}
      />
      <span class="w-sub">{$t('dashboard.widgets.robots.runningNow', { n: runningNow })}</span>
    </div>
  {:else if variant === 'list'}
    <ul class="w-list">
      {#each list as r (r.id)}
        {@const state = robotState(r)}
        {@const next = countdown(r.next_run_at)}
        <li class="w-row">
          <span class="w-dot" style:background={dotColor(state)}></span>
          <a class="w-name grow" href={`/robots/${r.id}`}>{r.name}</a>
          <span class="w-sub">{$t(`robots.state.${state}`)}</span>
          <span class="w-num" class:w-pos={r.today_pnl > 0} class:w-neg={r.today_pnl < 0}>{signed(r.today_pnl, r.currency)}</span>
          {#if next}<span class="w-sub when">{next}</span>{/if}
        </li>
      {/each}
    </ul>
  {:else if variant === 'pnl'}
    <TrendChart
      points={curve}
      label={$t('dashboard.widgets.robots.equity')}
      valueLabel={robotId ? nameOf(robotId) : $t('dashboard.widgets.robots.fleet')}
      format={(v) => money(v)}
      changeFormat={(v) => signed(v)}
    />
  {:else if variant === 'total'}
    <div class="w-body">
      <Stat
        value={signed(total)}
        tone={tone(total)}
        note={robotId ? nameOf(robotId) : $t('dashboard.widgets.robots.allRobots')}
      />
      <div class="split">
        <span class="w-sub">{$t('dashboard.widgets.robots.realized')} <b class="w-num">{signed(pnl.realized)}</b></span>
        <span class="w-sub">{$t('dashboard.widgets.robots.unrealized')} <b class="w-num">{signed(pnl.unrealized)}</b></span>
      </div>
    </div>
  {:else if variant === 'today'}
    <div class="w-body">
      <Stat
        value={signed(today)}
        tone={tone(today)}
        note={$t('dashboard.widgets.robots.ordersToday', { n: ordersToday })}
      />
    </div>
  {:else if variant === 'byRobot'}
    <RankBars rows={byRobot} signed />
  {:else if variant === 'positions'}
    {#if positions.length === 0}
      <p class="w-state">{$t('dashboard.widgets.robots.noPositions')}</p>
    {:else}
      <ul class="w-list">
        {#each positions as p (p.robot + p.key)}
          <li class="w-row">
            <span class="side" class:w-pos={p.direction !== 'short'} class:w-neg={p.direction === 'short'}>
              {p.direction === 'short' ? '▼' : '▲'}
            </span>
            <span class="stackcol grow">
              <span class="w-name">{p.ticker}</span>
              {#if !robotId}<span class="w-sub w-name">{nameOf(p.robot)}</span>{/if}
            </span>
            <span class="w-num">{fmtNum(p.qty, 4)}</span>
            <span class="w-num" class:w-pos={p.unrealized > 0} class:w-neg={p.unrealized < 0}>{signed(p.unrealized, p.currency)}</span>
          </li>
        {/each}
      </ul>
    {/if}
  {:else if variant === 'errors'}
    {#if troubled.length === 0}
      <p class="w-state">{$t('dashboard.widgets.robots.noErrors')}</p>
    {:else}
      <ul class="w-list">
        {#each troubled as { r, state } (r.id)}
          <li class="w-row stack">
            <span class="line">
              <span class="alert" style:color={dotColor(state)}><Icon name="alert-triangle" size={14} /></span>
              <a class="w-name grow" href={`/robots/${r.id}`}>{r.name}</a>
              <span class="w-sub when">{$t(`robots.state.${state}`)}</span>
            </span>
            {#if r.last_error || r.exec_note}<span class="w-name w-sub reason">{r.last_error || r.exec_note}</span>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  {:else if variant === 'events'}
    {#if feed.length === 0}
      <p class="w-state">{$t('dashboard.widgets.robots.noEvents')}</p>
    {:else}
      <div class="w-body">
        {#if unseen > 0}<span class="w-pill accent">{$t('dashboard.widgets.robots.unseen', { n: unseen })}</span>{/if}
        <ul class="w-list">
          {#each feed as e (e.id)}
            <li class="w-row stack" class:unread={!e.seen_at}>
              <span class="line">
                <span class="w-name grow">{e.title}</span>
                <span class="w-sub when">{$ago(e.at)}</span>
              </span>
              <span class="w-name w-sub reason">{robotId ? '' : `${nameOf(e.session_id)} · `}{e.message}</span>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  {/if}
</WidgetState>

<style>
  .grow {
    flex: 1;
    min-width: 0;
  }
  a.grow {
    color: var(--text);
    text-decoration: none;
  }
  a.grow:hover {
    color: var(--text-link);
  }
  .when {
    flex-shrink: 0;
  }
  .split {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }
  .alert,
  .side {
    display: inline-flex;
    flex-shrink: 0;
    font-size: var(--text-xs);
  }
  .reason {
    color: var(--dim);
    font-size: var(--text-xs);
  }
  .stackcol {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .unread .w-name:first-child {
    font-weight: var(--fw-medium);
  }
</style>
