// The live stop's assets in the limits dialog, in a real browser: the count and its dialog on
// an account with positions, the reason there is none on a spot account.
import { beforeEach, expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import RiskLimitsModal from './RiskLimitsModal.svelte';

const api = vi.hoisted(() => ({ risk: vi.fn(), setRiskLimits: vi.fn(), positions: vi.fn() }));
vi.mock('./api.js', () => ({ brokersApi: api }));

beforeEach(() => {
  const l = { max_loss: '300', max_loss_flatten: true, loss_symbols: ['MNQ', 'ES'], loss_on_account: false };
  api.risk.mockResolvedValue({ limits: { a: l } });
  api.setRiskLimits.mockResolvedValue({});
  api.positions.mockResolvedValue([{ symbol: 'MNQH7', asset_class: 'future' }]);
});

const show = (positions) => render(RiskLimitsModal, { open: true, account: { id: 'a', name: 'A', capability: { positions } } });

test('counts the listed assets, and saves what the list dialog leaves', async () => {
  show(true);
  await expect.element(page.getByText('Assets: 2', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Edit list' }).click();
  // ES is listed but not held: said, not refused.
  await expect.element(page.getByText('Nothing is held on ES now', { exact: false })).toBeVisible();
  await page.getByRole('button', { name: 'Remove' }).last().click();
  await page.getByRole('button', { name: 'Done' }).click();
  await expect.element(page.getByText('Assets: 1', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Save' }).click();
  await vi.waitFor(() => expect(api.setRiskLimits).toHaveBeenCalled());
  expect(api.setRiskLimits.mock.calls[0][1]).toMatchObject({ max_loss: '300', max_loss_flatten: true, loss_symbols: ['MNQ'], loss_on_account: false });
});

test('says why a spot account has no list', async () => {
  show(false);
  await expect.element(page.getByText('This account is spot', { exact: false })).toBeVisible();
  expect(page.getByRole('button', { name: 'Edit list' }).elements()).toHaveLength(0);
});
