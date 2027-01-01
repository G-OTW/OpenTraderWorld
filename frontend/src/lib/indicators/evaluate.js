/** Browser-side evaluation of a custom-indicator DAG — a port of `backtest::custom::eval`.
 *
 *  The backtester evaluates these graphs in Rust; the chart module has the bars in hand
 *  already and needs the series per frame, so it evaluates the same graph here. Same node
 *  ops, same warm-up, same `null` propagation as the Rust file, over `math.js` (itself a port
 *  of the engine's indicator math) — a custom indicator plots exactly what it backtests.
 *
 *  Bars come in as the chart's parallel arrays `{ o, h, l, c, v }`, plus `t` (each bar's
 *  stamp, epoch ms) when a graph reads a `series` node.
 */
import * as m from './math.js';
import * as st from './studyMath.js';
import { isChainableIndicator } from './dag.js';

/** Hard cap mirroring `custom::MAX_NODES` (the API rejects anything bigger at save time). */
export const MAX_NODES = 64;

const nulls = (n) => new Array(n).fill(null);

/** Node indices a node reads from — used by the structural check. */
function refs(node) {
  switch (node.op) {
    case 'price':
    case 'const':
    case 'series':
      return [];
    case 'indicator':
      return node.src != null ? [node.src] : [];
    default:
      return [node.a, node.b].filter((x) => x != null);
  }
}

/** Structural validation, same rules as the Rust `validate`: bounded, output in range, and
 *  every reference points at an *earlier* node. Returns an error string or null. */
export function validateDef(def) {
  const nodes = def?.nodes;
  if (!Array.isArray(nodes) || !nodes.length) return 'indicator has no steps';
  if (nodes.length > MAX_NODES) return `indicator has too many steps (max ${MAX_NODES})`;
  const out = def.output ?? 0;
  if (out >= nodes.length) return 'output step is out of range';
  for (let i = 0; i < nodes.length; i++) {
    for (const r of refs(nodes[i])) {
      if (r >= i) return `step ${i + 1} references step ${r + 1} which is not before it`;
    }
  }
  return null;
}

function priceSeries(field, b) {
  switch (field) {
    case 'open':
      return [...b.o];
    case 'high':
      return [...b.h];
    case 'low':
      return [...b.l];
    case 'volume':
      return [...b.v];
    case 'close':
    default:
      return [...b.c];
  }
}

/** A built-in read from the bars (OHLCV). Mirrors `resolve_builtin`: a zero/absent param
 *  falls back to that indicator's default. */
function resolveBuiltin(node, b) {
  const p = (d) => (node.period ? node.period : d);
  const f = (d) => (node.fast ? node.fast : d);
  const sl = (d) => (node.slow ? node.slow : d);
  const mu = (d) => (node.mult > 0 ? node.mult : d);
  const sp = (d) => (node.signal_period ? node.signal_period : d);
  const { h, l, c, v } = b;
  switch (node.indicator) {
    case 'sma': return m.sma(c, p(20));
    case 'ema': return m.ema(c, p(20));
    case 'dema': return m.dema(c, p(20));
    case 'tema': return m.tema(c, p(20));
    case 'wma': return m.wma(c, p(20));
    case 'hma': return m.hma(c, p(20));
    case 'vwap': return m.vwap(h, l, c, v, p(20));
    case 'rsi': return m.rsi(c, p(14));
    case 'stoch_k': return m.stochK(h, l, c, p(14), sp(3));
    case 'stoch_d': return m.stochD(h, l, c, p(14), sp(3));
    case 'cci': return m.cci(h, l, c, p(20));
    case 'willr': return m.willr(h, l, c, p(14));
    case 'roc': return m.roc(c, p(12));
    case 'momentum': return m.momentum(c, p(10));
    case 'macd': return m.macdLine(c, f(12), sl(26));
    case 'macd_signal': return m.macdSignal(c, f(12), sl(26), sp(9));
    case 'macd_hist': return m.macdHist(c, f(12), sl(26), sp(9));
    case 'adx': return m.adx(h, l, c, p(14));
    case 'mfi': return m.mfi(h, l, c, v, p(14));
    case 'obv': return m.obv(c, v);
    case 'atr': return m.atr(h, l, c, p(14));
    case 'stddev': return m.stddev(c, p(20));
    case 'bb_upper': return m.bollinger(c, p(20), mu(2), 1);
    case 'bb_mid': return m.bollinger(c, p(20), mu(2), 0);
    case 'bb_lower': return m.bollinger(c, p(20), mu(2), -1);
    case 'keltner_upper': return m.keltner(h, l, c, p(20), mu(2), 1);
    case 'keltner_lower': return m.keltner(h, l, c, p(20), mu(2), -1);
    case 'donchian_upper': return m.donchian(h, l, p(20), 1);
    case 'donchian_mid': return m.donchian(h, l, p(20), 0);
    case 'donchian_lower': return m.donchian(h, l, p(20), -1);
    case 'supertrend': return m.supertrend(h, l, c, p(10), mu(3));
    case 'psar': return m.psar(h, l, mu(0.02));
    default: return resolveStudy(node, b);
  }
}

