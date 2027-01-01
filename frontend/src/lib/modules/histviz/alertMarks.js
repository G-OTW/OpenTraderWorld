// Which armed alerts a chart shows on its scales, and where. The rule follows what the value
// depends on:
//   - an instant is the same on every chart: a time alert shows on all of them, whatever the
//     instrument or the timeframe it was created on;
//   - a price level belongs to the instrument, at every timeframe;
//   - an indicator level also depends on the bars the indicator reads, so it only shows at the
//     alert's own timeframe. One in price units sits on the price scale; any other needs its
//     study on the chart, since that study's pane is the only scale it can be read on.
// A moving level (a series against a series), a metric (a percentage of nothing on screen),
// volume (its scale is hidden) and a script's alert condition (`fires`, a state with no level)
// have no value to pin on a scale, so they draw nothing.
import { conditionPlots, pickablePlots } from '../backtest/embed.js';
import { defaultParams, isCustom, isScript } from './indicators.js';
import { ROWS, drawsOperand, drawsOutput, expressible, operandOf, rowsOf } from './studyOperands.js';

/** Built-ins expressed in price, whatever the study list holds. */
const PRICE_UNITS =
  /^(sma|ema|dema|tema|wma|hma|vwap|supertrend|psar|bb_(upper|mid|lower)|keltner_|donchian_|rma|kama|alma|lsma|linreg_|t3|mcginley|envelope_|alligator_|ichimoku_|pivot_|darvas_|turtle_|chandelier_|utbot_stop|halftrend|ssl_|rangefilter)/;

const same = (a, b) => String(a ?? '').toLowerCase() === String(b ?? '').toLowerCase();

/** The visible study that draws operand `o`: same series, same settings, fed by the close. */
function studyOf(o, instances) {
  const shown = instances.filter((i) => i.visible);
  if (o?.kind === 'custom_indicator') {
    return shown.find((i) => (isCustom(i) && i.custom?.id === o.id) || (isScript(i) && i.script?.id === o.id)) ?? null;
  }
  if (o?.kind !== 'indicator') return null;
  const rows = ROWS.filter((r) => r.id === o.indicator);
  return (
    shown.find((i) => {
      const p = { ...defaultParams(i.type), ...i.params };
      if (p.source && p.source !== 'close') return false;
      return rows.some((r) => r.type === i.type && drawsOperand(r, p, o));
    }) ?? null
  );
}

/** The series an alert can watch on study `inst`, one row per output drawn (`outs`, from
 *  `computeAll`): `{ name, data, operand, inputs }`, or `{ name, reason, args }` for one the
 *  server cannot compute as drawn, so an alert never watches another series than the one
 *  clicked: no engine series (`unsupported`), another source than the close (`source`), or
 *  settings the engine does not read (`settings`). `meta` = a script's compiled metadata, `inputs` = its values by script id.
 *  A script's alert conditions follow its plots, flagged `fires` (armed with that op, no
 *  level): `{ name, fires, operand, inputs, message }`, or with a `reason`. */
export function alertSeries(inst, outs, meta = null) {
  const rows = outs ?? [];
  const refuse = (reason) => rows.map((o) => ({ name: o.name, reason }));
  if (isScript(inst)) {
    const id = inst.script?.id;
    if (!id) return refuse('unsaved');
    const plots = new Map(pickablePlots(meta).map((p) => [p.title, p]));
    // An input the script no longer declares would be refused with the whole alert.
    const declared = new Set((meta?.inputs ?? []).map((m) => m.key));
    const inputs = { [id]: Object.fromEntries(Object.entries(inst.script.inputs ?? {}).filter(([k]) => declared.has(k))) };
    const series = rows.map((o) => {
      const p = plots.get(o.name);
      if (!p) return { name: o.name, reason: 'unsupported' };
      if (p.disabled) return { name: o.name, reason: p.reason, args: p.args };
      return { name: o.name, data: o.data, operand: { kind: 'custom_indicator', id, plot: o.name }, inputs };
    });
    const conditions = conditionPlots(meta).map((c) =>
      c.disabled
        ? { name: c.title, fires: true, reason: c.reason, args: c.args }
        : { name: c.title, fires: true, operand: { kind: 'custom_indicator', id, plot: c.title }, inputs, message: c.message }
    );
    return [...series, ...conditions];
  }
  if (isCustom(inst)) {
    const { id, def } = inst.custom ?? {};
    if (!id) return refuse('unsaved');
    // The engine reads the definition's single `output`; the builder may draw several.
    const main = def?.outputs?.length ? def.outputs.indexOf(def.output ?? 0) : 0;
    return rows.map((o, i) =>
      i === main ? { name: o.name, data: o.data, operand: { kind: 'custom_indicator', id }, inputs: {} } : { name: o.name, reason: 'output' }
    );
  }
  const known = rowsOf(inst.type);
  if (!known.length) return refuse('unsupported');
  const p = { ...defaultParams(inst.type), ...inst.params };
  if (p.source && p.source !== 'close') return refuse('source');
  // In dictionary order, main line first; the outputs with no engine series close the list.
  return rows
    .map((o, i) => {
      const drawn = known.filter((r) => drawsOutput(r, i, o.name));
      if (!drawn.length) return { at: known.length, name: o.name, reason: 'unsupported' };
      const row = drawn.find((r) => expressible(r, p));
      if (!row) return { at: known.indexOf(drawn[0]), name: o.name, reason: 'settings' };
      return { at: known.indexOf(row), name: o.name, data: o.data, operand: operandOf(row, p), inputs: {} };
    })
    .sort((a, b) => a.at - b.at)
    .map(({ at, ...s }) => s);
}

/** What chart `coords` draws of `alerts`: `levels` on a Y scale (`study` = the instance whose
 *  scale it reads, null for the price scale) and `times` on the X scale (`at` in ms). */
export function alertMarks(alerts, coords, instances, now = Date.now()) {
  const levels = [];
  const times = [];
  for (const alert of alerts) {
    if (!alert.enabled || (alert.expires_at && Date.parse(alert.expires_at) <= now)) continue;
    if (alert.op === 'at_time') {
      const at = Date.parse(alert.fire_at);
      if (Number.isFinite(at)) times.push({ alert, at });
      continue;
    }
    if (!coords || alert.op === 'fires' || alert.rhs?.kind !== 'const') continue;
    if (!same(alert.provider, coords.provider) || !same(alert.asset_type, coords.asset_type) || !same(alert.ticker, coords.ticker)) continue;
    const value = Number(alert.rhs.value);
    if (!Number.isFinite(value)) continue;
    const o = alert.lhs;
    if (o?.kind === 'price') {
      if (o.field !== 'volume') levels.push({ alert, value, study: null });
      continue;
    }
    if (alert.timeframe !== coords.timeframe) continue;
    if (o?.kind === 'indicator' && PRICE_UNITS.test(o.indicator)) {
      levels.push({ alert, value, study: null });
      continue;
    }
    const study = studyOf(o, instances);
    if (study) levels.push({ alert, value, study });
  }
  return { levels, times };
}
