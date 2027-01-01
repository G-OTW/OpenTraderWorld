// The alert form opened from an indicator pane: what it is filled with is what it saves.
import { beforeEach, expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

const created = vi.hoisted(() => []);
vi.mock('./api.js', async (original) => {
  const real = await original();
  return {
    ...real,
    histvizApi: {
      ...real.histvizApi,
      alerts: async () => [],
      alertTrades: async () => [],
      createAlert: async (body) => (created.push(body), { id: 'new', ...body })
    }
  };
});
vi.mock('$lib/indicators/api.js', async (original) => ({
  ...(await original()),
  indicatorLib: {
    list: async () => [
      {
        id: 'row',
        name: 'My script',
        kind: 'script',
        meta: {
          script: {
            inputs: [{ key: 'len', title: 'Length', kind: 'Int', default: 14 }],
            plots: [
              { index: 0, title: 'Signal', causal: true },
              { index: 1, title: 'Breakout', causal: true, condition: true, message: 'broke out' }
            ]
          }
        }
      }
    ]
  }
}));
vi.mock('$lib/settings/api.js', async (original) => ({ ...(await original()), settingsApi: { marketSessions: async () => ({ sessions: [] }) } }));
vi.mock('$lib/brokers/api.js', async (original) => ({ ...(await original()), brokersApi: { list: async () => [] } }));
vi.mock('$lib/notifications/api.js', async (original) => ({ ...(await original()), channelsApi: { list: async () => [] } }));
vi.mock('$lib/connectors/api.js', async (original) => ({ ...(await original()), connectorsApi: { list: async () => [] } }));

import AlertsModal from './AlertsModal.svelte';

const coords = { provider: 'binance', asset_type: 'crypto', ticker: 'BTCUSDT', timeframe: '1h' };

async function save(level) {
  await render(AlertsModal, { open: true, coords, suggested: 64000, canLive: true, level });
  const button = () => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Create alert');
  await expect.poll(() => button() && !button().disabled).toBe(true);
  // The library has landed: a script's inputs are part of the body only once it is known.
  await new Promise((r) => setTimeout(r, 200));
  button().click();
  await expect.poll(() => created.length).toBe(1);
  return created[0];
}

beforeEach(() => {
  created.length = 0;
});

test('a built-in study: the alert watches it at the clicked level', async () => {
  const lhs = { kind: 'indicator', indicator: 'rsi', period: 9 };
  const body = await save({ price: 30, last: 55, lhs, inputs: {} });
  expect(body.lhs).toEqual(lhs);
  expect(body.rhs).toEqual({ kind: 'const', value: 30 });
  expect(body.op).toBe('below');
  expect(body.mode).toBe('app');
});

test('a script plot: the alert runs it with the inputs of the chart', async () => {
  const lhs = { kind: 'custom_indicator', id: 'row', plot: 'Signal' };
  const body = await save({ price: 70, last: 55, lhs, inputs: { row: { len: 7 } } });
  expect(body.lhs).toEqual(lhs);
  expect(body.inputs).toEqual({ row: { len: 7 } });
  expect(body.op).toBe('above');
});

test('the price scale still opens a price alert', async () => {
  const body = await save({ price: 65000, last: 64000 });
  expect(body.lhs).toEqual({ kind: 'price', field: 'close' });
  expect(body.rhs.value).toBe(65000);
});

test('a script alert condition: armed with fires, no level, named after it', async () => {
  const lhs = { kind: 'custom_indicator', id: 'row', plot: 'Breakout' };
  await render(AlertsModal, { open: true, coords, suggested: 64000, canLive: true, level: { lhs, op: 'fires', inputs: { row: { len: 7 } } } });
  // The op is shown, not chosen, and nothing is compared with it.
  const opChip = () => [...document.querySelectorAll('form button[aria-haspopup]')].find((b) => b.querySelector('.lbl > span')?.textContent === 'fires');
  await expect.poll(() => opChip()?.disabled).toBe(true);
  expect(document.querySelectorAll('form .cond input[type="number"]').length).toBe(0);
  const button = () => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Create alert');
  await expect.poll(() => button() && !button().disabled).toBe(true);
  button().click();
  await expect.poll(() => created.length).toBe(1);
  const body = created[0];
  expect(body.lhs).toEqual(lhs);
  expect(body.op).toBe('fires');
  expect(body.rhs).toEqual({ kind: 'const', value: 0 });
  expect(body.name).toBe('Breakout');
  expect(body.inputs).toEqual({ row: { len: 7 } });
});
