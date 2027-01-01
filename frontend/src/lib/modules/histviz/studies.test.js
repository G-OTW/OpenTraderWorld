import { describe, expect, test } from 'vitest';
import { CATALOG, catalogDef, computeAll, defaultParams, instanceLabel, lineStyle, outputShapes } from './indicators.js';
import * as S from './studies.js';

const H = 3600000;

/** Deterministic noise, so a failure can be replayed. */
function rng(seed) {
  let s = seed;
  return () => (s = (s * 16807) % 2147483647) / 2147483647;
}
function randomBars(n, seed = 7, step = H) {
  const r = rng(seed);
  const b = { ts: [], o: [], h: [], l: [], c: [], v: [] };
  let p = 100;
  for (let i = 0; i < n; i++) {
    const o = p;
    p = Math.max(5, p + (r() - 0.48) * 3);
    b.ts.push(new Date(Date.parse('2026-01-05T00:00Z') + i * step).toISOString());
    b.o.push(o);
    b.c.push(p);
    b.h.push(Math.max(o, p) + r());
    b.l.push(Math.min(o, p) - r());
    b.v.push(100 + Math.floor(r() * 900));
  }
  return b;
}
const near = (a, b, eps = 1e-9) => expect(Math.abs(a - b)).toBeLessThan(eps);
const NEW = S.studies({ priceSource: (b) => b.c, srcLabel: () => '' }).map((d) => d.type);

describe('catalog', () => {
  test('every type is unique and the new studies are listed', () => {
    const types = CATALOG.map((d) => d.type);
    expect(new Set(types).size).toBe(types.length);
    expect(NEW.length).toBe(58);
    for (const t of NEW) expect(catalogDef(t)).toBeTruthy();
  });

  test('no label carries an em dash or a double dash', () => {
    for (const t of NEW) expect(catalogDef(t).label).not.toMatch(/\u2014|--/);
  });

  test('a default lies inside its bounds, and a choice default is one of its options', () => {
    for (const t of NEW) {
      for (const p of catalogDef(t).params) {
        expect(p.default).toBeGreaterThanOrEqual(p.min);
        expect(p.default).toBeLessThanOrEqual(p.max);
        if (p.options) expect(p.options.some((o) => o.value === p.default)).toBe(true);
      }
    }
  });

  test.each([400, 30, 3, 0])('every study computes on %i bars: aligned, finite or null', (n) => {
    const bars = randomBars(n);
    const inst = NEW.map((type, id) => ({ id, type, params: defaultParams(type), visible: true }));
    const out = computeAll(inst, bars);
    for (const i of inst) {
      const outs = out.get(i.id);
      expect(outs.length, i.type).toBeGreaterThan(0);
      for (const o of outs) {
        expect(['line', 'bar', 'scatter'], i.type).toContain(o.kind);
        expect(o.data.length, `${i.type} ${o.name}`).toBe(n);
        for (const x of o.data) expect(x === null || Number.isFinite(x), `${i.type} ${o.name}: ${x}`).toBe(true);
      }
    }
  });

  test('on 400 bars every output has a value, a study on the price pane has no bars', () => {
    const bars = randomBars(400);
    for (const type of NEW) {
      const def = catalogDef(type);
      const outs = def.compute(bars, defaultParams(type));
      // Signals that need not occur on any given sample.
      const optional = ['UT buy', 'UT sell', 'Squeeze on', 'All 7 met', 'Box top', 'Box bottom'];
      for (const o of outs) {
        if (def.kind === 'overlay') expect(o.kind, type).not.toBe('bar');
        else expect(o.kind, type).not.toBe('scatter');
        if (!optional.includes(o.name)) expect(o.data.some((x) => x != null), `${type} ${o.name}`).toBe(true);
      }
    }
  });

  test('a study reads another study as its source', () => {
    const bars = randomBars(300);
    const out = computeAll(
      [
        { id: 1, type: 'rsi', params: { period: 14, source: 'close' }, visible: true },
        { id: 2, type: 'kama', params: { ...defaultParams('kama'), source: 'ind:1:0', sourceName: 'RSI 14' }, visible: true }
      ],
      bars
    );
    const k = out.get(2)[0];
    expect(k.name).toBe('KAMA 10 (RSI 14)');
    expect(k.data.slice(0, 14).every((x) => x === null)).toBe(true);
    expect(k.data.at(-1)).toBeGreaterThan(0);
    expect(k.data.at(-1)).toBeLessThan(100);
  });

  test('labels: a short name, a choice by its name, no params', () => {
    expect(instanceLabel('ichimoku', defaultParams('ichimoku'))).toBe('Ichimoku (9,26,52,26)');
    expect(instanceLabel('svwap', { anchor: 2, mult: 1 })).toBe('VWAP (Week,1)');
    expect(instanceLabel('adl', {})).toBe('A/D');
    expect(instanceLabel('sma', { period: 20, source: 'close' })).toBe('SMA 20');
  });
});

