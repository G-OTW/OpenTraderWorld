import { describe, expect, it } from 'vitest';
import { estimate, exposure, reached, signature } from './liveStop.js';

describe('live stop', () => {
  const fut = { native_id: 'ES', side: 'long', qty: 2, multiplier: 50, currency: 'USD' };
  const short = { native_id: 'BTC', side: 'short', qty: 0.5, currency: 'USD' };

  it('measures sizes signed, with the point value, at the live mark', () => {
    const e = exposure([fut, short], { ES: 5000, BTC: 60000 }, 'USD');
    expect(e).toEqual({ ES: { q: 2, mult: 50, px: 5000 }, BTC: { q: -0.5, mult: 1, px: 60000 } });
  });

  it('leaves out a position with no mark, no id or another currency', () => {
    const eur = { ...fut, native_id: 'FDAX', currency: 'EUR' };
    expect(exposure([fut, eur, { ...short, native_id: null }], { ES: 5000, FDAX: 18000 }, 'USD')).toEqual({ ES: { q: 2, mult: 50, px: 5000 } });
  });

  it('moves the loss read by what the marks moved since', () => {
    const base = { loss: 100, marks: exposure([fut, short], { ES: 5000, BTC: 60000 }, 'USD') };
    // ES down 2 points: 2 x 50 x 2 = 200 lost. BTC up 100 on a 0.5 short: 50 lost.
    const now = exposure([fut, short], { ES: 4998, BTC: 60100 }, 'USD');
    expect(estimate(base, now)).toBe(350);
  });

  it('counts nothing for a position the read did not hold or held at another size', () => {
    const base = { loss: 100, marks: exposure([fut], { ES: 5000 }, 'USD') };
    const now = exposure([{ ...fut, qty: 3 }, short], { ES: 4990, BTC: 61000 }, 'USD');
    expect(estimate(base, now)).toBe(100);
    expect(signature(base.marks)).not.toBe(signature(now));
  });

  it('is reached at the cap, never at no loss', () => {
    expect(reached(500, '500')).toBe(true);
    expect(reached(499.99, 500)).toBe(false);
    expect(reached(0, 0)).toBe(false);
  });
});
