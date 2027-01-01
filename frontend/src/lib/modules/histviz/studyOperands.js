/** The dictionary between the two indicator catalogs.
 *
 *  The chart draws studies with several outputs (one Ichimoku: Tenkan, Kijun, the spans); the
 *  engine (alerts, backtests, scanner, robots) reads single series by id (`ichimoku_kijun`).
 *  Each row ties one engine id to the chart output that draws it:
 *
 *    [id, type, output, fields, fixed, consts]
 *
 *  - `output`: the index of the output in the study's `compute`, or its name when the index
 *    moves with the settings;
 *  - `fields`: chart param → operand field, the settings both sides read;
 *  - `fixed`: chart param → value, the settings the engine does not read. The output is the
 *    engine's series only while the study holds these values;
 *  - `consts`: operand field → value, an engine setting this output always stands for.
 *
 *  A param in neither does not move that output. An output with no row has no engine series
 *  (a line that reads later bars, a marker, a mirror). The first row an operand agrees with is
 *  the study a strategy's operand is drawn with. */
import { defaultParams } from './indicators.js';

const period = { period: 'period' };
const band = { period: 'period', mult: 'mult' };
const pair = { fast: 'fast', slow: 'slow' };
const macd = { ...pair, signal: 'signal_period' };
const stoch = { k: 'period', d: 'signal_period' };
const stochRsi = { period: 'period', stoch: 'slow', ksmooth: 'fast' };

const ANCHORS = ['day', 'week', 'month'];
const LEVELS = ['p', 'r1', 'r2', 'r3', 's1', 's2', 's3'];

