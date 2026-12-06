// The historical-data download cards: a job ends `error` or `partial` when it fails (the
// store never writes `failed`), and both must count as a failure and be listed for action.
import { describe, expect, test } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';
import { http, HttpResponse } from 'msw';
import { server } from '../../../../mocks/node.js';
import HistdataWidget from './HistdataWidget.svelte';

const job = (id, status, extra = {}) => ({
  id,
  status,
  provider: 'binance',
  ticker: `T${id}`,
  timeframe: '1h',
  created_at: `2026-03-1${id}T00:00:00Z`,
  ...extra
});

const answer = (jobs) => server.use(http.get('*/api/histdata/jobs', () => HttpResponse.json({ jobs })));
const card = (variant) => ({ item: { config: { variant } }, editing: false });

const JOBS = [
  job(1, 'error', { error: 'symbol unknown' }),
  job(2, 'partial', { error: 'rate limited' }),
  job(3, 'done'),
  job(4, 'queued'),
  job(5, 'running')
];

describe('historical-data download cards', () => {
  test('the queue counts error and partial jobs as failed', async () => {
    answer(JOBS);
    render(HistdataWidget, card('queue'));
    const failedRow = (await screen.findByText('Failed')).closest('li');
    expect(within(failedRow).getByText('2')).toBeTruthy();
    expect(within(screen.getByText('Queued').closest('li')).getByText('1')).toBeTruthy();
    expect(within(screen.getByText('Running').closest('li')).getByText('1')).toBeTruthy();
  });

  test('the failures card lists the error and the partial job with their reason', async () => {
    answer(JOBS);
    render(HistdataWidget, card('failures'));
    expect(await screen.findByText('symbol unknown')).toBeTruthy();
    expect(screen.getByText('rate limited')).toBeTruthy();
    expect(screen.queryByText(/T3/)).toBeNull();
  });
});
