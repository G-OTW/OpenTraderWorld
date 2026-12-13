<script>
  // Configures one side (long or short): its entry condition group, optional exit condition
  // group, stop-loss, take-profit, and signal-exit. Bound via $bindable so edits flow back
  // into the parent settings object. SL/TP are shown as percentages, stored as fractions.
  import SignalGroupEditor from './SignalGroupEditor.svelte';
  import { t } from '$lib/i18n';

  let { side = $bindable(), sideId = 'long', disabled = false, customIndicators = [] } = $props();

  const isLong = $derived(sideId === 'long');
  const label = $derived(isLong ? $t('backtest.side.long') : $t('backtest.side.short'));

  // SL/TP editors. A stop is either a percent (of avg entry) or an ATR multiple. The engine
  // reads the object form (`side.stop_loss`) when present, falling back to legacy `_pct`.
  // For pct we mirror into `stop_loss_pct` too, so old saved runs keep deserializing.
  const slKind = $derived(side.stop_loss?.kind ?? 'pct');
  const tpKind = $derived(side.take_profit?.kind ?? 'pct');

  // Display value: for pct show as a percentage (0.02 → 2); for atr show the raw multiple.
  // A stop is *enabled* when its object exists (or the legacy `_pct` is > 0). Disabling clears the
  // stored value to null (engine reads that as "no stop") while keeping the last display value in
  // `slVal`/`tpVal` so re-enabling restores it rather than starting from blank.
  let slVal = $state(0);
  let tpVal = $state(0);
  const slOn = $derived(side.stop_loss != null || (side.stop_loss_pct ?? 0) > 0);
  const tpOn = $derived(side.take_profit != null || (side.take_profit_pct ?? 0) > 0);
  // Fraction → percent without float noise (0.035 * 100 is 3.5000000000000004).
  const pct = (v) => Number((v * 100).toPrecision(12));
  $effect(() => {
    const sl = side.stop_loss;
    if (sl) slVal = sl.kind === 'pct' ? pct(sl.value ?? 0) : (sl.value ?? 0);
    else if ((side.stop_loss_pct ?? 0) > 0) slVal = pct(side.stop_loss_pct);
    const tp = side.take_profit;
    if (tp) tpVal = tp.kind === 'pct' ? pct(tp.value ?? 0) : (tp.value ?? 0);
    else if ((side.take_profit_pct ?? 0) > 0) tpVal = pct(side.take_profit_pct);
  });

  function writeStop(which, kind, displayVal) {
    const v = Number(displayVal) || 0;
    if (kind === 'pct') {
      const frac = v / 100;
      if (which === 'sl') {
        side.stop_loss = frac > 0 ? { kind: 'pct', value: frac, period: 0 } : null;
        side.stop_loss_pct = frac; // keep legacy mirror
      } else {
        side.take_profit = frac > 0 ? { kind: 'pct', value: frac, period: 0 } : null;
        side.take_profit_pct = frac;
      }
    } else {
      // ATR multiple; period default 14 (user can tune below).
      const cur = which === 'sl' ? side.stop_loss : side.take_profit;
      const obj = { kind: 'atr', value: v, period: cur?.period || 14 };
      if (which === 'sl') side.stop_loss = v > 0 ? obj : null;
      else side.take_profit = v > 0 ? obj : null;
    }
  }
  function setKind(which, kind) {
    const displayVal = which === 'sl' ? slVal : tpVal;
    writeStop(which, kind, displayVal);
  }
  // Enable/disable a stop without losing the typed value. Off → null (mirror 0). On → re-apply the
  // remembered display value, defaulting to a sensible non-zero so it actually takes effect.
  function toggleStop(which, on) {
    if (!on) {
      if (which === 'sl') {
        side.stop_loss = null;
        side.stop_loss_pct = 0;
      } else {
        side.take_profit = null;
        side.take_profit_pct = 0;
      }
      return;
    }
    const kind = which === 'sl' ? slKind : tpKind;
    let display = which === 'sl' ? slVal : tpVal;
    if (!(Number(display) > 0)) {
      display = kind === 'pct' ? (which === 'sl' ? 2 : 4) : 2; // defaults: 2%/4% or 2× ATR
      if (which === 'sl') slVal = display;
      else tpVal = display;
    }
    writeStop(which, kind, display);
  }
  function setPeriod(which, period) {
    const cur = which === 'sl' ? side.stop_loss : side.take_profit;
    if (cur?.kind === 'atr') {
      const obj = { ...cur, period: Math.max(1, Number(period) || 14) };
      if (which === 'sl') side.stop_loss = obj;
      else side.take_profit = obj;
    }
  }

  // Trailing stop. Two extra steps over SL/TP: `activate_pct` holds the trail off the book until
  // the trade is that far in profit, `breakeven_pct` moves the stop to the entry. A distance is a
  // percent of the extreme or a raw price distance (points, pips, currency) and nothing else: a
  // distance that reads an indicator is an indicator, so an ATR trail is an exit condition.
  // Percent fields are shown as percentages and stored as fractions.
  // An older strategy may carry the ATR kind the engine no longer accepts: show it as a percent
  // so the segment has a lit button, and the first edit writes a kind the run will take.
  const trKind = $derived(side.trailing_stop?.kind === 'abs' ? 'abs' : 'pct');
  const trOn = $derived(side.trailing_stop != null);
  let trVal = $state(0);
  let trAct = $state(0);
  let trBe = $state(0);
  $effect(() => {
    const tr = side.trailing_stop;
    if (!tr) return;
    trVal = trKind === 'pct' ? (tr.value ?? 0) * 100 : (tr.value ?? 0);
    trAct = (tr.activate_pct ?? 0) * 100;
    trBe = (tr.breakeven_pct ?? 0) * 100;
  });

  function writeTrail(kind = trKind, value = trVal, act = trAct, be = trBe) {
    const v = Number(value) || 0;
    side.trailing_stop = {
      kind,
      // A percent trails a fraction of the extreme; abs carries its number as typed.
      value: kind === 'pct' ? v / 100 : v,
      activate_pct: (Number(act) || 0) / 100,
      breakeven_pct: (Number(be) || 0) / 100
    };
  }
  function toggleTrail(on) {
    if (!on) {
      side.trailing_stop = null;
      return;
    }
    if (!(Number(trVal) > 0)) trVal = 2; // 2% or 2 points
    writeTrail();
  }
