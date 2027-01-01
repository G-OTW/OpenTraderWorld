/** Geometry of the drawings made of plain parts: arrows, patterns, Fibonacci and Gann figures,
 *  freehand strokes.
 *
 * Each entry of `SHAPES` turns a drawing already projected to pixels into lines, polygons and
 * labels, which Chart.svelte paints without knowing the tool. Pure: no chart, no DOM.
 *
 *   ctx = { d, a, b, pts, r, ia, ib, xAt, yOf, fmt, t, width, measure }
 *     a, b, c: anchors in pixels (null when absent); pts: the points of a multi-point drawing
 *     r: the plot's rectangle; ia, ib: the bar indexes of a and b; xAt: bar index → pixel
 *     yOf: price → pixel; fmt: price → text; t: translation; measure: () => "12 bars · 3d"
 *
 *   → { lines: [{ pts, dash?, thin?, hit? }], polys: [{ pts, o }], labels: [{ x, y, text, at? }] }
 */

import { FIB_LEVELS, rayEnd } from './drawings.js';

const FIB_ZONES = [0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144];
const FAN_LEVELS = [0.25, 0.382, 0.5, 0.618, 0.75];
const BOX_LEVELS = [0, 0.25, 0.382, 0.5, 0.618, 0.75, 1];
/** Gann fan angles, as price units per time unit. */
export const GANN_ANGLES = [
  ['1×8', 1 / 8],
  ['1×4', 1 / 4],
  ['1×3', 1 / 3],
  ['1×2', 1 / 2],
  ['1×1', 1],
  ['2×1', 2],
  ['3×1', 3],
  ['4×1', 4],
  ['8×1', 8]
];

const P = (x, y) => ({ x, y });
const lerp = (p, q, k) => P(p.x + (q.x - p.x) * k, p.y + (q.y - p.y) * k);
const aux = (...pts) => ({ pts, dash: true, thin: true, hit: false });

/** The y of the line through `p` and `q` at `x`. */
const yOn = (p, q, x) => (q.x === p.x ? p.y : p.y + ((q.y - p.y) * (x - p.x)) / (q.x - p.x));

/** Where the half line from `p` through `q` leaves the plot, on whichever side comes first. */
export function rayExit(p, q, r) {
  const end = rayEnd(p, q.x - p.x, q.y - p.y, r);
  if (!end) return null;
  const top = r.y;
  const bottom = r.y + r.height;
  const limit = end.y < top ? top : end.y > bottom ? bottom : null;
  if (limit == null || end.y === p.y) return end;
  const k = (limit - p.y) / (end.y - p.y);
  return k > 0 ? lerp(p, end, k) : end;
}

/** Is point `i` a high, next to its neighbours? Decides the side its label goes. */
const isHigh = (pts, i) => pts[i].y < (pts[i - 1] ?? pts[i + 1] ?? P(0, Infinity)).y;

/** A zigzag with a name at each point. */
function labelled(pts, names) {
  return {
    lines: [{ pts }],
    polys: [],
    labels: pts
      .map((p, i) => ({ x: p.x, y: p.y + (isHigh(pts, i) ? -8 : 16), text: names[i], at: 'middle', big: true }))
      .filter((l) => l.text)
  };
}

/** Size of a move over another, or null when the second one is flat. */
const ratio = (p, q, s, u) => (q.y === p.y ? null : Math.abs(u.y - s.y) / Math.abs(q.y - p.y));
const note = (p, q, v) => {
  const m = lerp(p, q, 0.5);
  return v == null ? [] : [{ x: m.x, y: m.y - 4, text: v.toFixed(3), at: 'middle' }];
};

/** Harmonic patterns: the range each ratio has to fall in. `b` AB/XA, `c` BC/AB, `d` CD/BC,
 *  `x` AD/XA. A single value is a target. */
const HARMONICS = [
  { name: 'Gartley', b: [0.618], c: [0.382, 0.886], d: [1.13, 1.618], x: [0.786] },
  { name: 'Bat', b: [0.382, 0.5], c: [0.382, 0.886], d: [1.618, 2.618], x: [0.886] },
  { name: 'Butterfly', b: [0.786], c: [0.382, 0.886], d: [1.618, 2.24], x: [1.27, 1.618] },
  { name: 'Crab', b: [0.382, 0.618], c: [0.382, 0.886], d: [2.24, 3.618], x: [1.618] }
];
/** How far a ratio may sit from its range, relative to it. */
const HARMONIC_TOL = 0.04;

