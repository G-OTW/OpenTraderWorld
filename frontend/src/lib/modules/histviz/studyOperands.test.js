import { describe, expect, test } from 'vitest';
import { INDICATORS } from '$lib/indicators/dag.js';
import { evalDef } from '$lib/indicators/evaluate.js';
import { strategyInstances } from '$lib/modules/backtest/chart.js';
import { alertMarks, alertSeries } from './alertMarks.js';
import { catalogDef, defaultParams } from './indicators.js';
import { ROWS, operandOf, studyFor } from './studyOperands.js';

const H = 3600000;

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
    p = Math.max(5, p + (r() - 0.48) * 3);
    b.ts.push(new Date(Date.parse('2026-01-05T00:00Z') + i * H).toISOString());
    b.o.push(o);
    b.c.push(p);
    b.h.push(Math.max(o, p) + r());
    b.l.push(Math.min(o, p) - r());
    b.v.push(100 + Math.floor(r() * 900));
  }
  return b;
}

const BARS = randomBars(900, 11);
const engine = (operand) => evalDef({ nodes: [{ ...operand, op: 'indicator' }], output: 0 }, BARS)[0];
const drawn = (row, params) => {
  const outs = catalogDef(row.type).compute(BARS, params);
  return typeof row.output === 'number' ? outs[row.output] : outs.find((o) => o.name === row.output);
};
/** Settings clear of every default, so a wrong param link shows. */
const moved = (row) => {
  const p = defaultParams(row.type);
  let k = 0;
  for (const param of Object.keys(row.fields)) p[param] = Number.isInteger(p[param]) ? p[param] + 2 + k++ : p[param] * 1.5;
  return p;
};
/** The chart draws these two only where they are in force; the engine carries them on. */
const PARTIAL = new Set(['chandelier_long', 'chandelier_short', 'halftrend']);

/** The first 32 ids predate the shared math: the chart warms them up its own way, so they are
 *  compared once settled. */
const EARLY = new Set(INDICATORS.slice(0, 32).map((i) => i.id));

function sameSeries(chart, eng, label, partial, from = 0) {
  expect(chart.length, label).toBe(eng.length);
  let seen = 0;
  for (let i = from; i < chart.length; i++) {
    if (chart[i] == null && (partial || eng[i] == null)) continue;
    expect(eng[i], `${label} @${i}`).not.toBeNull();
    expect(Math.abs(chart[i] - eng[i]) <= (from ? 1e-6 : 1e-9) * Math.max(1, Math.abs(eng[i])), `${label} @${i}: ${chart[i]} vs ${eng[i]}`).toBe(true);
    seen++;
  }
  return seen;
}

describe('dictionary', () => {
  test('every row names a study, one of its outputs, its params and the fields its id reads', () => {
    for (const row of ROWS) {
      const def = catalogDef(row.type);
      expect(def, row.type).toBeTruthy();
      expect(drawn(row, defaultParams(row.type)) ?? drawn(row, { ...defaultParams(row.type), mult: 1 }), `${row.id} output`).toBeTruthy();
      const params = def.params.map((p) => p.key);
      for (const k of [...Object.keys(row.fields), ...Object.keys(row.fixed)]) expect(params, `${row.id}.${k}`).toContain(k);
      const ind = INDICATORS.find((i) => i.id === row.id);
      expect(ind, row.id).toBeTruthy();
      const read = ind.params.map((p) => p.key);
      expect([...Object.values(row.fields), ...Object.keys(row.consts)].sort(), `${row.id} fields`).toEqual([...read].sort());
    }
  });

  test('every engine id has a row, but the few the chart does not draw as such', () => {
    const missing = INDICATORS.map((i) => i.id).filter((id) => !ROWS.some((r) => r.id === id));
    expect(missing.sort()).toEqual(['psar', 'squeeze_on', 'stoch_d']);
  });

  test('a row draws the series the engine reads, at the defaults and at other settings', () => {
    for (const row of ROWS) {
      for (const params of [defaultParams(row.type), moved(row)]) {
        Object.assign(params, row.fixed);
        if (row.type === 'svwap' && !params.mult) params.mult = 1;
        const out = drawn(row, params);
        const label = `${row.id} ${JSON.stringify(params)}`;
        const seen = sameSeries(out.data, engine(operandOf(row, params)), label, PARTIAL.has(row.id), EARLY.has(row.id) ? 600 : 0);
        if (!row.id.startsWith('darvas')) expect(seen, row.id).toBeGreaterThan(0);
      }
    }
  });

  test('a strategy operand left at 0 is drawn at the settings the engine runs it with', () => {
    for (const row of ROWS) {
      const bare = { kind: 'indicator', indicator: row.id };
      const first = ROWS.find((r) => r.id === row.id && !Object.keys(r.consts).length);
      const [inst] = strategyInstances({ long: { entry: { conditions: [{ left: bare }] } } });
      expect(inst?.type, row.id).toBe(first.type);
      expect(studyFor(bare).type, row.id).toBe(first.type);
      const out = drawn(first, inst.params);
      sameSeries(out.data, engine(bare), `${row.id} bare`, PARTIAL.has(row.id), EARLY.has(row.id) ? 600 : 0);
    }
  });
});

