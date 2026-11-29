<script>
  // The target allocation, edited as one statement.
  //
  // Wholesale, not row by row: an allocation has to add up to 100, and saving one bucket at
  // a time would let the set sit invalid between two calls. The running total is shown live
  // for the same reason the server refuses a set that misses it.
  import { t } from '$lib/i18n';
  import Modal from '$lib/ui/Modal.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { fmtPct } from '$lib/format.js';
  import { DRIFT_BUCKETS, portfoliosApi } from './api.js';

  let { portfolioId, portfolio = null, onclose, onsaved, onsettings = null } = $props();
  // Drift alert: told once when a bucket leaves its band, again only after it came back.
  // svelte-ignore state_referenced_locally
  let notify = $state(portfolio?.drift_notify ?? false);

  let rows = $state([]);
  let loading = $state(true);
  let saving = $state(false);
  let error = $state(null);

  $effect(() => {
    portfoliosApi
      .targets(portfolioId)
      .then((t) => {
        rows = t.map((r) => ({ bucket: r.bucket, target_pct: r.target_pct, band_pct: r.band_pct }));
      })
      .catch((e) => (error = e.message))
      .finally(() => (loading = false));
  });

  const total = $derived(rows.reduce((a, r) => a + (Number(r.target_pct) || 0), 0));
  const balanced = $derived(rows.length === 0 || Math.abs(total - 100) < 0.01);
  const free = $derived(DRIFT_BUCKETS.filter((b) => !rows.some((r) => r.bucket === b)));

  function add(bucket) {
    rows = [...rows, { bucket, target_pct: 0, band_pct: 5 }];
  }
  function remove(i) {
    rows = rows.filter((_, j) => j !== i);
  }
  /** Give the remainder to this row, so the set can be balanced without arithmetic. */
  function fill(i) {
    const others = rows.reduce((a, r, j) => a + (j === i ? 0 : Number(r.target_pct) || 0), 0);
    rows = rows.map((r, j) => (j === i ? { ...r, target_pct: Math.max(0, 100 - others) } : r));
  }

  async function save() {
    if (!balanced || saving) return;
    saving = true;
    error = null;
    try {
      await portfoliosApi.saveTargets(
        portfolioId,
        rows.map((r) => ({
          bucket: r.bucket,
          target_pct: Number(r.target_pct) || 0,
          band_pct: Number(r.band_pct) || 0
        }))
      );
      if (portfolio && notify !== (portfolio.drift_notify ?? false)) {
        await portfoliosApi.update(portfolioId, { drift_notify: notify });
      }
      onsaved?.();
      onclose?.();
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }
</script>

<Modal open title={$t('portfolios.targets.title')} size="md" fit {onclose}>
  <p class="intro">{$t('portfolios.targets.intro')}</p>

  {#if loading}
    <p class="muted">{$t('common.loading')}</p>
  {:else}
    <table class="tbl">
      <thead>
        <tr>
          <th>{$t('portfolios.targets.bucket')}</th>
          <th class="r">{$t('portfolios.targets.target')}</th>
          <th class="r">{$t('portfolios.targets.band')}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each rows as r, i (r.bucket)}
          <tr>
            <td>{$t(`portfolios.class.${r.bucket}`)}</td>
            <td class="r" data-label={$t('portfolios.targets.target')}>
              <input class="pct" type="number" step="any" min="0" max="100" bind:value={r.target_pct} />
              <button class="mini" onclick={() => fill(i)} title={$t('portfolios.targets.fill')} aria-label={$t('portfolios.targets.fill')}>=</button>
            </td>
            <td class="r" data-label={$t('portfolios.targets.band')}>
              <input class="pct" type="number" step="any" min="0" bind:value={r.band_pct} />
            </td>
            <td class="r">
              <button class="mini" onclick={() => remove(i)} aria-label={$t('common.remove')}>
                <Icon name="trash" size={13} />
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>

    {#if free.length}
      <div class="add">
        <span>{$t('portfolios.targets.add')}</span>
        {#each free as b (b)}
          <button class="chip" onclick={() => add(b)}>+ {$t(`portfolios.class.${b}`)}</button>
        {/each}
      </div>
    {/if}

    <p class="total" class:bad={!balanced}>
      {$t('portfolios.targets.total', { pct: fmtPct(total) })}
      {#if !balanced}<span> · {$t('portfolios.targets.mustBe100')}</span>{/if}
    </p>
    {#if rows.length === 0}
      <p class="muted">{$t('portfolios.targets.emptyClears')}</p>
    {/if}
  {/if}

  {#if portfolio}
    <label class="notify">
      <input type="checkbox" bind:checked={notify} />
      {$t('portfolios.drift.notify')}
      {#if onsettings}
        <button class="linkbtn" onclick={onsettings}>{$t('portfolios.drift.channels')}</button>
      {/if}
    </label>
  {/if}

  <ErrorText {error} />

  {#snippet footer()}
    <button class="btn ghost" onclick={onclose}>{$t('common.cancel')}</button>
    <button class="btn primary" onclick={save} disabled={!balanced || saving}>
      {saving ? $t('common.saving') : $t('common.save')}
    </button>
  {/snippet}
</Modal>

<style>
  .notify {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-3);
    font-size: var(--text-13);
  }
  .linkbtn {
    background: none;
    border: 0;
    padding: 0;
    color: var(--text-link);
    cursor: pointer;
    font: inherit;
  }
  .intro,
  .muted {
    color: var(--muted);
    font-size: var(--text-12);
  }
  .r {
    text-align: right;
  }
  .pct {
    width: 70px;
    text-align: right;
  }
  .mini {
    border: 0;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    padding: 2px var(--space-1);
  }
  .mini:hover {
    color: var(--text);
  }
  .add {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
    margin-top: var(--space-3);
    font-size: var(--text-12);
    color: var(--muted);
  }
  .chip {
    padding: 2px 9px;
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-12);
  }
  .chip:hover {
    color: var(--text);
  }
  .total {
    margin-top: var(--space-3);
    font-weight: var(--weight-semibold);
  }
  .total.bad {
    color: var(--amber-text, var(--amber));
  }
  /* Phone: one bucket per card, remove at the end of the name line, target and band
     side by side below it. */
  @media (max-width: 767px) {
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
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 44px;
      gap: var(--space-2) var(--space-3);
      align-items: end;
      padding: var(--space-3) 0;
      border-bottom: var(--hairline) solid var(--border);
    }
    table.tbl td {
      display: block;
      height: auto;
      min-width: 0;
      padding: 0;
      border: none;
      text-align: left;
    }
    table.tbl td:first-child {
      grid-column: 1 / 3;
      grid-row: 1;
      align-self: center;
      overflow-wrap: anywhere;
    }
    table.tbl td:last-child {
      grid-column: 3;
      grid-row: 1;
    }
    table.tbl td:nth-child(2) {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: var(--space-1);
    }
    table.tbl td:nth-child(3) {
      grid-column: 2 / -1;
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
    .pct {
      flex: 1;
      width: 100%;
      min-width: 0;
      min-height: 44px;
    }
    .mini {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      min-width: 44px;
      min-height: 44px;
    }
    .chip {
      min-height: 44px;
    }
  }
</style>
