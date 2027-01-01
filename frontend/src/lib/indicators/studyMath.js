/** Engine studies: the built-ins added after the first catalog, a 1:1 twin of the Rust
 *  `core/otw-core/src/backtest/studies.rs`. The chart catalog (`modules/histviz/studies.js`)
 *  draws from these same functions, so a line on screen is the line a strategy reads.
 *  **Any change here must be mirrored in the Rust file**: `scripts/indicator-parity/` checks.
 *
 *  The math is hole-aware: a `null` in gives a `null` out, and an average seeds again after a
 *  gap. Every formula is written from its published definition. */

const nulls = (n) => new Array(n).fill(null);
const ok = (x) => x != null && Number.isFinite(x);
const fin = (x) => (Number.isFinite(x) ? x : null);
export const map = (a, f) => a.map((x, i) => (ok(x) ? fin(f(x, i)) : null));
export const zip = (a, b, f) => a.map((x, i) => (ok(x) && ok(b[i]) ? fin(f(x, b[i], i)) : null));

// ── Building blocks ──────────────────────────────────────────────────────────────

/** `f(i)` on every bar that closes a full window of `len` defined values, null elsewhere. */
function win(src, len, f) {
  const out = nulls(src.length);
  if (!(len >= 1)) return out;
  let run = 0;
  for (let i = 0; i < src.length; i++) {
    run = ok(src[i]) ? run + 1 : 0;
    if (run >= len) out[i] = fin(f(i));
  }
  return out;
}

export function sum(src, len) {
  return win(src, len, (i) => {
    let s = 0;
    for (let j = i - len + 1; j <= i; j++) s += src[j];
    return s;
  });
}

export const sma = (src, len) => map(sum(src, len), (s) => s / len);

/** Recursive average seeded by the mean of its first `len` values; seeds again after a hole. */
function smooth(src, len, alpha) {
  const out = nulls(src.length);
  if (!(len >= 1)) return out;
  let prev = null;
  let run = 0;
  let acc = 0;
  for (let i = 0; i < src.length; i++) {
    const x = src[i];
    if (!ok(x)) {
      prev = null;
      run = 0;
      acc = 0;
      continue;
    }
    if (prev == null) {
      acc += x;
      if (++run === len) out[i] = prev = acc / len;
    } else {
      out[i] = prev = alpha * x + (1 - alpha) * prev;
    }
  }
  return out;
}

export const ema = (src, len) => smooth(src, len, 2 / (len + 1));
/** Wilder's average (RMA, SMMA). */
export const rma = (src, len) => smooth(src, len, 1 / len);

export function wma(src, len) {
  const denom = (len * (len + 1)) / 2;
  return win(src, len, (i) => {
    let s = 0;
    for (let j = 0; j < len; j++) s += src[i - j] * (len - j);
    return s / denom;
  });
}

export const highest = (src, len) =>
  win(src, len, (i) => {
    let m = -Infinity;
    for (let j = i - len + 1; j <= i; j++) if (src[j] > m) m = src[j];
    return m;
  });

export const lowest = (src, len) =>
  win(src, len, (i) => {
    let m = Infinity;
    for (let j = i - len + 1; j <= i; j++) if (src[j] < m) m = src[j];
    return m;
  });

/** Population standard deviation. */
export const stdev = (src, len) =>
  win(src, len, (i) => {
    let mean = 0;
    for (let j = i - len + 1; j <= i; j++) mean += src[j];
    mean /= len;
    let s = 0;
    for (let j = i - len + 1; j <= i; j++) s += (src[j] - mean) ** 2;
    return Math.sqrt(s / len);
  });

/** `src[i] - src[i - k]`. */
export const change = (src, k = 1) =>
  src.map((x, i) => (i >= k && ok(x) && ok(src[i - k]) ? x - src[i - k] : null));

/** Percent change over `k` bars. */
export const roc = (src, k) =>
  src.map((x, i) => (i >= k && ok(x) && ok(src[i - k]) && src[i - k] !== 0 ? fin(((x - src[i - k]) / src[i - k]) * 100) : null));

/** The series moved `k` bars to the right (`k < 0`: to the left). What leaves the range is lost. */
export function shift(src, k) {
  const out = nulls(src.length);
  for (let i = 0; i < src.length; i++) {
    const j = i - k;
    if (j >= 0 && j < src.length) out[i] = src[j];
  }
  return out;
}

export function trueRange(h, l, c) {
  return c.map((_, i) =>
    i === 0 ? h[0] - l[0] : Math.max(h[i] - l[i], Math.abs(h[i] - c[i - 1]), Math.abs(l[i] - c[i - 1]))
  );
}

export const atr = (h, l, c, len) => rma(trueRange(h, l, c), len);

/** Wilder's RSI: 100 on gains only, 0 on losses only. */
export function rsi(src, len) {
  const ch = change(src);
  const up = rma(map(ch, (x) => Math.max(x, 0)), len);
  const dn = rma(map(ch, (x) => Math.max(-x, 0)), len);
  return zip(up, dn, (u, d) => (d === 0 ? 100 : u === 0 ? 0 : 100 - 100 / (1 + u / d)));
}