/** The ratios of X, A, B, C, D (prices) and the harmonic they make, if any. */
export function harmonic([x, a, b, c, d]) {
  const size = (p, q) => Math.abs(q - p);
  const over = (p, q) => (q > 0 ? p / q : null);
  const r = {
    b: over(size(a, b), size(x, a)),
    c: over(size(b, c), size(a, b)),
    d: over(size(c, d), size(b, c)),
    x: over(size(a, d), size(x, a))
  };
  const up = Math.sign(a - x);
  const zigzag =
    up !== 0 && Math.sign(b - a) === -up && Math.sign(c - b) === up && Math.sign(d - c) === -up;
  const fits = (v, range) =>
    v != null && v >= range[0] * (1 - HARMONIC_TOL) && v <= range.at(-1) * (1 + HARMONIC_TOL);
  const hit = zigzag ? HARMONICS.find((h) => ['b', 'c', 'd', 'x'].every((k) => fits(r[k], h[k]))) : null;
  return { ...r, name: hit?.name ?? null };
}

/** Drop the points of a stroke that a straight segment already covers, within `tol` pixels
 *  (Ramer-Douglas-Peucker). Returns the indexes to keep. */
export function simplify(pts, tol = 1) {
  if (pts.length < 3) return pts.map((_, i) => i);
  const keep = new Set([0, pts.length - 1]);
  const stack = [[0, pts.length - 1]];
  while (stack.length) {
    const [s, e] = stack.pop();
    const dx = pts[e].x - pts[s].x;
    const dy = pts[e].y - pts[s].y;
    const len = Math.hypot(dx, dy);
    let far = tol;
    let at = -1;
    for (let i = s + 1; i < e; i++) {
      const ox = pts[i].x - pts[s].x;
      const oy = pts[i].y - pts[s].y;
      const off = len ? Math.abs(ox * dy - oy * dx) / len : Math.hypot(ox, oy);
      if (off > far) {
        far = off;
        at = i;
      }
    }
    if (at > 0) {
      keep.add(at);
      stack.push([s, at], [at, e]);
    }
  }
  return [...keep].sort((x, y) => x - y);
}

const stroke = ({ pts }) => ({ lines: [{ pts }], polys: [], labels: [] });

