<script module>
  // Shortcuts are global (not per workspace): one list for the page, read once by the first
  // menu mounted and shared by every pane's menu and the editor.
  import { writable } from 'svelte/store';
  import { histvizApi } from './api.js';

  const shortcuts = writable(null); // null = not read yet
  const loadError = writable('');
  let reading = null;

  function loadShortcuts() {
    if (reading) return reading;
    reading = histvizApi
      .listAiShortcuts()
      .then((list) => {
        shortcuts.set(list);
        loadError.set('');
      })
      .catch((e) => {
        reading = null; // a later open tries again
        shortcuts.set([]);
        loadError.set(e.message);
      });
    return reading;
  }
</script>

<script>
  // The AI button of a pane's bar, beside Indicators: the saved shortcuts, run on this pane's instrument. The
  // answer becomes drawings on the instrument (ai.js), saved with the workspace like any
  // other; "Remove AI drawings" takes back only those.
  import { onMount, onDestroy } from 'svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { portal } from '$lib/ui/portal.js';
  import { t } from '$lib/i18n';
  import ChartAiModal from './ChartAiModal.svelte';
  import { fmtCost, itemsToDrawings, runReceipt } from './ai.js';

  let {
    /** { provider, asset_type, ticker, timeframe } of the pane. */
    coords = null,
    /** (): epoch ms of the pane's last bar, where levels start when the run gives none. */
    lastBarT = () => null,
    /** (bars): the pane's visible indicator series, `[{ name, points }]`, last `bars` only. */
    indicators = null,
    /** (bars): the chart's own bars, `[[t_ms, o, h, l, c, v]]`, last `bars` only. */
    bars = null,
    /** How many AI drawings this instrument holds. */
    aiCount = 0,
    /** (list): drawings to append to the instrument. */
    onadd,
    /** Remove every AI drawing of the instrument. */
    onclear
  } = $props();

  let open = $state(false);
  let manage = $state(false);
  let running = $state(null); // shortcut id
  let error = $state('');
  let ctrl = null; // AbortController of the run in flight
  let startedAt = 0;
  let elapsed = $state(0); // seconds, ticking while a run waits
  let timer = 0;
  /** The last run of this pane: { name, secs, input, output, cost, failed? } or { name, secs, cancelled }. */
  let last = $state(null);
  let root = $state(null);
  let at = $state(null); // fixed-position place of the popover: the bar clips an absolute one

  // Under the button, above it when the room is there (a pane low on the screen), and never
  // taller than that room: the list scrolls, the rest stays in reach.
  function measure() {
    if (!root) return;
    const r = root.getBoundingClientRect();
    const w = 260;
    const below = window.innerHeight - r.bottom;
    const up = below < 320 && r.top > below;
    at = {
      left: Math.max(4, Math.min(r.left, window.innerWidth - w - 4)),
      top: up ? null : r.bottom + 4,
      bottom: up ? window.innerHeight - r.top + 4 : null,
      max: (up ? r.top : below) - 12
    };
  }

  $effect(() => {
    if (!open) return;
    measure();
    window.addEventListener('scroll', measure, true);
    window.addEventListener('resize', measure);
    return () => {
      window.removeEventListener('scroll', measure, true);
      window.removeEventListener('resize', measure);
    };
  });

  /** The run in flight stays in sight when the menu opens on a long list: it holds Cancel. */
  const reveal = (node) => node.scrollIntoView({ block: 'nearest' });

  // One soft tinted icon per output format, named in its tooltip.
  const KINDS = {
    levels: { icon: 'line-horizontal', tone: 'k-levels' },
    points: { icon: 'target', tone: 'k-points' },
    ohlc: { icon: 'candlestick', tone: 'k-ohlc' },
    drawings: { icon: 'line-diagonal', tone: 'k-drawings' }
  };
  const kindOf = (sc) => (KINDS[sc.output_kind] ? sc.output_kind : 'levels');
  const keyOf = (c) => (c ? `${c.provider}|${c.asset_type}|${c.ticker}|${c.timeframe}` : '');

  onMount(() => {
    loadShortcuts();
  });
  // A pane closed mid-run takes its run with it: the server drops the provider call.
  onDestroy(() => {
    ctrl?.abort();
    clearInterval(timer);
  });

  const secsSince = (t) => Math.max(0, Math.round((Date.now() - t) / 1000));
  const fmtTok = (n) => (n >= 1000 ? `${(n / 1000).toFixed(n >= 100000 ? 0 : 1)}k` : String(n ?? 0));
  const fmtSecs = (s) => (s >= 60 ? `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, '0')} s` : `${s} s`);

  function cancel() {
    ctrl?.abort();
  }

  function toggle() {
    if (!open) measure();
    open = !open;
    if (open && $loadError) loadShortcuts();
  }

  async function run(sc) {
    if (running || !coords) return;
    const c = coords;
    const key = keyOf(c);
    running = sc.id;
    error = '';
    ctrl = new AbortController();
    startedAt = Date.now();
    elapsed = 0;
    timer = setInterval(() => (elapsed = secsSince(startedAt)), 1000);
    try {
      const body = {
        shortcut_id: sc.id,
        provider: c.provider,
        asset_type: c.asset_type,
        ticker: c.ticker,
        timeframe: c.timeframe
      };
      const rows = bars?.(sc.bars) ?? [];
      if (rows.length) body.bars = rows;
      if (sc.include_indicators) {
        const list = indicators?.(sc.bars) ?? [];
        if (list.length) body.indicators = list;
      }
      const res = await histvizApi.runAi(body, { signal: ctrl.signal });
      last = runReceipt(sc.name, secsSince(startedAt), res);
      // The pane moved to another instrument meanwhile: these levels belong to the old one.
      if (keyOf(coords) !== key) return;
      const list = itemsToDrawings(res, sc, res?.last_bar_t ?? lastBarT?.());
      if (!list.length) {
        error = $t('histviz.ai.nothing');
        open = true;
        return;
      }
      onadd?.(list);
    } catch (e) {
      if (e?.name === 'AbortError') {
        last = { name: sc.name, secs: secsSince(startedAt), cancelled: true };
        return;
      }
      error = e?.message || String(e);
      const spent = runReceipt(sc.name, secsSince(startedAt), e?.details);
      last = spent && { ...spent, failed: true };
      open = true;
    } finally {
      clearInterval(timer);
      ctrl = null;
      running = null;
    }
  }

  function clearAi() {
    onclear?.();
    open = false;
  }

  function openManage() {
    open = false;
    manage = true;
  }

  function onWindowDown(e) {
    if (open && root && !root.contains(e.target)) open = false;
  }
