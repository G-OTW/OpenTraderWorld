// Several pieces ticked: only those are deleted, and a refusal leaves the rest ticked.
import { beforeAll, beforeEach, expect, test, vi } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { labApi } from './api.js';
import PiecesBlock from './PiecesBlock.svelte';

// The dialog fades out through the Web Animations API, which jsdom lacks.
beforeAll(() => {
  Element.prototype.animate ??= () => {
    const animation = { cancel() {}, finish() {}, onfinish: null, currentTime: 0 };
    setTimeout(() => animation.onfinish?.());
    return animation;
  };
});

let stored;
beforeEach(() => {
  vi.restoreAllMocks();
  stored = ['a', 'b', 'c'].map((id) => ({ id, name: `${id}.txt`, mime: 'text/plain', kind: 'script', size: 10, created_at: '2026-01-02T10:00:00Z' }));
  vi.spyOn(labApi, 'pieces').mockImplementation(async () => [...stored]);
});

const box = (name) => screen.findByRole('checkbox', { name });
async function confirmDelete(user) {
  await user.click(within(screen.getByRole('group', { name: /selected/ })).getByRole('button', { name: 'Delete' }));
  await user.click(within(await screen.findByRole('dialog')).getByRole('button', { name: 'Delete' }));
}

test('deletes the ticked pieces only', async () => {
  const del = vi.spyOn(labApi, 'deletePiece').mockImplementation(async (id) => void (stored = stored.filter((p) => p.id !== id)));
  const user = userEvent.setup();
  render(PiecesBlock, { study: { id: 's1' } });
  await user.click(await box('a.txt'));
  await user.click(await box('c.txt'));
  await confirmDelete(user);
  await waitFor(() => expect(screen.queryByText('a.txt')).toBeNull());
  expect(del.mock.calls.map((c) => c[0])).toEqual(['a', 'c']);
  expect(screen.getByText('b.txt')).toBeTruthy();
});

test('select all, then a refusal keeps what is left ticked', async () => {
  vi.spyOn(labApi, 'deletePiece').mockImplementation(async (id) => {
    if (id === 'b') throw new Error('locked');
    stored = stored.filter((p) => p.id !== id);
  });
  const user = userEvent.setup();
  render(PiecesBlock, { study: { id: 's1' } });
  await user.click(await box('Select all'));
  await confirmDelete(user);
  await screen.findByText(/1 of 3 pieces deleted, then: locked/);
  expect((await box('b.txt')).checked).toBe(true);
  expect((await box('c.txt')).checked).toBe(true);
});

test('a read-only study has no checkbox', async () => {
  render(PiecesBlock, { study: { id: 's1' }, readonly: true });
  await screen.findByText('a.txt');
  expect(screen.queryByRole('checkbox')).toBeNull();
});
