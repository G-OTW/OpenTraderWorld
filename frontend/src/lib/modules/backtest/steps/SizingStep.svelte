<script>
  // Step 3 — how big each position is and what it costs. Sizing mode + account (capital,
  // leverage, pyramiding), portfolio limits when several assets are selected, then fees and
  // spread: the two knobs that decide whether a paper edge survives contact with a broker.
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import { SIZING_MODES, defaultSizing, sizingNeedsStop, sideHasStop } from '../api.js';
  import { t } from '$lib/i18n';
  import { stripPct } from './unit.js';
  import './form.css';

  let { settings = $bindable(), multi = false } = $props();

  function setSizingMode(mode) {
    settings.sizing = defaultSizing(mode);
  }

  // Risk-based sizing needs a stop on the side(s) in play — otherwise there is no risk to size.
  const hasStop = $derived(
    (settings.mode !== 'short' && sideHasStop(settings.long)) ||
      (settings.mode !== 'long' && sideHasStop(settings.short))
  );
  const stopMissing = $derived(sizingNeedsStop(settings.sizing) && !hasStop);

  function addTier() {
    const tiers = settings.sizing.tiers ?? [];
    const last = tiers[tiers.length - 1];
    settings.sizing.tiers = [...tiers, { above: (last?.above ?? 0) + 1000, value: last?.value ?? 1 }];
  }
  function removeTier(i) {
    settings.sizing.tiers = settings.sizing.tiers.filter((_, j) => j !== i);
  }

  const setOpt = (obj, key) => (e) => (obj[key] = e.target.value === '' ? null : Number(e.target.value));

  // Grid and DCA size themselves (ladder qty / budget, plan tranches) and never read sizing,
  // leverage, pyramiding or portfolio limits: only the signal engine gets those blocks.
  // A trailing "%" moves from the label into the field.
  const L = (key) => stripPct($t(key));
  const isSignals = $derived((settings.kind ?? 'signals') === 'signals');
  const isDca = $derived(settings.kind === 'dca');
</script>

