<script>
  // P&L against the underlying's price: at expiry (solid) and at the chosen date (dashed),
  // one colour slot per strategy, the zero line, the spot and the breakevens of the first.
  import QChart from '$lib/modules/quant/QChart.svelte';
  import { valueAxis, tooltip, legend } from '$lib/modules/quant/charts.js';
  import { t } from '$lib/i18n';
  import { price, num } from './columns.js';

  // Payoff (OPTIONS.md §2.5): the first strategy at expiry in solid ink, at the date dashed in
  // --text-link, the dates between dotted in teal shades; zero line, amber dashed breakeven with
  // an amber tag, teal spot with a mint tag. Read when the palette is rebuilt (theme flip), so
  // the canvas follows the tokens.
  function v2Tokens() {
    const cs = getComputedStyle(document.documentElement);
    const v = (n) => cs.getPropertyValue(n).trim();
    return {
      ink: v('--text-primary'),
      link: v('--text-link'),
      shades: [v('--data-3'), v('--data-4')],
      zero: v('--chart-zero'),
      amber: v('--otw-amber'),
      warn: v('--warn'),
      warnBg: v('--warn-bg'),
      mintBg: v('--channel-1-bg'),
      mintFg: v('--channel-1-fg'),
      muted: v('--text-muted'),
      grid: v('--chart-grid')
    };
  }
  function v2Tags(c, k, p) {
    const ys = c.payoff.flatMap((q) => [q.at_expiry, q.at_date]).filter((v) => Number.isFinite(v));
    if (!ys.length) return undefined;
    const top = Math.max(...ys);
    const bes = c.breakevens ?? [];
    const mark = (x, text, side, bg, fg) => ({
      coord: [x, top],
      label: { show: true, formatter: text, position: side, distance: 4, fontFamily: p.mono, fontSize: 10, ...tagStyle(bg, fg) }
    });
    const data = bes.map((b) => mark(b, `BE ${price(b)}`, spot != null && b > spot ? 'right' : 'left', k.warnBg, k.warn));
    if (spot != null) {
      const side = bes.length && bes.every((b) => b > spot) ? 'left' : 'right';
      data.push(mark(spot, `${$t('options.payoff.spot')} ${price(spot)}`, side, k.mintBg, k.mintFg));
    }
    return { silent: true, symbol: 'circle', symbolSize: 1, itemStyle: { color: 'transparent' }, data };
  }
  // Axes: no axis line, full-width hairline grid.
  const v2Axis = (k) => ({ axisLine: { show: false }, splitLine: { lineStyle: { color: k.grid, width: 1 } } });
  const tagStyle = (bg, fg) => ({ backgroundColor: bg, color: fg, padding: [1, 5], borderRadius: 4 });

  /** `curves`: [{ name, payoff: [{ spot, at_expiry, at_date }], breakevens, slot?, path? }];
   * `slot` is the colour index, so a strategy keeps its colour when another one drops out;
   * `path` the curves between today and expiry, drawn for the first strategy. `front` names the
   * solid curve the front expiry when the legs do not all expire together. */
  let { curves = [], spot = null, height = 320, showDate = true, compact = false, front = false } = $props();

  const build = $derived.by(() => {
    const list = curves.filter((c) => c.payoff?.length);
    if (!list.length) return null;
    const expiryLabel = $t(front ? 'options.payoff.atFront' : 'options.payoff.atExpiry');
    const dateLabel = $t('options.payoff.atDate');
    return (p) => {
      const series = [];
      const k = v2Tokens();
      list.forEach((c, i) => {
        const color = p.series[(c.slot ?? i) % p.series.length];
        // The first colour slot draws in ink (expiry) and --text-link (date).
        const lead = (c.slot ?? i) === 0;
        const expColor = lead ? k.ink : color;
        const dateColor = lead ? k.link : color;
        const tag = list.length > 1 ? `${c.name} · ` : '';
        series.push({
          name: `${tag}${expiryLabel}`,
          type: 'line',
          symbol: 'none',
          data: c.payoff.map((q) => [q.spot, q.at_expiry]),
          lineStyle: { color: expColor, width: 2 },
          itemStyle: { color: expColor },
          markLine:
            i === 0
              ? {
                  silent: true,
                  symbol: 'none',
                  label: { color: p.muted, fontSize: 10, fontFamily: p.mono },
                  data: [
                    { yAxis: 0, lineStyle: { color: k.zero, width: 1, type: 'solid' }, label: { show: false } },
                    ...(spot != null
                      ? [{
                          xAxis: spot,
                          lineStyle: { color: k.link, width: 1, type: 'solid' },
                          label: { show: false }
                        }]
                      : []),
                    ...(c.breakevens ?? []).map((b) => ({
                      xAxis: b,
                      lineStyle: { color: k.amber, width: 1, type: [3, 3] },
                      label: { show: false }
                    }))
                  ]
                }
              : undefined,
          // The spot and breakeven tags sit horizontally near the top of their line, the lower
          // value on the left of its line, the higher on the right.
          markPoint: i === 0 ? v2Tags(c, k, p) : undefined
        });
        if (showDate && c.payoff.some((q) => q.at_date != null)) {
          series.push({
            name: `${tag}${dateLabel}`,
            type: 'line',
            symbol: 'none',
            data: c.payoff.map((q) => [q.spot, q.at_date]),
            lineStyle: { color: dateColor, width: 1.5, type: [6, 4] },
            itemStyle: { color: dateColor }
          });
        }
        if (showDate && i === 0) {
          (c.path ?? []).forEach((step, n, all) => {
            // Dotted teal shades, the nearest date darkest.
            const shade = lead ? k.shades[Math.min(k.shades.length - 1, Math.floor((n * k.shades.length) / all.length))] : color;
            series.push({
              name: step.date,
              type: 'line',
              symbol: 'none',
              data: c.payoff.map((q, j) => [q.spot, step.pnl[j]]),
              lineStyle: { color: shade, width: lead ? 1.5 : 1, type: lead ? [2, 3] : 'dotted', opacity: lead ? 1 : 0.9 - (0.5 * n) / all.length },
              itemStyle: { color: shade }
            });
          });
        }
      });
      return {
        animation: false,
        legend: compact ? undefined : legend(p, { type: 'scroll', left: 0, textStyle: { color: k.muted, fontSize: 12 }, itemWidth: 16, itemStyle: { opacity: 0 } }),
        grid: { left: 56, right: 16, top: compact ? 12 : 32, bottom: 28 },
        tooltip: tooltip(p, {
          valueFormatter: (v) => price(v),
          axisPointer: { type: 'line' }
        }),
        xAxis: valueAxis(p, {
          scale: true,
          ...v2Axis(k),
          axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10, formatter: (v) => num(v, 0) },
          axisPointer: { label: { formatter: ({ value }) => price(value) } }
        }),
        yAxis: valueAxis(p, { scale: true, ...v2Axis(k), axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10, formatter: (v) => num(v, 0) } }),
        series
      };
    };
  });
</script>

<QChart {build} {height} />
