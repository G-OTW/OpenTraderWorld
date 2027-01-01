/** Lab: how a raw result value reads on screen. */
import { get } from 'svelte/store';
import { fmtDate, fmtDateTime, fmtFixed, fmtNum, fmtRatioPct, EM_DASH } from '$lib/format.js';
import { intlLocale } from '$lib/i18n';
import { compactNumber, fillTemplate, keyLabel, pctDecimals, pluralKey, wordKey } from './logic.js';

/** An RFC 3339 timestamp as the server writes it in a result (`2023-12-31T23:00:00Z`). */
export const isIsoDateTime = (v) => typeof v === 'string' && /^\d{4}-\d\d-\d\dT\d\d:\d\d/.test(v);

/**
 * A bar stamp of intraday bars as the scan judges it: in UTC, said so (`Dec 15, 2025, 11:00 PM
 * UTC`). The user's own clock is for the app's own times (when a run started), never for a
 * bar: a Monday 23:00Z bar must not read as a Tuesday. A number is epoch seconds or ms.
 */
export function fmtUtc(v) {
  const d = typeof v === 'number' ? new Date(Math.abs(v) > 1e11 ? v : v * 1000) : v instanceof Date ? v : new Date(String(v));
  if (Number.isNaN(d.getTime())) return EM_DASH;
  const loc = get(intlLocale) || undefined;
  const text = d.toLocaleString(loc, {
    timeZone: 'UTC',
    ...(/^zh/i.test(loc ?? '') ? { hourCycle: 'h23' } : {}),
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    hour: 'numeric',
    minute: '2-digit'
  });
  return `${text}\u00a0UTC`;
}

/** The UTC day of a bar stamp, for an axis tick (`Dec 15, 2025`). */
export function fmtUtcDay(v) {
  const d = typeof v === 'number' ? new Date(Math.abs(v) > 1e11 ? v : v * 1000) : new Date(String(v));
  if (Number.isNaN(d.getTime())) return EM_DASH;
  return d.toLocaleDateString(get(intlLocale) || undefined, { timeZone: 'UTC', month: 'short', day: 'numeric', year: 'numeric' });
}

/** A scalar from a stored result: small numbers keep more decimals, a timestamp reads as a
 *  local date (in UTC, said so, when the result's bars are intraday), null is the dash. `t`
 *  translates the booleans. */
export function fmtValue(v, t = null, opts = {}) {
  if (v === null || v === undefined) return EM_DASH;
  if (typeof v === 'number') {
    if (!Number.isFinite(v)) return String(v);
    if (Number.isInteger(v)) return fmtNum(v, 0);
    return fmtNum(v, Math.abs(v) < 1 ? 6 : 4);
  }
  if (typeof v === 'boolean') {
    const key = v ? 'lab.value.true' : 'lab.value.false';
    return t ? t(key) : String(v);
  }
  if (isIsoDateTime(v)) return opts?.intraday === true ? fmtUtc(v) : fmtDateTime(v);
  return String(v);
}

/** The translation of `key`, else `fallback`: catalog keys come from the server and a key
 *  the packs do not hold yet must not show as raw text. */
export function trOr(t, key, fallback) {
  if (!key) return fallback;
  const s = t(key);
  return s && s !== key ? s : fallback;
}

/** An action's name and description in the active language, its id as the last resort. */
/** The catalog's English `label` / `desc` stand in for a key no pack holds yet. */
export const actionLabel = (t, a) => (a ? trOr(t, a.label_key, a.label || a.id) : '');
export const actionDesc = (t, a) => (a ? trOr(t, a.desc_key, a.desc || '') : '');

/** A run's name in a list: an agent run, a code run, else its catalog action. */
export function runLabel(t, run, actions = []) {
  if (run?.action_id === 'agent') return t('lab.agent.runLabel');
  if (run?.action_id === 'code') return t('lab.code.runLabel');
  return actionLabel(t, actions.find((a) => a.id === run?.action_id)) || (run?.action_id ?? '');
}

/** A link kind's name: the server's key, else `lab.link_kind.<module>.<kind>`, else
 *  `module / kind`. */
export const linkKindLabel = (t, module, kind, labelKey = null) =>
  trOr(t, labelKey, trOr(t, `lab.link_kind.${module}.${kind}`, `${module} / ${kind}`));

