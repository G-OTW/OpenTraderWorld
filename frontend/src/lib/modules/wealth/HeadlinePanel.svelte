<script>
  // The headline block: net worth at 28px, its change over the picked period, the period
  // chips, the Nominal / Real switch and the estimated share on one row; the curve under it
  // (estimates dashed); then the tiles: assets, liabilities, liquid, runway, stale.
  //
  // The page owns `bd` (it also feeds the composition and the table) and the period, so
  // one filter row scopes everything. This panel owns the Real curve and the two reads the
  // tiles need (liquid flags, the Subscriptions forecast).
  import Icon from '$lib/ui/Icon.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ChartFrame from '$lib/ui/charts/ChartFrame.svelte';
  import TimeSeries from '$lib/ui/charts/TimeSeries.svelte';
  import Bars from '$lib/ui/charts/Bars.svelte';
  import Delta from '$lib/ui/charts/Delta.svelte';
  import { wealthApi, monthLabel } from './api.js';
  import { deflate, curveChange, runway, liquidTotal, PERIODS } from './engine.js';
  import { money, signedMoney, compactMoney, pct } from './view.js';
  import { fundamentalsApi } from '$lib/modules/fundamentals/api.js';
  import { fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import HeroBand from '$lib/ui/HeroBand.svelte';
  import { toneOf } from '$lib/ui/charts/palette.js';

  let {
    /** The breakdown for the page filter and period. */
    bd = null,
    /** The curve for the period (ALL already trimmed). */
    points = [],
    currency = 'USD',
    /** Date of the latest recorded valuation in view: what comes after it is the estimated
     *  tail, drawn dashed. */
    lastValued = null,
    period = $bindable('1Y'),
    settings = {},
    /** (amount, from) => amount in `currency`, or null without a rate. */
    toDisplay = (v) => v,
    reloadKey = 0
  } = $props();

  // 'nominal' | 'real': the curve deflated by the CPI series picked in Settings.
  let mode = $state('nominal');
  let shape = $state('line'); // line | bars
  let real = $state(null);
  let realError = $state('');
  let realLoading = $state(false);

  async function loadReal() {
    realLoading = true;
    realError = '';
    try {
      real = await wealthApi.real(settings?.cpi_series_id ?? null);
    } catch (e) {
      realError = e.message;
      real = null;
    }
    realLoading = false;
  }
  $effect(() => {
    void settings?.cpi_series_id;
    if (mode === 'real') loadReal();
  });
  // The US CPI from FRED, added to Fundamentals the way its Macro page adds a series.
  async function loadCpi() {
    realLoading = true;
    realError = '';
    try {
      await fundamentalsApi.addSeries('fred', 'CPIAUCSL', 'inflation');
      realError = $t('wealth.real.loading');
      await loadReal();
    } catch (e) {
      realError = e.message;
    }
    realLoading = false;
  }

  // While the series loads the real chart is empty, never the nominal curve under a Real label.
  const shown = $derived(
    mode === 'real' ? (real?.observations?.length ? deflate(points, real.observations) : []) : points
  );
  const realOff = $derived(mode === 'real' && !realLoading && (realError || (real && !real.observations?.length)));
  const change = $derived(curveChange(shown));
  const headline = $derived(mode === 'real' && shown.length ? shown[shown.length - 1].net_worth : bd?.net_worth);
  const estShare = $derived(bd?.net_worth ? Math.abs(bd.estimated_value ?? 0) / Math.abs(bd.net_worth) : 0);

  const isEst = (p) => Math.abs(p?.estimated ?? 0) > 1e-9;
  // Dashed is the tail past the last real valuation: a curve that is 99% recorded with a
  // drifting house in it is measured history, not a projection. Earlier points still name
  // their estimated part in the tooltip.
  const isTail = (p) => isEst(p) && (!lastValued || p.at > lastValued);
  const yearly = $derived(bd?.points?.length > 1 && shown.length > 1 && daysBetween(shown[0].at, shown[1].at) > 200);
  function daysBetween(a, b) {
    return (new Date(b + 'T00:00:00') - new Date(a + 'T00:00:00')) / 86400000;
  }
  const series = $derived([
    {
      key: 'nw',
      label: $t('wealth.page.netWorth'),
      tone: 'trend',
      points: shown.map((p) => [
        p.at,
        p.net_worth,
        isTail(p) ? $t('wealth.drift.tip', { amount: money(p.estimated, currency) }) : null
      ])
    }
  ]);
  const barCats = $derived(shown.map((p) => (yearly ? p.at.slice(0, 4) : monthLabel(p.at))));
  const fmt = (v) => money(v, currency);
  const axis = (v) => compactMoney(v, currency);

  // Tiles. Liquid reads the categories flagged in Liquidity; runway adds the Subscriptions
  // forecast to the monthly expenses set in Goals.
  let cats = $state([]);
  let subs = $state(null);
  $effect(() => {
    void reloadKey;
    wealthApi.categories().then((c) => (cats = c)).catch(() => (cats = []));
    wealthApi
      .subscriptionsForecast()
      .then((f) => (subs = { monthly: f.monthly_avg ?? 0, currency: f.currency }))
      .catch(() => (subs = null));
  });
  const liquid = $derived(liquidTotal(bd?.by_category ?? {}, cats.filter((c) => c.liquid).map((c) => c.name)));
  const subsMonthly = $derived(subs ? toDisplay(subs.monthly, subs.currency) : null);
  const run = $derived(runway(liquid, settings?.monthly_expenses, subsMonthly));
  const staleList = $derived(bd?.stale ?? []);

  // The headline lives in the hero band, the cents dimmed after the whole part.
  const headlineText = $derived(money(headline, currency));
  const split = $derived.by(() => {
    const m = /^(.*?)([.,]\d{1,2})(\D*)$/.exec(headlineText);
    return m ? { whole: m[1], cents: m[2], tail: m[3] } : { whole: headlineText, cents: '', tail: '' };
  });
  const changeTone = $derived(toneOf(change.pct ?? change.abs));
</script>

{#snippet chart(h, scoped)}
  <ChartFrame
    height={h}
    loading={mode === 'real' && realLoading && !real}
    unavailable={realOff
      ? { reason: $t('wealth.real.none'), icon: 'trending-up', action: { label: $t('wealth.real.load'), onclick: loadCpi } }
      : shown.length === 0
        ? { reason: $t('wealth.netWorthChart.empty'), icon: 'trending-up' }
        : null}
  >
    {#if shape === 'bars'}
      <Bars
        categories={barCats}
        series={[{ key: 'nw', label: $t('wealth.page.netWorth'), values: shown.map((p) => p.net_worth), dashed: shown.map(isTail) }]}
        format={fmt}
        axisFormat={axis}
        height={h}
        estimateLabel={$t('wealth.drift.series')}
        ariaLabel={$t('wealth.page.netWorth')}
        {scoped}
      />
    {:else}
      <TimeSeries
        {series}
        area
        format={fmt}
        axisFormat={axis}
        height={h}
        change="abs"
        estimateLabel={$t('wealth.drift.series')}
        ariaLabel={$t('wealth.page.netWorth')}
        {scoped}
      />
    {/if}
  </ChartFrame>
{/snippet}

{#snippet notes()}
  {#if mode === 'real' && real?.selected && !realOff}
    <p class="note">{$t('wealth.real.note', { series: real.series.find((x) => x.id === real.selected)?.title ?? '' })}</p>
  {/if}
  {#if realOff}<ErrorText error={realError} />{/if}
  {#if bd?.unconverted > 0}
    <p class="warn"><Icon name="alert-triangle" size={13} /> {$t('wealth.page.unconvertedWarning', { count: bd.unconverted, currency })}</p>
  {/if}
{/snippet}

{#snippet controls(cls)}
  <div class={cls} role="group" aria-label={$t('wealth.period.group')}>
    {#each PERIODS as p (p)}
      <button class:active={period === p} aria-pressed={period === p} onclick={() => (period = p)}>{$t(`wealth.period.${p}`)}</button>
    {/each}
  </div>
  <div class={cls} role="group" aria-label={$t('wealth.real.group')}>
    <button class:active={mode === 'nominal'} aria-pressed={mode === 'nominal'} onclick={() => (mode = 'nominal')}>{$t('wealth.real.nominal')}</button>
    <button class:active={mode === 'real'} aria-pressed={mode === 'real'} onclick={() => (mode = 'real')}>{$t('wealth.real.real')}</button>
  </div>
  <div class="{cls} icons" role="group" aria-label={$t('wealth.page.chartShapeGroup')}>
    <button class:active={shape === 'line'} aria-pressed={shape === 'line'} title={$t('wealth.page.line')} aria-label={$t('wealth.page.line')} onclick={() => (shape = 'line')}><Icon name="trending-up" size={13} /></button>
    <button class:active={shape === 'bars'} aria-pressed={shape === 'bars'} title={$t('wealth.page.bars')} aria-label={$t('wealth.page.bars')} onclick={() => (shape = 'bars')}><Icon name="bar-chart" size={13} /></button>
  </div>
{/snippet}

<HeroBand label={$t('wealth.page.netWorth')}>
  <div class="band-col hb-main">
    <div class="hb-top">
      <span class="band-label">{$t('wealth.page.netWorth')} · {currency}{mode === 'real' ? ` · ${$t('wealth.real.real')}` : ''}</span>
      <span class="hb-count">{$t('wealth.page.assetCount', { count: bd?.asset_count ?? 0 })}</span>
      <span class="hb-ctl">{@render controls('bseg')}</span>
    </div>
    <div class="hb-value">{split.whole}<span class="cents">{split.cents}</span>{split.tail}</div>
    {#if change.abs != null}
      <div class="hb-change">
        {#if change.pct != null}
          <span class="hb-chip {changeTone}"><Delta value={change.pct} digits={1} /></span>
        {/if}
        <span class="hb-since">{signedMoney(change.abs, currency)} {$t('wealth.headline.since', { date: change.from })}</span>
      </div>
    {/if}
    {#if estShare > 0}
      <p class="est-line"><span class="est-mark" aria-hidden="true"></span>{$t('wealth.drift.share', { pct: (estShare * 100).toFixed(1) })} ({money(bd.estimated_value, currency)})</p>
    {/if}
    <div class="hb-chart">{@render chart(200, true)}</div>
    {@render notes()}
  </div>
  <div class="band-col raised hb-kpis">
    <div class="kv">
      <p>{$t('wealth.page.assets')}</p>
      <div class="kv-v">{money(bd?.assets_value, currency)}</div>
      <div class="kv-h">{$t('wealth.page.assetCount', { count: bd?.asset_count ?? 0 })}</div>
    </div>
    <div class="kv">
      <p>{$t('wealth.page.liabilities')}</p>
      <div class="kv-v">{bd?.liabilities_value ? signedMoney(-bd.liabilities_value, currency) : money(0, currency)}</div>
      {#if bd?.assets_value > 0 && bd?.liabilities_value}<div class="kv-h">{$t('wealth.page.ofAssets', { pct: pct((bd.liabilities_value / bd.assets_value) * 100) })}</div>{/if}
    </div>
    <div class="kv">
      <p>{$t('wealth.liquidity.liquid')}</p>
      <div class="kv-v">{liquid == null ? $t('wealth.page.na') : money(liquid, currency)}</div>
      <div class="kv-h">{liquid == null ? $t('wealth.liquidity.flagOne') : bd?.net_worth > 0 ? $t('wealth.page.ofNetWorth', { pct: pct((liquid / bd.net_worth) * 100) }) : ''}</div>
    </div>
    <div class="kv">
      <p>{$t('wealth.liquidity.runway')}</p>
      <div class="kv-v">{run.months != null ? $t('wealth.liquidity.months', { n: fmtNum(run.months, 1) }) : $t('wealth.page.na')}</div>
      <div class="kv-h">
        {run.months != null
          ? $t('wealth.page.perMonth', { amount: money(run.cost, currency) })
          : run.reason === 'no_cost'
            ? $t('wealth.liquidity.setExpenses')
            : $t('wealth.liquidity.flagOne')}
      </div>
    </div>
    <div class="kv">
      <p>{$t('wealth.page.stale')}</p>
      <div class="kv-v" class:warnv={staleList.length > 0}>{staleList.length}</div>
      <div class="kv-h">
        {staleList.length
          ? staleList[0].age_days == null
            ? $t('wealth.page.staleNever', { name: staleList[0].name })
            : $t('wealth.page.staleOldest', { name: staleList[0].name, days: staleList[0].age_days })
          : $t('wealth.page.staleNone')}
      </div>
    </div>
  </div>
</HeroBand>

<style>
  .est-line {
    margin: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--dim);
    font-size: 10px;
    font-weight: var(--weight-semibold);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .est-mark {
    width: 16px;
    border-top: 2px dashed var(--accent);
  }
  .note {
    margin: 0;
    color: var(--muted);
    font-size: var(--text-12);
  }
  .warn {
    margin: 0;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--amber-ink);
    font-size: var(--text-12);
  }

  /* ══ Design V2: the headline in the hero band (mywealth.html) ══ */
  .band-col.hb-main {
    flex: 999 1 560px;
  }
  .hb-top {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .hb-count {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
  }
  .hb-ctl {
    margin-left: auto;
    display: inline-flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .bseg {
    display: inline-flex;
    padding: 2px;
    border-radius: 8px;
    background: var(--bg-band-raised);
  }
  .bseg button {
    display: inline-flex;
    align-items: center;
    height: 22px;
    padding: 0 var(--space-2);
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-on-band-muted);
    font-family: var(--font-mono);
    font-size: 10.5px;
    cursor: pointer;
  }
  .bseg button:hover {
    color: var(--text-on-band);
  }
  .bseg button.active {
    background: var(--accent);
    color: var(--accent-fg);
  }
  .hb-value {
    margin-top: 6px;
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: var(--text-46);
    font-weight: var(--weight-medium);
    letter-spacing: -0.045em;
    line-height: 1.1;
    color: var(--text-on-band);
    overflow-wrap: anywhere;
  }
  .hb-value .cents {
    color: var(--text-on-band-muted);
  }
  .hb-change {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
    margin-top: 6px;
  }
  .hb-chip {
    display: inline-flex;
    align-items: center;
    padding: 0 6px;
    border-radius: 5px;
    line-height: 19px;
    font-size: var(--text-11);
    background: var(--neutral-chip-bg);
  }
  .hb-chip.up {
    background: var(--up-bg);
  }
  .hb-chip.down {
    background: var(--down-bg);
  }
  .hb-chip :global(.delta) {
    font-size: var(--text-11);
  }
  .hb-since {
    font-family: var(--font-mono);
    font-size: var(--text-12);
    color: var(--text-on-band-muted);
  }
  .hb-chart {
    margin-top: var(--space-4);
  }
  .hb-main .est-line {
    margin-top: var(--space-2);
    font-size: var(--text-12);
    font-weight: var(--weight-regular);
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-on-band-muted);
  }
  .hb-main .est-mark {
    border-top-color: var(--text-on-band-accent);
  }
  .band-col.hb-kpis {
    flex: 1 1 260px;
    min-width: 240px;
  }
  .kv {
    padding: var(--space-3) 0;
    box-shadow: inset 0 -1px 0 var(--border-band);
  }
  .kv:last-child {
    box-shadow: none;
  }
  .kv p {
    margin: 0 0 2px;
    font-size: var(--text-12);
    color: var(--text-on-band-accent);
  }
  .kv-v {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: 18px;
    color: var(--text-on-band);
  }
  .kv-v.warnv {
    color: var(--warn);
  }
  .kv-h {
    font-size: var(--text-12);
    color: var(--text-on-band-muted);
  }
  @media (max-width: 767px) {
    .hb-value {
      font-size: var(--text-28);
    }
    .hb-ctl {
      margin-left: 0;
    }
    .bseg button {
      min-height: 44px;
    }
    .hb-kpis {
      min-width: 0;
    }
  }
</style>