/** The studies of `studyMath.js`, arm for arm the second half of `resolve_builtin`. A view that
 *  does not read a length runs it at its default. */
function resolveStudy(node, b) {
  const p = (d) => (node.period ? node.period : d);
  const f = (d) => (node.fast ? node.fast : d);
  const sl = (d) => (node.slow ? node.slow : d);
  const mu = (d) => (node.mult > 0 ? node.mult : d);
  const sp = (d) => (node.signal_period ? node.signal_period : d);
  const { h, l, c, v } = b;
  const none = () => nulls(c.length);
  // Session studies read the bars' own clock, in UTC; bars without one give no value.
  const t = st.times(b);
  const svwap = (anchor, k) => (t ? st.sessionVwap(t, h, l, c, v, anchor, k) : { vwap: none(), upper: none(), lower: none() });
  const piv = (anchor, level) => (t ? st.pivots(t, h, l, c, 1, anchor)[level] : none());
  const linregEdge = (len, k) => {
    const r = st.linreg(c, len);
    return st.zip(r.mid, r.dev, (mid, dev) => mid + k * dev);
  };
  switch (node.indicator) {
    case 'rma': return st.rma(c, p(14));
    case 'kama': return st.kama(c, p(10), f(2), sl(30));
    case 'alma': return st.alma(c, p(9), 0.85, 6);
    case 'lsma': return st.linreg(c, p(25)).mid;
    case 'linreg_upper': return linregEdge(p(100), mu(2));
    case 'linreg_lower': return linregEdge(p(100), -mu(2));
    case 't3': return st.t3(c, p(5), mu(0.7));
    case 'mcginley': return st.mcginley(c, p(14));
    case 'envelope_upper': return st.map(st.sma(c, p(20)), (x) => x * (1 + mu(10) / 100));
    case 'envelope_lower': return st.map(st.sma(c, p(20)), (x) => x * (1 - mu(10) / 100));
    case 'alligator_jaw': return st.alligator(h, l, p(13), 8, 5).jaw;
    case 'alligator_teeth': return st.alligator(h, l, 13, p(8), 5).teeth;
    case 'alligator_lips': return st.alligator(h, l, 13, 8, p(5)).lips;
    case 'ichimoku_tenkan': return st.ichimoku(h, l, c, p(9), 26, 52, 26).tenkan;
    case 'ichimoku_kijun': return st.ichimoku(h, l, c, 9, p(26), 52, 26).kijun;
    case 'ichimoku_span_a': return st.ichimoku(h, l, c, f(9), sl(26), 52, 26).spanA;
    case 'ichimoku_span_b': return st.ichimoku(h, l, c, 9, 26, p(52), 26).spanB;
    case 'vwap_day': return svwap(1, 1).vwap;
    case 'vwap_day_upper': return svwap(1, mu(1)).upper;
    case 'vwap_day_lower': return svwap(1, mu(1)).lower;
    case 'vwap_week': return svwap(2, 1).vwap;
    case 'vwap_week_upper': return svwap(2, mu(1)).upper;
    case 'vwap_week_lower': return svwap(2, mu(1)).lower;
    case 'vwap_month': return svwap(3, 1).vwap;
    case 'vwap_month_upper': return svwap(3, mu(1)).upper;
    case 'vwap_month_lower': return svwap(3, mu(1)).lower;
    case 'pivot_day_p': return piv(1, 0);
    case 'pivot_day_r1': return piv(1, 1);
    case 'pivot_day_r2': return piv(1, 2);
    case 'pivot_day_r3': return piv(1, 3);
    case 'pivot_day_s1': return piv(1, 4);
    case 'pivot_day_s2': return piv(1, 5);
    case 'pivot_day_s3': return piv(1, 6);
    case 'pivot_week_p': return piv(2, 0);
    case 'pivot_week_r1': return piv(2, 1);
    case 'pivot_week_r2': return piv(2, 2);
    case 'pivot_week_r3': return piv(2, 3);
    case 'pivot_week_s1': return piv(2, 4);
    case 'pivot_week_s2': return piv(2, 5);
    case 'pivot_week_s3': return piv(2, 6);
    case 'pivot_month_p': return piv(3, 0);
    case 'pivot_month_r1': return piv(3, 1);
    case 'pivot_month_r2': return piv(3, 2);
    case 'pivot_month_r3': return piv(3, 3);
    case 'pivot_month_s1': return piv(3, 4);
    case 'pivot_month_s2': return piv(3, 5);
    case 'pivot_month_s3': return piv(3, 6);
    case 'darvas_top': return st.darvas(h, l, p(5)).top;
    case 'darvas_bottom': return st.darvas(h, l, p(5)).bottom;
    case 'turtle_high': return st.turtle(h, l, p(20), 1).upper;
    case 'turtle_low': return st.turtle(h, l, p(20), 1).lower;
    case 'turtle_exit_long': return st.turtle(h, l, 1, p(10)).exitLong;
    case 'turtle_exit_short': return st.turtle(h, l, 1, p(10)).exitShort;
    case 'chandelier_long': return st.chandelier(h, l, c, p(22), mu(3)).long;
    case 'chandelier_short': return st.chandelier(h, l, c, p(22), mu(3)).short;
    case 'utbot_stop': return st.utBot(h, l, c, mu(1), p(10)).stop;
    case 'halftrend': {
      const x = st.halfTrend(h, l, c, p(2));
      return x.up.map((u, i) => u ?? x.down[i]);
    }
    case 'ssl_up': return st.ssl(h, l, c, p(10)).up;
    case 'ssl_down': return st.ssl(h, l, c, p(10)).down;
    case 'rangefilter': return st.rangeFilter(c, p(100), mu(3)).mid;
    case 'rangefilter_upper': return st.rangeFilter(c, p(100), mu(3)).upper;
    case 'rangefilter_lower': return st.rangeFilter(c, p(100), mu(3)).lower;
    case 'stochrsi_k': return st.stochRsi(c, p(14), sl(14), f(3), 3).k;
    case 'stochrsi_d': return st.stochRsi(c, p(14), sl(14), f(3), sp(3)).d;
    case 'di_plus': return st.dmi(h, l, c, p(14), 14).plus;
    case 'di_minus': return st.dmi(h, l, c, p(14), 14).minus;
    case 'aroon_up': return st.aroon(h, l, p(14)).up;
    case 'aroon_down': return st.aroon(h, l, p(14)).down;
    case 'ao': return st.awesome(h, l, f(5), sl(34));
    case 'accelerator': return st.accelerator(h, l, f(5), sl(34));
    case 'uo': return st.ultimate(h, l, c, f(7), p(14), sl(28));
    case 'tsi': return st.tsi(c, sl(25), f(13), 13).tsi;
    case 'tsi_signal': return st.tsi(c, sl(25), f(13), sp(13)).signal;
    case 'ppo': return st.ppo(c, f(12), sl(26), 9).ppo;
    case 'ppo_signal': return st.ppo(c, f(12), sl(26), sp(9)).signal;
    case 'ppo_hist': return st.ppo(c, f(12), sl(26), sp(9)).hist;
    case 'cmo': return st.cmo(c, p(9));
    case 'fisher': return st.fisher(h, l, p(9)).fisher;
    case 'fisher_trigger': return st.fisher(h, l, p(9)).trigger;
    case 'vortex_plus': return st.vortex(h, l, c, p(14)).plus;
    case 'vortex_minus': return st.vortex(h, l, c, p(14)).minus;
    case 'coppock': return st.coppock(c, p(10), sl(14), f(11));
    case 'kst': return st.kst(c, 9).kst;
    case 'kst_signal': return st.kst(c, sp(9)).signal;
    case 'dpo': return st.dpo(c, p(21));
    case 'connors_rsi': return st.connorsRsi(c, p(3), f(2), sl(100));
    case 'osc310': return st.raschke310(c, f(3), sl(10), 16).fast;
    case 'osc310_slow': return st.raschke310(c, f(3), sl(10), sp(16)).slow;
    case 'wavetrend': return st.waveTrend(h, l, c, f(10), sl(21)).wt1;
    case 'wavetrend_signal': return st.waveTrend(h, l, c, f(10), sl(21)).wt2;
    case 'qqe': return st.qqe(c, p(14), sp(5), 4.236).line;
    case 'qqe_trail': return st.qqe(c, p(14), sp(5), mu(4.236)).trail;
    case 'squeeze_momentum': return st.squeeze(h, l, c, p(20), 2, 1.5).momentum;
    case 'squeeze_on': return st.squeeze(h, l, c, p(20), 2, 1.5).on.map((x) => (x == null ? null : x ? 1 : 0));
    case 'waddah_trend': return st.waddah(c, 150, f(20), sl(40), 20, 2).trend;
    case 'waddah_explosion': return st.waddah(c, 150, 20, 40, p(20), mu(2)).explosion;
    case 'elder_bull': return st.elderRay(h, l, c, p(13)).bull;
    case 'elder_bear': return st.elderRay(h, l, c, p(13)).bear;
    case 'impulse': return st.impulse(c, p(13), f(12), sl(26), sp(9));
    case 'sequential_setup': return st.sequential(h, l, c).setup;
    case 'sequential_countdown': return st.sequential(h, l, c).countdown;
    case 'trend_template': return st.trendTemplate(h, l, c, 252);
    case 'mayer': return st.mayer(c, p(200));
    case 'volume_ma': return st.sma(v, p(20));
    case 'rvol': return st.relativeVolume(v, p(20));
    case 'cmf': return st.cmf(h, l, c, v, p(20));
    case 'adl': return st.adl(h, l, c, v);
    case 'chaikin_osc': return st.chaikinOsc(h, l, c, v, f(3), sl(10));
    case 'force_index': return st.forceIndex(c, v, p(13));
    case 'bb_percent': return st.percentB(c, p(20), mu(2));
    case 'bb_width': return st.bandWidth(c, p(20), mu(2));
    case 'chop': return st.choppiness(h, l, c, p(14));
    case 'hv': return st.historicalVol(c, p(10), sl(252));
    case 'vixfix': return st.vixFix(c, l, p(22));
    case 'vixfix_upper': return st.bands(st.vixFix(c, l, p(22)), sl(20), mu(2)).upper;
    case 'adr': return st.adrPercent(h, l, p(20));
    default: return none();
  }
}