describe('engine catalog', () => {
  test('every study id evaluates through the engine port, session ones with a clock', async () => {
    const { INDICATORS } = await import('$lib/indicators/dag.js');
    const { evalDef } = await import('$lib/indicators/evaluate.js');
    const ids = INDICATORS.map((i) => i.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(ids.length).toBe(32 + 116);
    const b = randomBars(800, 5);
    const bars = { o: b.o, h: b.h, l: b.l, c: b.c, v: b.v, ts: b.ts };
    for (const ind of INDICATORS.slice(32)) {
      const node = { op: 'indicator', indicator: ind.id };
      for (const p of ind.params) node[p.key] = p.def;
      const [series] = evalDef({ nodes: [node], output: 0 }, bars);
      expect(series.length, ind.id).toBe(800);
      // A Darvas box need not form on a given sample.
      if (!ind.id.startsWith('darvas')) expect(series.some((x) => x != null), ind.id).toBe(true);
      for (const x of series) expect(x === null || Number.isFinite(x), `${ind.id}: ${x}`).toBe(true);
      // Left at 0, a param runs at the default the catalog shows.
      const [zero] = evalDef({ nodes: [{ op: 'indicator', indicator: ind.id }], output: 0 }, bars);
      expect(zero, ind.id).toEqual(series);
    }
    // Without a clock a session study gives no value rather than a guess.
    const [blind] = evalDef({ nodes: [{ op: 'indicator', indicator: 'vwap_day' }], output: 0 }, { ...bars, ts: undefined });
    expect(blind.every((x) => x === null)).toBe(true);
  });
});

describe('building blocks', () => {
  test('sma, ema and rma seed on a full window and again after a hole', () => {
    expect(S.sma([1, 2, 3, 4], 2)).toEqual([null, 1.5, 2.5, 3.5]);
    expect(S.ema([2, 4, 6], 2)[1]).toBe(3);
    near(S.ema([2, 4, 6], 2)[2], 6 * (2 / 3) + 3 / 3);
    near(S.rma([2, 4, 6], 2)[2], 6 / 2 + 3 / 2);
    expect(S.sma([1, 2, null, 4, 6], 2)).toEqual([null, 1.5, null, null, 5]);
    expect(S.ema([1, 3, null, 5, 7], 2)).toEqual([null, 2, null, null, 6]);
  });

  test('wma, highest, lowest, stdev, shift', () => {
    near(S.wma([1, 2, 3], 3)[2], (1 + 4 + 9) / 6);
    expect(S.highest([1, 3, 2], 2)).toEqual([null, 3, 3]);
    expect(S.lowest([1, 3, 2], 2)).toEqual([null, 1, 2]);
    near(S.stdev([2, 4, 4, 4, 5, 5, 7, 9], 8)[7], 2);
    expect(S.shift([1, 2, 3], 1)).toEqual([null, 1, 2]);
    expect(S.shift([1, 2, 3], -1)).toEqual([2, 3, null]);
  });

  test('rsi: 100 on a straight rise, 0 on a straight fall', () => {
    expect(S.rsi([1, 2, 3, 4, 5, 6], 3).at(-1)).toBe(100);
    expect(S.rsi([6, 5, 4, 3, 2, 1], 3).at(-1)).toBe(0);
  });

  test('linreg lies on a straight line, with no residual', () => {
    const r = S.linreg([1, 3, 5, 7, 9], 4);
    near(r.mid[4], 9);
    near(r.dev[4], 0);
  });
});

describe('formulas', () => {
  test('ichimoku: midpoints, spans ahead, lagging line behind', () => {
    const n = 80;
    const h = Array.from({ length: n }, (_, i) => i + 1);
    const l = h.map((x) => x - 1);
    const c = h.map((x) => x - 0.5);
    const k = S.ichimoku(h, l, c, 9, 26, 52, 26);
    near(k.tenkan[8], (9 + 0) / 2);
    near(k.kijun[25], (26 + 0) / 2);
    near(k.spanA[50], (k.tenkan[25] + k.kijun[25]) / 2);
    near(k.spanB[76], (52 + 0) / 2);
    expect(k.chikou[0]).toBe(c[25]);
    expect(k.chikou[n - 1]).toBe(null);
  });

  test('session vwap starts again each UTC day, bands widen with the spread', () => {
    const t = [0, H, 23 * H, 24 * H].map((x) => Date.parse('2026-01-05T00:00Z') + x);
    const w = S.sessionVwap(t, [10, 20, 30, 50], [10, 20, 30, 50], [10, 20, 30, 50], [1, 1, 2, 5], 1, 2);
    expect(w.vwap).toEqual([10, 15, 22.5, 50]);
    expect(w.upper[0]).toBe(10);
    near(w.upper[1], 15 + 2 * 5);
    expect(w.upper[3]).toBe(50);
    // Weekly: Sunday and Monday fall in different weeks.
    const sun = Date.parse('2026-01-04T12:00Z');
    const mon = Date.parse('2026-01-05T12:00Z');
    expect(S.sessionVwap([sun, mon], [1, 3], [1, 3], [1, 3], [1, 1], 2, 0).vwap).toEqual([1, 3]);
    // No volume: no value.
    expect(S.sessionVwap([sun], [1], [1], [1], [0], 1, 1).vwap).toEqual([null]);
  });

  test('pivots come from the previous period', () => {
    const d = 24 * H;
    const t = [0, d, 2 * d].map((x) => Date.parse('2026-01-05T00:00Z') + x);
    const lv = S.pivots(t, [12, 20, 30], [8, 15, 25], [10, 18, 28], 1, 1);
    expect(lv[0]).toEqual([null, 10, (20 + 15 + 18) / 3]);
    expect(lv[1][1]).toBe(2 * 10 - 8);
    expect(lv[4][1]).toBe(2 * 10 - 12);
    expect(lv[2][1]).toBe(10 + 4);
    expect(lv[3][1]).toBe(12 + 2 * (10 - 8));
    const fib = S.pivots(t, [12, 20, 30], [8, 15, 25], [10, 18, 28], 2, 1);
    near(fib[1][1], 10 + 0.382 * 4);
    const cam = S.pivots(t, [12, 20, 30], [8, 15, 25], [10, 18, 28], 3, 1);
    near(cam[3][1], 10 + (4 * 1.1) / 4);
  });

  test('zigzag joins the swings with straight lines', () => {
    const h = [10, 11, 12, 11, 10, 9, 10, 11, 12, 13];
    const z = S.zigzag(h, h, 10);
    expect(z[0]).toBe(10);
    expect(z[2]).toBe(12);
    near(z[1], 11);
    expect(z[5]).toBe(9);
    near(z[4], 10);
    expect(z[9]).toBe(13);
  });

  test('aroon: 100 when the extreme is the last bar', () => {
    const a = S.aroon([1, 2, 3, 4], [1, 2, 3, 4], 3);
    expect(a.up[3]).toBe(100);
    expect(a.down[3]).toBe(0);
  });

  test('fractals need both sides', () => {
    const f = S.fractals([1, 2, 5, 2, 1, 2], [3, 2, 1, 2, 3, 2], 2);
    expect(f.up).toEqual([null, null, 5, null, null, null]);
    expect(f.down).toEqual([null, null, 1, null, null, null]);
  });

  test('sequential counts to 9 and starts over, then counts down to 13', () => {
    const c = Array.from({ length: 30 }, (_, i) => 100 + i);
    const s = S.sequential(c.map((x) => x + 0.5), c.map((x) => x - 0.5), c);
    expect(s.setup.slice(4, 14)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 1]);
    // A sell countdown bar closes at or above the high two bars back.
    expect(s.countdown[12]).toBe(1);
    expect(s.countdown[20]).toBe(9);
    const down = S.sequential(c.map((x) => -x + 0.5), c.map((x) => -x - 0.5), c.map((x) => -x));
    expect(down.setup[12]).toBe(-9);
    expect(down.countdown[13]).toBe(-2);
  });

  test('cmf is +1 when every bar closes on its high, the A/D line adds the volume', () => {
    const h = [2, 3, 4];
    const l = [1, 2, 3];
    expect(S.cmf(h, l, h, [5, 5, 5], 2)).toEqual([null, 1, 1]);
    expect(S.adl(h, l, h, [5, 5, 5])).toEqual([5, 10, 15]);
    expect(S.adl(h, l, l, [5, 5, 5])).toEqual([-5, -10, -15]);
  });

  test('percent B and band width', () => {
    const src = [1, 3, 1, 3];
    const b = S.bands(src, 2, 2);
    near(b.mid[1], 2);
    near(b.upper[1], 4);
    near(S.percentB(src, 2, 2)[1], (3 - 0) / 4);
    near(S.bandWidth(src, 2, 2)[1], (4 / 2) * 100);
  });

  test('turtle levels exclude the current bar', () => {
    const t = S.turtle([1, 5, 2, 9], [1, 0, 2, 3], 2, 1);
    expect(t.upper).toEqual([null, null, 5, 5]);
    expect(t.lower).toEqual([null, null, 0, 0]);
    expect(t.exitLong).toEqual([null, 1, 0, 2]);
  });

  test('mayer multiple and ADR %', () => {
    expect(S.mayer([2, 2, 4], 2)).toEqual([null, 1, 4 / 3]);
    near(S.adrPercent([11, 11], [10, 10], 2)[1], 10);
  });

  test('ultimate oscillator stays within 0..100, choppiness too', () => {
    const b = randomBars(200, 3);
    for (const x of S.ultimate(b.h, b.l, b.c)) if (x != null) expect(x >= 0 && x <= 100).toBe(true);
    for (const x of S.choppiness(b.h, b.l, b.c, 14)) if (x != null) expect(x >= 0 && x <= 100).toBe(true);
    const d = S.dmi(b.h, b.l, b.c);
    for (const x of d.adx) if (x != null) expect(x >= 0 && x <= 100).toBe(true);
  });

  test('stops stay on their side of the price', () => {
    const b = randomBars(300, 11);
    const ch = S.chandelier(b.h, b.l, b.c, 22, 3);
    for (let i = 0; i < 300; i++) {
      if (ch.dir[i] == null) continue;
      // The stop in force is on the far side of the close; both are kept for the engine.
      expect(ch.long[i] != null && ch.short[i] != null).toBe(true);
      if (ch.dir[i] === 1) expect(ch.long[i]).toBeLessThanOrEqual(b.c[i]);
      else expect(ch.short[i]).toBeGreaterThanOrEqual(b.c[i]);
    }
    // The chart draws one side per bar.
    const drawn = catalogDef('chandelier').compute(b, defaultParams('chandelier'));
    for (let i = 0; i < 300; i++) expect(drawn[0].data[i] == null || drawn[1].data[i] == null).toBe(true);
    const s = S.ssl(b.h, b.l, b.c, 10);
    const ht = S.halfTrend(b.h, b.l, b.c, 2);
    for (let i = 20; i < 300; i++) {
      expect(s.up[i] != null && s.down[i] != null).toBe(true);
      expect((ht.up[i] == null) !== (ht.down[i] == null)).toBe(true);
    }
    const rf = S.rangeFilter(b.c, 20, 3);
    for (let i = 0; i < 300; i++) {
      if (rf.mid[i] == null) continue;
      expect(b.c[i]).toBeLessThanOrEqual(rf.upper[i] + 1e-9);
      expect(b.c[i]).toBeGreaterThanOrEqual(rf.lower[i] - 1e-9);
    }
  });

  test('trend template: 7 of 7 on a steady rise, 0 on a steady fall', () => {
    const up = Array.from({ length: 300 }, (_, i) => 100 * 1.004 ** i);
    expect(S.trendTemplate(up, up, up, 252).at(-1)).toBe(7);
    const dn = [...up].reverse();
    expect(S.trendTemplate(dn, dn, dn, 252).at(-1)).toBe(0);
  });

  test('impulse is +1 on an accelerating rise', () => {
    const c = Array.from({ length: 120 }, (_, i) => 100 + 0.01 * i * i);
    expect(S.impulse(c).at(-1)).toBe(1);
  });

  test('squeeze is on in a flat market that still has a range', () => {
    const n = 60;
    const c = new Array(n).fill(100);
    const s = S.squeeze(c.map((x) => x + 1), c.map((x) => x - 1), c, 20, 2, 1.5);
    expect(s.on.at(-1)).toBe(true);
    near(s.momentum.at(-1), 0);
  });
});

