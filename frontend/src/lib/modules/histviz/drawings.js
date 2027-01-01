/** Chart drawings — the model behind the drawing rail.
 *
 * A drawing is stored in **data coordinates**, never in pixels: `x` is an epoch-ms instant
 * and `y` a price. Panning, zooming, switching timeframe or loading older history all move
 * the pixels around; anchoring to time+price is what keeps a trend line on the same two
 * candles through every one of them. Chart.svelte re-projects them to pixels on each frame.
 *
 *   { id, tool, a: {x, y}, b: {x, y}|null, c?: {x, y}, text?, style: { color, width } }
 *
 * `a`/`b` are the two anchors a tool needs (one for the single-point tools). The three-point
 * tools (channel, pitchfork, fib extension) add `c`, placed by a click after `a`/`b` are
 * dragged out. Everything else (handles, hit areas, fib rungs) is derived at paint time.
 *
 * The tools with more points keep them all in `pts`, `a` being the first: `multi` ones are
 * placed click by click (`open`: as many as wanted, up to `points`), `free` ones are drawn in
 * one stroke. `times`: only the instants of `a` and `b` matter.
 *
 * The computed tools (`isStudy`) anchor to bars, not prices: `a`/`b` are bar times and the
 * prices they draw are read from the bars (drawStudies.js). `step` is the length of the bar
 * `b` was set on, so the range still ends where that bar did on another timeframe.
 */

/** The rail's groups, in order: one button each, its tools in a flyout. */
export const DRAW_GROUPS = [
  { id: 'lines', labelKey: 'histviz.draw.group.lines' },
  { id: 'channels', labelKey: 'histviz.draw.group.channels' },
  { id: 'fib', labelKey: 'histviz.draw.group.fib' },
  { id: 'patterns', labelKey: 'histviz.draw.group.patterns' },
  { id: 'volume', labelKey: 'histviz.draw.group.volume' },
  { id: 'notes', labelKey: 'histviz.draw.group.notes' },
  { id: 'measure', labelKey: 'histviz.draw.group.measure' }
];

