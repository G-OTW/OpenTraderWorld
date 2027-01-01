/** Chart AI shortcuts: what a run answers, turned into drawings.
 *
 * A shortcut is a saved prompt with a strict output format (`output_kind`). The server calls
 * the model on the pane's stored bars and answers typed items; this file maps them onto the
 * chart's own objects (drawings.js), so they are saved with the workspace, listed in the
 * object tree and deleted like any drawing. Each one carries `ai: <shortcut id>`, which is
 * what "Remove AI drawings" filters on. Pure: no fetch, no Svelte. */

import { makeDrawing } from './drawings.js';

export const AI_KINDS = ['levels', 'points', 'ohlc', 'drawings'];

/** Tools a `drawings` shortcut may ask for, and how many anchors each needs. */
export const AI_DRAW_TOOLS = ['trend', 'channel', 'hline', 'hray', 'vline', 'rect', 'fib', 'fibext', 'text'];
const ANCHORS = { trend: 2, channel: 3, hline: 1, hray: 1, vline: 1, rect: 2, fib: 2, fibext: 3, text: 1 };

const num = (v) => (typeof v === 'number' ? v : v == null || v === '' ? NaN : Number(v));
const finite = (...xs) => xs.every((x) => Number.isFinite(x));
const label = (v) => (typeof v === 'string' ? v.trim() : '');

/** `{t, price}` from the model, as a drawing anchor `{x, y}`; null when unusable. */
function anchor(p) {
  if (!p) return null;
  const x = num(p.t);
  const y = num(p.price);
  return finite(x, y) ? { x, y } : null;
}

/** The style every drawing of a shortcut wears: '' / 0 keep the chart's defaults. */
export function shortcutStyle(shortcut) {
  const s = shortcut?.style ?? {};
  return {
    color: typeof s.color === 'string' ? s.color : '',
    width: Number(s.width) > 0 ? Number(s.width) : 0,
    size: Number(s.size) > 0 ? Number(s.size) : 6
  };
}

/** A blank shortcut for the editor, with the server's defaults. */
export function blankShortcut() {
  return {
    id: null,
    name: '',
    prompt: '',
    output_kind: 'levels',
    style: { color: '', width: 1, size: 6, tool: 'hline', tools: ['trend', 'hline'] },
    bars: 200,
    include_indicators: false,
    provider_id: null,
    model: '',
    skill_id: null,
    skill_text: '',
    params: {}
  };
}

/** The run's items as drawing objects, ready to append to the instrument's list.
 *
 *  `lastBarT` (epoch ms) is where a level starts; the run's own `last_bar_t` stands in when
 *  it is not given. Items the format does not allow, or with a number missing, are skipped:
 *  the server validated the answer, this only refuses to draw a broken anchor. */
export function itemsToDrawings(run, shortcut, lastBarT = null) {
  const items = Array.isArray(run?.items) ? run.items : [];
  if (!items.length) return [];
  const kind = run?.kind ?? shortcut?.output_kind;
  const style = shortcutStyle(shortcut);
  const stamp = { ai: shortcut?.id ?? true };
  const make = (tool, a, b = null, extra = {}) => makeDrawing(tool, a, b, { ...extra, style: { ...style }, ...stamp });
  const last = num(lastBarT ?? run?.last_bar_t);

  if (kind === 'levels') {
    if (!Number.isFinite(last)) return [];
    const tool = shortcut?.style?.tool === 'hray' ? 'hray' : 'hline';
    return items
      .filter((it) => finite(num(it?.price)))
      .map((it) => {
        const text = label(it.label);
        return make(tool, { x: last, y: num(it.price) }, null, text ? { text } : {});
      });
  }

  if (kind === 'points') {
    return items
      .map((it) => ({ a: anchor(it), text: label(it?.label) }))
      .filter((p) => p.a)
      .map((p) => make('point', p.a, null, p.text ? { text: p.text } : {}));
  }

  if (kind === 'ohlc') {
    const bars = items
      .map((k) => ({ t: num(k?.t), o: num(k?.o), h: num(k?.h), l: num(k?.l), c: num(k?.c) }))
      .filter((k) => finite(k.t, k.o, k.h, k.l, k.c))
      .sort((x, y) => x.t - y.t);
    if (!bars.length) return [];
    return [make('forecast', { x: bars[0].t, y: bars[0].o }, null, { bars })];
  }

  if (kind === 'drawings') {
    const out = [];
    for (const it of items) {
      const tool = it?.tool;
      const need = ANCHORS[tool];
      if (!need) continue;
      const a = anchor(it.a);
      const b = need >= 2 ? anchor(it.b) : null;
      const c = need >= 3 ? anchor(it.c) : null;
      if (!a || (need >= 2 && !b) || (need >= 3 && !c)) continue;
      const text = label(it.text);
      if (tool === 'text' && !text) continue;
      out.push(make(tool, a, b, { ...(c ? { c } : {}), ...(text ? { text } : {}) }));
    }
    return out;
  }

  return [];
}

