<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Position Size calculator. Risk-based sizing: stack + risk (% or fixed) + entry/stop → qty,
  // notional, margin, R:R. Optionally derives the stop from a downloaded dataset (HV/ATR/swing).
  import { quantApi, fmtRatioPct, fmtNum } from '$lib/modules/quant/api.js';
  import DatasetPicker from '$lib/modules/quant/DatasetPicker.svelte';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import ErrorText from '$lib/ui/ErrorText.svelte';

  let { datasets = [] } = $props();

  // ── Inputs (a user preference, kept across refreshes) ───────────────────────
  const STORE_KEY = 'quant.positionSize';
  const DEFAULTS = {
    side: 'long',
    stack: 10000,
    riskMode: 'pct', // 'pct' | 'amount'
    riskPct: 1, // percent
    riskAmount: 100,
    entry: 100,
    stop: 95,
    useLeverage: false,
    leverage: 2,
    useTarget: false,
    target: 110
  };
  const saved = () => {
    const v = getPref(STORE_KEY, {});
    return { ...DEFAULTS, ...(v && typeof v === 'object' && !Array.isArray(v) ? v : {}) };
  };
  const init = saved();

  let side = $state(init.side);
  let stack = $state(init.stack);
  let riskMode = $state(init.riskMode);
  let riskPct = $state(init.riskPct);
  let riskAmount = $state(init.riskAmount);
  let entry = $state(init.entry);
  let stop = $state(init.stop);
  let useLeverage = $state(init.useLeverage);
  let leverage = $state(init.leverage);
  let useTarget = $state(init.useTarget);
  let target = $state(init.target);

  // The server's copy can arrive after the first paint (another browser changed it).
  $effect(() =>
    onPref(STORE_KEY, () => {
      const v = saved();
      side = v.side;
      stack = v.stack;
      riskMode = v.riskMode;
      riskPct = v.riskPct;
      riskAmount = v.riskAmount;
      entry = v.entry;
      stop = v.stop;
      useLeverage = v.useLeverage;
      leverage = v.leverage;
      useTarget = v.useTarget;
      target = v.target;
    })
  );

  // Persist inputs on any change. Unchanged inputs write nothing, so the defaults shown
  // before the server answers never overwrite the saved copy.
  $effect(() => {
    const snap = {
      side,
      stack,
      riskMode,
      riskPct,
      riskAmount,
      entry,
      stop,
      useLeverage,
      leverage,
      useTarget,
      target
    };
    const current = saved();
    if (Object.keys(DEFAULTS).every((k) => current[k] === snap[k])) return;
    setPref(STORE_KEY, snap);
  });

  let result = $state(null);
  let error = $state('');

  const body = $derived({
    stack: Number(stack) || 0,
    side,
    entry: Number(entry) || 0,
    stop: Number(stop) || 0,
    ...(riskMode === 'amount'
      ? { risk_amount: Number(riskAmount) || 0 }
      : { risk_pct: (Number(riskPct) || 0) / 100 }),
    ...(useLeverage ? { leverage: Number(leverage) || 0 } : {}),
    ...(useTarget ? { target: Number(target) || 0 } : {})
  });

  async function calc() {
    error = '';
    if (body.entry <= 0) {
      result = null;
      return;
    }
    try {
      result = await quantApi.size(body);
    } catch (e) {
      error = e.message;
      result = null;
    }
  }

  // Live recompute as inputs change.
  $effect(() => {
    void body;
    calc();
  });

  // ── Asset-derived stop ────────────────────────────────────────────────────
  let dsId = $state(null);
  let sig = $state(null); // { ticker, timeframe, signals }
  let sigBusy = $state(false);
  let sigError = $state('');

  async function loadSignals() {
    if (!dsId) return;
    sigError = '';
    sigBusy = true;
    try {
      sig = await quantApi.assetSignals(dsId, side, Number(entry) || 0);
    } catch (e) {
      sigError = e.message;
      sig = null;
    } finally {
      sigBusy = false;
    }
  }

  // Re-fetch when dataset, side, or entry change (entry moves the placed stop price).
  $effect(() => {
    void dsId;
    void side;
    void entry;
    if (dsId) loadSignals();
    else sig = null;
  });

  function applyStop(s) {
    stop = Number(s.stop_price.toFixed(6));
  }

  // Fill entry with the asset's latest close so the suggested stops land on real prices.
  function useLastAsEntry() {
    if (sig?.signals?.last_close) entry = Number(sig.signals.last_close.toFixed(6));
  }