describe('per-line style', () => {
  test('every catalog study lists its lines, as the chart draws them', () => {
    const bars = randomBars(400);
    for (const def of CATALOG) {
      const params = defaultParams(def.type);
      const shapes = outputShapes(def.type, params);
      const drawn = computeAll([{ id: 1, type: def.type, params, visible: true }], bars).get(1) ?? [];
      expect(shapes.length, def.type).toBeGreaterThan(0);
      expect(shapes.map((o) => o.name), def.type).toEqual(drawn.map((o) => o.name));
    }
  });

  test("a line's own style wins over the study-wide one, which still reads for older layouts", () => {
    const st = { color: '#111111', width: 2, lineType: 'dashed', lines: { 1: { color: '#222222' } } };
    expect(lineStyle(st, 0)).toEqual({ color: '#111111', width: 2, lineType: 'dashed' });
    expect(lineStyle(st, 1)).toEqual({ color: '#222222', width: 2, lineType: 'dashed' });
    expect(lineStyle(null, 0)).toEqual({ color: '', width: 0, lineType: '' });
  });

  test('the Ichimoku cloud has two colours, its spans as edges', () => {
    expect(catalogDef('ichimoku').cloud).toBe(true);
    const roles = outputShapes('ichimoku', defaultParams('ichimoku')).map((o) => o.role).filter(Boolean);
    expect(roles).toEqual(['upper', 'lower']);
  });
});
