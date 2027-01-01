/** Shared ECharts styling and number formatting for the quant panels.
 *
 * Design V2: `quantPalette()` adds the V2 chart tokens to a chartColors() palette, only for a
 * chart inside the Quant page (`.quant-page`). The helpers below read
 * `p.v2` and draw the V2 style (mono 10.5 axis labels, grid hairlines, no value axis line,
 * locale numbers, the dark tooltip); without it they draw exactly as before, so the Options
 * charts that share them keep their own look. */
import { get } from 'svelte/store';
import { locale, LOCALES } from '$lib/i18n';
import { fmtNum, fmtFixed, fmtRatioPct } from '$lib/format.js';

/** The palette plus the V2 tokens when `el` sits in the Quant page. */
export function quantPalette(c, el) {
  if (typeof document === 'undefined' || !el || !el.closest?.('.quant-page')) return c;
  const css = getComputedStyle(document.documentElement);
  const v = (name, fallback) => css.getPropertyValue(name).trim() || fallback;
  return {
    ...c,
    v2: true,
    band: v('--bg-band', '#0D2226'),
    onBand: v('--text-on-band', '#EEF2F0'),
    onBandMuted: v('--text-on-band-muted', '#9AA6A2'),
    grid: v('--chart-grid', c.gridLine),
    axis: v('--text-muted', c.dim),
    hair: v('--border', c.border),
    zero: v('--chart-zero', c.borderControl ?? c.border),
    down: v('--down', c.red),
    up: v('--up', c.green),
    teal: v('--otw-teal-mid', c.accent),
    mono: v('--font-mono', c.mono),
    sans: v('--font-sans', 'sans-serif')
  };
}

/** An axis tick in the locale (decimal comma, grouping, true minus), as many decimals as the
 * tick needs. */
const tick = (v) => (typeof v === 'number' ? fmtNum(v, 6) : v);

const v2Label = (p) => ({ color: p.axis, fontFamily: p.mono, fontSize: 10.5 });

/** Merge the caller's extras into a V2 axis: its axisLabel / splitLine keys refine the V2
 * ones instead of replacing them. The panels pass their plain label style (colour, face, size):
 * the V2 one wins, a `'{value}%'` template becomes a locale tick with the same suffix, and an
 * axis name takes the V2 text style. */
function v2Axis(base, extra) {
  const out = { ...base, ...extra };
  for (const k of ['axisLabel', 'splitLine', 'axisLine']) {
    if (extra[k] && base[k]) out[k] = { ...base[k], ...extra[k] };
  }
  if (extra.axisLabel && base.axisLabel) {
    for (const k of ['color', 'fontFamily', 'fontSize']) out.axisLabel[k] = base.axisLabel[k];
    const f = extra.axisLabel.formatter;
    if (typeof f === 'string' && f.includes('{value}')) out.axisLabel.formatter = (v) => f.replace('{value}', tick(v));
  }
  if (extra.name) out.nameTextStyle = { ...(extra.nameTextStyle ?? {}), color: base.axisLabel?.color, fontSize: 11 };
  return out;
}

/** A value axis in the house style. */
export const valueAxis = (p, extra = {}) =>
  p.v2
    ? v2Axis(
        {
          type: 'value',
          axisLine: { show: false },
          axisTick: { show: false },
          axisLabel: { ...v2Label(p), formatter: tick },
          splitLine: { lineStyle: { color: p.grid, width: 1 } }
        },
        extra
      )
    : {
        type: 'value',
        axisLine: { lineStyle: { color: p.border } },
        axisTick: { show: false },
        axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10 },
        splitLine: { lineStyle: { color: p.gridLine, width: 0.5 } },
        ...extra
      };

/** A category axis in the house style. */
export const categoryAxis = (p, data, extra = {}) =>
  p.v2
    ? v2Axis(
        {
          type: 'category',
          data,
          axisLine: { lineStyle: { color: p.hair } },
          axisTick: { show: false },
          axisLabel: { ...v2Label(p), formatter: tick }
        },
        extra
      )
    : {
        type: 'category',
        data,
        axisLine: { lineStyle: { color: p.border } },
        axisTick: { show: false },
        axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10 },
        ...extra
      };