/** Least-squares line over each window: its value at the window's last bar, and the root mean
 *  square of the residuals around it. */
export function linreg(src, len) {
  const mid = nulls(src.length);
  const dev = nulls(src.length);
  if (!(len >= 2)) return { mid, dev };
  const sx = (len * (len - 1)) / 2;
  const sxx = ((len - 1) * len * (2 * len - 1)) / 6;
  const den = len * sxx - sx * sx;
  let run = 0;
  for (let i = 0; i < src.length; i++) {
    run = ok(src[i]) ? run + 1 : 0;
    if (run < len) continue;
    let sy = 0;
    let sxy = 0;
    for (let k = 0; k < len; k++) {
      const y = src[i - len + 1 + k];
      sy += y;
      sxy += k * y;
    }
    const slope = (len * sxy - sx * sy) / den;
    const icpt = (sy - slope * sx) / len;
    let r = 0;
    for (let k = 0; k < len; k++) r += (src[i - len + 1 + k] - (icpt + slope * k)) ** 2;
    mid[i] = icpt + slope * (len - 1);
    dev[i] = Math.sqrt(r / len);
  }
  return { mid, dev };
}

export const vol = (b) => b.v ?? b.c.map(() => 0);
/** Bar open times in ms, or null when the bars carry none. */
export const times = (b) => b.t ?? b.ts?.map((s) => (typeof s === 'number' ? s : Date.parse(s))) ?? null;

/** The calendar period a bar belongs to, in UTC: 1 day, 2 week (Monday), 3 month. */
function periodKey(ms, anchor) {
  const day = Math.floor(ms / 86400000);
  if (anchor === 2) return Math.floor((day + 3) / 7);
  if (anchor === 3) {
    const d = new Date(ms);
    return d.getUTCFullYear() * 12 + d.getUTCMonth();
  }
  return day;
}

// ── Trend and averages ───────────────────────────────────────────────────────────

/** Ichimoku Kinko Hyo. The spans are drawn `disp - 1` bars ahead and the lagging line as many
 *  bars back; the part of the cloud that falls after the last bar is not drawn. */
export function ichimoku(h, l, c, conv = 9, base = 26, spanB = 52, disp = 26) {
  const mid = (len) => zip(highest(h, len), lowest(l, len), (a, b) => (a + b) / 2);
  const tenkan = mid(conv);
  const kijun = mid(base);
  const off = disp - 1;
  return {
    tenkan,
    kijun,
    spanA: shift(zip(tenkan, kijun, (a, b) => (a + b) / 2), off),
    spanB: shift(mid(spanB), off),
    chikou: shift(c, -off)
  };
}

/** VWAP that starts again with each day, week or month (UTC), with its volume-weighted
 *  standard-deviation bands. Null while the period has traded no volume. */
export function sessionVwap(t, h, l, c, v, anchor = 1, mult = 1) {
  const n = c.length;
  const vwap = nulls(n);
  const upper = nulls(n);
  const lower = nulls(n);
  let key = null;
  let pv = 0;
  let vv = 0;
  let pv2 = 0;
  for (let i = 0; i < n; i++) {
    const k = periodKey(t[i], anchor);
    if (k !== key) {
      key = k;
      pv = vv = pv2 = 0;
    }
    const tp = (h[i] + l[i] + c[i]) / 3;
    const w = v[i] || 0;
    pv += tp * w;
    vv += w;
    pv2 += tp * tp * w;
    if (vv > 0) {
      const m = pv / vv;
      const sd = Math.sqrt(Math.max(0, pv2 / vv - m * m));
      vwap[i] = m;
      upper[i] = m + mult * sd;
      lower[i] = m - mult * sd;
    }
  }
  return { vwap, upper, lower };
}

/** Kaufman's adaptive average: fast in a trend, slow in noise. */
export function kama(src, len = 10, fast = 2, slow = 30) {
  const out = nulls(src.length);
  const f = 2 / (fast + 1);
  const s = 2 / (slow + 1);
  let prev = null;
  let run = 0;
  for (let i = 0; i < src.length; i++) {
    if (!ok(src[i])) {
      prev = null;
      run = 0;
      continue;
    }
    if (++run <= len) continue;
    let noise = 0;
    for (let j = i - len + 1; j <= i; j++) noise += Math.abs(src[j] - src[j - 1]);
    const er = noise ? Math.abs(src[i] - src[i - len]) / noise : 0;
    const sc = (er * (f - s) + s) ** 2;
    if (prev == null) prev = src[i - 1];
    out[i] = prev = prev + sc * (src[i] - prev);
  }
  return out;
}

/** Arnaud Legoux average: a Gaussian window pushed toward the latest bars. */
export function alma(src, len = 9, offset = 0.85, sigma = 6) {
  const m = offset * (len - 1);
  const s = len / sigma;
  const w = [];
  let norm = 0;
  for (let k = 0; k < len; k++) {
    w.push(Math.exp(-((k - m) ** 2) / (2 * s * s)));
    norm += w[k];
  }
  return win(src, len, (i) => {
    let acc = 0;
    for (let k = 0; k < len; k++) acc += src[i - len + 1 + k] * w[k];
    return acc / norm;
  });
}

