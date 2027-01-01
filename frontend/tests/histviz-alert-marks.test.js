import { test } from 'node:test';
import assert from 'node:assert/strict';
import { alertMarks, alertSeries } from '../src/lib/modules/histviz/alertMarks.js';

const coords = { provider: 'binance', asset_type: 'crypto', ticker: 'BTCUSDT', timeframe: '1h' };
const alert = (o = {}) => ({
  id: 'a',
  enabled: true,
  provider: 'BINANCE',
  asset_type: 'crypto',
  ticker: 'btcusdt',
  timeframe: '1h',
  op: 'above',
  lhs: { kind: 'price', field: 'close' },
  rhs: { kind: 'const', value: 100 },
  ...o
});
const rsi = { kind: 'indicator', indicator: 'rsi', period: 14 };
const study = (o = {}) => ({ id: 1, type: 'rsi', visible: true, params: { period: 14 }, ...o });

test('a price level shows on its instrument at every timeframe, and nowhere else', () => {
  const m = alertMarks([alert({ timeframe: '1d' })], coords, []);
  assert.equal(m.levels.length, 1);
  assert.equal(m.levels[0].value, 100);
  assert.equal(m.levels[0].study, null);
  assert.equal(alertMarks([alert({ ticker: 'ETHUSDT' })], coords, []).levels.length, 0);
  assert.equal(alertMarks([alert({ provider: 'kraken' })], coords, []).levels.length, 0);
});

test('a time alert shows on every chart, whatever its instrument and timeframe', () => {
  const at = '2030-01-01T10:00:00Z';
  const m = alertMarks([alert({ op: 'at_time', ticker: 'AAPL', timeframe: '1d', fire_at: at })], coords, []);
  assert.deepEqual(m.times.map((x) => x.at), [Date.parse(at)]);
  assert.equal(m.levels.length, 0);
});

test('a paused or expired alert is not on the scales', () => {
  assert.equal(alertMarks([alert({ enabled: false })], coords, []).levels.length, 0);
  assert.equal(alertMarks([alert({ expires_at: '2020-01-01T00:00:00Z' })], coords, []).levels.length, 0);
});

test('an indicator in price units sits on the price scale, at its own timeframe only', () => {
  const lhs = { kind: 'indicator', indicator: 'bb_upper', period: 20, mult: 2 };
  assert.equal(alertMarks([alert({ lhs })], coords, []).levels[0].study, null);
  assert.equal(alertMarks([alert({ lhs, timeframe: '1d' })], coords, []).levels.length, 0);
});

test('an oscillator level needs the same study on the chart, at its own timeframe', () => {
  const s = study();
  assert.equal(alertMarks([alert({ lhs: rsi })], coords, [s]).levels[0].study, s);
  assert.equal(alertMarks([alert({ lhs: rsi })], coords, []).levels.length, 0);
  assert.equal(alertMarks([alert({ lhs: rsi, timeframe: '5m' })], coords, [s]).levels.length, 0);
  assert.equal(alertMarks([alert({ lhs: rsi })], coords, [study({ visible: false })]).levels.length, 0);
  assert.equal(alertMarks([alert({ lhs: rsi })], coords, [study({ params: { period: 21 } })]).levels.length, 0);
  assert.equal(alertMarks([alert({ lhs: rsi })], coords, [study({ params: { period: 14, source: 'hl2' } })]).levels.length, 0);
});

test('operand fields map onto the study params', () => {
  const s = { id: 2, type: 'stochastic', visible: true, params: { k: 14, d: 3 } };
  const lhs = { kind: 'indicator', indicator: 'stoch_k', period: 14, signal_period: 3 };
  assert.equal(alertMarks([alert({ lhs })], coords, [s]).levels[0].study, s);
  const m = { id: 3, type: 'macd', visible: true, params: { fast: 12, slow: 26, signal: 5 } };
  const line = { kind: 'indicator', indicator: 'macd', fast: 12, slow: 26 };
  assert.equal(alertMarks([alert({ lhs: line })], coords, [m]).levels[0].study, m);
  const signal = { ...line, indicator: 'macd_signal', signal_period: 9 };
  assert.equal(alertMarks([alert({ lhs: signal })], coords, [m]).levels.length, 0);
});

test('a library indicator reads the study drawn from its row', () => {
  const s = { id: 4, type: 'script', visible: true, pane: 'pane', script: { id: 'row' } };
  const lhs = { kind: 'custom_indicator', id: 'row', plot: 'x' };
  assert.equal(alertMarks([alert({ lhs })], coords, [s]).levels[0].study, s);
  assert.equal(alertMarks([alert({ lhs: { ...lhs, id: 'other' } })], coords, [s]).levels.length, 0);
});

test('nothing fixed to read on a scale, nothing drawn', () => {
  const none = (o) => assert.equal(alertMarks([alert(o)], coords, []).levels.length, 0);
  none({ rhs: { kind: 'indicator', indicator: 'sma', period: 20 } });
  none({ lhs: { kind: 'metric', metric: 'change_pct', period: 5 } });
  none({ lhs: { kind: 'price', field: 'volume' } });
});

