import { describe, expect, test } from 'vitest';
import { anchoredVwap, barAt, barSpan, barStep, regression, volumeProfile } from './drawStudies.js';
import { DRAW_GROUPS, DRAW_TOOLS, optionOf, pickOption, pitchforkHandle, rayEnd } from './drawings.js';

const H = 3600000;
const D = 24 * H;
const iso = (t) => new Date(t).toISOString();
const at = (s) => Date.parse(s);

/** Deterministic noise, so a failure can be replayed. */
function rng(seed) {
  let s = seed;
  return () => (s = (s * 16807) % 2147483647) / 2147483647;
}
function randomBars(n, seed = 7) {
  const r = rng(seed);
  const b = { ts: [], o: [], h: [], l: [], c: [], v: [] };
  let p = 100;
  for (let i = 0; i < n; i++) {
    const o = p;
    p += (r() - 0.48) * 3;
    b.ts.push(iso(at('2026-01-05T00:00Z') + i * H));
    b.o.push(o);
    b.c.push(p);
    b.h.push(Math.max(o, p) + r());
    b.l.push(Math.min(o, p) - r());
    b.v.push(Math.floor(r() * 1000));
  }
  return b;
}

describe('barSpan', () => {
  const hours = Array.from({ length: 72 }, (_, i) => iso(at('2026-03-10T00:00Z') + i * H));

  test('a daily range covers its own hours, the last day included', () => {
    const s = barSpan(hours, at('2026-03-11T00:00Z'), at('2026-03-11T00:00Z') + D);
    expect(s).toEqual({ i0: 24, i1: 47, truncated: false });
  });

  test('an hourly anchor lands in the day that contains it', () => {
    const days = ['2026-03-10', '2026-03-11', '2026-03-12'].map((d) => `${d}T00:00:00Z`);
    expect(barSpan(days, at('2026-03-11T15:00Z'))).toEqual({ i0: 1, i1: 2, truncated: false });
    expect(barAt(days, at('2026-03-11T15:00Z'))).toBe(1);
  });

  test('an anchor in a closed market takes the next session, never the one before', () => {
    const ts = ['2026-03-13T19:00Z', '2026-03-13T20:00Z', '2026-03-16T14:00Z', '2026-03-16T15:00Z'];
    expect(barStep(ts)).toBe(H);
    expect(barSpan(ts, at('2026-03-16T00:00Z')).i0).toBe(2);
  });

  test('a start before the first bar is flagged, a range without bars is null', () => {
    expect(barSpan(hours, at('2026-03-01T00:00Z')).truncated).toBe(true);
    expect(barSpan(hours, at('2026-03-01T00:00Z'), at('2026-03-02T00:00Z'))).toBeNull();
    expect(barSpan([], 0)).toBeNull();
  });

  test('a month keeps its own days', () => {
    const months = ['2026-01-01', '2026-02-01', '2026-03-01', '2026-04-01'].map((d) => `${d}T00:00:00Z`);
    expect(barSpan(months, at('2026-03-01T00:00Z')).i0).toBe(2);
  });
});

describe('anchoredVwap', () => {
  test('two bars by hand', () => {
    // Typical prices 10 and 20, volumes 1 and 3: mean 17.5, variance (56.25 + 3 * 6.25) / 4.
    const b = { h: [10, 20], l: [10, 20], c: [10, 20], v: [1, 3] };
    const { vwap, sd } = anchoredVwap(b, 0, 1);
    expect([...vwap]).toEqual([10, 17.5]);
    expect(sd[0]).toBe(0);
    expect(sd[1]).toBeCloseTo(Math.sqrt(18.75), 12);
  });

  test('matches the definition on random bars, from any anchor', () => {
    const b = randomBars(300);
    const { vwap, sd } = anchoredVwap(b, 40, 299);
    for (const i of [40, 41, 100, 299]) {
      let w = 0;
      let pv = 0;
      const tp = (j) => (b.h[j] + b.l[j] + b.c[j]) / 3;
      for (let j = 40; j <= i; j++) {
        w += b.v[j];
        pv += tp(j) * b.v[j];
      }
      const mean = pv / w;
      let s = 0;
      for (let j = 40; j <= i; j++) s += b.v[j] * (tp(j) - mean) ** 2;
      expect(vwap[i - 40]).toBeCloseTo(mean, 9);
      expect(sd[i - 40]).toBeCloseTo(Math.sqrt(s / w), 9);
    }
  });

  test('starts at the first volume, and is null without any', () => {
    const b = { h: [1, 2], l: [1, 2], c: [1, 2], v: [0, 5] };
    const out = anchoredVwap(b, 0, 1);
    expect(out.vwap[0]).toBeNaN();
    expect(out.vwap[1]).toBe(2);
    expect(anchoredVwap({ ...b, v: [0, null] }, 0, 1)).toBeNull();
  });
});