export const ROWS = [
  // Moving averages
  ...['sma', 'ema', 'dema', 'tema', 'wma', 'hma', 'vwap', 'rma', 'lsma', 'mcginley'].map((id) => [id, id, 0, period]),
  ['kama', 'kama', 0, { period: 'period', ...pair }],
  ['alma', 'alma', 0, period, { offset: 0.85, sigma: 6 }],
  ['t3', 't3', 0, { period: 'period', factor: 'mult' }],
  ['alligator_jaw', 'alligator', 0, { jaw: 'period' }],
  ['alligator_teeth', 'alligator', 1, { teeth: 'period' }],
  ['alligator_lips', 'alligator', 2, { lips: 'period' }],
  // Bands and channels
  ['bb_upper', 'bollinger', 0, band],
  ['bb_mid', 'bollinger', 1, period],
  ['bb_lower', 'bollinger', 2, band],
  ['keltner_upper', 'keltner', 0, band],
  ['keltner_lower', 'keltner', 2, band],
  ['donchian_upper', 'donchian', 0, period],
  ['donchian_mid', 'donchian', 1, period],
  ['donchian_lower', 'donchian', 2, period],
  ['linreg_upper', 'linreg', 0, band],
  ['lsma', 'linreg', 1, period],
  ['linreg_lower', 'linreg', 2, band],
  ['envelope_upper', 'envelope', 0, { period: 'period', pct: 'mult' }],
  ['sma', 'envelope', 1, period],
  ['envelope_lower', 'envelope', 2, { period: 'period', pct: 'mult' }],
  ['rangefilter_upper', 'rangefilter', 0, band],
  ['rangefilter', 'rangefilter', 1, band],
  ['rangefilter_lower', 'rangefilter', 2, band],
  ['darvas_top', 'darvas', 0, period],
  ['darvas_bottom', 'darvas', 1, period],
  ['turtle_high', 'turtle', 0, { entry: 'period' }],
  ['turtle_low', 'turtle', 1, { entry: 'period' }],
  ['turtle_exit_long', 'turtle', 2, { exit: 'period' }],
  ['turtle_exit_short', 'turtle', 3, { exit: 'period' }],
  // Ichimoku: the lagging line is the close of a later bar, so it has no row.
  ['ichimoku_tenkan', 'ichimoku', 0, { conv: 'period' }],
  ['ichimoku_kijun', 'ichimoku', 1, { base: 'period' }],
  ['ichimoku_span_a', 'ichimoku', 3, { conv: 'fast', base: 'slow' }, { disp: 26 }],
  ['ichimoku_span_b', 'ichimoku', 4, { spanb: 'period' }, { disp: 26 }],
  // Session levels: the anchor is part of the id. Without bands the VWAP is the only output.
  ...ANCHORS.flatMap((a, i) => [
    [`vwap_${a}`, 'svwap', 'VWAP', {}, { anchor: i + 1 }],
    [`vwap_${a}_upper`, 'svwap', 'VWAP up', { mult: 'mult' }, { anchor: i + 1 }],
    [`vwap_${a}_lower`, 'svwap', 'VWAP low', { mult: 'mult' }, { anchor: i + 1 }],
    ...LEVELS.map((lv, j) => [`pivot_${a}_${lv}`, 'pivots', j, {}, { kind: 1, anchor: i + 1 }])
  ]),
  // Stops and trend followers
  ['supertrend', 'supertrend', 0, band],
  // No row for the Parabolic SAR: the chart's and the engine's do not turn on the same bars.
  ['chandelier_long', 'chandelier', 0, band],
  ['chandelier_short', 'chandelier', 1, band],
  ['utbot_stop', 'utbot', 0, { key: 'mult', period: 'period' }],
  // One line, drawn in two colours.
  ['halftrend', 'halftrend', 0, { amp: 'period' }],
  ['halftrend', 'halftrend', 1, { amp: 'period' }],
  ['ssl_up', 'ssl', 0, period],
  ['ssl_down', 'ssl', 1, period],
  // Momentum
  ['rsi', 'rsi', 0, period],
  ['macd', 'macd', 1, pair],
  ['macd_signal', 'macd', 2, macd],
  ['macd_hist', 'macd', 0, macd],
  // The engine's %K is smoothed: over 1 bar it is the chart's raw %K, over more its %D. The
  // engine's %D smooths a second time, which the chart does not draw.
  ['stoch_k', 'stochastic', 0, { k: 'period' }, {}, { signal_period: 1 }],
  ['stoch_k', 'stochastic', 1, stoch],
  ['stochrsi_k', 'stochrsi', 0, stochRsi],
  ['stochrsi_d', 'stochrsi', 1, { ...stochRsi, dsmooth: 'signal_period' }],
  ['adx', 'adx', 0, period],
  ['di_plus', 'dmi', 0, period],
  ['di_minus', 'dmi', 1, period],
  ['aroon_up', 'aroon', 0, period],
  ['aroon_down', 'aroon', 1, period],
  ['ao', 'ao', 0, pair],
  ['accelerator', 'accelerator', 0, pair],
  ['uo', 'uo', 0, { fast: 'fast', mid: 'period', slow: 'slow' }],
  ['tsi', 'tsi', 0, pair],
  ['tsi_signal', 'tsi', 1, macd],
  ['ppo', 'ppo', 1, pair],
  ['ppo_signal', 'ppo', 2, macd],
  ['ppo_hist', 'ppo', 0, macd],
  ['cmo', 'cmo', 0, period],
  ['roc', 'roc', 0, period],
  ['momentum', 'momentum', 0, period],
  ['willr', 'williamsr', 0, period],
  ['cci', 'cci', 0, period],
  ['fisher', 'fisher', 0, period],
  ['fisher_trigger', 'fisher', 1, period],
  ['vortex_plus', 'vortex', 0, period],
  ['vortex_minus', 'vortex', 1, period],
  ['coppock', 'coppock', 0, { period: 'period', long: 'slow', short: 'fast' }],
  ['kst', 'kst', 0, {}],
  ['kst_signal', 'kst', 1, { signal: 'signal_period' }],
  ['dpo', 'dpo', 0, period],
  ['connors_rsi', 'connorsrsi', 0, { period: 'period', streak: 'fast', rank: 'slow' }],
  ['osc310', 'raschke310', 1, pair],
  ['osc310_slow', 'raschke310', 2, macd],
  ['wavetrend', 'wavetrend', 0, { channel: 'fast', average: 'slow' }],
  ['wavetrend_signal', 'wavetrend', 1, { channel: 'fast', average: 'slow' }],
  ['qqe', 'qqe', 0, { period: 'period', smooth: 'signal_period' }],
  ['qqe_trail', 'qqe', 1, { period: 'period', smooth: 'signal_period', factor: 'mult' }],
  ['squeeze_momentum', 'squeeze', 0, period],
  ['waddah_trend', 'waddah', 0, pair, { sens: 150 }],
  ['waddah_explosion', 'waddah', 1, band],
  ['elder_bull', 'elderray', 0, period],
  ['elder_bear', 'elderray', 1, period],
  ['impulse', 'impulse', 0, { period: 'period', ...macd }],
  ['sequential_setup', 'sequential', 0, {}],
  ['sequential_countdown', 'sequential', 1, {}],
  ['trend_template', 'trendtemplate', 0, {}, { year: 252 }],
  ['mayer', 'mayer', 0, period],
  // Volume
  ['mfi', 'mfi', 0, period],
  ['obv', 'obv', 0, {}],
  ['volume_ma', 'volma', 1, period],
  ['rvol', 'rvol', 0, period],
  ['cmf', 'cmf', 0, period],
  ['adl', 'adl', 0, {}],
  ['chaikin_osc', 'chaikinosc', 0, pair],
  ['force_index', 'forceindex', 0, period],
  // Volatility
  ['atr', 'atr', 0, period],
  ['stddev', 'stddev', 0, period],
  ['bb_percent', 'bbpercent', 0, band],
  ['bb_width', 'bbwidth', 0, band],
  ['chop', 'chop', 0, period],
  ['hv', 'hv', 0, { period: 'period', year: 'slow' }],
  ['vixfix', 'vixfix', 0, period],
  ['vixfix_upper', 'vixfix', 1, { period: 'period', bb: 'slow', mult: 'mult' }],
  ['adr', 'adr', 0, period]
].map(([id, type, output, fields, fixed = {}, consts = {}]) => ({ id, type, output, fields, fixed, consts }));

