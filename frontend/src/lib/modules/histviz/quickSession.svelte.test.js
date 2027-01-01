import { describe, expect, it } from 'vitest';
import { clickInstant, makeFill } from './quicktest.js';
import { createQuickSession } from './quickSession.svelte.js';

const at = (hm) => Date.parse(`2026-12-14T${hm}:00Z`);
const aapl = { ticker: 'AAPL', provider: 'ibkr' };
const KEY = 'ibkr|equity|AAPL';
/** Bars from 14:00 to 16:00, the low `dip` under 100. */
const feed = (timeframe, mins, dip, key = KEY) => {
  const ms = [];
  for (let t = at('14:00'); t <= at('16:00'); t += mins * 60_000) ms.push(t);
  return { key, timeframe, last: 110, bars: { ms, h: ms.map(() => 112), l: ms.map(() => 100 - dip) } };
};
/** A long at 14:20 on the 5m, closed by a click on the hourly candle starting at `from`. */
const roundTrip = (from = '15:00') => {
  const entry = makeFill('long', at('14:20'), 100);
  const x = clickInstant([entry], at(from), at(from) + 3_600_000);
  return [entry, makeFill('short', x, 105)];
};

describe('quick backtest session', () => {
  it('counts a trade once, opened on one pane and closed on another', () => {
    const s = createQuickSession();
    s.publish('p1', feed('5m', 5, 2));
    s.publish('p2', feed('1h', 60, 4));
    s.set(aapl, KEY, roundTrip());
    const { trades, opens } = s.results(['p1', 'p2']);
    expect(trades).toHaveLength(1);
    expect(opens).toHaveLength(0);
    expect(trades[0]).toMatchObject({ dir: 1, pnl: 5, symbol: 'AAPL', r: 2.5 }); // R from the 5m
  });

  it('counts an open position once', () => {
    const s = createQuickSession();
    s.publish('p1', feed('5m', 5, 2));
    s.publish('p2', feed('1h', 60, 4));
    s.set(aapl, KEY, [makeFill('long', at('14:20'), 100)]);
    expect(s.results(['p1', 'p2']).opens).toMatchObject([{ dir: 1, qty: 1, last: 110 }]);
  });

  it('closes on the candle that holds the entry, reverses on an earlier one', () => {
    const s = createQuickSession();
    s.set(aapl, KEY, roundTrip('14:00'));
    expect(s.results([]).trades).toMatchObject([{ dir: 1, pnl: 5 }]);
    s.set(aapl, KEY, roundTrip('13:00'));
    expect(s.results([]).trades).toMatchObject([{ dir: -1, pnl: 5 }]);
  });

  it('keeps two providers apart', () => {
    const s = createQuickSession();
    s.set(aapl, KEY, roundTrip());
    s.set({ ticker: 'AAPL', provider: 'alpaca' }, 'alpaca|equity|AAPL', roundTrip());
    expect(s.results([]).trades.map((t) => t.provider).sort()).toEqual(['alpaca', 'ibkr']);
  });

  it('keeps a trade and its R when its pane changes timeframe, symbol or closes', () => {
    const s = createQuickSession();
    s.publish('p1', feed('5m', 5, 2));
    s.set(aapl, KEY, roundTrip());
    s.publish('p1', feed('1h', 60, 4));
    expect(s.results(['p1']).trades[0].r).toBe(2.5);
    s.publish('p1', feed('1h', 60, 4, 'ibkr|future|MNQ'));
    expect(s.results(['p1']).trades[0].r).toBe(2.5);
    expect(s.results([]).trades).toHaveLength(1);
  });

  it('deletes a trade, and clears everything', () => {
    const s = createQuickSession();
    s.set(aapl, KEY, [...roundTrip(), makeFill('long', at('16:00'), 101)]);
    s.removeTrade(s.results([]).trades[0]);
    expect(s.results([])).toMatchObject({ trades: [], opens: [{ avg: 101 }] });
    s.clear();
    expect(s.results([])).toEqual({ trades: [], opens: [] });
  });
});