/** Tools, in flyout order. `points` is how many clicks/anchors the tool takes. */
export const DRAW_TOOLS = [
  { id: 'cursor', icon: 'cursor', points: 0, labelKey: 'histviz.draw.cursor' },
  { id: 'trend', icon: 'line-diagonal', points: 2, group: 'lines', labelKey: 'histviz.draw.trend' },
  { id: 'ray', icon: 'ray-diagonal', points: 2, group: 'lines', labelKey: 'histviz.draw.ray' },
  { id: 'extended', icon: 'line-extended', points: 2, group: 'lines', labelKey: 'histviz.draw.extended' },
  { id: 'angle', icon: 'trend-angle', points: 2, group: 'lines', labelKey: 'histviz.draw.angle' },
  { id: 'hline', icon: 'line-horizontal', points: 1, group: 'lines', labelKey: 'histviz.draw.hline' },
  { id: 'hray', icon: 'ray-horizontal', points: 1, group: 'lines', labelKey: 'histviz.draw.hray' },
  { id: 'vline', icon: 'line-vertical', points: 1, group: 'lines', labelKey: 'histviz.draw.vline' },
  { id: 'channel', icon: 'channel', points: 3, group: 'channels', labelKey: 'histviz.draw.channel' },
  { id: 'disjoint', icon: 'disjoint-channel', points: 4, group: 'channels', labelKey: 'histviz.draw.disjoint', multi: true },
  { id: 'regression', icon: 'regression', points: 2, group: 'channels', labelKey: 'histviz.draw.regression', study: true },
  { id: 'pitchfork', icon: 'pitchfork', points: 3, group: 'channels', labelKey: 'histviz.draw.pitchfork' },
  { id: 'fib', icon: 'fib', points: 2, group: 'fib', labelKey: 'histviz.draw.fib' },
  { id: 'fibext', icon: 'fib-ext', points: 3, group: 'fib', labelKey: 'histviz.draw.fibext' },
  { id: 'fibchannel', icon: 'fib-channel', points: 3, group: 'fib', labelKey: 'histviz.draw.fibchannel' },
  { id: 'fibtime', icon: 'fib-time', points: 2, group: 'fib', labelKey: 'histviz.draw.fibtime', times: true },
  { id: 'fibfan', icon: 'fib-fan', points: 2, group: 'fib', labelKey: 'histviz.draw.fibfan' },
  { id: 'gannfan', icon: 'gann-fan', points: 2, group: 'fib', labelKey: 'histviz.draw.gannfan' },
  { id: 'gannbox', icon: 'gann-box', points: 2, group: 'fib', labelKey: 'histviz.draw.gannbox' },
  { id: 'impulse', icon: 'elliott-impulse', points: 6, group: 'patterns', labelKey: 'histviz.draw.impulse', multi: true },
  { id: 'correction', icon: 'elliott-correction', points: 4, group: 'patterns', labelKey: 'histviz.draw.correction', multi: true },
  { id: 'xabcd', icon: 'xabcd', points: 5, group: 'patterns', labelKey: 'histviz.draw.xabcd', multi: true },
  { id: 'abcd', icon: 'abcd', points: 4, group: 'patterns', labelKey: 'histviz.draw.abcd', multi: true },
  { id: 'headshoulders', icon: 'head-shoulders', points: 7, group: 'patterns', labelKey: 'histviz.draw.headshoulders', multi: true },
  { id: 'avwap', icon: 'anchored-vwap', points: 1, group: 'volume', labelKey: 'histviz.draw.avwap', study: true },
  { id: 'frvp', icon: 'volume-profile', points: 2, group: 'volume', labelKey: 'histviz.draw.frvp', study: true },
  { id: 'avp', icon: 'anchored-profile', points: 1, group: 'volume', labelKey: 'histviz.draw.avp', study: true },
  { id: 'rect', icon: 'square', points: 2, group: 'notes', labelKey: 'histviz.draw.rect' },
  { id: 'arrow', icon: 'arrow-diagonal', points: 2, group: 'notes', labelKey: 'histviz.draw.arrow' },
  { id: 'text', icon: 'type', points: 1, group: 'notes', labelKey: 'histviz.draw.text' },
  { id: 'callout', icon: 'message-square', points: 2, group: 'notes', labelKey: 'histviz.draw.callout' },
  { id: 'pricelabel', icon: 'price-label', points: 1, group: 'notes', labelKey: 'histviz.draw.pricelabel' },
  { id: 'path', icon: 'path', points: 64, group: 'notes', labelKey: 'histviz.draw.path', multi: true, open: true },
  { id: 'brush', icon: 'brush', points: 2, group: 'notes', labelKey: 'histviz.draw.brush', free: true },
  { id: 'highlighter', icon: 'highlighter', points: 2, group: 'notes', labelKey: 'histviz.draw.highlighter', free: true },
  { id: 'long', icon: 'arrow-up', points: 2, group: 'measure', labelKey: 'histviz.draw.long' },
  { id: 'short', icon: 'arrow-down', points: 2, group: 'measure', labelKey: 'histviz.draw.short' },
  { id: 'ruler', icon: 'ruler', points: 2, group: 'measure', labelKey: 'histviz.draw.ruler' },
  { id: 'daterange', icon: 'date-range', points: 2, group: 'measure', labelKey: 'histviz.draw.daterange', times: true }
];

/** Position tools carry a third anchor — the stop — which is a price, not a point: it runs
 *  the width of the box like the entry and the target do. */
export const isPosition = (tool) => tool === 'long' || tool === 'short';

/** Objects an AI shortcut places (ai.js): drawn, selected, moved and deleted like the rail's
 *  tools, but never offered on the rail. Both have a single anchor `a`.
 *
 *    point     { a: {x, y}, text?, style: { color, size } }: a dot, its label beside it.
 *    forecast  { a: {x, y}, bars: [{t, o, h, l, c}], style: { color } }: ghost candles past
 *              the last real bar; `a` is the first bar's time and open. */
export const AI_TOOLS = [
  { id: 'point', icon: 'target', points: 1, labelKey: 'histviz.ai.tool.point' },
  { id: 'forecast', icon: 'candlestick', points: 1, labelKey: 'histviz.ai.tool.forecast' }
];

export const drawTool = (id) =>
  DRAW_TOOLS.find((t) => t.id === id) ?? AI_TOOLS.find((t) => t.id === id) ?? DRAW_TOOLS[0];