/** A single-series built-in applied to an earlier step's output (`resolve_chainable`). */
function resolveChainable(node, src) {
  const p = (d) => (node.period ? node.period : d);
  const f = (d) => (node.fast ? node.fast : d);
  const sl = (d) => (node.slow ? node.slow : d);
  const sp = (d) => (node.signal_period ? node.signal_period : d);
  switch (node.indicator) {
    case 'sma': return m.smaOpt(src, p(20));
    case 'ema': return m.emaOpt(src, p(20));
    case 'dema': return m.demaOpt(src, p(20));
    case 'tema': return m.temaOpt(src, p(20));
    case 'wma': return m.wmaOpt(src, p(20));
    case 'hma': return m.hmaOpt(src, p(20));
    case 'rsi': return m.rsiOpt(src, p(14));
    case 'roc': return m.rocOpt(src, p(12));
    case 'momentum': return m.momentumOpt(src, p(10));
    case 'stddev': return m.stddevOpt(src, p(20));
    case 'macd': return m.macdLineOpt(src, f(12), sl(26));
    case 'macd_signal': return m.emaOpt(m.macdLineOpt(src, f(12), sl(26)), sp(9));
    case 'macd_hist': {
      const line = m.macdLineOpt(src, f(12), sl(26));
      const sig = m.emaOpt(line, sp(9));
      return line.map((x, i) => (x != null && sig[i] != null ? x - sig[i] : null));
    }
    default: return nulls(src.length);
  }
}