/** A time axis in the house style. */
export const timeAxis = (p, extra = {}) =>
  p.v2
    ? v2Axis(
        {
          type: 'time',
          axisLine: { lineStyle: { color: p.hair } },
          axisTick: { show: false },
          axisLabel: v2Label(p),
          splitLine: { show: false }
        },
        extra
      )
    : {
        type: 'time',
        axisLine: { lineStyle: { color: p.border } },
        axisTick: { show: false },
        axisLabel: { color: p.dim, fontFamily: p.mono, fontSize: 10 },
        splitLine: { show: false },
        ...extra
      };

/** The chart tooltip. V2: the dark band surface, mono values, a date in the locale and UTC
 * (never raw ISO), a colour dot per series; a caller's `formatter` still wins. */
export const tooltip = (p, extra = {}) =>
  p.v2
    ? {
        trigger: 'axis',
        backgroundColor: p.band,
        borderWidth: 0,
        padding: [8, 10],
        textStyle: { color: p.onBand, fontFamily: p.mono, fontSize: 11.5 },
        extraCssText: 'border-radius:10px;box-shadow:0 12px 28px -14px rgba(7,11,13,.55);',
        axisPointer: { lineStyle: { color: p.axis, width: 1 }, crossStyle: { color: p.axis } },
        formatter: (params) => tipHtml(p, params, extra.valueFormatter),
        ...extra
      }
    : {
        trigger: 'axis',
        backgroundColor: p.surface,
        borderColor: p.border,
        textStyle: { color: p.text, fontFamily: p.mono, fontSize: 11 },
        ...extra
      };

export const legend = (p, extra = {}) => ({
  top: 0,
  right: 0,
  textStyle: p.v2 ? { color: p.axis, fontFamily: p.sans, fontSize: 11.5 } : { color: p.muted, fontSize: 11 },
  itemWidth: 14,
  itemHeight: 8,
  ...extra
});

export const title = (p, text, extra = {}) => ({
  text,
  left: 0,
  top: 0,
  textStyle: p.v2
    ? { fontSize: 12, fontWeight: 600, color: p.axis, fontFamily: p.sans }
    : { fontSize: 11, fontWeight: 500, color: p.muted },
  ...extra
});

/** A value already in percent for a tooltip or a label: V2 writes it in the locale (with a
 * `+` when `signed` and positive), elsewhere as before (`12.34%`). */
export function pctTip(p, v, d = 2, signed = false) {
  if (v == null || v === '' || Number.isNaN(+v)) return '−';
  if (!p?.v2) return `${v}%`;
  return `${signed && +v > 0 ? '+' : ''}${fmtNum(+v, d)}%`;
}

/** A coloured gain or loss carries its sign (`+` before a gain; the loss has its `−`). */
export function plus(v, s) {
  return v > 0 ? `+${s}` : s;
}

/** A p-value, with the floor spelled out rather than rounded to zero. Locale digits. */
export function fmtP(v) {
  if (v == null || !Number.isFinite(v)) return '−';
  if (v < 0.0001) return `< ${fmtFixed(0.0001, 4)}`;
  return fmtFixed(v, v < 0.01 ? 4 : 3);
}

/** A plain number with a fixed number of decimals, or a dash. Locale digits and true minus. */
export function fmtX(v, d = 2) {
  if (v == null || !Number.isFinite(v)) return '−';
  return fmtFixed(v, d);
}

/** A fraction as a percent, or a dash. Locale digits and true minus, no space before %. */
export function fmtPc(v, d = 2) {
  if (v == null || !Number.isFinite(v)) return '−';
  return fmtRatioPct(v, d);
}

/** A tooltip date: numeric in the app language, in UTC with its label; the time is left out
 * on a midnight bar (a daily dataset). Never the raw ISO string. */