const eq = (a, b) => Number(a) === Number(b);

/** The rows of study `type`, in catalog order. */
export const rowsOf = (type) => ROWS.filter((r) => r.type === type);

/** Whether `row` is output `i` (named `name`) of its study. */
export const drawsOutput = (row, i, name) => (typeof row.output === 'number' ? row.output === i : row.output === name);

/** Whether a study holding params `p` draws the engine's series for `row`: the settings the
 *  engine does not read are at its values, and none it reads is 0 (the engine's "default"). */
export function expressible(row, p) {
  return Object.entries(row.fixed).every(([k, v]) => eq(p[k], v)) && Object.keys(row.fields).every((k) => Number(p[k]) > 0);
}

/** The operand reading `row` on a study holding params `p`. */
export function operandOf(row, p) {
  const operand = { kind: 'indicator', indicator: row.id, ...row.consts };
  for (const [param, field] of Object.entries(row.fields)) operand[field] = Number(p[param]);
  return operand;
}

/** Whether a study holding params `p` draws operand `o` on `row`. */
export function drawsOperand(row, p, o) {
  return (
    expressible(row, p) &&
    Object.entries(row.fields).every(([param, field]) => eq(p[param], o[field])) &&
    Object.entries(row.consts).every(([field, v]) => eq(o[field], v))
  );
}

/** The study a strategy's operand is drawn with: `{ type, set }`, `set` being the params the
 *  operand decides (a field left at 0 runs at the default, which the chart shares), or null
 *  for an id the chart has no study for. */
export function studyFor(o) {
  const row = ROWS.find((r) => r.id === o?.indicator && Object.entries(r.consts).every(([field, v]) => eq(o[field], v)));
  if (!row) return null;
  const defaults = defaultParams(row.type);
  const set = { ...row.fixed };
  for (const [param, field] of Object.entries(row.fields)) set[param] = Number(o[field]) > 0 ? Number(o[field]) : defaults[param];
  return { type: row.type, set };
}
