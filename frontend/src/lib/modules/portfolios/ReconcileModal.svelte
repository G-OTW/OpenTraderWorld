<script>
  // Set-up-auto-refresh reconciliation. On open we check every asset against its price source
  // (server /reconcile) and show a per-asset status: ✓ ok (live price shown) / ⚠ unresolved / ●
  // manual. Unresolved rows expand an inline fixer: pick a source + type the provider's exact
  // ticker + Re-check, or Mark manual to opt the asset out. Auto-refresh can be enabled once no
  // asset is unresolved (manual is allowed). If everything is already ok on the first check the
  // parent skips this modal entirely and enables auto-refresh directly.
  import Modal from '$lib/ui/Modal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import Button from '$lib/ui/Button.svelte';
  import { portfoliosApi, SPOT_SOURCES, fmtMoney, na } from './api.js';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';

  let {
    open = $bindable(false),
    portfolioId,
    assets = [], // [{ id, symbol, name, asset_class, spot_provider, spot_symbol, provider, provider_id }]
    onenabled = () => {} // called after auto-refresh is turned on
  } = $props();

  // Per-asset reconcile result keyed by asset_id: { status, source, price_usd, note }.
  let results = $state({});
  // Per-asset edit form for the inline fixer: { source, symbol, saving }.
  let edits = $state({});
  let checking = $state(false);
  let enabling = $state(false);
  let error = $state('');

  const meta = $derived(Object.fromEntries(assets.map((a) => [a.id, a])));
  const rows = $derived(assets.map((a) => ({ ...a, ...(results[a.id] ?? {}) })));
  const unresolved = $derived(rows.filter((r) => r.status === 'unresolved').length);
  const canEnable = $derived(!checking && rows.length > 0 && unresolved === 0);

  // Run the full reconcile when the modal opens.
  $effect(() => {
    if (open) checkAll();
  });

  async function checkAll() {
    checking = true;
    error = '';
    try {
      const r = await portfoliosApi.reconcile(portfolioId);
      results = Object.fromEntries((r.results ?? []).map((x) => [x.asset_id, x]));
    } catch (e) {
      error = e.message;
    } finally {
      checking = false;
    }
  }

  function sourcesFor(assetClass) {
    return SPOT_SOURCES[assetClass] ?? SPOT_SOURCES.crypto;
  }

  function startEdit(a) {
    const opts = sourcesFor(a.asset_class);
    const source = a.spot_provider ?? (opts.some((o) => o.id === a.provider) ? a.provider : opts[0].id);
    edits[a.id] = {
      source,
      // The source's own ticker: `VWCE.DE` on Yahoo, not the display symbol `VWCE`.
      symbol: a.spot_symbol || (source === a.provider ? a.provider_id : '') || a.symbol || '',
      saving: false
    };
  }

  // Save the override for one asset, then re-reconcile just that asset (reuse the full endpoint;
  // it's one small portfolio and keeps the code simple).
  async function recheck(a) {
    const e = edits[a.id];
    if (!e) return;
    e.saving = true;
    error = '';
    try {
      // A source equal to the asset's default provider with no custom symbol → clear the override.
      const sym = e.symbol.trim();
      const isDefault = e.source === a.provider && (!sym || sym === a.provider_id);
      await portfoliosApi.updateAsset(a.id, {
        spot_provider: isDefault ? null : e.source,
        spot_symbol: isDefault ? '' : sym,
        recon_status: 'ok' // let the check below decide the real status
      });
      await checkAll();
      if (results[a.id]?.status === 'ok') delete edits[a.id];
    } catch (err) {
      error = err.message;
    } finally {
      if (edits[a.id]) edits[a.id].saving = false;
    }
  }

  async function markManual(a) {
    error = '';
    try {
      await portfoliosApi.updateAsset(a.id, { recon_status: 'manual' });
      await checkAll();
      delete edits[a.id];
    } catch (err) {
      error = err.message;
    }
  }

  async function clearManual(a) {
    error = '';
    try {
      await portfoliosApi.updateAsset(a.id, { recon_status: 'ok' });
      await checkAll();
    } catch (err) {
      error = err.message;
    }
  }

  async function enable() {
    enabling = true;
    error = '';
    try {
      await portfoliosApi.update(portfolioId, { auto_refresh: true });
      open = false;
      onenabled();
    } catch (err) {
      error = err.message;
    } finally {
      enabling = false;
    }
  }
