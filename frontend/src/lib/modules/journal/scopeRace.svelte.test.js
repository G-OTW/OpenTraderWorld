// A page of the journal shows the scope that is picked. The request for the scope left behind
// (every category, the slowest) may answer last: that answer must not land on the page.
import { beforeEach, expect, test, vi } from 'vitest';
import { render, waitFor } from '@testing-library/svelte';
import { journalApi } from './api.js';
import { breakdown } from '../../../mocks/fixtures.js';

vi.hoisted(() => {
  globalThis.matchMedia ??= () => ({ matches: false, addEventListener() {}, removeEventListener() {} });
});

import Breakdown from './Breakdown.svelte';
import Analytics from './Analytics.svelte';
import Trades from './Trades.svelte';

// The side panels of these pages fetch on their own: left unanswered, they are not the subject.
beforeEach(() => vi.stubGlobal('fetch', () => new Promise(() => {})));

const settle = () => new Promise((r) => setTimeout(r, 20));

/** Hold every answer of `method`; `answer(category, value)` releases it. */
function held(method) {
  const asked = [];
  vi.spyOn(journalApi, method).mockImplementation(
    (f) => new Promise((resolve) => asked.push({ category: f.category_id ?? null, resolve }))
  );
  return { asked, answer: (category, value) => asked.filter((a) => a.category === category).forEach((a) => a.resolve(value)) };
}

const trade = (ticker) => ({
  id: ticker, ticker, category_id: 'c1', side: 'long', asset_class: 'stock', currency: 'USD', status: 'closed',
  entry_at: '2026-01-02T10:00:00Z', exit_at: '2026-01-03T10:00:00Z', created_at: '2026-01-02T10:00:00Z',
  entry_price: 1, exit_price: 2, quantity: 1, fees: 0, leverage: 1, multiplier: 1, net_pnl: 1, gross_pnl: 1,
  entries: [], exits: [], brackets: [], images: [], fields: {}, tags: [], advanced: false
});

const PAGES = {
  Breakdown: [Breakdown, 'breakdown', (n) => ({ ...breakdown(), equity_curve: [], best_trade: n }), (n) => `$${n}.00`],
  Trades: [Trades, 'listTrades', (n) => [trade(`TICK${n}`)], (n) => `TICK${n}`]
};

for (const [name, [Page, method, value, text]] of Object.entries(PAGES)) {
  test(`${name}: the late answer of the previous category is dropped`, async () => {
    const api = held(method);
    const { container, rerender } = render(Page, { categoryId: '' });
    await settle();
    await rerender({ categoryId: 'c1' });
    await settle();
    api.answer('c1', value(111));
    await waitFor(() => expect(container).toHaveTextContent(text(111)));
    api.answer(null, value(999));
    await settle();
    expect(container).toHaveTextContent(text(111));
    expect(container).not.toHaveTextContent(text(999));
  });
}

test('a page opened on a category never asks for all of them', async () => {
  for (const [Page, method] of [[Breakdown, 'breakdown'], [Analytics, 'analytics'], [Trades, 'listTrades']]) {
    const api = held(method);
    const { unmount } = render(Page, { categoryId: 'c1' });
    await settle();
    expect(api.asked.map((a) => a.category), method).toEqual(['c1']);
    unmount();
  }
});

test('Analytics: the late answer of the previous category is dropped', async () => {
  const api = held('analytics');
  const { container, rerender } = render(Analytics, { categoryId: '' });
  await settle();
  await rerender({ categoryId: 'c1' });
  await settle();
  api.answer('c1', { closed_count: 0 }); // an empty category: the empty state
  await waitFor(() => expect(container.querySelector('.ui-empty')).not.toBeNull());
  api.answer(null, null); // would blank the page
  await settle();
  expect(container.querySelector('.ui-empty')).not.toBeNull();
});
