<script>
  // The live book of the trading accounts granted to Charts: every open position as the
  // venue holds it now, with the figures a leveraged position is judged by (side, leverage,
  // unrealized P&L, liquidation price, funding so far). Read only: the same `book` read the
  // chart's trade panel uses, refreshed on a pulse; never an order path.
  //
  // Config: { variant, limit }.
  import { brokersApi } from '$lib/brokers/api.js';
  import { makePriceFmt, priceDigitsOfValues } from '$lib/modules/histviz/format.js';
  import { fmtNum, fmtPct, fmtSignedMoney, EM_DASH } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import WidgetState from './WidgetState.svelte';
  import { livePulse, LIVE } from '../live.svelte.js';

  /** The module whose broker grants this card reads under: the chart's trade panel. */
  const MODULE = 'histviz';

  let { item, editing } = $props();
  const limit = $derived(Math.max(1, Math.min(50, item.config?.limit ?? 8)));

  let rows = $state.raw(null);
  let err = $state('');
  /** Accounts whose read failed while others answered: named under the table. */
  let partial = $state('');
  const live = livePulse(LIVE.books);

  $effect(() => {
    live.n;
    if (editing) return;
    let alive = true;
    load()
      .then((r) => { if (alive) { rows = r.rows; partial = r.failed.join(' · '); err = ''; } })
      .catch((e) => { if (alive) err = e.message; });
    return () => { alive = false; };
  });

  /** Every account granted to Charts that reports positions, read together. An account whose
   *  read fails is named in the error line; the others still show. */
  async function load() {
    const accounts = ((await brokersApi.list(MODULE)) ?? []).filter((a) => a.capability?.positions);
    const books = await Promise.allSettled(accounts.map((a) => brokersApi.book(a.id, MODULE)));
    const out = [];
    const failed = [];
    books.forEach((b, i) => {
      const a = accounts[i];
      if (b.status === 'rejected') return failed.push(`${a.name}: ${b.reason?.message ?? b.reason}`);
      for (const w of b.value?.warnings ?? []) failed.push(`${a.name}: ${w}`);
      for (const p of b.value?.positions ?? []) out.push({ ...p, accountId: a.id, accountName: a.name });
    });
    if (failed.length && !out.length) throw new Error(failed.join(' · '));
    out.sort((x, y) => Math.abs(Number(y.unrealized_pnl) || 0) - Math.abs(Number(x.unrealized_pnl) || 0));
    return { rows: out, failed };
  }

  const shown = $derived((rows ?? []).slice(0, limit));
  const many = $derived(new Set((rows ?? []).map((p) => p.accountId)).size > 1);
  const withLever = $derived(shown.some((p) => p.leverage != null));
  const withLiq = $derived(shown.some((p) => p.liquidation_price != null));
  const withFunding = $derived(shown.some((p) => p.funding != null));
  // One total only when every position is counted in the same currency.
  const currencies = $derived([...new Set((rows ?? []).map((p) => p.currency ?? ''))]);
  const total = $derived(
    currencies.length === 1 ? (rows ?? []).reduce((s, p) => s + (Number(p.unrealized_pnl) || 0), 0) : null
  );

  const short = (p) => p.side === 'short';
  const mark = (p) => (Number(p.market_price) > 0 ? Number(p.market_price) : null);
  const priceFmt = (p) => makePriceFmt(priceDigitsOfValues([p.avg_price, p.market_price, p.liquidation_price].map(Number).filter((v) => v > 0)));
  /** How far the mark is from the liquidation price, in percent of the mark. */
  function room(p) {
    const liq = Number(p.liquidation_price);
    const m = mark(p);
    if (!(liq > 0) || !m) return null;
    return ((short(p) ? liq - m : m - liq) / m) * 100;
  }
  const tone = (v) => (v > 0 ? 'w-pos' : v < 0 ? 'w-neg' : '');
</script>

