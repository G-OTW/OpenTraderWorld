<script>
  // One contract in detail: the raw quote, our model figures beside what the provider
  // published (never merged), the payoff of that single leg, and Buy / Sell into the Builder.
  import Modal from '$lib/ui/Modal.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import PayoffChart from './PayoffChart.svelte';
  import { optionsApi } from './api.js';
  import { legPrice, cashDividends, dividendYield, optionStyle } from './store.svelte.js';
  import { price, greek, pct, count, num, BLANK } from './columns.js';
  import { t } from '$lib/i18n';

  let { open = $bindable(false), row = null, spot = null, rate = 0, onadd = () => {} } = $props();

  let payoff = $state(null);
  let error = $state('');

  $effect(() => {
    if (!open || !row || spot == null) return;
    const r = row;
    const premium = legPrice(r, 1);
    error = '';
    payoff = null;
    optionsApi
      .evaluate({
        spot,
        rate,
        dividend: dividendYield(),
        dividends: cashDividends(),
        style: optionStyle(),
        legs: [{ kind: r.call ? 'call' : 'put', strike: r.strike, expiry: r.expiry, qty: 1, price: premium ?? 0, iv: r.iv_mid ?? r.provider_iv ?? null }],
        at: 'expiry',
        iv_shift: 0,
        range: { lo: spot * 0.7, hi: spot * 1.3, steps: 121 }
      })
      .then((ev) => {
        if (row === r) payoff = ev;
      })
      .catch((e) => (error = e.message));
  });

  // The root of the OCC symbol: the head names the underlying, not the whole contract.
  const root = $derived(row?.ticker?.replace(/\d{6}[CP]\d{8}$/, '') ?? '');

  const quote = $derived(
    row
      ? [
          ['bid', price(row.bid), 'sell'],
          ['mid', price(row.mid), ''],
          ['ask', price(row.ask), 'buy'],
          ['last', price(row.last), ''],
          ['iv_mid', pct(row.iv_mid), '']
        ]
      : []
  );

  const market = $derived(
    row
      ? [
          ['spread_pct', pct(row.spread_pct)],
          ['volume', count(row.volume)],
          ['open_interest', count(row.open_interest)],
          ['iv_bid', pct(row.iv_bid)],
          ['iv_ask', pct(row.iv_ask)],
          ['rel_distance', pct(row.rel_distance)]
        ]
      : []
  );

  const value = $derived(
    row
      ? [
          ['theo', price(row.theo)],
          ['intrinsic', price(row.intrinsic)],
          ['time_value', price(row.time_value)],
          ['breakeven', price(row.breakeven)],
          ['to_be_pct', pct(row.to_be_pct)],
          ['dte', num(row.dte, 0)]
        ]
      : []
  );

  // Provider greeks are shown in the units the provider publishes them in.
  const compare = $derived(
    row
      ? [
          ['iv_mid', pct(row.iv_mid), pct(row.provider_iv)],
          ['delta', greek(row.delta), greek(row.provider_delta)],
          ['gamma', greek(row.gamma), greek(row.provider_gamma)],
          ['vega', greek(row.vega), greek(row.provider_vega)],
          ['theta', greek(row.theta), greek(row.provider_theta)],
          ['rho', greek(row.rho), BLANK]
        ]
      : []
  );

  // The payoff gets room (OPTIONS.md §3 Contract modal).
  const chartH = 250;

  function add(qty) {
    onadd(row, qty);
    open = false;
  }
</script>