// ── What an indicator pane's `+` and right click can watch ──
const outs = (...names) => names.map((name, i) => ({ name, data: [null, i] }));

test('every built-in pane study gives operands that mark back onto it', () => {
  const cases = [
    ['rsi', { period: 9 }, ['RSI'], ['rsi']],
    ['macd', { fast: 5, slow: 20, signal: 4 }, ['Hist', 'MACD', 'Signal'], ['macd', 'macd_signal', 'macd_hist']],
    // Both lines are the engine's %K: the raw one smoothed over 1 bar, the %D over `d`.
    ['stochastic', { k: 10, d: 4 }, ['%K', '%D'], ['stoch_k', 'stoch_k']],
    ['williamsr', { period: 9 }, ['%R'], ['willr']],
    ['obv', {}, ['OBV'], ['obv']]
  ];
  for (const [type, params, names, ids] of cases) {
    const s = study({ type, params });
    const rows = alertSeries(s, outs(...names));
    assert.deepEqual(rows.map((r) => r.operand.indicator), ids);
    for (const r of rows) assert.equal(alertMarks([alert({ lhs: r.operand })], coords, [s]).levels[0]?.study, s);
  }
  const [, signal, hist] = alertSeries(study({ type: 'macd', params: { fast: 5, slow: 20, signal: 4 } }), outs('Hist', 'MACD', 'Signal'));
  assert.deepEqual(signal.operand, { kind: 'indicator', indicator: 'macd_signal', fast: 5, slow: 20, signal_period: 4 });
  assert.equal(hist.name, 'Hist');
});

test('a study the server would compute differently is refused with a reason', () => {
  assert.equal(alertSeries(study({ params: { period: 14, source: 'hlc3' } }), outs('RSI'))[0].reason, 'source');
  assert.equal(alertSeries(study({ type: 'trix', params: {} }), outs('TRIX'))[0].reason, 'unsupported');
  assert.equal(alertSeries(study({ type: 'custom', custom: { id: null, def: {} } }), outs('mine'))[0].reason, 'unsaved');
});

test('a custom indicator is watched on the output the engine reads', () => {
  const s = study({ type: 'custom', custom: { id: 'row', def: { output: 4, outputs: [4, 2] } } });
  const rows = alertSeries(s, outs('mine 1', 'mine 2'));
  assert.deepEqual(rows[0].operand, { kind: 'custom_indicator', id: 'row' });
  assert.equal(rows[1].reason, 'output');
});

test('a script is watched per plot, with the inputs the chart runs it with', () => {
  const s = study({ type: 'script', pane: 'pane', script: { id: 'row', inputs: { len: 7, gone: 1 } } });
  const meta = {
    inputs: [{ key: 'len' }],
    plots: [{ title: 'ok', causal: true }, { title: 'ahead', causal: false }, { title: 'twin', causal: true }, { title: 'twin', causal: true }]
  };
  const rows = alertSeries(s, outs('ok', 'ahead', 'twin'), meta);
  assert.deepEqual(rows[0].operand, { kind: 'custom_indicator', id: 'row', plot: 'ok' });
  assert.deepEqual(rows[0].inputs, { row: { len: 7 } });
  assert.deepEqual(rows.slice(1).map((r) => r.reason), ['noncausal', 'duplicate']);
});

test('a script alert condition pins nothing on a scale', () => {
  const s = study({ type: 'script', pane: 'pane', script: { id: 'row', inputs: {} } });
  const a = alert({ op: 'fires', lhs: { kind: 'custom_indicator', id: 'row', plot: 'Up' }, rhs: { kind: 'const', value: 0 } });
  const m = alertMarks([a], coords, [s]);
  assert.equal(m.levels.length, 0);
  assert.equal(m.times.length, 0);
});

test('a script offers its alert conditions after its plots, armed with fires', () => {
  const s = study({ type: 'script', pane: 'overlay', script: { id: 'row', inputs: { len: 7 } } });
  const meta = {
    inputs: [{ key: 'len' }],
    plots: [
      { title: 'ok', causal: true },
      { title: 'Up', causal: true, condition: true, message: 'went up' },
      { title: 'alert #1', causal: true, condition: true, freq: 'once_per_bar' },
      { title: 'Late', causal: false, condition: true, message: '' }
    ]
  };
  const rows = alertSeries(s, outs('ok'), meta);
  assert.deepEqual(rows.map((r) => [r.name, !!r.fires]), [['ok', false], ['Up', true], ['alert #1', true], ['Late', true]]);
  assert.deepEqual(rows[1].operand, { kind: 'custom_indicator', id: 'row', plot: 'Up' });
  assert.deepEqual(rows[1].inputs, { row: { len: 7 } });
  assert.equal(rows[1].message, 'went up');
  assert.equal(rows[1].data, undefined);
  assert.equal(rows[3].reason, 'noncausal');
  // An overlay script on the price pane: no plot row drawn there, the conditions alone.
  assert.deepEqual(alertSeries(s, [], meta).filter((r) => r.fires).map((r) => r.name), ['Up', 'alert #1', 'Late']);
  // An unsaved script has nothing the server can read.
  assert.deepEqual(alertSeries(study({ type: 'script', script: {} }), [], meta), []);
});