</script>

<svelte:window onpointerdown={onWindowDown} />

<span class="ai-menu" bind:this={root}>
  <button
    type="button"
    class="ai-btn"
    class:on={open}
    class:busy={!!running}
    disabled={!coords}
    title={$t('histviz.ai.button')}
    aria-label={$t('histviz.ai.button')}
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={toggle}
  >
    {#if running}<span class="spin" aria-hidden="true"></span>{:else}<Icon name="sparkles" size={14} />{/if}
  </button>

  {#if open}
    <div
      class="ai-pop"
      role="menu"
      tabindex="-1"
      style={at
        ? `left:${at.left}px;${at.top != null ? `top:${at.top}px` : `bottom:${at.bottom}px`};max-height:${at.max}px`
        : ''}
      onkeydown={(e) => {
        if (e.key === 'Escape') {
          e.stopPropagation();
          open = false;
        }
      }}
    >
      <!-- Manage sits on top and Remove at the bottom: the whole list between them, so one
           cannot be hit for the other. -->
      <button type="button" class="ai-row ai-head" role="menuitem" onclick={openManage}>
        <Icon name="settings" size={13} />
        <span class="ai-name">{$t('histviz.ai.manage')}</span>
      </button>
      <div class="ai-sep"></div>
      {#if $shortcuts == null}
        <div class="ai-note">{$t('common.loading')}</div>
      {:else if !$shortcuts.length}
        <div class="ai-note">{$loadError || $t('histviz.ai.none')}</div>
      {:else}
        <!-- The only part that scrolls: Manage above, the receipt and Remove below stay put. -->
        <div class="ai-list" role="group" aria-label={$t('histviz.ai.list')} style="--rows:{Math.min(3, $shortcuts.length)}">
          {#each $shortcuts as sc (sc.id)}
            {#if running === sc.id}
              <!-- The run in flight: its time so far and the way out. -->
              <div class="ai-row ai-running" role="menuitem" aria-busy="true" use:reveal>
                <span class="spin" aria-hidden="true"></span>
                <span class="ai-name">{sc.name}</span>
                <span class="ai-secs">{fmtSecs(elapsed)}</span>
                <button type="button" class="ai-cancel" onclick={cancel}>{$t('common.cancel')}</button>
              </div>
            {:else}
              <button type="button" class="ai-row" role="menuitem" disabled={!!running} onclick={() => run(sc)}>
                <span class="ai-name">{sc.name}</span>
                <span
                  class="ai-kind {KINDS[kindOf(sc)].tone}"
                  title={$t(`histviz.ai.kind.${kindOf(sc)}`)}
                  aria-label={$t(`histviz.ai.kind.${kindOf(sc)}`)}
                >
                  <Icon name={KINDS[kindOf(sc)].icon} size={12} />
                </span>
              </button>
            {/if}
          {/each}
        </div>
      {/if}
      {#if error}
        <p class="ai-err" role="alert">{error}</p>
      {/if}
      {#if last && !running}
        <!-- The last run of this pane, as a small receipt: what it cost, then what it took. A
             failed run that was billed keeps its receipt under the error. -->
        <section class="ai-stats" class:failed={last.failed} aria-label={$t('histviz.ai.stat.last')}>
          <header class="ai-stats-head">
            <Icon name={last.failed ? 'alert-triangle' : last.cancelled ? 'x' : 'check'} size={11} />
            <span class="ai-stats-name">{last.name}</span>
            {#if last.cancelled}<span class="ai-stats-tag">{$t('histviz.ai.cancelled')}</span>{/if}
          </header>
          {#if last.cost != null}
            <div class="ai-cost">
              <span class="ai-cost-val">{fmtCost(last.cost)}</span>
              <span class="ai-cost-lab">{$t('histviz.ai.stat.cost')}</span>
            </div>
          {/if}
          <dl class="ai-stats-grid">
            <div><dt>{$t('histviz.ai.stat.time')}</dt><dd>{fmtSecs(last.secs)}</dd></div>
            {#if !last.cancelled}
              <div><dt>{$t('histviz.ai.stat.in')}</dt><dd>{fmtTok(last.input)}</dd></div>
              <div title={$t('histviz.ai.usageHint')}><dt>{$t('histviz.ai.stat.out')}</dt><dd>{fmtTok(last.output)}</dd></div>
            {/if}
          </dl>
        </section>
      {/if}
      <div class="ai-sep ai-gap"></div>
      <button type="button" class="ai-row ai-clear" role="menuitem" disabled={!aiCount} onclick={clearAi}>
        <Icon name="trash-2" size={13} />
        <span class="ai-name">{$t('histviz.ai.clear')}</span>
        {#if aiCount}<span class="ai-count">{aiCount}</span>{/if}
      </button>
    </div>
  {/if}
</span>

{#if manage}
  <!-- Out of the chart's DOM: its keys (Delete removes the selected drawing) must not see
       what is typed in the editor. -->
  <div use:portal={document.body}>
    <ChartAiModal
      bind:open={manage}
      shortcuts={$shortcuts ?? []}
      onchange={(list) => shortcuts.set(list)}
    />
  </div>
{/if}

<style>
  /* Same metrics as the bar's `.icon-btn` (Pane.svelte), so it reads as one of them. */
  .ai-menu {
    position: relative;
    display: inline-flex;
    align-items: center;
    flex: none;
  }
  .ai-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    background: none;
    border: none;
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    transition: color var(--dur-fast) var(--ease), background-color var(--dur-fast) var(--ease);
  }
  .ai-btn:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text);
  }
  .ai-btn.on {
    color: var(--text-link);
    background: var(--surface-2);
  }
  .ai-btn:focus-visible {
    outline: none;
    background: var(--focus-bg);
    transform: scale(1.03);
  }
  .ai-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  .ai-btn.busy:disabled {
    opacity: 1;
    color: var(--text-link);
  }
  @media (max-width: 767px) {
    .ai-btn { width: 40px; height: 40px; }
  }
  .ai-pop {
    position: fixed;
    z-index: var(--z-dropdown);
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    width: 260px;
    padding: var(--space-1);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: 0 8px 28px rgb(0 0 0 / 0.32);
    font-size: var(--text-12);
    pointer-events: auto;
    /* Only for a screen too short for the fixed parts and three rows: then it all scrolls. */
    overflow: hidden auto;
    overscroll-behavior: contain;
  }
  .ai-pop > :global(*) {
    flex: none;
  }
  .ai-pop > .ai-list {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    min-height: calc(var(--rows) * 28px);
    overflow: hidden auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
  }
  .ai-row {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    min-height: 28px;
    padding: 0 var(--space-2);
    background: transparent;
    border: none;
    border-radius: var(--radius-sm);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .ai-row:hover:not(:disabled),
  .ai-row:focus-visible {
    outline: none;
    background: var(--surface-2);
  }
  .ai-row:disabled {
    cursor: default;
    color: var(--muted);
  }
  .ai-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ai-count {
    flex: none;
    padding: 0 6px;
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    color: var(--muted);
    font-size: var(--text-11);
    line-height: 18px;
  }
  .ai-kind {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 22px;
    height: 20px;
    border-radius: var(--radius-sm);
  }
  .k-levels { background: var(--channel-1-bg); color: var(--channel-1-fg); }
  .k-ohlc { background: var(--channel-2-bg); color: var(--channel-2-fg); }
  .k-points { background: var(--channel-3-bg); color: var(--channel-3-fg); }
  .k-drawings { background: var(--neutral-chip-bg); color: var(--neutral-chip); }
  .ai-head {
    color: var(--muted);
  }
  .ai-head:hover {
    color: var(--text);
  }
  .ai-clear:not(:disabled) {
    color: var(--red);
  }
  .ai-gap {
    margin-top: var(--space-3);
  }
  .ai-count {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .ai-note {
    padding: var(--space-2);
    color: var(--muted);
  }
  .ai-err {
    margin: var(--space-1) var(--space-2);
    color: var(--red);
    font-size: var(--text-11);
    line-height: 1.4;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .ai-running {
    cursor: default;
    color: var(--text);
  }
  .ai-secs {
    flex: none;
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    color: var(--muted);
    font-size: var(--text-11);
  }
  .ai-cancel {
    flex: none;
    height: 22px;
    padding: 0 var(--space-2);
    background: var(--surface-2);
    border: none;
    border-radius: var(--radius-sm);
    color: var(--text);
    font: inherit;
    font-size: var(--text-11);
    cursor: pointer;
  }
  .ai-cancel:hover,
  .ai-cancel:focus-visible {
    outline: none;
    background: var(--focus-bg);
  }
  /* Last run: a tinted tile (no frame inside the popover's frame), labels over values. */
  .ai-stats {
    margin: var(--space-2) 0 0;
    padding: var(--space-2) var(--space-3) var(--space-3);
    background: var(--surface-2);
    border-radius: var(--radius-md);
  }
  .ai-stats-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    color: var(--text-link);
    font-size: var(--text-11);
  }
  .ai-stats-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
  }
  .ai-stats-tag {
    flex: none;
    color: var(--muted);
  }
  .ai-stats.failed .ai-stats-head {
    color: var(--amber);
  }
  /* The cost leads, as a widget KPI: a large mono figure with its label on the baseline. */
  .ai-cost {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  .ai-cost-val {
    color: var(--text);
    font-family: var(--mono);
    font-size: var(--text-24);
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
  }
  .ai-cost-lab {
    color: var(--muted);
    font-size: var(--text-11);
  }
  .ai-stats-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-2);
    margin: var(--space-2) 0 0;
  }
  .ai-stats-grid div {
    min-width: 0;
  }
  .ai-stats-grid dt {
    color: var(--muted);
    font-size: var(--text-11);
    letter-spacing: 0.02em;
  }
  .ai-stats-grid dd {
    margin: 2px 0 0;
    color: var(--text);
    font-family: var(--mono);
    font-size: var(--text-12);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .ai-sep {
    height: 1px;
    margin: var(--space-1) 0;
    background: var(--border);
  }
  .spin {
    width: 10px;
    height: 10px;
    flex: none;
    border: 1.5px solid var(--muted);
    border-top-color: transparent;
    border-radius: 50%;
    animation: ai-spin 0.8s linear infinite;
  }
  @keyframes ai-spin {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .ai-btn {
      transition: none;
    }
    .ai-btn:focus-visible {
      transform: none;
    }
  }

  /* Design V2: a raised surface with its ring, no border; hover = sunken background. */
  :global(:root) .ai-pop {
    border: none;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface), var(--shadow-pop);
  }
  :global(:root) .ai-row:hover:not(:disabled),
  :global(:root) .ai-row:focus-visible,
  :global(:root) .ai-btn:hover:not(:disabled),
  :global(:root) .ai-btn.on {
    background: var(--bg-sunken);
  }
  :global(:root) .ai-kind,
  :global(:root) .ai-count {
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
  }
  :global(:root) .ai-sep {
    background: var(--border-subtle);
  }
</style>
