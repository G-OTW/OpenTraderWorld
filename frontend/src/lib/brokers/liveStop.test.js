import { describe, expect, it } from 'vitest';
import { assetOf, covers, shownPositions } from './liveStop.js';

describe('live stop', () => {
  const mnq = { native_id: '840', symbol: 'MNQH7', side: 'long', qty: 2 };

  it('names each position once, with the price and point value of its chart', () => {
    const rows = [
      { positions: [mnq], last: 26000.25, pointValue: 2 },
      { positions: [mnq], last: 26000.25, pointValue: 2 },
      { positions: null, last: 5000, pointValue: 50 }
    ];
    expect(shownPositions(rows)).toEqual([{ id: '840', price: 26000.25, point_value: 2 }]);
    expect(shownPositions([{ positions: [mnq], last: null }])).toEqual([{ id: '840', price: null, point_value: null }]);
    expect(shownPositions([{ positions: [{ ...mnq, qty: 0 }] }])).toEqual([]);
  });

  // The server's own cases (`an_asset_is_every_month_of_its_future_and_nothing_alike`): the
  // page and the server must agree on what is blocked.
  it('lists a future by its root, and nothing alike', () => {
    for (const s of ['MNQH7', 'MNQZ26', 'MNQ.20261218@CME', 'MNQ', 'mnqh7']) expect(covers(['MNQ'], [s], 'future')).toBe(true);
    expect(covers(['FDXM'], ['FDXM 20261218 M'], 'future')).toBe(true);
    expect(covers(['btc/usdt'], ['BTCUSDT'], 'crypto')).toBe(true);
    for (const [e, s, c] of [['NQ', 'MNQH7', 'future'], ['MNQ', 'NQH7', 'future'], ['MNQH7', 'MNQM7', 'future'], ['ES', 'ESH7', 'stock'], ['BTC', 'BTCUSDT', 'crypto']])
      expect(covers([e], [s], c)).toBe(false);
    expect(covers([], ['ANY'], 'stock')).toBe(true);
    expect(covers(null, ['ANY'], 'stock')).toBe(true);
  });

  it('offers an asset by the name it is listed under', () => {
    expect(assetOf('MNQH7', 'future')).toBe('MNQ');
    expect(assetOf('6EH7', 'future')).toBe('6E');
    expect(assetOf('AAPL', 'stock')).toBe('AAPL');
  });
});
