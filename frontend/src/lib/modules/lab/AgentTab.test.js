// The Agent tab on a live run: pause, resume and stop, the write confirmations, and the feed
// that comes back after a lost connection without missing or doubling an event. The socket is
// the real client (`$lib/live/stream.js`) over a fake WebSocket.
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { agentApi } from '$lib/modules/agent/api.js';
import { labApi } from './api.js';
import AgentTab from './AgentTab.svelte';

class FakeSocket {
  static all = [];
  sent = [];
  constructor() {
    FakeSocket.all.push(this);
    setTimeout(() => this.onopen?.());
  }
  send(raw) {
    const m = JSON.parse(raw);
    this.sent.push(m);
    if (m.op === 'subscribe') this.wire = m.id;
  }
  close() {}
  frame(event, data) {
    this.onmessage?.({ data: JSON.stringify({ id: this.wire, event, data }) });
  }
}
const socket = () => FakeSocket.all.at(-1);
const subscribed = async (n = 1) => {
  await waitFor(() => {
    expect(FakeSocket.all).toHaveLength(n);
    expect(socket().wire).toBeTruthy();
  });
  socket().frame('open', null);
};

let user, run, history;
/** A stored event of the run; `push` sends it live. */
const ev = (id, kind, data = {}) => ({ id, run_id: 'a1', kind, at: '2026-01-02T10:00:00Z', data });
const push = (e) => socket().frame(e.kind, e);

