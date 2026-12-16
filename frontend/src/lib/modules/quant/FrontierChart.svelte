<script>
  // Efficient frontier: scatter of the random-portfolio cloud (vol × return, colored by
  // Sharpe), with the min-volatility and max-Sharpe portfolios highlighted. Clicking a
  // highlighted point reports its weights via the onpick callback.
  import { onMount, onDestroy } from 'svelte';
  import * as echarts from 'echarts';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { t } from '$lib/i18n';
  import { fmtNum } from '$lib/format.js';
  import { quantPalette, valueAxis, tipBox } from './charts.js';

  let { frontier, onpick = () => {} } = $props(); // { labels, cloud, min_vol, max_sharpe }

  let el = $state();
  let chart;

  // Read inside the effect below, so a theme flip repaints the canvas. Inside the Quant page
  // the palette carries the V2 chart tokens.
  const colors = $derived(quantPalette(chartColors(), el));

  function pct(n) {
    return +(n * 100).toFixed(2);
  }

  // Design V2: the shared V2 axes (mono 10.5, locale ticks, the axis names in the text face),
  // the cloud on a neutral → teal → up ramp (high Sharpe still reads as good), max Sharpe as an
  // up diamond with its star, min volatility as a teal triangle, the dark tooltip in the locale.
  function build(f, p) {
    const cloud = f.cloud.map((q) => [pct(q.vol), pct(q.ret), +q.sharpe.toFixed(3)]);
    const sharpes = f.cloud.map((q) => q.sharpe);
    const n = (v) => fmtNum(v, 2);
    return {
      animation: false,
      grid: { left: 56, right: 20, top: 32, bottom: 70 },
      tooltip: {
        backgroundColor: p.band,
        borderWidth: 0,
        padding: [8, 10],
        textStyle: { color: p.onBand, fontFamily: p.mono, fontSize: 11.5 },
        extraCssText: 'border-radius:10px;box-shadow:0 12px 28px -14px rgba(7,11,13,.55);',
        formatter: (q) =>
          q.seriesName === 'cloud'
            ? tipBox(p, '', [{ color: q.color, name: '', value: $t('quant.frontier.tooltipCloud', { vol: n(q.value[0]), ret: n(q.value[1]), sharpe: fmtNum(q.value[2], 3) }) }])
            : tipBox(p, q.seriesName, [{ color: q.color, name: '', value: $t('quant.frontier.tooltipPoint', { name: '', vol: n(q.value[0]), ret: n(q.value[1]) }).split('<br/>').pop() }])
      },
      xAxis: valueAxis(p, { name: $t('quant.frontier.volatilityAxis'), nameLocation: 'middle', nameGap: 28 }),
      yAxis: valueAxis(p, { name: $t('quant.frontier.returnAxis'), nameGap: 14 }),
      visualMap: {
        min: Math.min(...sharpes),
        max: Math.max(...sharpes),
        dimension: 2,
        orient: 'horizontal',
        left: 'center',
        bottom: 0,
        itemHeight: 140,
        itemWidth: 10,
        text: [$t('quant.frontier.highSharpe'), $t('quant.frontier.lowSharpe')],
        textStyle: { color: p.axis, fontFamily: p.sans, fontSize: 11 },
        inRange: { color: [p.surface2, p.teal, p.up] },
        seriesIndex: 0
      },
      series: [
        { name: 'cloud', type: 'scatter', symbolSize: 5, data: cloud, itemStyle: { opacity: 0.7 } },
        {
          name: $t('quant.frontier.maxSharpe'),
          type: 'scatter',
          symbol: 'diamond',
          symbolSize: 18,
          data: [[pct(f.max_sharpe.vol), pct(f.max_sharpe.ret)]],
          itemStyle: { color: p.up },
          label: { show: true, formatter: '★', color: p.greenContrast, fontSize: 11 }
        },
        {
          name: $t('quant.frontier.minVolatility'),
          type: 'scatter',
          symbol: 'triangle',
          symbolSize: 16,
          data: [[pct(f.min_vol.vol), pct(f.min_vol.ret)]],
          itemStyle: { color: p.teal }
        }
      ]
    };
  }

  onMount(() => {
    chart = echarts.init(el, null, { renderer: 'canvas' });
    const ro = new ResizeObserver(() => chart?.resize());
    ro.observe(el);
    chart.on('click', (p) => {
      if (p.seriesName === $t('quant.frontier.maxSharpe')) onpick('max_sharpe');
      else if (p.seriesName === $t('quant.frontier.minVolatility')) onpick('min_vol');
    });
    return () => ro.disconnect();
  });
  onDestroy(() => chart?.dispose());

  $effect(() => {
    if (chart && frontier) chart.setOption(build(frontier, colors), true);
  });
</script>

<div class="chart" bind:this={el} role="img" aria-label={$t('quant.page.efficientFrontier')}></div>

<style>
  .chart {
    width: 100%;
    height: 380px;
  }
  @media (max-width: 767px) {
    .chart {
      height: 300px;
    }
  }
</style>