/** Tillson T3: six chained EMAs recombined by the volume factor `a`. */
export function t3(src, len = 5, a = 0.7) {
  const e = [ema(src, len)];
  for (let k = 1; k < 6; k++) e.push(ema(e[k - 1], len));
  const c1 = -(a ** 3);
  const c2 = 3 * a * a + 3 * a ** 3;
  const c3 = -6 * a * a - 3 * a - 3 * a ** 3;
  const c4 = 1 + 3 * a + a ** 3 + 3 * a * a;
  return src.map((_, i) =>
    ok(e[5][i]) ? c1 * e[5][i] + c2 * e[4][i] + c3 * e[3][i] + c4 * e[2][i] : null
  );
}

/** McGinley Dynamic: an average whose speed follows the price's own. */
export function mcginley(src, len = 14) {
  const out = nulls(src.length);
  const seed = ema(src, len);
  let prev = null;
  for (let i = 0; i < src.length; i++) {
    if (!ok(src[i])) {
      prev = null;
      continue;
    }
    if (prev == null) {
      if (ok(seed[i])) out[i] = prev = seed[i];
      continue;
    }
    const ratio = prev ? src[i] / prev : 1;
    const next = prev + (src[i] - prev) / (len * ratio ** 4);
    out[i] = prev = Number.isFinite(next) ? next : prev;
  }
  return out;
}

/** Bill Williams Alligator: three Wilder averages of the median price, each drawn ahead. */
export function alligator(h, l, jaw = 13, teeth = 8, lips = 5) {
  const m = h.map((x, i) => (x + l[i]) / 2);
  return { jaw: shift(rma(m, jaw), 8), teeth: shift(rma(m, teeth), 5), lips: shift(rma(m, lips), 3) };
}

/** Percent zigzag on highs and lows: a swing is kept once price comes back by `pct` percent.
 *  The line is straight between swings; its last leg follows the running extreme. */
export function zigzag(h, l, pct = 5) {
  const n = h.length;
  const out = nulls(n);
  if (n < 2) return out;
  const d = pct / 100;
  const piv = [];
  let dir = 0;
  let hi = 0;
  let lo = 0;
  let ext = 0;
  for (let i = 1; i < n; i++) {
    if (dir === 0) {
      if (h[i] > h[hi]) hi = i;
      if (l[i] < l[lo]) lo = i;
      if (lo < i && h[i] >= l[lo] * (1 + d)) {
        piv.push([lo, l[lo]]);
        dir = 1;
        ext = i;
      } else if (hi < i && l[i] <= h[hi] * (1 - d)) {
        piv.push([hi, h[hi]]);
        dir = -1;
        ext = i;
      }
    } else if (dir === 1) {
      if (h[i] > h[ext]) ext = i;
      else if (l[i] <= h[ext] * (1 - d)) {
        piv.push([ext, h[ext]]);
        dir = -1;
        ext = i;
      }
    } else if (l[i] < l[ext]) ext = i;
    else if (h[i] >= l[ext] * (1 + d)) {
      piv.push([ext, l[ext]]);
      dir = 1;
      ext = i;
    }
  }
  if (dir) piv.push([ext, dir === 1 ? h[ext] : l[ext]]);
  for (let k = 0; k < piv.length; k++) {
    const [i0, y0] = piv[k];
    out[i0] = y0;
    if (k + 1 === piv.length) break;
    const [i1, y1] = piv[k + 1];
    for (let i = i0 + 1; i < i1; i++) out[i] = y0 + ((y1 - y0) * (i - i0)) / (i1 - i0);
  }
  return out;
}

/** Floor pivots from the previous day, week or month: `kind` 1 standard, 2 Fibonacci,
 *  3 Camarilla. Returns [P, R1, R2, R3, S1, S2, S3]. */
export function pivots(t, h, l, c, kind = 1, anchor = 1) {
  const n = c.length;
  const out = Array.from({ length: 7 }, () => nulls(n));
  let key = null;
  let H = -Infinity;
  let L = Infinity;
  let C = null;
  let lv = null;
  for (let i = 0; i < n; i++) {
    const k = periodKey(t[i], anchor);
    if (k !== key) {
      if (key !== null) {
        const p = (H + L + C) / 3;
        const r = H - L;
        if (kind === 2) lv = [p, p + 0.382 * r, p + 0.618 * r, p + r, p - 0.382 * r, p - 0.618 * r, p - r];
        else if (kind === 3) {
          const q = r * 1.1;
          lv = [p, C + q / 12, C + q / 6, C + q / 4, C - q / 12, C - q / 6, C - q / 4];
        } else lv = [p, 2 * p - L, p + r, H + 2 * (p - L), 2 * p - H, p - r, L - 2 * (H - p)];
      }
      key = k;
      H = -Infinity;
      L = Infinity;
    }
    if (h[i] > H) H = h[i];
    if (l[i] < L) L = l[i];
    C = c[i];
    if (lv) for (let j = 0; j < 7; j++) out[j][i] = lv[j];
  }
  return out;
}

// ── Momentum ─────────────────────────────────────────────────────────────────────