describe('volumeProfile', () => {
  test('spreads a bar over its range and finds the POC', () => {
    // Bar 1 covers 0..10 with 100, bar 2 covers 0..5 with 100: 50 + 100 and 50, in rows of 5.
    const b = { h: [10, 5], l: [0, 0], v: [100, 100] };
    const p = volumeProfile(b, 0, 1, 2);
    expect(p.vol[0]).toBeCloseTo(150, 9);
    expect(p.vol[1]).toBeCloseTo(50, 9);
    expect(p.poc).toBe(2.5);
    expect([p.val, p.vah]).toEqual([0, 5]); // 150 of 200 is already 75%
  });

  test('the value area grows two rows at a time towards the larger side', () => {
    // One flat bar per row: volumes 5, 10, 40, 20, 15, 10 over prices 0..6.
    const vols = [5, 10, 40, 20, 15, 10];
    const b = { l: vols.map((_, i) => i), h: vols.map((_, i) => i + 1), v: vols };
    const p = volumeProfile(b, 0, 5, 6);
    expect(p.pocRow).toBe(2);
    // Above 20 + 15 = 35 beats below 10 + 5: 75 of 100 held, past 70.
    expect(p.vaRows).toEqual([2, 4]);
    expect([p.val, p.vah]).toEqual([2, 5]);
  });

  test('keeps every unit of volume, and at least 70% of it in the value area', () => {
    for (const rows of [24, 50, 100]) {
      const b = randomBars(500, 11 + rows);
      const p = volumeProfile(b, 20, 480, rows);
      const total = b.v.slice(20, 481).reduce((x, y) => x + y, 0);
      expect(p.vol.reduce((x, y) => x + y, 0)).toBeCloseTo(total, 5);
      const held = p.vol.slice(p.vaRows[0], p.vaRows[1] + 1).reduce((x, y) => x + y, 0);
      expect(held / total).toBeGreaterThanOrEqual(0.7);
      expect(p.poc).toBeGreaterThan(p.val);
      expect(p.poc).toBeLessThan(p.vah);
    }
  });

  test('equal rows put the POC in the middle of the range', () => {
    const p = volumeProfile({ h: [10], l: [0], v: [50] }, 0, 0, 5);
    expect(p.pocRow).toBe(2);
    expect(p.poc).toBeCloseTo(5, 9);
  });

  test('one price is one row, no volume is null', () => {
    const flat = volumeProfile({ h: [5, 5], l: [5, 5], v: [1, 2] }, 0, 1, 24);
    expect([flat.vol.length, flat.total, flat.poc]).toEqual([1, 3, 5]);
    expect(volumeProfile({ h: [5], l: [4], v: [0] }, 0, 0, 24)).toBeNull();
  });
});

describe('regression', () => {
  test('a straight series is its own line', () => {
    const f = regression([9, 1, 3, 5, 7], 1, 4);
    expect(f.slope).toBeCloseTo(2, 12);
    expect([f.start, f.end]).toEqual([1, 7]);
    expect(f.sd).toBeCloseTo(0, 6);
    expect(f.r).toBeCloseTo(1, 12);
  });

  test('matches the normal equations on random closes', () => {
    const c = randomBars(200, 3).c;
    const n = 151;
    const ys = c.slice(30, 181);
    const mx = (n - 1) / 2;
    const my = ys.reduce((x, y) => x + y, 0) / n;
    let sxy = 0;
    let sxx = 0;
    ys.forEach((y, x) => {
      sxy += (x - mx) * (y - my);
      sxx += (x - mx) ** 2;
    });
    const slope = sxy / sxx;
    const start = my - slope * mx;
    const sd = Math.sqrt(ys.reduce((s, y, x) => s + (y - start - slope * x) ** 2, 0) / n);
    const f = regression(c, 30, 180);
    expect(f.slope).toBeCloseTo(slope, 10);
    expect(f.start).toBeCloseTo(start, 9);
    expect(f.sd).toBeCloseTo(sd, 9);
  });

  test('a flat series has no r, one bar no line', () => {
    expect(regression([4, 4, 4], 0, 2).r).toBeNull();
    expect(regression([4, 5], 0, 0)).toBeNull();
  });
});

describe('tools', () => {
  test('every tool but the cursor sits in a known group', () => {
    const groups = DRAW_GROUPS.map((g) => g.id);
    for (const d of DRAW_TOOLS) if (d.id !== 'cursor') expect(groups).toContain(d.group);
    for (const g of groups) expect(DRAW_TOOLS.some((d) => d.group === g)).toBe(true);
  });

  test('bands toggle one by one, the other options replace', () => {
    const d = { tool: 'avwap' };
    expect(optionOf(d)).toEqual([]);
    const two = { ...d, ...pickOption(d, 2) };
    expect({ ...two, ...pickOption(two, 1) }.bands).toEqual([1, 2]);
    expect(pickOption(two, 2)).toEqual({ bands: [] });
    expect(pickOption({ tool: 'frvp' }, 50)).toEqual({ rows: 50 });
  });

  test('a ray stops at the edge it runs towards', () => {
    const r = { x: 10, y: 20, width: 100, height: 50 };
    expect(rayEnd({ x: 60, y: 30 }, 5, 1, r)).toEqual({ x: 110, y: 40 });
    expect(rayEnd({ x: 60, y: 30 }, -5, 1, r)).toEqual({ x: 10, y: 40 });
    expect(rayEnd({ x: 60, y: 30 }, 0, -1, r)).toEqual({ x: 60, y: 20 });
    expect(rayEnd({ x: 60, y: 30 }, 0, 0, r)).toBeNull();
  });

  test('the pitchfork handle moves with its variant', () => {
    const a = { x: 0, y: 0 };
    const b = { x: 10, y: 20 };
    expect(pitchforkHandle('andrews', a, b)).toEqual({ x: 0, y: 0 });
    expect(pitchforkHandle('schiff', a, b)).toEqual({ x: 0, y: 10 });
    expect(pitchforkHandle('modified', a, b)).toEqual({ x: 5, y: 10 });
  });
});
