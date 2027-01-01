/** The maths behind the computed drawings: anchored VWAP, volume profiles, regression channel.
 *
 * These objects store instants only. What they draw is read from the bars each time, so they
 * follow a live bar, a timeframe switch and older history being loaded. Pure: a bar series
 * in (`{ ts, o, h, l, c, v }`), numbers out, no pixels. */

/** Share of the volume the value area holds. */
export const VALUE_AREA = 0.7;

const ms = (ts, i) => Date.parse(ts[i]);

/** The usual time between two bars: the median of the last gaps, so a weekend, a night or a
 *  hole in the data does not count as a bar's length. */
export function barStep(ts) {
  const gaps = [];
  for (let i = Math.max(1, (ts?.length ?? 0) - 50); i < (ts?.length ?? 0); i++) {
    const g = ms(ts, i) - ms(ts, i - 1);
    if (g > 0) gaps.push(g);
  }
  if (!gaps.length) return 86400000;
  gaps.sort((a, b) => a - b);
  return gaps[gaps.length >> 1];
}

/** First index whose bar satisfies `ok`, for a test that turns true once along the series. */
function firstIndex(n, ok) {
  let lo = 0;
  let hi = n;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (ok(mid)) hi = mid;
    else lo = mid + 1;
  }
  return lo;
}

/** Index of the bar an instant falls in (the last one opened at or before it), clamped. */
export function barAt(ts, at) {
  return Math.max(0, firstIndex(ts.length, (i) => ms(ts, i) > at) - 1);
}

/** The bars `[i0, i1]` whose period overlaps `[from, to)`, or null when there are none.
 *  A bar runs to the next one at most, so an anchor set on a daily bar takes that day's
 *  hours and none of the day before. `truncated`: the range starts before the first bar. */
export function barSpan(ts, from, to = Infinity) {
  const n = ts?.length ?? 0;
  if (!n) return null;
  const step = barStep(ts);
  const end = (i) => Math.min(ms(ts, i) + step, i + 1 < n ? ms(ts, i + 1) : Infinity);
  const i0 = firstIndex(n, (i) => ms(ts, i) >= from || end(i) > from);
  const i1 = firstIndex(n, (i) => ms(ts, i) >= to) - 1;
  if (i0 > i1) return null;
  return { i0, i1, truncated: from < ms(ts, 0) };
}

/** VWAP from bar `i0` to `i1` on the typical price (h+l+c)/3, with the volume-weighted
 *  standard deviation around it. Index k of both arrays is bar `i0 + k`; NaN until the first
 *  volume. Null when the range traded no volume at all. */
export function anchoredVwap(bars, i0, i1) {
  const vwap = new Float64Array(i1 - i0 + 1).fill(NaN);
  const sd = new Float64Array(i1 - i0 + 1).fill(NaN);
  // Welford's weighted form: subtracting two large sums of squares loses the deviation.
  let w = 0;
  let mean = 0;
  let m2 = 0;
  for (let i = i0; i <= i1; i++) {
    const p = (bars.h[i] + bars.l[i] + bars.c[i]) / 3;
    const v = Number(bars.v?.[i]) || 0;
    if (v > 0 && Number.isFinite(p)) {
      w += v;
      const d = p - mean;
      mean += (d * v) / w;
      m2 += v * d * (p - mean);
    }
    if (w > 0) {
      vwap[i - i0] = mean;
      sd[i - i0] = Math.sqrt(Math.max(0, m2 / w));
    }
  }
  return w > 0 ? { vwap, sd } : null;
}

/** Volume by price over bars `i0`..`i1`, in `rows` equal price rows. A bar's volume is
 *  spread evenly over its high-low range: an estimate, as bars do not say where inside them
 *  the volume traded. The value area grows from the POC two rows at a time, towards the side
 *  that traded more, until it holds `VALUE_AREA` of the total. Null without volume. */
export function volumeProfile(bars, i0, i1, rows) {
  let lo = Infinity;
  let hi = -Infinity;
  for (let i = i0; i <= i1; i++) {
    if (!(Number(bars.v?.[i]) > 0)) continue;
    if (bars.l[i] < lo) lo = bars.l[i];
    if (bars.h[i] > hi) hi = bars.h[i];
  }
  if (!Number.isFinite(lo) || !Number.isFinite(hi)) return null;
  const count = hi > lo ? Math.max(1, Math.floor(rows)) : 1;
  const size = (hi - lo) / count;
  const vol = new Float64Array(count);
  const rowOf = (p) => (size > 0 ? Math.min(count - 1, Math.max(0, Math.floor((p - lo) / size))) : 0);
  let total = 0;
  for (let i = i0; i <= i1; i++) {
    const v = Number(bars.v?.[i]) || 0;
    const l = bars.l[i];
    const h = bars.h[i];
    if (!(v > 0) || !Number.isFinite(l) || !Number.isFinite(h)) continue;
    total += v;
    const r0 = rowOf(l);
    const r1 = rowOf(h);
    if (r0 === r1) {
      vol[r0] += v;
      continue;
    }
    for (let r = r0; r <= r1; r++) {
      const part = Math.min(h, lo + (r + 1) * size) - Math.max(l, lo + r * size);
      if (part > 0) vol[r] += (v * part) / (h - l);
    }
  }

  // Equal rows: the one nearest the middle of the range is the POC.
  const most = Math.max(...vol) * (1 - 1e-9);
  const off = (r) => Math.abs(r - (count - 1) / 2);
  let poc = -1;
  for (let r = 0; r < count; r++) if (vol[r] >= most && (poc < 0 || off(r) < off(poc))) poc = r;
  let down = poc;
  let up = poc;
  let held = vol[poc];
  const goal = total * VALUE_AREA * (1 - 1e-9);
  while (held < goal && (down > 0 || up < count - 1)) {
    const above = (vol[up + 1] ?? 0) + (vol[up + 2] ?? 0);
    const below = (vol[down - 1] ?? 0) + (vol[down - 2] ?? 0);
    if (up < count - 1 && (down === 0 || above >= below)) {
      up = Math.min(count - 1, up + 2);
      held += above;
    } else {
      down = Math.max(0, down - 2);
      held += below;
    }
  }
  return {
    lo,
    size,
    vol,
    total,
    max: Math.max(...vol),
    pocRow: poc,
    vaRows: [down, up],
    poc: lo + (poc + 0.5) * size,
    val: lo + down * size,
    vah: lo + (up + 1) * size
  };
}

/** Least-squares line through the closes of bars `i0`..`i1`, one step per bar: its value at
 *  both ends, the standard deviation of the closes around it and Pearson's r (null on a flat
 *  series, where it is undefined). Null under two bars. */
export function regression(closes, i0, i1) {
  let n = 0;
  let mx = 0;
  let my = 0;
  let sxx = 0;
  let syy = 0;
  let sxy = 0;
  for (let i = i0; i <= i1; i++) {
    const y = closes[i];
    if (y == null || !Number.isFinite(y)) continue;
    const x = i - i0;
    n++;
    const dx = x - mx;
    const dy = y - my;
    mx += dx / n;
    my += dy / n;
    sxx += dx * (x - mx);
    syy += dy * (y - my);
    sxy += dx * (y - my);
  }
  if (n < 2) return null;
  const slope = sxy / sxx;
  const start = my - slope * mx;
  return {
    slope,
    start,
    end: start + slope * (i1 - i0),
    sd: Math.sqrt(Math.max(0, syy - slope * sxy) / n),
    r: syy > 0 ? sxy / Math.sqrt(sxx * syy) : null
  };
}
