<script>
  // Seasonality of one dataset's period returns: a month × weekday heatmap plus three 1-D
  // strips (by month, by weekday, and — intraday only — by hour). Green = positive mean return
  // (or higher vol under the volatility metric), red = negative; symmetric around 0. Hover a
  // cell for the exact value, sample count and win rate. Redraws on data/theme change.
  import { onMount, onDestroy } from 'svelte';
  import * as echarts from 'echarts';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { t } from '$lib/i18n';
  import { fmtNum } from '$lib/format.js';
  import { quantPalette, tipBox, title as titleOf } from './charts.js';

  // SeasonalityResult, carrying its own metric: 'return' | 'volatility' | 'volume' | 'range'.
  let { result } = $props();

  let el = $state();
  let chart;
  // Inside the Quant page the palette carries the V2 chart tokens.
  const colors = $derived(quantPalette(chartColors(), el));

  const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  const WD = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

  const TITLE = {
    return: 'quant.seasonality.byMonthWeekday',
    volatility: 'quant.seasonality.byMonthWeekdayVol',
    volume: 'quant.seasonality.byMonthWeekdayVolume',
    range: 'quant.seasonality.byMonthWeekdayRange'
  };

  // Design V2: cells on the surface with 3px gutters and rounded corners (as the correlation
  // matrix), a signed return on a down / neutral / up ramp and the other metrics on neutral →
  // down (no amber), no striped split areas, mono 10.5 labels and legend in the locale, the
  // dark tooltip with the value (signed for a return), the samples and the win rate.
  function build(r, p) {
    const isVol = r.metric !== 'return';
    const isPct = r.metric !== 'volume';
    const cv = (v) => (isPct ? +(v * 100).toFixed(3) : +v.toFixed(0));
    const unit = (v) => (isPct ? `${!isVol && v > 0 ? '+' : ''}${fmtNum(v, 2)}%` : fmtNum(v, 0));
    const flat = [];
    for (const row of r.month_weekday) for (const v of row) if (v != null) flat.push(Math.abs(v));
    for (const b of [...r.month, ...r.weekday, ...(r.hour ?? [])]) flat.push(Math.abs(b.value));
    const mag = flat.length ? Math.max(...flat) : 0.01;
    const neutral = p.surface2;
    const ramp = isVol ? [neutral, p.down] : [p.down, neutral, p.up];
    const vmMin = isVol ? 0 : -mag;

    const mw = [];
    for (let m = 0; m < 12; m++) for (let w = 0; w < 7; w++) {
      const v = r.month_weekday[m]?.[w];
      mw.push([w, m, v == null ? '-' : cv(v)]);
    }
    const monthStrip = r.month.map((b, i) => [i, 0, cv(b.value)]);
    const wdStrip = r.weekday.map((b, i) => [i, 0, cv(b.value)]);
    const hasHour = r.has_hour && r.hour.length > 0;
    const hourStrip = hasHour ? r.hour.map((b, i) => [i, 0, cv(b.value)]) : [];
    const countByMonth = Object.fromEntries(r.month.map((b) => [b.key, b]));
    const countByWd = Object.fromEntries(r.weekday.map((b) => [b.key, b]));

    const grids = [
      { left: 90, right: 24, top: 48, height: 210 },
      { left: 90, right: 24, top: 310, height: 34 },
      { left: 90, right: 24, top: 384, height: 34 }
    ];
    if (hasHour) grids.push({ left: 90, right: 24, top: 458, height: 34 });
    const titles = [
      titleOf(p, $t(TITLE[r.metric] ?? TITLE.return), { left: 90, top: 4 }),
      titleOf(p, $t('quant.seasonality.byMonth'), { left: 90, top: 290 }),
      titleOf(p, $t('quant.seasonality.byWeekday'), { left: 90, top: 364 })
    ];
    if (hasHour) titles.push(titleOf(p, $t('quant.seasonality.byHour'), { left: 90, top: 438 }));
    const axisLbl = { color: p.axis, fontFamily: p.mono, fontSize: 10.5 };
    const cat = (data, gridIndex, extra = {}) => ({
      type: 'category', data, gridIndex, axisLine: { show: false }, axisTick: { show: false }, splitArea: { show: false }, axisLabel: axisLbl, ...extra
    });
    const strip = (gridIndex) => ({ type: 'category', data: [''], gridIndex, axisLabel: { show: false }, axisTick: { show: false }, axisLine: { show: false } });
    const cell = { borderColor: p.surface, borderWidth: 3, borderRadius: 6 };
    const heat = (x, y, data) => ({ type: 'heatmap', xAxisIndex: x, yAxisIndex: y, data, itemStyle: cell, emphasis: { itemStyle: { borderColor: p.text, borderWidth: 1 } } });
    const rows = (b) => {
      const out = [{ name: $t('quant.seasonality.samples', { n: fmtNum(b?.count ?? 0, 0) }), value: '' }];
      if (r.metric === 'return') out.push({ name: $t('quant.seasonality.winRate', { r: `${fmtNum((b?.win_rate ?? 0) * 100, 0)}%` }), value: '' });
      return out;
    };

    return {
      animation: false,
      grid: grids,
      title: titles,
      tooltip: {
        backgroundColor: p.band,
        borderWidth: 0,
        padding: [8, 10],
        textStyle: { color: p.onBand, fontFamily: p.mono, fontSize: 11.5 },
        extraCssText: 'border-radius:10px;box-shadow:0 12px 28px -14px rgba(7,11,13,.55);',
        formatter: (c) => {
          const [x, , v] = c.value;
          if (v === '-' || v == null) return tipBox(p, '', [{ name: $t('quant.seasonality.noData'), value: '' }]);
          const val = { color: c.color, name: '', value: unit(v) };
          if (c.seriesIndex === 0) return tipBox(p, `${MONTHS[c.value[1]]} · ${WD[x]}`, [val]);
          if (c.seriesIndex === 1) return tipBox(p, MONTHS[x], [val, ...rows(countByMonth[x])]);
          if (c.seriesIndex === 2) return tipBox(p, WD[x], [val, ...rows(countByWd[x])]);
          return tipBox(p, `${String(x).padStart(2, '0')}:00`, [val, ...rows(r.hour[x])]);
        }
      },
      visualMap: {
        min: cv(vmMin),
        max: cv(mag),
        calculable: true,
        orient: 'horizontal',
        left: 'center',
        bottom: 0,
        itemHeight: 160,
        itemWidth: 10,
        inRange: { color: ramp },
        textStyle: { color: p.axis, fontFamily: p.mono, fontSize: 10.5 },
        formatter: (v) => (isPct ? `${fmtNum(+v, 2)}%` : fmtNum(+v, 0))
      },
      xAxis: [
        cat(WD, 0, { position: 'top' }),
        cat(MONTHS, 1),
        cat(WD, 2),
        ...(hasHour ? [cat([...Array(24).keys()].map((h) => String(h).padStart(2, '0')), 3, { axisLabel: { ...axisLbl, interval: 1 } })] : [])
      ],
      yAxis: [
        { type: 'category', data: MONTHS, gridIndex: 0, inverse: true, axisLine: { show: false }, axisTick: { show: false }, splitArea: { show: false }, axisLabel: axisLbl },
        strip(1),
        strip(2),
        ...(hasHour ? [strip(3)] : [])
      ],
      series: [heat(0, 0, mw), heat(1, 1, monthStrip), heat(2, 2, wdStrip), ...(hasHour ? [heat(3, 3, hourStrip)] : [])]
    };
  }

  const chartHeight = $derived(result?.has_hour && result?.hour?.length ? 564 : 494);

  onMount(() => {
    chart = echarts.init(el, null, { renderer: 'canvas' });
    const ro = new ResizeObserver(() => chart?.resize());
    ro.observe(el);
    return () => ro.disconnect();
  });
  onDestroy(() => chart?.dispose());

  $effect(() => {
    if (chart && result) chart.setOption(build(result, colors), true);
    // Height depends on whether the hour axis is present; resize after the DOM updates.
    if (chart) queueMicrotask(() => chart?.resize());
  });
</script>

<div class="chart" bind:this={el} style:height={`${chartHeight}px`} role="img" aria-label={$t(TITLE[result?.metric] ?? TITLE.return)}></div>

<style>
  .chart {
    width: 100%;
  }
</style>
