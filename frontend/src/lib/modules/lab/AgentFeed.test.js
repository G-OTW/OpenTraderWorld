// The feed of a run: what it made opens where it lives, and a sub-agent unfolds its calls.
import { expect, test, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { initFeed, reduceFeedAll } from './logic.js';
import AgentFeed from './AgentFeed.svelte';

const ev = (id, kind, data = {}, run_id = 'a1') => ({ id, run_id, kind, data });
const feedOf = (...events) => reduceFeedAll(initFeed('a1'), events);

test('opens the objects the run made', async () => {
  const feed = feedOf(
    ev(1, 'action_run', { action_run_id: 'r1', action_id: 'risk', status: 'done' }),
    ev(2, 'table', { table_id: 't1', title: 'Results', rows_added: 1 }),
    ev(3, 'table', { table_id: 't1', rows_added: 4 }),
    ev(4, 'piece', { piece_id: 'p1', name: 'chart.png', mime: 'image/png', size: 10 }),
    ev(5, 'compaction', { covered_messages: 12 })
  );
  const spies = { onrun: vi.fn(), ongo: vi.fn(), onpiece: vi.fn() };
  render(AgentFeed, { feed, status: 'done', ...spies });
  await userEvent.click(screen.getByRole('button', { name: /risk/ }));
  await userEvent.click(screen.getByRole('button', { name: /Results.*\+5 rows/ }));
  await userEvent.click(screen.getByRole('button', { name: /chart\.png/ }));
  expect(spies.onrun).toHaveBeenCalledWith('r1');
  expect(spies.ongo).toHaveBeenCalledWith('tables');
  expect(spies.onpiece).toHaveBeenCalledWith(expect.objectContaining({ id: 'p1', name: 'chart.png' }));
  expect(screen.getByText(/12 earlier messages summarized/)).toBeInTheDocument();
  expect(screen.queryByText('Working')).toBeNull();
});

test('a sub-agent shows its summary, its calls once unfolded, and opens on its own', async () => {
  const feed = feedOf(
    ev(1, 'subagent', { run_id: 'c1', title: 'BTC part', status: 'running' }),
    ev(2, 'tool', { tool_use_id: 'x1', name: 'lab_notes_read', input: {}, result: 'ok' }, 'c1'),
    ev(3, 'subagent', { run_id: 'c1', title: 'BTC part', status: 'done', summary: 'two rows added' })
  );
  const onsub = vi.fn();
  render(AgentFeed, { feed, status: 'running', onsub });
  expect(screen.getByText('two rows added')).toBeInTheDocument();
  expect(screen.getByText('Working')).toBeInTheDocument();
  const lane = screen.getByRole('button', { name: /BTC part.*1 tool call/ });
  expect(lane).toHaveAttribute('aria-expanded', 'false');
  expect(screen.queryByText(/lab_notes_read/)).toBeNull();
  await userEvent.click(lane);
  expect(screen.getByText(/lab_notes_read/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Open this sub-agent on its own' }));
  expect(onsub).toHaveBeenCalledWith('c1');
});
