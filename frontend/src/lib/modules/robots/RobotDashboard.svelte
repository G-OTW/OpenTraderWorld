<script>
  // A robot's page: its state always in sight (status dot, environment, guard badge, next tick,
  // last sync), then eight tabs. Every figure is the server's (`GET /api/robots/{id}/dashboard`,
  // its `robot` block counts the robot's own size); the live hub moves the marks between two
  // reads. A refusal is shown as the server said it.
  import { onMount, untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import RobotChart from './RobotChart.svelte';
  import DataGaps from '$lib/modules/backtest/DataGaps.svelte';
  import Execution from './Execution.svelte';
  import Positions from './Positions.svelte';
  import Pending from './Pending.svelte';
  import GuardTimeline from './GuardTimeline.svelte';
  import RobotBadges from './RobotBadges.svelte';
  import { onBroker } from './execution.js';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Table from '$lib/ui/Table.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import EquityChart from '$lib/modules/journal/EquityChart.svelte';
  import CalendarView from '$lib/modules/journal/CalendarView.svelte';
  import TradeStats from '$lib/analysis/TradeStats.svelte';
  import TradeCurve from '$lib/analysis/TradeCurve.svelte';
  import { stats as closedTradeStats } from '$lib/analysis/trades.js';
  import Scatter3DPanel from '$lib/modules/journal/Scatter3DPanel.svelte';
  import StreaksPanel from '$lib/modules/journal/StreaksPanel.svelte';
  import { toAnalysisTrades, toPlotPoints, PLOT_METRICS } from '$lib/modules/backtest/api.js';
  import { robotsApi } from './api.js';
  import { finite, projectBook, sessionState } from './dashboard.js';
  import { age, countdown } from './fleet.js';
  import { t, intlLocale } from '$lib/i18n';
  import { liveStream } from '$lib/live/stream.js';
  import InsightsButton from '$lib/insights/InsightsButton.svelte';
  import './bots-v2.css';
  import { fmtMoney } from '$lib/modules/journal/api.js';

  let { sessionId, onedit = () => {}, onchanged = () => {} } = $props();
  const prefix = 'robots.dashboard.';
  const label = (key, params) => $t(prefix + key, params);
  const num = (value, digits = 2) => (finite(value) ? value.toLocaleString(undefined, { maximumFractionDigits: digits, minimumFractionDigits: digits }) : '-');
  const signed = (value) => (finite(value) ? `${value > 0 ? '+' : ''}${num(value)}` : '-');
  const when = (value) => (value && Number.isFinite(Date.parse(value)) ? new Date(value).toLocaleString() : '-');
  const historyColumns = $derived([
    { key: 'instrument', label: label('instrument') },
    { key: 'side', label: label('side') },
    { key: 'quantity', label: label('quantity'), numeric: true },
    { key: 'entry', label: label('entry'), numeric: true },
    { key: 'exit', label: label('exit'), numeric: true },
    { key: 'realized', label: label('realized'), numeric: true },
    { key: 'fees', label: label('fees'), numeric: true },
    { key: 'closed', label: label('closed'), align: 'right' }
  ]);

  const TABS = ['overview', 'positions', 'pending', 'trades', 'stats', 'guards', 'log', 'settings'];
  const start = typeof location === 'undefined' ? null : new URLSearchParams(location.search).get('tab');
  let tab = $state(TABS.includes(start) ? start : 'overview');
  let tradesView = $state('stats');
  let data = $state(null);
  let quotes = $state({});
  let feedStates = $state({});
  let error = $state('');
  let actionError = $state('');
  let busy = $state('');
  let refreshing = $state(false);
  let now = $state(Date.now());
  let visible = $state(true);
  let streamEpoch = $state(0);
  let chartAssetId = $state('');
  let page = $state(0);
  let deleteOpen = $state(false);
  let refreezeOpen = $state(false);
  let controller;
  let alive = true;
  let inFlight = null;

  const session = $derived(data?.session);
  const robot = $derived(data?.robot);
  const book = $derived(projectBook(data, quotes));
  const state = $derived(busy === 'run' ? 'running' : sessionState(session));
  const instruments = $derived(data?.instruments ?? []);
  const streamKey = $derived(JSON.stringify(instruments.filter((i) => i.stream).map((i) => ({
    id: i.id, provider: i.provider, asset_type: i.asset_type, ticker: i.ticker,
    timeframe: i.stream_timeframe, connector_id: i.connector_id
  }))));
  // Live marks by ticker, for the robot's positions.
  const tickerQuotes = $derived(Object.fromEntries(instruments.filter((i) => quotes[i.id]).map((i) => [i.ticker, quotes[i.id]])));
  const multiplier = $derived(finite(session?.settings?.instrument?.multiplier) && session.settings.instrument.multiplier > 0 ? session.settings.instrument.multiplier : 1);
  // Unrealized on the live marks where the hub streams, the stored ones elsewhere.
  const unrealized = $derived.by(() => {
    const list = robot?.positions ?? [];
    if (!list.length) return 0;
    let sum = 0;
    for (const p of list) {
      const live = tickerQuotes[p.ticker];
      const sign = p.direction === 'short' ? -1 : 1;
      const u = live && finite(p.avg_price) ? (live.price - p.avg_price) * p.qty * multiplier * sign : p.unrealized;
      if (!finite(u)) return null;
      sum += u;
    }
    return sum;
  });
  const equity = $derived(finite(robot?.start_equity) && finite(robot?.realized) ? robot.start_equity + robot.realized + (unrealized ?? 0) : null);
  const badgeRobot = $derived(session && robot ? {
    status: session.status, running: session.running || busy === 'run', last_error: session.last_error,
    exec_state: session.exec_state, environment: robot.environment, armed: !!session.armed_at,
    guard: robot.guards?.badge, guard_holds: robot.guards?.holds
  } : null);
  const next = $derived(countdown(session?.next_run_at, now));
  const synced = $derived(age(onBroker(session) ? session?.exec_synced_at : session?.last_run_at, now));
  const analysisTrades = $derived(toAnalysisTrades(book.closed));
  const closedStats = $derived(closedTradeStats(analysisTrades));
  const plotPoints = $derived(toPlotPoints(book.closed));
  const signals = $derived((session?.settings?.kind ?? 'signals') === 'signals');
  const pages = $derived(Math.max(1, Math.ceil(book.closed.length / 25)));
  const history = $derived([...book.closed].reverse().slice(Math.min(page, pages - 1) * 25, (Math.min(page, pages - 1) + 1) * 25));
  const currency = $derived(robot?.capital?.currency || '');
  const tabs = $derived(TABS.map((id) => ({
    id,
    label: label(`tab.${id}`),
    count: id === 'positions' ? (robot?.positions?.length ?? 0) : id === 'pending' ? (robot?.pending?.length ?? 0) : id === 'trades' ? book.closed.length : null
  })));
  const stats = $derived(robot?.stats ?? {});
  // Design V2 helpers: the real minus sign, the up/down class of a figure, the curve's span.
  const minus = (text) => String(text).replace(/^-/, '\u2212');
  const dir = (value) => (!finite(value) || value === 0 ? '' : value > 0 ? 'up' : 'down');
  const curveSpan = $derived.by(() => {
    const c = robot?.curve ?? [];
    if (c.length < 2) return '';
    const d = (v) => new Date(v).toLocaleDateString($intlLocale, { month: 'short', day: 'numeric' });
    return `${d(c[0].at)} \u2192 ${d(c[c.length - 1].at)}`;
  });
  // Log: events grouped by day (newest first, as served), the P&L an event carries.
  const logDays = $derived.by(() => {
    const out = [];
    for (const event of data?.events ?? []) {
      const at = Date.parse(event.at ?? '');
      const day = Number.isFinite(at) ? new Date(at).toLocaleDateString() : '-';
      if (!out.length || out[out.length - 1].day !== day) out.push({ day, events: [] });
      out[out.length - 1].events.push(event);
    }
    return out;
  });
  const eventPnl = (event) => [event.payload?.pnl, event.payload?.trade?.pnl, event.payload?.trades?.[0]?.pnl].find(finite) ?? null;
  const timeOf = (value) => (value && Number.isFinite(Date.parse(value)) ? new Date(value).toLocaleTimeString() : '-');
  const eventIcon = (kind) => (kind === 'error' || kind === 'refused' ? 'alert-triangle' : kind === 'close' ? 'check-circle' : kind === 'open' ? 'arrow-right' : kind === 'guard' ? 'shield' : 'zap');
  const bucketMax = (list) => Math.max(1e-9, ...list.map((b) => Math.abs(b.net ?? 0)));
  const bucketTip = (b, name) => `${name}\n${$t('journal.analytics.chart.tipTrades', { count: b.trades })}\n${$t('journal.analytics.chart.tipNet', { net: fmtMoney(b.net, currency || 'USD') })}\n${$t('journal.analytics.chart.tipAvg', { avg: fmtMoney(b.avg, currency || 'USD') })}`;

  async function refresh() {
    if (inFlight) return inFlight;
    refreshing = true;
    controller = new AbortController();
    inFlight = (async () => {
      try {
        const next = await robotsApi.dashboard(sessionId, controller.signal);
        if (!alive) return;
        data = next;
        error = '';
      } catch (e) {
        if (alive && e.name !== 'AbortError') error = e.message;
      } finally {
        if (alive) refreshing = false;
        inFlight = null;
      }
    })();
    return inFlight;
  }

  onMount(() => {
    visible = !document.hidden;
    refresh();
    const clock = setInterval(() => (now = Date.now()), 1000);
    const timer = setInterval(() => { if (!document.hidden && !busy) refresh(); }, 5000);
    const visibility = () => { visible = !document.hidden; if (visible) refresh(); };
    document.addEventListener('visibilitychange', visibility);
    return () => {
      alive = false;
      controller?.abort();
      clearInterval(clock);
      clearInterval(timer);
      document.removeEventListener('visibilitychange', visibility);
    };
  });

  // One multiplexed stream for the whole book; reconnect only when its instruments change.
  $effect(() => {
    streamEpoch;
    const items = JSON.parse(streamKey);
    if (!visible || !items.length) return;
    untrack(() => { feedStates = Object.fromEntries(items.map((i) => [i.id, { state: 'connecting' }])); });
    const sources = [];
    for (let offset = 0; offset < items.length; offset += 12) {
      const batch = items.slice(offset, offset + 12);
      const stopped = new Set();
      const receive = (payload, event) => {
        try {
          const item = batch[payload?.i];
          if (!item) return;
          if (event.type === 'status') {
            feedStates = { ...feedStates, [item.id]: payload };
            if (payload.state === 'stopped') stopped.add(item.id);
            if (stopped.size === batch.length) source?.close();
          } else if (finite(payload.c)) {
            quotes = { ...quotes, [item.id]: { price: payload.c, at: new Date(Date.now() - Math.max(0, payload.lag_ms ?? 0)).toISOString(), source: 'live' } };
          }
        } catch { /* A malformed stream frame must not break the dashboard. */ }
      };
      // Supervised: reopened with backoff when dropped, refused or silent (lib/live/stream.js).
      const source = liveStream({
        url: () => robotsApi.streamsUrl(batch),
        events: { snapshot: receive, bar: receive, status: receive },
        onstate: (st) => {
          if (st !== 'reconnecting') return;
          const message = $t('histviz.live.serverLostShort');
          const retrying = batch.filter((i) => !stopped.has(i.id)).map((i) => [i.id, { state: 'retrying', message }]);
          feedStates = { ...feedStates, ...Object.fromEntries(retrying) };
        }
      });
      sources.push(source);
    }
    return () => sources.forEach((source) => source.close());
  });

  function quoteFor(instrument) {
    return quotes[instrument.id] ?? { price: instrument.price, at: instrument.price_at, source: 'stored' };
  }
  export function reload() { return refreshNow(); }
  function refreshNow() {
    streamEpoch += 1;
    return refresh();
  }
  function quoteState(instrument) {
    const quote = quoteFor(instrument);
    if (!finite(quote.price)) return 'unavailable';
    if (quote.source !== 'live') return 'stored';
    if (!visible || now - Date.parse(quote.at) > 90000) return 'stale';
    return feedStates[instrument.id]?.state === 'live' ? 'live' : 'stale';
  }
  async function act(kind) {
    if (busy) return;
    busy = kind;
    actionError = '';
    try {
      await inFlight;
      if (kind === 'run') {
        const result = await robotsApi.runNow(sessionId);
        if (result.error) throw new Error(result.error);
      } else if (kind === 'toggle') {
        await robotsApi.setStatus(sessionId, session.status === 'active' ? 'paused' : 'active');
      } else if (kind === 'resume') {
        await robotsApi.resume(sessionId);
      } else if (kind === 'refreeze') {
        await robotsApi.refreeze(sessionId);
      } else if (kind === 'delete') {
        await robotsApi.remove(sessionId);
        goto('/robots');
        return;
      }
      await refresh();
      onchanged();
    } catch (e) { if (alive) actionError = e.message; }
    finally { if (alive) busy = ''; }
  }
</script>

<div class="dashboard" data-paper-dashboard data-robot-dashboard>
  <nav class="page-bar" aria-label={$t('robots.title')}><a class="back btn sm" href="/robots"><Icon name="arrow-left" size={14} />{label('back')}</a><span>{$t('robots.title')}</span>{#if session}<span class="crumb-sep" aria-hidden="true">/</span><span class="crumb-current" aria-current="page">{session.name}</span>{/if}</nav>
  {#if error}
    <div class="notice error" role="alert"><Icon name="alert-triangle" /> <span>{label(data ? 'refreshFailed' : 'loadFailed')} {error}</span><Button size="sm" onclick={refreshNow} loading={refreshing}>{label('retry')}</Button></div>
  {/if}
  {#if !data}
    <div class="loading" aria-live="polite"><Icon name="bot" size={28} /><p>{label(error ? 'loadFailed' : 'loading')}</p></div>
  {:else}
    <!-- Identity band: the dark band holding the identity and, on Overview, the live strip. -->
    <div class="bband otw-scope-dark" class:compact={tab !== 'overview'}>
    <header class="hero">
      <div class="identity">
        <div class="eyebrow">
          {#if onBroker(session)}<Icon name="briefcase" size={12} /> <span class="broker-eyebrow">{label('onBroker', { account: session.execution?.account ?? '' })}</span>{:else}<Icon name="flask" size={12} /> {label('paperOnly')}{/if}
          {#if robot?.strategy?.name}<span class="sep">·</span> {robot.strategy.name}{#if robot.strategy.version !== null && robot.strategy.version !== undefined} <span class="ver">v{robot.strategy.version}</span>{/if}{/if}
        </div>
        <!-- Title and state on one line: the badges read as part of the name, not a row of their own. -->
        <div class="title-row">
          <h2>{session.name}</h2>
          {#if badgeRobot}<RobotBadges robot={badgeRobot} chip />{/if}
        </div>
        <div class="status-line"><span>{label(`stateHint.${state}`)}</span></div>
      </div>
      <div class="controls">
        <div class="buttons">
          <InsightsButton source={{ kind: 'paper', session: session.id }} size="sm" />
          <Button size="sm" icon="refresh-cw" disabled={!!busy || session.running} loading={busy === 'run'} onclick={() => act('run')}>{$t('robots.runNow')}</Button>
          <Button size="sm" icon={session.status === 'active' ? 'stop' : 'play'} variant={session.status === 'active' ? 'danger' : 'primary'} disabled={!!busy || session.running} loading={busy === 'toggle'} onclick={() => act('toggle')}>{label(session.status === 'active' ? 'stop' : 'start')}</Button>
        </div>
        <small>{label('stopHint')}</small>
      </div>
    </header>
    <div class="timing">
      <span><Icon name="clock" size={12} /> {label('next')} <b data-next-tick class:none={!next}>{next ? (next === 'due' ? $t('robots.due') : $t('robots.fleet.nextIn', { in: next })) : '-'}</b></span>
      <span>{label('last')} <b>{when(session.last_run_at)}</b></span>
      <span>{$t('robots.fleet.synced')} <b>{synced ?? '-'}</b></span>
      <span class="sync"><span class="dot" class:healthy={!error}></span>{label(error ? 'disconnected' : 'autoRefresh')}</span>
      <button class="icon-button" disabled={refreshing || !!busy} onclick={refreshNow} aria-label={label('refresh')} title={label('refresh')}><Icon name="refresh-cw" size={12} /></button>
    </div>
    </div>
    {#if actionError || session.last_error}<div class="notice error" role="alert"><Icon name="alert-triangle" /><span>{actionError || session.last_error}</span></div>{/if}
    {#if robot?.guards?.holds}<div class="notice warn" role="status"><Icon name="shield" size={14} /><span>{robot.guards.holds}</span><Button size="sm" loading={busy === 'resume'} onclick={() => act('resume')}>{$t('robots.guard.resume')}</Button></div>{/if}
    <DataGaps gaps={session.stats?.data_gaps ?? []} excluded={session.stats?.excluded_trades ?? []} />

    <Tabs {tabs} bind:value={tab} ariaLabel={session.name} variant="seg" />

    {#if tab === 'overview'}
        <!-- KPI band: one surface, cells split by hairlines; figures signed and toned. -->
        <section class="bkpis" aria-label={label('tab.overview')}>
          <div class="bkpi"><p class="bkpi-label">{$t('robots.fleet.equity')}</p><div class="bkpi-value">{minus(num(equity))}</div><div class="bkpi-sub">{currency}</div></div>
          <div class="bkpi"><p class="bkpi-label">{label('realized')}</p><div class="bkpi-value {dir(robot?.realized)}">{minus(signed(robot?.realized))}</div><div class="bkpi-sub">{label('closedCount', { n: stats.trades ?? 0 })}</div></div>
          <div class="bkpi"><p class="bkpi-label">{label('unrealized')}</p><div class="bkpi-value {dir(unrealized)}">{minus(signed(unrealized))}</div><div class="bkpi-sub">{label('positionCount', { n: robot?.positions?.length ?? 0 })}</div></div>
          <div class="bkpi"><p class="bkpi-label">{$t('robots.fleet.today')}</p><div class="bkpi-value {dir(robot?.today?.realized)}" class:none={!finite(robot?.today?.realized)}>{minus(signed(robot?.today?.realized))}</div><div class="bkpi-sub">{$t('robots.fleet.ordersToday', { n: robot?.today?.orders_sent ?? 0 })}</div></div>
          <div class="bkpi"><p class="bkpi-label">{label('winRate')}</p><div class="bkpi-value">{finite(stats.win_rate) ? `${num(stats.win_rate, 1)}%` : '-'}</div><div class="bkpi-sub">{label('closedOnly')}</div></div>
          <div class="bkpi"><p class="bkpi-label">{$t('robots.stats.profitFactor')}</p><div class="bkpi-value" class:down={finite(stats.profit_factor) && stats.profit_factor < 1} class:up={finite(stats.profit_factor) && stats.profit_factor > 1}>{num(stats.profit_factor)}</div></div>
          <div class="bkpi"><p class="bkpi-label">{$t('robots.stats.maxDrawdown')}</p><div class="bkpi-value" class:down={finite(stats.max_drawdown_pct) && stats.max_drawdown_pct > 0}>{finite(stats.max_drawdown_pct) ? `${num(stats.max_drawdown_pct, 1)}%` : '-'}</div><div class="bkpi-sub mono">{num(stats.max_drawdown)}</div></div>
          <div class="bkpi"><p class="bkpi-label">{$t('robots.stats.expectancy')}</p><div class="bkpi-value {dir(stats.expectancy)}">{minus(signed(stats.expectancy))}</div><div class="bkpi-sub">{label('fees')} <span class="mono">{num(stats.fees)}</span></div></div>
        </section>
      {#if onBroker(session)}<Execution {sessionId} onchanged={refresh} />{/if}
      <div class="overview">
        <section class="panel performance">
          <EquityChart points={robot?.curve ?? []} currency={currency || 'USD'} header={equityHead} />
        </section>
        <section class="panel markets">
          <div class="section-head"><div><h3>{label('prices')}</h3><p>{label('pricesHint')}</p></div><Icon name="radio" size={17} /></div>
          <div class="market-list">
            {#each instruments as instrument (instrument.id)}
              {@const quote = quoteFor(instrument)}
              {@const status = quoteState(instrument)}
              <div class="market">
                <div><b>{instrument.ticker}</b><small>{instrument.provider} · {instrument.timeframe}</small></div>
                <div class="price"><b class="figure">{num(quote.price, 4)}</b><small class:positive={status === 'live'} title={feedStates[instrument.id]?.message ?? ''}>{label(`quote.${status}`)}</small></div>
                <time title={when(quote.at)}>{when(quote.at)}</time>
                {#if feedStates[instrument.id]?.message}<small class="feed-error">{feedStates[instrument.id].message}</small>{/if}
              </div>
            {:else}<div class="no-prices"><span>{label('noPrices')}</span></div>{/each}
          </div>
        </section>
      </div>
      <div class="overview two">
        <section class="panel pad">
          <h3>{$t('robots.breakdown.instrument')}</h3>
          {@render hbars(robot?.breakdown?.instrument ?? [], (b) => b.key)}
        </section>
        <section class="panel pad">
          <h3>{$t('robots.breakdown.direction')}</h3>
          {@render hbars(robot?.breakdown?.direction ?? [], (b) => label(b.key))}
        </section>
      </div>
      <section class="panel pad cal-slot">
        <CalendarView days={robot?.calendar ?? []} monthKey="otw.robots.calendar.month.v1" displayCurrency={currency || 'USD'} />
      </section>
      <!-- No frame here: RobotChart draws its own, a second one would be a border inside a border. -->
      <section class="chart-slot">
        <RobotChart {session} {instruments} {book} bind:assetId={chartAssetId} />
      </section>
    {:else if tab === 'positions'}
      <section class="panel btable fixed-cols"><Positions positions={robot?.positions ?? []} quotes={tickerQuotes} {multiplier} /></section>
    {:else if tab === 'pending'}
      <section class="panel btable fixed-cols"><Pending pending={robot?.pending ?? []} /></section>
    {:else if tab === 'stats'}
      <div class="sub" role="group" aria-label={label('tab.stats')}>
        {#each ['stats', 'perf', ...(signals ? ['scatter3d', 'streaks3d'] : [])] as v (v)}
          <button class:on={tradesView === v} aria-pressed={tradesView === v} onclick={() => (tradesView = v)}>{$t(`robots.tradesView.${v}`)}</button>
        {/each}
      </div>
      {#if !analysisTrades.length}
        <EmptyState icon="history" title={label('noHistory')} description={label('noHistoryHint')} compact />
      {:else if tradesView === 'stats'}
        <section class="panel analytics"><TradeStats s={closedStats} trades={analysisTrades} /></section>
      {:else if tradesView === 'perf'}
        <section class="panel analytics curve-box"><TradeCurve trades={analysisTrades} /></section>
      {:else if tradesView === 'scatter3d'}
        <Scatter3DPanel points={plotPoints} {currency} metricIds={PLOT_METRICS}
          colorModes={instruments.length > 1 ? ['result', 'side', 'ticker'] : ['result', 'side']}
          storageKey="otw.robots.scatter3d.v1" />
      {:else if tradesView === 'streaks3d'}
        <StreaksPanel points={plotPoints} {currency} units={['money']} storageKey="otw.robots.streaks3d.v1" />
      {/if}
    {:else if tab === 'trades'}
      <section class="panel book">
        <div class="book-head"><span class="bw-title">{label('history')}</span><span class="bw-meta mono">{label('closedCount', { n: book.closed.length })}</span></div>
        {#if history.length}
          <!-- Scrollable tables must remain keyboard accessible. -->
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <div class="table-scroll btable" tabindex="0" role="region" aria-label={label('history')}>
            <Table columns={historyColumns} rows={history}>
              {#snippet cell(trade, col)}
                {#if col.key === 'instrument'}<b>{trade.ticker}</b>{#if trade.exit_reason} <span class="bchip reason" class:warn={trade.exit_reason === 'closed_outside'}>{trade.exit_reason}</span>{/if}
                {:else if col.key === 'side'}<span class="side {trade.direction}" aria-hidden="true">{trade.direction === 'short' ? '\u25bc' : '\u25b2'}</span>{label(trade.direction)}
                {:else if col.key === 'quantity'}{num(trade.qty, 4)}{#if trade.scale && trade.scale !== '1'}<small>x{trade.scale}</small>{/if}
                {:else if col.key === 'entry'}{num(trade.entry_price, 4)}
                {:else if col.key === 'exit'}{num(trade.exit_price, 4)}
                {:else if col.key === 'realized'}<span class="bchip {dir(trade.pnl)}">{minus(signed(trade.pnl))}</span>
                {:else if col.key === 'fees'}<span class:zero={!trade.fees}>{num(trade.fees)}</span>
                {:else}<span class="mono">{when(trade.exit_ts)}</span>{/if}
              {/snippet}
            </Table>
          </div>
          <div class="pagination"><Button size="sm" disabled={page === 0} onclick={() => page--}>{label('previous')}</Button><span>{label('page', { n: Math.min(page + 1, pages), total: pages })}</span><Button size="sm" disabled={page >= pages - 1} onclick={() => page++}>{label('nextPage')}</Button></div>
        {:else}<EmptyState icon="history" title={label('noHistory')} description={label('noHistoryHint')} compact />{/if}
        {#if book.skipped.length}
          <div class="skipped">
            <h4>{$t('robots.notTaken', { n: book.skipped.length })}</h4>
            {#each book.skipped.slice(-10).reverse() as s, i (i)}<p><b>{s.ticker}</b> {label(s.direction)} {when(s.entry_ts)}: {s.note}</p>{/each}
          </div>
        {/if}
      </section>
    {:else if tab === 'guards'}
      <section class="panel guards-slot"><GuardTimeline guards={robot?.guards} busy={busy === 'resume'} onresume={() => act('resume')} /></section>
    {:else if tab === 'log'}
      <section class="panel log">
        <div class="log-head"><span class="bw-title">{label('tab.log')}</span><span class="bw-meta">{session.name}</span></div>
          <div class="log-days">
            {#each logDays as group (group.day)}
              <div class="log-day mono">{group.day}</div>
              {#each group.events as event (event.id)}
                {@const pnl = eventPnl(event)}
                <article class="log-row" class:bad={event.kind === 'error' || event.kind === 'refused'}>
                  <span class="log-icon"><Icon name={eventIcon(event.kind)} size={15} /></span>
                  <div class="log-body">
                    <div class="log-title"><b>{event.title}</b>{#if pnl !== null}<span class="bchip {dir(pnl)}">PnL {minus(signed(pnl))}</span>{/if}</div>
                    {#if event.kind === 'refused'}<p class="reason" title={event.message}>{event.message}</p>{:else}<p>{event.message}</p>{/if}
                  </div>
                  <time class="mono" title={when(event.at)}>{timeOf(event.at)}</time>
                </article>
              {/each}
            {:else}<EmptyState icon="zap" title={label('noActivity')} compact />{/each}
          </div>
      </section>
    {:else}
        <!-- Settings: Configuration (key/value rows, capital as chips, Bot settings),
             Strategy version (refreeze), Danger zone (delete); the same actions and dialogs. -->
        <section class="panel set-card">
          <div class="set-head"><span class="bw-title">{label('configuration')}</span><Button icon="settings" disabled={!!busy} onclick={() => onedit(session, instruments.map((i) => i.ticker))}>{label('settings')}</Button></div>
          <dl class="set-rows">
            <div><dt>{$t('robots.wizard.step.strategy')}</dt><dd>{robot?.strategy?.name || $t('robots.wizard.fromRun')}{#if robot?.strategy?.version !== null && robot?.strategy?.version !== undefined} <span class="bchip">v{robot.strategy.version}</span>{/if}</dd></div>
            <div><dt>{$t('robots.wizard.step.account')}</dt><dd>{onBroker(session) ? $t('robots.exec.summaryBroker', { account: session.execution?.account ?? '' }) : $t('robots.exec.summarySimulate')}</dd></div>
            <div><dt>{$t('robots.wizard.step.schedule')}</dt><dd>{$t(`automator.sched.kind.${session.kind}`)}{#if session.kind === 'interval'} · {$t('robots.everyMinutes', { n: session.every_minutes ?? 0 })}{/if} · {session.timezone}</dd></div>
            <div><dt>{$t('robots.priority')}</dt><dd class="mono">{session.priority}</dd></div>
            <div><dt>{$t('robots.wizard.step.capital')}</dt><dd>{#if Object.keys(session.capital ?? {}).length}<span class="set-chips">{#each Object.entries(session.capital) as [k, v] (k)}<span class="bchip">{$t(`robots.capital.short.${k}`)} {v}</span>{/each}</span>{:else}{$t('robots.capital.noCap')}{/if}</dd></div>
            <div><dt>{$t('robots.wizard.step.guards')}</dt><dd>{#if robot?.guards?.described?.length}{robot.guards.described.join('; ')}{:else}{$t('robots.guard.none')}{/if}</dd></div>
          </dl>
        </section>
        <section class="panel set-card">
          <div class="set-head"><span class="bw-title">{label('strategyVersion')}</span></div>
          <div class="set-line"><p>{$t('robots.refreezeHint')}</p>{#if session.strategy_id}<Button icon="refresh-cw" disabled={!!busy} loading={busy === 'refreeze'} onclick={() => (refreezeOpen = true)}>{$t('robots.refreeze')}</Button>{/if}</div>
        </section>
        <section class="panel set-card danger-zone">
          <div class="set-head"><span class="bw-title">{label('dangerZone')}</span></div>
          <div class="set-line"><p>{label('dangerHint')}</p><span class="set-danger"><Button variant="danger" disabled={!!busy} onclick={() => (deleteOpen = true)}>{$t('robots.deleteTitle')}</Button></span></div>
        </section>
    {/if}
    <footer class="footnote bnote"><Icon name="info" size={13} /><span>{label(onBroker(session) ? 'valuationHintBroker' : 'valuationHint')}</span></footer>
  {/if}
</div>

{#snippet equityHead()}
  <div class="eq-head"><span class="bw-title">{$t('robots.fleet.equity')}</span><span class="bw-meta">{[currency, curveSpan].filter(Boolean).join(' \u00b7 ')}</span></div>
{/snippet}

<!-- P&L by bucket: one horizontal bar per bucket (length = net P&L, red for a loss), the
     trade count beside it, the net and average in the tooltip. -->
{#snippet hbars(list, name)}
  {@const shownBuckets = list.filter((b) => b.trades > 0)}
  {#if shownBuckets.length}
    {@const max = bucketMax(shownBuckets)}
    <ul class="hbars">
      {#each shownBuckets as b (b.key)}
        <li title={bucketTip(b, name(b))}>
          <span class="hb-name">{name(b)}</span>
          <span class="hb-track"><i class:up={b.net > 0} class:down={b.net < 0} style:width={`${Math.max(2, (Math.abs(b.net ?? 0) / max) * 100)}%`}></i></span>
          <span class="hb-n">{$t('journal.analytics.chart.tipTrades', { count: b.trades })}</span>
        </li>
      {/each}
    </ul>
  {:else}
    <EmptyState icon="bar-chart-2" description={label('noHistory')} compact />
  {/if}
{/snippet}

<ConfirmModal bind:open={deleteOpen} title={$t('robots.deleteTitle')} message={$t('robots.deleteConfirm', { name: session?.name ?? '' })} confirmLabel={$t('robots.deleteTitle')} cancelLabel={$t('common.cancel')} danger onconfirm={() => act('delete')} />
<ConfirmModal bind:open={refreezeOpen} title={$t('robots.refreeze')} message={$t('robots.refreezeConfirm')} confirmLabel={$t('robots.refreeze')} cancelLabel={$t('common.cancel')} onconfirm={() => act('refreeze')} />

<style>
  .dashboard { box-sizing: border-box; width: 100%; height: 100%; overflow-y: auto; padding: var(--space-6); display: flex; flex-direction: column; color: var(--text); font-size: var(--text-sm); min-width: 0; }
  .page-bar { display: flex; align-items: center; }
  .back { text-decoration: none; flex: none; }
  .dashboard > :global(*) { flex-shrink: 0; }

  /* Identity block: eyebrow, title with its state, one hint line. Controls on the right. */
  .hero { display: flex; justify-content: space-between; align-items: flex-start; }
  .identity { min-width: 0; display: flex; flex-direction: column; }
  .eyebrow { display: flex; align-items: center; flex-wrap: wrap; }
  .broker-eyebrow { font-weight: var(--fw-medium); }
  .ver { font-family: var(--mono); text-transform: none; letter-spacing: 0; }
  .title-row { display: flex; align-items: center; flex-wrap: wrap; min-width: 0; }
  h2 { line-height: var(--lh-tight); margin: 0; overflow-wrap: anywhere; }
  h3 { font-size: var(--fs-item-title); font-weight: var(--fw-medium); letter-spacing: 0.02em; margin: 0 0 var(--space-3); }
  h4 { font-weight: var(--fw-medium); margin: 0 0 var(--space-2); }
  .dot { display: inline-block; width: 6px; height: 6px; border-radius: 50%; background: currentColor; flex: none; }
  .healthy { color: var(--green); }
  .controls { display: flex; flex-direction: column; gap: var(--space-2); align-items: flex-end; flex: none; }
  .buttons { display: flex; flex-wrap: wrap; }
  small { display: block; color: var(--dim); font-size: var(--fs-desc); font-weight: var(--fw-normal); line-height: var(--lh-base); }
  .controls small { max-width: 370px; text-align: right; }

  /* One metadata strip: values mono. */
  .timing { display: flex; flex-wrap: wrap; align-items: center; border-block: var(--hairline) solid var(--border); }
  .timing > span { display: flex; align-items: center; gap: var(--space-2); }
  .timing b { font-family: var(--mono); font-weight: var(--fw-normal); text-transform: none; letter-spacing: 0; }
  .sync { margin-left: auto; }
  .icon-button { border: 0; cursor: pointer; display: inline-flex; padding: var(--space-1); }
  .icon-button:hover:not(:disabled) { color: var(--text); }

  .positive { color: var(--green); }
  .overview { display: grid; }

  /* `panel`, not `card`: the global .card layer would add its radius and shadow. */
  .panel { overflow: hidden; min-width: 0; }
  .chart-slot { min-height: 420px; min-width: 0; }

  .section-head { display: flex; justify-content: space-between; gap: var(--space-3); color: var(--dim); }
  .section-head h3 { margin: 0; color: var(--text); }
  .market-list { max-height: 274px; overflow-y: auto; }
  .market { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: var(--space-1) var(--space-3); min-height: var(--row-h); border-bottom: var(--hairline) solid var(--border); }
  .market:last-child { border: 0; }
  .market b { overflow-wrap: anywhere; }
  .market b.figure { font-family: var(--mono); }
  .price { text-align: right; font-variant-numeric: tabular-nums; }
  .market time { grid-column: 1 / -1; font-family: var(--mono); }
  .feed-error { grid-column: 1 / -1; color: var(--amber-text, var(--amber)); }

  /* View switch: borderless segments, the pressed one filled. */
  .sub { display: inline-flex; flex-wrap: wrap; align-self: flex-start; }
  .sub button { border: 0; background: transparent; font: inherit; cursor: pointer; }

  /* History table: Table.svelte inside a 440px scroll region. The region owns the scroll so the
     sticky header sticks to it; Table's own wrapper must not scroll. */
  .table-scroll { max-height: 440px; overflow: auto; }
  .table-scroll :global(.wrap) { overflow: visible; }
  .table-scroll small { font-size: var(--fs-metric-label); }
  .mono { font-family: var(--mono); }

  .no-prices { min-height: 155px; display: flex; flex-direction: column; gap: var(--space-2); justify-content: center; align-items: center; text-align: center; padding: var(--space-6); color: var(--dim); font-size: var(--fs-desc); }

  .analytics { padding: var(--space-4); }
  .curve-box { height: 460px; box-sizing: border-box; }
  .pagination { display: flex; justify-content: flex-end; align-items: center; }
  .pagination > span { font-family: var(--mono); }
  .skipped { padding: var(--space-3) var(--space-4); }
  .skipped p { margin: 0 0 var(--space-1); font-size: var(--fs-desc); color: var(--dim); overflow-wrap: anywhere; }
  .skipped b { font-weight: var(--fw-medium); color: var(--text); }

  /* Notices: a tint; the icon carries the meaning. */
  .notice { display: flex; align-items: center; gap: var(--space-2); padding: var(--space-3) var(--space-4); line-height: var(--lh-base); }
  .notice span { flex: 1; overflow-wrap: anywhere; }
  .notice > :global(svg) { flex: none; }
  .notice.warn { border-color: color-mix(in srgb, var(--amber) 45%, transparent); }

  /* ── Design V2: breadcrumb, identity band, live strip (BOTS.md §2.3). ── */
  :global(:root) .dashboard { gap: var(--space-3); }
  :global(:root) .page-bar { gap: var(--space-2); font-size: var(--text-13); color: var(--text-muted); }
  :global(:root) .back { height: 30px; }
  :global(:root) .crumb-sep { display: inline; color: var(--border); }
  :global(:root) .crumb-current { display: inline; color: var(--text-primary); font-weight: var(--weight-medium); overflow-wrap: anywhere; }
  :global(:root) .bband {
    display: block;
    padding: 20px 22px;
    border-radius: var(--radius-xl);
    background: var(--bg-band);
    box-shadow: var(--shadow-band);
    color: var(--text-on-band);
    /* On-band values for the shared names, as HeroBand does. */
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
    --focus-bg: color-mix(in srgb, var(--text-on-band-accent) 14%, var(--bg-band-raised));
  }
  :global(:root) .hero { gap: 20px; flex-wrap: wrap; }
  :global(:root) .identity { flex: 1 1 420px; gap: 0; }
  :global(:root) .eyebrow { gap: var(--space-2); color: var(--text-on-band-accent); font-size: var(--text-12); font-weight: var(--weight-medium); text-transform: none; letter-spacing: 0; }
  :global(:root) .broker-eyebrow { color: inherit; }
  :global(:root) .sep { color: var(--border-band); }
  :global(:root) .ver { color: var(--text-on-band); }
  :global(:root) .title-row { gap: 10px; margin-top: 6px; }
  :global(:root) h2 { font-size: var(--text-28); font-weight: var(--weight-semibold); letter-spacing: -0.025em; color: var(--text-on-band); }
  :global(:root) .status-line { margin-top: 6px; color: var(--text-on-band-muted); font-size: var(--text-13); }
  :global(:root) .controls small { color: var(--text-on-band-muted); font-size: var(--text-12); }
  :global(:root) .buttons { gap: 6px; }
  :global(:root) .timing {
    gap: var(--space-2) 22px;
    min-height: 0;
    margin-top: var(--space-4);
    padding: 14px 0 0;
    border: none;
    box-shadow: inset 0 1px 0 var(--border-band);
    color: var(--text-on-band-muted);
    font-size: 12.5px;
    text-transform: none;
    letter-spacing: 0;
  }
  :global(:root) .timing b { color: var(--text-on-band); font-size: 12.5px; }
  :global(:root) .timing b[data-next-tick]:not(.none) { padding: 0 6px; border-radius: 5px; background: var(--accent); color: var(--accent-fg); font-size: var(--text-11); font-weight: var(--weight-medium); line-height: 19px; }
  :global(:root) .timing .healthy { color: var(--text-on-band-accent); }
  :global(:root) .icon-button { width: 28px; height: 28px; justify-content: center; align-items: center; border-radius: 8px; background: var(--bg-band-raised); color: var(--text-on-band); }
  :global(:root) .icon-button:hover:not(:disabled) { background: color-mix(in srgb, var(--bg-band-raised) 80%, var(--text-on-band)); }
  /* Compact band off Overview: the live strip goes. */
  :global(:root) .bband.compact .timing { display: none; }
  :global(:root) button:focus-visible { outline: none; }
  /* Notices: a filled tint, radius 14, no hairline; the icon carries the hue. */
  :global(:root) .notice { border: none; border-radius: var(--radius-lg); background: var(--down-bg); color: var(--text-primary); font-size: var(--text-13); }
  :global(:root) .notice > :global(svg) { color: var(--down); }
  :global(:root) .notice.warn { background: var(--warn-bg); }
  :global(:root) .notice.warn > :global(svg) { color: var(--warn); }

  .hbars { list-style: none; margin: 0; padding: 0; }
  /* Live figures (mark, unrealized, age) change width every tick: fixed columns keep the table
     still, only the digits move. */
  .fixed-cols :global(table) { table-layout: fixed; min-width: 760px; }
  .fixed-cols :global(td) { overflow: hidden; text-overflow: ellipsis; }

  /* ── Design V2 settings (BOTS.md §3 Settings). ── */
  :global(:root) .set-head { display: flex; align-items: center; justify-content: space-between; gap: var(--space-3); min-height: 46px; padding: var(--space-1) var(--space-2) var(--space-1) var(--space-4); }
  :global(:root) .set-rows { margin: 0; }
  :global(:root) .set-rows > div { display: grid; grid-template-columns: 236px minmax(0, 1fr); align-items: center; gap: var(--space-4); min-height: 44px; padding: var(--space-1) var(--space-4); box-shadow: inset 0 1px 0 var(--border-subtle); }
  :global(:root) .set-rows dt { color: var(--text-secondary); font-size: var(--text-13); }
  :global(:root) .set-rows dd { margin: 0; font-size: var(--text-13); overflow-wrap: anywhere; }
  :global(:root) .set-chips { display: inline-flex; flex-wrap: wrap; gap: 6px; }
  :global(:root) .set-line { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-3); padding: var(--space-2) var(--space-4) var(--space-4); }
  :global(:root) .set-line p { margin: 0; color: var(--text-secondary); font-size: var(--text-12); }
  :global(:root) .danger-zone .bw-title { color: var(--down); }
  @media (max-width: 560px) {
    :global(:root) .set-rows > div { grid-template-columns: minmax(0, 1fr); gap: 2px; padding: var(--space-2) var(--space-4); }
    :global(:root) .hbars li { grid-template-columns: minmax(0, 1fr) auto; }
    :global(:root) .hb-track { grid-column: 1 / -1; grid-row: 2; }
  }
  :global(:root) .set-danger :global(.btn.danger) { border: none; background: var(--down-bg); color: var(--down); box-shadow: none; }

  /* ── Design V2 log (BOTS.md §3 Log): day groups, an icon tile per event, P&L chip, time. ── */
  :global(:root) .log-head { display: flex; align-items: center; gap: var(--space-2); min-height: 62px; padding: 0 var(--space-4); box-shadow: inset 0 -1px 0 var(--border-subtle); }
  :global(:root) .log-days { max-height: 720px; overflow: auto; }
  :global(:root) .log-day { padding: var(--space-3) var(--space-4) var(--space-2); background: var(--bg-subtle); box-shadow: inset 0 -1px 0 var(--border-subtle); color: var(--text-muted); font-size: var(--text-11); }
  :global(:root) .log-row { display: flex; align-items: flex-start; gap: var(--space-3); padding: 14px var(--space-4); box-shadow: inset 0 -1px 0 var(--border-subtle); }
  :global(:root) .log-icon { display: inline-flex; flex: none; align-items: center; justify-content: center; width: 28px; height: 28px; border-radius: 8px; background: var(--bg-sunken); color: var(--text-secondary); }
  :global(:root) .log-row.bad .log-icon { background: var(--down-bg); color: var(--down); }
  :global(:root) .log-body { flex: 1; min-width: 0; }
  :global(:root) .log-title { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
  :global(:root) .log-title b { font-size: var(--text-13); font-weight: var(--weight-semibold); }
  :global(:root) .log-body p { margin: 4px 0 0; color: var(--text-secondary); font-size: 12.5px; line-height: var(--lh-base); white-space: pre-wrap; overflow-wrap: anywhere; }
  :global(:root) .log-body p.reason { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; cursor: help; }
  :global(:root) .log-row time { flex: none; color: var(--text-secondary); font-size: var(--text-12); }
  :global(:root) .panel.guards-slot { border: none; background: transparent; box-shadow: none; overflow: visible; }

  /* ── Design V2 statistics (BOTS.md §3 Statistics): sub-tabs, KPI band, one widget per block. ── */
  :global(:root) .sub { gap: 2px; border: none; }
  :global(:root) .sub button { height: 28px; padding: 0 10px; border-radius: 8px; color: var(--text-secondary); font-size: var(--text-13); }
  :global(:root) .sub button:hover { color: var(--text-primary); }
  :global(:root) .sub button.on { background: var(--bg-surface); color: var(--text-primary); font-weight: var(--weight-semibold); box-shadow: var(--ring-surface); }
  :global(:root) .panel.analytics:not(.curve-box) { padding: 0; border: none; background: transparent; box-shadow: none; overflow: visible; }
  :global(:root) .analytics :global(.wrap) { gap: var(--space-3); padding: 0; }
  :global(:root) .analytics :global(.heads) { gap: 0; overflow: hidden; border-radius: var(--radius-lg); background: var(--bg-surface); box-shadow: var(--ring-surface); }
  :global(:root) .analytics :global(.head) { padding: var(--space-4); box-shadow: inset -1px 0 0 var(--border-subtle); }
  :global(:root) .analytics :global(.head:last-child) { box-shadow: none; }
  :global(:root) .analytics :global(.head .lbl) { margin-bottom: var(--space-2); color: var(--text-muted); font-size: var(--text-12); }
  :global(:root) .analytics :global(.head .val) { font-size: 30px; font-weight: var(--weight-medium); letter-spacing: -0.03em; }
  :global(:root) .analytics :global(.head .sub) { margin-top: var(--space-2); font-size: var(--text-12); }
  :global(:root) .analytics :global(.wrap > section),
  :global(:root) .analytics :global(.dist > section) { padding: 0 var(--space-4) var(--space-4); border-radius: var(--radius-lg); background: var(--bg-surface); box-shadow: var(--ring-surface); min-width: 0; }
  :global(:root) .analytics :global(h4) { display: flex; align-items: center; min-height: 46px; margin: 0; color: var(--text-primary); font-size: var(--text-14); font-weight: var(--weight-semibold); letter-spacing: -0.01em; }
  :global(:root) .analytics :global(.cells) { gap: var(--space-2); grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); }
  :global(:root) .analytics :global(.cell) { gap: 4px; padding: 14px; border: none; border-radius: 10px; background: var(--bg-subtle); }
  :global(:root) .analytics :global(.cell .lbl) { color: var(--text-muted); font-size: var(--text-12); }
  :global(:root) .analytics :global(.cell .val) { font-size: var(--text-16); font-weight: var(--weight-medium); }
  :global(:root) .analytics :global(.pl li) { min-height: 38px; padding: 0; border-bottom: none; box-shadow: inset 0 -1px 0 var(--border-subtle); }
  :global(:root) .analytics :global(.side-lbl) { flex-basis: 240px; color: var(--text-primary); font-size: var(--text-13); }
  :global(:root) .analytics :global(.half .fill) { height: 10px; border-radius: 2px; }
  :global(:root) .analytics :global(.half.win .fill) { margin-left: 2px; }
  :global(:root) .analytics :global(.half.loss .fill) { background: var(--down); }
  :global(:root) .analytics :global(.half.win .fill) { background: var(--up); }
  :global(:root) .analytics :global(.net) { font-size: var(--text-12); }
  :global(:root) .analytics :global(.streaks) { padding-top: var(--space-3); font-size: var(--text-13); color: var(--text-secondary); gap: var(--space-5); }
  :global(:root) .analytics :global(.up) { color: var(--up); }
  :global(:root) .analytics :global(.down) { color: var(--down); }
  :global(:root) .analytics :global(.tip) { border: none; border-radius: 10px; box-shadow: var(--ring-surface), var(--shadow-pop); }
  :global(:root) .analytics :global(.dist) { grid-template-columns: minmax(0, 7fr) minmax(0, 5fr); gap: var(--space-3); }
  :global(:root) .analytics :global(.dist .foot) { font-size: var(--text-12); color: var(--text-secondary); }
  :global(:root) .analytics :global(.donut-row) { gap: var(--space-6); align-items: center; }
  :global(:root) .analytics :global(.keys) { flex: 1; min-width: 0; }
  :global(:root) .analytics :global(.keys li) { display: grid; grid-template-columns: 10px minmax(0, 1fr) auto 64px; align-items: center; gap: var(--space-3); min-height: 34px; box-shadow: inset 0 -1px 0 var(--border-subtle); font-size: var(--text-13); }
  :global(:root) .analytics :global(.keys li:last-child) { box-shadow: none; }
  :global(:root) .analytics :global(.keys b) { font-family: var(--font-mono); font-weight: var(--weight-regular); text-align: right; }
  :global(:root) .analytics :global(.keys .p) { text-align: right; }
  :global(:root) .analytics :global(.keys .p) { font-family: var(--font-mono); color: var(--text-muted); }
  :global(:root) .analytics :global(.sq) { border-radius: 2px; }
  @media (max-width: 900px) {
    :global(:root) .analytics :global(.dist) { grid-template-columns: minmax(0, 1fr); }
  }

  /* ── Design V2 empty states (BOTS.md §3 Empty states): frost icon tile, 15/600 title. ── */
  :global(:root) .dashboard :global(.ui-empty) { padding: 40px 20px 36px; gap: 0; }
  :global(:root) .dashboard :global(.ui-empty .icon) { display: inline-flex; align-items: center; justify-content: center; width: 48px; height: 48px; border: none; border-radius: var(--radius-lg); background: var(--channel-1-bg); color: var(--channel-1); }
  :global(:root) .dashboard :global(.ui-empty .title) { margin: 14px 0 4px; color: var(--text-primary); font-size: 15px; font-weight: var(--weight-semibold); }
  :global(:root) .dashboard :global(.ui-empty .desc) { max-width: 420px; margin: 0; color: var(--text-muted); font-size: var(--text-13); }

  /* ── Design V2 trades (BOTS.md §3 Trades): widget header, reason chips, arrows, P&L chips. ── */
  :global(:root) .book-head { display: flex; align-items: center; gap: var(--space-2); min-height: 62px; padding: 0 var(--space-4); }
  :global(:root) .book .table-scroll { max-height: none; }
  :global(:root) .table-scroll:focus-visible { outline: none; }
  :global(:root) .table-scroll b { font-weight: var(--weight-semibold); }
  :global(:root) .side { margin-right: 4px; font-size: 9px; }
  :global(:root) .reason { margin-left: var(--space-2); }
  :global(:root) .side.long { color: var(--up); }
  :global(:root) .side.short { color: var(--down); }
  :global(:root) .zero { color: var(--text-muted); }
  :global(:root) .book :global(td:not(.num) .mono) { font-family: var(--font-mono); font-size: 12.5px; }
  :global(:root) .pagination { gap: var(--space-2); padding: var(--space-2) var(--space-4); border-top: none; box-shadow: inset 0 1px 0 var(--border-subtle); color: var(--text-secondary); font-size: var(--text-12); }
  :global(:root) .pagination :global(.btn) { color: var(--text-secondary); }
  :global(:root) .skipped { border-top: none; box-shadow: inset 0 1px 0 var(--border-subtle); }
  :global(:root) h4 { color: var(--text-muted); font-size: var(--text-12); text-transform: none; letter-spacing: 0; }

  /* ── Design V2 overview: widgets, KPI band, prices, bars, calendar (BOTS.md §3 Overview). ── */
  :global(:root) .bkpi-value.up { color: var(--up); }
  :global(:root) .bkpi-value.down { color: var(--down); }
  :global(:root) .bkpi-value.none { color: var(--text-muted); }
  :global(:root) .bkpi:last-child { box-shadow: none; }
  :global(:root) .panel { border: none; border-radius: var(--radius-lg); background: var(--bg-surface); box-shadow: var(--ring-surface); }
  :global(:root) .panel.pad { padding: 0 var(--space-4) var(--space-4); }
  :global(:root) .panel.pad > h3 { display: flex; align-items: center; min-height: 46px; margin: 0; color: var(--text-primary); font-size: var(--text-14); font-weight: var(--weight-semibold); letter-spacing: -0.01em; }
  :global(:root) .overview { grid-template-columns: minmax(0, 2fr) minmax(260px, 1fr); gap: var(--space-3); }
  :global(:root) .overview.two { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  :global(:root) .performance { padding: 0 var(--space-4) var(--space-3); }
  :global(:root) .performance :global(.head) { min-height: 46px; margin-bottom: 0; }
  :global(:root) .eq-head { display: flex; align-items: center; gap: var(--space-2); }
  :global(:root) .performance :global(.fit) { width: 28px; height: 28px; border: none; border-radius: 8px; background: transparent; color: var(--text-secondary); }
  :global(:root) .performance :global(.fit:hover) { background: var(--bg-sunken); color: var(--text-primary); }
  :global(:root) .section-head { align-items: center; min-height: 46px; padding: 0 var(--space-4); }
  :global(:root) .section-head > div { display: flex; align-items: baseline; gap: var(--space-2); flex-wrap: wrap; }
  :global(:root) .section-head h3 { font-size: var(--text-14); font-weight: var(--weight-semibold); letter-spacing: -0.01em; }
  :global(:root) .section-head p { margin: 0; color: var(--text-muted); font-size: var(--text-12); }
  :global(:root) .section-head > :global(svg) { color: var(--text-link); }
  :global(:root) .market-list { padding: 0 var(--space-2) var(--space-2); }
  :global(:root) .market { margin-bottom: var(--space-1); padding: 10px; border: none; border-radius: 8px; background: var(--bg-subtle); }
  :global(:root) .market b { font-weight: var(--weight-semibold); }
  :global(:root) .market small { font-family: var(--font-mono); font-size: var(--text-11); color: var(--text-muted); }
  :global(:root) .market b.figure { font-size: var(--text-16); font-weight: var(--weight-medium); }
  :global(:root) .price small { display: inline-flex; align-items: center; gap: 4px; margin-top: 2px; padding: 0 6px; border-radius: 5px; background: var(--neutral-chip-bg); color: var(--neutral-chip); line-height: 19px; }
  :global(:root) .price small.positive { background: var(--up-bg); color: var(--up); }
  :global(:root) .price small.positive::before { content: ''; width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
  :global(:root) .market time { font-size: var(--text-11); color: var(--text-muted); }
  :global(:root) .hbars { display: flex; flex-direction: column; gap: var(--space-2); }
  :global(:root) .hbars li { display: grid; grid-template-columns: minmax(60px, 120px) minmax(0, 1fr) auto; align-items: center; gap: var(--space-4); min-height: 22px; }
  :global(:root) .hb-name { font-weight: var(--weight-semibold); font-size: var(--text-13); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  :global(:root) .hb-track { height: 10px; }
  :global(:root) .hb-track i { display: block; height: 100%; border-radius: 2px; background: var(--text-muted); }
  :global(:root) .hb-track i.up { background: var(--up); }
  :global(:root) .hb-track i.down { background: var(--down); }
  :global(:root) .hb-n { font-family: var(--font-mono); font-size: var(--text-12); color: var(--text-secondary); white-space: nowrap; }

  /* Calendar (journal CalendarView) inside the widget: month nav as tiles, USDT/% as a
     segmented control, loss days in a soft red tint, win days in a soft green one, today in
     mint, the week totals column, the legend. */
  :global(:root) .cal-slot { padding-top: var(--space-3); }
  :global(:root) .cal-slot :global(.navbtn) { width: 28px; height: 28px; border: none; border-radius: 8px; background: var(--bg-sunken); color: var(--text-primary); display: inline-flex; align-items: center; justify-content: center; }
  :global(:root) .cal-slot :global(.month) { font-family: var(--font-mono); font-size: var(--text-16); font-weight: var(--weight-medium); }
  :global(:root) .cal-slot :global(.unit) { display: inline-flex; gap: 2px; padding: 2px; border: none; border-radius: 9px; background: var(--bg-sunken); }
  :global(:root) .cal-slot :global(.unit button) { height: 24px; padding: 0 8px; border: none; border-radius: 7px; background: transparent; color: var(--text-secondary); font-family: var(--font-mono); font-size: var(--text-11); }
  :global(:root) .cal-slot :global(.unit button.active) { background: var(--bg-surface); color: var(--text-primary); font-weight: var(--weight-semibold); box-shadow: var(--ring-surface); }
  :global(:root) .cal-slot :global(.sum) { font-size: var(--text-24); font-weight: var(--weight-medium); }
  :global(:root) .cal-slot :global(.sum.neg) { color: var(--down); }
  :global(:root) .cal-slot :global(.sum.pos) { color: var(--up); }
  :global(:root) .cal-slot :global(.sum-sub) { color: var(--text-muted); font-size: var(--text-12); }
  :global(:root) .cal-slot :global(.wd) { color: var(--text-muted); font-size: 11.5px; font-weight: var(--weight-medium); text-transform: none; letter-spacing: 0; text-align: left; }
  :global(:root) .cal-slot :global(.wd.wt-head) { text-align: right; }
  :global(:root) .cal-slot :global(.grid) { gap: 0; border: none; background: transparent; }
  :global(:root) .cal-slot :global(.row) { gap: 0; background: transparent; }
  :global(:root) .cal-slot :global(.row.head) { gap: 0; }
  :global(:root) .cal-slot :global(.wd) { background: transparent; padding: var(--space-2) var(--space-2); }
  :global(:root) .cal-slot :global(.cellwrap) { background: transparent; }
  :global(:root) .cal-slot :global(.cell) { border: none; border-radius: 0; box-shadow: inset -1px -1px 0 var(--border-subtle); background: transparent; }
  :global(:root) .cal-slot :global(.cell.blank) { background: var(--bg-subtle); }
  :global(:root) .cal-slot :global(.cell.has:has(.pnl.neg)) { background: var(--down-bg) !important; }
  :global(:root) .cal-slot :global(.cell.has:has(.pnl.pos)) { background: var(--up-bg) !important; }
  :global(:root) .cal-slot :global(.cell.today) { background: var(--channel-1-bg) !important; outline: none; }
  :global(:root) .cal-slot :global(.daynum) { font-family: var(--font-mono); font-size: var(--text-11); color: var(--text-secondary); }
  :global(:root) .cal-slot :global(.pnl) { font-family: var(--font-mono); font-size: var(--text-13); font-weight: var(--weight-medium); }
  :global(:root) .cal-slot :global(.pnl.neg) { color: var(--down); }
  :global(:root) .cal-slot :global(.pnl.pos) { color: var(--up); }
  :global(:root) .cal-slot :global(.tcount) { color: var(--text-muted); font-size: var(--text-11); }
  :global(:root) .cal-slot :global(.cell.wtotal) { background: var(--bg-subtle); text-align: right; }
  :global(:root) .cal-slot :global(.wt-label) { color: var(--text-muted); font-size: var(--text-11); text-transform: none; letter-spacing: 0; }
  :global(:root) .cal-slot :global(.wt-val) { font-family: var(--font-mono); font-size: var(--text-12); }
  :global(:root) .cal-slot :global(.wtotal.neg .wt-val) { color: var(--down); }
  :global(:root) .cal-slot :global(.wtotal.pos .wt-val) { color: var(--up); }
  :global(:root) .cal-slot :global(.legend) { color: var(--text-secondary); font-size: var(--text-12); }
  :global(:root) .cal-slot :global(.sw) { border-radius: 2px; }
  :global(:root) .cal-slot :global(.sw.neg) { background: var(--down-bg); box-shadow: inset 0 0 0 1px var(--down); }
  :global(:root) .cal-slot :global(.sw.pos) { background: var(--up-bg); box-shadow: inset 0 0 0 1px var(--up); }
  :global(:root) .cal-slot :global(.legend-hint) { font-style: normal; color: var(--text-secondary); }

  .footnote { display: flex; align-items: flex-start; gap: var(--space-2); font-size: var(--fs-desc); color: var(--dim); line-height: var(--lh-base); }
  .loading { padding: var(--space-8) var(--space-4); text-align: center; color: var(--dim); }
  button:focus-visible, .table-scroll:focus-visible { outline-offset: -1px; }
  button:disabled { opacity: .5; cursor: default; }
  @media (max-width: 900px) {
    .hero { flex-direction: column; }
    .controls { align-items: flex-start; }
    .controls small { text-align: left; max-width: none; }
    .overview, .overview.two { grid-template-columns: 1fr; }
    .sync { margin-left: 0; }
  }
  @media (max-width: 560px) {
    .dashboard { padding: var(--space-4); }
    .timing > span { flex-wrap: wrap; }
  }
  @media (max-width: 767px) {
    .analytics :global(.dist) { grid-template-columns: minmax(0, 1fr); }
    .analytics :global(.donut-row) { flex-wrap: wrap; }
  }
</style>
