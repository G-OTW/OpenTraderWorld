import { describe, expect, it } from 'vitest';
import { fmtCost, indicatorPayload, itemsToDrawings, runReceipt, shortcutBody } from './ai.js';
import { drawTool, translate, moveAnchor } from './drawings.js';

const LAST = Date.UTC(2026, 0, 2);
const H = 3600_000;
const sc = (output_kind, style = {}) => ({
  id: 'sc1',
  name: 'Test',
  output_kind,
  style: { color: '#ff0000', width: 2, size: 8, ...style }
});

describe('itemsToDrawings', () => {
  it('turns levels into horizontal lines from the last bar, with their label', () => {
    const run = { kind: 'levels', items: [{ price: 101.5, label: 'R1' }, { price: 99, label: '' }], last_bar_t: 0 };
    const out = itemsToDrawings(run, sc('levels', { tool: 'hline' }), LAST);
    expect(out).toHaveLength(2);
    expect(out[0]).toMatchObject({ tool: 'hline', a: { x: LAST, y: 101.5 }, b: null, text: 'R1' });
    expect(out[1].text).toBeUndefined();
  });

  it('draws levels as rays when the shortcut says so, and falls back on last_bar_t', () => {
    const run = { kind: 'levels', items: [{ price: 50 }], last_bar_t: LAST };
    const out = itemsToDrawings(run, sc('levels', { tool: 'hray' }));
    expect(out[0]).toMatchObject({ tool: 'hray', a: { x: LAST, y: 50 } });
  });

  it('turns points into dots with a label', () => {
    const run = { kind: 'points', items: [{ t: LAST - H, price: 10, label: 'swing low' }, { t: 'x', price: 3 }] };
    const out = itemsToDrawings(run, sc('points'), LAST);
    expect(out).toHaveLength(1);
    expect(out[0]).toMatchObject({ tool: 'point', a: { x: LAST - H, y: 10 }, text: 'swing low' });
    expect(drawTool('point').points).toBe(1);
  });

  it('turns ohlc into one forecast, bars in time order', () => {
    const run = {
      kind: 'ohlc',
      items: [
        { t: LAST + 2 * H, o: 11, h: 12, l: 10, c: 11.5 },
        { t: LAST + H, o: 10, h: 11, l: 9, c: 11 }
      ]
    };
    const out = itemsToDrawings(run, sc('ohlc'), LAST);
    expect(out).toHaveLength(1);
    expect(out[0].tool).toBe('forecast');
    expect(out[0].a).toEqual({ x: LAST + H, y: 10 });
    expect(out[0].bars.map((k) => k.t)).toEqual([LAST + H, LAST + 2 * H]);
  });

  it('maps drawings onto the tools, skipping a missing anchor or an unknown tool', () => {
    const run = {
      kind: 'drawings',
      items: [
        { tool: 'trend', a: { t: LAST - 5 * H, price: 1 }, b: { t: LAST, price: 2 } },
        { tool: 'fibext', a: { t: 1, price: 1 }, b: { t: 2, price: 2 } },
        { tool: 'text', a: { t: LAST, price: 3 }, text: 'breakout' },
        { tool: 'long', a: { t: 1, price: 1 }, b: { t: 2, price: 2 } },
        { tool: 'channel', a: { t: 1, price: 1 }, b: { t: 2, price: 2 }, c: { t: 2, price: 3 } }
      ]
    };
    const out = itemsToDrawings(run, sc('drawings'), LAST);
    expect(out.map((d) => d.tool)).toEqual(['trend', 'text', 'channel']);
    expect(out[0]).toMatchObject({ a: { x: LAST - 5 * H, y: 1 }, b: { x: LAST, y: 2 } });
    expect(out[1].text).toBe('breakout');
    expect(out[2].c).toEqual({ x: 2, y: 3 });
  });

  it('stamps every drawing with the shortcut id and its style', () => {
    const run = { kind: 'points', items: [{ t: 1, price: 1 }, { t: 2, price: 2 }] };
    const out = itemsToDrawings(run, sc('points'), LAST);
    for (const d of out) {
      expect(d.ai).toBe('sc1');
      expect(d.style).toEqual({ color: '#ff0000', width: 2, size: 8 });
    }
    expect(out[0].id).not.toBe(out[1].id);
  });

  it('returns nothing for empty or missing items', () => {
    expect(itemsToDrawings({ kind: 'levels', items: [] }, sc('levels'), LAST)).toEqual([]);
    expect(itemsToDrawings({ kind: 'ohlc' }, sc('ohlc'), LAST)).toEqual([]);
    expect(itemsToDrawings(null, sc('points'), LAST)).toEqual([]);
  });
});

describe('AI drawings move like the others', () => {
  it('translates a forecast with its bars, and its anchor carries the block', () => {
    const f = { id: 'f', tool: 'forecast', a: { x: 10, y: 5 }, b: null, bars: [{ t: 10, o: 5, h: 6, l: 4, c: 5.5 }] };
    const moved = translate(f, 3, 1);
    expect(moved.a).toEqual({ x: 13, y: 6 });
    expect(moved.bars[0]).toEqual({ t: 13, o: 6, h: 7, l: 5, c: 6.5 });
    expect(moveAnchor(f, 'a', { x: 12, y: 7 }).bars[0].h).toBe(8);
  });
});

describe('indicatorPayload', () => {
  it('keeps the last bars, with nulls for gaps', () => {
    const ts = ['2026-01-01T00:00:00Z', '2026-01-01T01:00:00Z', '2026-01-01T02:00:00Z'];
    const out = indicatorPayload([{ name: 'EMA 2', data: [1, NaN, 3] }, { name: 'empty', data: [null, null, null] }], ts, 2);
    expect(out).toEqual([{ name: 'EMA 2', points: [[Date.parse(ts[1]), null], [Date.parse(ts[2]), 3]] }]);
  });
});

describe('run receipt', () => {
  it('reads an answer and the details of a failed run alike', () => {
    const usage = { input_tokens: 3633, output_tokens: 16000, cost_usd: 0.0031 };
    expect(runReceipt('A', 78, { usage })).toEqual({ name: 'A', secs: 78, input: 3633, output: 16000, cost: 0.0031 });
    expect(runReceipt('A', 2, { usage: { input_tokens: 1, output_tokens: 2, cost_usd: null } }).cost).toBeNull();
    expect(runReceipt('A', 0, null)).toBeNull();
  });

  it('never shows a paid run as free', () => {
    expect(fmtCost(0.0000527)).toBe('<$0.0001');
    expect(fmtCost(0.00128)).toBe('$0.0013');
    expect(fmtCost(0.254)).toBe('$0.25');
  });
});

describe('shortcutBody', () => {
  it('omits an empty max_tokens and keeps only the kind’s style fields', () => {
    const b = shortcutBody({ name: ' A ', prompt: 'p', output_kind: 'points', style: { color: '', width: 1, size: 6, tool: 'hray' }, bars: '300', params: { max_tokens: '' } });
    expect(b.name).toBe('A');
    expect(b.bars).toBe(300);
    expect(b.params).toEqual({});
    expect(b.style.tool).toBeUndefined();
    expect(shortcutBody({ output_kind: 'levels', style: {}, params: { max_tokens: '2048' } }).params).toEqual({ max_tokens: 2048 });
  });
});