</script>

<div class="wrap">
  <section class="calc">
    <div class="side-toggle">
      <button class:active={side === 'long'} onclick={() => (side = 'long')}>{$t('quant.size.long')}</button>
      <button class:active={side === 'short'} onclick={() => (side = 'short')}>{$t('quant.size.short')}</button>
    </div>

    <div class="grid">
      <label>
        <span>{$t('quant.size.stack')}</span>
        <input type="number" min="0" step="100" bind:value={stack} />
      </label>

      <label class="risk">
        <span>
          {$t('quant.size.risk')}
          <span class="risk-modes">
            <button class:active={riskMode === 'pct'} onclick={() => (riskMode = 'pct')}>%</button>
            <button class:active={riskMode === 'amount'} onclick={() => (riskMode = 'amount')}>
              {$t('quant.size.amount')}
            </button>
          </span>
        </span>
        {#if riskMode === 'pct'}
          <input type="number" min="0" step="0.1" bind:value={riskPct} />
        {:else}
          <input type="number" min="0" step="10" bind:value={riskAmount} />
        {/if}
      </label>

      <label>
        <span>{$t('quant.size.entry')}</span>
        <input type="number" min="0" step="0.01" bind:value={entry} />
      </label>
      <label>
        <span>{$t('quant.size.stop')}</span>
        <input type="number" min="0" step="0.01" bind:value={stop} />
      </label>

      <label class="opt">
        <span><input type="checkbox" bind:checked={useLeverage} /> {$t('quant.size.leverage')}</span>
        <input type="number" min="1" step="0.5" bind:value={leverage} disabled={!useLeverage} />
      </label>
      <label class="opt">
        <span><input type="checkbox" bind:checked={useTarget} /> {$t('quant.size.target')}</span>
        <input type="number" min="0" step="0.01" bind:value={target} disabled={!useTarget} />
      </label>
    </div>

    <ErrorText error={error} copyable />

    {#if result}
      <div class="out">
        <div class="big" class:neg={result.quantity <= 0}>
          <span class="lbl">{$t('quant.size.positionSize')}</span>
          <span class="v">{fmtNum(result.quantity, 4)}</span>
          <span class="unit">{$t('quant.size.units')}</span>
        </div>
        <div class="stats">
          <div><span>{$t('quant.size.notional')}</span><b>{fmtNum(result.notional, 2)}</b></div>
          <div><span>{$t('quant.size.riskAmount')}</span><b>{fmtNum(result.risk_amount, 2)}</b></div>
          <div><span>{$t('quant.size.riskOfStack')}</span><b>{fmtRatioPct(result.risk_fraction, 2)}</b></div>
          <div><span>{$t('quant.size.exposure')}</span><b>{fmtRatioPct(result.exposure_fraction, 1)}</b></div>
          <div><span>{$t('quant.size.stopDistance')}</span><b>{fmtNum(result.stop_distance, 4)}</b></div>
          {#if result.margin_required != null}
            <div><span>{$t('quant.size.marginNeeded')}</span><b>{fmtNum(result.margin_required, 2)}</b></div>
          {/if}
          {#if result.reward_risk != null}
            <div><span>{$t('quant.size.rewardRisk')}</span><b>{fmtNum(result.reward_risk, 2)}</b></div>
          {/if}
          {#if result.reward_amount != null}
            <div><span>{$t('quant.size.rewardAmount')}</span><b>{fmtNum(result.reward_amount, 2)}</b></div>
          {/if}
        </div>
        {#each result.warnings as w (w)}
          <p class="warn"><Icon name="alert-triangle" size={12} /> {w}</p>
        {/each}
      </div>
    {/if}
  </section>

  <!-- ── Derive stop from an asset ──────────────────────────────────────── -->
  <section class="asset">
    <h3>{$t('quant.size.suggestStopTitle')}</h3>
    <p class="muted small">
      {$t('quant.size.suggestStopBody')}
    </p>
    {#if datasets.length}
      <DatasetPicker bind:value={dsId} {datasets} />
    {:else}
      <p class="muted small">{$t('quant.size.noDatasets')}</p>
    {/if}

    <ErrorText error={sigError} copyable />

    {#if sigBusy}
      <p class="muted small">{$t('quant.size.analyzing')}</p>
    {:else if sig}
      <div class="sig-head">
        <div class="sig-title-row">
          <span class="title">{sig.ticker} · {sig.timeframe}</span>
          <button class="use-last" onclick={useLastAsEntry} title={$t('quant.size.copyLastCloseTitle')}>
            {$t('quant.size.useLastAsEntry')}
          </button>
        </div>
        <span class="muted small">
          {$t('quant.size.signalsSummary', {
            hv: fmtRatioPct(sig.signals.hv_period, 2),
            atr: fmtNum(sig.signals.atr, 4),
            last: fmtNum(sig.signals.last_close, 4)
          })}
        </span>
        {#if entry > 0 && sig.signals.last_close > 0 && Math.abs(entry / sig.signals.last_close - 1) > 0.2}
          <span class="mismatch small">
            {$t('quant.size.entryMismatch')}
          </span>
        {/if}
      </div>
      <div class="sugg">
        {#each sig.signals.suggestions as s (s.key)}
          <button class="pill" onclick={() => applyStop(s)} title={$t('quant.size.setAsStopTitle')}>
            <span class="pill-lbl">{s.label}</span>
            <span class="pill-val">
              {$t('quant.size.stopSuggestion', { stop: fmtNum(s.stop_price, 4), pct: fmtRatioPct(s.distance_pct, 2) })}
            </span>
          </button>
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .wrap {
    display: grid;
    align-items: start;
  }
  @container quant-page (max-width: 760px) {
    .wrap {
      grid-template-columns: 1fr;
    }
  }
  .calc,
  .asset {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .asset {
    padding-left: var(--space-4);
  }
  .side-toggle {
    display: flex;
  }
  .side-toggle button {
    flex: 1;
    border-bottom: var(--active-rule) solid transparent;
    padding: var(--space-2);
    cursor: pointer;
  }
  .side-toggle button.active {
    border-bottom-color: var(--accent);
  }
  .grid {
    display: grid;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--fs-body);
    color: var(--muted);
  }
  label > span {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .risk-modes {
    margin-left: auto;
    display: flex;
    gap: 2px;
  }
  .risk-modes button {
    border-bottom: var(--active-rule) solid transparent;
    cursor: pointer;
  }
  .risk-modes button.active {
    border-bottom-color: var(--accent);
  }
  .opt span {
    font-size: var(--fs-body);
  }
  .big {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .big .lbl {
    width: 100%;
  }
  .big .v {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    font-weight: var(--fw-medium);
  }
  .big .unit {
    color: var(--muted);
    font-size: var(--fs-body);
  }
  .stats {
    display: grid;
    margin-top: var(--space-3);
  }
  .stats div {
    display: flex;
    flex-direction: column;
  }
  .stats b {
    font-variant-numeric: tabular-nums;
  }
  .warn {
    color: var(--amber-text, var(--amber));
    font-size: var(--fs-body);
  }
  .sig-head {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .sig-title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .use-last {
    padding: 2px var(--space-2);
    cursor: pointer;
  }
  .use-last:hover {
    border-color: var(--border-control);
    background: var(--surface-2);
  }
  .mismatch {
    margin-top: var(--space-1);
    line-height: 1.35;
  }
  .sugg {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .pill {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    color: var(--text);
    padding: var(--space-2) var(--space-3);
    cursor: pointer;
    text-align: left;
  }
  .pill:hover {
    border-color: var(--border-control);
  }
  .pill-lbl {
    font-size: var(--fs-body);
    font-weight: var(--fw-medium);
  }
  .pill-val {
    font-size: var(--fs-body);
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--fs-body);
  }

  .calc, .asset, label, label > span {
    min-width: 0;
  }
  label > span {
    min-height: 24px;
    flex-wrap: wrap;
  }
  .grid input[type='number'] {
    width: 100%;
    min-width: 0;
  }
  .side-toggle button {
    min-height: var(--control-h);
  }
  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .sig-title-row {
    flex-wrap: wrap;
  }
  .pill {
    height: auto;
    white-space: normal;
  }
  @container quant-page (max-width: 760px) {
    .asset {
      border-left: 0;
      padding-left: 0;
      border-top: var(--hairline) solid var(--border);
      padding-top: var(--space-4);
    }
  }
  /* Touch: the small risk-unit switch and the signal shortcut keep a 44px target. */
  @media (max-width: 767px), (hover: none) {
    .risk-modes button,
    .use-last {
      min-height: 44px;
      padding: 0 var(--space-3);
    }
  }
  @media (max-width: 767px) {
    .stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .stats div {
      min-width: 0;
      overflow-wrap: anywhere;
    }
  }
  @container quant-page (max-width: 380px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }


  /* ── Design V2, a live calculator in template B (QUANT.md §2 B): side and inputs as the 320px
     settings column (one surface, sections split by hairlines, fields filled with focus C),
     the outputs beside it (headline tile, figures as a tile grid, warnings on warn soft); the
     stop-from-an-asset helper under them as its own widget. No Run button, it stays live. */
  :global(:root) .wrap {
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }
  :global(:root) .calc {
    display: grid;
    grid-template-columns: 320px minmax(0, 1fr);
    gap: 0 var(--space-3);
    align-items: start;
  }
  :global(:root) .side-toggle {
    grid-column: 1;
    grid-row: 1;
    gap: 2px;
    margin: 0;
    padding: 14px var(--space-4) 12px;
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    clip-path: inset(-2px -2px 0 -2px);
  }
  :global(:root) .side-toggle button,
  :global(:root) .risk-modes button {
    height: 30px;
    border: none;
    border-radius: 7px;
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-size: 12.5px;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .side-toggle button.active,
  :global(:root) .risk-modes button.active {
    border: none;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .risk-modes {
    padding: 2px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  :global(:root) .risk-modes button {
    height: 22px;
    padding: 0 var(--space-2);
    background: transparent;
    font-size: var(--text-11);
  }
  :global(:root) .side-toggle button:focus-visible,
  :global(:root) .risk-modes button:focus-visible {
    outline: none;
    background: var(--focus-bg);
  }
  :global(:root) .grid {
    grid-column: 1;
    grid-row: 2;
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
    padding: 0 0 var(--space-2);
    border-radius: 0 0 var(--radius-lg) var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    clip-path: inset(0 -2px -4px -2px);
  }
  :global(:root) .grid label {
    gap: 6px;
    padding: 12px var(--space-4);
    box-shadow: inset 0 1px 0 var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
  }
  :global(:root) input[type='number'] {
    height: 36px;
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    box-shadow: none;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    text-align: right;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) input[type='number']:focus {
    outline: none;
    border: none;
    box-shadow: none;
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) input[type='number']:disabled {
    color: var(--text-muted);
    opacity: 0.6;
  }
  :global(:root) .calc > :global(.ui-error),
  :global(:root) .out {
    grid-column: 2;
    grid-row: 1 / span 2;
  }
  :global(:root) .calc > :global(.ui-error) {
    grid-row: 1;
    align-self: start;
  }
  :global(:root) .out {
    gap: var(--space-3);
  }
  :global(:root) .big {
    padding: 14px var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .big .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .big .v {
    color: var(--text-primary);
    font-size: 28px;
    letter-spacing: -0.03em;
  }
  :global(:root) .big.neg .v {
    color: var(--down);
  }
  :global(:root) .stats {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 160px), 1fr));
    gap: 0;
    overflow: hidden;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    clip-path: inset(0 1px 1px 0 round var(--radius-lg));
  }
  :global(:root) .stats div {
    gap: var(--space-1);
    padding: 12px var(--space-4);
    border: none;
    background: transparent;
    box-shadow: inset -1px 0 0 var(--border-subtle), inset 0 -1px 0 var(--border-subtle);
    color: var(--text-muted);
    font-size: var(--text-12);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .stats b {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 18px;
    font-weight: var(--weight-medium);
  }
  :global(:root) .out .warn {
    padding: 10px 14px;
    border-radius: 10px;
    background: var(--warn-bg);
    color: var(--warn);
    font-size: var(--text-12);
  }
  :global(:root) .asset {
    padding: var(--space-4);
    border-left: none;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .asset h3 {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .asset .muted {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .use-last {
    height: 28px;
    border: none;
    border-radius: 8px;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-primary);
    font-size: var(--text-12);
  }
  :global(:root) .pill {
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .pill:hover,
  :global(:root) .pill:focus-visible {
    outline: none;
    background: var(--focus-bg);
  }
  :global(:root) .pill-val {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  :global(:root) .mismatch {
    color: var(--warn);
  }
  :global(:root) .sig-head .title {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 15px;
    font-weight: var(--weight-semibold);
  }
  @container quant-page (max-width: 900px) {
    :global(:root) .calc {
      grid-template-columns: minmax(0, 1fr);
    }
    :global(:root) .calc > :global(.ui-error),
    :global(:root) .out {
      grid-column: 1;
      grid-row: auto;
      margin-top: var(--space-3);
    }
  }
</style>
