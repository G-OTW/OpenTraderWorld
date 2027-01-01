// The rail's tools on a real chart (ECharts, real pointer gestures): where an object lands, what
// it draws, and what it says when the bars cannot answer.
import { afterEach, describe, expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import SizedBox from '../../../test/harness/SizedBox.svelte';
import Chart from './Chart.svelte';
import DrawToolbar from './DrawToolbar.svelte';
import { DRAW_TOOLS } from './drawings.js';

const T0 = Date.UTC(2026, 2, 14);
const H = 3600000;
const iso = (i) => new Date(T0 + i * H).toISOString();

/** 100 hourly bars climbing one point each, closing one above their open, volume 10. */
const bars = (volume = 10) => {
  const k = Array.from({ length: 100 }, (_, i) => i);
  return {
    ts: k.map(iso),
    o: k.map((i) => 1000 + i),
    h: k.map((i) => 1003 + i),
    l: k.map((i) => 998 + i),
    c: k.map((i) => 1001 + i),
    v: k.map(() => volume)
  };
};
const TITLE = { ticker: 'TBTEST', timeframe: '1h', provider: 'binance' };
const X = (i) => T0 + i * H;
const obj = (tool, a, b, extra = {}) => ({
  id: 'd1',
  tool,
  a: { x: X(a), y: 1001 + a },
  b: b == null ? null : { x: X(b), y: 1001 + b },
  style: { color: '', width: 0 },
  ...(b == null ? {} : { step: H }),
  ...extra
});

const mount = (props) =>
  render(SizedBox, { props: { component: Chart, inner: { title: TITLE, bars: bars(), ...props }, width: 900, height: 480 } });
const labels = (c) => [...c.querySelectorAll('.draw .lab')].map((e) => e.textContent);
const pointsOf = (el) => el.getAttribute('points').split(' ').map((p) => p.split(',').map(Number));

/** A drag on the drawing layer, in fractions of it. */
function drag(svg, from, to) {
  const r = svg.getBoundingClientRect();
  const ev = (type, [x, y]) =>
    svg.dispatchEvent(
      new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, pointerId: 1, clientX: r.left + x * r.width, clientY: r.top + y * r.height })
    );
  svg.setPointerCapture = () => {};
  ev('pointerdown', from);
  ev('pointermove', to);
  ev('pointerup', to);
}

// The chart still has a frame queued after mounting: let it run before the unmount.
afterEach(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));