</script>

<Modal bind:open size="lg" title={$t('portfolios.reconcile.title')}>
  <p class="lead">
    {@html $t('portfolios.reconcile.lead')}
  </p>

  <ErrorText error={error} copyable />

  <div class="rows">
    {#each rows as a (a.id)}
      {@const status = a.status ?? (checking ? 'checking' : '')}
      <div class="row" class:ok={status === 'ok'} class:bad={status === 'unresolved'}>
        <span class="dot {status}"></span>
        <span class="sym">{a.symbol}</span>
        <span class="name">{a.name}</span>
        <!-- Any priced row can change its source, not only a broken one: the daily bars
             follow it, so this is also where the history's source is picked. -->
        {#if status === 'manual'}
          <span class="src">{a.source ?? a.spot_provider ?? a.provider}</span>
        {:else}
          <button
            class="src pick"
            title={$t('portfolios.reconcile.source')}
            onclick={() => (edits[a.id] ? delete edits[a.id] : startEdit(a))}
          >{a.source ?? a.spot_provider ?? a.provider}</button>
        {/if}
        <span class="price">{a.price_usd != null ? fmtMoney(a.price_usd, 'USD') : na()}</span>
        <span class="rstat {status}">
          {#if status === 'ok'}<Icon name="check" size={13} /> {$t('portfolios.reconcile.status.ok')}
          {:else if status === 'unresolved'}<Icon name="alert-triangle" size={13} /> {$t('portfolios.reconcile.status.unresolved')}
          {:else if status === 'manual'}{$t('portfolios.reconcile.status.manual')}
          {:else if status === 'checking'}{$t('portfolios.reconcile.status.checking')}
          {:else}{na()}{/if}
        </span>
        <span class="act">
          {#if edits[a.id]}
            <button class="link" onclick={() => delete edits[a.id]}>{$t('portfolios.reconcile.cancel')}</button>
          {:else if status === 'unresolved'}
            <button class="link" onclick={() => startEdit(a)}>{$t('portfolios.reconcile.fix')}</button>
            <button class="link" onclick={() => markManual(a)}>{$t('portfolios.reconcile.markManual')}</button>
          {:else if status === 'manual'}
            <button class="link" onclick={() => clearManual(a)}>{$t('portfolios.reconcile.recheck')}</button>
          {/if}
        </span>
      </div>

      {#if edits[a.id]}
        {@const opts = sourcesFor(a.asset_class)}
        {@const hint = opts.find((o) => o.id === edits[a.id].source)?.hint ?? ''}
        <div class="fixer" class:warn={a.status === 'unresolved'}>
          <div class="fld">
            <span>{$t('portfolios.reconcile.source')}</span>
            <Dropdown
              bind:value={edits[a.id].source}
              ariaLabel={$t('portfolios.reconcile.source')}
              options={opts.map((o) => ({ value: o.id, label: o.label }))}
            />
          </div>
          <label class="tk">
            {$t('portfolios.reconcile.ticker')}
            <input
              type="text"
              placeholder={hint}
              bind:value={edits[a.id].symbol}
              onkeydown={(e) => e.key === 'Enter' && recheck(a)}
            />
          </label>
          <!-- The shared button at its default size: the control height, so it lines up with
               the dropdown and the ticker field it submits. -->
          <Button variant="primary" loading={edits[a.id].saving} onclick={() => recheck(a)}>
            {$t('portfolios.reconcile.apply')}
          </Button>
        </div>
      {/if}
    {/each}

    {#if rows.length === 0}
      <p class="muted">{$t('portfolios.reconcile.noAssets')}</p>
    {/if}
  </div>

  {#snippet footer()}
    <div class="foot">
      <span class="tally">
        {#if checking}{$t('portfolios.reconcile.checking')}{:else}
          {$t('portfolios.reconcile.tally', {
            ok: rows.filter((r) => r.status === 'ok').length,
            unresolved,
            manual: rows.filter((r) => r.status === 'manual').length
          })}
        {/if}
      </span>
      <div class="spacer"></div>
      <button class="btn" onclick={checkAll} disabled={checking}>{$t('portfolios.reconcile.recheckAll')}</button>
      <button class="btn primary" onclick={enable} disabled={!canEnable || enabling}>
        {enabling ? $t('portfolios.reconcile.enabling') : $t('portfolios.reconcile.enable')}
      </button>
    </div>
  {/snippet}
</Modal>

<style>
  .lead {
    color: var(--muted);
    font-size: var(--text-base);
    margin-bottom: var(--space-3);
  }
  .warn {
    color: var(--amber-ink);
    font-weight: var(--fw-medium);
  }
  .rows {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: grid;
    grid-template-columns: 8px 104px minmax(0, 1fr) auto auto auto auto;
    align-items: center;
    gap: var(--space-3);
    min-height: 40px;
    padding: 0 var(--space-3);
    border-bottom: var(--hairline) solid var(--border);
    font-size: var(--text-12);
  }
  .row.bad {
    background: var(--warning-soft);
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--muted);
  }
  .dot.ok {
    background: var(--green);
  }
  .dot.unresolved {
    background: var(--amber);
  }
  .dot.manual {
    background: var(--muted);
  }
  .dot.checking {
    background: var(--border);
  }
  .sym {
    font-family: var(--mono);
    font-weight: var(--fw-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .src {
    font-size: 10px;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--dim);
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius-sm);
    padding: 1px var(--space-2);
  }
  .src.pick {
    background: transparent;
    cursor: pointer;
    font-family: inherit;
  }
  .src.pick:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .price {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  /* Not `.stat`: that is the global KPI tile class, and it boxed this cell into a card. */
  .rstat {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .rstat.ok {
    color: var(--green);
  }
  .rstat.unresolved {
    color: var(--amber-ink);
  }
  .act {
    display: flex;
    gap: var(--space-2);
    justify-content: flex-end;
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 0;
  }
  .link:hover {
    color: var(--text);
  }
  .fixer {
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3) var(--space-3);
    margin: 0 0 var(--space-1) 26px;
    border-left: var(--hairline) solid var(--border);
  }
  /* Amber only when the row is broken: changing a working source is not a warning. */
  .fixer.warn {
    border-left-color: var(--amber);
  }
  .fixer label,
  .fixer .fld {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .fixer .fld :global(.dd) {
    min-width: 150px;
  }
  .fixer .tk {
    flex: 1;
  }
  .fixer input {
    font-size: var(--text-13);
  }
  .foot {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
  }
  .tally {
    color: var(--muted);
    font-size: var(--text-sm);
    font-family: var(--mono);
  }
  .spacer {
    flex: 1;
  }
  .btn {
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: var(--space-2) var(--space-3);
    color: var(--text);
    cursor: pointer;
    font-size: var(--text-base);
  }
  .btn:hover:not(:disabled) {
    background: var(--surface-2);
  }
  .btn.sm {
    padding: var(--space-1) var(--space-2);
  }
  .btn.primary {
    border-color: var(--border-control);
    color: var(--text);
    font-weight: var(--fw-medium);
  }
  .btn:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .muted {
    color: var(--muted);
  }
  /* Phone: one asset reads as a small card, symbol and price first, actions last. */
  @media (max-width: 767px) {
    .row {
      grid-template-columns: 14px minmax(0, 1fr) auto;
      grid-template-areas:
        'dot sym price'
        '. name name'
        '. src stat'
        '. act act';
      row-gap: var(--space-1);
    }
    .dot {
      grid-area: dot;
    }
    .sym {
      grid-area: sym;
      overflow-wrap: anywhere;
    }
    .name {
      grid-area: name;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .src {
      grid-area: src;
      justify-self: start;
    }
    .price {
      grid-area: price;
    }
    .rstat {
      grid-area: stat;
      justify-self: end;
    }
    .act {
      grid-area: act;
      flex-wrap: wrap;
      justify-content: flex-start;
    }
    .act:empty {
      display: none;
    }
    .link {
      min-height: 44px;
    }
    .fixer {
      flex-wrap: wrap;
      margin-left: 0;
    }
    .fixer .fld,
    .fixer .tk,
    .fixer :global(.btn) {
      flex: 1 1 100%;
    }
    .fixer .fld :global(.dd) {
      min-width: 0;
      width: 100%;
    }
    .fixer .fld :global(.trigger),
    .fixer input,
    .btn {
      min-height: 44px;
    }
    .foot {
      flex-wrap: wrap;
    }
    .tally {
      flex: 1 1 100%;
    }
    .spacer {
      display: none;
    }
    .foot .btn {
      flex: 1 1 0;
    }
  }
</style>
