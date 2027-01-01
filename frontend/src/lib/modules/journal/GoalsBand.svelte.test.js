// The goals band of the breakdown page: folded by default, it counts the goals that follow
// this journal, and adds one through the Goals module's own form.
import { beforeAll, beforeEach, expect, test } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { http, HttpResponse } from 'msw';
import { server } from '../../../mocks/node.js';
import { setPref } from '$lib/prefs.svelte.js';
import GoalsBand from './GoalsBand.svelte';

const goal = (id, name, source, over = {}) => ({
  id, name, deadline: null, details: '', category: '', color: null, position: 1,
  kpis: [{
    name: 'Current equity', target: 15000, current: 12000, reached: false, points: 1,
    live: { state: 'ok', value: 12000, progress: 0.8, category: source.category_id ? 'Swing' : null, strategy: null },
    source: { kind: 'journal', metric: 'current_equity', op: 'gte', category_id: null, strategy_id: null, currency: 'USD', ...source },
    ...over
  }]
});

// The dialog fades out through the Web Animations API, which jsdom lacks.
beforeAll(() => {
  Element.prototype.animate ??= () => {
    const animation = { cancel() {}, finish() {}, onfinish: null, currentTime: 0 };
    setTimeout(() => animation.onfinish?.());
    return animation;
  };
});

let goals;
let posted;
beforeEach(() => {
  setPref('otw.journal.breakdown.goalsOpen.v1', false);
  posted = null;
  goals = [
    goal('a', 'Grow the account', {}),
    goal('b', 'Swing book', { category_id: 'c1' }),
    goal('c', 'Other book', { category_id: 'c2' }),
    { id: 'm', name: 'Read ten books', deadline: null, details: '', category: '', kpis: [{ name: 'Books', target: 10, current: 2, reached: false, points: 1 }] }
  ];
  server.use(
    http.get('*/api/goals', () => HttpResponse.json({ goals })),
    http.get('*/api/journal/categories', () => HttpResponse.json({ categories: [{ id: 'c1', name: 'Swing' }, { id: 'c2', name: 'Scalp' }] })),
    http.get('*/api/journal/settings', () => HttpResponse.json({ settings: { display_currency: 'EUR' } })),
    http.post('*/api/goals', async ({ request }) => {
      posted = await request.json();
      const saved = { ...goal('n', posted.name, posted.kpis[0].source), deadline: posted.deadline };
      goals = [...goals, saved];
      return HttpResponse.json({ goal: saved });
    })
  );
});

const bar = () => screen.getByRole('button', { name: /^Goals/ });

test('folded by default, it counts the goals of this journal only', async () => {
  render(GoalsBand, { categoryId: 'c1', displayCurrency: 'EUR' });
  await waitFor(() => expect(bar()).toHaveTextContent('2'));
  expect(bar()).toHaveAttribute('aria-expanded', 'false');
  expect(bar()).toHaveTextContent('0 of 2 reached');
  expect(screen.queryByText('Grow the account')).toBeNull();

  await userEvent.click(bar());
  expect(screen.getByText('Grow the account')).toBeInTheDocument();
  expect(screen.getByText('Swing book')).toBeInTheDocument();
  expect(screen.queryByText('Other book')).toBeNull();
  expect(screen.queryByText('Read ten books')).toBeNull();
  expect(screen.getAllByText('$12,000.00')).toHaveLength(2);
  expect(screen.getAllByRole('progressbar')[0]).toHaveAttribute('aria-valuenow', '80');
});

test('a goal added here follows this category, is named after its statistic and unfolds the band', async () => {
  const user = userEvent.setup();
  render(GoalsBand, { categoryId: 'c1', displayCurrency: 'EUR' });
  await user.click(await screen.findByRole('button', { name: 'Add goal' }));
  const dialog = await screen.findByRole('dialog');
  await user.type(screen.getByRole('spinbutton', { name: 'Target' }), '20000');
  await user.click(screen.getByRole('tab', { name: 'Before a date' }));
  const date = dialog.querySelector('input[type="date"]');
  expect(posted, 'picking a deadline mode does not submit the form').toBeNull();
  await user.type(date, '2026-12-31');
  await user.click(dialog.querySelector('button[type="submit"]'));
  await waitFor(() => expect(posted).not.toBeNull());
  expect(posted).toMatchObject({
    name: 'Current equity: at least €20,000.00',
    deadline: '2026-12-31',
    kpis: [{
      target: 20000,
      points: 1,
      source: { kind: 'journal', metric: 'current_equity', op: 'gte', category_id: 'c1', strategy_id: null, currency: 'EUR' }
    }]
  });
  expect(posted.kpis).toHaveLength(1);
  await waitFor(() => expect(bar()).toHaveAttribute('aria-expanded', 'true'));
  await waitFor(() => expect(bar()).toHaveTextContent('0 of 3 reached'));
});

test('a drawdown takes "at most", and a refused goal says why', async () => {
  const user = userEvent.setup();
  server.use(http.post('*/api/goals', () => HttpResponse.json({ error: 'goal refused' }, { status: 400 })));
  render(GoalsBand, { categoryId: '', displayCurrency: 'USD' });
  await user.click(await screen.findByRole('button', { name: 'Add goal' }));
  const dialog = await screen.findByRole('dialog');
  await user.click(screen.getByRole('button', { name: 'Statistic' }));
  await user.click(screen.getByRole('option', { name: 'Max drawdown' }));
  expect(screen.getByRole('button', { name: 'Condition' })).toHaveTextContent('At most');
  await user.type(screen.getByRole('spinbutton', { name: 'Target' }), '10');
  await user.click(dialog.querySelector('button[type="submit"]'));
  expect(await screen.findByText('goal refused')).toBeInTheDocument();
});

test('editing the target renames a goal that was named after it, never one named by hand', async () => {
  const user = userEvent.setup();
  goals = [goal('a', 'Current equity: at least CHF 90 000,00', {}), goal('b', 'Reach 97k', {})];
  let patched = null;
  server.use(http.patch('*/api/goals/:id', async ({ request }) => {
    patched = await request.json();
    return HttpResponse.json({ ok: true });
  }));
  setPref('otw.journal.breakdown.goalsOpen.v1', true);
  render(GoalsBand, { categoryId: '', displayCurrency: 'USD' });
  for (const [edit, name] of [[/^Edit: Current equity/, 'Current equity: at least $80,000.00'], [/^Edit: Reach 97k/, 'Reach 97k']]) {
    await user.click(await screen.findByRole('button', { name: edit }));
    const dialog = await screen.findByRole('dialog');
    const target = screen.getByRole('spinbutton', { name: 'Target' });
    await user.clear(target);
    await user.type(target, '80000');
    patched = null;
    await user.click(dialog.querySelector('button[type="submit"]'));
    await waitFor(() => expect(patched).not.toBeNull());
    expect(patched.name).toBe(name);
    expect(patched.kpis[0].target).toBe(80000);
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  }
});

test('"at most" under a negative figure says what it means', async () => {
  const user = userEvent.setup();
  render(GoalsBand, { categoryId: '', displayCurrency: 'USD' });
  await user.click(await screen.findByRole('button', { name: 'Add goal' }));
  await user.type(await screen.findByRole('spinbutton', { name: 'Target' }), '-1000');
  expect(screen.queryByText(/or worse/)).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Condition' }));
  await user.click(screen.getByRole('option', { name: 'At most' }));
  expect(screen.getByText(/or worse/)).toBeInTheDocument();
});