describe('computed drawings', () => {
  test('anchored VWAP prints the average from its anchor, and its bands', async () => {
    const { container } = await mount({ drawings: [obj('avwap', 50, null, { bands: [1] })] });
    // Typical price of bar i = 1000 + i + 2/3, equal volumes: mean of bars 50..99 = 1075.17,
    // deviation of 50 consecutive integers = sqrt((50^2 - 1) / 12) = 14.43.
    await expect.poll(() => labels(container).length).toBe(3);
    const num = (l) => Number(l.split(' ')[1].replace(/,/g, ''));
    const [mid, up, down] = labels(container).map(num);
    expect(Math.abs(mid - 1075.1667)).toBeLessThan(0.6);
    expect(Math.abs(up - 1089.5977)).toBeLessThan(0.6);
    expect(Math.abs(down - 1060.7357)).toBeLessThan(0.6);
  });

  test('the regression follows the closes: its ends sit on the candles', async () => {
    const line = obj('trend', 10, 80);
    const { container } = await mount({ drawings: [obj('regression', 10, 80), { ...line, id: 'd2' }] });
    await expect.poll(() => labels(container)).toContain('R 1.00');
    // The closes are a straight line, so a trend line through the same two closes is the fit.
    const fit = pointsOf(container.querySelector('.draw .shape polyline'));
    const ref = container.querySelector('.draw .shape:nth-of-type(2) line.hit');
    expect(fit[0][0]).toBeCloseTo(Number(ref.getAttribute('x1')), 1);
    expect(fit[0][1]).toBeCloseTo(Number(ref.getAttribute('y1')), 0);
    expect(fit.at(-1)[0]).toBeCloseTo(Number(ref.getAttribute('x2')), 1);
    expect(fit.at(-1)[1]).toBeCloseTo(Number(ref.getAttribute('y2')), 0);
  });

  test('the same on a log scale', async () => {
    const { container } = await mount({
      settings: { scale: 'log' },
      drawings: [obj('regression', 10, 80), { ...obj('trend', 10, 80), id: 'd2' }]
    });
    await expect.poll(() => labels(container)).toContain('R 1.00');
    const fit = pointsOf(container.querySelector('.draw .shape polyline'));
    const ref = container.querySelector('.draw .shape:nth-of-type(2) line.hit');
    expect(fit.length).toBe(33);
    expect(fit[0][1]).toBeCloseTo(Number(ref.getAttribute('y1')), 0);
    expect(fit.at(-1)[1]).toBeCloseTo(Number(ref.getAttribute('y2')), 0);
  });

  test('a volume profile draws its rows and levels inside its range', async () => {
    const { container } = await mount({ drawings: [obj('frvp', 20, 60)] });
    await expect.poll(() => container.querySelectorAll('.draw rect.hit').length).toBe(24);
    expect(labels(container).map((l) => l.split(' ')[0])).toEqual(['POC', 'VAH', 'VAL']);
    const [poc, vah, val] = labels(container).map((l) => Number(l.split(' ')[1].replace(/,/g, '')));
    expect(val).toBeGreaterThanOrEqual(1018);
    expect(vah).toBeLessThanOrEqual(1063);
    expect(poc).toBeGreaterThan(val);
    expect(poc).toBeLessThan(vah);
  });

  test('a live tick moves the figures without a new series', async () => {
    const b = bars();
    const screen = await mount({ bars: b, drawings: [obj('avwap', 99)] });
    await expect.poll(() => labels(screen.container)[0]).toMatch(/^VWAP 1,100/);
    b.h[99] = b.l[99] = b.c[99] = 1090;
    await screen.rerender({ inner: { title: TITLE, bars: b, tick: 1, drawings: [obj('avwap', 99)] } });
    await expect.poll(() => labels(screen.container)[0]).toMatch(/^VWAP 1,090/);
  });

  test('says why it cannot be read instead of printing a wrong figure', async () => {
    const old = { ...obj('avwap', 0), a: { x: X(-500), y: 1 } };
    const a = await mount({ atHistoryStart: false, drawings: [old] });
    await expect.poll(() => a.container.querySelector('.draw .note')?.textContent).toBe('Anchored VWAP: load older bars to reach its start');
    expect(labels(a.container)).toEqual([]);
    const b = await mount({ bars: bars(0), drawings: [obj('frvp', 20, 60)] });
    await expect.poll(() => b.container.querySelector('.draw .note')?.textContent).toBe('Fixed range volume profile: no volume on these bars');
  });

  test('Renko bricks keep the profile of the real bars', async () => {
    const { container } = await mount({ type: 'renko', brick: 5, drawings: [obj('frvp', 20, 60)] });
    await expect.poll(() => labels(container).map((l) => l.split(' ')[0])).toEqual(['POC', 'VAH', 'VAL']);
  });
});

