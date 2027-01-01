// The universe library page: what each instrument still needs, adding and removing
// instruments, the downloads with their errors, and the poll that follows them.
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { http, HttpResponse } from 'msw';
import { server } from '../../../mocks/node.js';
import { labApi } from '$lib/modules/lab/api.js';
import { connectorsApi } from '$lib/connectors/api.js';
import { histvizApi } from '$lib/modules/histviz/api.js';
import Page from './+page.svelte';

vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/lab/universes') } }));

// The dialog fades out through the Web Animations API, which jsdom lacks.
beforeAll(() => {
  Element.prototype.animate ??= () => {
    const animation = { cancel() {}, finish() {}, onfinish: null, currentTime: 0 };
    setTimeout(() => animation.onfinish?.());
    return animation;
  };
});

const item = (ticker, state = 'ready', more = {}) => ({
  id: `i-${ticker}`,
  connector_id: 'c1',
  provider: 'binance',
  asset_type: 'crypto',
  ticker,
  timeframe: '1d',
  dataset_id: state === 'ready' ? `d-${ticker}` : null,
  bar_count: state === 'ready' ? 1200 : 0,
  range_from: '2025-01-01T00:00:00Z',
  range_to: '2026-01-01T00:00:00Z',
  state,
  ...more
});
const body = (ticker, timeframe = '1d') => ({ connector_id: 'c1', provider: 'binance', asset_type: 'crypto', ticker, timeframe });