/** Does this tool keep its points in `pts`? */
export const hasPoints = (tool) => !!(drawTool(tool).multi || drawTool(tool).free);

/** A drawing with these points, `a` kept on the first one. */
export const withPoints = (d, pts) => ({ ...d, pts, a: pts[0], b: null });

/** Is this tool computed from the bars it is anchored to? */
export const isStudy = (tool) => !!drawTool(tool).study;

/** The one setting a tool has beside its colour and width, as buttons on the selection bar.
 *  `key` is the drawing's own field, `def` what an object without it draws. `multi`: the
 *  values toggle one by one and the field is a list. */
export const DRAW_OPTIONS = {
  avwap: { key: 'bands', values: [1, 2, 3], def: [], multi: true, titleKey: 'histviz.draw.opt.bands' },
  regression: { key: 'dev', values: [1, 2, 3], def: 2, titleKey: 'histviz.draw.opt.dev' },
  frvp: { key: 'rows', values: [24, 50, 100], def: 24, titleKey: 'histviz.draw.opt.rows' },
  avp: { key: 'rows', values: [24, 50, 100], def: 24, titleKey: 'histviz.draw.opt.rows' },
  pitchfork: {
    key: 'variant',
    values: ['andrews', 'schiff', 'modified'],
    def: 'andrews',
    titleKey: 'histviz.draw.opt.variant'
  }
};

/** A drawing's value for its tool's option, falling back on the default. */
export const optionOf = (d) => d[DRAW_OPTIONS[d.tool].key] ?? DRAW_OPTIONS[d.tool].def;

/** The fields a click on option `value` changes. */
export function pickOption(d, value) {
  const opt = DRAW_OPTIONS[d.tool];
  if (!opt.multi) return { [opt.key]: value };
  const cur = optionOf(d);
  const next = cur.includes(value) ? cur.filter((v) => v !== value) : [...cur, value].sort((x, y) => x - y);
  return { [opt.key]: next };
}

/** Where a pitchfork's median line starts, from its first two points (in pixels): the pivot
 *  itself, halfway to the second point in price (Schiff), or halfway in both (modified). */
export function pitchforkHandle(variant, a, b) {
  if (variant === 'schiff') return { x: a.x, y: (a.y + b.y) / 2 };
  if (variant === 'modified') return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  return a;
}

/** The end of the half line from `p` along (dx, dy), at the plot's edge it runs towards.
 *  Null without a direction. */
export function rayEnd(p, dx, dy, r) {
  if (!dx && !dy) return null;
  if (!dx) return { x: p.x, y: dy > 0 ? r.y + r.height : r.y };
  const x = dx > 0 ? Math.max(p.x, r.x + r.width) : Math.min(p.x, r.x);
  return { x, y: p.y + ((x - p.x) * dy) / dx };
}

/** Retracement rungs, the set every charting tool ships with. */
export const FIB_LEVELS = [0, 0.236, 0.382, 0.5, 0.618, 0.786, 1];

/** Trend-based extension rungs: multiples of the a → b leg, projected from `c`. */
export const FIB_EXT_LEVELS = [0, 0.618, 1, 1.272, 1.618, 2, 2.618];

/** '' means "use the chart's accent" — same convention as the indicator style overrides. */
export const DEFAULT_DRAW_STYLE = { color: '', width: 0 };

let seq = 0;
export const newDrawingId = () => `d${Date.now().toString(36)}${(seq++).toString(36)}`;

/** A drawing from its anchors, ready to push into the list.
 *
 *  A position tool is dragged out entry → target; its stop starts symmetric (1:1), which is
 *  the only defensible default — anything else would put words in the trader's mouth. */
export function makeDrawing(tool, a, b = null, extra = {}) {
  const d = { id: newDrawingId(), tool, a, b, style: { ...DEFAULT_DRAW_STYLE }, ...extra };
  if (isPosition(tool) && b && d.stop == null) {
    const dist = Math.abs(b.y - a.y);
    d.b = { ...b, y: tool === 'long' ? a.y + dist : a.y - dist };
    d.stop = tool === 'long' ? a.y - dist : a.y + dist;
  }
  return d;
}