describe('gestures', () => {
  const draw = async (tool, from, to) => {
    const screen = await mount({ tool });
    await expect.poll(() => screen.container.querySelector('.draw.armed clipPath')).not.toBeNull();
    await new Promise((r) => setTimeout(r, 200));
    const svg = screen.container.querySelector('.draw');
    drag(svg, from, to);
    return { ...screen, svg };
  };

  for (const [tool, sel] of [
    ['ray', 'line.hit'],
    ['extended', 'line.hit'],
    ['regression', 'polyline.hit'],
    ['frvp', 'rect.hit']
  ]) {
    test(`${tool}: one drag places it, selected with two handles`, async () => {
      const { container, svg } = await draw(tool, [0.3, 0.6], [0.6, 0.4]);
      await expect.poll(() => container.querySelectorAll('.draw .handle').length).toBe(2);
      expect(container.querySelector(`.draw ${sel}`)).not.toBeNull();
      expect(svg.classList.contains('armed')).toBe(false);
    });
  }

  for (const tool of ['avwap', 'avp']) {
    test(`${tool}: one click places it`, async () => {
      const { container } = await draw(tool, [0.5, 0.5], [0.5, 0.5]);
      await expect.poll(() => container.querySelectorAll('.draw .handle').length).toBe(1);
      expect(labels(container).length).toBeGreaterThan(0);
    });
  }

  test('a ray runs to the edge, an extended line to both', async () => {
    const ray = await draw('ray', [0.3, 0.6], [0.6, 0.4]);
    await expect.poll(() => ray.container.querySelector('.draw line.hit')).not.toBeNull();
    const clip = ray.container.querySelector('.draw clipPath rect');
    const right = Number(clip.getAttribute('x')) + Number(clip.getAttribute('width'));
    const l = ray.container.querySelector('.draw line.hit');
    expect(Number(l.getAttribute('x2'))).toBeCloseTo(right, 0);
    expect(Number(l.getAttribute('x1'))).toBeGreaterThan(Number(clip.getAttribute('x')) + 50);
    ray.unmount();
    const ext = await draw('extended', [0.3, 0.6], [0.6, 0.4]);
    await expect.poll(() => ext.container.querySelector('.draw line.hit')).not.toBeNull();
    expect(Number(ext.container.querySelector('.draw line.hit').getAttribute('x1'))).toBeCloseTo(Number(clip.getAttribute('x')), 0);
  });

  test('pitchfork: a drag and a click, parallel tines, and its variants on the bar', async () => {
    const { container, svg } = await draw('pitchfork', [0.2, 0.6], [0.35, 0.3]);
    drag(svg, [0.45, 0.65], [0.45, 0.65]);
    await expect.poll(() => container.querySelectorAll('.draw .handle').length).toBe(3);
    const slopes = () =>
      [...container.querySelectorAll('.draw line.hit')].map((l) => {
        const g = (k) => Number(l.getAttribute(k));
        return (g('y2') - g('y1')) / (g('x2') - g('x1'));
      });
    const before = slopes();
    expect(before.length).toBe(3);
    for (const s of before) expect(s).toBeCloseTo(before[0], 6);
    await page.getByRole('button', { name: 'Mod. Schiff' }).click();
    await expect.poll(() => slopes()[0]).not.toBeCloseTo(before[0], 3);
  });

  test('a computed object slides by whole bars and keeps its width', async () => {
    const { container, svg } = await draw('regression', [0.3, 0.6], [0.6, 0.4]);
    await expect.poll(() => container.querySelectorAll('.draw .handle').length).toBe(2);
    const ends = () => {
      const p = pointsOf(container.querySelector('.draw polyline'));
      return [p[0][0], p.at(-1)[0]];
    };
    const [a0, b0] = ends();
    const hit = container.querySelector('.draw polyline.hit');
    const r = svg.getBoundingClientRect();
    const at = (type, x, el) =>
      el.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, pointerId: 1, clientX: r.left + x, clientY: r.top + 200 }));
    at('pointerdown', 400, hit);
    at('pointermove', 340, svg);
    at('pointerup', 340, svg);
    await expect.poll(() => ends()[0]).toBeLessThan(a0 - 40);
    const [a1, b1] = ends();
    expect(b1 - a1).toBeCloseTo(b0 - a0, 3);
  });

  test('the bands toggle from the selection bar', async () => {
    const { container } = await draw('avwap', [0.4, 0.5], [0.4, 0.5]);
    await expect.poll(() => labels(container).length).toBe(1);
    await page.getByRole('button', { name: '2σ' }).click();
    await expect.poll(() => labels(container).length).toBe(3);
    await page.getByRole('button', { name: '2σ' }).click();
    await expect.poll(() => labels(container).length).toBe(1);
  });
});

