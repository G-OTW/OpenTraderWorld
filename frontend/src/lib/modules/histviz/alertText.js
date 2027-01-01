// How a chart alert reads in a list: "SMA(9) crosses above SMA(21)", "close crosses 64,000".
// An alert stores two backtest operands (`lhs`, `rhs`), so this is the backtest's own operand
// text, plus the library name for a custom indicator and the metric's words.
import { operandText, metricHasPeriod } from '$lib/modules/backtest/api.js';

export const OP_KEYS = {
  above: 'histviz.alerts.opAbove',
  below: 'histviz.alerts.opBelow',
  crosses: 'histviz.alerts.opCrosses',
  close_above: 'histviz.alerts.opCloseAbove',
  close_below: 'histviz.alerts.opCloseBelow',
  at_time: 'histviz.alerts.opAtTime',
  fires: 'histviz.alerts.opFires'
};

/** One side. `library` = `[{ id, name }]` (indicator rows); `t` = the i18n function. */
export function operandLabel(o, library, t) {
  if (!o) return '';
  if (o.kind === 'custom_indicator') {
    const name = library?.find((r) => r.id === o.id)?.name ?? t('histviz.alerts.indicator');
    return o.plot ? `${name}: ${o.plot}` : name;
  }
  if (o.kind === 'metric') {
    const words = t(`backtest.metric.${o.metric}`);
    return metricHasPeriod(o.metric) ? `${words} (${o.period ?? 0})` : words;
  }
  return operandText(o);
}

/** The whole condition. A script's alert condition reads as itself: "My script: Breakout". */
export function conditionLabel(a, library, t) {
  if (a.op === 'at_time') {
    return t('histviz.alerts.atTimeLabel', { when: a.fire_at ? new Date(a.fire_at).toLocaleString() : '' });
  }
  if (a.op === 'fires') return operandLabel(a.lhs, library, t);
  return `${operandLabel(a.lhs, library, t)} ${t(OP_KEYS[a.op] ?? OP_KEYS.crosses)} ${operandLabel(a.rhs, library, t)}`;
}

/** The message a script's `alertcondition()` sends with a `fires` alert, from its compiled
 *  metadata in `library` (`[{ id, meta }]`); '' when none or not such an alert. */
export function conditionMessage(a, library) {
  if (a?.op !== 'fires' || a.lhs?.kind !== 'custom_indicator') return '';
  const meta = library?.find((r) => r.id === a.lhs.id)?.meta;
  const p = meta?.plots?.find((x) => x.condition && x.title === a.lhs.plot);
  return p?.message ?? '';
}

/** Past its expiry: no longer watched, and arming it needs a later date first. */
export const isExpired = (a, now = Date.now()) => !!a.expires_at && new Date(a.expires_at).getTime() <= now;

/** What an alert's mark on a chart scale says on hover: time alerts show on every instrument,
 *  so the mark names the one it was created on. */
export const alertTitle = (a, library, t) => `${a.ticker}: ${a.name || conditionLabel(a, library, t)}`;
