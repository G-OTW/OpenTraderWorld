import { expect, test } from 'vitest';
import { keepSeries, takeSeries } from './seriesCache.js';

const bars = (stamps) => ({
  ts: stamps,
  o: stamps.map(() => 1),
  h: stamps.map(() => 1),
  l: stamps.map(() => 1),
  c: stamps.map(() => 1),
  v: stamps.map(() => 1),
  provider: 'ibkr'
});

test('a kept series comes back as it was kept', () => {
  const stamps = ['2026-12-21T13:20:00Z', '2026-12-21T13:21:00Z', '2026-12-21T13:22:00Z'];
  keepSeries('k-ordered', bars(stamps), false);
  expect(takeSeries('k-ordered')?.bars.ts).toEqual(stamps);
});

test('a kept series whose time goes backwards is dropped, not drawn again', () => {
  const stamps = ['2026-12-21T13:20:00Z', '2026-12-21T13:21:00Z', '2026-12-21T01:19:00Z', '2026-12-21T01:20:00Z'];
  keepSeries('k-broken', bars(stamps), false);
  expect(takeSeries('k-broken')).toBeNull();
  // Gone for good: the next look finds nothing either.
  expect(takeSeries('k-broken')).toBeNull();
});

test('a repeated stamp is out of order too', () => {
  keepSeries('k-twice', bars(['2026-12-21T13:20:00Z', '2026-12-21T13:20:00Z']), false);
  expect(takeSeries('k-twice')).toBeNull();
});