let stored, save, user;
beforeEach(() => {
  vi.restoreAllMocks();
  vi.useFakeTimers({ shouldAdvanceTime: true });
  user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  server.use(
    http.get('*/api/settings/modules', () => HttpResponse.json({ installed: ['lab', 'histdata', 'histviz', 'editor'] })),
    http.get('*/api/demo', () => HttpResponse.json({ demo: false }))
  );
  stored = { id: 'u1', name: 'Majors', description: '', date_from: '2025-01-01T00:00:00Z', date_until: null, ready: true, items: [item('BTCUSDT'), item('ETHUSDT')] };
  vi.spyOn(labApi, 'universes').mockImplementation(async () => [stored]);
  vi.spyOn(labApi, 'universe').mockImplementation(async () => stored);
  save = vi.spyOn(labApi, 'saveUniverse').mockImplementation(async (_, patch) => {
    if (patch.items) stored = { ...stored, items: patch.items.map((it) => stored.items.find((x) => x.ticker === it.ticker && x.timeframe === it.timeframe) ?? item(it.ticker, 'to_download', { ...it, id: `i-${it.ticker}-${it.timeframe}` })) };
    return stored;
  });
  vi.spyOn(connectorsApi, 'list').mockResolvedValue([
    { id: 'c1', name: 'Binance', label: 'Binance', provider: 'binance', enabled: true, configured: true, ready: true, modules: ['histdata'], asset_types: ['crypto'], timeframes: ['1h', '1d'] }
  ]);
  vi.spyOn(histvizApi, 'datasets').mockResolvedValue([{ id: 'd9', provider: 'binance', asset_type: 'crypto', ticker: 'SOLUSDT', timeframe: '1d', bar_count: 900 }]);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const row = async (ticker) => (await screen.findByText(ticker, { selector: '.tk' })).closest('li');

test('each row says what its instrument still needs', async () => {
  stored.items = [
    item('BTCUSDT'),
    item('ETHUSDT', 'to_download'),
    item('SOLUSDT', 'downloading', { progress: { done: 3, total: 10 } }),
    item('XRPUSDT', 'error', { error: 'binance: unknown symbol' })
  ];
  render(Page);
  expect(within(await row('BTCUSDT')).getByText('ready')).toBeInTheDocument();
  expect(within(await row('BTCUSDT')).getByText('1,200')).toBeInTheDocument();
  expect(within(await row('ETHUSDT')).getByText('to download')).toBeInTheDocument();
  expect(within(await row('SOLUSDT')).getByText('3/10')).toBeInTheDocument();
  expect(within(await row('XRPUSDT')).getByText('download failed')).toBeInTheDocument();
  expect(within(await row('XRPUSDT')).getByText('binance: unknown symbol')).toBeInTheDocument();
});

test('removes, then reorders, sending the whole list', async () => {
  stored.items = [item('BTCUSDT'), item('ETHUSDT'), item('SOLUSDT')];
  render(Page);
  await user.click(within(await row('ETHUSDT')).getByRole('button', { name: 'Remove' }));
  expect(save).toHaveBeenLastCalledWith('u1', { items: [body('BTCUSDT'), body('SOLUSDT')] });
  await waitFor(() => expect(screen.queryByText('ETHUSDT', { selector: '.tk' })).toBeNull());
  await user.click(within(await row('SOLUSDT')).getByRole('button', { name: 'Move up' }));
  expect(save).toHaveBeenLastCalledWith('u1', { items: [body('SOLUSDT'), body('BTCUSDT')] });
});

test('a refused change keeps the list and says why', async () => {
  save.mockRejectedValue(new Error('universe is in use'));
  render(Page);
  await user.click(within(await row('ETHUSDT')).getByRole('button', { name: 'Remove' }));
  expect(await screen.findByText(/universe is in use/)).toBeInTheDocument();
  expect(await row('ETHUSDT')).toBeInTheDocument();
});

test('adds a picked instrument at each ticked timeframe, after the ones it has', async () => {
  render(Page);
  await row('BTCUSDT');
  await user.click(screen.getByRole('button', { name: 'Add instruments' }));
  const dialog = await screen.findByRole('dialog');
  await user.click(await within(dialog).findByRole('button', { name: /^Stored/ }));
  await user.click(await within(dialog).findByText('SOLUSDT'));
  const tfs = await within(dialog).findByRole('group', { name: 'Timeframes' });
  expect(within(tfs).getByRole('button', { name: '1d' })).toHaveAttribute('aria-pressed', 'true');
  await user.click(within(tfs).getByRole('button', { name: '1h' }));
  await user.click(within(dialog).getByRole('button', { name: 'Add 2' }));
  expect(save).toHaveBeenLastCalledWith('u1', { items: [body('BTCUSDT'), body('ETHUSDT'), body('SOLUSDT', '1h'), body('SOLUSDT')] });
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(screen.getAllByText('SOLUSDT', { selector: '.tk' })).toHaveLength(2);
});

test('downloads what is missing and follows it until it is stored', async () => {
  stored.items = [item('BTCUSDT'), item('ETHUSDT', 'to_download'), item('XRPUSDT', 'error', { error: 'timed out' })];
  const prepare = vi.spyOn(labApi, 'prepareUniverse').mockImplementation(async () => {
    stored = { ...stored, items: [item('BTCUSDT'), item('ETHUSDT', 'downloading'), item('XRPUSDT', 'error', { error: 'timed out' })] };
    return { ...stored, queued: 1, errors: [{ item_id: 'i-XRPUSDT', name: 'XRPUSDT 1d (binance)', error: 'no connector' }] };
  });
  render(Page);
  await user.click(await screen.findByRole('button', { name: 'Download 2' }));
  expect(prepare).toHaveBeenCalledWith('u1');
  expect(await screen.findByText(/XRPUSDT 1d \(binance\): no connector/)).toBeInTheDocument();
  expect(within(await row('ETHUSDT')).getByText('downloading')).toBeInTheDocument();

  stored = { ...stored, items: [item('BTCUSDT'), item('ETHUSDT')] };
  await vi.advanceTimersByTimeAsync(2600);
  expect(within(await row('ETHUSDT')).getByText('ready')).toBeInTheDocument();
  const reads = labApi.universe.mock.calls.length;
  await vi.advanceTimersByTimeAsync(6000);
  expect(labApi.universe.mock.calls.length).toBe(reads);
});
