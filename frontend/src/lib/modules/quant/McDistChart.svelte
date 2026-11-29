<script>
  // Two distribution histograms from the Monte-Carlo run: final equity (with the starting
  // capital marked) and max drawdown (positive fraction). Redraws on data/theme change.
  import { onMount, onDestroy } from 'svelte';
  import * as echarts from 'echarts';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { t } from '$lib/i18n';
  import { fmtNum } from '$lib/format.js';
  import { quantPalette, valueAxis, title as titleOf, tipBox } from './charts.js';

  let { result } = $props(); // MonteCarloResult
  let el = $state();
  let chart;
  // Inside the Quant page the palette carries the V2 chart tokens.
  const colors = $derived(quantPalette(chartColors(), el));
  // Below this width the two histograms stack instead of sharing the row.
  const STACK_BELOW = 520;
  let narrow = $state(false);

  // Histogram → [midpoint, count] bars, plus the bar width from the edges.
  function bars(h, scale = 1) {
    const { edges, counts } = h;
    return counts.map((c, i) => [+(((edges[i] + edges[i + 1]) / 2) * scale).toFixed(3), c]);
  }

  // Design V2: final equity as neutral bars (ink at 70%) with the start as a dashed neutral line
  // and its mono label; max drawdown in the down colour (a loss); V2 axes, horizontal grid only;
  // the dark tooltip (bin value in the locale, count).
  function build(r, p, stacked) {
    const eqBars = bars(r.final_histogram, 1);
    const ddBars = bars(r.drawdown_histogram, 100);
    const pickRow = (list) => list.filter(Boolean)[0];
    return {
      animation: false,
      grid: stacked
        ? [{ left: 56, right: 24, top: 30, height: 200 }, { left: 56, right: 24, top: 290, height: 200 }]
        : [{ left: 56, right: 24, top: 30, width: '40%', height: 200 }, { right: 24, left: '58%', top: 30, height: 200 }],
      title: [
        titleOf(p, $t('quant.mc.finalEquityDist'), { left: 56, top: 4 }),
        titleOf(p, $t('quant.mc.maxDrawdownDist'), { left: stacked ? 56 : '58%', top: stacked ? 264 : 4 })
      ],
      tooltip: {
        trigger: 'axis',
        axisPointer: { type: 'line', snap: false, lineStyle: { color: p.axis, width: 1 } },
        backgroundColor: p.band,
        borderWidth: 0,
        padding: [8, 10],
        textStyle: { color: p.onBand, fontFamily: p.mono, fontSize: 11.5 },
        extraCssText: 'border-radius:10px;box-shadow:0 12px 28px -14px rgba(7,11,13,.55);',
        formatter: (items) => {
          const x = pickRow(Array.isArray(items) ? items : [items]);
          if (!x) return '';
          const v = Array.isArray(x.value) ? x.value : [x.axisValue, x.value];
          const head = x.seriesIndex === 1 ? `${fmtNum(v[0], 2)}%` : fmtNum(v[0], 0);
          return tipBox(p, head, [{ color: x.seriesIndex === 1 ? p.down : p.text, name: '', value: fmtNum(v[1], 0) }]);
        }
      },
      xAxis: [
        valueAxis(p, { gridIndex: 0, scale: true, axisLine: { show: true, lineStyle: { color: p.hair } }, splitLine: { show: false } }),
        valueAxis(p, { gridIndex: 1, axisLabel: { formatter: '{value}%' }, axisLine: { show: true, lineStyle: { color: p.hair } }, splitLine: { show: false } })
      ],
      yAxis: [valueAxis(p, { gridIndex: 0 }), valueAxis(p, { gridIndex: 1 })],
      series: [
        {
          type: 'bar',
          xAxisIndex: 0,
          yAxisIndex: 0,
          data: eqBars,
          barWidth: '90%',
          itemStyle: { color: p.text, opacity: 0.7 },
          markLine: {
            symbol: 'none',
            silent: true,
            data: [{ xAxis: +r.start_capital.toFixed(2), label: { formatter: $t('quant.mc.start'), color: p.axis, fontFamily: p.mono, fontSize: 10.5, position: 'insideEndTop' }, lineStyle: { color: p.axis, type: 'dashed', width: 1 } }]
          }
        },
        { type: 'bar', xAxisIndex: 1, yAxisIndex: 1, data: ddBars, barWidth: '90%', itemStyle: { color: p.down, opacity: 0.7 } }
      ]
    };
  }

  onMount(() => {
    chart = echarts.init(el, null, { renderer: 'canvas' });
    const ro = new ResizeObserver(() => {
      narrow = el.clientWidth < STACK_BELOW;
      chart?.resize();
    });
    ro.observe(el);
    return () => ro.disconnect();
  });
  onDestroy(() => chart?.dispose());

  $effect(() => {
    if (chart && result) chart.setOption(build(result, colors, narrow), true);
  });
</script>

<div class="chart" bind:this={el} style:height={narrow ? '520px' : undefined} role="img" aria-label={$t('quant.mc.distributions')}></div>

<style>
  .chart {
    width: 100%;
    height: 260px;
  }
</style>
