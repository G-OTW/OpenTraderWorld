<script>
  // Equity fan chart: the p5–p95 and p25–p75 percentile bands of the resampled equity paths
  // across trade steps, with the median line and the actual realized curve overlaid. Bands are
  // drawn as a base (transparent) series plus a stacked filled band on top. Redraws on
  // data/theme change.
  import { onMount, onDestroy } from 'svelte';
  import * as echarts from 'echarts';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { t } from '$lib/i18n';
  import { fmtNum } from '$lib/format.js';
  import { quantPalette, valueAxis, categoryAxis, tipBox } from './charts.js';

  let { result } = $props(); // MonteCarloResult
  let el = $state();
  let chart;
  // Inside the Quant page the palette carries the V2 chart tokens.
  const colors = $derived(quantPalette(chartColors(), el));

  // Design V2 (QUANT.md §3 bands): the median as a teal line, the percentile bands as teal fills
  // (p5 to p95 at 10%, p25 to p75 at 22%), the realized curve dashed in ink, the ruin threshold as
  // a dashed down-colour line with its mono label; V2 axes; the dark tooltip (trade, percentiles
  // in the locale, the median row teal).
  function build(r, p) {
    const steps = r.fan.map((f) => f.step);
    const fx = (k) => r.fan.map((f) => +f[k].toFixed(2));
    const p5 = fx('p5'), p25 = fx('p25'), p50 = fx('p50'), p75 = fx('p75'), p95 = fx('p95');
    const curve = r.actual_curve ?? [];
    const actual = steps.map((s) => (s < curve.length ? +curve[s].toFixed(2) : null));
    const band = (name, base, top, stackId, opacity) => [
      { name: `${name}-base`, type: 'line', stack: stackId, data: base, lineStyle: { opacity: 0 }, symbol: 'none', areaStyle: { opacity: 0 }, silent: true, z: 1, tooltip: { show: false } },
      { name, type: 'line', stack: stackId, data: top.map((v, i) => +(v - base[i]).toFixed(2)), lineStyle: { opacity: 0 }, symbol: 'none', areaStyle: { color: p.teal, opacity }, silent: true, z: 1, tooltip: { show: false } }
    ];
    const n0 = (v) => (v == null ? '−' : fmtNum(v, 0));
    return {
      animation: false,
      grid: { left: 64, right: 20, top: 20, bottom: 56 },
      tooltip: {
        trigger: 'axis',
        backgroundColor: p.band,
        borderWidth: 0,
        padding: [8, 10],
        textStyle: { color: p.onBand, fontFamily: p.mono, fontSize: 11.5 },
        extraCssText: 'border-radius:10px;box-shadow:0 12px 28px -14px rgba(7,11,13,.55);',
        axisPointer: { lineStyle: { color: p.axis, width: 1 } },
        formatter: (items) => {
          const fp = r.fan[items[0]?.dataIndex];
          const a = actual[items[0]?.dataIndex];
          const rows = [
            { name: 'p95', value: n0(fp?.p95) },
            { name: 'p75', value: n0(fp?.p75) },
            { color: p.teal, name: 'p50', value: n0(fp?.p50) },
            { name: 'p25', value: n0(fp?.p25) },
            { name: 'p5', value: n0(fp?.p5) }
          ];
          if (a != null) rows.push({ color: p.text, name: $t('quant.mc.actual'), value: n0(a) });
          return tipBox(p, `${$t('quant.mc.trade')} ${fmtNum(fp?.step ?? 0, 0)}`, rows);
        }
      },
      xAxis: categoryAxis(p, steps, { name: $t('quant.mc.tradeNumber'), nameLocation: 'middle', nameGap: 30 }),
      yAxis: valueAxis(p, { scale: true, name: $t('quant.mc.equity') }),
      series: [
        ...band('p5-95', p5, p95, 'outer', 0.1),
        ...band('p25-75', p25, p75, 'inner', 0.22),
        { name: $t('quant.mc.median'), type: 'line', data: p50, lineStyle: { color: p.teal, width: 1.8 }, itemStyle: { color: p.teal }, symbol: 'none', z: 3 },
        { name: $t('quant.mc.actual'), type: 'line', data: actual, lineStyle: { color: p.text, width: 1.5, type: 'dashed' }, itemStyle: { color: p.text }, symbol: 'none', z: 4 },
        {
          name: $t('quant.mc.ruinLevel'),
          type: 'line',
          data: [],
          markLine: {
            symbol: 'none',
            silent: true,
            data: [{ yAxis: +r.ruin_level.toFixed(2), label: { formatter: $t('quant.mc.ruin'), color: p.down, fontFamily: p.mono, fontSize: 10.5, position: 'insideEndTop' }, lineStyle: { color: p.down, type: 'dashed', width: 1 } }]
          }
        }
      ]
    };
  }

  onMount(() => {
    chart = echarts.init(el, null, { renderer: 'canvas' });
    const ro = new ResizeObserver(() => chart?.resize());
    ro.observe(el);
    return () => ro.disconnect();
  });
  onDestroy(() => chart?.dispose());

  $effect(() => {
    if (chart && result) chart.setOption(build(result, colors), true);
  });
</script>

<div class="chart" bind:this={el} role="img" aria-label={$t('quant.mc.equityFan')}></div>

<style>
  .chart {
    width: 100%;
    height: 360px;
  }
  @media (max-width: 767px) {
    .chart {
      height: 300px;
    }
  }
</style>