/** Indicator series for a run: `[{ name, points: [[t_ms, value|null], ...] }]`, the last
 *  `bars` stamps only. `series` is `[{ name, data }]` aligned on `ts` (ISO strings or ms). */
export function indicatorPayload(series, ts, bars) {
  if (!Array.isArray(ts) || !ts.length) return [];
  const n = Math.max(1, Math.floor(Number(bars) || 0));
  const from = Math.max(0, ts.length - n);
  const ms = ts.slice(from).map((s) => (typeof s === 'number' ? s : Date.parse(s)));
  const out = [];
  for (const s of series ?? []) {
    if (!s?.data || typeof s.data.length !== 'number') continue;
    const points = ms.map((t, i) => {
      const v = s.data[from + i];
      return [t, typeof v === 'number' && Number.isFinite(v) ? v : null];
    });
    if (points.some((p) => p[1] != null)) out.push({ name: s.name, points });
  }
  return out;
}

/** What a run took, for the menu's receipt: read from its answer, or from the `details` of its
 *  error (a run cut at max tokens is billed like any other). `cost` is null when the provider
 *  gives none; the receipt is null when the model never answered. */
export function runReceipt(name, secs, res) {
  const u = res?.usage;
  if (!u) return null;
  return {
    name,
    secs,
    input: u.input_tokens ?? 0,
    output: u.output_tokens ?? 0,
    cost: typeof u.cost_usd === 'number' ? u.cost_usd : null
  };
}

/** A run's cost: two decimals from one cent up, four below, and never a paid run at zero. */
export function fmtCost(c) {
  if (c > 0 && c < 0.0001) return '<$0.0001';
  return `$${c < 0.01 ? c.toFixed(4) : c.toFixed(2)}`;
}

/** The shortcut as the API takes it: params.max_tokens dropped when empty. */
export function shortcutBody(d) {
  const params = { ...(d.params ?? {}) };
  const mt = Number(params.max_tokens);
  if (params.max_tokens === '' || params.max_tokens == null || !(mt > 0)) delete params.max_tokens;
  else params.max_tokens = Math.floor(mt);
  if (!['none', 'low', 'medium', 'high'].includes(params.reasoning_level)) delete params.reasoning_level;
  const style = { color: d.style?.color ?? '', width: Number(d.style?.width) || 1, size: Number(d.style?.size) || 6 };
  if (d.output_kind === 'levels') style.tool = d.style?.tool === 'hray' ? 'hray' : 'hline';
  if (d.output_kind === 'drawings') style.tools = (d.style?.tools ?? []).filter((x) => AI_DRAW_TOOLS.includes(x));
  return {
    name: String(d.name ?? '').trim(),
    prompt: String(d.prompt ?? '').trim(),
    output_kind: d.output_kind,
    style,
    bars: Math.floor(Number(d.bars) || 0),
    include_indicators: !!d.include_indicators,
    provider_id: d.provider_id || null,
    model: String(d.model ?? '').trim(),
    skill_id: d.skill_id || null,
    skill_text: d.skill_id ? '' : String(d.skill_text ?? ''),
    params
  };
}
