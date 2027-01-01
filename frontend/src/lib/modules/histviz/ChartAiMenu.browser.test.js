// The AI menu in a real browser: whatever the screen and the number of shortcuts, it stays on
// screen, only its list scrolls, and Manage, the receipt and Remove stay in reach.
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import SizedBox from '../../../test/harness/SizedBox.svelte';
import ChartAiMenu from './ChartAiMenu.svelte';

const mock = vi.hoisted(() => ({ rows: [], run: null }));
vi.mock('./api.js', () => ({
  histvizApi: { listAiShortcuts: async () => mock.rows, runAi: (body, opts) => mock.run(body, opts) }
}));

const KINDS = ['levels', 'points', 'ohlc', 'drawings'];
/** The menu reads its list once per page, so the same array is refilled for each test. */
function fill(n) {
  mock.rows.length = 0;
  for (let i = 1; i <= n; i++) {
    mock.rows.push({ id: `s${i}`, name: `Shortcut ${i} with quite a long descriptive name`, output_kind: KINDS[i % 4], bars: 100, style: {} });
  }
}

const usage = { input_tokens: 3633, output_tokens: 16000, cost_usd: 0.0031 };
const answers = {
  cost: async () => ({ kind: 'levels', items: [{ price: 1, label: '' }], last_bar_t: 1, usage }),
  failed: async () => {
    const msg =
      'answer cut at max tokens after 16000 output tokens (reasoning included): raise Max tokens or lower Reasoning in the shortcut';
    throw Object.assign(new Error(msg), { details: { usage } });
  }
};

const $ = (sel) => document.querySelector(sel);
const box = (sel) => $(sel).getBoundingClientRect();
const settle = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));

async function menu({ top = 0 } = {}) {
  const coords = { provider: 'binance', asset_type: 'crypto', ticker: 'TBTEST', timeframe: '1h' };
  const view = await render(SizedBox, { props: { component: ChartAiMenu, inner: { coords, aiCount: 3, onadd() {} } } });
  $('[data-testid=box]').style.marginTop = `${top}px`;
  await settle();
  $('.ai-btn').click();
  await expect.poll(() => !!$('.ai-pop')).toBe(true);
  await settle();
  return view;
}

/** Inside the popover and the screen without scrolling anything. */
function expectInReach(sel) {
  const r = box(sel);
  const pop = box('.ai-pop');
  expect(r.height, `${sel} has a height`).toBeGreaterThan(0);
  expect(r.top, `${sel} top`).toBeGreaterThanOrEqual(Math.max(0, pop.top) - 0.5);
  expect(r.bottom, `${sel} bottom`).toBeLessThanOrEqual(Math.min(window.innerHeight, pop.bottom) + 0.5);
}

function expectSoundLayout() {
  const pop = box('.ai-pop');
  // A margin is kept with the screen's edges.
  expect(pop.top).toBeGreaterThanOrEqual(4);
  expect(pop.left).toBeGreaterThanOrEqual(4);
  expect(pop.right).toBeLessThanOrEqual(window.innerWidth - 4);
  expect(pop.bottom).toBeLessThanOrEqual(window.innerHeight - 4);
  expect($('.ai-pop').scrollWidth).toBeLessThanOrEqual($('.ai-pop').clientWidth);
  // The blocks follow one another: none is squeezed into the next.
  const kids = [...$('.ai-pop').children].map((k) => k.getBoundingClientRect());
  for (let i = 1; i < kids.length; i++) expect(kids[i].top).toBeGreaterThanOrEqual(kids[i - 1].bottom - 0.5);
  for (const row of document.querySelectorAll('.ai-list .ai-row')) {
    expect(row.getBoundingClientRect().height).toBeGreaterThanOrEqual(28);
  }
}

beforeEach(() => fill(0));
afterEach(() => page.viewport(1000, 700));

const SCREENS = [
  ['desktop', 1440, 900],
  ['short laptop', 1280, 600],
  ['phone', 390, 844],
  ['phone on its side', 844, 390]
];

