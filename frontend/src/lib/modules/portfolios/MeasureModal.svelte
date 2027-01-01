<script>
  // Everything that has to be true before the measures can answer.
  //
  // Coverage reads what is needed and writes nothing. Consolidate runs the rest on the
  // server, in order: queue the missing downloads, wait for them, walk the ledger day by day
  // and write the curve. Plus the two settings the risk and benchmark blocks read.
  import { t } from '$lib/i18n';
  import Modal from '$lib/ui/Modal.svelte';
  import Field from '$lib/ui/Field.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { toast } from '$lib/ui/toast.svelte.js';
  import { fmtDate } from '$lib/format.js';
  import { CURRENCIES, portfoliosApi, na } from './api.js';

  let { portfolio, onclose, onchanged } = $props();

  let coverage = $state(null);
  let loading = $state(true);
  let busy = $state('');
  let error = $state(null);

  let benchmark = $state(portfolio?.benchmark?.symbol ?? '');
  let riskFree = $state(((portfolio?.risk_free ?? 0) * 100).toFixed(2));
  // Per-asset edits, applied on blur so a half-typed ticker is never saved.
  let edits = $state({});

  async function load(quiet = false) {
    if (!quiet) loading = true;
    try {
      coverage = await portfoliosApi.coverage(portfolio.id);
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }
  $effect(() => {
    if (portfolio?.id) load().then(watch);
    return () => clearTimeout(poll);
  });

  // A consolidation runs detached on the server; the coverage's `running` flag follows it.
  let poll = null;
  function watch() {
    clearTimeout(poll);
    if (!coverage?.running) return;
    busy = 'consolidate';
    poll = setTimeout(async () => {
      await load(true);
      if (coverage?.running) return watch();
      busy = '';
      toast.ok($t('portfolios.measure.consolidated'));
      onchanged?.();
    }, 5000);
  }

  async function saveAsset(a) {
    const patch = edits[a.asset_id];
    if (!patch) return;
    try {
      await portfoliosApi.updateAsset(a.asset_id, patch);
      edits = { ...edits, [a.asset_id]: undefined };
      await load();
      onchanged?.();
    } catch (e) {
      error = e.message;
    }
  }

  async function saveSettings() {
    busy = 'settings';
    error = null;
    try {
      await portfoliosApi.update(portfolio.id, {
        benchmark: benchmark.trim() ? { asset_type: 'equity', symbol: benchmark.trim() } : null,
        risk_free: (Number(riskFree) || 0) / 100
      });
      onchanged?.();
      toast.ok($t('portfolios.measure.saved'));
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  async function consolidate() {
    busy = 'consolidate';
    error = null;
    try {
      const r = await portfoliosApi.consolidateHistory(portfolio.id);
      if (!r.started) toast.warn($t('portfolios.measure.alreadyRunning'));
      await load(true);
      if (coverage?.running) watch();
      else busy = '';
    } catch (e) {
      error = e.message;
      busy = '';
    }
  }

  async function pickSource(a, v) {
    try {
      await portfoliosApi.updateAsset(a.asset_id, { hist_provider: v || null });
      await load(true);
      onchanged?.();
    } catch (e) {
      error = e.message;
    }
  }

  /** The picker: follow the live source, or any granted connector that serves the type. */
  function sourceOptions(a) {
    const ids = [...(a.sources ?? [])];
    if (a.hist_provider && !ids.includes(a.hist_provider)) ids.push(a.hist_provider);
    return [
      { value: '', label: $t('portfolios.measure.followLive', { source: a.live_provider }) },
      ...ids.map((p) => ({ value: p, label: p }))
    ];
  }

  const noConnector = $derived(coverage?.no_connector ?? 0);
  const failed = $derived(coverage?.failed ?? 0);
  const unserved = $derived(
    coverage?.assets?.filter((a) => a.status === 'no_connector').map((a) => a.symbol) ?? []
  );
  const stale = $derived(portfolio?.rebuild_from ?? null);
</script>

<Modal open title={$t('portfolios.measure.title')} size="lg" {onclose}>
  <section>
    <h4>{$t('portfolios.measure.settings')}</h4>
    <div class="row">
      <Field label={$t('portfolios.measure.benchmark')} hint={$t('portfolios.measure.benchmarkHint')}>
        <input type="text" bind:value={benchmark} placeholder="SPY" />
      </Field>
      <Field label={$t('portfolios.measure.riskFree')} hint={$t('portfolios.measure.riskFreeHint')}>
        <input type="number" step="any" bind:value={riskFree} />
      </Field>
      <button class="btn" onclick={saveSettings} disabled={busy === 'settings'}>
        {$t('common.save')}
      </button>
    </div>
  </section>

  <section>
    <div class="head">
      <h4>{$t('portfolios.measure.history')}</h4>
      <div class="acts">
        <button class="btn sm primary" onclick={consolidate} disabled={!!busy}>
          <Icon name="refresh-cw" size={13} />
          {busy === 'consolidate' ? $t('portfolios.measure.consolidating') : $t('portfolios.measure.consolidate')}
        </button>
      </div>
    </div>
    <p class="span">{$t('portfolios.measure.consolidateHint')}</p>

    {#if stale}
      <!-- A backdated edit made every snapshot after it describe a book that never existed.
           The watermark says so; rebuilding stays the user's call, not a side effect. -->
      <p class="stale">{$t('portfolios.measure.stale', { date: fmtDate(stale) })}</p>
    {/if}
    {#if failed}
      <!-- Said on the portfolio screen, not only in the download log the user has no reason
           to open: the jobs were queued, the broker took them, and every one came back
           empty. -->
      <p class="stale">{$t('portfolios.measure.downloadsFailed', { n: failed })}</p>
    {/if}
    {#if noConnector}
      <!-- Said before Sync is pressed, not after the worker fails hours later: no granted
           connector carries these instruments, and pressing the button again cannot fix it. -->
      <p class="stale">{$t('portfolios.measure.brokerCannotServe', { names: unserved.join(', ') })}</p>
    {/if}
    {#if coverage}
      <p class="span">
        {#if coverage.curve_from}
          {$t('portfolios.measure.curve', {
            from: fmtDate(coverage.curve_from),
            to: fmtDate(coverage.curve_to),
            days: coverage.curve_days
          })}
        {:else}
          {$t('portfolios.measure.noCurve')}
        {/if}
      </p>
    {/if}

    <ErrorText {error} copyable />

    {#if loading}
      <p class="muted">{$t('common.loading')}</p>
    {:else if coverage?.assets?.length}
      <table class="tbl">
        <thead>
          <tr>
            <th>{$t('portfolios.measure.asset')}</th>
            <th>{$t('portfolios.measure.source')}</th>
            <th>{$t('portfolios.measure.barSymbol')}</th>
            <th>{$t('portfolios.measure.barCurrency')}</th>
            <th class="r">{$t('portfolios.measure.bars')}</th>
            <th>{$t('portfolios.measure.status')}</th>
          </tr>
        </thead>
        <tbody>
          {#each coverage.assets as a (a.asset_id)}
            <tr>
              <td><b>{a.symbol}</b> <span class="muted">{$t(`portfolios.class.${a.asset_class}`)}</span></td>
              <td data-label={$t('portfolios.measure.source')}>
                <!-- Follows the live price source unless another is picked: a ticker is
                     written in one provider's syntax and is downloaded from that provider. -->
                <Select
                  value={a.hist_provider ?? ''}
                  options={sourceOptions(a)}
                  onpick={(v) => pickSource(a, v)}
                />
              </td>
              <td data-label={$t('portfolios.measure.barSymbol')}>
                <!-- A CoinGecko coin id is a spot coordinate, not a bar ticker. Asked once,
                     never guessed: an asset with no answer is named, not approximated. -->
                <input
                  class="sym"
                  type="text"
                  value={a.hist_symbol}
                  placeholder={a.symbol}
                  oninput={(e) =>
                    (edits = { ...edits, [a.asset_id]: { ...edits[a.asset_id], hist_symbol: e.target.value } })}
                  onblur={() => saveAsset(a)}
                />
              </td>
              <td data-label={$t('portfolios.measure.barCurrency')}>
                <Select
                  value={edits[a.asset_id]?.hist_currency ?? a.hist_currency ?? 'USD'}
                  options={CURRENCIES.map((c) => ({ value: c, label: c }))}
                  onpick={(v) => {
                    edits = { ...edits, [a.asset_id]: { ...edits[a.asset_id], hist_currency: v } };
                    saveAsset(a);
                  }}
                />
              </td>
              <td class="r num muted" data-label={$t('portfolios.measure.bars')}>{a.bars || na()}</td>
              <td data-label={$t('portfolios.measure.status')}>
                <span class="st {a.status}">{$t(`portfolios.measure.st.${a.status}`)}</span>
                <!-- The worker's own words. A capability matrix knows which asset types a
                     provider serves and never which listings, so the only honest answer to
                     "why is there no candle" is the failure the download actually returned. -->
                {#if a.last_error}
                  <span class="st failed" title={a.last_error}>
                    {$t('portfolios.measure.st.failed', { provider: a.error_provider })}
                  </span>
                {/if}
              </td>
            </tr>
            {#if a.last_error}
              <tr class="why">
                <td colspan="6">{a.last_error}</td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="muted">{$t('portfolios.measure.noAssets')}</p>
    {/if}
  </section>

  {#snippet footer()}
    <button class="btn ghost" onclick={onclose}>{$t('common.close')}</button>
  {/snippet}
</Modal>

<style>
  section {
    margin-bottom: var(--space-6);
  }
  h4 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    color: var(--text);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-2);
  }
  .head h4 {
    margin: 0;
  }
  .acts {
    display: flex;
    gap: var(--space-2);
  }
  .row {
    display: grid;
    grid-template-columns: 1fr 1fr auto;
    gap: var(--space-3);
    align-items: start;
  }
  /* The hints are two different heights, so the controls line up on their own top
     edge and the button drops by exactly one label line to join them. */
  .row .btn {
    margin-top: calc(var(--text-xs) * var(--lh-tight) + var(--space-1));
  }
  /* The asset column takes the slack; every other column is as wide as its control. A
     fixed layout keeps the table inside the dialog: with an auto layout the 100% asset
     column plus the fixed ones ran the table past the right edge. */
  table.tbl {
    table-layout: fixed;
  }
  table.tbl th:nth-child(2),
  table.tbl td:nth-child(2) {
    width: 150px;
  }
  table.tbl th:nth-child(3),
  table.tbl td:nth-child(3) {
    width: 140px;
  }
  table.tbl th:nth-child(4),
  table.tbl td:nth-child(4) {
    width: 100px;
  }
  table.tbl th:nth-child(5),
  table.tbl td:nth-child(5) {
    width: 72px;
  }
  table.tbl th:last-child,
  table.tbl td:last-child {
    width: 132px;
  }
  /* Two tags (state and the failing provider) stack in the cell instead of running out. */
  table.tbl td:last-child .st {
    display: block;
    width: fit-content;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sym {
    width: 100%;
  }
  .r {
    text-align: right;
  }
  .muted,
  .span {
    color: var(--muted);
    font-size: var(--text-12);
  }
  .span {
    margin: var(--space-1) 0 var(--space-3);
  }
  .stale {
    margin: var(--space-2) 0 0;
    color: var(--amber-ink);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
  }
  /* Status: a hairline tag with coloured uppercase text, never a filled pill. */
  .st {
    display: inline-block;
    padding: 1px var(--space-2);
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius-sm);
    font-size: 10px;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .st.ok {
    color: var(--green-ink);
    border-color: color-mix(in srgb, var(--green) 40%, var(--border));
  }
  .st.partial {
    color: var(--amber-ink);
    border-color: color-mix(in srgb, var(--amber) 40%, var(--border));
  }
  .st.missing,
  .st.no_connector,
  .st.needs_symbol,
  .st.failed {
    color: var(--red-ink);
    border-color: color-mix(in srgb, var(--red) 40%, var(--border));
  }
  table.tbl tr.why td {
    height: auto;
    padding-top: 0;
    padding-bottom: var(--space-2);
    color: var(--red-ink);
    font-size: var(--text-11);
    line-height: 1.5;
    white-space: normal;
    overflow-wrap: anywhere;
  }
  td :global(.st + .st) {
    margin-top: 2px;
  }
  /* Phone: each asset becomes a card, its controls two by two under the name. */
  @media (max-width: 767px) {
    .row {
      grid-template-columns: minmax(0, 1fr);
    }
    .row .btn {
      margin-top: 0;
    }
    .row .btn,
    .acts .btn,
    .sym,
    table.tbl :global(.trigger) {
      min-height: 44px;
    }
    .head,
    .acts {
      flex-wrap: wrap;
    }
    table.tbl,
    table.tbl tbody {
      display: block;
    }
    table.tbl thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    table.tbl tbody tr {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      gap: var(--space-2) var(--space-3);
      padding: var(--space-3) 0;
      border-bottom: var(--hairline) solid var(--border);
    }
    table.tbl tbody tr:has(+ tr.why) {
      border-bottom: none;
    }
    table.tbl tbody tr.why {
      padding-top: 0;
    }
    table.tbl td:nth-child(n) {
      display: block;
      width: auto;
      height: auto;
      min-width: 0;
      padding: 0;
      border: none;
      text-align: left;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    table.tbl td:first-child {
      grid-column: 1 / -1;
    }
    table.tbl td[data-label]::before {
      content: attr(data-label);
      display: block;
      flex-basis: 100%;
      font-size: 10px;
      text-transform: uppercase;
      letter-spacing: 0.06em;
      color: var(--dim);
    }
  }
</style>
