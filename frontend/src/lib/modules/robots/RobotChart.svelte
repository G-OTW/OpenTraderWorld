<script>
  // The same chart, indicators and fill markers as the backtest result. This adapter only
  // supplies the paper book and its dataset's candles, on the strategy's own timeframe.
  import { onMount, untrack } from 'svelte';
  import Chart from '$lib/modules/histviz/Chart.svelte';
  import IndicatorModal from '$lib/modules/histviz/IndicatorModal.svelte';
  import { histvizApi } from '$lib/modules/histviz/api.js';
  import { mergeLiveBar } from '$lib/modules/histviz/bars.js';
  import { DEFAULT_SETTINGS, normalizeSettings } from '$lib/modules/histviz/settings.js';
  import Button from '$lib/ui/Button.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { strategyInstances, tradeMarks } from '$lib/modules/backtest/chart.js';
  import { paperChartTrades } from './dashboard.js';
  import { robotsApi } from './api.js';
  import { t } from '$lib/i18n';
  import { liveStream } from '$lib/live/stream.js';
  import { tfSeconds } from '$lib/modules/histviz/pane.js';
  import { createScriptRuns } from '$lib/script/runs.svelte.js';
  import { fetchWarm } from '$lib/script/warm.js';
  import { instrumentMeta } from '$lib/script/api.js';

  let { session, instruments = [], book, assetId = $bindable('') } = $props();
  const label = (key) => $t(`robots.dashboard.${key}`);
  const instrument = $derived(instruments.find((i) => i.id === assetId) ?? instruments[0]);
  const options = $derived(instruments.map((i) => ({ value: i.id, label: `${i.ticker} · ${i.timeframe} · ${i.provider}` })));
  const marks = $derived(tradeMarks(paperChartTrades(book, instrument?.ticker)));
  const strategyKey = $derived(JSON.stringify(session.settings ?? {}));
  const sourceKey = $derived(JSON.stringify(instrument ? {
    id: instrument.id, provider: instrument.provider, asset_type: instrument.asset_type,
    ticker: instrument.ticker, timeframe: instrument.timeframe, connector_id: instrument.connector_id,
    stream: instrument.chart_stream, window: session.window_bars, from: session.start_ts
  } : null));
  let bars = $state(null);
  let loading = $state(false);
  let error = $state('');
  let preferencesError = $state(false);
  let streamStatus = $state(null);
  let settings = $state({ ...DEFAULT_SETTINGS });
  let instances = $state([]);
  let editing = $state(null);
  let indicatorOpen = $state(false);
  let epoch = $state(0);

  $effect(() => {
    const frozen = JSON.parse(strategyKey);
    const library = Object.entries(frozen.indicators ?? {}).map(([id, definition]) => ({ id, name: id, definition }));
    instances = strategyInstances(frozen, library);
  });
  // The session's scripts draw what the engine reads: the instrument's stored facts, the
  // stored bars before the window as warmup, and the live bar through a session.
  const coords = $derived(instrument ? {
    provider: instrument.provider, connector_id: instrument.connector_id, asset_type: instrument.asset_type,
    ticker: instrument.ticker, timeframe: instrument.timeframe
  } : null);
  let facts = $state(null);
  $effect(() => {
    const c = coords;
    facts = null;
    if (!c) return;
    let alive = true;
    instrumentMeta.get(c).then((m) => alive && (facts = m)).catch(() => {});
    return () => (alive = false);
  });
  const scriptRuns = createScriptRuns({
    instances: () => instances,
    bars: () => bars,
    type: () => 'candlestick',
    brick: () => null,
    coords: () => coords,
    meta: () => facts,
    tfSecs: () => tfSeconds(coords?.timeframe) ?? 3600,
    fetchWarm
  });
  onMount(() => {
    let alive = true;
    histvizApi.chartSettings().then((saved) => { if (alive) settings = normalizeSettings(saved); })
      .catch(() => { if (alive) preferencesError = true; });
    return () => { alive = false; };
  });

  $effect(() => {
    epoch;
    const source = JSON.parse(sourceKey);
    if (!source) return;
    let alive = true;
    let stream;
    let pendingBar;
    let flushTimer;
    let request;
    let fetching = false;
    let needsCatchup = false;
    const limit = Math.min(50000, Math.max(1, source.window ?? 5000));
    untrack(() => { bars = null; error = ''; streamStatus = null; loading = true; });

    function receive(payload, event) {
      try {
        if (!payload) return;
        if (event.type === 'status') {
          streamStatus = payload;
          if (payload.state === 'stopped') { stream?.close(); stream = null; }
          return;
        }
        if (!Number.isFinite(payload.c)) return;
        if (payload.closed) {
          pendingBar = null;
          bars = mergeLiveBar(bars, payload);
        } else {
          pendingBar = payload;
          // Match the visualization pane's forming-candle cadence.
          if (!flushTimer) flushTimer = setTimeout(() => {
            flushTimer = null;
            if (alive && pendingBar) { bars = mergeLiveBar(bars, pendingBar); pendingBar = null; }
          }, 400);
        }
      } catch { /* Ignore malformed frames; the next snapshot restores the stream. */ }
    }
    function connect() {
      if (!alive || !source.stream || stream || document.hidden) return;
      streamStatus = { state: 'connecting' };
      // Supervised: reopened with backoff when dropped, refused or silent, from the newest
      // bar held at that moment (lib/live/stream.js).
      stream = liveStream({
        url: () => robotsApi.streamsUrl([{ ...source, since: bars?.ts?.at(-1) }]),
        events: { snapshot: receive, bar: receive, status: receive },
        onstate: (state) => {
          if (alive && state === 'reconnecting') {
            streamStatus = { state: 'retrying', message: $t('histviz.live.serverLostShort') };
          }
        }
      });
    }
    async function load() {
      if (fetching) return;
      fetching = true;
      request = new AbortController();
      try {
        const next = await histvizApi.bars(source.id, { limit, from: source.from, signal: request.signal });
        if (!alive) return;
        bars = next;
        error = '';
        if (!document.hidden) { needsCatchup = false; connect(); }
      } catch (e) {
        if (alive && e.name !== 'AbortError') error = e.message;
      } finally {
        fetching = false;
        if (alive) loading = false;
      }
    }
    const visibility = () => {
      if (document.hidden) {
        stream?.close(); stream = null;
        clearTimeout(flushTimer); flushTimer = null; pendingBar = null;
        needsCatchup = true;
      } else load();
    };
    load();
    // Unsupported/refused live feeds still follow newly stored candles. After a long
    // background interval, reload before subscribing so missing candles are not skipped.
    const timer = setInterval(() => {
      if (!document.hidden && (needsCatchup || !stream || streamStatus?.state !== 'live')) load();
    }, 15000);
    document.addEventListener('visibilitychange', visibility);
    return () => {
      alive = false;
      request?.abort();
      stream?.close();
      clearTimeout(flushTimer);
      clearInterval(timer);
      document.removeEventListener('visibilitychange', visibility);
    };
  });

  function saveIndicator(next) {
    instances = instances.map((i) => i.id === editing?.id ? { ...i, ...next } : i);
    indicatorOpen = false;
  }