export const SHAPES = {
  // The angle as seen on screen, so it follows the zoom like the line does.
  angle({ a, b }) {
    const [p, q] = b.x < a.x ? [b, a] : [a, b];
    const deg = (Math.atan2(p.y - q.y, q.x - p.x) * 180) / Math.PI;
    const text = `${deg < 0 ? '−' : '+'}${Math.abs(deg).toFixed(1)}°`;
    return {
      lines: [{ pts: [a, b] }, aux(p, P(p.x + Math.max(40, (q.x - p.x) * 0.5), p.y))],
      polys: [],
      labels: [{ x: p.x + 46, y: p.y + (deg < 0 ? -5 : 13), text }]
    };
  },

  arrow({ a, b, width }) {
    const len = Math.hypot(b.x - a.x, b.y - a.y) || 1;
    const ux = (b.x - a.x) / len;
    const uy = (b.y - a.y) / len;
    const size = 7 + width * 2;
    const base = P(b.x - ux * size, b.y - uy * size);
    const half = size * 0.45;
    return {
      lines: [{ pts: [a, base] }],
      polys: [{ pts: [b, P(base.x - uy * half, base.y + ux * half), P(base.x + uy * half, base.y - ux * half)], o: 1, hit: true }],
      labels: []
    };
  },

  // Two free lines, for wedges and triangles.
  disjoint({ pts }) {
    const sides = [pts.slice(0, 2), pts.slice(2, 4)].filter((s) => s.length === 2);
    const [p, q] = sides.map((s) => [...s].sort((m, n) => m.x - n.x));
    return {
      lines: sides.map((s) => ({ pts: s })),
      polys: q ? [{ pts: [p[0], p[1], q[1], q[0]], o: 0.07 }] : [],
      labels: []
    };
  },

  impulse: ({ pts }) => labelled(pts, ['0', '1', '2', '3', '4', '5']),
  correction: ({ pts }) => labelled(pts, ['0', 'A', 'B', 'C']),

  abcd({ d, pts }) {
    const out = labelled(pts, ['A', 'B', 'C', 'D']);
    const y = (d.pts ?? []).map((p) => P(0, p.y));
    if (pts.length > 2) {
      out.lines.push(aux(pts[0], pts[2]));
      out.labels.push(...note(pts[0], pts[2], ratio(y[0], y[1], y[1], y[2])));
    }
    if (pts.length > 3) {
      out.lines.push(aux(pts[1], pts[3]));
      out.labels.push(...note(pts[1], pts[3], ratio(y[1], y[2], y[2], y[3])));
    }
    return out;
  },

  xabcd({ d, pts }) {
    const out = labelled(pts, ['X', 'A', 'B', 'C', 'D']);
    if (pts.length < 5) return out;
    const [x, a, b, c, e] = pts;
    const h = harmonic(d.pts.map((p) => p.y));
    out.polys.push({ pts: [x, a, b], o: 0.1 }, { pts: [b, c, e], o: 0.1 });
    for (const [p, q, v] of [
      [x, b, h.b],
      [a, c, h.c],
      [b, e, h.d],
      [x, e, h.x]
    ]) {
      out.lines.push(aux(p, q));
      out.labels.push(...note(p, q, v));
    }
    if (h.name) {
      const low = Math.max(...pts.map((p) => p.y));
      out.labels.push({ x: (x.x + e.x) / 2, y: low + 32, text: h.name, at: 'middle', big: true });
    }
    return out;
  },

  // Start, left shoulder, neck, head, neck, right shoulder, end.
  headshoulders({ pts, t }) {
    const ls = t('histviz.draw.hs.left');
    const out = labelled(pts, ['', ls, '', t('histviz.draw.hs.head'), '', t('histviz.draw.hs.right'), '']);
    if (pts.length < 5) return out;
    const [n1, n2] = [pts[2], pts[4]];
    const from = P(pts[0].x, yOn(n1, n2, pts[0].x));
    const last = pts.at(-1);
    out.lines.push({ ...aux(from, P(last.x, yOn(n1, n2, last.x))), hit: true });
    if (pts.length === 7)
      for (const i of [1, 3, 5]) out.polys.push({ pts: [pts[i - 1], pts[i], pts[i + 1]], o: 0.1 });
    return out;
  },

  // Parallels between the base line and its copy through `c`, beyond it at the ratios past 1.
  fibchannel({ a, b, c }) {
    if (!c) return { lines: [{ pts: [a, b] }], polys: [], labels: [] };
    const off = c.y - yOn(a, b, c.x);
    const at = (lv) => [P(a.x, a.y + off * lv), P(b.x, b.y + off * lv)];
    const left = a.x <= b.x ? 0 : 1;
    const levels = [...FIB_LEVELS, 1.618];
    return {
      lines: levels.map((lv) => ({ pts: at(lv), thin: lv !== 0 && lv !== 1, hit: true })),
      polys: [{ pts: [...at(0), ...at(1).reverse()], o: 0.06 }],
      labels: levels.map((lv) => ({ x: at(lv)[left].x - 4, y: at(lv)[left].y + 3, text: lv.toFixed(3), at: 'end' }))
    };
  },

  // Vertical lines at Fibonacci multiples of the a-b time, counted in bars.
  fibtime({ a, b, r, ia, ib, xAt }) {
    const unit = ib - ia;
    const zones = unit ? FIB_ZONES.map((k) => ({ k, x: xAt(ia + unit * k) })) : [];
    const on = zones.filter((z) => z.x >= r.x && z.x <= r.x + r.width);
    return {
      lines: [
        aux(a, b),
        ...on.map((z) => ({ pts: [P(z.x, r.y), P(z.x, r.y + r.height)], thin: z.k > 1, hit: true }))
      ],
      polys: [],
      labels: on.map((z) => ({ x: z.x + 3, y: r.y + r.height - 6, text: String(z.k) }))
    };
  },

  // Speed resistance fan: rays from `a` through the ratios of both far sides of the a-b box.
  fibfan({ a, b, r }) {
    const ray = (q) => rayEnd(a, q.x - a.x, q.y - a.y, r) ?? q;
    const side = FAN_LEVELS.map((lv) => ({ lv, q: P(b.x, a.y + (b.y - a.y) * lv) }));
    const cap = FAN_LEVELS.map((lv) => ({ lv, q: P(a.x + (b.x - a.x) * lv, b.y) }));
    const out = b.x >= a.x ? 4 : -4;
    const over = b.y <= a.y ? -5 : 13;
    return {
      lines: [
        { pts: [a, ray(b)] },
        ...[...side, ...cap].map(({ q }) => ({ pts: [a, ray(q)], thin: true, hit: true })),
        aux(a, P(b.x, a.y), b, P(a.x, b.y), a)
      ],
      polys: [],
      labels: [
        ...side.map(({ lv, q }) => ({ x: q.x + out, y: q.y + 3, text: String(lv), at: out > 0 ? 'start' : 'end' })),
        ...cap.map(({ lv, q }) => ({ x: q.x, y: q.y + over, text: String(lv), at: 'middle' }))
      ]
    };
  },

  // The 1×1 line goes through `b`; the others multiply its slope.
  gannfan({ a, b, r }) {
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    if (!dx) return { lines: [{ pts: [a, b] }], polys: [], labels: [] };
    const rays = GANN_ANGLES.map(([text, k]) => ({ text, k, end: rayExit(a, P(a.x + dx, a.y + dy * k), r) ?? b }));
    return {
      lines: rays.map(({ k, end }) => ({ pts: [a, end], thin: k !== 1, hit: true })),
      polys: [],
      labels: rays.map(({ text, end }) => ({
        x: end.x + (dx > 0 ? -4 : 4),
        y: Math.min(r.y + r.height - 4, Math.max(r.y + 12, end.y - 3)),
        text,
        at: dx > 0 ? 'end' : 'start'
      }))
    };
  },

  // The a-b box cut at the same ratios in price and in time.
  gannbox({ d, a, b, yOf, fmt }) {
    const [x1, x2] = [Math.min(a.x, b.x), Math.max(a.x, b.x)];
    const bottom = Math.max(a.y, b.y);
    const rows = BOX_LEVELS.map((lv) => {
      const price = d.a.y + (d.b.y - d.a.y) * lv;
      return { lv, y: yOf(price), price };
    }).filter((l) => Number.isFinite(l.y));
    const cols = BOX_LEVELS.map((lv) => ({ lv, x: a.x + (b.x - a.x) * lv }));
    const edge = (lv) => lv === 0 || lv === 1;
    return {
      lines: [
        ...rows.map((l) => ({ pts: [P(x1, l.y), P(x2, l.y)], thin: !edge(l.lv), hit: true })),
        ...cols.map((l) => ({ pts: [P(l.x, a.y), P(l.x, b.y)], thin: !edge(l.lv), hit: true })),
        aux(a, b),
        aux(P(a.x, b.y), P(b.x, a.y))
      ],
      polys: [{ pts: [P(x1, a.y), P(x2, a.y), P(x2, b.y), P(x1, b.y)], o: 0.05 }],
      labels: [
        ...rows.map((l) => ({ x: x1 - 4, y: l.y + 3, text: `${l.lv} · ${fmt(l.price)}`, at: 'end' })),
        ...cols.map((l) => ({ x: l.x, y: bottom + 12, text: String(l.lv), at: 'middle' }))
      ]
    };
  },

  path: stroke,
  brush: stroke,
  highlighter: stroke,

  pricelabel({ d, a, fmt }) {
    const text = fmt(d.a.y);
    const w = text.length * 7 + 14;
    const box = [P(a.x, a.y), P(a.x + 8, a.y - 12), P(a.x + 8, a.y - 28), P(a.x + 8 + w, a.y - 28), P(a.x + 8 + w, a.y - 8), P(a.x + 14, a.y - 8)];
    return {
      lines: [{ pts: [...box, box[0]] }],
      polys: [{ pts: box, o: 0.2, hit: true }],
      labels: [{ x: a.x + 8 + w / 2, y: a.y - 14, text, at: 'middle', big: true }]
    };
  },

  daterange({ a, b, r, measure }) {
    const top = r.y;
    const bottom = r.y + r.height;
    const y = Math.min(bottom - 30, Math.max(top + 30, b.y));
    const dir = b.x >= a.x ? -6 : 6;
    return {
      lines: [
        { pts: [P(a.x, top), P(a.x, bottom)] },
        { pts: [P(b.x, top), P(b.x, bottom)] },
        { pts: [P(a.x, y), P(b.x, y)] },
        { pts: [P(b.x + dir, y - 4), P(b.x, y), P(b.x + dir, y + 4)], hit: false }
      ],
      polys: [{ pts: [P(a.x, top), P(b.x, top), P(b.x, bottom), P(a.x, bottom)], o: 0.08 }],
      labels: [{ x: (a.x + b.x) / 2, y: y - 8, text: measure(), at: 'middle', big: true }]
    };
  }
};