<WidgetState
  {editing}
  error={err}
  loading={rows === null}
  empty={rows?.length === 0}
  preview={$t('dashboard.widgets.brokerbook.preview')}
  emptyText={$t('dashboard.widgets.brokerbook.empty')}
  rows={4}
>
  <table class="w-tbl">
    <thead>
      <tr>
        <th>{$t('dashboard.widgets.brokerbook.position')}</th>
        <th class="num">{$t('dashboard.widgets.brokerbook.qty')}</th>
        <th class="num">{$t('dashboard.widgets.brokerbook.mark')}</th>
        <th class="num">{$t('dashboard.widgets.brokerbook.pnl')}</th>
        {#if withLever}<th class="num">{$t('dashboard.widgets.brokerbook.leverage')}</th>{/if}
        {#if withLiq}<th class="num" title={$t('histviz.trade.liqPriceHint')}>{$t('dashboard.widgets.brokerbook.liq')}</th>{/if}
        {#if withFunding}<th class="num" title={$t('histviz.trade.fundingHint')}>{$t('dashboard.widgets.brokerbook.funding')}</th>{/if}
      </tr>
    </thead>
    <tbody>
      {#each shown as p (`${p.accountId}:${p.native_id ?? p.symbol}:${p.side}:${p.account}`)}
        {@const f = priceFmt(p)}
        {@const r = room(p)}
        <tr>
          <td>
            <span class="pos">
              <span
                class="side {short(p) ? 'w-neg' : 'w-pos'}"
                title={$t(short(p) ? 'dashboard.widgets.brokerbook.short' : 'dashboard.widgets.brokerbook.long')}
                aria-label={$t(short(p) ? 'dashboard.widgets.brokerbook.short' : 'dashboard.widgets.brokerbook.long')}
              >{short(p) ? '▼' : '▲'}</span>
              <span class="w-name">{p.symbol}</span>
              {#if many}<span class="w-sub acct">{p.accountName}</span>{/if}
            </span>
          </td>
          <td class="num">{fmtNum(Number(p.qty), 8)}</td>
          <td class="num">{mark(p) ? f(mark(p)) : EM_DASH}</td>
          <td class="num {tone(Number(p.unrealized_pnl))}">
            {p.unrealized_pnl != null ? fmtSignedMoney(Number(p.unrealized_pnl), p.currency ?? '') : EM_DASH}
          </td>
          {#if withLever}
            <td class="num muted">{p.leverage != null ? `${fmtNum(Number(p.leverage), 2)}×` : EM_DASH}</td>
          {/if}
          {#if withLiq}
            <td class="num">
              {#if Number(p.liquidation_price) > 0}
                {f(Number(p.liquidation_price))}
                {#if r != null}<span class="muted room" title={$t('dashboard.widgets.brokerbook.roomHint')}>{fmtPct(r, 1)}</span>{/if}
              {:else}
                {EM_DASH}
              {/if}
            </td>
          {/if}
          {#if withFunding}
            <td class="num {tone(Number(p.funding))}">
              {p.funding != null ? fmtSignedMoney(Number(p.funding), p.currency ?? '') : EM_DASH}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
  {#if total != null}
    <div class="foot">
      <span class="muted">{$t('dashboard.widgets.brokerbook.total')}</span>
      <span class="w-num {tone(total)}">{fmtSignedMoney(total, currencies[0])}</span>
    </div>
  {/if}
  {#if partial}<p class="w-sub">{partial}</p>{/if}
</WidgetState>

<style>
  .pos {
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
  }
  .side {
    flex-shrink: 0;
    font-size: var(--text-11);
  }
  .acct {
    font-size: var(--text-11);
  }
  .muted {
    color: var(--text-muted);
  }
  .room {
    margin-left: var(--space-1);
    font-size: var(--text-11);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    padding-top: var(--space-2);
    font-size: var(--text-12);
  }
</style>
