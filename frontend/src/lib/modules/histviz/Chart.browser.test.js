// The Charts candle surface (ECharts) in a real browser: no bar, one candle, a hole in
// the data the pane could not read back, and a pane that is resized. The legend over the
// candles is read as text, the way the user reads it.
import { describe, expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import SizedBox from '../../../test/harness/SizedBox.svelte';
import Chart from './Chart.svelte';

const bars = (rows) => ({
  ts: rows.map((r) => r[0]),
  o: rows.map((r) => r[1]),
  h: rows.map((r) => r[2]),
  l: rows.map((r) => r[3]),
  c: rows.map((r) => r[4]),
  v: rows.map((r) => r[5])
});

const TITLE = { ticker: 'TBTEST', timeframe: '1h', provider: 'binance' };

const chart = (props, width = 900, height = 480) =>
  render(SizedBox, { props: { component: Chart, inner: { title: TITLE, ...props }, width, height } });

const head = (container) => container.querySelector('.chart-host .head');
const flat = (el) => el?.textContent.replace(/\s+/g, ' ').trim() ?? '';
const canvasWidth = (container) => container.querySelector('.chart-host canvas')?.getBoundingClientRect().width;

/** n hourly bars from 2026-03-14T00:00Z: bar i opens at 1000 + i (same formula as testbook). */
const hourly = (n, from = 0) =>
  Array.from({ length: n }, (_, k) => {
    const i = from + k;
    const o = 1000 + i;
    return [new Date(Date.UTC(2026, 2, 14, i)).toISOString(), o, o + 5, o - 3, o + 2, 10 + i];
  });

describe('histviz Chart', () => {
  test('no bar: the legend names the instrument and prints no price', async () => {
    const { container } = await chart({ bars: bars([]) });
    await expect.element(page.getByRole('application')).toBeVisible();
    await expect.poll(() => flat(head(container))).toBe('TBTEST · 1h · binance Volume');
  });

  test('bars not loaded yet (null) render the same empty surface', async () => {
    const { container } = await chart({ bars: null });
    await expect.element(page.getByRole('application')).toBeVisible();
    expect(head(container)).toBeNull();
  });

  test('one candle: the legend reads its open, high, low, close and change', async () => {
    const { container } = await chart({
      bars: bars([['2026-03-14T10:00:00Z', 100.25, 105.5, 98.75, 103.1, 1500]])
    });
    // Change = 103.10 - 100.25 = +2.85, i.e. +2.84% of the open (2.85 / 100.25 = 2.843%).
    await expect
      .poll(() => flat(head(container)))
      .toContain('TBTEST · 1h · binance O100.25 H105.50 L98.75 C103.10 +2.85 (+2.84%) Volume 1.5K');
  });

  test('a falling candle prints a negative change', async () => {
    const { container } = await chart({
      bars: bars([['2026-03-14T10:00:00Z', 50, 51, 40, 45, 10]])
    });
    // With no previous close the change is against the open: 45 - 50 = -5, -10%.
    // Whole-number prices print without decimals.
    // Negatives carry the app's U+2212 minus (format.js), never Intl's hyphen.
    await expect.poll(() => flat(head(container))).toContain('O50 H51 L40 C45 −5 (−10.00%)');
  });

  test('the legend shows the newest bar of a series', async () => {
    const { container } = await chart({ bars: bars(hourly(48)) });
    // Bar 47: open 1047, high 1052, low 1044, close 1049, volume 57. The change is against
    // the previous close (bar 46 closed at 1048): +1, i.e. 1 / 1048 = +0.10%.
    await expect
      .poll(() => flat(head(container)))
      .toContain('O1,047 H1,052 L1,044 C1,049 +1 (+0.10%) Volume 57');
  });

  test('a hole the pane could not read back is marked between its two neighbours', async () => {
    const before = hourly(24);
    const after = hourly(24, 30);
    const { container } = await chart({
      bars: bars([...before, ...after]),
      holes: [{ before: before.at(-1)[0], after: after[0][0], message: 'No bars from 00:00 to 06:00' }]
    });
    await expect.poll(() => container.querySelectorAll('line.hole').length).toBe(1);
    expect(container.querySelector('line.hole title').textContent).toBe('No bars from 00:00 to 06:00');
    // The hole sits half a bar right of the last bar before it, inside the plot.
    const hole = container.querySelector('line.hole');
    const x = Number(hole.getAttribute('x1'));
    expect(x).toBeGreaterThan(0);
    expect(x).toBeLessThan(container.querySelector('.chart-host').getBoundingClientRect().width);
  });

  test('the canvas follows the pane when it is resized, and the legend stays', async () => {
    const screen = await chart({ bars: bars(hourly(48)) }, 900);
    await expect.poll(() => canvasWidth(screen.container)).toBe(900);
    await screen.rerender({ width: 420 });
    await expect.poll(() => canvasWidth(screen.container)).toBe(420);
    await screen.rerender({ width: 1200 });
    await expect.poll(() => canvasWidth(screen.container)).toBe(1200);
    expect(flat(head(screen.container))).toContain('C1,049 +1 (+0.10%)');
  });

  test('an indicator scale prints short, distinct labels, before and after a drag of its scale', async () => {
    // Bars whose range hovers around 1 by a few hundred-thousandths, so the ATR(1) does too.
    const near = hourly(60).map(([ts], i) => {
      const r = 1 + 0.0001 * Math.sin(i / 4) + 1e-6 / 3;
      return [ts, 100, 100 + r / 2, 100 - r / 2, 100, 10];
    });
    const proto = CanvasRenderingContext2D.prototype;
    const { fillText } = proto;
    // A synthetic pointer cannot be captured.
    const { setPointerCapture } = Element.prototype;
    Element.prototype.setPointerCapture = () => {};
    let drawn = [];
    proto.fillText = function (text, ...rest) {
      drawn.push(String(text));
      return fillText.call(this, text, ...rest);
    };
    try {
      const { container } = await chart({
        bars: bars(near),
        instances: [{ id: 1, type: 'atr', visible: true, params: { period: 1 }, style: {} }]
      });
      const labels = () => [...new Set(drawn.filter((s) => /^(0\.99|1$|1\.0)/.test(s)))];
      await expect.poll(() => labels().length).toBeGreaterThan(2);
      const check = () => {
        for (const s of labels()) expect(s.length, s).toBeLessThanOrEqual(8);
      };
      check();
      // 1.0001 and 1.00005 are two ticks: five significant digits made them one.
      expect(labels()).toContain('1.00005');

      const canvas = container.querySelector('.chart-host canvas');
      const b = canvas.getBoundingClientRect();
      const at = (dy) => ({
        clientX: b.left + 20, clientY: b.bottom - 70 + dy, button: 0, buttons: 1, pointerId: 1,
        isPrimary: true, bubbles: true, cancelable: true
      });
      const before = labels().join();
      drawn = [];
      canvas.dispatchEvent(new PointerEvent('pointerdown', at(0)));
      for (const dy of [7, 19, 33]) {
        canvas.dispatchEvent(new PointerEvent('pointermove', at(dy)));
        await new Promise((r) => requestAnimationFrame(r));
      }
      canvas.dispatchEvent(new PointerEvent('pointerup', at(33)));
      await expect.poll(() => labels().length).toBeGreaterThan(1);
      await new Promise((r) => setTimeout(r, 300));
      expect(labels().join()).not.toBe(before);
      check();
    } finally {
      proto.fillText = fillText;
      Element.prototype.setPointerCapture = setPointerCapture;
    }
  });

  describe('alerts from an indicator pane', () => {
    const rsi = (params = {}) => ({ id: 1, type: 'rsi', visible: true, params: { period: 14, ...params }, style: {} });
    // Rising and falling closes, so the RSI has a value between its bounds.
    const wavy = hourly(60).map(([ts], i) => {
      const c = 1000 + 20 * Math.sin(i / 4);
      return [ts, c, c + 3, c - 3, c, 10];
    });
    const setup = async (instances) => {
      const asked = [];
      const { container } = await chart({ bars: bars(wavy), instances, onalertat: (p) => asked.push(p) });
      await expect.poll(() => flat(container)).toContain('RSI 14');
      await expect.poll(() => canvasWidth(container)).toBe(900);
      await new Promise((r) => setTimeout(r, 300));
      return { container, asked };
    };
    /** A point of the indicator pane, which sits at the foot of the chart. */
    const fire = (container, type) => {
      const canvas = container.querySelector('.chart-host canvas');
      const b = canvas.getBoundingClientRect();
      const at = { clientX: b.left + 400, clientY: b.top + b.height - 70, bubbles: true, cancelable: true };
      canvas.dispatchEvent(new MouseEvent(type, at));
    };
    const items = (container) => [...container.querySelectorAll('.plus-menu .pm.alert')];

    test('right click offers the series at the level under the cursor', async () => {
      const { container, asked } = await setup([rsi()]);
      fire(container, 'contextmenu');
      await expect.poll(() => items(container).length).toBe(1);
      expect(flat(items(container)[0])).toContain('RSI 14');
      items(container)[0].click();
      expect(asked).toHaveLength(1);
      expect(asked[0].lhs).toEqual({ kind: 'indicator', indicator: 'rsi', period: 14 });
      expect(asked[0].price).toBeGreaterThanOrEqual(0);
      expect(asked[0].price).toBeLessThanOrEqual(100);
      expect(Number.isFinite(asked[0].last)).toBe(true);
    });

    test('the + follows the crosshair onto the pane and opens the same choice', async () => {
      const { container, asked } = await setup([rsi()]);
      await expect
        .poll(() => {
          fire(container, 'mousemove');
          return container.querySelector('button.plus');
        })
        .not.toBeNull();
      container.querySelector('button.plus').click();
      await expect.poll(() => items(container).length).toBe(1);
      items(container)[0].click();
      expect(asked[0].lhs.indicator).toBe('rsi');
    });

    test('a study on another source is listed, disabled, with the reason', async () => {
      const { container } = await setup([rsi({ source: 'hlc3' })]);
      fire(container, 'contextmenu');
      await expect.poll(() => items(container).length).toBe(1);
      expect(items(container)[0].disabled).toBe(true);
      expect(items(container)[0].title).not.toBe('');
    });

    test('right click on the price pane offers each line of its studies, at the price under the cursor', async () => {
      const ichimoku = { id: 2, type: 'ichimoku', visible: true, params: { conv: 9, base: 26, spanb: 52, disp: 26 }, style: {} };
      const asked = [];
      const { container } = await chart({ bars: bars(wavy), instances: [ichimoku], onalertat: (p) => asked.push(p) });
      await expect.poll(() => canvasWidth(container)).toBe(900);
      await new Promise((r) => setTimeout(r, 300));
      const canvas = container.querySelector('.chart-host canvas');
      const b = canvas.getBoundingClientRect();
      canvas.dispatchEvent(new MouseEvent('contextmenu', { clientX: b.left + 400, clientY: b.top + 120, bubbles: true, cancelable: true }));
      // The price alert, then the four lines the engine reads: the lagging line is left out.
      await expect.poll(() => items(container).length).toBe(5);
      expect(items(container).slice(1).map((x) => flat(x).replace(/ at .*/, ''))).toEqual(
        ['Tenkan', 'Kijun', 'Span A', 'Span B'].map((n) => `Alert: ${n}`)
      );
      items(container)[2].click();
      expect(asked).toHaveLength(1);
      expect(asked[0].lhs).toEqual({ kind: 'indicator', indicator: 'ichimoku_kijun', period: 26 });
      expect(asked[0].price).toBeGreaterThan(900);
    });
  });
});
