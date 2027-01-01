// The broker book card: the positions of the trading accounts granted to Charts, with the
// risk figures the venue writes on a perpetual. Expected text is written by hand from the
// fixtures below.
import { describe, expect, test } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';
import { http, HttpResponse } from 'msw';
import { server } from '../../../../mocks/node.js';
import BrokerBookWidget from './BrokerBookWidget.svelte';

const MINUS = '\u2212';
// Testing Library folds the U+00A0 after a word-like currency code into a plain space.
const NBSP = ' ';
const card = { item: { config: { variant: 'book' } }, editing: false };
const account = (id, name, positions = true) => ({ id, name, broker: 'okx', capability: { positions } });

const cross = {
  symbol: 'BTC-USDT-SWAP',
  side: 'long',
  qty: 0.05,
  avg_price: 30000,
  market_price: 29975,
  currency: 'USDT',
  unrealized_pnl: -12.5,
  leverage: '3',
  margin_mode: 'cross',
  funding: -0.37
};
const isolated = {
  symbol: 'ETH-USDT-SWAP',
  side: 'short',
  qty: 0.2,
  avg_price: 2000,
  market_price: 2000,
  currency: 'USDT',
  unrealized_pnl: 4,
  leverage: '5',
  margin_mode: 'isolated',
  liquidation_price: 2200,
  funding: 0.11
};

function answer(accounts, books) {
  server.use(
    http.get('*/api/brokers', ({ request }) => {
      expect(new URL(request.url).searchParams.get('module')).toBe('histviz');
      return HttpResponse.json({ accounts });
    }),
    http.get('*/api/brokers/:id/book', ({ params }) => {
      const b = books[params.id];
      return b instanceof Error
        ? HttpResponse.json({ error: b.message }, { status: 502 })
        : HttpResponse.json({ positions: b ?? [], orders: [], unsent: [], warnings: [] });
    })
  );
}

describe('broker book card', () => {
  test('a perpetual shows its side, leverage, liquidation price and funding, signed', async () => {
    answer([account('a1', 'OKX main')], { a1: [cross, isolated] });
    render(BrokerBookWidget, card);
    const eth = (await screen.findByText('ETH-USDT-SWAP')).closest('tr');
    expect(within(eth).getByLabelText('Short').textContent).toBe('▼');
    expect(within(eth).getByText('5×')).toBeTruthy();
    // 10% of room between the mark and where the venue would liquidate the short.
    expect(within(eth).getByText(/2,200/).textContent).toContain('10.0%');
    expect(within(eth).getByText(`+USDT${NBSP}0.11`)).toBeTruthy();

    const btc = screen.getByText('BTC-USDT-SWAP').closest('tr');
    expect(within(btc).getByLabelText('Long').textContent).toBe('▲');
    expect(within(btc).getByText(`${MINUS}USDT${NBSP}12.50`)).toBeTruthy();
    // A cross position the venue gives no liquidation price: said as missing, never zero.
    expect(within(btc).getByText(`${MINUS}USDT${NBSP}0.37`)).toBeTruthy();
    expect(within(btc).getAllByText('—').length).toBeGreaterThan(0);

    expect(screen.getByText(`${MINUS}USDT${NBSP}8.50`)).toBeTruthy();
  });

  test('an account that does not report positions is not read', async () => {
    answer([account('a1', 'OKX main'), account('a2', 'Bank', false)], { a1: [], a2: new Error('must not be read') });
    render(BrokerBookWidget, card);
    expect(await screen.findByText('No open position on the trading accounts granted to Charts.')).toBeTruthy();
  });

  test('one account that fails is named, the others still show', async () => {
    answer([account('a1', 'OKX main'), account('a2', 'Bybit')], { a1: [cross], a2: new Error('key refused') });
    render(BrokerBookWidget, card);
    expect(await screen.findByText('BTC-USDT-SWAP')).toBeTruthy();
    expect(screen.getByText('Bybit: key refused')).toBeTruthy();
  });
});