export function stochRsi(src, rsiLen = 14, stochLen = 14, k = 3, d = 3) {
  const r = rsi(src, rsiLen);
  const hh = highest(r, stochLen);
  const ll = lowest(r, stochLen);
  const raw = r.map((x, i) => (ok(x) && ok(hh[i]) ? (hh[i] > ll[i] ? ((x - ll[i]) / (hh[i] - ll[i])) * 100 : 50) : null));
  const kk = sma(raw, k);
  return { k: kk, d: sma(kk, d) };
}

/** Wilder's directional movement: +DI, −DI and the ADX built on them. */
export function dmi(h, l, c, len = 14, adxLen = 14) {
  const n = c.length;
  const pdm = nulls(n);
  const mdm = nulls(n);
  for (let i = 1; i < n; i++) {
    const up = h[i] - h[i - 1];
    const down = l[i - 1] - l[i];
    pdm[i] = up > down && up > 0 ? up : 0;
    mdm[i] = down > up && down > 0 ? down : 0;
  }
  const tr = rma(trueRange(h, l, c).map((x, i) => (i ? x : null)), len);
  const plus = zip(rma(pdm, len), tr, (a, b) => (b ? (100 * a) / b : 0));
  const minus = zip(rma(mdm, len), tr, (a, b) => (b ? (100 * a) / b : 0));
  const dx = zip(plus, minus, (a, b) => (a + b ? (100 * Math.abs(a - b)) / (a + b) : 0));
  return { plus, minus, adx: rma(dx, adxLen) };
}

/** Aroon: how recently the highest high and the lowest low of the window were made. */
export function aroon(h, l, len = 14) {
  const n = h.length;
  const up = nulls(n);
  const down = nulls(n);
  for (let i = len; i < n; i++) {
    let hi = i - len;
    let lo = i - len;
    for (let j = i - len + 1; j <= i; j++) {
      if (h[j] >= h[hi]) hi = j;
      if (l[j] <= l[lo]) lo = j;
    }
    up[i] = (100 * (len - (i - hi))) / len;
    down[i] = (100 * (len - (i - lo))) / len;
  }
  return { up, down };
}

export function awesome(h, l, fast = 5, slow = 34) {
  const m = h.map((x, i) => (x + l[i]) / 2);
  return zip(sma(m, fast), sma(m, slow), (a, b) => a - b);
}

/** Accelerator: the Awesome Oscillator less its own 5-bar average. */
export function accelerator(h, l, fast = 5, slow = 34) {
  const ao = awesome(h, l, fast, slow);
  return zip(ao, sma(ao, 5), (a, b) => a - b);
}

export function ultimate(h, l, c, a = 7, b = 14, d = 28) {
  const n = c.length;
  const bp = nulls(n);
  const tr = nulls(n);
  for (let i = 1; i < n; i++) {
    const lo = Math.min(l[i], c[i - 1]);
    bp[i] = c[i] - lo;
    tr[i] = Math.max(h[i], c[i - 1]) - lo;
  }
  const avg = (len) => zip(sum(bp, len), sum(tr, len), (x, y) => (y ? x / y : 0));
  const [x, y, z] = [avg(a), avg(b), avg(d)];
  return c.map((_, i) => (ok(x[i]) && ok(y[i]) && ok(z[i]) ? (100 * (4 * x[i] + 2 * y[i] + z[i])) / 7 : null));
}

/** True Strength Index and its signal. */
export function tsi(src, long = 25, short = 13, signal = 13) {
  const pc = change(src);
  const num = ema(ema(pc, long), short);
  const den = ema(ema(map(pc, Math.abs), long), short);
  const line = zip(num, den, (a, b) => (b ? (100 * a) / b : 0));
  return { tsi: line, signal: ema(line, signal) };
}

/** MACD as a percentage of the slow average. */
export function ppo(src, fast = 12, slow = 26, signal = 9) {
  const line = zip(ema(src, fast), ema(src, slow), (f, s) => (s ? ((f - s) / s) * 100 : null));
  const sig = ema(line, signal);
  return { ppo: line, signal: sig, hist: zip(line, sig, (a, b) => a - b) };
}

/** Chande Momentum Oscillator. */
export function cmo(src, len = 9) {
  const ch = change(src);
  const up = sum(map(ch, (x) => Math.max(x, 0)), len);
  const dn = sum(map(ch, (x) => Math.max(-x, 0)), len);
  return zip(up, dn, (u, d) => (u + d ? (100 * (u - d)) / (u + d) : 0));
}

/** Ehlers' Fisher Transform of the median price, and the same line one bar late. */
export function fisher(h, l, len = 9) {
  const m = h.map((x, i) => (x + l[i]) / 2);
  const hh = highest(m, len);
  const ll = lowest(m, len);
  const out = nulls(m.length);
  let v = 0;
  let f = 0;
  for (let i = 0; i < m.length; i++) {
    if (!ok(hh[i])) continue;
    const pos = hh[i] > ll[i] ? (m[i] - ll[i]) / (hh[i] - ll[i]) - 0.5 : 0;
    v = Math.max(-0.999, Math.min(0.999, 0.66 * pos + 0.67 * v));
    f = 0.5 * Math.log((1 + v) / (1 - v)) + 0.5 * f;
    out[i] = f;
  }
  return { fisher: out, trigger: shift(out, 1) };
}

