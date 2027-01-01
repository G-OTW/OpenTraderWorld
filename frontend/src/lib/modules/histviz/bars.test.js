import { describe, expect, test } from 'vitest';
import { fillBars, mergeLiveBar } from './bars.js';

const MIN = 60_000;
const T0 = Date.parse('2026-12-21T00:00:00Z');
const iso = (m) => new Date(T0 + m * MIN).toISOString();

/** One bar a minute over `[from, to)`, minutes after T0, each closing at its own minute. */
function series(from, to) {
  const s = { ts: [], o: [], h: [], l: [], c: [], v: [] };
  for (let m = from; m < to; m++) {
    s.ts.push(iso(m));
    for (const k of ['o', 'h', 'l', 'c']) s[k].push(m);
    s.v.push(1);
  }
  return s;
}

const minutes = (s) => s.ts.map((x) => (Date.parse(x) - T0) / MIN);
const range = (a, b) => Array.from({ length: b - a }, (_, i) => a + i);

describe('older bars merged by stamp', () => {
  test('an answer older than the chart goes in front, as before', () => {
    const out = fillBars(series(300, 600), series(0, 300), -Infinity, Infinity);
    expect(minutes(out)).toEqual(range(0, 600));
    expect(out.count).toBe(600);
  });

  test('a live catch-up landing while older bars load leaves one series in time order', () => {
    // First paint: minutes 900 to 1200. The older read is asked from minute 900.
    let bars = series(900, 1200);
    const to = Date.parse(bars.ts[0]);
    // Meanwhile the live catch-up re-sends everything since the last stored bar, minute 140.
    const seed = series(140, 1200);
    for (let i = 0; i < seed.ts.length; i++) {
      bars = mergeLiveBar(bars, { ts: seed.ts[i], o: seed.o[i], h: seed.h[i], l: seed.l[i], c: seed.c[i], v: seed.v[i] });
    }
    // The older read answers the 900 bars before minute 900.
    const older = series((to - T0) / MIN - 900, (to - T0) / MIN);
    const out = fillBars(bars, older, -Infinity, Infinity);
    expect(minutes(out)).toEqual(range(0, 1200));
  });

  test('a bar the chart already holds is kept, not replaced by the read', () => {
    const bars = series(5, 10);
    bars.c[0] = 42;
    const out = fillBars(bars, series(0, 6), -Infinity, Infinity);
    expect(minutes(out)).toEqual(range(0, 10));
    expect(out.c[5]).toBe(42);
  });

  test('an answer holding nothing new leaves the series as it is', () => {
    const bars = series(0, 10);
    expect(fillBars(bars, series(2, 5), -Infinity, Infinity)).toBe(bars);
  });
});