export function fmtTipDate(v) {
  const d = v instanceof Date ? v : new Date(v);
  if (Number.isNaN(d.getTime())) return String(v ?? '');
  const code = get(locale);
  const tag = LOCALES.find((l) => l.code === code)?.html ?? code;
  const midnight = d.getUTCHours() === 0 && d.getUTCMinutes() === 0;
  const s = d.toLocaleString(tag, {
    timeZone: 'UTC',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    ...(midnight ? {} : { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' })
  });
  return `${s.replace(',', '')} UTC`;
}

/** A "YYYY-MM-DD" bar date as a numeric date in the app language (UTC, no time). */
export function fmtUtcDay(iso) {
  if (!iso) return '';
  const d = new Date(`${iso}T00:00:00Z`);
  if (Number.isNaN(d.getTime())) return String(iso);
  const code = get(locale);
  const tag = LOCALES.find((l) => l.code === code)?.html ?? code;
  return d.toLocaleDateString(tag, { timeZone: 'UTC', day: '2-digit', month: '2-digit', year: 'numeric' });
}

const esc = (s) =>
  String(s ?? '').replace(/[&<>"']/g, (ch) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch]);

/** The V2 tooltip body: the date (or category) on top, one row per series with its colour
 * dot, its name and the value. A category that is an ISO instant reads as a date. */
function tipHtml(p, params, valueFormatter) {
  const list = (Array.isArray(params) ? params : [params]).filter(Boolean);
  if (!list.length) return '';
  // ECharts names an unnamed series "series\0<n>"; like its own tooltip, show no name then.
  const named = (n) => (/^series\u0000/.test(n ?? '') ? '' : n);
  const first = list[0];
  const timeAxis = first.axisType === 'xAxis.time' || first.axisType === 'yAxis.time';
  const isoLabel = typeof first.axisValueLabel === 'string' && /^\d{4}-\d{2}-\d{2}T/.test(first.axisValueLabel);
  const head = timeAxis || isoLabel
    ? fmtTipDate(timeAxis ? first.axisValue : first.axisValueLabel)
    : first.axisValueLabel ?? named(list.length === 1 && !first.axisType ? first.seriesName : first.name) ?? '';
  const fmt = (v) => {
    if (valueFormatter) return valueFormatter(v);
    if (v == null || v === '') return '−';
    return typeof v === 'number' ? fmtNum(v, 4) : String(v);
  };
  // Axis trigger: the series value at the hovered x. Item trigger: every coordinate.
  const valueOf = (x) => {
    if (!Array.isArray(x.value)) return fmt(x.value);
    if (!first.axisType) return x.value.map(fmt).join(' · ');
    return fmt(x.value[x.encode?.y?.[0] ?? x.value.length - 1]);
  };
  const rows = list.map((x) => ({
    color: typeof x.color === 'string' ? x.color : p.onBandMuted,
    name: named(list.length === 1 && !first.axisType ? x.name : x.seriesName),
    value: valueOf(x)
  }));
  return tipBox(p, head, rows);
}

/** The V2 tooltip box from ready strings: `head` on top in muted mono, then one row per
 * entry with its colour dot, its name and its value in mono. Text is escaped (names come
 * from user data). For a chart that formats its own rows (the Risk charts). */
export function tipBox(p, head, rows) {
  const body = rows
    .map(
      (r) =>
        '<div style="display:flex;align-items:center;gap:8px;line-height:18px">' +
        (r.color ? `<span style="width:7px;height:7px;border-radius:50%;flex:none;background:${esc(r.color)}"></span>` : '') +
        `<span style="flex:1;font-family:${esc(p.sans)};color:${esc(p.onBandMuted)}">${esc(r.name ?? '')}</span>` +
        `<span style="margin-left:12px;font-variant-numeric:tabular-nums">${esc(r.value)}</span>` +
        '</div>'
    )
    .join('');
  const title = head == null || head === '' ? '' : `<div style="margin-bottom:4px;color:${esc(p.onBandMuted)};font-size:10.5px">${esc(head)}</div>`;
  return title + body;
}

/** Significance stars at the usual 5% / 1% / 0.1% cut-offs. */
export function stars(p) {
  if (p == null || !Number.isFinite(p)) return '';
  return p < 0.001 ? '***' : p < 0.01 ? '**' : p < 0.05 ? '*' : '';
}
