<script>
  // Trading Robots: the fleet. Cards on a phone, a table on a desktop, filtered by state and
  // by account. Every figure comes from one read (`GET /api/robots/fleet`), refreshed while
  // the page is visible; the countdowns tick locally between two reads.
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import RequireModule from '$lib/modules/RequireModule.svelte';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Select from '$lib/ui/Select.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import RobotCard from '$lib/modules/robots/RobotCard.svelte';
  import FleetTable from '$lib/modules/robots/FleetTable.svelte';
  import EquityChart from '$lib/modules/journal/EquityChart.svelte';
  import DatePicker from '$lib/ui/DatePicker.svelte';
  import { robotsApi } from '$lib/modules/robots/api.js';
  import { RANK_PERIODS, countdown, filterFleet, fleetAccounts, fleetEnvironments, fleetExposure, fleetPnl, fleetRanking, robotState, stateTone } from '$lib/modules/robots/fleet.js';
  import { t } from '$lib/i18n';
  import '$lib/modules/robots/bots-v2.css';

  let data = $state(null);
  let error = $state('');
  let now = $state(Date.now());
  let status = $state('');
  let account = $state('');
  let acking = $state(false);
  // The fleet P&L block: its own environment and date filters, apart from the table's.
  let env = $state('');
  let from = $state('');
  let to = $state('');

  const STATES = ['active', 'held', 'stopped', 'interrupted', 'degraded', 'blocked', 'unreachable', 'error'];
  const robots = $derived(data?.robots ?? []);
  const shown = $derived(filterFleet(robots, { status, account }));
  // The state of each robot, the word the filter reads (`running` counts as active).
  const stateOf = (r) => {
    const s = robotState(r);
    return s === 'running' ? 'active' : s;
  };
  const counts = $derived.by(() => {
    const c = Object.fromEntries(STATES.map((s) => [s, 0]));
    for (const r of robots) if (stateOf(r) in c) c[stateOf(r)] += 1;
    return c;
  });
  const chips = $derived(STATES.filter((s) => counts[s] > 0));
  const accountOptions = $derived([
    { value: '', label: $t('robots.fleet.allAccounts') },
    { value: 'simulated', label: $t('robots.env.simulated') },
    ...fleetAccounts(robots).map((a) => ({ value: a.id, label: a.name }))
  ]);
  const totals = $derived.by(() => {
    const sum = (k) => robots.reduce((n, r) => n + (Number.isFinite(r[k]) ? r[k] : 0), 0);
    return { equity: sum('equity'), today: sum('today_pnl'), open: sum('open'), inMarket: robots.filter((r) => r.open > 0).length };
  });
  // Equity split by robot: one segment per robot holding a positive equity, in its state tone.
  const split = $derived.by(() => {
    const parts = robots.map((r) => ({ id: r.id, name: r.name, v: Number.isFinite(r.equity) ? Math.max(0, r.equity) : 0, tone: stateTone(stateOf(r)) }));
    const total = parts.reduce((n, p) => n + p.v, 0);
    return total > 0 ? parts.filter((p) => p.v > 0).map((p) => ({ ...p, pct: (p.v / total) * 100 })) : [];
  });
  // What the user has to look at: an error, a guard holding, events not yet read.
  const attention = $derived(robots.filter((r) => r.last_error || r.guard_holds || r.unseen > 0));
  const upcoming = $derived(
    robots
      .filter((r) => Number.isFinite(Date.parse(r.next_run_at ?? '')))
      .sort((a, b) => Date.parse(a.next_run_at) - Date.parse(b.next_run_at))
      .slice(0, 8)
  );
  const envOptions = $derived([
    { value: '', label: $t('robots.fleet.allEnvironments') },
    ...fleetEnvironments(robots).map((e) => ({ value: e, label: $t(`robots.env.${e}`) }))
  ]);
  const pnl = $derived(fleetPnl(robots, { env, from, to }, now - (now % 60000)));
  // The chart's currency: the one every robot shown names, else none (the figures stay bare).
  const CCY = $derived.by(() => {
    const set = new Set(robots.filter((r) => !env || r.environment === env).map((r) => r.currency || ''));
    return set.size === 1 ? [...set][0] : '';
  });
  // Ranking by the P&L closed in a period; exposure by asset type of the open book.
  let period = $state('today');
  const ranking = $derived(fleetRanking(robots, period, now - (now % 60000)));
  const rankMax = $derived(Math.max(0, ...ranking.map((r) => Math.abs(r.pnl))));
  const exposure = $derived(fleetExposure(robots));
  const assetLabel = (k) => {
    const key = `robots.fleet.asset.${k}`;
    const v = $t(key);
    return v === key ? k : v;
  };
  const pct = (v) => `${v > 0 ? '+' : ''}${v.toLocaleString(undefined, { maximumFractionDigits: 2 })}%`;
  const money = (v) => v.toLocaleString(undefined, { maximumFractionDigits: 2 });
  const signed = (v) => `${v > 0 ? '+' : ''}${money(v)}`;

  async function load() {
    try {
      data = await robotsApi.fleet();
      error = '';
    } catch (e) {
      error = e.message;
    }
  }
  async function ack() {
    acking = true;
    try {
      await robotsApi.markSeen(null);
      await load();
    } catch (e) {
      error = e.message;
    } finally {
      acking = false;
    }
  }

  onMount(() => {
    load();
    const clock = setInterval(() => (now = Date.now()), 1000);
    const poll = setInterval(() => {
      if (!document.hidden) load();
    }, 10000);
    return () => {
      clearInterval(clock);
      clearInterval(poll);
    };
  });