// ── Transform nodes (same semantics as custom.rs) ──

const zip2 = (a, b, f) => a.map((x, i) => (x != null && b[i] != null ? f(x, b[i]) : null));
const map1 = (a, f) => a.map((x) => (x != null ? f(x) : null));
const shift = (a, k) => a.map((_, i) => (i >= k ? a[i - k] : null));
const change = (a, k) =>
  a.map((_, i) => (i >= k && a[i] != null && a[i - k] != null ? a[i] - a[i - k] : null));

function rollingMean(a, period) {
  return a.map((_, i) => {
    if (i + 1 < period) return null;
    let sum = 0;
    for (let j = i + 1 - period; j <= i; j++) {
      if (a[j] == null) return null;
      sum += a[j];
    }
    return sum / period;
  });
}

/** EMA seeded on the first defined value (custom.rs `ema_of`, not the catalog's `ema`). */
function emaOf(a, period) {
  const alpha = 2 / (period + 1);
  const out = nulls(a.length);
  let prev = null;
  for (let i = 0; i < a.length; i++) {
    if (a[i] == null) continue;
    prev = prev == null ? a[i] : alpha * a[i] + (1 - alpha) * prev;
    out[i] = prev;
  }
  return out;
}

function rollingExt(a, period, hi) {
  return a.map((_, i) => {
    if (i + 1 < period) return null;
    let best = hi ? -Infinity : Infinity;
    for (let j = i + 1 - period; j <= i; j++) {
      if (a[j] == null) return null;
      best = hi ? Math.max(best, a[j]) : Math.min(best, a[j]);
    }
    return best;
  });
}

