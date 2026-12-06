<script>
  // Full chart settings sheet, one category at a time: candles, scales, canvas, trading, data.
  // Edits the shared `settings` object (bindable) live; the parent persists it. A colour left
  // blank follows the theme, and its reset button puts it back there.
  import Modal from '$lib/ui/Modal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import Button from '$lib/ui/Button.svelte';
  import { t } from '$lib/i18n';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { DEFAULT_SETTINGS, LINE_STYLES, STYLE_KEYS } from './settings.js';

  // `settings`: one chart's style (bindable). `global` / `onglobal`: the settings every chart
  // shares (the Data tab), written through the page rather than into the chart's own copy.
  // `tickMissing`: the charted instrument has no tick size filled, so a result in ticks has
  // nothing to divide by; `onfilltick` opens its facts to fill it.
  let { open = $bindable(false), settings = $bindable(), global = {}, onglobal, tickMissing = false, onfilltick } = $props();

  const CATEGORIES = [
    { id: 'symbol', icon: 'candlestick', keys: ['upColor', 'downColor', 'bodyOpacity', 'borderUpColor', 'borderDownColor', 'borderWidth', 'lineColor', 'lineWidth', 'volumeUpColor', 'volumeDownColor', 'volumeOpacity'] },
    { id: 'scales', icon: 'ruler', keys: ['scale', 'yAxisSide', 'axisTextColor', 'axisFontSize', 'lastPrice', 'lastPriceLine', 'lastLineStyle', 'lastLineColor', 'lastLineWidth', 'countdown', 'indicatorTags', 'prevClose', 'bidAsk', 'bidColor', 'askColor'] },
    { id: 'canvas', icon: 'grid', keys: ['bgColor', 'grid', 'gridV', 'gridColor', 'gridWidth', 'gridStyle', 'crosshair', 'crosshairColor', 'crosshairWidth', 'crosshairStyle', 'crosshairTags', 'tooltip', 'daySeparators'] },
    { id: 'trading', icon: 'briefcase', keys: ['posPnl', 'posLine', 'posSide', 'posQty', 'ordLine', 'ordSide', 'ordQty', 'fills', 'markLongColor', 'markShortColor'] },
    { id: 'data', icon: 'database', keys: ['autosaveData'] }
  ];
  let cat = $state('symbol');

  // A chart saved before a setting existed has no value for it, and a control bound to a
  // missing key refuses to render. On opening, each missing key takes what the chart shows
  // now: the shared setting, else the default.
  $effect(() => {
    if (!open || !settings) return;
    const missing = STYLE_KEYS.filter((k) => settings[k] === undefined);
    if (missing.length) settings = { ...settings, ...Object.fromEntries(missing.map((k) => [k, global[k] ?? DEFAULT_SETTINGS[k]])) };
  });

  // What a blank colour resolves to, so the native swatch (which needs a concrete hex)
  // shows the colour actually drawn.
  const theme = $derived(chartColors());
  const fallback = $derived({
    upColor: theme.green,
    downColor: theme.red,
    borderUpColor: settings.upColor || theme.green,
    borderDownColor: settings.downColor || theme.red,
    lineColor: theme.accent,
    volumeUpColor: theme.green,
    volumeDownColor: theme.red,
    lastLineColor: settings.upColor || theme.green,
    axisTextColor: theme.dim,
    bgColor: theme.bg,
    gridColor: theme.gridLine,
    crosshairColor: theme.muted,
    markLongColor: theme.accent,
    markShortColor: theme.red,
    bidColor: theme.accent,
    askColor: theme.red
  });
  const hex = (v) => (/^#[0-9a-f]{6}$/i.test(v ?? '') ? v : '#888888');

  const styleOpts = $derived(
    LINE_STYLES.map((v) => ({ value: v, label: $t(`histviz.settings.line${v[0].toUpperCase()}${v.slice(1)}`) }))
  );
  const widthOpts = (list) => list.map((w) => ({ value: w, label: `${w} px` }));

  function resetCategory() {
    const keys = CATEGORIES.find((c) => c.id === cat)?.keys ?? [];
    if (cat === 'data') {
      onglobal?.(Object.fromEntries(keys.map((k) => [k, DEFAULT_SETTINGS[k]])));
      return;
    }
    const next = { ...settings };
    for (const k of keys) next[k] = DEFAULT_SETTINGS[k];
    settings = next;
  }
  /** Back to the defaults, this chart's style only. */
  const resetAll = () =>
    (settings = { ...settings, ...Object.fromEntries(STYLE_KEYS.map((k) => [k, DEFAULT_SETTINGS[k]])) });
</script>

{#snippet color(key, label)}
  <div class="row">
    <span class="lbl">{$t(`histviz.settings.${label}`)}</span>
    <span class="ctl">
      <input
        type="color"
        aria-label={$t(`histviz.settings.${label}`)}
        value={hex(settings[key] || fallback[key])}
        oninput={(e) => (settings[key] = e.currentTarget.value)}
      />
      <button
        class="reset"
        hidden={!settings[key]}
        title={$t('histviz.settings.useTheme')}
        aria-label={$t('histviz.settings.useTheme')}
        onclick={() => (settings[key] = '')}><Icon name="refresh-cw" size={12} /></button
      >
    </span>
  </div>
{/snippet}

{#snippet select(key, label, options)}
  <div class="row">
    <span class="lbl">{$t(`histviz.settings.${label}`)}</span>
    <span class="ctl">
      <Dropdown bind:value={settings[key]} ariaLabel={$t(`histviz.settings.${label}`)} float {options} />
    </span>
  </div>
{/snippet}

{#snippet range(key, label, min, max, step, unit)}
  <div class="row">
    <span class="lbl">{$t(`histviz.settings.${label}`)}</span>
    <span class="ctl">
      <input
        type="range"
        {min}
        {max}
        {step}
        value={settings[key]}
        aria-label={$t(`histviz.settings.${label}`)}
        oninput={(e) => (settings[key] = Number(e.currentTarget.value))}
      />
      <span class="num">{settings[key]}{unit}</span>
    </span>
  </div>
{/snippet}

{#snippet toggle(key, label, disabled = false, sub = false)}
  <label class="toggle" class:sub class:disabled>
    <input type="checkbox" bind:checked={settings[key]} {disabled} />
    <span>{$t(`histviz.settings.${label}`)}</span>
  </label>
{/snippet}

<!-- XL (settings with many sections). -->
<Modal bind:open title={$t('histviz.settings.title')} size="wide">
  <div class="sheet">
    <nav class="cats" aria-label={$t('histviz.settings.title')}>
      {#each CATEGORIES as c (c.id)}
        <button class:active={cat === c.id} aria-current={cat === c.id} onclick={() => (cat = c.id)}>
          <Icon name={c.icon} size={14} />
          <span>{$t(`histviz.settings.cat.${c.id}`)}</span>
        </button>
      {/each}
    </nav>

    <div class="body">
      {#if cat === 'symbol'}
        <p class="grp">{$t('histviz.settings.groupBody')}</p>
        {@render color('upColor', 'upColor')}
        {@render color('downColor', 'downColor')}
        {@render range('bodyOpacity', 'opacity', 0, 100, 5, '%')}
        <p class="grp">{$t('histviz.settings.groupBorders')}</p>
        {@render color('borderUpColor', 'upColor')}
        {@render color('borderDownColor', 'downColor')}
        {@render select('borderWidth', 'width', widthOpts([1, 2, 3]))}
        <p class="grp">{$t('histviz.settings.groupLine')}</p>
        {@render color('lineColor', 'color')}
        {@render select('lineWidth', 'width', widthOpts([1, 1.5, 2, 3, 4]))}
        <p class="grp">{$t('histviz.chart.volume')}</p>
        {@render color('volumeUpColor', 'upColor')}
        {@render color('volumeDownColor', 'downColor')}
        {@render range('volumeOpacity', 'opacity', 0, 100, 5, '%')}
      {:else if cat === 'scales'}
        <p class="grp">{$t('histviz.settings.priceScale')}</p>
        {@render select('scale', 'scaleType', [
          { value: 'linear', label: $t('histviz.settings.linear') },
          { value: 'log', label: $t('histviz.settings.logarithmic') }
        ])}
        {@render select('yAxisSide', 'axisSide', [
          { value: 'left', label: $t('histviz.settings.left') },
          { value: 'right', label: $t('histviz.settings.right') }
        ])}
        {@render color('axisTextColor', 'textColor')}
        {@render select('axisFontSize', 'fontSize', widthOpts([9, 10, 11, 12, 13, 14]))}
        <p class="grp">{$t('histviz.settings.groupLastPrice')}</p>
        {@render toggle('lastPrice', 'lastPrice')}
        {@render toggle('lastPriceLine', 'lastPriceLine', !settings.lastPrice, true)}
        {#if settings.lastPrice && settings.lastPriceLine}
          {@render select('lastLineStyle', 'lastLineStyle', styleOpts)}
          {@render select('lastLineWidth', 'lastLineWidth', widthOpts([1, 2, 3, 4]))}
          {@render color('lastLineColor', 'lastLineColor')}
        {/if}
        {@render toggle('countdown', 'countdown', !settings.lastPrice, true)}
        <p class="grp">{$t('histviz.settings.groupLevels')}</p>
        {@render toggle('indicatorTags', 'indicatorTags')}
        {@render toggle('prevClose', 'prevClose')}
        {@render toggle('bidAsk', 'bidAsk')}
        <p class="hint">{$t('histviz.settings.bidAskHint')}</p>
        {#if settings.bidAsk}
          {@render color('bidColor', 'bidColor')}
          {@render color('askColor', 'askColor')}
        {/if}
      {:else if cat === 'canvas'}
        <p class="grp">{$t('histviz.settings.groupBackground')}</p>
        {@render color('bgColor', 'color')}
        <p class="grp">{$t('histviz.settings.groupGrid')}</p>
        {@render toggle('grid', 'gridH')}
        {@render toggle('gridV', 'gridV')}
        {@render color('gridColor', 'color')}
        {@render select('gridWidth', 'width', widthOpts([0.5, 1, 2]))}
        {@render select('gridStyle', 'lineStyle', styleOpts)}
        <p class="grp">{$t('histviz.settings.crosshair')}</p>
        {@render toggle('crosshair', 'crosshair')}
        {@render toggle('crosshairTags', 'crosshairTags', !settings.crosshair, true)}
        {@render color('crosshairColor', 'color')}
        {@render select('crosshairWidth', 'width', widthOpts([1, 2, 3]))}
        {@render select('crosshairStyle', 'lineStyle', styleOpts)}
        <p class="grp">{$t('histviz.settings.groupOverlay')}</p>
        {@render toggle('tooltip', 'tooltip')}
        {@render toggle('daySeparators', 'daySeparators')}
      {:else if cat === 'trading'}
        <p class="grp">{$t('histviz.settings.groupPosition')}</p>
        {@render select('posPnl', 'posPnl', [
          { value: 'off', label: $t('histviz.settings.pnlOff') },
          { value: 'pct', label: $t('histviz.settings.pnlPct') },
          { value: 'points', label: $t('histviz.settings.pnlPoints') },
          { value: 'ticks', label: $t('histviz.settings.pnlTicks') },
          { value: 'value', label: $t('histviz.settings.pnlValue') }
        ])}
        {#if settings.posPnl === 'ticks' && tickMissing}
          <p class="hint warn" role="status">
            <Icon name="alert-triangle" size={12} />
            {$t('histviz.settings.tickMissing')}
            <button type="button" class="link" onclick={() => onfilltick?.()}>{$t('histviz.settings.tickFill')}</button>
          </p>
        {/if}
        {@render select('posLine', 'tradeLine', [
          { value: 'full', label: $t('histviz.settings.lineFull') },
          { value: 'tight', label: $t('histviz.settings.lineTight') },
          { value: 'scale', label: $t('histviz.settings.lineScale') }
        ])}
        {@render toggle('posSide', 'showSide')}
        {@render toggle('posQty', 'showQty')}
        <p class="grp">{$t('histviz.settings.groupOrder')}</p>
        {@render select('ordLine', 'tradeLine', [
          { value: 'full', label: $t('histviz.settings.lineFull') },
          { value: 'tight', label: $t('histviz.settings.lineTight') },
          { value: 'scale', label: $t('histviz.settings.lineScale') }
        ])}
        {@render toggle('ordSide', 'showSide')}
        {@render toggle('ordQty', 'showQty')}
        <p class="grp">{$t('histviz.settings.groupFills')}</p>
        {@render toggle('fills', 'fills')}
        {@render color('markLongColor', 'markLong')}
        {@render color('markShortColor', 'markShort')}
        <p class="hint">{$t('histviz.settings.tradeHint')}</p>
      {:else}
        <p class="grp">{$t('histviz.settings.groupData')}</p>
        <label class="toggle">
          <input
            type="checkbox"
            checked={!!global.autosaveData}
            onchange={(e) => onglobal?.({ autosaveData: e.currentTarget.checked })}
          />
          <span>{$t('histviz.settings.autosaveData')}</span>
        </label>
        <p class="hint">{$t('histviz.settings.autosaveDataHint')}</p>
      {/if}
    </div>
  </div>

  {#snippet footerStart()}
    <Button variant="ghost" onclick={resetAll}>
      {$t('histviz.settings.resetAll')}
    </Button>
    <Button variant="ghost" onclick={resetCategory}>{$t('histviz.settings.resetCategory')}</Button>
  {/snippet}
  {#snippet footer()}
    <Button variant="primary" onclick={() => (open = false)}>{$t('histviz.settings.done')}</Button>
  {/snippet}
</Modal>

<style>
  .sheet {
    display: grid;
  }
  .cats {
    display: flex;
    flex-direction: column;
  }
  .cats button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    background: transparent;
    border: none;
    text-align: left;
    cursor: pointer;
  }
  .body {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .grp {
    text-transform: uppercase;
  }
  .row {
    display: grid;
    align-items: center;
  }
  .ctl {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .ctl :global(.dd) {
    flex: 1;
    min-width: 0;
  }
  .ctl input[type='range'] {
    flex: 1;
    min-width: 0;
  }
  .num {
    min-width: 40px;
    text-align: right;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    cursor: pointer;
  }
  .toggle.sub {
    margin-left: var(--space-4);
  }
  .toggle.disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .hint {
    line-height: 1.35;
  }
  .hint.warn :global(svg) {
    vertical-align: -2px;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-link);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  /* Reserved slot: hidden, never removed, so the row keeps its width. */
  .reset {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    cursor: pointer;
  }
  .reset[hidden] {
    display: inline-flex;
    visibility: hidden;
    pointer-events: none;
  }

  /* ───────── Design V2 (MODALS.md, XL): side nav, sections with hairlines, setting rows ───────── */
  :global(:root) .sheet {
    --control-h: 36px;
    grid-template-columns: 200px minmax(0, 1fr);
    gap: var(--space-6);
    min-height: 480px;
  }
  :global(:root) .cats {
    gap: 2px;
    padding-right: var(--space-4);
    border-right: none;
    box-shadow: inset -1px 0 0 var(--border-subtle);
  }
  :global(:root) .cats button {
    height: 36px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .cats button:hover {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  :global(:root) .cats button.active {
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .cats button.active :global(svg) {
    color: var(--text-link);
  }
  :global(:root) .body {
    gap: 0;
  }
  /* A group title opens a section: hairline above, small caps. */
  :global(:root) .grp {
    margin: var(--space-3) 0 var(--space-1);
    padding-top: var(--space-4);
    color: var(--text-muted);
    font-family: inherit;
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    letter-spacing: 0.06em;
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  :global(:root) .grp:first-child {
    margin-top: 0;
    padding-top: var(--space-1);
    box-shadow: none;
  }
  :global(:root) .row {
    grid-template-columns: minmax(0, 1fr) 260px;
    gap: var(--space-4);
    min-height: 44px;
    font-size: var(--text-13);
  }
  :global(:root) .lbl {
    color: var(--text-primary);
    font-size: 13.5px;
    font-weight: var(--weight-medium);
  }
  :global(:root) .ctl input[type='color'] {
    width: 48px;
    height: 32px;
    padding: 3px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    cursor: pointer;
  }
  :global(:root) .ctl input[type='range'] {
    accent-color: var(--primary);
  }
  :global(:root) .num {
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    font-variant-numeric: tabular-nums;
  }
  :global(:root) .toggle {
    min-height: 40px;
    color: var(--text-primary);
    font-size: 13.5px;
    font-weight: var(--weight-medium);
  }
  :global(:root) .toggle input {
    accent-color: var(--primary);
  }
  :global(:root) .toggle.sub {
    min-height: 32px;
    color: var(--text-secondary);
    font-size: var(--text-13);
    font-weight: var(--weight-regular);
  }
  :global(:root) .hint {
    margin: -2px 0 var(--space-2) 22px;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .hint.warn {
    color: var(--warn);
  }
  :global(:root) .reset {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-md);
    color: var(--text-muted);
  }
  :global(:root) .reset:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  @media (max-width: 640px) {
    .cats {
      flex-direction: row;
      overflow-x: auto;
      border-right: none;
      border-bottom: 1px solid var(--border);
    }
    :global(:root) .sheet {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-4);
      min-height: 0;
    }
    :global(:root) .cats {
      padding: 0 0 var(--space-2);
      box-shadow: inset 0 -1px 0 var(--border-subtle);
    }
    :global(:root) .cats button {
      flex: none;
    }
    :global(:root) .row {
      grid-template-columns: minmax(0, 1fr) 160px;
    }
  }
</style>
