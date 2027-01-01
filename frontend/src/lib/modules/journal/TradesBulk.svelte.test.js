// Several trades ticked in the list: what is hidden by a filter is never touched, an edit
// keeps every other field of each trade, and a refusal leaves the rest ticked.
import { beforeAll, beforeEach, expect, test, vi } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { setPref } from '$lib/prefs.svelte.js';
import { journalApi } from './api.js';

vi.hoisted(() => {
  globalThis.matchMedia ??= () => ({ matches: false, addEventListener() {}, removeEventListener() {} });
});

import Trades from './Trades.svelte';

// The dialog fades out through the Web Animations API, which jsdom lacks.
beforeAll(() => {
  Element.prototype.animate ??= () => {
    const animation = { cancel() {}, finish() {}, onfinish: null, currentTime: 0 };
    setTimeout(() => animation.onfinish?.());
    return animation;
  };
});

const trade = (id, over = {}) => ({
  id, ticker: id, category_id: 'c1', strategy_id: 's1', side: 'long', asset_class: 'stock', currency: 'USD',
  entry_at: '2026-01-02T10:00:37Z', exit_at: '2026-01-03T10:00:00Z', entry_price: 1, exit_price: 2, quantity: 1,
  fees: 0.5, net_pnl: 1, entries: [], exits: [], brackets: [], images: [], fields: { note: id }, tags: [],
  advanced: false, ...over
});

let store;
let onchanged;
beforeEach(() => {
  vi.stubGlobal('fetch', () => new Promise(() => {}));
  setPref('otw.journal.trades.filters.v1', {}); // the list restores the last filters
  store = [trade('AAA', { tags: ['t1'] }), trade('BBB'), trade('CCC')];
  onchanged = vi.fn();
  vi.spyOn(journalApi, 'listTrades').mockImplementation(async () => [...store]);
  vi.spyOn(journalApi, 'getTrade').mockImplementation(async (id) => store.find((x) => x.id === id));
  vi.spyOn(journalApi, 'updateTrade').mockResolvedValue({ ok: true });
  vi.spyOn(journalApi, 'deleteTrade').mockImplementation(async (id) => {
    store = store.filter((x) => x.id !== id);
  });
});

async function open() {
  const view = render(Trades, {
    categories: [{ id: 'c1', name: 'Swing' }, { id: 'c2', name: 'Scalp' }],
    strategies: [{ id: 's1', name: 'Breakout' }],
    tags: [{ id: 't1', name: 'Late', kind: 'mistake' }, { id: 't2', name: 'Plan', kind: 'rule' }],
    onchanged
  });
  await screen.findByText('AAA');
  const bar = () => view.container.querySelector('.bulk');
  return { ...view, bar, user: userEvent.setup(), tick: (id) => screen.getByRole('checkbox', { name: new RegExp(`^${id}`) }) };
}
const all = () => screen.getByRole('checkbox', { name: 'Select all' });
const deletedIds = () => journalApi.deleteTrade.mock.calls.map(([id]) => id);

async function confirmDelete({ user, bar }) {
  await user.click(within(bar()).getByRole('button', { name: 'Delete' }));
  await user.click(within(await screen.findByRole('dialog')).getByRole('button', { name: 'Delete' }));
}

test('deletes the ticked trades and only them', async () => {
  const v = await open();
  expect(v.bar()).toBeNull();
  await v.user.click(v.tick('AAA'));
  await v.user.click(v.tick('CCC'));
  expect(v.bar()).toHaveTextContent('2 selected');
  expect(all().indeterminate).toBe(true);
  await confirmDelete(v);
  await waitFor(() => expect(onchanged).toHaveBeenCalledTimes(1));
  expect(deletedIds()).toEqual(['AAA', 'CCC']);
  expect(v.bar()).toBeNull();
});

test('select all, then a filter: the hidden trades are left alone', async () => {
  const v = await open();
  await v.user.click(all());
  expect(v.bar()).toHaveTextContent('3 selected');
  await v.user.type(screen.getByPlaceholderText('Ticker'), 'bbb');
  expect(v.bar()).toHaveTextContent('1 selected');
  await confirmDelete(v);
  await waitFor(() => expect(onchanged).toHaveBeenCalled());
  expect(deletedIds()).toEqual(['BBB']);
});

test('an edit changes the chosen fields and keeps the others', async () => {
  const v = await open();
  await v.user.click(v.tick('AAA'));
  await v.user.click(v.tick('BBB'));
  await v.user.click(within(v.bar()).getByRole('button', { name: 'Edit' }));
  const dialog = await screen.findByRole('dialog');
  expect(within(dialog).getByRole('button', { name: 'Save' })).toBeDisabled();
  await v.user.click(within(dialog).getByRole('button', { name: /Category/ }));
  await v.user.click(await screen.findByRole('option', { name: 'Scalp' }));
  await v.user.click(within(dialog).getByRole('button', { name: 'Plan' }));
  await v.user.click(within(dialog).getByRole('button', { name: 'Save' }));
  await waitFor(() => expect(onchanged).toHaveBeenCalledTimes(1));
  expect(journalApi.updateTrade.mock.calls).toEqual([
    ['AAA', { ...store[0], category_id: 'c2', tags: ['t1', 't2'] }],
    ['BBB', { ...store[1], category_id: 'c2', tags: ['t2'] }]
  ]);
});

test('a refusal stops there, says how far it went and keeps the rest ticked', async () => {
  const remove = journalApi.deleteTrade.getMockImplementation();
  journalApi.deleteTrade.mockImplementation(async (id) => {
    if (id === 'BBB') throw new Error('nope');
    return remove(id);
  });
  const v = await open();
  await v.user.click(all());
  await confirmDelete(v);
  await waitFor(() => expect(v.bar()).toHaveTextContent('1 of 3 trades done, then: nope'));
  expect(deletedIds()).toEqual(['AAA', 'BBB']);
  expect(v.bar()).toHaveTextContent('2 selected');
  expect(onchanged).not.toHaveBeenCalled();
});

test('one ticked trade opens the full form', async () => {
  const v = await open();
  await v.user.click(v.tick('AAA'));
  await v.user.click(within(v.bar()).getByRole('button', { name: 'Edit' }));
  expect(await screen.findByRole('dialog', { name: 'Edit trade' })).toBeInTheDocument();
});