export function vortex(h, l, c, len = 14) {
  const n = c.length;
  const vp = nulls(n);
  const vm = nulls(n);
  for (let i = 1; i < n; i++) {
    vp[i] = Math.abs(h[i] - l[i - 1]);
    vm[i] = Math.abs(l[i] - h[i - 1]);
  }
  const tr = sum(trueRange(h, l, c).map((x, i) => (i ? x : null)), len);
  return {
    plus: zip(sum(vp, len), tr, (a, b) => (b ? a / b : null)),
    minus: zip(sum(vm, len), tr, (a, b) => (b ? a / b : null))
  };
}

/** Coppock Curve: a weighted average of two rates of change. */
export const coppock = (src, len = 10, long = 14, short = 11) =>
  wma(zip(roc(src, long), roc(src, short), (a, b) => a + b), len);

/** Pring's Know Sure Thing (10/15/20/30 rates of change) and its signal. */
export function kst(src, signal = 9) {
  const part = (r, s) => sma(roc(src, r), s);
  const p = [part(10, 10), part(15, 10), part(20, 10), part(30, 15)];
  const line = src.map((_, i) =>
    p.every((a) => ok(a[i])) ? p[0][i] + 2 * p[1][i] + 3 * p[2][i] + 4 * p[3][i] : null
  );
  return { kst: line, signal: sma(line, signal) };
}

/** Detrended Price Oscillator: price against its average of half a cycle ago. */
export const dpo = (src, len = 21) =>
  zip(src, shift(sma(src, len), Math.floor(len / 2) + 1), (a, b) => a - b);

/** Connors RSI: a short RSI, the RSI of the up/down streak and the rank of today's change. */
export function connorsRsi(src, rsiLen = 3, streakLen = 2, rankLen = 100) {
  const n = src.length;
  const streak = nulls(n);
  let s = 0;
  for (let i = 0; i < n; i++) {
    if (i === 0 || !ok(src[i]) || !ok(src[i - 1])) s = 0;
    else if (src[i] > src[i - 1]) s = s > 0 ? s + 1 : 1;
    else if (src[i] < src[i - 1]) s = s < 0 ? s - 1 : -1;
    else s = 0;
    streak[i] = ok(src[i]) ? s : null;
  }
  const r1 = roc(src, 1);
  const rank = win(r1, rankLen + 1, (i) => {
    let below = 0;
    for (let j = i - rankLen; j < i; j++) if (r1[j] <= r1[i]) below++;
    return (100 * below) / rankLen;
  });
  const a = rsi(src, rsiLen);
  const b = rsi(streak, streakLen);
  return src.map((_, i) => (ok(a[i]) && ok(b[i]) && ok(rank[i]) ? (a[i] + b[i] + rank[i]) / 3 : null));
}

/** Raschke's 3/10 oscillator: the gap between two simple averages, and its 16-bar average. */
export function raschke310(src, fast = 3, slow = 10, signal = 16) {
  const line = zip(sma(src, fast), sma(src, slow), (a, b) => a - b);
  const sig = sma(line, signal);
  return { fast: line, slow: sig, hist: zip(line, sig, (a, b) => a - b) };
}

/** WaveTrend: the typical price's distance from its average, scaled by its mean deviation. */
export function waveTrend(h, l, c, channel = 10, average = 21) {
  const ap = c.map((x, i) => (h[i] + l[i] + x) / 3);
  const esa = ema(ap, channel);
  const dev = ema(zip(ap, esa, (a, b) => Math.abs(a - b)), channel);
  const ci = ap.map((x, i) => (ok(esa[i]) && ok(dev[i]) ? (dev[i] ? (x - esa[i]) / (0.015 * dev[i]) : 0) : null));
  const wt1 = ema(ci, average);
  return { wt1, wt2: sma(wt1, 4) };
}

/** QQE: a smoothed RSI and the volatility stop that trails it. */
export function qqe(src, len = 14, smoothing = 5, factor = 4.236) {
  const line = ema(rsi(src, len), smoothing);
  const w = len * 2 - 1;
  const dar = map(ema(ema(map(change(line), Math.abs), w), w), (x) => x * factor);
  const trail = nulls(src.length);
  let long = null;
  let short = null;
  let trend = 1;
  for (let i = 1; i < src.length; i++) {
    if (!ok(dar[i]) || !ok(line[i - 1])) continue;
    const x = line[i];
    const px = line[i - 1];
    const nl = x - dar[i];
    const ns = x + dar[i];
    const pl = long;
    const ps = short;
    long = pl != null && px > pl && x > pl ? Math.max(pl, nl) : nl;
    short = ps != null && px < ps && x < ps ? Math.min(ps, ns) : ns;
    if (ps != null && x > ps) trend = 1;
    else if (pl != null && x < pl) trend = -1;
    trail[i] = trend === 1 ? long : short;
  }
  return { line, trail };
}

