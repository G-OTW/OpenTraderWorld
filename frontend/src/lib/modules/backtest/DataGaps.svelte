<script>
  // Holes in the candles a run read, and the trades they cut through. The engine never trades
  // across a hole: a position open when one starts is left out of the results, listed here.
  // A hole is filled by a download (asked here for a backtest, automatic for a paper
  // session); one the provider has nothing for is confirmed and stays excluded.
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';

  let { gaps = [], excluded = [], onfill = null } = $props();

  let busy = $state(false);
  let error = $state('');
  let open = $state(false);

  const when = (v) => (v ? new Date(v).toLocaleString() : '—');
  const missing = $derived(gaps.filter((g) => g.status === 'missing'));

  async function fill() {
    busy = true;
    error = '';
    try {
      await onfill(missing);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

{#if gaps.length || excluded.length}
  <section class="gaps" role="status">
    <div class="head">
      <Icon name="alert-triangle" size={14} />
      <b>{$t('backtest.gaps.title', { n: gaps.length })}</b>
      {#if excluded.length}<span>{$t('backtest.gaps.excluded', { n: excluded.length })}</span>{/if}
      {#if onfill && missing.length}
        <button class="fill" disabled={busy} onclick={fill}>{$t('backtest.gaps.fill')}</button>
      {/if}
    </div>
    <ul>
      {#each gaps as g (g.dataset_id + g.from)}
        <li>
          {#if g.ticker}<b>{g.ticker}</b>{/if}
          <span>{when(g.from)} → {when(g.to)}</span>
          <span class="status {g.status}">{$t(`backtest.gaps.status.${g.status ?? 'missing'}`)}</span>
        </li>
      {/each}
    </ul>
    {#if excluded.length}
      <button class="toggle" onclick={() => (open = !open)} aria-expanded={open}>
        {$t(open ? 'backtest.gaps.hideTrades' : 'backtest.gaps.showTrades')}
      </button>
      {#if open}
        <ul>
          {#each excluded as x (x.ticker + x.entry_ts)}
            <li>
              {#if x.ticker}<b>{x.ticker}</b>{/if}
              <span>{$t(`backtest.gaps.side.${x.direction}`)}</span>
              <span>{when(x.entry_ts)} → {when(x.exit_ts)}</span>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </section>
{/if}

<style>
  .gaps {
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    font-variant-numeric: tabular-nums;
  }
  li b {
    color: var(--text);
  }
  .status.filling {
    color: var(--text-link);
  }
  .fill,
  .toggle {
    font: inherit;
    cursor: pointer;
    background: none;
    border: 0;
    padding: 0;
    color: var(--text-link);
  }
  .fill {
    margin-left: auto;
  }
  .fill:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .toggle {
    align-self: flex-start;
  }
  .error {
    margin: 0;
  }

  /* ── Design V2: one surface like the diagnostics row (warn icon tile, mono dates, the
     download as a ring button). */
  :global(:root) .gaps {
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  :global(:root) .head {
    gap: var(--space-3);
    color: var(--text-primary);
  }
  :global(:root) .head > :global(svg) {
    box-sizing: content-box;
    padding: 6px;
    border-radius: 8px;
    background: var(--warn-bg);
    color: var(--warn);
  }
  :global(:root) .head b {
    font-weight: var(--weight-semibold);
  }
  :global(:root) .head span {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) ul {
    padding-left: 38px;
  }
  :global(:root) li {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  :global(:root) li b {
    font-weight: var(--weight-semibold);
  }
  :global(:root) .status {
    font-family: var(--font-sans);
    color: var(--text-muted);
  }
  :global(:root) .status.confirmed {
    color: var(--down);
  }
  :global(:root) .fill {
    height: 32px;
    padding: 0 12px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--ring-surface);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .fill:hover:not(:disabled) {
    background: var(--bg-subtle);
  }
  :global(:root) .toggle {
    margin-left: 38px;
    font-size: 12.5px;
  }
  :global(:root) .error {
    color: var(--down);
  }
</style>