</script>

<section class="paper-chart" data-paper-chart>
  <div class="toolbar">
    <div class="picker bfields"><Select label={label('instrument')} value={instrument?.id ?? ''} {options} onpick={(id) => (assetId = id)} /></div>
    <div class="context"><span>{label('chartHint')}</span><small class:live={streamStatus?.state === 'live'}>{label(!instrument?.chart_stream ? 'chartStored' : streamStatus?.state === 'live' ? 'chartLive' : !streamStatus || streamStatus.state === 'connecting' ? 'chartConnecting' : 'chartError')}</small></div>
    <Button size="sm" icon="refresh-cw" loading={loading} onclick={() => epoch++}>{label('chartRetry')}</Button>
  </div>
  {#if error}<div class="error" role="alert">{error}</div>{/if}
  {#if streamStatus?.message}<div class="notice">{streamStatus.message}</div>{/if}
  {#if preferencesError}<div class="notice">{label('chartSettingsError')}</div>{/if}
  <div class="canvas">
    {#if bars?.ts?.length}
      <Chart {bars} {marks} {instances} {settings} markSizes={false} scriptRuns={scriptRuns.results}
        title={{ ticker: instrument.ticker, timeframe: instrument.timeframe, provider: instrument.provider }}
        ontoggle={(id) => { instances = instances.map((i) => i.id === id ? { ...i, visible: i.visible === false } : i); }}
        onremove={(id) => { instances = instances.filter((i) => i.id !== id); }}
        onedit={(id) => { editing = instances.find((i) => i.id === id); indicatorOpen = true; }} />
    {:else}
      <div class="no-bars" aria-live="polite"><Icon name="candlestick" size={28} /><span>{label(loading ? 'chartLoading' : 'chartEmpty')}</span></div>
    {/if}
  </div>
</section>
<IndicatorModal bind:open={indicatorOpen} edit={editing} onsave={saveIndicator} />

<style>
  /* The chart owns its frame. */
  .paper-chart { display: flex; flex-direction: column; min-height: 500px; height: max(500px, calc(100dvh - 350px)); min-width: 0; overflow: hidden; }
  .toolbar { display: flex; flex-wrap: wrap; align-items: center; }
  .picker { max-width: 100%; }
  .context { flex: 1; line-height: var(--lh-base); }
  .live { color: var(--green); }
  .canvas { flex: 1; min-height: 0; position: relative; }
  .no-bars { height: 100%; display: flex; align-items: center; justify-content: center; flex-direction: column; gap: var(--space-3); color: var(--dim); font-size: var(--text-sm); }
  /* Strips under the toolbar: a tint in the hue, ink in --text. */
  .error, .notice { padding: var(--space-2) var(--space-4); font-size: var(--fs-desc); color: var(--text); border-bottom: var(--hairline) solid; }
  .error { border-bottom-color: color-mix(in srgb, var(--red) 45%, transparent); }
  .notice { border-bottom-color: color-mix(in srgb, var(--amber) 45%, transparent); }
  @media (max-width: 560px) { .toolbar { gap: var(--space-2); } .picker { width: 100%; } .paper-chart { height: 650px; } }
  /* ── Design V2: widget frame, instrument picker as a field, live chip, quiet reload. ── */
  :global(:root) .paper-chart { border: none; border-radius: var(--radius-lg); background: var(--bg-surface); box-shadow: var(--ring-surface); }
  :global(:root) .toolbar { gap: var(--space-2) var(--space-3); padding: var(--space-3) var(--space-4); border-bottom: none; }
  :global(:root) .picker { min-width: 200px; }
  :global(:root) .picker :global(label) { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  :global(:root) .context { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); color: var(--text-muted); font-size: var(--text-12); }
  :global(:root) .context small { display: inline-flex; align-items: center; gap: 5px; padding: 0 6px; border-radius: 5px; background: var(--neutral-chip-bg); color: var(--neutral-chip); font-family: var(--font-mono); font-size: var(--text-11); font-weight: var(--weight-medium); line-height: 19px; text-transform: none; letter-spacing: 0; }
  :global(:root) .context small.live { background: var(--up-bg); color: var(--up); }
  :global(:root) .context small.live::before { content: ''; width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
  :global(:root) .error,
  :global(:root) .notice { margin: 0 var(--space-4) var(--space-2); border: none; border-radius: 8px; }
  :global(:root) .error { background: var(--down-bg); }
  :global(:root) .notice { background: var(--warn-bg); }
</style>