/** `TICKER · TF` for a dataset id, from the study's datasets; the bare id when unknown. When
 *  another dataset of the study has the same ticker and timeframe, its provider is added. */
export function datasetLabel(byId, id) {
  const d = byId.get(id);
  if (!d || !d.ticker) return String(id);
  const twin = [...byId.values()].some((o) => o !== d && !o.missing && o.ticker === d.ticker && o.timeframe === d.timeframe && (o.dataset_id ?? o.id) !== (d.dataset_id ?? d.id));
  return twin && d.provider ? `${d.ticker} · ${d.timeframe} (${d.provider})` : `${d.ticker} · ${d.timeframe}`;
}

/** As many decimals as a figure needs: 4 significant ones under 1, 4 decimals under 100, 2
 *  above (`0.0000165`, `0.3547`, `12.3456`, `1,234.57`). */
export function figureDigits(n) {
  const a = Math.abs(n);
  if (a === 0 || !Number.isFinite(a)) return 0;
  if (a < 1) return Math.min(10, 3 - Math.floor(Math.log10(a)));
  return a < 100 ? 4 : 2;
}

/** Seconds as the two largest units: `3 d 4 h`, `5 h 12 min`, `12 min 5 s`, `42 s`. */
export function fmtSpan(seconds, t = null) {
  const unit = (key, n) => (t ? t(`lab.unit.${key}`, { n }) : `${n} ${key}`);
  const s = Math.round(Math.abs(seconds));
  if (s < 60) return unit('s', fmtNum(s, 0));
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  if (d) return h ? `${unit('d', fmtNum(d, 0))} ${unit('h', h)}` : unit('d', fmtNum(d, 0));
  if (h) return m ? `${unit('h', h)} ${unit('min', m)}` : unit('h', h);
  return s % 60 ? `${unit('min', m)} ${unit('s', s % 60)}` : unit('min', m);
}

const FIG_NUMERIC = new Set(['number', 'pct', 'ratio', 'int', 'money', 'signed']);

/** An amount in short form with its currency code when known: `4.94 T USD`, `523.40`. */
export function fmtMoneyShort(n, currency = null) {
  const c = compactNumber(Math.abs(n));
  const body = `${fmtFixed(c.value, c.digits)}${c.suffix ? `\u00a0${c.suffix}` : ''}`;
  return currency ? `${body}\u00a0${currency}` : body;
}

/**
 * A result value by its catalog `format` (number, pct for a fraction shown as a percent,
 * ratio, int, date, datetime, duration in seconds, text, money, signed): `{ text, tone, mono }`.
 * With `signed` (or the `signed` format) a number carries its sign (`+`, U+2212) and a tone
 * `up`, `down` or `flat`, so a colour never stands alone; `tone` is null otherwise. A percent
 * keeps two significant digits when small (never a bare 0.00 %). Money reads short with its
 * currency when one is known (`4.94 T USD`). Null is the dash; a value that does not fit the
 * format reads as text.
 *
 * `opts`: `currency` (a code), `intraday` (the result's bars: false shows a `date` or a
 * `datetime` as a day, true shows either with its time, in UTC and said so), `sign: 'loss'` (a
 * positive figure that is a loss, a drawdown: it reads negative, with the down tone), `decimals`
 * (a plain number written with exactly that many, the precision of its source).
 */
