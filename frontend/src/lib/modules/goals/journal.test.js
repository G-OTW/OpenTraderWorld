import { readFileSync } from 'node:fs';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { progress, progressPct, status } from './api.js';
import { describe as words, fmtMetric, isAutoName, JOURNAL_METRICS, standing } from './journal.js';

const strings = JSON.parse(readFileSync('src/lib/i18n/en.json', 'utf8'));
const t = (k) => strings[k] ?? k;

const kpi = (over = {}, source = {}) => ({
  name: 'x', target: 100, current: 50, reached: false, points: 1,
  live: { state: 'ok', value: 50, progress: 0.5 },
  ...over,
  source: { kind: 'journal', metric: 'realized_pnl', op: 'gte', currency: 'USD', ...source }
});

beforeEach(() => vi.useFakeTimers({ now: new Date('2026-06-15T12:00:00Z') }));
afterEach(() => vi.useRealTimers());

test('the statistics on offer are the ones the server computes', () => {
  const rust = readFileSync('../core/otw-core/src/goals_journal.rs', 'utf8');
  const list = rust.match(/METRICS: \[&str; \d+\] = \[([^\]]+)\]/)[1];
  expect(JOURNAL_METRICS.map((m) => m.key)).toEqual([...list.matchAll(/"(\w+)"/g)].map((m) => m[1]));
  for (const m of JOURNAL_METRICS) expect(strings[m.label], m.key).toBeTruthy();
});

test('every language has every goal string', () => {
  const keys = Object.keys(strings).filter((k) => k.startsWith('goals.'));
  for (const l of ['fr', 'de', 'es', 'it', 'pt', 'zh']) {
    const pack = JSON.parse(readFileSync(`src/lib/i18n/${l}.json`, 'utf8'));
    expect(keys.filter((k) => !pack[k]), l).toEqual([]);
  }
});

test('a journal metric counts for the share it covered, a manual one when ticked', () => {
  expect(progress([kpi()])).toBe(0.5);
  expect(progress([kpi(), { points: 1, reached: false, target: 10, current: 9 }])).toBe(0.25);
  expect(progressPct([kpi({ live: { state: 'ok', progress: 0.998 } })])).toBe(99);
  expect(progressPct([kpi({ reached: true })])).toBe(100);
  expect(status({ kpis: [kpi()], deadline: '2026-06-14' })).toBe('overdue');
});

test('a target is in progress, reached, or missed once its date is gone', () => {
  expect(standing(kpi(), '2026-06-15')).toMatchObject({ state: 'progress', fill: 0.5 });
  expect(standing(kpi({ reached: true }), '2026-06-01')).toMatchObject({ state: 'reached', fill: 1 });
  expect(standing(kpi(), '2026-06-14')).toMatchObject({ state: 'missed', tone: 'bad' });
});

test('a ceiling shows the share used and is kept or broken', () => {
  const cap = (current, reached) =>
    standing(kpi({ target: 10, current, reached }, { metric: 'max_drawdown', op: 'lte' }));
  expect(cap(4, true)).toEqual({ state: 'kept', fill: 0.4, tone: 'good' });
  expect(cap(9, true)).toEqual({ state: 'kept', fill: 0.9, tone: 'warn' });
  expect(cap(12, false)).toEqual({ state: 'broken', fill: 1, tone: 'bad' });
});

test('no data and a deleted scope say so', () => {
  expect(standing(kpi({ live: { state: 'no_data' } })).state).toBe('no_data');
  expect(standing(kpi({ live: { state: 'unavailable' } })).state).toBe('unavailable');
});

test('figures read in their own unit, a result with its sign', () => {
  expect(fmtMetric({ metric: 'realized_pnl', currency: 'USD' }, 50)).toBe('+$50.00');
  expect(fmtMetric({ metric: 'current_equity', currency: 'USD' }, 50)).toBe('$50.00');
  expect(fmtMetric({ metric: 'win_rate' }, 55)).toBe('55.00%');
  expect(fmtMetric({ metric: 'closed_count' }, 12)).toBe('12');
  expect(fmtMetric({ metric: 'sharpe' }, null)).toBe('—');
  expect(words(t, { metric: 'max_drawdown', op: 'lte' }, 10)).toBe('Max drawdown: at most 10.00%');
});

test('a generated name is told from a typed one', () => {
  for (const n of ['Current equity: at least CHF\u00a090\u202f000,00', 'Max drawdown: at most 10.00%', 'Avg loss: at least −$50.00'])
    expect(isAutoName(t, n), n).toBe(true);
  for (const n of ['Reach 97k', '', 'Current equity: at least $90,000.00 by June', 'Current equity'])
    expect(isAutoName(t, n), n).toBe(false);
});