/** Where an observation `[period_start_ms, known_ms|null, value]` sits on the time axis: the
 *  instant it can be read unless the node asks for the period (`at: 'period'`). The server
 *  fills `known_ms` (`fundamentals::custom::placed_at`: its release, else the end of its
 *  period), so the period arithmetic has one home. */
export function placeObservation(o, at) {
  return at !== 'period' && o[1] != null ? o[1] : o[0];
}

/** A step over the bars: each bar reads the last point placed at or before its stamp, never
 *  one interpolated or read ahead (`align::fill_points` with `Fill::Step`). Two points on one
 *  stamp: the later in input wins. */
export function stepFill(times, points) {
  const pts = points
    .map((p, i) => [p[0], p[1], i])
    .filter((p) => Number.isFinite(p[1]))
    .sort((a, b) => a[0] - b[0] || a[2] - b[2]);
  const out = new Array(times.length).fill(null);
  let j = 0;
  let held = null;
  for (let i = 0; i < times.length; i++) {
    while (j < pts.length && pts[j][0] <= times[i]) held = pts[j++][1];
    out[i] = held;
  }
  return out;
}

/** A bar reads a point only on the bar it lands on, the first stamped at or after it with no
 *  bar between them, null elsewhere: nothing is held (`align::fill_points` with `Fill::Exact`).
 *  A point older than the first bar lands nowhere. */