export function fmtFigure(v, format = 'number', signed = false, t = null, opts = {}) {
  const f = format || 'number';
  if (v === null || v === undefined || v === '') return { text: EM_DASH, tone: null, mono: false };
  if (typeof v === 'boolean') return { text: t ? t(v ? 'lab.value.true' : 'lab.value.false') : String(v), tone: null, mono: false };
  if (f === 'text') {
    // A data word reads in the user's language; a trend up or down carries its arrow.
    const w = wordKey(v);
    const text = w && t ? trOr((k) => t(k, w.params), w.key, String(v)) : typeof v === 'object' ? JSON.stringify(v) : String(v);
    return { text, tone: v === 'up' || v === 'down' ? v : null, mono: false };
  }
  if (f === 'date' || f === 'datetime') {
    // A result on daily or longer bars (`intraday: false`) reads every stamp as its day; a
    // declared `date` reads as a day unless the bars are intraday; a `datetime` keeps its time
    // unless the result says its bars are days.
    const intraday = f === 'datetime' ? opts?.intraday !== false : opts?.intraday === true;
    if (typeof v === 'number' && Number.isFinite(v)) {
      const d = new Date(Math.abs(v) > 1e11 ? v : v * 1000);
      return { text: intraday ? fmtUtc(d) : fmtDate(d), tone: null, mono: true };
    }
    const s = String(v);
    const dated = /^\d{4}-\d\d-\d\d/.test(s) && Number.isFinite(Date.parse(s));
    if (!dated) return { text: s, tone: null, mono: false };
    const midnight = !/T\d\d:\d\d/.test(s) || /T00:00(:00(\.0+)?)?(Z|[+-]00:?00)?$/.test(s);
    // A day reads as that day (a UTC midnight stamp is the day as written); a time shows only
    // when the stamp carries one.
    const time = intraday && /T\d\d:\d\d/.test(s);
    const day = midnight ? fmtDate(s.slice(0, 10)) : fmtDate(s);
    return { text: time ? fmtUtc(s) : day, tone: null, mono: true };
  }
  let n = typeof v === 'number' ? v : typeof v === 'string' && v.trim() !== '' && Number.isFinite(Number(v)) ? Number(v) : null;
  if (n === null || !Number.isFinite(n)) return { text: typeof v === 'object' ? JSON.stringify(v) : String(v), tone: null, mono: false };
  const loss = opts?.sign === 'loss';
  if (loss) n = -Math.abs(n);
  const withSign = signed || f === 'signed' || loss;
  const a = withSign ? Math.abs(n) : n;
  let body;
  if (f === 'duration') body = fmtSpan(a, t);
  else if (f === 'pct') body = fmtRatioPct(a, pctDecimals(a));
  else if (f === 'money') body = `${n < 0 && !withSign ? '\u2212' : ''}${fmtMoneyShort(a, opts?.currency ?? null)}`;
  else if (f === 'ratio') body = fmtFixed(a, 2);
  else if (f === 'int') body = fmtNum(Math.round(a), 0);
  else if (Number.isInteger(opts?.decimals) && opts.decimals >= 0) body = fmtFixed(a, Math.min(opts.decimals, 10));
  else body = fmtNum(a, figureDigits(a));
  if (!withSign) return { text: body, tone: null, mono: FIG_NUMERIC.has(f) || f === 'duration' };
  const sign = n > 0 ? '+' : n < 0 ? '\u2212' : '';
  const tone = n > 0 ? 'up' : n < 0 ? 'down' : 'flat';
  return { text: `${sign}${body}`, tone, mono: true };
}

/** An axis tick by the chart's format, `decimals` from the span drawn (logic `axisDecimals`,
 *  in percent points for a percent): a percent from a fraction, money short with its
 *  currency, a plain number otherwise. */
export function fmtAxis(v, format = 'number', decimals = 2, currency = null) {
  if (typeof v !== 'number' || !Number.isFinite(v)) return '';
  const sign = v < 0 ? '\u2212' : '';
  if (format === 'pct') return `${sign}${fmtFixed(Math.abs(v) * 100, decimals)}%`;
  if (format === 'money') return `${sign}${fmtMoneyShort(Math.abs(v), currency)}`;
  if (format === 'int') return fmtNum(Math.round(v), 0);
  return `${sign}${fmtFixed(Math.abs(v), decimals)}`;
}

/** A chart category or any short text as shown: a data word translated, the rest as is. */
export function wordText(t, v) {
  const w = wordKey(v);
  return w ? trOr((k) => t(k, w.params), w.key, String(v)) : v;
}

/** A label from its i18n key, else a readable form of the key (never the raw key). */
export const labelOf = (t, key, fallback = '') => trOr(t, key, fallback || keyLabel(key));

/**
 * Counted words in a text: each `{name:word}` placeholder becomes the `lab.count.<word>`
 * phrase for the count `counts[name]`, its `One` form for exactly one (`{h:bars}` with h = 1
 * reads "1 bar"). The count shows as `shown[name]` when given (a formatted figure), else as a
 * whole number. A placeholder without its count stays as written.
 */
