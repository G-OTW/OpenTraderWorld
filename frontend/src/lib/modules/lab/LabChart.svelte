<script>
  // One chart of an action's result view, drawn by the Quant Tools chart host (QChart) with
  // the app's chart theme: line, area, bar, scatter or heatmap. Lines are straight segments
  // (no smoothing). On a time or value axis each series is drawn over its own points only
  // (`lineSeries`), so curves stamped on different dates stay whole lines on one shared axis.
  // Series colours are the design system's distinct data hues (`SERIES_TOKENS`), read from the
  // theme; past them the colours come round again with another line style, so eight curves
  // stay apart in both themes. The legend toggles a series (a hidden one reads dimmed, its
  // swatch with it) and its names read in the figure face only when they are tickers; a line
  // series' swatch is a short stroke in its own dash. On intraday bars the time axis and its
  // tooltip read in UTC, said so, as the scan judges the bars. With every series hidden the
  // axes stay and the plot is empty. A scatter names its axes and its points. The data is `chartData` (logic.js);
  // figures go through the catalog format, axis ticks with as many decimals as the span needs.
  import QChart from '$lib/modules/quant/QChart.svelte';
  import { axisStyle, xAxisStyle, tooltipStyle, withAlpha } from '$lib/theme/chart.svelte.js';
  import { fmtDate } from '$lib/format.js';
  import { fmtAxis, fmtFigure, fmtUtc, fmtUtcDay } from './format.js';
  import { SERIES_TOKENS, axisDecimals, legendSwatch, lineSeries, scatterPoints, seriesStyle } from './logic.js';
  import { t } from '$lib/i18n';

  // props: data (chartData), names (series key -> label), format (the y format), height,
  //        currency (money), xTitle / yTitle (axis names; a scatter always shows them),
  //        tickers (the series are assets: the legend reads in the figure face), intraday
  //        (the result's bars: true reads the time axis in UTC)
  let { data, names = {}, format = 'number', height = 240, currency = null, xTitle = '', yTitle = '', tickers = false, intraday = undefined } = $props();

  /** A theme token as the canvas needs it (a concrete colour or font). */
  const token = (name, fallback) => (typeof document === 'undefined' ? fallback : getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback);

  /** The extent of a list of numbers, or null. */
  function extent(list) {
    let lo = Infinity;
    let hi = -Infinity;
    for (const v of list) {
      if (v === null || v === undefined || !Number.isFinite(v)) continue;
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
    return lo <= hi ? [lo, hi] : null;
  }
  /** An axis bound that follows the series shown, and holds the full extent once none is. */
  const bound = (full, k) => (full ? (v) => (v.min <= v.max ? null : full[k]) : undefined);

  const fig = (v) => (v === null || v === undefined ? '' : fmtFigure(v, format, false, $t, { currency }).text);

  // The decimals the value axis needs, from the span of every value drawn.
  const decimals = $derived.by(() => {
    if (!data || data.kind === 'heatmap') return 2;
    const vals = data.series.flatMap((s) => s.values).filter((v) => v !== null && Number.isFinite(v));
    if (!vals.length) return 2;
    return axisDecimals(Math.min(...vals), Math.max(...vals), format === 'pct' ? 100 : 1);
  });

  function build(c) {
    const base = { animation: false, textStyle: { fontFamily: c.mono } };
    const tooltip = { ...tooltipStyle(c), renderMode: 'richText' };
    if (data.kind === 'heatmap') {
      const vals = data.cells.map((x) => x[2]).filter((v) => v !== null);
      const lo = Math.min(0, ...vals);
      const hi = Math.max(0, ...vals);
      const bound = Math.max(Math.abs(lo), Math.abs(hi)) || 1;
      return {
        ...base,
        grid: { left: 72, right: 16, top: 8, bottom: 56 },
        tooltip: { ...tooltip, trigger: 'item', formatter: (p) => `${data.yCats[p.value[1]]} · ${data.xCats[p.value[0]]}: ${fig(p.value[2])}` },
        xAxis: { type: 'category', data: data.xCats, ...xAxisStyle(c), axisLabel: { ...xAxisStyle(c).axisLabel, rotate: data.xCats.length > 6 ? 45 : 0 } },
        yAxis: { type: 'category', data: data.yCats, ...xAxisStyle(c) },
        // Diverging around zero when values go both ways, else low to high.
        visualMap: {
          show: false,
          min: lo < 0 ? -bound : lo,
          max: lo < 0 ? bound : hi,
          inRange: { color: lo < 0 ? c.diverge : [c.diverge[1], c.diverge[2]] }
        },
        series: [{ type: 'heatmap', data: data.cells, label: { show: data.cells.length <= 64, color: c.text, fontSize: 10, formatter: (p) => fig(p.value[2]) } }]
      };
    }
    const many = data.series.length > 1;
    const palette = SERIES_TOKENS.map((name, i) => token(name, c.series[i] ?? c.accent));
    const sans = token('--font-sans', 'sans-serif');
    const xFull = data.xKind === 'category' ? null : extent(data.x);
    const yVals = extent(data.series.flatMap((s) => s.values));
    const yFull = yVals && data.kind === 'bar' ? [Math.min(0, yVals[0]), Math.max(0, yVals[1])] : yVals;
    const xType = data.xKind;
    const scatter = data.kind === 'scatter';
    const titled = scatter || !!xTitle || !!yTitle;
    const nameStyle = { color: c.muted, fontSize: 11, fontFamily: c.mono };
    const yTick = (v) => fmtAxis(v, format, decimals, currency);
    const utc = xType === 'time' && intraday === true;
    const xTick = (v) => (xType === 'time' ? (utc ? fmtUtcDay(v) : fmtDate(new Date(v))) : typeof v === 'number' ? fmtAxis(v, data.xFormat ?? 'number', data.xFormat === 'int' ? 0 : 2) : v);
    // The tooltip's heading: a bar's full stamp in UTC on intraday bars, its day otherwise.
    const xStamp = (v) => (xType === 'time' ? (utc ? fmtUtc(v) : fmtDate(new Date(v))) : xTick(v));
    const lines = lineSeries(data);
    const lineKind = data.kind === 'line' || data.kind === 'area';
    return {
      ...base,
      grid: { left: titled ? 72 : 64, right: 16, top: many ? 32 : 12, bottom: titled ? 44 : 28 },
      tooltip: scatter
        ? {
            ...tooltip,
            trigger: 'item',
            formatter: (p) => `${p.name ? `${p.name}\n` : ''}${xTitle || 'x'}: ${xTick(p.value[0])}\n${yTitle || 'y'}: ${fig(p.value[1])}`
          }
        : { ...tooltip, trigger: 'axis', valueFormatter: (v) => fig(Array.isArray(v) ? v[1] : v) },
      legend: many
        ? {
            type: data.series.length > 8 ? 'scroll' : 'plain',
            top: 0,
            textStyle: { color: c.text, fontSize: 11, fontFamily: tickers ? c.mono : sans },
            // A line series reads as a short stroke in its own dash, never a dot.
            ...(lineKind ? { data: data.series.map((s, i) => ({ name: names[s.key] ?? s.key, icon: legendSwatch(seriesStyle(i, palette.length).dash) })) } : {}),
            // A hidden series reads dimmed, never brighter than a shown one.
            inactiveColor: withAlpha(c.muted, 0.35),
            inactiveBorderColor: withAlpha(c.muted, 0.35)
          }
        : undefined,
      xAxis: {
        type: xType,
        ...(xType === 'category' ? { data: data.x } : { scale: xType === 'value', min: bound(xFull, 0), max: bound(xFull, 1) }),
        ...(data.xFormat === 'int' ? { minInterval: 1 } : {}),
        ...xAxisStyle(c),
        ...(titled ? { name: xTitle, nameLocation: 'middle', nameGap: 28, nameTextStyle: nameStyle } : {}),
        axisLabel: { ...xAxisStyle(c).axisLabel, ...(xType === 'category' ? {} : { formatter: xTick }) },
        ...(xType === 'category' ? {} : { axisPointer: { label: { formatter: (p) => xStamp(p.value) } } })
      },
      yAxis: {
        type: 'value',
        scale: data.kind !== 'bar',
        min: bound(yFull, 0),
        max: bound(yFull, 1),
        ...(format === 'int' ? { minInterval: 1 } : {}),
        ...axisStyle(c),
        ...(titled ? { name: yTitle, nameLocation: 'middle', nameGap: 56, nameTextStyle: nameStyle } : {}),
        axisLabel: { ...axisStyle(c).axisLabel, formatter: yTick }
      },
      series: data.series.map((s, i) => {
        const st = seriesStyle(i, palette.length);
        const color = palette[st.slot];
        const name = names[s.key] ?? s.key;
        if (data.kind === 'bar') {
          const values = xType === 'category' ? s.values : lines[i].data;
          return { name, type: 'bar', barMaxWidth: 28, data: values, itemStyle: { color } };
        }
        if (scatter) {
          const pts = scatterPoints(data, i);
          return {
            name,
            type: 'scatter',
            symbolSize: 7,
            data: pts,
            itemStyle: { color },
            label: { show: pts.length <= 24 && pts.some((p) => p.name), position: 'right', formatter: (p) => p.name ?? '', color: c.muted, fontSize: 10 }
          };
        }
        const pts = lines[i].data;
        return {
          name,
          type: 'line',
          data: pts,
          itemStyle: { color },
          smooth: false,
          // A series of one or two points has no line to see: its points show instead.
          showSymbol: pts.filter((p) => p !== null).length <= 2,
          connectNulls: xType === 'category',
          lineStyle: { color, width: 1.5, type: st.dash },
          areaStyle: data.kind === 'area' ? { color: withAlpha(color, 0.15) } : undefined
        };
      })
    };
  }
</script>

<QChart {build} {height} />