</script>

<fieldset class="side" class:short={!isLong} {disabled}>
  <legend><span class="dot"></span>{label}</legend>

  <SignalGroupEditor
    bind:group={side.entry}
    title={$t('backtest.side.entryWhen')}
    defaultOp={isLong ? 'crosses_above' : 'crosses_below'}
    {customIndicators}
  />

  <SignalGroupEditor
    bind:group={side.exit}
    title={$t('backtest.side.exitWhen')}
    defaultOp={isLong ? 'crosses_below' : 'crosses_above'}
    emptyHint={$t('backtest.side.noExitRulesHint')}
    {customIndicators}
  />

  <div class="risk">
    <div class="stop-field" class:off={!slOn}>
      <div class="stop-head">
        <label class="stop-toggle">
          <input type="checkbox" class="bt-cb" checked={slOn} onchange={(e) => toggleStop('sl', e.target.checked)} />
          <span>{$t('backtest.side.stopLoss')}</span>
        </label>
        <div class="kind-seg bt-useg">
          <button type="button" class:on={slKind === 'pct'} disabled={!slOn} onclick={() => setKind('sl', 'pct')}>%</button>
          <button type="button" class:on={slKind === 'atr'} disabled={!slOn} onclick={() => setKind('sl', 'atr')}>ATR</button>
        </div>
      </div>
      <span class="unit">
        <input type="number" min="0" step="0.1" bind:value={slVal} disabled={!slOn}
          onchange={() => writeStop('sl', slKind, slVal)} />
        <span class="u">{slKind === 'pct' ? '%' : '×'}</span>
      </span>
      {#if slKind === 'atr' && slOn}
        <input class="period" type="number" min="1" step="1" value={side.stop_loss?.period ?? 14}
          onchange={(e) => setPeriod('sl', e.target.value)} title={$t('backtest.side.atrPeriod')} />
      {/if}
    </div>
    <div class="stop-field" class:off={!tpOn}>
      <div class="stop-head">
        <label class="stop-toggle">
          <input type="checkbox" class="bt-cb" checked={tpOn} onchange={(e) => toggleStop('tp', e.target.checked)} />
          <span>{$t('backtest.side.takeProfit')}</span>
        </label>
        <div class="kind-seg bt-useg">
          <button type="button" class:on={tpKind === 'pct'} disabled={!tpOn} onclick={() => setKind('tp', 'pct')}>%</button>
          <button type="button" class:on={tpKind === 'atr'} disabled={!tpOn} onclick={() => setKind('tp', 'atr')}>ATR</button>
        </div>
      </div>
      <span class="unit">
        <input type="number" min="0" step="0.1" bind:value={tpVal} disabled={!tpOn}
          onchange={() => writeStop('tp', tpKind, tpVal)} />
        <span class="u">{tpKind === 'pct' ? '%' : '×'}</span>
      </span>
      {#if tpKind === 'atr' && tpOn}
        <input class="period" type="number" min="1" step="1" value={side.take_profit?.period ?? 14}
          onchange={(e) => setPeriod('tp', e.target.value)} title={$t('backtest.side.atrPeriod')} />
      {/if}
    </div>
  </div>

  <div class="stop-field trail" class:off={!trOn}>
    <div class="stop-head">
      <label class="stop-toggle">
        <input type="checkbox" class="bt-cb" checked={trOn} onchange={(e) => toggleTrail(e.target.checked)} />
        <span>{$t('backtest.side.trailingStop')}</span>
      </label>
      <div class="kind-seg bt-useg">
        <button type="button" class:on={trKind === 'pct'} disabled={!trOn} onclick={() => writeTrail('pct')}>%</button>
        <button type="button" class:on={trKind === 'abs'} disabled={!trOn} onclick={() => writeTrail('abs')}>abs</button>
      </div>
    </div>
    <div class="trail-row">
      <label class="mini">
        <span>{$t('backtest.side.trailDistance')}</span>
        <span class="unit">
          <input type="number" min="0" step="0.1" bind:value={trVal} disabled={!trOn}
            onchange={() => writeTrail()} />
          <span class="u">{trKind === 'pct' ? '%' : 'pts'}</span>
        </span>
      </label>
      <label class="mini">
        <span>{$t('backtest.side.trailActivate')}</span>
        <span class="unit">
          <input type="number" min="0" step="0.1" bind:value={trAct} disabled={!trOn}
            onchange={() => writeTrail()} title={$t('backtest.side.trailActivateHint')} />
          <span class="u">%</span>
        </span>
      </label>
      <label class="mini">
        <span>{$t('backtest.side.trailBreakeven')}</span>
        <span class="unit">
          <input type="number" min="0" step="0.1" bind:value={trBe} disabled={!trOn}
            onchange={() => writeTrail()} title={$t('backtest.side.trailBreakevenHint')} />
          <span class="u">%</span>
        </span>
      </label>
    </div>
    {#if trOn}
      <p class="hint">{$t('backtest.side.trailHint')}</p>
    {/if}
  </div>

  <label class="check">
    <input type="checkbox" class="bt-cb" bind:checked={side.exit_on_reverse} />
    {$t('backtest.side.exitOnReverseHint')}
  </label>
</fieldset>

<style>
  .side {
    border-left: 2px solid color-mix(in srgb, var(--side-color) 55%, transparent);
    display: flex;
    flex-direction: column;
    margin: 0;
  }
  .side[disabled] {
    opacity: 0.45;
  }
  legend {
    display: inline-flex;
    align-items: center;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--side-color);
  }
  .risk {
    display: grid;
    grid-template-columns: 1fr 1fr;
  }
  .stop-field {
    display: flex;
    flex-direction: column;
    font-size: var(--text-xs);
    color: var(--muted);
    min-width: 0;
  }
  .stop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .stop-toggle {
    display: inline-flex;
    align-items: center;
    cursor: pointer;
    user-select: none;
  }
  .stop-toggle input {
    accent-color: var(--accent);
    cursor: pointer;
  }
  /* When a stop is off, dim its value/period inputs but keep the checkbox fully legible. */
  .stop-field.off .unit,
  .stop-field.off .period,
  .stop-field.off .kind-seg {
    opacity: 0.4;
  }
  .kind-seg {
    display: inline-flex;
    background: var(--surface-2);
    border: var(--hairline) solid var(--border-control);
    border-radius: 0;
    padding: 1px;
  }
  .kind-seg button {
    border: none;
    background: transparent;
    color: var(--muted);
    font-size: 0.66rem;
    font-weight: var(--fw-medium);
    padding: 1px 7px;
    border-radius: 0;
    cursor: pointer;
  }
  .kind-seg button.on {
    background: color-mix(in srgb, var(--accent) 24%, transparent);
    color: var(--text);
  }
  .period {
    width: 100%;
    font-size: var(--text-xs);
  }
  /* The trail carries more knobs than SL/TP, so it takes its own full-width row and wraps its
     fields rather than squeezing into the two-column risk grid. */
  .trail-row {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(88px, 1fr));
    align-items: end;
  }
  .mini {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .stop-field.off .mini {
    opacity: 0.4;
  }
  .hint {
    margin: 0;
  }
  input[type='number']::-webkit-outer-spin-button,
  input[type='number']::-webkit-inner-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }
  input[type='number'] {
    -moz-appearance: textfield;
    appearance: textfield;
  }
  .unit {
    display: flex;
    align-items: center;
    padding-right: var(--space-2);
  }
  .unit:focus-within {
    border-color: var(--accent);
  }
  .unit input {
    flex: 1;
    min-width: 0;
    height: 100%;
  }
  .check {
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: var(--space-2);
  }
  /* ── Design V2: a sunken panel with a 3px top line in the side's colour, the side as a mono
     chip, filled fields with the unit inside, list checkboxes and unit toggles. */
  :global(:root) .side {
    --side-color: var(--up);
    --side-bg: var(--up-bg);
    gap: 14px;
    padding: 14px var(--space-4) var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-subtle);
    box-shadow: inset 0 3px 0 var(--side-color), inset 0 0 0 1px var(--border-subtle);
  }
  :global(:root) .side.short {
    --side-color: var(--down);
    --side-bg: var(--down-bg);
  }
  :global(:root) legend {
    float: left;
    align-self: flex-start;
    gap: 3px;
    padding: 0 6px;
    border-radius: 5px;
    background: var(--side-bg);
    color: var(--side-color);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    letter-spacing: 0;
    line-height: 19px;
    text-transform: none;
  }
  :global(:root) legend::before {
    content: '▲';
    font-size: 9px;
  }
  :global(:root) .side.short legend::before {
    content: '▼';
  }
  :global(:root) .dot {
    display: none;
  }
  :global(:root) .risk {
    gap: var(--space-3);
  }
  :global(:root) .stop-field {
    gap: var(--space-2);
  }
  :global(:root) .stop-toggle {
    gap: var(--space-2);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) .unit {
    height: 36px;
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .unit:focus-within {
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) .unit input,
  :global(:root) .unit input:focus {
    padding: 0;
    border: none !important;
    background: transparent !important;
    scale: none !important;
  }
  :global(:root) .u {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: 11.5px;
  }
  :global(:root) .period {
    height: 36px;
  }
  :global(:root) .trail-row {
    gap: var(--space-3);
  }
  :global(:root) .mini {
    gap: 6px;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .hint {
    color: var(--text-muted);
    font-size: var(--text-12);
    opacity: 1;
  }
  :global(:root) .check {
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  @media (prefers-reduced-motion: reduce) {
    :global(:root) .unit:focus-within {
      scale: none;
    }
  }

  @media (max-width: 767px) {
    .risk {
      grid-template-columns: minmax(0, 1fr);
    }
    .unit {
      height: 44px;
    }
    .period,
    .stop-toggle,
    .check {
      min-height: 44px;
    }
    .kind-seg button {
      min-width: 44px;
      min-height: 42px;
    }
  }
</style>