/** DeMark-style sequential counts. `setup`: consecutive closes above (positive) or below
 *  (negative) the close four bars earlier, up to 9. `countdown`: after a finished setup, the
 *  bars closing beyond the high or low of two bars earlier, up to 13, same sign. */
export function sequential(h, l, c) {
  const n = c.length;
  const setup = nulls(n);
  const countdown = nulls(n);
  let s = 0;
  let dir = 0;
  let cd = 0;
  for (let i = 4; i < n; i++) {
    const d = c[i] > c[i - 4] ? 1 : c[i] < c[i - 4] ? -1 : 0;
    if (d === 0) s = 0;
    else if (Math.sign(s) === d && Math.abs(s) < 9) s += d;
    else s = d;
    setup[i] = s;
    if (Math.abs(s) === 9) {
      dir = d;
      cd = 0;
    }
    if (dir && (dir > 0 ? c[i] >= h[i - 2] : c[i] <= l[i - 2])) cd++;
    countdown[i] = dir * cd;
    if (cd >= 13) {
      dir = 0;
      cd = 0;
    }
  }
  return { setup, countdown };
}

// ── Volume ───────────────────────────────────────────────────────────────────────

/** Money-flow volume: the bar's volume signed by where it closed in its range. */
const flowVolume = (h, l, c, v) =>
  c.map((x, i) => (h[i] > l[i] ? ((x - l[i] - (h[i] - x)) / (h[i] - l[i])) * (v[i] || 0) : 0));

export const cmf = (h, l, c, v, len = 20) =>
  zip(sum(flowVolume(h, l, c, v), len), sum(v.map((x) => x || 0), len), (a, b) => (b ? a / b : null));

/** Accumulation/Distribution line. */
export function adl(h, l, c, v) {
  let acc = 0;
  return flowVolume(h, l, c, v).map((x) => fin((acc += x)));
}

export function chaikinOsc(h, l, c, v, fast = 3, slow = 10) {
  const line = adl(h, l, c, v);
  return zip(ema(line, fast), ema(line, slow), (a, b) => a - b);
}

/** Elder's Force Index: the bar's price change times its volume, smoothed. */
export const forceIndex = (c, v, len = 13) => ema(zip(change(c), v, (d, x) => d * (x || 0)), len);

export const relativeVolume = (v, len = 20) => zip(v, sma(v, len), (x, m) => (m ? x / m : null));

// ── Volatility and bands ─────────────────────────────────────────────────────────

export function bands(src, len = 20, mult = 2) {
  const mid = sma(src, len);
  const sd = stdev(src, len);
  return { mid, upper: zip(mid, sd, (m, s) => m + mult * s), lower: zip(mid, sd, (m, s) => m - mult * s) };
}

/** Where the price sits inside its Bollinger Bands: 0 on the lower, 1 on the upper. */
export function percentB(src, len = 20, mult = 2) {
  const b = bands(src, len, mult);
  return src.map((x, i) => (ok(x) && ok(b.upper[i]) && b.upper[i] > b.lower[i] ? (x - b.lower[i]) / (b.upper[i] - b.lower[i]) : null));
}

/** Bollinger band width, in percent of the middle band. */
export function bandWidth(src, len = 20, mult = 2) {
  const b = bands(src, len, mult);
  return zip(b.upper, b.lower, (u, lo, i) => (b.mid[i] ? ((u - lo) / b.mid[i]) * 100 : null));
}

/** Choppiness Index: 100 = sideways, 0 = a straight trend. */
export function choppiness(h, l, c, len = 14) {
  const tr = sum(trueRange(h, l, c), len);
  const hh = highest(h, len);
  const ll = lowest(l, len);
  return tr.map((x, i) => (ok(x) && ok(hh[i]) && hh[i] > ll[i] && x > 0 ? fin((100 * Math.log10(x / (hh[i] - ll[i]))) / Math.log10(len)) : null));
}

/** Annualized standard deviation of log returns, in percent. */
export function historicalVol(src, len = 10, perYear = 252) {
  const r = src.map((x, i) => (i && ok(x) && ok(src[i - 1]) && x > 0 && src[i - 1] > 0 ? Math.log(x / src[i - 1]) : null));
  return map(stdev(r, len), (s) => 100 * s * Math.sqrt(perYear));
}

/** Williams' Vix Fix: how far the low sits under the recent highest close, in percent. */
export function vixFix(c, l, len = 22) {
  const hc = highest(c, len);
  return hc.map((x, i) => (ok(x) && x ? ((x - l[i]) / x) * 100 : null));
}

/** Average daily range in percent: the mean of high/low over `len` bars. */
export const adrPercent = (h, l, len = 20) =>
  map(sma(h.map((x, i) => (l[i] ? x / l[i] : null)), len), (x) => 100 * (x - 1));

// ── Squeeze, stops and trend followers ───────────────────────────────────────────

/** Squeeze Momentum: `on` while the Bollinger Bands sit inside the Keltner Channels, and the
 *  regression of price against the middle of its range as momentum. */