export function exactFill(times, points) {
  const pts = points
    .map((p, i) => [p[0], p[1], i])
    .filter((p) => Number.isFinite(p[1]))
    .sort((a, b) => a[0] - b[0] || a[2] - b[2]);
  const out = new Array(times.length).fill(null);
  let j = 0;
  let held = null;
  for (let i = 0; i < times.length; i++) {
    while (j < pts.length && pts[j][0] <= times[i]) held = pts[j++];
    if (held && (held[0] === times[i] || (i > 0 && held[0] > times[i - 1]))) out[i] = held[1];
  }
  return out;
}

/** A `series` node: the observations the caller loaded (`ctx.series[id]`), placed and laid over
 *  the bars, held (`fill: 'step'`, the default) or only where a point lands (`fill: 'exact'`).
 *  Nothing loaded, or bars without stamps: all null, never a guess. */
function seriesNode(node, b, n, ctx) {
  const obs = ctx?.series?.[node.series];
  if (!obs || !Array.isArray(b.t) || b.t.length !== n) return nulls(n);
  const lay = node.fill === 'exact' ? exactFill : stepFill;
  return lay(b.t, obs.map((o) => [placeObservation(o, node.at), o[2]]));
}

function evalNode(node, prev, b, n, ctx) {
  const get = (i) => prev[i] ?? nulls(n);
  const period = Math.max(1, node.period ?? 1);
  switch (node.op) {
    case 'price': return priceSeries(node.field, b);
    case 'const': return new Array(n).fill(node.value ?? 0);
    case 'series': return seriesNode(node, b, n, ctx);
    case 'indicator':
      if (node.src == null) return resolveBuiltin(node, b);
      return isChainableIndicator(node.indicator) ? resolveChainable(node, get(node.src)) : nulls(n);
    case 'add': return zip2(get(node.a), get(node.b), (x, y) => x + y);
    case 'sub': return zip2(get(node.a), get(node.b), (x, y) => x - y);
    case 'mul': return zip2(get(node.a), get(node.b), (x, y) => x * y);
    case 'div': return zip2(get(node.a), get(node.b), (x, y) => (y !== 0 ? x / y : null));
    case 'min': return zip2(get(node.a), get(node.b), Math.min);
    case 'max': return zip2(get(node.a), get(node.b), Math.max);
    case 'abs': return map1(get(node.a), Math.abs);
    case 'neg': return map1(get(node.a), (x) => -x);
    case 'shift': return shift(get(node.a), node.n ?? 0);
    case 'sma_of': return rollingMean(get(node.a), period);
    case 'ema_of': return emaOf(get(node.a), period);
    case 'highest': return rollingExt(get(node.a), period, true);
    case 'lowest': return rollingExt(get(node.a), period, false);
    case 'change': return change(get(node.a), period);
    case 'clamp': return map1(get(node.a), (x) => Math.min(node.hi, Math.max(node.lo, x)));
    default: return nulls(n);
  }
}

/** Evaluate every node once and return the series of the requested output nodes.
 *  `def.outputs` (the builder's multi-output list) wins over the single `def.output`.
 *  An invalid graph yields all-`null` series rather than throwing. `ctx.series` maps a series
 *  id to its observations `[period_start_ms, released_ms|null, value]`, for `series` nodes. */
export function evalDef(def, bars, ctx = null) {
  const n = bars?.c?.length ?? 0;
  const outIdx = def?.outputs?.length ? def.outputs : [def?.output ?? 0];
  if (!n || validateDef(def)) return outIdx.map(() => nulls(n));
  const series = [];
  for (const node of def.nodes) series.push(evalNode(node, series, bars, n, ctx));
  return outIdx.map((i) => series[i] ?? nulls(n));
}
