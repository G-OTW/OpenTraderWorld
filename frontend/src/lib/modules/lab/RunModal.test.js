// A finished run: its parameters, its error with the fix it names, and its deletion.
import { beforeAll, beforeEach, expect, test, vi } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { fundamentalsApi } from '$lib/modules/fundamentals/api.js';
import { labApi } from './api.js';
import RunModal from './RunModal.svelte';

// The dialog fades out through the Web Animations API, which jsdom lacks.
beforeAll(() => {
  Element.prototype.animate ??= () => {
    const animation = { cancel() {}, finish() {}, onfinish: null, currentTime: 0 };
    setTimeout(() => animation.onfinish?.());
    return animation;
  };
});

const base = { id: 'r1', study_id: 's1', action_id: 'risk', actor: 'user', dataset_ids: [], params: {}, started_at: '2026-01-02T10:00:00Z', duration_ms: 1200, result: null };
beforeEach(() => void vi.restoreAllMocks());

test('shows what differs from the defaults, then every parameter', async () => {
  vi.spyOn(labApi, 'runDetail').mockResolvedValue({
    ...base,
    status: 'done',
    display: { params: [{ key: 'window', label: 'Window', value: 50 }, { key: 'level', label: 'Level', value: 95, default: true }] }
  });
  render(RunModal, { runId: 'r1' });
  expect(await screen.findByText('Window')).toBeInTheDocument();
  expect(screen.getByText('50')).toBeInTheDocument();
  expect(screen.queryByText('Level')).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: /Show all parameters/ }));
  expect(screen.getByText('Level')).toBeInTheDocument();
});

test('a run refused for a missing company adds it and runs the same again', async () => {
  vi.spyOn(labApi, 'runDetail').mockResolvedValue({
    ...base,
    status: 'error',
    error: 'AAPL is not stored in Fundamentals',
    params: { ticker: 'AAPL' },
    result: { fix: { kind: 'fundamentals_add', ticker: 'AAPL' } }
  });
  const added = vi.spyOn(fundamentalsApi, 'company').mockResolvedValue({});
  const again = vi.spyOn(labApi, 'run').mockResolvedValue({ ...base, id: 'r2', status: 'done' });
  const onrerun = vi.fn();
  render(RunModal, { runId: 'r1', onrerun });
  expect(await screen.findByText(/AAPL is not stored in Fundamentals/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Add AAPL to Fundamentals and run again' }));
  await waitFor(() => expect(onrerun).toHaveBeenCalledWith(expect.objectContaining({ id: 'r2' })));
  expect(added).toHaveBeenCalledExactlyOnceWith('AAPL');
  expect(again).toHaveBeenCalledWith('s1', 'risk', [], { ticker: 'AAPL' });
});

test('deletes only once confirmed', async () => {
  vi.spyOn(labApi, 'runDetail').mockResolvedValue({ ...base, status: 'done' });
  const del = vi.spyOn(labApi, 'deleteRun').mockResolvedValue(null);
  const ondeleted = vi.fn();
  render(RunModal, { runId: 'r1', ondeleted });
  await userEvent.click(await screen.findByRole('button', { name: 'Delete run' }));
  const confirm = (await screen.findByText('Delete this run?')).closest('[role="dialog"], [role="alertdialog"]');
  expect(del).not.toHaveBeenCalled();
  await userEvent.click(within(confirm).getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(ondeleted).toHaveBeenCalledOnce());
  expect(del).toHaveBeenCalledWith('r1');
});