describe('ChartAiMenu layout', () => {
  for (const [name, w, h] of SCREENS) {
    for (const n of [1, 8, 60]) {
      for (const state of ['idle', 'cost', 'failed']) {
        test(`${name}, ${n} shortcuts, ${state}`, async () => {
          await page.viewport(w, h);
          fill(n);
          await menu();
          if (state !== 'idle') {
            mock.run = answers[state];
            $('.ai-list .ai-row').click();
            await expect.poll(() => !!$('.ai-cost')).toBe(true);
            await settle();
            expect($('.ai-cost').textContent).toContain('$0.0031');
            expect(!!$('.ai-err')).toBe(state === 'failed');
          }
          expectSoundLayout();
          const list = $('.ai-list');
          expect(list.clientHeight).toBeGreaterThanOrEqual(Math.min(3, n) * 28);
          if (n === 60) expect(list.scrollHeight).toBeGreaterThan(list.clientHeight);
          if (n === 1) expect(list.scrollHeight).toBe(list.clientHeight);
          // A sideways phone has no room for an error, a receipt and the list at once: the
          // whole menu scrolls there, and nowhere else.
          if (h === 390 && state === 'failed') {
            $('.ai-pop').scrollTop = 1e6;
            expectInReach('.ai-clear');
          } else {
            expect($('.ai-pop').scrollHeight).toBeLessThanOrEqual($('.ai-pop').clientHeight);
            expectInReach('.ai-head');
            expectInReach('.ai-clear');
            if (state !== 'idle') expectInReach('.ai-stats');
          }
        });
      }
    }
  }

  test('the last shortcut is reached by scrolling the list alone', async () => {
    await page.viewport(1440, 900);
    fill(60);
    await menu();
    const before = box('.ai-clear').top;
    $('.ai-list').scrollTop = 1e6;
    await settle();
    const last = [...document.querySelectorAll('.ai-list .ai-row')].at(-1).getBoundingClientRect();
    expect(last.bottom).toBeLessThanOrEqual(box('.ai-list').bottom + 0.5);
    expect(box('.ai-clear').top).toBe(before);
  });

  test('no shortcut: the note shows, nothing scrolls', async () => {
    await menu();
    expect($('.ai-note')).not.toBeNull();
    expect($('.ai-list')).toBeNull();
    expectSoundLayout();
  });

  test('a pane low on the screen opens its menu upwards', async () => {
    await page.viewport(1440, 900);
    fill(60);
    await menu({ top: 800 });
    expect(box('.ai-pop').bottom).toBeLessThanOrEqual(box('.ai-btn').top);
    expectSoundLayout();
    expectInReach('.ai-head');
    expectInReach('.ai-clear');
  });

  test('the menu follows a window made shorter while open', async () => {
    await page.viewport(1440, 900);
    fill(60);
    await menu();
    await page.viewport(1440, 500);
    await expect.poll(() => box('.ai-pop').bottom <= window.innerHeight).toBe(true);
    expectInReach('.ai-clear');
  });

  test('reopened during a run, the run and its Cancel are in sight', async () => {
    await page.viewport(1440, 900);
    fill(60);
    mock.run = (_, { signal }) =>
      new Promise((_, no) => signal.addEventListener('abort', () => no(new DOMException('aborted', 'AbortError'))));
    await menu();
    [...document.querySelectorAll('.ai-list .ai-row')].at(-1).click();
    await expect.poll(() => !!$('.ai-cancel')).toBe(true);
    $('.ai-btn').click();
    await expect.poll(() => !!$('.ai-pop')).toBe(false);
    $('.ai-btn').click();
    await expect.poll(() => !!$('.ai-cancel')).toBe(true);
    await settle();
    const c = box('.ai-cancel');
    const list = box('.ai-list');
    expect(c.top).toBeGreaterThanOrEqual(list.top - 0.5);
    expect(c.bottom).toBeLessThanOrEqual(list.bottom + 0.5);
    $('.ai-cancel').click();
    await expect.poll(() => !!$('.ai-stats-tag')).toBe(true);
  });
});