beforeEach(() => {
  vi.restoreAllMocks();
  vi.useFakeTimers({ shouldAdvanceTime: true });
  user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  FakeSocket.all = [];
  vi.stubGlobal('WebSocket', FakeSocket);
  run = { id: 'a1', root_run_id: 'a1', goal: 'Is it mean reverting?', status: 'running', started_at: '2026-01-02T10:00:00Z', rounds: 1, max_tool_rounds: 500, children: [] };
  history = [ev(1, 'status', { status: 'running' }), ev(2, 'turn', { turn: 0, round: 1, text: 'First look.' })];
  vi.spyOn(labApi, 'agentRuns').mockImplementation(async () => [run]);
  vi.spyOn(labApi, 'agentRun').mockImplementation(async () => run);
  vi.spyOn(labApi, 'agentEvents').mockImplementation(async (_, after) => ({ events: history.filter((e) => e.id > after) }));
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

async function open() {
  render(AgentTab, { study: { id: 's1' } });
  await screen.findByText('First look.');
  await subscribed();
}
const button = (name) => screen.queryByRole('button', { name });

test('pauses at the end of the round, resumes, then stops', async () => {
  const pause = vi.spyOn(labApi, 'pauseAgent').mockResolvedValue({ status: 'pausing' });
  const resume = vi.spyOn(labApi, 'resumeAgent').mockResolvedValue({ status: 'running' });
  const stop = vi.spyOn(labApi, 'stopAgent').mockResolvedValue({ status: 'stopping' });
  await open();
  expect(button('Resume')).toBeNull();
  await user.click(button('Pause'));
  expect(pause).toHaveBeenCalledExactlyOnceWith('a1');
  expect(await screen.findByText('The run pauses when its current round ends.')).toBeInTheDocument();
  expect(button('Pause')).toBeNull();

  run = { ...run, status: 'paused' };
  push(ev(3, 'status', { status: 'paused' }));
  await waitFor(() => expect(button('Resume')).not.toBeNull());
  await user.click(button('Resume'));
  expect(resume).toHaveBeenCalledExactlyOnceWith('a1');
  await waitFor(() => expect(button('Pause')).not.toBeNull());

  // The feed is followed again from the last event read.
  await subscribed(2);
  expect(socket().sent[0].path).toBe('/api/lab/agent/stream?run=a1&after=3');
  await user.click(button('Stop'));
  expect(stop).toHaveBeenCalledExactlyOnceWith('a1');
  run = { ...run, status: 'stopped' };
  push(ev(4, 'status', { status: 'stopped' }));
  await waitFor(() => expect(button('Stop')).toBeNull());
  expect(button('Delete run')).not.toBeNull();
});

test('a refused control says why and keeps the run as it is', async () => {
  vi.spyOn(labApi, 'pauseAgent').mockRejectedValue(new Error('the run is not running'));
  await open();
  await user.click(button('Pause'));
  expect(await screen.findByText(/the run is not running/)).toBeInTheDocument();
  expect(button('Pause')).toBeEnabled();
});

const asks = (id, toolId) => ev(id, 'confirm', { id: toolId, conversation_id: 'conv1', method: 'DELETE', path: '/api/databases/t1', body: null, destructive: true });
const card = () => screen.findByRole('group', { name: 'This deletes data. Approve?' });

test('a delete shows the exact call and waits for the answer', async () => {
  const confirm = vi.spyOn(agentApi, 'confirmWrite').mockResolvedValue(null);
  await open();
  push(asks(3, 'd1'));
  expect(within(await card()).getByText('DELETE /api/databases/t1')).toBeInTheDocument();
  expect(screen.getAllByText('Waiting for your answer').length).toBeGreaterThan(0);
  expect(confirm).not.toHaveBeenCalled();
  await user.click(within(await card()).getByRole('button', { name: 'Decline' }));
  expect(confirm).toHaveBeenCalledExactlyOnceWith('conv1', 'd1', false);
  push(ev(4, 'tool', { tool_use_id: 'd1', name: 'x', input: {}, result: 'declined', is_error: true }));
  await waitFor(() => expect(screen.queryByText('Waiting for your answer')).toBeNull());

  push(asks(5, 'd2'));
  await user.click(within(await card()).getByRole('button', { name: 'Approve' }));
  expect(confirm).toHaveBeenLastCalledWith('conv1', 'd2', true);
});

test('an answer that comes too late says nothing was changed', async () => {
  vi.spyOn(agentApi, 'confirmWrite').mockRejectedValue(Object.assign(new Error('not found'), { status: 404 }));
  await open();
  push(asks(3, 'd1'));
  await user.click(within(await card()).getByRole('button', { name: 'Approve' }));
  expect(await screen.findByText(/no longer pending: nothing was changed/)).toBeInTheDocument();
  expect(screen.queryByRole('group', { name: 'This deletes data. Approve?' })).toBeNull();
});

test('a lost connection comes back from the last event, nothing missed or doubled', async () => {
  await open();
  push(ev(3, 'turn', { turn: 1, round: 2, text: 'Second look.' }));
  expect(await screen.findByText('Second look.')).toBeInTheDocument();
  socket().onclose();
  expect(await screen.findByText('Live feed lost, reconnecting.')).toBeInTheDocument();
  await vi.advanceTimersByTimeAsync(1100);
  await subscribed(2);
  expect(socket().sent[0].path).toBe('/api/lab/agent/stream?run=a1&after=3');
  await waitFor(() => expect(screen.queryByText('Live feed lost, reconnecting.')).toBeNull());
  push(ev(3, 'turn', { turn: 1, round: 2, text: 'Second look.' }));
  push(ev(4, 'turn', { turn: 2, round: 3, text: 'Third look.' }));
  expect(await screen.findByText('Third look.')).toBeInTheDocument();
  expect(screen.getAllByText('Second look.')).toHaveLength(1);
  expect(screen.getByText('Round 3 of 500')).toBeInTheDocument();
});

test('a stream the server ends reads where the run stands', async () => {
  await open();
  run = { ...run, status: 'interrupted' };
  socket().frame('end', null);
  expect(await screen.findByText(/The server restarted while this run was working/)).toBeInTheDocument();
  expect(button('Resume')).not.toBeNull();
  await vi.advanceTimersByTimeAsync(3000);
  expect(FakeSocket.all).toHaveLength(1);
});