export function fillCounts(t, text, counts = {}, shown = {}) {
  return String(text ?? '').replace(/\{(\w+):(\w+)\}/g, (m, name, word) => {
    const v = counts?.[name];
    const n = typeof v === 'number' ? v : typeof v === 'string' && v.trim() !== '' && Number.isFinite(Number(v)) ? Number(v) : null;
    if (n === null) return m;
    const key = pluralKey(n, `lab.count.${word}`);
    const s = t(key, { n: shown?.[name] ?? fmtNum(n, Number.isInteger(n) ? 0 : 2) });
    return s && s !== key ? s : m;
  });
}

/** `t(key, params)` with its counted words filled (`fillCounts`). */
export const tc = (t, key, params = {}) => fillCounts(t, t(key, params), params);

/** A label that already names its percent unit ("Annual mean (%)") loses that unit when its
 *  figure is formatted as a percent, so the sign never shows twice. */
export const pctLabel = (label, format) => (format === 'pct' ? String(label).replace(/\s*[(\uff08]\s*%\s*[)\uff09]/g, '').trim() : label);

/** A view entry's label in the active language: its key (the English label, else the key's
 *  readable form, when no pack holds it), its counted words and `{name}` blanks filled from
 *  `params`, a percent unit dropped from it when the figure is a percent. */
export const viewText = (t, key, fallback, params = {}, format = null) =>
  pctLabel(fillTemplate(fillCounts(t, labelOf(t, key, fallback), params), params), format);

/** Run duration: "850 ms", "12.4 s", "3 min 5 s". `t` translates the units. */
export function fmtMs(ms, t = null) {
  if (ms === null || ms === undefined) return EM_DASH;
  const unit = (key, n) => (t ? t(`lab.unit.${key}`, { n }) : `${n} ${key}`);
  if (ms < 1000) return unit('ms', fmtNum(ms, 0));
  const s = ms / 1000;
  if (s < 60) return unit('s', fmtNum(s, 1));
  return `${unit('min', Math.floor(s / 60))} ${unit('s', Math.round(s % 60))}`;
}

/** Placeholders `{ name: { value, format, signed } }` as `{ shown, counts }`: each figure as
 *  formatted text, and its raw value for the counted words. */
function argTexts(t, args = {}) {
  const shown = {};
  const counts = {};
  for (const [k, p] of Object.entries(args ?? {})) {
    if (!p || typeof p !== 'object' || p.value === null || p.value === undefined) continue;
    shown[k] = p.format === 'text' ? String(wordText(t, p.value)) : fmtFigure(p.value, p.format || 'number', !!p.signed, t).text;
    counts[k] = p.value;
  }
  return { shown, counts };
}

/** `key` filled from placeholders, '' when no pack holds it or a blank is left in it. */
function filled(t, key, args) {
  if (!key) return '';
  const { shown, counts } = argTexts(t, args);
  const s = fillCounts(t, t(key, shown), counts, shown);
  return s && s !== key && !/\{\w+(:\w+)?\}/.test(s) ? s : '';
}

/** A verdict sentence (logic `verdictOf`): the first of its templates the packs hold, filled
 *  with its figures as formatted text; else the server's own sentence; else the shared one
 *  for its code; else ''. */
export function verdictText(t, verdict) {
  if (!verdict) return '';
  // A template whose figures the verdict does not carry is passed over, never shown with a
  // blank in it.
  for (const key of verdict.keys) {
    const s = filled(t, key, verdict.params);
    if (s) return s;
  }
  return verdict.text || filled(t, verdict.generic, verdict.params);
}

/**
 * A text the Lab wrote for a person (a note, an execution assumption, a verdict's rule), in the
 * active language. `coded` is its `<field>_coded` list (`[{ code, args, text }]`, one object
 * accepted), `kind` the key family (`note`, `exec`, `rule`): each sentence reads from
 * `lab.<kind>.<code>` with its figures, else its own English `text`; the sentences join with a
 * space. Without a coded form, `fallback` (the English field as the server wrote it).
 */
export function saidText(t, coded, kind, fallback = '') {
  const list = (Array.isArray(coded) ? coded : coded && typeof coded === 'object' ? [coded] : []).filter((c) => c && typeof c === 'object');
  if (!list.length) return typeof fallback === 'string' ? fallback : '';
  const parts = list.map((c) => (typeof c.code === 'string' && c.code ? filled(t, `lab.${kind}.${c.code}`, c.args) : '') || (typeof c.text === 'string' ? c.text : ''));
  return parts.filter(Boolean).join(' ') || (typeof fallback === 'string' ? fallback : '');
}