export function squeeze(h, l, c, len = 20, bbMult = 2, kcMult = 1.5) {
  const bb = bands(c, len, bbMult);
  const ma = sma(c, len);
  const range = sma(trueRange(h, l, c), len);
  const hh = highest(h, len);
  const ll = lowest(l, len);
  const on = c.map((_, i) =>
    ok(bb.upper[i]) && ok(range[i]) ? bb.lower[i] > ma[i] - kcMult * range[i] && bb.upper[i] < ma[i] + kcMult * range[i] : null
  );
  const delta = c.map((x, i) => (ok(hh[i]) && ok(ma[i]) ? x - ((hh[i] + ll[i]) / 2 + ma[i]) / 2 : null));
  return { momentum: linreg(delta, len).mid, on };
}

/** UT Bot: an ATR trailing stop on the close, with the bars where the close crosses it. */
export function utBot(h, l, c, key = 1, len = 10) {
  const n = c.length;
  const a = atr(h, l, c, len);
  const stop = nulls(n);
  const buy = nulls(n);
  const sell = nulls(n);
  let prev = null;
  for (let i = 1; i < n; i++) {
    if (!ok(a[i])) continue;
    const loss = key * a[i];
    const x = c[i];
    const px = c[i - 1];
    let s;
    if (prev == null) s = x - loss;
    else if (x > prev && px > prev) s = Math.max(prev, x - loss);
    else if (x < prev && px < prev) s = Math.min(prev, x + loss);
    else s = x > prev ? x - loss : x + loss;
    if (prev != null) {
      if (px <= prev && x > s) buy[i] = l[i];
      else if (px >= prev && x < s) sell[i] = h[i];
    }
    stop[i] = prev = s;
  }
  return { stop, buy, sell };
}

/** Chandelier Exit: a stop hung `mult` ATR under the highest high (long) or over the lowest
 *  low (short), each held while the close stays on its side. `dir`: the side in force (1 long,
 *  -1 short). */
export function chandelier(h, l, c, len = 22, mult = 3) {
  const n = c.length;
  const a = atr(h, l, c, len);
  const hh = highest(h, len);
  const ll = lowest(l, len);
  const long = nulls(n);
  const short = nulls(n);
  const side = nulls(n);
  let ls = null;
  let ss = null;
  let dir = 1;
  for (let i = 1; i < n; i++) {
    if (!ok(a[i]) || !ok(hh[i])) continue;
    const nl = hh[i] - mult * a[i];
    const ns = ll[i] + mult * a[i];
    const pl = ls;
    const ps = ss;
    ls = pl != null && c[i - 1] > pl ? Math.max(nl, pl) : nl;
    ss = ps != null && c[i - 1] < ps ? Math.min(ns, ps) : ns;
    if (ps != null && c[i] > ps) dir = 1;
    else if (pl != null && c[i] < pl) dir = -1;
    long[i] = fin(ls);
    short[i] = fin(ss);
    side[i] = dir;
  }
  return { long, short, dir: side };
}

/** HalfTrend: a level that steps up with the lows in an uptrend and down with the highs in a
 *  downtrend, flipping when the averages of the last `amp` bars cross the opposite extreme. */
export function halfTrend(h, l, c, amp = 2) {
  const n = c.length;
  const up = nulls(n);
  const down = nulls(n);
  const hh = highest(h, amp);
  const ll = lowest(l, amp);
  const hma = sma(h, amp);
  const lma = sma(l, amp);
  let trend = 0;
  let next = 0;
  let maxLow = null;
  let minHigh = null;
  let level = null;
  for (let i = 1; i < n; i++) {
    if (!ok(hma[i])) continue;
    if (maxLow == null) {
      maxLow = l[i - 1];
      minHigh = h[i - 1];
    }
    const was = trend;
    if (next === 1) {
      maxLow = Math.max(ll[i], maxLow);
      if (hma[i] < maxLow && c[i] < l[i - 1]) {
        trend = 1;
        next = 0;
        minHigh = hh[i];
      }
    } else {
      minHigh = Math.min(hh[i], minHigh);
      if (lma[i] > minHigh && c[i] > h[i - 1]) {
        trend = 0;
        next = 1;
        maxLow = ll[i];
      }
    }
    if (trend === 0) level = level == null || was !== 0 ? (level ?? maxLow) : Math.max(maxLow, level);
    else level = level == null || was !== 1 ? (level ?? minHigh) : Math.min(minHigh, level);
    if (trend === 0) up[i] = level;
    else down[i] = level;
  }
  return { up, down };
}

/** SSL Channel: the averages of the highs and of the lows, swapped when the close leaves them. */
export function ssl(h, l, c, len = 10) {
  const mh = sma(h, len);
  const ml = sma(l, len);
  const up = nulls(c.length);
  const down = nulls(c.length);
  let side = 0;
  for (let i = 0; i < c.length; i++) {
    if (!ok(mh[i])) continue;
    if (c[i] > mh[i]) side = 1;
    else if (c[i] < ml[i]) side = -1;
    up[i] = side < 0 ? ml[i] : mh[i];
    down[i] = side < 0 ? mh[i] : ml[i];
  }
  return { up, down };
}

