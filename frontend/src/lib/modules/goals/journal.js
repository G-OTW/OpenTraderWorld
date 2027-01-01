/**
 * Goal metrics fed by the Trading Journal: the statistics on offer, and how one reads on
 * screen. The figures come from the server (`k.current`, `k.reached`, `k.live`), computed by
 * the code behind the journal's breakdown page; nothing is calculated here.
 *
 * The list mirrors `METRICS` in core/otw-core/src/goals_journal.rs (checked by a test).
 */
import { EM_DASH, fmtMoney, fmtNum, fmtPct, fmtSignedMoney, fmtSignedPct } from '$lib/format.js';
import { daysLeft } from './api.js';

const S = 'journal.breakdown.stat.';

/**
 * `unit`: money | pct | ratio | count. `signed`: the figure is a gain or a loss. `cap`: the
 * sensible bound is "at most". `loss`: the figure is negative by nature.
 */
export const JOURNAL_METRICS = [
  { key: 'current_equity', label: S + 'currentEquity', unit: 'money' },
  { key: 'realized_pnl', label: S + 'realizedPnl', unit: 'money', signed: true },
  { key: 'return_pct', label: S + 'return', unit: 'pct', signed: true },
  { key: 'win_rate', label: S + 'winRate', unit: 'pct' },
  { key: 'profit_factor', label: S + 'profitFactor', unit: 'ratio' },
  { key: 'expectancy', label: S + 'expectancy', unit: 'money', signed: true },
  { key: 'sharpe', label: S + 'sharpe', unit: 'ratio' },
  { key: 'sortino', label: 'portfolios.analytics.risk.sortino', unit: 'ratio' },
  { key: 'max_drawdown', label: S + 'maxDrawdown', unit: 'pct', cap: true },
  { key: 'closed_count', label: 'goals.journal.closedTrades', unit: 'count' },
  { key: 'avg_win', label: S + 'avgWin', unit: 'money', signed: true },
  { key: 'avg_loss', label: S + 'avgLoss', unit: 'money', signed: true, loss: true },
  { key: 'best_trade', label: S + 'bestTrade', unit: 'money', signed: true },
  { key: 'worst_trade', label: S + 'worstTrade', unit: 'money', signed: true, loss: true },
  { key: 'total_fees', label: S + 'totalFees', unit: 'money', cap: true },
  { key: 'account_costs', label: S + 'accountCosts', unit: 'money', signed: true, loss: true },
  { key: 'adjusted_pnl', label: S + 'adjustedPnl', unit: 'money', signed: true },
  { key: 'adjusted_equity', label: S + 'adjustedEquity', unit: 'money' },
  { key: 'all_in_costs', label: S + 'allInCosts', unit: 'money', cap: true },
  { key: 'invested_capital', label: S + 'investedCapital', unit: 'money' },
  { key: 'peak_margin', label: S + 'marginDeployed', unit: 'money', cap: true },
  { key: 'return_on_margin', label: S + 'returnOnMargin', unit: 'pct', signed: true }
];

const BY_KEY = new Map(JOURNAL_METRICS.map((m) => [m.key, m]));
export const metricOf = (key) => BY_KEY.get(key) ?? null;

/** True for a KPI the journal fills in. */
export const isJournalKpi = (k) => k?.source?.kind === 'journal';

/** A fresh journal KPI, equity first: "at least" a target still to be typed. */
export function blankJournalKpi({ category_id = null, strategy_id = null, currency = 'USD' } = {}) {
  return {
    target: null,
    points: 1,
    source: { kind: 'journal', metric: 'current_equity', op: 'gte', category_id, strategy_id, currency }
  };
}

/** A figure in the metric's own unit; a gain or a loss carries its sign. */
export function fmtMetric(source, n) {
  if (n === null || n === undefined) return EM_DASH;
  const m = metricOf(source.metric);
  if (m?.unit === 'money') return (m.signed ? fmtSignedMoney : fmtMoney)(n, source.currency);
  if (m?.unit === 'pct') return (m.signed ? fmtSignedPct : fmtPct)(n);
  return fmtNum(n, m?.unit === 'count' ? 0 : 2);
}

/** "Max drawdown: at most 10.00%", in the reader's language (`t` is the `$t` function). */
export function describe(t, source, target) {
  const m = metricOf(source.metric);
  const bound = t(source.op === 'lte' ? 'goals.journal.atMost' : 'goals.journal.atLeast');
  return `${m ? t(m.label) : source.metric}: ${bound.toLowerCase()} ${fmtMetric(source, target)}`;
}

/**
 * True when a name was written by `describe` (the metric, its bound, a figure) and not typed:
 * such a name follows the goal when it is edited, whatever figure it was written with.
 */
export function isAutoName(t, name) {
  return JOURNAL_METRICS.some((m) =>
    ['goals.journal.atLeast', 'goals.journal.atMost'].some((b) => {
      const start = `${t(m.label)}: ${t(b).toLowerCase()} `;
      return name.startsWith(start) && /^[\p{Sc}A-Z\d\s.,'’%+−-]+$/u.test(name.slice(start.length));
    })
  );
}

/**
 * Where a KPI stands, for a row with a bar:
 *   state  reached | progress | missed | kept | broken | no_data | unavailable
 *   fill   0..1, the bar. For a ceiling ("at most") it is the share already used.
 *   tone   '' | 'good' | 'warn' | 'bad'
 */
export function standing(k, deadline = null) {
  const left = daysLeft(deadline);
  const over = left !== null && left < 0;
  const target = Number(k.target);
  const current = Number(k.current) || 0;
  const share = target > 0 ? Math.min(Math.max(current / target, 0), 1) : 0;
  if (isJournalKpi(k)) {
    if (k.live?.state !== 'ok') return { state: k.live?.state ?? 'no_data', fill: 0, tone: '' };
    if (k.source.op === 'lte') {
      if (!k.reached) return { state: 'broken', fill: 1, tone: 'bad' };
      return { state: 'kept', fill: share, tone: share >= 0.8 ? 'warn' : 'good' };
    }
  }
  if (k.reached) return { state: 'reached', fill: 1, tone: 'good' };
  return { state: over ? 'missed' : 'progress', fill: k.live?.progress ?? share, tone: over ? 'bad' : '' };
}
