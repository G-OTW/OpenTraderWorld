<script>
  // Correlation matrix as a heatmap. Diverging color scale: --diverge-neg (−1) → a neutral
  // midpoint → --diverge-pos (+1). Answers "am I diversified or buying the same thing twice?".
  //
  // No number is drawn in the cell. A diverging ramp necessarily passes through a
  // mid-lightness band where neither a dark nor a light ink reaches 4.5:1 (measured: it
  // tops out around 4.2:1 whatever the arm colors), so the value lives in the hover
  // tooltip and the visualMap legend decodes the scale.
  import { onMount, onDestroy } from 'svelte';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import * as echarts from 'echarts';
  import { fmtNum } from '$lib/format.js';
  import { quantPalette, tipBox } from './charts.js';
  import { t } from '$lib/i18n';

  let { corr } = $props(); // { labels, matrix }

  let el = $state();
  let chart;

  // Read inside the effect below, so a theme flip repaints the canvas. Inside the Quant page
  // the palette carries the V2 chart tokens.
  const colors = $derived(quantPalette(chartColors(), el));

  // Design V2 (as the watchlist correlation): cells with 4px surface gutters and radius 8, the
  // diverging ramp from the down colour through neutral to the up colour, no striped split
  // areas, mono 10.5 labels (not rotated for a short basket), a mono legend in the locale and
  // the dark tooltip (pair, coefficient). Still no number in the cell (see above).
  function buildV2(c, p) {
    const data = [];
    for (let i = 0; i < c.labels.length; i++) for (let j = 0; j < c.labels.length; j++) data.push([j, i, +c.matrix[i][j].toFixed(2)]);
    const lbl = { color: p.axis, fontFamily: p.mono, fontSize: 10.5 };
    return {
      animation: false,
      tooltip: {
        backgroundColor: p.band,
        borderWidth: 0,
        padding: [8, 10],
        textStyle: { color: p.onBand, fontFamily: p.mono, fontSize: 11.5 },
        extraCssText: 'border-radius:10px;box-shadow:0 12px 28px -14px rgba(7,11,13,.55);',
        formatter: (cell) => tipBox(p, `${c.labels[cell.value[1]]} ↔ ${c.labels[cell.value[0]]}`, [{ color: cell.color, name: '', value: fmtNum(cell.value[2], 2) }])
      },
      grid: { left: 90, right: 20, top: 20, bottom: 60 },
      xAxis: { type: 'category', data: c.labels, axisLine: { show: false }, axisTick: { show: false }, axisLabel: { ...lbl, rotate: c.labels.length > 5 ? 30 : 0 }, splitArea: { show: false } },
      yAxis: { type: 'category', data: c.labels, axisLine: { show: false }, axisTick: { show: false }, axisLabel: lbl, splitArea: { show: false } },
      visualMap: {
        min: -1,
        max: 1,
        calculable: true,
        orient: 'horizontal',
        left: 'center',
        bottom: 0,
        itemHeight: 160,
        itemWidth: 10,
        inRange: { color: [p.down, p.surface2, p.up] },
        textStyle: { color: p.axis, fontFamily: p.mono, fontSize: 10.5 },
        formatter: (v) => fmtNum(+v, 2)
      },
      series: [
        {
          type: 'heatmap',
          data,
          itemStyle: { borderColor: p.surface, borderWidth: 4, borderRadius: 8 },
          emphasis: { itemStyle: { borderColor: p.text, borderWidth: 1 } }
        }
      ]
    };
  }

  function build(c, p) {
    if (p.v2) return buildV2(c, p);
    const data = [];
    for (let i = 0; i < c.labels.length; i++) {
      for (let j = 0; j < c.labels.length; j++) {
        data.push([j, i, +c.matrix[i][j].toFixed(2)]);
      }
    }
    return {
      animation: false,
      tooltip: {
        formatter: (cell) => `${c.labels[cell.value[1]]} ↔ ${c.labels[cell.value[0]]}: ${cell.value[2]}`,
        backgroundColor: p.surface,
        borderColor: p.border,
        textStyle: { color: p.text, fontFamily: p.mono, fontSize: 11 }
      },
      grid: { left: 90, right: 20, top: 20, bottom: 60 },
      xAxis: { type: 'category', data: c.labels, axisLine: { lineStyle: { color: p.border } }, axisTick: { show: false }, axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10, rotate: 30 }, splitArea: { show: true } },
      yAxis: { type: 'category', data: c.labels, axisLine: { lineStyle: { color: p.border } }, axisTick: { show: false }, axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10 }, splitArea: { show: true } },
      visualMap: {
        min: -1,
        max: 1,
        calculable: true,
        orient: 'horizontal',
        left: 'center',
        bottom: 0,
        inRange: { color: p.diverge },
        textStyle: { color: p.dim, fontFamily: p.mono, fontSize: 9 }
      },
      series: [
        {
          type: 'heatmap',
          data,
          // A surface-colored hairline between cells: the 2px spacer that keeps two
          // adjacent fills from reading as one block.
          itemStyle: { borderColor: p.surface, borderWidth: 2 },
          emphasis: { itemStyle: { borderColor: p.text, borderWidth: 2 } }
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
    if (chart && corr) chart.setOption(build(corr, colors), true);
  });
</script>

<div class="chart" bind:this={el} role="img" aria-label={$t('quant.page.correlationMatrix')}></div>

<style>
  .chart {
    width: 100%;
    height: 360px;
  }
  /* Phone: the axis names keep their room and the cells would be slivers in what is left,
     so the matrix keeps a readable width and its block scrolls sideways. */
  @media (max-width: 767px) {
    :global(:is(.block, .qp-block)):has(> .chart) {
      overflow-x: auto;
    }
    .chart {
      min-width: 600px;
    }
  }
</style>
