/** The quick backtest's session: one list of fills per instrument, whatever pane or timeframe
 * was clicked. A pane only posts clicks and lends its bars, so a trade opened on the 1m and
 * closed on the 1h is one trade. Held in memory by the chart page: leaving the quick backtest
 * or the page ends the session. */
import { replayAcross } from './quicktest.js';
import { tfSeconds } from './pane.js';

const NONE = [];

export function createQuickSession() {
  // instrument key -> { symbol, provider, fills }
  let boards = $state.raw({});
  // pane id -> what it shows: { key, timeframe, bars, last, size, mode, contract }
  let feeds = $state.raw({});
  // instrument key -> { [timeframe]: feed }: bars a pane showed before it moved on, so a
  // trade keeps its R once no pane shows that timeframe.
  let kept = $state.raw({});

  const barsEnd = (f) => f.bars?.ms?.at(-1) ?? 0;

  return {
    fills: (key) => boards[key]?.fills ?? NONE,
    feed: (paneId) => feeds[paneId] ?? null,

    set(coords, key, fills) {
      if (!key) return;
      if (fills.length) boards = { ...boards, [key]: { symbol: coords.ticker, provider: coords.provider, fills } };
      else {
        const { [key]: _board, ...boardsLeft } = boards;
        const { [key]: _bars, ...keptLeft } = kept;
        boards = boardsLeft;
        kept = keptLeft;
      }
    },

    /** Delete a closed trade: every fill that built it. */
    removeTrade(trade) {
      const board = boards[trade.instrument];
      if (!board) return;
      const ids = new Set(trade.fillIds);
      this.set({ ticker: board.symbol, provider: board.provider }, trade.instrument, board.fills.filter((f) => !ids.has(f.id)));
    },

    clear() {
      boards = {};
      kept = {};
    },

    /** A pane publishes what it shows, or null when the quick backtest is off. */
    publish(paneId, feed) {
      const was = feeds[paneId];
      if (!was && !feed) return;
      if (was?.bars && boards[was.key] && (was.key !== feed?.key || was.timeframe !== feed?.timeframe))
        kept = { ...kept, [was.key]: { ...kept[was.key], [was.timeframe]: was } };
      feeds = { ...feeds, [paneId]: feed };
    },

    /** Every instrument's trades and open position, each counted once. `shown` lists the panes
     *  on screen: their bars come before the ones a closed pane left behind. */
    results(shown) {
      const trades = [];
      const opens = [];
      for (const [key, { symbol, provider, fills }] of Object.entries(boards)) {
        const here = Object.entries(feeds).filter(([, f]) => f?.key === key && f.bars);
        const live = here.filter(([id]) => shown.includes(id)).map(([, f]) => f);
        const past = [...here.filter(([id]) => !shown.includes(id)).map(([, f]) => f), ...Object.values(kept[key] ?? {})];
        const secs = (f) => tfSeconds(f.timeframe) ?? Infinity;
        const finest = [...live, ...past].sort((a, b) => (secs(a) === secs(b) ? 0 : secs(a) - secs(b)));
        const s = replayAcross(fills, finest.map((f) => ({ bars: f.bars, stepMs: (tfSeconds(f.timeframe) ?? 0) * 1000 })));
        for (const tr of s.trades) trades.push({ ...tr, key: `${key}:${tr.id}`, instrument: key, symbol, provider });
        if (s.open) {
          const latest = (live.length ? live : past).reduce((a, f) => (!a || barsEnd(f) > barsEnd(a) ? f : a), null);
          opens.push({ ...s.open, key, symbol, label: `${symbol} · ${provider}`, last: latest?.last ?? null });
        }
      }
      trades.sort((a, b) => a.closeTs - b.closeTs);
      return { trades, opens };
    }
  };
}