describe('alerts from the chart', () => {
  const series = (type, params = {}) => {
    const inst = { id: 1, type, params: { ...defaultParams(type), ...params }, visible: true };
    return alertSeries(inst, catalogDef(type).compute(BARS, inst.params));
  };

  test('each Ichimoku line is its own operand, the lagging line has none', () => {
    const rows = series('ichimoku', { conv: 7, base: 30 });
    expect(rows.map((r) => r.name)).toEqual(['Tenkan', 'Kijun', 'Span A', 'Span B', 'Chikou']);
    expect(rows[0].operand).toEqual({ kind: 'indicator', indicator: 'ichimoku_tenkan', period: 7 });
    expect(rows[1].operand).toEqual({ kind: 'indicator', indicator: 'ichimoku_kijun', period: 30 });
    expect(rows[2].operand).toEqual({ kind: 'indicator', indicator: 'ichimoku_span_a', fast: 7, slow: 30 });
    expect(rows[3].operand).toEqual({ kind: 'indicator', indicator: 'ichimoku_span_b', period: 52 });
    expect(rows[4].reason).toBe('unsupported');
  });

  test('settings the engine does not read refuse the lines they move, and only those', () => {
    const shifted = series('ichimoku', { disp: 10 });
    expect(shifted.map((r) => r.reason)).toEqual([undefined, undefined, 'settings', 'settings', 'unsupported']);
    expect(series('alma', { offset: 0.5 })[0].reason).toBe('settings');
    expect(series('pivots', { kind: 2 }).every((r) => r.reason === 'settings')).toBe(true);
    expect(series('pivots', { anchor: 2 })[1].operand).toEqual({ kind: 'indicator', indicator: 'pivot_week_r1' });
    expect(series('t3', { factor: 0 })[0].reason).toBe('settings');
    expect(series('rsi', { source: 'hlc3' })[0].reason).toBe('source');
    expect(series('zigzag')[0].reason).toBe('unsupported');
  });

  test('the session VWAP follows its anchor, with or without bands', () => {
    expect(series('svwap', { anchor: 2, mult: 0 }).map((r) => r.operand)).toEqual([{ kind: 'indicator', indicator: 'vwap_week' }]);
    expect(series('svwap', { anchor: 3, mult: 2 }).map((r) => r.operand.indicator)).toEqual(['vwap_month', 'vwap_month_upper', 'vwap_month_lower']);
    expect(series('svwap', { anchor: 3, mult: 2 })[1].operand.mult).toBe(2);
  });

  test('the earlier pane studies keep their operands', () => {
    expect(series('macd').map((r) => r.operand)).toEqual([
      { kind: 'indicator', indicator: 'macd', fast: 12, slow: 26 },
      { kind: 'indicator', indicator: 'macd_signal', fast: 12, slow: 26, signal_period: 9 },
      { kind: 'indicator', indicator: 'macd_hist', fast: 12, slow: 26, signal_period: 9 }
    ]);
    expect(series('rsi')[0].operand).toEqual({ kind: 'indicator', indicator: 'rsi', period: 14 });
    expect(series('obv')[0].operand).toEqual({ kind: 'indicator', indicator: 'obv' });
    // The raw %K is the engine's %K smoothed over one bar, the %D its %K smoothed over `d`.
    expect(series('stochastic').map((r) => r.operand)).toEqual([
      { kind: 'indicator', indicator: 'stoch_k', period: 14, signal_period: 1 },
      { kind: 'indicator', indicator: 'stoch_k', period: 14, signal_period: 3 }
    ]);
  });

  test('a level alert on a pane study is pinned on that study, a price-unit one on the price scale', () => {
    const coords = { provider: 'x', asset_type: 'stock', ticker: 'A', timeframe: '1h' };
    const base = { enabled: true, provider: 'x', asset_type: 'stock', ticker: 'A', timeframe: '1h', op: 'above', rhs: { kind: 'const', value: 50 } };
    const stoch = { id: 4, type: 'stochrsi', params: defaultParams('stochrsi'), visible: true };
    const d = { kind: 'indicator', indicator: 'stochrsi_d', period: 14, slow: 14, fast: 3, signal_period: 3 };
    expect(alertMarks([{ ...base, lhs: d }], coords, [stoch]).levels[0].study).toBe(stoch);
    expect(alertMarks([{ ...base, lhs: { ...d, signal_period: 5 } }], coords, [stoch]).levels).toEqual([]);
    const kijun = { kind: 'indicator', indicator: 'ichimoku_kijun', period: 26 };
    expect(alertMarks([{ ...base, lhs: kijun }], coords, []).levels[0].study).toBeNull();
  });
});

describe('strategy studies on the result chart', () => {
  const run = (...operands) => strategyInstances({ long: { entry: { conditions: operands.map((left) => ({ left })) } } });
  const ind = (indicator, rest = {}) => ({ kind: 'indicator', indicator, ...rest });

  test('lines of one study share an instance while their settings agree', () => {
    const one = run(ind('ichimoku_tenkan', { period: 7 }), ind('ichimoku_kijun', { period: 30 }), ind('ichimoku_span_b'));
    expect(one.length).toBe(1);
    expect(one[0].params).toEqual({ conv: 7, base: 30, spanb: 52, disp: 26 });
    const two = run(ind('ichimoku_tenkan', { period: 7 }), ind('ichimoku_tenkan', { period: 12 }));
    expect(two.map((i) => i.params.conv)).toEqual([7, 12]);
  });

  test('the anchor of a session level comes from its id', () => {
    expect(run(ind('pivot_week_s2'))[0].params).toEqual({ kind: 1, anchor: 2 });
    expect(studyFor(ind('vwap_month_upper', { mult: 2 })).set).toEqual({ anchor: 3, mult: 2 });
  });

  test('the earlier ids are drawn as before', () => {
    expect(run(ind('ema'))[0]).toMatchObject({ type: 'ema', params: { period: 20 } });
    expect(run(ind('bb_upper'), ind('bb_lower')).length).toBe(1);
  });
});