// Every tool of the rail, with the gesture it is placed with: how many handles the object
// gets, and what it prints.
describe('every tool', () => {
  const Z = [[0.2, 0.7], [0.3, 0.3], [0.4, 0.55], [0.5, 0.2], [0.6, 0.5], [0.7, 0.3], [0.8, 0.7]];
  const drag2 = [[0.3, 0.6], [0.6, 0.35]];
  const CASES = {
    trend: { drag: drag2, handles: 2 },
    ray: { drag: drag2, handles: 2 },
    extended: { drag: drag2, handles: 2 },
    angle: { drag: drag2, handles: 2, text: /^\+\d+\.\d°$/ },
    hline: { clicks: [Z[0]], handles: 1, text: /1,0\d\d/ },
    hray: { clicks: [Z[0]], handles: 1, text: /1,0\d\d/ },
    vline: { clicks: [Z[0]], handles: 1 },
    channel: { drag: drag2, clicks: [[0.5, 0.7]], handles: 3 },
    disjoint: { clicks: Z.slice(0, 4), handles: 4 },
    regression: { drag: drag2, handles: 2, text: /^R 1\.00$/ },
    pitchfork: { drag: drag2, clicks: [[0.5, 0.7]], handles: 3 },
    fib: { drag: drag2, handles: 2, text: /^0\.618 · 1,0/ },
    fibext: { drag: drag2, clicks: [[0.5, 0.7]], handles: 3, text: /^1\.618 · / },
    fibchannel: { drag: drag2, clicks: [[0.5, 0.7]], handles: 3, text: /^0\.618$/ },
    fibtime: { drag: [[0.2, 0.5], [0.25, 0.5]], handles: 2, text: /^13$/ },
    fibfan: { drag: drag2, handles: 2, text: /^0\.382$/ },
    gannfan: { drag: drag2, handles: 2, text: /^1×1$/ },
    gannbox: { drag: drag2, handles: 2, text: /^0\.5 · 1,0/ },
    impulse: { clicks: Z.slice(0, 6), handles: 6, text: /^5$/ },
    correction: { clicks: Z.slice(0, 4), handles: 4, text: /^C$/ },
    xabcd: { clicks: Z.slice(0, 5), handles: 5, text: /^D$/ },
    abcd: { clicks: Z.slice(0, 4), handles: 4, text: /^\d\.\d{3}$/ },
    headshoulders: { clicks: Z, handles: 7, text: /^Right shoulder$/ },
    avwap: { clicks: [Z[2]], handles: 1, text: /^VWAP / },
    frvp: { drag: drag2, handles: 2, text: /^POC / },
    avp: { clicks: [Z[2]], handles: 1, text: /^POC / },
    rect: { drag: drag2, handles: 2 },
    arrow: { drag: drag2, handles: 2 },
    text: { clicks: [Z[2]], type: 'hello', handles: 1, note: 'hello' },
    callout: { drag: drag2, type: 'note', handles: 2, note: 'note' },
    pricelabel: { clicks: [Z[2]], handles: 1, text: /^1,0\d\d$/ },
    path: { clicks: [Z[0], Z[1], Z[2], Z[2]], handles: 3 },
    brush: { drag: drag2, handles: 0 },
    highlighter: { drag: drag2, handles: 0 },
    long: { drag: drag2, handles: 3, text: /R:R 1\.00/ },
    short: { drag: drag2, handles: 3, text: /R:R 1\.00/ },
    ruler: { drag: drag2, handles: 2, text: /bars · / },
    daterange: { drag: drag2, handles: 2, text: /^\d+ bars · \dd \d+h$/ }
  };

  test('none is left out', () => {
    expect(Object.keys(CASES).sort()).toEqual(DRAW_TOOLS.map((t) => t.id).filter((id) => id !== 'cursor').sort());
  });

  for (const scale of ['linear', 'log']) {
    test.each(Object.entries(CASES))(`%s (${scale})`, async (tool, c) => {
      const screen = await mount({ tool, settings: { scale } });
      const { container } = screen;
      await expect.poll(() => container.querySelector('.draw.armed clipPath')).not.toBeNull();
      await new Promise((ok) => setTimeout(ok, 150));
      const svg = container.querySelector('.draw');
      if (c.drag) drag(svg, ...c.drag);
      for (const p of c.clicks ?? []) drag(svg, p, p);
      if (c.type) {
        await expect.poll(() => container.querySelector('.note-input')).not.toBeNull();
        await page.elementLocator(container.querySelector('.note-input')).fill(c.type);
        await userEvent.keyboard('{Enter}');
      }
      await expect.poll(() => container.querySelectorAll('.draw .handle').length).toBe(c.handles);
      expect(container.querySelectorAll('.draw .shape').length).toBe(1);
      expect(svg.classList.contains('armed')).toBe(false);
      if (c.text) expect(labels(container).some((l) => c.text.test(l.trim())), labels(container).join(' | ')).toBe(true);
      if (c.note) expect(container.querySelector('.draw .note').textContent).toBe(c.note);
      expect(svg.innerHTML).not.toMatch(/NaN|Infinity|undefined/);

      // It is grabbed by its own ink and moves with the pointer.
      const ink = () => [...container.querySelectorAll('.draw .shape *')].map((e) => ['points', 'x', 'x1', 'cx', 'y', 'y1'].map((a) => e.getAttribute(a)).join()).join('|');
      const before = ink();
      const r = svg.getBoundingClientRect();
      const at = (type, el, x, y) =>
        el.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, pointerId: 1, clientX: r.left + x, clientY: r.top + y }));
      at('pointerdown', container.querySelector('.draw .shape .hit, .draw .shape .note'), 500, 200);
      at('pointermove', svg, 440, 240);
      at('pointerup', svg, 440, 240);
      await expect.poll(ink).not.toBe(before);

      // Delete removes it.
      await userEvent.keyboard('{Delete}');
      await expect.poll(() => container.querySelectorAll('.draw .shape').length).toBe(0);
    });
  }

  test('the click of the tap that placed an object never presses the bar it opens', async () => {
    const { container } = await mount({ tool: 'hline' });
    await expect.poll(() => container.querySelector('.draw.armed clipPath')).not.toBeNull();
    await new Promise((ok) => setTimeout(ok, 150));
    drag(container.querySelector('.draw'), Z[0], Z[0]);
    await expect.poll(() => container.querySelector('.style-bar .bar-del')).not.toBeNull();
    const del = container.querySelector('.style-bar .bar-del');
    del.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail: 1 }));
    await new Promise((ok) => setTimeout(ok, 50));
    expect(container.querySelectorAll('.draw .shape').length).toBe(1);
    await page.elementLocator(del).click();
    await expect.poll(() => container.querySelectorAll('.draw .shape').length).toBe(0);
  });

  test('Enter ends a path, Escape drops it', async () => {
    const run = async (key) => {
      const s = await mount({ tool: 'path' });
      await expect.poll(() => s.container.querySelector('.draw.armed clipPath')).not.toBeNull();
      await new Promise((ok) => setTimeout(ok, 150));
      const svg = s.container.querySelector('.draw');
      for (const p of Z.slice(0, 3)) drag(svg, p, p);
      await userEvent.keyboard(key);
      return s.container;
    };
    const kept = await run('{Enter}');
    await expect.poll(() => kept.querySelectorAll('.draw .handle').length).toBe(3);
    const gone = await run('{Escape}');
    await expect.poll(() => gone.querySelectorAll('.draw .shape').length).toBe(0);
  });

  test('a retracement level is drawn at the price it prints, on a log scale too', async () => {
    const wide = { ...bars(), h: bars().h.map((v, i) => v + i * 40), c: bars().c.map((v, i) => v + i * 40) };
    const a = { x: X(10), y: 1000 };
    const b = { x: X(60), y: 4000 };
    const half = { id: 'h', tool: 'hline', a: { x: X(10), y: 2500 }, b: null, style: {} };
    const { container } = await mount({ bars: wide, settings: { scale: 'log' }, drawings: [{ id: 'f', tool: 'fib', a, b, style: {} }, half] });
    await expect.poll(() => container.querySelectorAll('.draw .shape').length).toBe(2);
    const y = (sel) => Number(container.querySelector(sel).getAttribute('y1'));
    expect(y('.draw .shape:nth-of-type(1) line:nth-of-type(4)')).toBeCloseTo(y('.draw .shape:nth-of-type(2) line'), 3);
  });
});

