<script>
  // Two stacked charts for one asset: the drawdown curve (underwater plot) and the return
  // distribution histogram with the VaR threshold marked. Redraws when `result` changes.
  import { onMount, onDestroy } from 'svelte';
  import * as echarts from 'echarts';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { t } from '$lib/i18n';
  import { fmtNum } from '$lib/format.js';
  import { quantPalette, valueAxis, categoryAxis, tooltip, title, tipBox, fmtTipDate } from './charts.js';

  let { result } = $props();

  let el = $state();
  let chart;

  // Read inside the effect below, so a theme flip repaints the canvas. Inside the Quant page
  // the palette carries the V2 chart tokens (`quantPalette`).
  const colors = $derived(quantPalette(chartColors(), el));

  // Design V2 (QUANT.md §3): drawdown as a down-colour line over a 12% area with a solid zero
  // hairline; the distribution as neutral bars (ink at 70%) with the VaR as a dashed down-colour
  // line and its mono label; horizontal gridlines only; mono 10.5 axis labels in the locale (the
  // % sits in the chart titles); the dark tooltip with the bar date in the locale and UTC.
  function build(r, p) {
    const ddX = r.drawdown_curve.map((q) => q.ts);
    const ddY = r.drawdown_curve.map((q) => +(q.dd * 100).toFixed(3));
    const edges = r.histogram.edges;
    const bins = r.histogram.counts.map((c, i) => [+(((edges[i] + edges[i + 1]) / 2) * 100).toFixed(3), c]);
    const varX = -(r.var_hist * 100);
    const pct = (v) => `${fmtNum(v, 2)}%`;
    return {
      animation: false,
      grid: [
        { left: 56, right: 20, top: 30, height: 150 },
        { left: 56, right: 20, top: 240, height: 150 }
      ],
      title: [
        title(p, $t('quant.charts.drawdownPct'), { left: 56, top: 4 }),
        title(p, $t('quant.charts.returnDistributionPct'), { left: 56, top: 214 })
      ],
      tooltip: tooltip(p, {
        // Free-moving vertical cursor on the distribution: don't snap to bin midpoints.
        axisPointer: { type: 'line', snap: false, lineStyle: { color: p.axis, width: 1 } },
        formatter: (params) => {
          const list = (Array.isArray(params) ? params : [params]).filter(Boolean);
          const x = list[0];
          if (!x) return '';
          if (x.axisIndex === 0 || x.axisType === 'xAxis.category') {
            return tipBox(p, fmtTipDate(x.axisValueLabel ?? x.axisValue), [{ color: p.down, name: '', value: pct(x.value) }]);
          }
          const v = Array.isArray(x.value) ? x.value : [x.axisValue, x.value];
          return tipBox(p, pct(v[0]), [{ color: p.text, name: '', value: fmtNum(v[1], 0) }]);
        }
      }),
      xAxis: [
        categoryAxis(p, ddX, { gridIndex: 0, axisLabel: { show: false }, axisLine: { show: false } }),
        valueAxis(p, {
          gridIndex: 1,
          axisLine: { show: true, lineStyle: { color: p.hair } },
          splitLine: { show: false },
          axisPointer: { snap: false }
        })
      ],
      yAxis: [valueAxis(p, { gridIndex: 0, max: 0 }), valueAxis(p, { gridIndex: 1 })],
      series: [
        {
          type: 'line',
          xAxisIndex: 0,
          yAxisIndex: 0,
          data: ddY,
          symbol: 'none',
          lineStyle: { color: p.down, width: 1.5 },
          itemStyle: { color: p.down },
          areaStyle: { color: p.down, opacity: 0.12 },
          markLine: {
            symbol: 'none',
            silent: true,
            label: { show: false },
            data: [{ yAxis: 0, lineStyle: { color: p.zero, type: 'solid', width: 1 } }]
          }
        },
        {
          type: 'bar',
          xAxisIndex: 1,
          yAxisIndex: 1,
          data: bins,
          barWidth: '90%',
          itemStyle: { color: p.text, opacity: 0.7 },
          markLine: {
            symbol: 'none',
            silent: true,
            data: [
              {
                xAxis: +varX.toFixed(3),
                label: { formatter: $t('quant.charts.varLabel'), color: p.down, fontFamily: p.mono, fontSize: 10.5, position: 'insideEndTop' },
                lineStyle: { color: p.down, type: 'dashed', width: 1 }
              }
            ]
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

<div class="chart" bind:this={el} role="img" aria-label="{$t('quant.charts.drawdownPct')} · {$t('quant.charts.returnDistributionPct')}"></div>

<style>
  .chart {
    width: 100%;
    height: 420px;
  }
</style>
