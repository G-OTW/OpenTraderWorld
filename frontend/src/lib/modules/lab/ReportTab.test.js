// "Write with AI" starts the study's agent, follows it and shows the report it wrote.
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { labApi } from './api.js';
import ReportTab from './ReportTab.svelte';

const P = '11111111-1111-4111-8111-111111111111';
let report, agents;
beforeEach(() => {
  vi.restoreAllMocks();
  vi.useFakeTimers({ shouldAdvanceTime: true });
  report = { doc_id: null, markdown: '', updated_at: null };
  agents = [];
  vi.spyOn(labApi, 'report').mockImplementation(async () => ({ ...report }));
  vi.spyOn(labApi, 'pieces').mockResolvedValue([]);
  vi.spyOn(labApi, 'tables').mockResolvedValue([]);
  vi.spyOn(labApi, 'agentRuns').mockImplementation(async () => agents);
  vi.spyOn(labApi, 'reportFigures').mockResolvedValue([{ title: 'Drawdown', format: 'number', image: P }]);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test('the agent writes the report and the page follows it', async () => {
  const start = vi.spyOn(labApi, 'startAgent').mockImplementation(async () => (agents = [{ id: 'a1', status: 'running' }])[0]);
  const onagent = vi.fn();
  const onrunschanged = vi.fn();
  render(ReportTab, { study: { id: 's1' }, onagent, onrunschanged });
  const button = await screen.findByRole('button', { name: 'Write with AI' });
  await waitFor(() => expect(button.disabled).toBe(false));
  button.click();
  (await screen.findByRole('button', { name: 'Open the agent' })).click();
  expect(onagent).toHaveBeenCalledWith('a1');
  expect(start.mock.calls[0][1]).toMatch(/Read the current report first/);
  expect(button.disabled).toBe(true);

  report = { doc_id: 'd', markdown: `Calm year.\n\n\`\`\`chart\n{"piece": "${P}"}\n\`\`\``, updated_at: '2026-01-02T10:00:00Z' };
  agents = [{ id: 'a1', status: 'done' }];
  await vi.advanceTimersByTimeAsync(3100);
  expect(await screen.findByText('Calm year.')).toBeTruthy();
  expect((await screen.findByRole('img', { name: 'Drawdown' })).getAttribute('src')).toContain(P);
  await waitFor(() => expect(screen.queryByRole('button', { name: 'Open the agent' })).toBeNull());
  expect(onrunschanged).toHaveBeenCalledTimes(2);
});

test('a run that failed says so', async () => {
  agents = [{ id: 'a1', status: 'running' }];
  render(ReportTab, { study: { id: 's1' } });
  await screen.findByText(/The agent is working/);
  agents = [{ id: 'a1', status: 'error' }];
  await vi.advanceTimersByTimeAsync(3100);
  expect(await screen.findByText(/has not finished: Error/)).toBeTruthy();
});
