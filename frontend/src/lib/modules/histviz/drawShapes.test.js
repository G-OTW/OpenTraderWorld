import { describe, expect, test } from 'vitest';
import { GANN_ANGLES, SHAPES, harmonic, rayExit, simplify } from './drawShapes.js';
import { DRAW_TOOLS, hasPoints, isStudy, makeDrawing, moveAnchor, translate, withPoints } from './drawings.js';
import en from '$lib/i18n/en.json';
import fr from '$lib/i18n/fr.json';

const P = (x, y) => ({ x, y });
const r = { x: 0, y: 0, width: 1000, height: 500 };
/** One bar per 10 px, price 0 at the bottom, one price unit per px. */
const ctx = (over) => ({
  r,
  pts: [],
  ia: (over.a?.x ?? 0) / 10,
  ib: (over.b?.x ?? 0) / 10,
  xAt: (i) => i * 10,
  yOf: (p) => 500 - p,
  fmt: (v) => String(Math.round(v * 100) / 100),
  t: (k) => k,
  width: 1,
  measure: () => 'm',
  ...over
});
const text = (s) => s.labels.map((l) => l.text);

describe('harmonic patterns', () => {
  // X 100, A 200 (bullish), then the textbook ratios of each pattern.
  const make = (b, bc, x) => {
    const B = 200 - 100 * b;
    const C = B + (200 - B) * bc;
    return [100, 200, B, C, 200 - 100 * x];
  };
  test.each([
    ['Gartley', make(0.618, 0.6, 0.786)],
    ['Bat', make(0.45, 0.618, 0.886)],
    ['Butterfly', make(0.786, 0.7, 1.27)],
    ['Crab', make(0.5, 0.886, 1.618)]
  ])('%s, up and upside down', (name, p) => {
    expect(harmonic(p).name).toBe(name);
    expect(harmonic(p.map((v) => 400 - v)).name).toBe(name);
  });
  test('ratios by hand, and no name for anything else', () => {
    const h = harmonic([0, 100, 50, 75, 25]);
    expect([h.b, h.c, h.d, h.x]).toEqual([0.5, 0.5, 2, 0.75]);
    expect(h.name).toBeNull();
    expect(harmonic([100, 200, 220, 210, 121]).name).toBeNull(); // no zigzag
    expect(harmonic([100, 100, 100, 100, 100]).name).toBeNull();
  });
});

describe('figures', () => {
  test('angle reads left to right whichever way it was drawn', () => {
    const up = [P(100, 300), P(200, 200)];
    expect(text(SHAPES.angle(ctx({ a: up[0], b: up[1] })))).toEqual(['+45.0°']);
    expect(text(SHAPES.angle(ctx({ a: up[1], b: up[0] })))).toEqual(['+45.0°']);
    expect(text(SHAPES.angle(ctx({ a: P(100, 200), b: P(200, 300) })))).toEqual(['−45.0°']);
  });

  test('the Gann fan: 1×1 goes through b, the others multiply its slope', () => {
    const a = P(100, 400);
    const s = SHAPES.gannfan(ctx({ a, b: P(200, 380) }));
    expect(text(s)).toEqual(GANN_ANGLES.map((g) => g[0]));
    s.lines.forEach((l, i) => {
      const [p, q] = l.pts;
      expect((p.y - q.y) / (q.x - p.x)).toBeCloseTo(0.2 * GANN_ANGLES[i][1], 9);
      expect(q.y).toBeGreaterThanOrEqual(-1e-9);
      expect(q.x).toBeLessThanOrEqual(1000);
    });
  });

  test('the Gann box cuts price and time at the same ratios', () => {
    const d = { a: P(0, 100), b: P(0, 300) };
    const s = SHAPES.gannbox(ctx({ d, a: P(100, 400), b: P(300, 200) }));
    expect(text(s)).toContain('0.5 · 200');
    expect(text(s)).toContain('0.618 · 223.6');
    const half = s.lines.find((l) => l.pts[0].y === 300 && l.pts[1].y === 300);
    expect(half.pts.map((p) => p.x)).toEqual([100, 300]);
  });

  test('time zones sit on the Fibonacci multiples of the first gap', () => {
    const s = SHAPES.fibtime(ctx({ a: P(100, 10), b: P(150, 10) }));
    const xs = s.lines.slice(1).map((l) => l.pts[0].x);
    expect(xs).toEqual([100, 150, 200, 250, 350, 500, 750]);
    expect(text(s)).toEqual(['0', '1', '2', '3', '5', '8', '13']);
    expect(SHAPES.fibtime(ctx({ a: P(100, 10), b: P(100, 50) })).lines.length).toBe(1);
  });

  test('the Fibonacci channel keeps every level parallel, 1 through c', () => {
    const s = SHAPES.fibchannel(ctx({ a: P(100, 400), b: P(300, 300), c: P(200, 250) }));
    for (const l of s.lines) expect(l.pts[1].y - l.pts[0].y).toBeCloseTo(-100, 9);
    const one = s.lines[6];
    expect((one.pts[0].y + one.pts[1].y) / 2).toBeCloseTo(250, 9);
  });

  test('the speed fan goes through the ratios of both sides of its box', () => {
    const s = SHAPES.fibfan(ctx({ a: P(100, 400), b: P(300, 200) }));
    const slope = (l) => (l.pts[0].y - l.pts[1].y) / (l.pts[1].x - l.pts[0].x);
    expect(slope(s.lines[0])).toBeCloseTo(1, 9);
    expect(slope(s.lines[3])).toBeCloseTo(0.5, 9);
    expect(slope(s.lines[8])).toBeCloseTo(2, 9);
  });

  test('head and shoulders: the neckline runs through both troughs', () => {
    const pts = [P(0, 400), P(50, 250), P(100, 350), P(150, 100), P(200, 330), P(250, 240), P(300, 400)];
    const s = SHAPES.headshoulders(ctx({ pts }));
    const [p, q] = s.lines.at(-1).pts;
    expect(p).toEqual({ x: 0, y: 370 });
    expect(q).toEqual({ x: 300, y: 310 });
    expect(text(s)).toEqual(['histviz.draw.hs.left', 'histviz.draw.hs.head', 'histviz.draw.hs.right']);
  });

  test('labels go above a high and under a low', () => {
    const s = SHAPES.correction(ctx({ pts: [P(0, 100), P(50, 300), P(100, 200), P(150, 400)] }));
    expect(s.labels.map((l) => Math.sign(l.y - [100, 300, 200, 400][text(s).indexOf(l.text)]))).toEqual([-1, 1, -1, 1]);
  });

  test('the disjoint channel never crosses its own fill', () => {
    const s = SHAPES.disjoint(ctx({ pts: [P(0, 0), P(100, 20), P(100, 80), P(0, 100)] }));
    expect(s.polys[0].pts).toEqual([P(0, 0), P(100, 20), P(100, 80), P(0, 100)]);
  });

  test('a ray leaves by the first edge it meets', () => {
    expect(rayExit(P(100, 100), P(200, 50), r)).toEqual({ x: 300, y: 0 });
    expect(rayExit(P(100, 100), P(200, 100), r)).toEqual({ x: 1000, y: 100 });
  });
});

