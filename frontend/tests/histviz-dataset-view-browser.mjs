// A stored dataset opened on the chart ("View on chart" in Historical Data) pages into its
// past from the store only: the opening fill, every "load more" click and a range key read
// with `stored_only`, so no provider request is made. Against intercepted API fixtures (no
// backend). Run with the frontend dev server:
//   node tests/histviz-dataset-view-browser.mjs http://127.0.0.1:5173
import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const base = process.argv[2] ?? 'http://127.0.0.1:5173';
const browser = await chromium.launch({ executablePath: process.env.WIDGET_BROWSER_EXECUTABLE, headless: true });
const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
const page = await context.newPage();
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));

// A 100,000 bar hourly dataset ending a year ago, so the dataset view never reaches now.
const H = 3600000;
const end = Math.floor((Date.now() - 365 * 86400000) / H) * H;
const start = end - 99_999 * H;
const dataset = {
  id: 'ds-100k', provider: 'fixture', asset_type: 'crypto', ticker: 'BTCUSDT', timeframe: '1h',
  bars: 100_000, first_ts: new Date(start).toISOString(), last_ts: new Date(end).toISOString()
};
/** The stored bars before `to` (exclusive), newest `n`. */
function slice(to, n) {
  const last = Math.min(end, Date.parse(to ?? new Date(end + H).toISOString()) - H);
  const first = Math.max(start, last - (n - 1) * H);
  const ts = [];
  for (let t = first; t <= last; t += H) ts.push(new Date(t).toISOString());
  const c = ts.map((_, i) => 100 + Math.sin((first / H + i) / 20) * 5);
  return { count: ts.length, ts, o: c, h: c.map((v) => v + 1), l: c.map((v) => v - 1), c, v: c.map(() => 10), stored: true, holes: [] };
}

// The last single chart: another instrument, the dataset opens over it in the active pane.
const workspace = {
  id: 'ws', name: 'Charts', grid_rows: 1, grid_cols: 1,
  panes: [{ id: 'chart-1', coords: { provider: 'fixture', asset_type: 'crypto', ticker: 'ETHUSDT', timeframe: '1h' }, type: 'candlestick', instances: [] }],
  settings: { active: 'chart-1' }
};
const reads = [];
await context.route('**/api/**', async (route) => {
  const req = route.request();
  const p = new URL(req.url()).pathname;
  let result = {};
  if (p === '/api/setup/status') result = { configured: true };
  else if (p === '/api/settings/me') result = { username: 'fixture', role: 'admin', locale: 'en' };
  else if (p === '/api/settings/modules') result = { installed: ['histviz', 'histdata', 'watchlists'] };
  else if (p === '/api/settings/defaults') result = { default_timezone: 'UTC', display_currency: 'USD' };
  else if (p === '/api/health') result = { status: 'ok', services: { core: 'ok' } };
  else if (p === '/api/dashboard/layout') result = { pages: [] };
  else if (p === '/api/tasks') result = { tasks: [] };
  else if (p.includes('/notifications')) result = { notifications: [], unread: 0 };
  else if (p === '/api/histdata/datasets') result = { datasets: [dataset] };
  else if (p === '/api/histdata/instrument-meta') result = { meta: null };
  else if (p === '/api/connectors/providers') result = { providers: [] };
  else if (p === '/api/connectors') result = { connectors: [] };
  else if (p === '/api/backtest/indicators') result = { indicators: [] };
  else if (p === '/api/histviz/workspaces') result = { workspaces: [workspace] };
  else if (p === '/api/histviz/layout') result = null;
  else if (p === '/api/histviz/lists') result = { lists: [] };
  else if (p === '/api/histviz/alerts') result = { alerts: [] };
  else if (p === '/api/watchlists') result = { watchlists: [] };
  else if (p === '/api/brokers') result = { accounts: [] };
  else if (p === '/api/histviz/series/batch') {
    const body = JSON.parse(req.postData());
    for (const it of body.items) reads.push(it);
    result = { results: body.items.map((it) => slice(it.to, it.bars ?? 1500)) };
  } else if (p === '/api/histviz/series') {
    const b = JSON.parse(req.postData());
    reads.push(b);
    result = slice(b.to, b.bars ?? 1500);
  }
  else if (p.startsWith('/api/histviz/workspaces/')) result = { ok: true };
  await route.fulfill({ json: result });
});

/** Series reads for the dataset that page into its past (they carry `to`). */
const older = () => reads.filter((r) => r.ticker === 'BTCUSDT' && r.to);
/** The click's read answered and drawn. */
const loaded = async () => {
  await page.waitForTimeout(400);
  await page.waitForFunction(() => !document.querySelector('button.hist-more:not(.hist-newer)[disabled]'), null, { timeout: 10000 });
};

try {
  await page.goto(`${base}/histviz?dataset=${dataset.id}`);
  const chart = page.locator('[_echarts_instance_]').first();
  await chart.waitFor({ state: 'attached', timeout: 30000 });
  // Opening read and its fill: both stored only.
  await page.waitForTimeout(1500);
  assert.ok(reads.length >= 2, `opening reads: ${JSON.stringify(reads)}`);
  for (const r of reads) assert.equal(r.stored_only, true, `opening read not stored only: ${JSON.stringify(r)}`);

  // Scroll to the left edge and click "load more" three times.
  const more = page.locator('button.hist-more:not(.hist-newer)');
  const box = await chart.boundingBox();
  for (let click = 0; click < 3; click++) {
    for (let k = 0; k < 40 && !(await more.isVisible()); k++) {
      await page.mouse.move(box.x + box.width * 0.2, box.y + box.height * 0.4);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width * 0.9, box.y + box.height * 0.4, { steps: 4 });
      await page.mouse.up();
    }
    assert.ok(await more.isVisible(), 'load more button never showed at the left edge');
    const before = older().length;
    await more.click();
    await loaded();
    assert.equal(older().length, before + 1, 'one read per click');
  }

  const paged = older();
  assert.ok(paged.length >= 4, `paging reads: ${paged.length}`);
  for (const r of paged) {
    assert.equal(r.stored_only, true, `paging read reaches the provider: ${JSON.stringify(r)}`);
    assert.equal(r.dataset_view, true, `paging read may write: ${JSON.stringify(r)}`);
  }
  assert.deepEqual(errors, []);
  console.log(`ok: ${reads.length} series reads, ${paged.length} into the past, all stored only`);
} catch (e) {
  console.error('url', page.url(), 'errors', errors, 'reads', reads.length);
  await page.screenshot({ path: process.env.SHOT ?? 'node_modules/.cache/histviz-dataset-view.png' });
  throw e;
} finally {
  await browser.close();
}