<Modal bind:open title={row?.ticker ?? $t('options.drawer.title')} size="lg" shell>
  {#snippet head()}
    {#if row}
      <div class="id">
        <div class="name">
          <span class="root">{root}</span>
          <span class="strike">{price(row.strike)}</span>
          <span class="side" class:put={!row.call}>{$t(row.call ? 'options.drawer.tagCall' : 'options.drawer.tagPut')}</span>
        </div>
        <div class="sub">
          <span class="exp">{row.expiry}</span>
          <span class="left">{$t('options.drawer.left', { n: num(row.dte, 0) })}</span>
          <span class="occ">{row.ticker}</span>
        </div>
      </div>
    {/if}
  {/snippet}
  {#if row}
    <div class="quote">
      {#each quote as [k, v, tone] (k)}
        <div class="cell">
          <span class="label">{$t(`options.col.${k}`)}</span>
          <span class="big {tone}">{v}</span>
        </div>
      {/each}
    </div>
    <div class="cols">
      <section>
        <h4>{$t('options.drawer.market')}</h4>
        <dl>
          {#each market as [k, v] (k)}
            <div><dt>{$t(`options.col.${k}`)}</dt><dd>{v}</dd></div>
          {/each}
        </dl>
      </section>
      <section>
        <h4>{$t('options.drawer.value')}</h4>
        <dl>
          {#each value as [k, v] (k)}
            <div><dt>{$t(`options.col.${k}`)}</dt><dd>{v}</dd></div>
          {/each}
        </dl>
      </section>
      <section>
        <div class="gh">
          <h4>{$t('options.drawer.greeks')}</h4>
          <h4 class="n">{$t('options.drawer.ours')}</h4>
          <h4 class="n">{$t('options.drawer.provider')}</h4>
        </div>
        <dl class="three">
          {#each compare as [k, ours, theirs] (k)}
            <div><dt>{$t(`options.col.${k}`)}</dt><dd>{ours}</dd><dd class="them">{theirs}</dd></div>
          {/each}
        </dl>
      </section>
    </div>
    <section class="pay">
      <h4>{$t('options.drawer.payoff')}</h4>
      <ErrorText {error} />
      {#if payoff}
        <PayoffChart curves={[{ name: row.ticker, payoff: payoff.payoff, breakevens: payoff.breakevens }]} {spot} height={chartH} showDate={false} compact />
      {:else if spot == null}
        <p class="qp-hint">{$t('options.drawer.noSpot')}</p>
      {/if}
    </section>
    <p class="note">{$t('options.drawer.unitsHint', { style: $t(`options.drawer.${optionStyle()}`) })}</p>
  {/if}
  {#snippet footer()}
    <button class="ghost close foot-start" onclick={() => (open = false)}>{$t('options.close')}</button>
    <button class="ghost danger" onclick={() => add(-1)} disabled={!row}>{$t('options.drawer.sell', { p: price(row?.bid) })}</button>
    <button class="primary" onclick={() => add(1)} disabled={!row}>{$t('options.drawer.buy', { p: price(row?.ask) })}</button>
  {/snippet}
</Modal>

<style>
  .id {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .name {
    display: flex;
  }
  .root,
  .strike {
    line-height: 1.15;
  }
  .strike {
    font-variant-numeric: tabular-nums;
  }
  .side {
    align-self: center;
    font-weight: var(--fw-medium);
    text-transform: uppercase;
  }
  .sub {
    display: flex;
    flex-wrap: wrap;
  }

  .quote {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
  }
  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .label,
  h4 {
    margin: 0;
  }
  .big {
    font-variant-numeric: tabular-nums;
  }

  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.25fr);
  }
  .cols section {
    min-width: 0;
  }
  .cols section:first-child {
    padding-left: 0;
  }
  .cols section:last-child {
    padding-right: 0;
  }
  .gh,
  dl.three > div {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 72px 72px;
    gap: var(--space-2);
  }
  .n {
    text-align: right;
  }
  dl {
    margin: 0;
  }
  dl > div {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
  }
  dt {
    white-space: nowrap;
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
    text-align: right;
    white-space: nowrap;
  }

  .close {
    margin-right: auto;
  }

  /* ── Design V2 (OPTIONS.md §3 Contract modal): header, quote band on the sunken ground,
     three columns of 38px rows, payoff, footer actions. The shell comes from Modal `shell`. */
  :global(:root) .root {
    color: var(--text-primary);
    font-size: var(--text-24);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.02em;
  }
  :global(:root) .strike {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-24);
    font-weight: var(--weight-regular);
  }
  :global(:root) .name {
    align-items: center;
    gap: 10px;
  }
  :global(:root) .side {
    padding: 0 6px;
    border-radius: 5px;
    background: var(--up-bg);
    color: var(--up);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    letter-spacing: 0;
    line-height: 19px;
  }
  :global(:root) .side.put {
    background: var(--down-bg);
    color: var(--down);
  }
  :global(:root) .sub {
    align-items: center;
    gap: 0 10px;
    margin-top: 2px;
    color: var(--text-muted);
    font-size: 12.5px;
  }
  :global(:root) .exp,
  :global(:root) .occ {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  :global(:root) .left {
    padding: 0 6px;
    border-radius: 5px;
    background: var(--warn-bg);
    color: var(--warn);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
  }
  :global(:root) .quote {
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-sunken);
  }
  :global(:root) .cell {
    padding: 14px var(--space-4);
  }
  :global(:root) .cell + .cell {
    border-left: none;
  }
  :global(:root) .label {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-regular);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .big {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 22px;
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
  }
  :global(:root) .big.sell {
    color: var(--down);
  }
  :global(:root) .big.buy {
    color: var(--up);
  }
  :global(:root) .cols {
    gap: 28px;
    margin-top: 18px;
  }
  :global(:root) .cols section,
  :global(:root) .cols section:first-child,
  :global(:root) .cols section:last-child {
    padding: 0;
  }
  :global(:root) .cols section + section {
    border-left: none;
  }
  :global(:root) h4 {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .cols h4 {
    padding-bottom: var(--space-1);
  }
  :global(:root) .gh .n {
    color: var(--text-muted);
    font-weight: var(--weight-medium);
  }
  :global(:root) dl > div {
    align-items: center;
    height: 38px;
    padding: 0;
    border-top: none;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) dt {
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) dd {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  :global(:root) dd.them {
    color: var(--text-muted);
  }
  :global(:root) .pay {
    margin-top: var(--space-3);
    padding-top: var(--space-3);
    border-top: none;
  }
  :global(:root) .note {
    margin: var(--space-3) 0 0;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .close,
  :global(:root) .danger,
  :global(:root) .primary {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    box-shadow: none;
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
  }
  :global(:root) .close {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .danger {
    background: var(--down-bg);
    color: var(--down);
  }
  :global(:root) .primary {
    background: var(--primary);
    color: var(--primary-fg);
  }
  /* The shared footer draws every ghost button neutral; Sell keeps its down tint. */
  :global(:root .modal .modal-foot) button.ghost.danger {
    background: var(--down-bg);
    color: var(--down);
  }
  :global(:root) :is(.close, .danger, .primary):hover:not(:disabled) {
    filter: brightness(0.96);
  }

  @media (max-width: 767px) {
    .quote {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .cell {
      padding: var(--space-2) var(--space-3);
    }
    .cell + .cell {
      border-left: none;
    }
    .cols {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-4);
    }
    .cols section,
    .cols section:first-child,
    .cols section:last-child {
      padding: 0;
    }
    .cols section + section {
      border-left: none;
    }
  }
</style>