describe('strokes', () => {
  test('a straight stroke keeps its two ends, a corner stays', () => {
    const line = Array.from({ length: 50 }, (_, i) => P(i * 4, i * 2));
    expect(simplify(line)).toEqual([0, 49]);
    expect(simplify([...line, P(200, 300)])).toEqual([0, 49, 50]);
  });
  test('what is dropped was within a pixel', () => {
    const pts = Array.from({ length: 400 }, (_, i) => P(i, 100 + 40 * Math.sin(i / 25)));
    const keep = simplify(pts);
    expect(keep.length).toBeLessThan(60);
    for (let k = 1; k < keep.length; k++) {
      const [p, q] = [pts[keep[k - 1]], pts[keep[k]]];
      for (let i = keep[k - 1]; i <= keep[k]; i++) {
        const y = p.y + ((q.y - p.y) * (pts[i].x - p.x)) / (q.x - p.x);
        // Measured square to the segment, as a stroke's width is.
        const slope = (q.y - p.y) / (q.x - p.x);
        expect(Math.abs(y - pts[i].y) / Math.hypot(1, slope)).toBeLessThanOrEqual(1 + 1e-9);
      }
    }
  });
});

describe('model', () => {
  const d = withPoints(makeDrawing('abcd', P(1, 10)), [P(1, 10), P(2, 20), P(3, 15), P(4, 30)]);
  test('moving a point or the whole keeps `a` on the first one', () => {
    const p = moveAnchor(d, 'p0', P(0, 5));
    expect([p.a, p.pts[0], p.pts[1]]).toEqual([P(0, 5), P(0, 5), P(2, 20)]);
    const t = translate(d, 10, -1);
    expect(t.pts[3]).toEqual(P(14, 29));
    expect(t.a).toEqual(t.pts[0]);
    expect(d.pts[3]).toEqual(P(4, 30));
  });
  test('every tool has its label in each language file read here, and its icon', async () => {
    const icons = (await import('$lib/ui/Icon.svelte?raw')).default;
    for (const t of DRAW_TOOLS) {
      expect(en[t.labelKey], t.id).toBeTruthy();
      expect(fr[t.labelKey], t.id).toBeTruthy();
      expect(new RegExp(`^ {4}'?${t.icon}'?:`, 'm').test(icons), t.icon).toBe(true);
      if (hasPoints(t.id)) expect(SHAPES[t.id], t.id).toBeTypeOf('function');
      expect(isStudy(t.id) && hasPoints(t.id)).toBe(false);
    }
  });
});