/** Move a whole drawing by a data-space delta. */
export function translate(d, dx, dy) {
  const move = (p) => (p ? { x: p.x + dx, y: p.y + dy } : null);
  const out = { ...d, a: move(d.a), b: move(d.b) };
  if (d.c) out.c = move(d.c);
  if (d.stop != null) out.stop = d.stop + dy;
  if (Array.isArray(d.pts)) out.pts = d.pts.map(move);
  if (Array.isArray(d.bars)) {
    out.bars = d.bars.map((k) => ({ t: k.t + dx, o: k.o + dy, h: k.h + dy, l: k.l + dy, c: k.c + dy }));
  }
  return out;
}

/** Move one anchor ('a' | 'b' | 'c' | 'stop', or 'p0', 'p1'… for a point of `pts`) of a
 *  drawing. The stop is a price only. */
export function moveAnchor(d, which, p) {
  if (which === 'stop') return { ...d, stop: p.y };
  const at = /^p(\d+)$/.exec(which);
  if (at) return withPoints(d, d.pts.map((q, i) => (i === Number(at[1]) ? p : q)));
  // A forecast is one block of candles: its anchor carries all of them.
  if (which === 'a' && d.tool === 'forecast') return translate(d, p.x - d.a.x, p.y - d.a.y);
  // Entry and target keep the box's span: dragging the entry of a position carries the whole
  // setup, dragging the target only re-prices that edge.
  if (which === 'a' && isPosition(d.tool)) {
    const dy = p.y - d.a.y;
    return { ...d, a: p, b: { ...d.b, y: d.b.y + dy }, stop: d.stop + dy };
  }
  return { ...d, [which]: p };
}

/** Does this tool span two anchors? Single-anchor tools ignore `b` entirely. */
export const isTwoPoint = (tool) => drawTool(tool).points === 2;

/** Does this tool take a third anchor `c` after the a → b drag? */
export const isThreePoint = (tool) => drawTool(tool).points === 3;

/** Fib extension rungs as prices: each level times the a → b move, measured from `c`. */
export const fibExtPrices = (d) =>
  FIB_EXT_LEVELS.map((lv) => ({ lv, price: d.c.y + (d.b.y - d.a.y) * lv }));

/** The anchor an in-progress one lines up with, decided per axis in **pixels**.
 *
 *  Candidates carry both their data anchor (`x` epoch ms, `y` price) and where they are on
 *  screen (`px`, `py`); the tolerance is a distance on screen, because that is what "looks
 *  aligned" means, and a price tolerance would be meaningless across instruments.
 *
 *  Time and price are answered separately on purpose: lining a level up with a previous high
 *  is a price question and lining a vertical up with an event is a time one, so requiring
 *  both at once would make the common case unreachable. */
export function nearestAnchor(px, py, candidates, tol = 6) {
  let x = null;
  let y = null;
  let bestX = tol;
  let bestY = tol;
  for (const c of candidates) {
    if (c.px != null && Math.abs(c.px - px) < bestX) {
      bestX = Math.abs(c.px - px);
      x = c.x;
    }
    if (c.py != null && Math.abs(c.py - py) < bestY) {
      bestY = Math.abs(c.py - py);
      y = c.y;
    }
  }
  return { x, y };
}

// ── Clipboard ──
// One buffer for the whole page, so an object copied on one pane pastes onto another. It is
// deliberately in memory and not in localStorage: a copied shape is a gesture in progress,
// not something a reload should hand back.

let clipboard = null;

/** Copy an object, remembering which instrument it came from. */
export function copyDrawing(d, instrument) {
  if (!d) return false;
  clipboard = { instrument, drawing: JSON.parse(JSON.stringify(d)) };
  return true;
}

export const canPaste = () => !!clipboard;

/** The buffer as a new object, or `null` when nothing was copied.
 *
 *  Pasted onto the instrument it came from it is nudged along by `stepMs` so it does not sit
 *  invisibly on top of the original; pasted onto a different one it keeps its anchors
 *  exactly, because a level copied from one chart to another is meant to land on that price
 *  and at that instant. */
export function pasteDrawing(instrument, stepMs = 0) {
  if (!clipboard) return null;
  const src = JSON.parse(JSON.stringify(clipboard.drawing));
  const dx = clipboard.instrument === instrument ? stepMs : 0;
  return { ...translate(src, dx, 0), id: newDrawingId() };
}
