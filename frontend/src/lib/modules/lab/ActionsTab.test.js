// Launching an action: the values sent, the error under the right field, a universe run, and
// the download of what the run needs first.
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { labApi } from './api.js';
import { studyDatasets } from './logic.js';
import ActionsTab from './ActionsTab.svelte';

const actions = [
  {
    id: 'risk',
    family: 'risk',
    arity: 'one',
    label: 'Risk check',
    params: [
      { key: 'window', type: 'integer', label: 'Window', required: true, default: 20 },
      { key: 'level', type: 'number', label: 'Level (%)', default: 95 },
      { key: 'method', type: 'enum', label: 'Method', required: true, default: 'hist', options: ['hist', 'normal'] },
      { key: 'draws', type: 'integer', label: 'Draws', required: true, when: { key: 'method', in: ['normal'] } },
      { key: 'log', type: 'bool', label: 'Log returns' }
    ]
  }
];
const item = (ticker, state = 'ready') => ({ id: `i-${ticker}`, provider: 'binance', asset_type: 'crypto', ticker, timeframe: '1d', dataset_id: state === 'ready' ? `d-${ticker}` : null, state });
const universe = (id, name, items) => ({ id, name, items, ready: items.every((i) => i.state === 'ready') });

let user, run;
beforeEach(() => {
  vi.restoreAllMocks();
  vi.useFakeTimers({ shouldAdvanceTime: true });
  user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  vi.spyOn(labApi, 'sandboxStatus').mockResolvedValue({ available: true, packages: [] });
  run = vi.spyOn(labApi, 'run').mockResolvedValue({ id: 'r1', status: 'done' });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

async function open(universes, props = {}) {
  const study = { id: 's1', universe_ids: ['u1'] };
  const spies = { onran: vi.fn(), onopen: vi.fn(), onstudychanged: vi.fn() };
  render(ActionsTab, { study, actions, universes, datasets: studyDatasets(universes, study.universe_ids), ...spies, ...props });
  await user.click(screen.getByRole('button', { name: /^Risk check/ }));
  return spies;
}
const runButton = () => screen.getByRole('button', { name: /^Run/ });

test('sends the typed values, without the hidden param', async () => {
  const spies = await open([universe('u1', 'Majors', [item('BTC'), item('ETH')])]);
  expect(runButton()).toBeDisabled();
  await user.click(screen.getByRole('radio', { name: /ETH/ }));
  const win = screen.getByRole('spinbutton', { name: /Window/ });
  await user.clear(win);
  await user.type(win, '50');
  await user.click(screen.getByRole('checkbox', { name: 'Log returns' }));
  expect(screen.queryByRole('spinbutton', { name: /Draws/ })).toBeNull();
  await user.click(runButton());
  await waitFor(() => expect(spies.onopen).toHaveBeenCalledWith('r1'));
  expect(run).toHaveBeenCalledExactlyOnceWith('s1', 'risk', ['d-ETH'], { window: 50, level: 95, method: 'hist', log: true });
  expect(spies.onran).toHaveBeenCalledWith({ id: 'r1', status: 'done' });
});

test('a bad value is refused under its own field and nothing is sent', async () => {
  await open([universe('u1', 'Majors', [item('BTC')])]);
  const win = screen.getByRole('spinbutton', { name: /Window/ });
  await user.clear(win);
  await user.click(runButton());
  expect(await within(win.closest('label')).findByRole('alert')).toHaveTextContent('Required.');
  expect(win).toHaveAttribute('aria-invalid', 'true');
  await user.type(win, '1.5');
  await user.click(runButton());
  await waitFor(() => expect(within(win.closest('label')).getByRole('alert')).toHaveTextContent('A whole number, 0 or more.'));
  expect(screen.getAllByRole('alert')).toHaveLength(1);
  expect(run).not.toHaveBeenCalled();

  await user.clear(win);
  await user.type(win, '15');
  await user.click(runButton());
  await waitFor(() => expect(run).toHaveBeenCalledOnce());
  expect(screen.queryByRole('alert')).toBeNull();
});

test("the server's refusal shows and the form can run again", async () => {
  run.mockRejectedValueOnce(new Error('window is longer than the data'));
  const spies = await open([universe('u1', 'Majors', [item('BTC')])]);
  await user.click(runButton());
  expect(await screen.findByText(/window is longer than the data/)).toBeInTheDocument();
  expect(spies.onopen).not.toHaveBeenCalled();
  await user.click(runButton());
  await waitFor(() => expect(spies.onopen).toHaveBeenCalledWith('r1'));
  expect(screen.queryByText(/window is longer than the data/)).toBeNull();
});

test('runs on every asset of a library universe', async () => {
  const batch = vi.spyOn(labApi, 'runBatchUniverse').mockResolvedValue({ group_id: 'g1', runs: [], comparison: null });
  const spies = await open([universe('u1', 'Majors', [item('BTC')]), universe('u2', 'Alts', [item('SOL'), item('ADA')])]);
  await user.click(screen.getByRole('radio', { name: 'Every asset' }));
  await user.click(screen.getByRole('button', { name: /The picked datasets/ }));
  await user.click(await screen.findByRole('option', { name: /Alts \(2\)/ }));
  await user.click(screen.getByRole('button', { name: 'Run on 2 assets' }));
  await waitFor(() => expect(batch).toHaveBeenCalledExactlyOnceWith('s1', 'risk', 'u2', { window: 20, level: 95, method: 'hist', log: false }, null));
  await waitFor(() => expect(spies.onstudychanged).toHaveBeenCalled());
  expect(run).not.toHaveBeenCalled();
});

test('downloads the missing bars first, then runs on the stored dataset', async () => {
  const u = (state) => universe('u1', 'Majors', [item('BTC', state)]);
  vi.spyOn(labApi, 'prepareUniverse').mockResolvedValue({ ...u('downloading'), errors: [] });
  vi.spyOn(labApi, 'universe').mockResolvedValue(u('ready'));
  await open([u('to_download')]);
  await user.click(runButton());
  expect(await screen.findByText(/0.*1/, { selector: '.scopeline' })).toBeInTheDocument();
  expect(run).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(2600);
  await waitFor(() => expect(run).toHaveBeenCalledOnce());
  expect(run.mock.calls[0][2]).toEqual(['d-BTC']);
});

test('an instrument that cannot be downloaded stops the run with its reason', async () => {
  const u = universe('u1', 'Majors', [item('BTC', 'to_download')]);
  vi.spyOn(labApi, 'prepareUniverse').mockResolvedValue({ ...u, errors: [{ item_id: 'i-BTC', name: 'BTC 1d (binance)', error: 'no connector' }] });
  await open([u]);
  await user.click(runButton());
  expect(await screen.findByText(/BTC 1d \(binance\): no connector/)).toBeInTheDocument();
  expect(run).not.toHaveBeenCalled();
});
