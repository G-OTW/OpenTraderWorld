import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fillBars, mergeLiveBar, beforeJunction } from '$lib/modules/histviz/bars.js';

const series = (stamps, base = 1) => ({
  ts: stamps,
  o: stamps.map((_, i) => base + i),
  h: stamps.map((_, i) => base + i),
  l: stamps.map((_, i) => base + i),
  c: stamps.map((_, i) => base + i),
  v: stamps.map(() => 1)
});
const ms = (s) => Date.parse(s);

test('a read-back fills the hole between the two bars, in order', () => {
  const chart = series(['2026-10-22T07:05:00Z', '2026-10-22T07:06:00Z', '2026-10-22T10:58:00Z']);
  const got = series(['2026-10-22T07:06:00Z', '2026-10-22T07:07:00Z', '2026-10-22T07:08:00Z'], 100);
  const out = fillBars(chart, got, ms('2026-10-22T07:06:00Z'), ms('2026-10-22T10:58:00Z'));
  assert.deepEqual(out.ts, [
    '2026-10-22T07:05:00Z',
    '2026-10-22T07:06:00Z',
    '2026-10-22T07:07:00Z',
    '2026-10-22T07:08:00Z',
    '2026-10-22T10:58:00Z'
  ]);
  assert.equal(out.count, 5);
  // The bar the chart already held is the live feed's and is not overwritten.
  assert.equal(out.c[1], 2);
  assert.equal(out.c[2], 101);
});

test('bars outside the asked stretch are not added', () => {
  const chart = series(['2026-10-22T07:06:00Z', '2026-10-22T10:58:00Z']);
  const got = series(['2026-10-22T06:00:00Z', '2026-10-22T11:00:00Z']);
  assert.equal(fillBars(chart, got, ms('2026-10-22T07:06:00Z'), ms('2026-10-22T10:58:00Z')), chart);
});

test('an empty answer leaves the series as it was', () => {
  const chart = series(['2026-10-22T20:59:00Z', '2026-10-22T22:00:00Z']);
  assert.equal(fillBars(chart, { ts: [] }, ms('2026-10-22T20:59:00Z'), ms('2026-10-22T22:00:00Z')), chart);
});

// MES March 2027, 1h: the roll is 2026-12-14, the candles before it are the continuous
// series', and the feed opens by sending the contract's own last 300 bars, thin before the roll.
test('the feed does not overwrite the continuous candles before a roll', () => {
  const joint = { ticker: 'MES@CME', until: '2026-12-14T00:00:00Z', offset: 0 };
  const chart = series(['2026-12-11T20:00:00Z', '2026-12-11T21:00:00Z', '2026-12-14T00:00:00Z'], 7000);
  const bar = (ts, closed = true) => ({ ts, o: 1, h: 1, l: 1, c: 1, v: 41, closed });
  const seed = ['2026-12-11T20:00:00Z', '2026-12-11T21:00:00Z', '2026-12-11T22:00:00Z', '2026-12-14T00:00:00Z'].map((t) => bar(t));
  for (const d of seed) if (!beforeJunction(joint, d)) mergeLiveBar(chart, d);
  assert.equal(chart.ts.length, 3, 'no thin bar added before the roll');
  assert.deepEqual(chart.c, [7000, 7001, 1], 'only the contract\'s own bar is updated');
});

test('a forming bar, or a chart with no junction, always takes the feed', () => {
  const joint = { until: '2026-12-16T00:00:00Z' };
  const week = { ts: '2026-12-14T00:00:00Z', closed: false };
  assert.equal(beforeJunction(joint, week), false);
  assert.equal(beforeJunction(joint, { ...week, closed: true }), true);
  assert.equal(beforeJunction(null, { ...week, closed: true }), false);
});