<div class="bt-step">
  {#if isSignals}
  <div class="bt-block bt-sec">
    <div class="bt-sec-head"><span class="bt-cap">{$t('backtest.settings.sectionSizing')}</span></div>
    <div class="bt-sec-body">
    <div class="bt-grid">
      <div class="bt-field">{$t('backtest.settings.sizeBy')}
        <Dropdown
          value={settings.sizing.mode}
          onpick={setSizingMode}
          ariaLabel={$t('backtest.settings.sizeBy')}
          options={SIZING_MODES.map((m) => ({ value: m.id, label: m.label }))}
        />
      </div>

      {#if settings.sizing.mode === 'percent_equity'}
        <label class="bt-field">{$t('backtest.settings.percentInPct')}<input type="number" min="0" step="1" bind:value={settings.sizing.percent} /></label>
      {:else if settings.sizing.mode === 'fixed_qty'}
        <label class="bt-field">{$t('backtest.settings.quantityPerEntry')}<input type="number" min="0" step="any" bind:value={settings.sizing.qty} /></label>
      {:else if settings.sizing.mode === 'risk'}
        <label class="bt-field">{L('backtest.settings.riskPct')}<span class="bt-in"><input type="number" min="0" step="any" bind:value={settings.sizing.risk_pct} /><span class="bt-unit">%</span></span></label>
      {:else if settings.sizing.mode === 'equity_tiers'}
        <div class="bt-field">{$t('backtest.settings.tierMetric')}
          <Dropdown
            bind:value={settings.sizing.metric}
            ariaLabel={$t('backtest.settings.tierMetric')}
            options={[
              { value: 'qty', label: $t('backtest.settings.fixedQty') },
              { value: 'risk_pct', label: $t('backtest.settings.riskPct') },
              { value: 'percent_equity', label: $t('backtest.settings.percentOfEquity') }
            ]}
          />
        </div>
      {:else if settings.sizing.mode === 'kelly'}
        <label class="bt-field">{$t('backtest.settings.kellyFraction')}<input type="number" min="0" max="1" step="0.05" bind:value={settings.sizing.fraction} /></label>
        <label class="bt-field">{$t('backtest.settings.kellyWindow')}<input type="number" min="1" step="1" bind:value={settings.sizing.window} /></label>
        <label class="bt-field">{L('backtest.settings.kellyCap')}<span class="bt-in"><input type="number" min="0" step="any" bind:value={settings.sizing.cap_pct} /><span class="bt-unit">%</span></span></label>
        <label class="bt-field">{$t('backtest.settings.kellyWarmup')}<input type="number" min="0" step="any" bind:value={settings.sizing.warmup.percent} /></label>
      {/if}
    </div>

    {#if settings.sizing.mode === 'fixed_qty' && (settings.leverage ?? 1) > 1}
      <p class="bt-note">{$t('backtest.settings.qtyLeverageNote')}</p>
    {/if}
    {#if settings.sizing.mode === 'kelly'}
      <p class="bt-note">{$t('backtest.settings.kellyNote')}</p>
    {/if}

    {#if settings.sizing.mode === 'equity_tiers'}
      <div class="tiers">
        <div class="thead"><span>{$t('backtest.settings.tierAbove')}</span><span>{$t('backtest.settings.tierValue')}</span><span></span></div>
        {#each settings.sizing.tiers as tier, i (i)}
          <div class="trow">
            <input type="number" min="0" step="any" bind:value={tier.above} />
            <input type="number" min="0" step="any" bind:value={tier.value} />
            <button type="button" class="tdel" onclick={() => removeTier(i)} title={$t('common.remove')}>
              <Icon name="x" size={11} />
            </button>
          </div>
        {/each}
        <button type="button" class="tadd" onclick={addTier}><Icon name="plus" size={11} /> {$t('backtest.settings.tierAdd')}</button>
      </div>
      <p class="bt-note">{$t('backtest.settings.tierNote')}</p>
    {/if}

    {#if stopMissing}
      <p class="bt-warn"><Icon name="alert-triangle" size={12} /> {$t('backtest.settings.riskNeedsStop')}</p>
    {/if}
    </div>
  </div>
  {/if}

  {#if !isDca}
  <div class="bt-block bt-sec">
    <div class="bt-sec-head"><span class="bt-cap">{$t('backtest.step.accountCap')}</span></div>
    <div class="bt-sec-body">
    <div class="bt-grid">
      <label class="bt-field">{$t('backtest.settings.startingCapital')}<input type="number" min="0" step="any" bind:value={settings.starting_capital} /></label>
      {#if isSignals}
        <label class="bt-field">{$t('backtest.settings.leverage')}<span class="bt-in"><input type="number" min="1" step="any" bind:value={settings.leverage} /><span class="bt-unit">×</span></span></label>
        <label class="bt-field">{$t('backtest.settings.pyramiding')}
          <input type="number" min="1" max="20" step="1" bind:value={settings.pyramiding} title={$t('backtest.settings.pyramidingTitle')} />
        </label>
      {/if}
    </div>
    {#if isSignals && (settings.pyramiding ?? 1) > 1}
      <p class="bt-note">{$t('backtest.settings.pyramidingNote', { count: settings.pyramiding })}</p>
    {/if}
    </div>
  </div>
  {/if}

  {#if multi && isSignals}
    <div class="bt-block bt-sec">
      <div class="bt-sec-head">
        <span class="bt-cap">{$t('backtest.settings.portfolioLimits')}</span>
        <p class="bt-note bt-sec-d">{$t('backtest.settings.limitsNote')}</p>
      </div>
      <div class="bt-sec-body">
      <div class="bt-grid">
        <label class="bt-field">{$t('backtest.settings.maxOpen')}
          <input type="number" min="0" step="1" value={settings.risk.max_open_positions ?? ''} onchange={setOpt(settings.risk, 'max_open_positions')} />
        </label>
        <label class="bt-field">{L('backtest.settings.maxExposure')}
          <span class="bt-in"><input type="number" min="0" step="any" value={settings.risk.max_exposure_pct ?? ''} onchange={setOpt(settings.risk, 'max_exposure_pct')} /><span class="bt-unit">%</span></span>
        </label>
        <label class="bt-field">{L('backtest.settings.maxExposurePerAsset')}
          <span class="bt-in"><input type="number" min="0" step="any" value={settings.risk.max_exposure_per_asset_pct ?? ''} onchange={setOpt(settings.risk, 'max_exposure_per_asset_pct')} /><span class="bt-unit">%</span></span>
        </label>
      </div>
      </div>
    </div>
  {/if}

  <div class="bt-block bt-sec">
    <div class="bt-sec-head"><span class="bt-cap">{$t('backtest.settings.sectionCosts')}</span></div>
    <div class="bt-sec-body">
    <div class="bt-grid">
      <label class="bt-field">{$t('backtest.settings.feeAmount')}<input type="number" step="any" bind:value={settings.fees.amount} /></label>
      <div class="bt-field">{$t('backtest.settings.kind')}
        <Dropdown
          bind:value={settings.fees.amount_kind}
          ariaLabel={$t('backtest.settings.kind')}
          options={[
            { value: 'pct', label: $t('backtest.settings.pctOfNotional') },
            { value: 'fixed', label: $t('backtest.settings.fixed') }
          ]}
        />
      </div>
      <div class="bt-field">{$t('backtest.settings.per')}
        <Dropdown
          bind:value={settings.fees.per}
          ariaLabel={$t('backtest.settings.per')}
          options={[
            { value: 'trade', label: $t('backtest.settings.perTrade') },
            { value: 'unit', label: $t('backtest.settings.perUnit') }
          ]}
        />
      </div>
      <label class="bt-field">{L('backtest.settings.spreadPct')}
        <span class="bt-in"><input type="number" min="0" step="any" value={settings.spread_pct * 100}
          onchange={(e) => (settings.spread_pct = (Number(e.target.value) || 0) / 100)} /><span class="bt-unit">%</span></span>
      </label>
      {#if settings.execution && (settings.kind ?? 'signals') === 'signals'}
        <label class="bt-check">
          <input type="checkbox" class="bt-sw" role="switch" checked={settings.execution.maker_fee != null}
            onchange={(e) => (settings.execution.maker_fee = e.target.checked ? settings.fees.amount : null)} />
          {$t('backtest.exec.makerFee')}
        </label>
        {#if settings.execution.maker_fee != null}
          <label class="bt-field">{$t('backtest.exec.makerAmount')}
            <input type="number" step="any" bind:value={settings.execution.maker_fee} />
          </label>
        {/if}
      {/if}
    </div>
    {#if settings.execution?.use_quotes}
      <p class="bt-note">{$t('backtest.exec.spreadQuotes')}</p>
    {/if}
    </div>
  </div>
</div>

<style>
  .tiers {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-width: 420px;
  }
  .thead,
  .trow {
    display: grid;
    grid-template-columns: 1fr 1fr 24px;
    gap: var(--space-2);
    align-items: center;
  }
  .trow input {
    width: 100%;
    min-width: 0;
  }
  .tdel {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    padding: 3px;
  }
  .tadd {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    cursor: pointer;
    margin-top: 2px;
  }
  .tadd:hover {
    border-style: solid;
    color: var(--text);
  }
  /* Design V2: sentence-case heads, filled tier fields, ring add button, remove tile. */
  :global(:root) .thead span {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .tdel {
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 8px;
  }
  :global(:root) .tdel:hover {
    background: var(--bg-sunken);
    color: var(--down);
  }
  :global(:root) .tadd {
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
  :global(:root) .tadd:hover {
    background: var(--bg-subtle);
  }

  @media (max-width: 767px) {
    .tiers {
      max-width: none;
    }
    .thead,
    .trow {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 44px;
    }
    .trow input,
    .tdel,
    .tadd {
      min-height: 44px;
    }
  }
</style>