/** Range Filter: the price, held still until it moves by more than its smoothed average range. */
export function rangeFilter(src, len = 100, mult = 3) {
  const n = src.length;
  const rng = map(ema(ema(map(change(src), Math.abs), len), len * 2 - 1), (x) => x * mult);
  const mid = nulls(n);
  const upper = nulls(n);
  const lower = nulls(n);
  let f = null;
  for (let i = 0; i < n; i++) {
    if (!ok(rng[i]) || !ok(src[i])) continue;
    const x = src[i];
    const r = rng[i];
    if (f == null) f = x;
    else if (x > f) f = Math.max(f, x - r);
    else f = Math.min(f, x + r);
    mid[i] = f;
    upper[i] = f + r;
    lower[i] = f - r;
  }
  return { mid, upper, lower };
}

/** Waddah Attar Explosion: the change of a MACD scaled by `sens` (signed), against the width
 *  of the Bollinger Bands. */
export function waddah(c, sens = 150, fast = 20, slow = 40, len = 20, mult = 2) {
  const line = zip(ema(c, fast), ema(c, slow), (a, b) => a - b);
  return {
    trend: map(change(line), (x) => x * sens),
    explosion: map(stdev(c, len), (s) => 2 * mult * s)
  };
}

// ── Patterns and methods ─────────────────────────────────────────────────────────

/** Bill Williams fractals: a high above (a low below) the `n` bars on each side. A fractal is
 *  only known `n` bars after it formed. */
export function fractals(h, l, n = 2) {
  const up = nulls(h.length);
  const down = nulls(h.length);
  for (let i = n; i < h.length - n; i++) {
    let isUp = true;
    let isDown = true;
    for (let k = 1; k <= n; k++) {
      if (!(h[i] > h[i - k] && h[i] > h[i + k])) isUp = false;
      if (!(l[i] < l[i - k] && l[i] < l[i + k])) isDown = false;
    }
    if (isUp) up[i] = h[i];
    if (isDown) down[i] = l[i];
  }
  return { up, down };
}

/** Elder Ray: how far the high (bull) and the low (bear) reach from the average. */
export function elderRay(h, l, c, len = 13) {
  const e = ema(c, len);
  return { bull: zip(h, e, (a, b) => a - b), bear: zip(l, e, (a, b) => a - b) };
}

/** Elder's Impulse System: +1 when the average and the MACD histogram both rise, −1 when both
 *  fall, 0 otherwise. */
export function impulse(c, len = 13, fast = 12, slow = 26, signal = 9) {
  const e = change(ema(c, len));
  const line = zip(ema(c, fast), ema(c, slow), (a, b) => a - b);
  const hist = change(zip(line, ema(line, signal), (a, b) => a - b));
  return zip(e, hist, (a, b) => (a > 0 && b > 0 ? 1 : a < 0 && b < 0 ? -1 : 0));
}

/** Darvas box: after a new `len`-bar high that the next bars fail to beat, the box runs from
 *  that high down to the lowest low of the window, until the next one forms. */
export function darvas(h, l, len = 5) {
  const n = h.length;
  const top = nulls(n);
  const bottom = nulls(n);
  const k1 = highest(h, len);
  const k2 = highest(h, len - 1);
  const k3 = highest(h, len - 2);
  const ll = lowest(l, len);
  let newHigh = null;
  let since = null;
  let t = null;
  let b = null;
  for (let i = 1; i < n; i++) {
    if (ok(k1[i - 1]) && h[i] > k1[i - 1]) {
      newHigh = h[i];
      since = 0;
    } else if (since != null) since++;
    if (since === len - 2 && ok(k3[i]) && k3[i] < k2[i]) {
      t = newHigh;
      b = ll[i];
    }
    top[i] = t;
    bottom[i] = b;
  }
  return { top, bottom };
}

/** Turtle channels: the breakout levels of the `entry` bars before this one, and the exit
 *  levels of the `exit` bars before it. */
export function turtle(h, l, entry = 20, exit = 10) {
  return {
    upper: shift(highest(h, entry), 1),
    lower: shift(lowest(l, entry), 1),
    exitLong: shift(lowest(l, exit), 1),
    exitShort: shift(highest(h, exit), 1)
  };
}

/** Minervini's Trend Template without the relative-strength rank, which needs a universe:
 *  how many of its 7 price conditions hold on each bar. `year` = bars in 52 weeks. */
export function trendTemplate(h, l, c, year = 252) {
  const s50 = sma(c, 50);
  const s150 = sma(c, 150);
  const s200 = sma(c, 200);
  const hi = highest(h, year);
  const lo = lowest(l, year);
  return c.map((x, i) => {
    if (i < 21 || !ok(s200[i - 21]) || !ok(hi[i])) return null;
    const rules = [
      x > s150[i] && x > s200[i],
      s150[i] > s200[i],
      s200[i] > s200[i - 21],
      s50[i] > s150[i] && s50[i] > s200[i],
      x > s50[i],
      x >= lo[i] * 1.3,
      x >= hi[i] * 0.75
    ];
    return rules.filter(Boolean).length;
  });
}

/** Mayer Multiple: the price over its long average. */
export const mayer = (c, len = 200) => zip(c, sma(c, len), (x, m) => (m ? x / m : null));
