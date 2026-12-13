<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Holdings detail for one manager's portfolio, shown in a wide modal. Loads on open.
  import Modal from '$lib/ui/Modal.svelte';
  import { mportfoliosApi, fmtValue, fmtNum, fmtPrice, fmtPct, actTone, actLabel, signedPct } from './api.js';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import './mportfolios-v2.css';

  // `onsnapshot(slug)` is optional; when provided a 📷 button is shown that lets the user save a
  // frozen copy of this live portfolio. The parent owns the API call and any feedback/reload.
  let { slug = $bindable(null), onsnapshot } = $props();

  let portfolio = $state(null);
  let holdings = $state([]);
  let loading = $state(false);
  let error = $state('');
  let snapping = $state(false);

  let open = $derived(slug != null);

  async function snapshot() {
    if (!portfolio || snapping || !onsnapshot) return;
    snapping = true;
    try {
      await onsnapshot(portfolio.slug ?? slug);
    } finally {
      snapping = false;
    }
  }

  $effect(() => {
    if (!slug) return;
    loading = true;
    error = '';
    portfolio = null;
    holdings = [];
    mportfoliosApi
      .detail(slug)
      .then((r) => {
        portfolio = r.portfolio;
        holdings = r.holdings;
      })
      .catch((e) => (error = e.message))
      .finally(() => (loading = false));
  });

  function close() {
    slug = null;
  }
</script>

<!-- Header: name with the period / value / holdings chips, Snapshot and View on Dataroma
     beside the close button. -->
{#snippet v2Head()}
  <div class="mp-head">
    <div class="mp-head-titles">
      <h3>{portfolio?.name ?? $t('mportfolios.detail.title')}</h3>
      {#if portfolio}
        <div class="mp-head-chips">
          {#if portfolio.period}<span class="mp-chip">{portfolio.period}</span>{/if}
          <span class="mp-chip">{fmtValue(portfolio.value_num, portfolio.value_text)}</span>
          <span class="mp-chip">{$t('mportfolios.detail.holdingsCount', { count: portfolio.stock_count })}</span>
        </div>
      {/if}
    </div>
    {#if portfolio}
      <div class="mp-head-actions">
        {#if onsnapshot}
          <button class="snap" onclick={snapshot} disabled={snapping} title={$t('mportfolios.detail.saveSnapshotTitle')}>
            {#if snapping}…{:else}<Icon name="camera" size={14} />{/if} {$t('mportfolios.detail.snapshot')}
          </button>
        {/if}
        <a class="src" href={portfolio.source_url} target="_blank" rel="noopener">{$t('mportfolios.detail.viewOn')} Dataroma <Icon name="external-link" size={13} /></a>
      </div>
    {/if}
  </div>
{/snippet}

<Modal {open} size="xl" title={portfolio?.name ?? $t('mportfolios.detail.title')} onclose={close} shell head={v2Head}>
  {#if loading}
    <div class="mp-loading" role="status" aria-label={$t('common.loading')}><Skeleton rows={10} height="30px" gap="18px" /></div>
  {:else if error}
    <ErrorText {error} copyable />
  {:else if portfolio}
    <div class="table-wrap mp-detail">
      <table class="tbl">
        <thead>
          <tr>
            <th class="l">{$t('mportfolios.detail.colTicker')}</th>
            <th class="l">{$t('mportfolios.detail.colCompany')}</th>
            <th>{$t('mportfolios.detail.colPctPort')}</th>
            <th class="l">{$t('mportfolios.detail.colActivity')}</th>
            <th>{$t('mportfolios.detail.colShares')}</th>
            <th>{$t('mportfolios.detail.colReported')}</th>
            <th>{$t('mportfolios.detail.colValue')}</th>
            <th>{$t('mportfolios.detail.colCurrent')}</th>
            <th>{$t('mportfolios.detail.colChange')}</th>
            <th>{$t('mportfolios.detail.col52wLow')}</th>
            <th>{$t('mportfolios.detail.col52wHigh')}</th>
          </tr>
        </thead>
        <tbody>
          {#each holdings as h (h.position)}
            <tr>
              <td class="l tk">{h.ticker}</td>
              <td class="l co" title={h.company}>{h.company}</td>
              <td>{fmtPct(h.pct)}</td>
              <td class="l act" class:buy={/buy|add/i.test(h.activity)} class:sell={/sell|reduce/i.test(h.activity)}>
                {#if h.activity}
                  <span class="mp-chip act-chip {actTone(h.activity)}">{actLabel(h.activity)}</span>
                {:else}
                  {h.activity || '—'}
                {/if}
              </td>
              <td>{fmtNum(h.shares)}</td>
              <td>{fmtPrice(h.reported_price)}</td>
              <td>{fmtValue(h.value)}</td>
              <td>{fmtPrice(h.current_price)}</td>
              <td class:up={h.change_pct > 0} class:down={h.change_pct < 0}>{signedPct(h.change_pct)}</td>
              <td>{fmtPrice(h.week52_low)}</td>
              <td>{fmtPrice(h.week52_high)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</Modal>

<style>
  .snap {
    margin-left: auto;
    background: transparent;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    padding: 2px var(--space-2);
    color: var(--text);
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .snap:hover:not(:disabled) {
    background: var(--surface-2);
  }
  .snap:disabled {
    opacity: 0.6;
    cursor: default;
  }
  /* When the snapshot button is present it takes the right slot; otherwise the source link does. */
  .snap ~ .src {
    margin-left: var(--space-2);
  }
  .src {
    margin-left: auto;
    color: var(--muted);
    font-size: var(--text-sm);
    text-decoration: none;
  }
  .table-wrap {
    overflow-x: auto;
  }
  th,
  td {
    padding: var(--space-1) var(--space-2);
    text-align: right;
    border-bottom: 0.5px solid var(--border);
    /* One line per holding: the wrap scrolls sideways rather than stacking company names. */
    white-space: nowrap;
  }
  /* Numeric columns: right-aligned figures in the tabular mono. */
  td:not(.l) {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  th {
    color: var(--dim);
    font-weight: var(--fw-medium);
    position: sticky;
    top: 0;
    background: var(--surface);
  }
  .l {
    text-align: left;
  }
  .tk {
    font-family: var(--mono);
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .act.buy {
    color: var(--green);
  }
  .act.sell {
    color: var(--red);
  }
  .up {
    color: var(--green);
  }
  .down {
    color: var(--red);
  }
  /* Phone: eleven columns stay a table that scrolls inside its frame (a holding is
     compared across them); the ticker stays pinned so a scrolled row keeps its name. */
  @media (max-width: 767px) {
    .table-wrap {
      border: 0.5px solid var(--border);
    }
    th:first-child,
    td:first-child {
      position: sticky;
      left: 0;
    }
    td:first-child {
      background: var(--surface-raised);
    }
    th:first-child {
      z-index: 1;
    }
    td:nth-child(2) {
      min-width: 8rem;
      max-width: 11rem;
      white-space: normal;
    }
    .src {
      margin-left: 0;
    }
  }
</style>