describe('rail', () => {
  test('a flyout arms a tool and remembers it, the star pins one', async () => {
    const onprefs = vi.fn();
    await render(DrawToolbar, { onprefs });
    await page.getByRole('button', { name: 'Volume', exact: true }).click();
    await page.getByRole('button', { name: 'Pin to the toolbar: Anchored volume profile' }).click();
    expect(onprefs).toHaveBeenCalledWith({ drawFavorites: ['avp'] });
    await page.getByRole('button', { name: 'Fixed range volume profile', exact: true }).click();
    expect(onprefs).toHaveBeenCalledWith({ drawLast: { volume: 'frvp' } });
    expect(document.querySelector('.flyout')).toBeNull();
  });

  test('keyboard: arrows walk the flyout, Escape closes it on its button', async () => {
    const { container } = await render(DrawToolbar, { last: { lines: 'ray' }, favorites: ['avwap'] });
    expect(container.querySelector('[aria-label="Ray"]')).not.toBeNull();
    expect(container.querySelector('[aria-label="Anchored VWAP"]')).not.toBeNull();
    await page.getByRole('button', { name: 'Lines' }).click();
    await expect.poll(() => document.activeElement.textContent.trim()).toBe('Trend line');
    await userEvent.keyboard('{ArrowDown}');
    expect(document.activeElement.textContent.trim()).toBe('Ray');
    await userEvent.keyboard('{Escape}');
    await expect.poll(() => container.querySelector('.flyout')).toBeNull();
    expect(document.activeElement.getAttribute('aria-label')).toBe('Lines');
  });
});