</script>

<RequireModule module="robots">
  <div class="page" data-robots-fleet>
    <PageHeader title={$t('robots.title')} subtitle={$t('robots.fleet.subtitle', { n: robots.length })}>
      {#snippet actions()}
        {#if data?.overview?.unseen}
          <Button loading={acking} onclick={ack}>{$t('robots.ackAll', { n: data.overview.unseen })}</Button>
        {/if}
        <Button variant="primary" icon="plus" onclick={() => goto('/robots/new')}>{$t('robots.fleet.new')}</Button>
      {/snippet}
    </PageHeader>

    {#if error}
      <div class="notice" role="alert"><Icon name="alert-triangle" size={14} /><span>{error}</span></div>
    {/if}

    {#if data && robots.length}
      <div class="stats otw-scope-dark">
        <div class="tile">
          <span class="label">{$t('robots.fleet.robots')}</span>
          <span class="value">{robots.length}</span>
          <span class="hint">{$t('robots.fleet.activeCount', { n: data.overview?.active ?? 0 })}</span>
          <span class="dots" aria-hidden="true">
            {#each robots as r (r.id)}<i class="{stateTone(stateOf(r))}" class:on={r.status === 'active'} title={r.name}></i>{/each}
          </span>
        </div>
        <div class="tile">
          <span class="label">{$t('robots.fleet.equity')}</span>
          <span class="value">{money(totals.equity)}</span>
          <span class="split" aria-hidden="true">
            {#each split as p (p.id)}<i class={p.tone} style:width={`${p.pct}%`} title={`${p.name} ${money(p.v)}`}></i>{/each}
          </span>
        </div>
        <div class="tile">
          <span class="label">{$t('robots.fleet.today')}</span>
          <span class="value" class:pos={totals.today > 0} class:neg={totals.today < 0}>{signed(totals.today)}</span>
          {#if data.overview?.unseen}<span class="hint">{$t('robots.fleet.unseen')} <span class="mono">{data.overview.unseen}</span></span>{/if}
        </div>
        <div class="tile">
          <span class="label">{$t('robots.fleet.open')}</span>
          <span class="value">{totals.open}</span>
          <span class="hint"><span class="mono">{totals.inMarket}</span> / <span class="mono">{robots.length}</span> {$t('robots.fleet.robots').toLowerCase()}</span>
        </div>
      </div>

      <section class="perf otw-scope-dark">
        <div class="perf-bar">
          <h3>{$t('robots.fleet.performance')}</h3>
          <div class="env bfields dark"><Select options={envOptions} bind:value={env} /></div>
          <div class="date bfields dark"><DatePicker bind:value={from} max={to} placeholder={$t('robots.fleet.from')} ariaLabel={$t('robots.fleet.from')} /></div>
          <div class="date bfields dark"><DatePicker bind:value={to} min={from} placeholder={$t('robots.fleet.to')} ariaLabel={$t('robots.fleet.to')} /></div>
        </div>
        <div class="perf-figs">
          <div class="fig">
            <span class="label">{$t('robots.fleet.pnl')}</span>
            <span class="value" class:pos={pnl.total > 0} class:neg={pnl.total < 0}>{signed(pnl.total)}</span>
          </div>
          <div class="fig">
            <span class="label">{$t('robots.fleet.realized')}</span>
            <span class="value" class:pos={pnl.realized > 0} class:neg={pnl.realized < 0}>{signed(pnl.realized)}</span>
          </div>
          <div class="fig">
            <span class="label">{$t('robots.fleet.unrealized')}</span>
            <span class="value" class:pos={pnl.unrealized > 0} class:neg={pnl.unrealized < 0}>{pnl.unrealized === null ? '-' : signed(pnl.unrealized)}</span>
          </div>
        </div>
        <div class="curve"><EquityChart points={pnl.points} currency={CCY || 'USD'} scoped /></div>
      </section>

      <div class="panels">
        <section class="panel ranking">
          <h3>
            <Icon name="trending-up" size={13} />{$t('robots.fleet.ranking')}
            <span class="periods" role="group" aria-label={$t('robots.fleet.rankingHint')}>
              {#each RANK_PERIODS as p (p)}
                <button type="button" class:on={period === p} aria-pressed={period === p} onclick={() => (period = p)}>{$t(`robots.fleet.period.${p}`)}</button>
              {/each}
            </span>
          </h3>
          {#if ranking.some((r) => r.trades > 0)}
            <ol class="rank">
              {#each ranking as r, i (r.id)}
                <li>
                  <span class="mono pos-n">{i + 1}</span>
                  <a href={`/robots/${r.id}`}>{r.name}</a>
                  <span class="bar" aria-hidden="true">
                    {#if rankMax > 0 && r.pnl !== 0}<i class:up={r.pnl > 0} class:down={r.pnl < 0} style:width={`${(Math.abs(r.pnl) / rankMax) * 50}%`}></i>{/if}
                  </span>
                  <span class="mono amt" class:pos={r.pnl > 0} class:neg={r.pnl < 0}>{signed(r.pnl)}{r.currency ? ` ${r.currency}` : ''}</span>
                  <span class="mono pct" class:pos={r.pct > 0} class:neg={r.pct < 0}>{r.pct === null ? '-' : pct(r.pct)}</span>
                </li>
              {/each}
            </ol>
          {:else}
            <p class="calm">{$t('robots.fleet.noClosed')}</p>
          {/if}
        </section>
        <section class="panel exposure">
          <h3><Icon name="pie-chart" size={13} />{$t('robots.fleet.exposure')}<span class="hint-i" role="img" title={$t('robots.fleet.exposureHint')} aria-label={$t('robots.fleet.exposureHint')}><Icon name="info" size={13} /></span></h3>
          {#if exposure.length}
            <div class="mix" aria-hidden="true">
              {#each exposure as e, i (e.kind)}<i style:width={`${e.pct}%`} style:background={`var(--chart-${(i % 8) + 1})`} title={`${assetLabel(e.kind)} ${e.pct.toFixed(1)}%`}></i>{/each}
            </div>
            <ul>
              {#each exposure as e, i (e.kind)}
                <li>
                  <i class="swatch" style:background={`var(--chart-${(i % 8) + 1})`}></i>
                  <span class="kind">{assetLabel(e.kind)}</span>
                  <span class="why">{e.robots} {$t('robots.fleet.robots').toLowerCase()}</span>
                  <span class="mono amt">{money(e.value)}</span>
                  <span class="mono pct">{e.pct.toLocaleString(undefined, { maximumFractionDigits: 1 })}%</span>
                </li>
              {/each}
            </ul>
          {:else}
            <p class="calm">{$t('robots.fleet.noExposure')}</p>
          {/if}
        </section>
      </div>

      <div class="filters">
        <h3 class="filters-title">{$t('robots.fleet.robots')}</h3>
        <div class="chips" role="group" aria-label={$t('robots.fleet.state')}>
          <button type="button" class:on={status === ''} aria-pressed={status === ''} onclick={() => (status = '')}>
            {$t('robots.fleet.allStates')}<span class="n">{robots.length}</span>
          </button>
          {#each chips as s (s)}
            <button type="button" class:on={status === s} aria-pressed={status === s} onclick={() => (status = status === s ? '' : s)}>
              <i class="dot {stateTone(s)}"></i>{$t(`robots.state.${s}`)}<span class="n">{counts[s]}</span>
            </button>
          {/each}
        </div>
        <div class="account bfields"><Select options={accountOptions} bind:value={account} /></div>
        <span class="count">{shown.length} / {robots.length}</span>
      </div>

      {#if shown.length}
        <div class="cards">
          {#each shown as robot (robot.id)}<RobotCard {robot} {now} />{/each}
        </div>
        <div class="table btable">
          <FleetTable robots={shown} {now} />
        </div>
      {:else}
        <div class="nomatch"><EmptyState icon="search" title={$t('robots.fleet.noMatch')} compact /></div>
      {/if}

      <div class="panels">
        <section class="panel attention">
          <h3><Icon name="alert-triangle" size={13} />{$t('robots.fleet.attention')}{#if attention.length}<span class="n">{attention.length}</span>{/if}</h3>
          {#if attention.length}
            <ul>
              {#each attention as r (r.id)}
                <li>
                  <a href={`/robots/${r.id}`}>{r.name}</a>
                  <span class="why" class:bad={!!r.last_error} class:warn={!r.last_error && !!r.guard_holds}>
                    {#if r.last_error}{r.last_error}{:else if r.guard_holds}{r.guard_holds}{:else}{$t('robots.fleet.unseen')}{/if}
                  </span>
                  {#if r.unseen > 0}<span class="mono tag">{r.unseen}</span>{/if}
                </li>
              {/each}
            </ul>
          {:else}
            <p class="calm">{$t('robots.fleet.allCalm')}</p>
          {/if}
        </section>
        <section class="panel upcoming">
          <h3><Icon name="clock" size={13} />{$t('robots.fleet.upcoming')}</h3>
          {#if upcoming.length}
            <ul>
              {#each upcoming as r (r.id)}
                <li>
                  <i class="dot {stateTone(stateOf(r))}"></i>
                  <a href={`/robots/${r.id}`}>{r.name}</a>
                  <span class="why">{(r.tickers ?? []).join(', ')}</span>
                  <span class="mono when">{countdown(r.next_run_at, now) === 'due' ? $t('robots.due') : countdown(r.next_run_at, now)}</span>
                </li>
              {/each}
            </ul>
          {:else}
            <p class="calm">{$t('robots.fleet.noUpcoming')}</p>
          {/if}
        </section>
      </div>
    {:else if data}
      <EmptyState icon="bot" title={$t('robots.fleet.empty')} description={$t('robots.fleet.emptyHint')}>
        {#snippet action()}
          <Button variant="primary" icon="plus" onclick={() => goto('/robots/new')}>{$t('robots.fleet.new')}</Button>
        {/snippet}
      </EmptyState>
    {/if}
  </div>
</RequireModule>

<style>
  .page {
    height: 100%;
    flex-direction: column;
    overflow-y: auto;
  }
  .mono {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .dot {
    display: inline-block;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--dim);
    flex: none;
  }
  .ok {
    background: var(--green);
  }
  .warn {
    background: var(--amber);
  }
  .bad {
    background: var(--red);
  }

  /* Key figures: the label, the mono value, and under it what the fleet is made
     of (one mark per robot in its state tone, the equity split by robot). */
  .stats {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  .tile {
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .label {
    line-height: var(--lh-tight);
  }
  .value {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    line-height: var(--lh-tight);
    letter-spacing: -0.02em;
    overflow-wrap: anywhere;
  }
  .hint {
    line-height: var(--lh-tight);
  }
  .dots {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
    margin-top: var(--space-2);
  }
  .dots i.on {
    background: var(--green);
    box-shadow: 0 0 6px color-mix(in srgb, var(--green) 70%, transparent);
  }
  .split {
    display: flex;
    gap: 2px;
  }
  .split i {
    display: block;
    min-width: 2px;
  }

  /* Fleet P&L: a toolbar (environment, date range), three figures, the summed equity curve. */
  .perf {
    display: flex;
    flex-direction: column;
  }
  .perf-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .perf-bar h3 {
    margin: 0 auto 0 0;
  }
  .perf-figs {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .fig {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  /* One toolbar row: the states as counted chips on the left, the account on the right,
     the match count in mono, a hairline rule under the row. */
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    padding-bottom: var(--space-3);
    border-bottom: var(--hairline) solid var(--border);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
  }
  .chips button {
    display: inline-flex;
    align-items: center;
    background: transparent;
    font: inherit;
    cursor: pointer;
  }
  .chips button.on {
    border-color: var(--border-control);
  }
  .chips .n {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .chips button.on .n {
    color: var(--text);
  }
  .account {
    margin-left: auto;
  }
  .count {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .cards {
    display: none;
    flex-direction: column;
    gap: var(--space-3);
  }

  /* Under the table: what needs a look, and what fires next. */
  .panels {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
  }
  .panel {
    min-width: 0;
  }
  .panel h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    border-bottom: var(--hairline) solid var(--border);
  }
  .panel h3 .n {
    font-family: var(--mono);
  }
  .panel ul {
    list-style: none;
    margin: 0;
  }
  .panel li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    border-bottom: var(--hairline) solid var(--border);
  }
  .panel li:last-child {
    border-bottom: 0;
  }
  .panel a {
    color: var(--text);
    text-decoration: none;
    white-space: nowrap;
  }
  .panel a:hover {
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .why {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .why.bad {
    background: none;
  }
  .why.warn {
    background: none;
  }
  .calm {
    line-height: var(--lh-base);
  }

  /* Ranking: the period as a segmented control in the header, one row per robot with a
     diverging bar around the middle (gains right, losses left), the amount and the return. */
  .periods {
    display: inline-flex;
    margin-left: auto;
  }
  .periods button {
    background: transparent;
    font: inherit;
    text-transform: none;
    letter-spacing: 0;
    cursor: pointer;
  }
  .periods button.on {
    border-color: var(--border-control);
  }
  .rank {
    list-style: none;
    margin: 0;
    max-height: 360px;
    overflow-y: auto;
  }
  .rank li {
    display: grid;
    grid-template-columns: 20px minmax(0, 1.2fr) minmax(60px, 1fr) auto 64px;
  }
  .rank a {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pos-n {
    color: var(--dim);
    font-size: var(--text-xs);
  }
  .bar {
    position: relative;
    height: 6px;
  }
  .bar::after {
    content: '';
    position: absolute;
    left: 50%;
    top: -2px;
    bottom: -2px;
    width: 1px;
    background: var(--border);
  }
  .bar i {
    position: absolute;
    top: 0;
    bottom: 0;
  }
  .bar i.up {
    left: 50%;
  }
  .bar i.down {
    right: 50%;
  }
  .amt {
    text-align: right;
    white-space: nowrap;
  }
  .pct {
    text-align: right;
    color: var(--dim);
    font-size: var(--text-xs);
  }
  .pct.pos {
    color: var(--green);
  }
  .pct.neg {
    color: var(--red);
  }

  /* Exposure: one stacked bar of the open book by asset type, then a row per type. */
  .mix {
    display: flex;
    gap: 2px;
    height: 10px;
    margin: var(--space-3) var(--space-4);
    background: var(--surface-2);
  }
  .mix i {
    display: block;
    min-width: 2px;
  }
  .swatch {
    width: 8px;
    height: 8px;
    flex: none;
  }
  .kind {
    font-weight: var(--fw-medium);
    white-space: nowrap;
  }

  /* Notice: a tint; the icon carries the meaning. */
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text);
    padding: var(--space-3) var(--space-4);
    font-size: var(--text-sm);
    line-height: var(--lh-base);
  }
  .notice :global(svg) {
    flex: none;
  }
  @media (max-width: 767px) {
    .page {
      min-width: 0;
      overflow-x: clip;
    }
    .stats,
    .panels {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .panels {
      grid-template-columns: minmax(0, 1fr);
    }
    .account {
      margin-left: 0;
      flex: 1 1 100%;
    }
    .cards {
      display: flex;
    }
    .table {
      display: none;
    }
  }

  /* ── Design V2 (BOTS.md §3 List): hero band (Fleet P&L + KPI column), four widgets, the bots
     table in one widget. The page is a 12-column grid and the blocks are placed by `order`. */
  :global(:root) .page {
    display: grid;
    grid-template-columns: repeat(12, minmax(0, 1fr));
    grid-auto-rows: max-content;
    align-content: start;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-3) var(--space-6);
  }
  :global(:root) .page > :global(*) {
    grid-column: 1 / -1;
    min-width: 0;
  }
  :global(:root) .page > :global(.page-header) {
    order: 0;
    margin: 0;
  }
  :global(:root) .page > :global(.page-header h1) {
    font-size: var(--text-24);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .page > :global(.page-header p) {
    font-size: var(--text-12);
  }
  :global(:root) .notice {
    order: 1;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--down-bg);
  }
  :global(:root) .notice :global(svg) {
    color: var(--down);
  }
  :global(:root) .panels {
    display: contents;
  }

  /* Band: the dark scope with the on-band values of the shared names (as HeroBand). */
  :global(:root) .perf,
  :global(:root) .stats {
    --text: var(--text-on-band);
    --text-primary: var(--text-on-band);
    --muted: var(--text-on-band-muted);
    --dim: var(--text-on-band-muted);
    --faint: var(--text-on-band-muted);
    --text-secondary: var(--text-on-band-muted);
    --text-muted: var(--text-on-band-muted);
    --text-link: var(--text-on-band-accent);
    --border: var(--border-band);
    --border-subtle: var(--border-band);
    --grid-line: var(--border-band);
    --chart-grid: var(--border-band);
    --focus-bg: color-mix(in srgb, var(--text-on-band-accent) 14%, var(--bg-band-raised));
    color: var(--text-on-band);
    box-shadow: var(--shadow-band);
  }
  :global(:root) .perf {
    order: 2;
    grid-column: 1 / span 9;
    margin-right: calc(-1 * var(--space-3));
    gap: 0;
    padding: 18px 22px var(--space-4);
    border: none;
    border-radius: var(--radius-xl) 0 0 var(--radius-xl);
    background: var(--bg-band);
  }
  :global(:root) .stats {
    order: 3;
    grid-column: 10 / span 3;
    display: flex;
    flex-direction: column;
    gap: 0;
    padding: var(--space-2) 22px;
    border-radius: 0 var(--radius-xl) var(--radius-xl) 0;
    background: color-mix(in srgb, var(--bg-band) 55%, var(--bg-header));
  }
  :global(:root) .tile {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    column-gap: var(--space-2);
    row-gap: 2px;
    padding: 14px 0;
    border: none;
    background: transparent;
    box-shadow: inset 0 -1px 0 var(--border-band);
  }
  :global(:root) .tile:last-child {
    box-shadow: none;
  }
  :global(:root) .tile > * {
    grid-column: 1 / -1;
  }
  :global(:root) .label {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-regular);
    text-transform: none;
    letter-spacing: 0;
  }
  :global(:root) .value {
    color: var(--text-on-band);
    font-size: var(--text-24);
    font-weight: var(--weight-regular);
  }
  :global(:root) .tile .value {
    grid-column: 1;
    grid-row: 2;
  }
  :global(:root) .tile .dots {
    grid-column: 2;
    grid-row: 2;
    margin: 0;
  }
  :global(:root) .hint {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
  }
  :global(:root) .dots i {
    width: 10px;
    height: 10px;
    border-radius: 2px;
    background: var(--text-on-band-muted);
    box-shadow: none;
  }
  :global(:root) .dots i.ok {
    background: var(--up);
  }
  :global(:root) .dots i.warn {
    background: var(--channel-2);
  }
  :global(:root) .dots i.bad {
    background: var(--down);
  }
  :global(:root) .split {
    height: 4px;
    margin-top: var(--space-3);
    border-radius: var(--radius-pill);
    background: var(--bg-band-raised);
    overflow: hidden;
  }
  :global(:root) .split i {
    border-radius: var(--radius-pill);
    background: var(--text-on-band-accent);
  }
  :global(:root) .split i.warn {
    background: color-mix(in srgb, var(--text-on-band-accent) 70%, var(--bg-band));
  }
  :global(:root) .split i.bad {
    background: var(--down);
  }
  :global(:root) .perf-bar h3 {
    color: var(--text-on-band-accent);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    letter-spacing: 0;
  }
  :global(:root) .env {
    width: auto;
    min-width: 150px;
  }
  :global(:root) .date {
    width: 130px;
  }
  :global(:root) .perf-figs {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2) 36px;
    margin-top: var(--space-2);
  }
  :global(:root) .fig .value {
    font-size: var(--text-20, 20px);
  }
  :global(:root) .fig:first-child .value {
    font-size: var(--text-40);
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
  }
  :global(:root) .pos {
    color: var(--up);
  }
  :global(:root) .neg {
    color: var(--down);
  }
  :global(:root) .curve {
    height: auto;
  }
  /* The rescale button joins the figures' row, on the right. */
  :global(:root) .curve :global(.head) {
    justify-content: flex-end;
    margin: -40px 0 var(--space-2);
  }
  :global(:root) .curve :global(.fit) {
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 8px;
    background: var(--bg-band-raised);
    color: var(--text-on-band);
  }

  /* The four widgets. */
  :global(:root) .panel {
    grid-column: span 3;
    display: flex;
    flex-direction: column;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    overflow: hidden;
  }
  :global(:root) .attention {
    order: 4;
  }
  :global(:root) .upcoming {
    order: 5;
  }
  :global(:root) .ranking {
    order: 6;
  }
  :global(:root) .exposure {
    order: 7;
  }
  :global(:root) .panel h3 {
    flex-wrap: wrap;
    min-height: 46px;
    padding: 0 var(--space-4);
    border: none;
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
    text-transform: none;
  }
  :global(:root) .panel h3 > :global(svg) {
    color: var(--text-primary);
  }
  :global(:root) .attention h3 > :global(svg) {
    color: var(--down);
  }
  :global(:root) .panel h3 .n {
    margin-left: auto;
    padding: 0 6px;
    border-radius: 5px;
    background: var(--down-bg);
    color: var(--down);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
  }
  :global(:root) .panel ul,
  :global(:root) .rank {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: 0 var(--space-2) var(--space-2);
  }
  :global(:root) .panel li {
    min-height: 38px;
    padding: var(--space-1) 10px;
    border: none;
    border-radius: 8px;
    background: var(--bg-subtle);
    font-size: var(--text-13);
  }
  :global(:root) .panel a {
    font-weight: var(--weight-semibold);
  }
  :global(:root) .why {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .upcoming .why {
    flex: 1;
    font-family: var(--font-mono);
    font-size: var(--text-11);
  }
  :global(:root) .why.bad {
    color: var(--down);
  }
  :global(:root) .why.warn {
    color: var(--warn);
  }
  :global(:root) .tag {
    padding: 0 6px;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-size: var(--text-11);
    line-height: 19px;
  }
  :global(:root) .when {
    flex: none;
    white-space: nowrap;
    padding: 0 6px;
    border-radius: 5px;
    background: var(--channel-1-bg);
    color: var(--channel-1-fg);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
  }
  :global(:root) .dot.ok {
    background: var(--up);
  }
  :global(:root) .dot.warn {
    background: var(--channel-2);
  }
  :global(:root) .dot.bad {
    background: var(--down);
  }
  :global(:root) .calm {
    margin: 0 var(--space-2) var(--space-2);
    padding: var(--space-3) 10px;
    border-radius: 8px;
    background: var(--bg-subtle);
    color: var(--text-muted);
    font-size: 12.5px;
  }
  /* The exposure hint is a tooltip on an info icon: the title stays on the other cards' axis. */
  :global(:root) .hint-i {
    display: inline-flex;
    margin-left: auto;
    color: var(--text-muted);
    cursor: help;
  }
  :global(:root) .periods,
  :global(:root) .chips {
    gap: 2px;
    padding: 2px;
    border-radius: 9px;
    background: var(--bg-sunken);
  }
  :global(:root) .periods button,
  :global(:root) .chips button {
    height: 26px;
    padding: 0 10px;
    border: none;
    border-radius: 7px;
    color: var(--text-secondary);
    font-size: 12.5px;
    font-weight: var(--weight-regular);
  }
  :global(:root) .periods button:hover,
  :global(:root) .chips button:hover {
    background: transparent;
    color: var(--text-primary);
  }
  :global(:root) .periods button.on,
  :global(:root) .chips button.on {
    background: var(--bg-surface);
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .chips button {
    gap: 5px;
  }
  :global(:root) .chips .n {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .bar {
    border-radius: var(--radius-pill);
    background: var(--bg-sunken);
  }
  :global(:root) .bar i.up {
    background: var(--up);
  }
  :global(:root) .bar i.down {
    background: var(--down);
  }

  /* The bots table: one widget, the filter row as its header. */
  :global(:root) .filters {
    order: 8;
    gap: var(--space-2) var(--space-3);
    min-height: 62px;
    margin-bottom: calc(-1 * var(--space-3));
    padding: var(--space-2) var(--space-4);
    border: none;
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    background: var(--bg-surface);
    /* Above the table so the account menu opens over it; the ring sits on a pseudo-element
       clipped at the bottom, so the menu itself is never clipped. */
    position: relative;
    z-index: 2;
  }
  :global(:root) .filters::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    box-shadow: var(--ring-surface);
    clip-path: inset(-2px -2px 0 -2px);
    pointer-events: none;
  }
  :global(:root) .filters-title {
    display: block;
    margin: 0 var(--space-2) 0 0;
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
  }
  :global(:root) .account {
    width: 180px;
    min-width: 0;
  }
  :global(:root) .count {
    font-size: var(--text-12);
    color: var(--text-muted);
    word-spacing: 4px;
  }
  :global(:root) .table,
  :global(:root) .nomatch {
    order: 9;
    border: none;
    border-radius: 0 0 var(--radius-lg) var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    clip-path: inset(0 -2px -2px -2px);
    overflow: hidden;
  }
  :global(:root) .cards {
    order: 9;
  }
  :global(:root) .table :global(thead th),
  :global(:root) .table :global(tbody td) {
    padding: 0 var(--space-3);
  }
  :global(:root) .table :global(thead th:first-child),
  :global(:root) .table :global(tbody td:first-child) {
    padding-left: var(--space-4);
  }
  :global(:root) .table :global(thead th:last-child),
  :global(:root) .table :global(tbody td:last-child) {
    padding-right: var(--space-4);
  }
  @media (max-width: 1100px) {
    :global(:root) .panel {
      grid-column: span 6;
    }
  }
  @media (max-width: 767px) {
    :global(:root) .page {
      padding: var(--space-3) var(--space-3) calc(72px + env(safe-area-inset-bottom));
    }
    :global(:root) .perf,
    :global(:root) .stats,
    :global(:root) .panel {
      grid-column: 1 / -1;
    }
    :global(:root) .perf {
      margin: 0 0 calc(-1 * var(--space-3));
      border-radius: var(--radius-xl) var(--radius-xl) 0 0;
    }
    :global(:root) .stats {
      border-radius: 0 0 var(--radius-xl) var(--radius-xl);
    }
    :global(:root) .filters {
      margin-bottom: 0;
      border-radius: var(--radius-lg);
    }
    :global(:root) .filters::before {
      clip-path: none;
    }
  }
</style>
