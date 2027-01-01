import { describe, it, expect } from 'vitest';
import { fmtP, fmtX, fmtPc, fmtTipDate, fmtUtcDay, valueAxis, timeAxis, tooltip, quantPalette, tipBox, pctTip } from './charts.js';

// The number formatters follow the browser locale (Intl), so expectations are built from it.
const dec = (1.5).toLocaleString().charAt(1);

describe('quant number formatters', () => {
  it('writes a fraction as a percent with the true minus and no space', () => {
    expect(fmtPc(-0.0035, 2)).toBe(`−0${dec}35%`);
    expect(fmtPc(0.451, 1)).toBe(`45${dec}1%`);
  });

  it('keeps fixed decimals with the true minus', () => {
    expect(fmtX(-1.5, 2)).toBe(`−1${dec}50`);
    expect(fmtX(0.202, 3)).toBe(`0${dec}202`);
  });

  it('spells out the p-value floor', () => {
    expect(fmtP(0.00001)).toBe(`< 0${dec}0001`);
    expect(fmtP(0.005)).toBe(`0${dec}0050`);
    expect(fmtP(0.25)).toBe(`0${dec}250`);
  });

  it('gives a dash for a missing value', () => {
    for (const f of [fmtP, fmtX, fmtPc]) {
      expect(f(null)).toBe('−');
      expect(f(Number.NaN)).toBe('−');
    }
  });
});

describe('quant tooltip dates', () => {
  it('never shows the raw ISO string and labels UTC', () => {
    const s = fmtTipDate(Date.UTC(2026, 4, 27, 3, 45));
    expect(s).not.toMatch(/T03:45/);
    expect(s).toMatch(/UTC$/);
    expect(s).toMatch(/03:45/);
  });

  it('leaves the time out on a midnight bar', () => {
    expect(fmtTipDate(Date.UTC(2026, 4, 27))).not.toMatch(/00:00/);
  });

  it('formats a bar day in UTC', () => {
    expect(fmtUtcDay('2026-05-27')).toMatch(/27/);
    expect(fmtUtcDay('')).toBe('');
  });
});

describe('quant chart helpers', () => {
  const p = { border: '#e', dim: '#d', mono: 'mono', gridLine: '#g', surface: '#s', text: '#t', muted: '#m' };

  it('draw as before without the V2 palette', () => {
    expect(valueAxis(p).axisLabel).toEqual({ color: '#d', fontFamily: 'mono', fontSize: 10 });
    expect(tooltip(p).backgroundColor).toBe('#s');
    expect(tooltip(p, { trigger: 'item' }).trigger).toBe('item');
    expect(timeAxis(p, { min: 1 }).min).toBe(1);
  });

  it('leave the palette alone outside the Quant page', () => {
    expect(quantPalette(p, null)).toBe(p);
  });

  it('draw the V2 style with the V2 palette and keep the caller extras', () => {
    const v = { ...p, v2: true, band: '#b', onBand: '#o', onBandMuted: '#om', grid: '#cg', axis: '#ax', hair: '#h', sans: 'sans' };
    const ax = valueAxis(v, { axisLabel: { formatter: '{value}%' }, scale: true });
    expect(ax.axisLine.show).toBe(false);
    expect(ax.axisLabel).toMatchObject({ color: '#ax', fontSize: 10.5 });
    // A '{value}%' template becomes a locale tick with the same suffix; the plain style keys lose.
    expect(ax.axisLabel.formatter(-1.5)).toBe(`−1${(1.5).toLocaleString().charAt(1)}5%`);
    const styled = valueAxis(v, { axisLabel: { color: '#d', fontSize: 10 }, name: 'N', nameTextStyle: { color: '#d', fontSize: 10 } });
    expect(styled.axisLabel).toMatchObject({ color: '#ax', fontSize: 10.5 });
    expect(styled.nameTextStyle).toMatchObject({ color: '#ax', fontSize: 11 });
    expect(ax.scale).toBe(true);
    const tt = tooltip(v, { valueFormatter: (x) => `${x}!` });
    expect(tt.backgroundColor).toBe('#b');
    const html = tt.formatter([{ axisType: 'xAxis.time', axisValue: Date.UTC(2026, 0, 2), seriesName: 'A<b>', color: '#c', value: [1, 2], encode: { y: [1] } }]);
    expect(html).toContain('2!');
    expect(html).toContain('A&lt;b&gt;');
    expect(html).toContain('UTC');
    const own = tooltip(v, { formatter: () => 'mine' });
    expect(own.formatter()).toBe('mine');
  });

  it('reads an ISO category as a date and builds escaped rows', () => {
    const v = { ...p, v2: true, band: '#b', onBand: '#o', onBandMuted: '#om', grid: '#cg', axis: '#ax', hair: '#h', sans: 'sans' };
    const html = tooltip(v).formatter([{ axisType: 'xAxis.category', axisValueLabel: '2026-05-27T03:45:00Z', seriesName: 'DD', color: '#c', value: -1 }]);
    expect(html).not.toContain('2026-05-27T');
    expect(html).toContain('UTC');
    const box = tipBox(v, 'h<', [{ color: '#c', name: 'n>', value: '1' }]);
    expect(box).toContain('h&lt;');
    expect(box).toContain('n&gt;');
    expect(tipBox(v, '', [{ name: '', value: '2' }])).not.toContain('margin-bottom');
  });

  it('writes a percent tooltip value per design', () => {
    expect(pctTip({}, 12.34)).toBe('12.34%');
    expect(pctTip({ v2: true }, 12.345, 2, true)).toBe(`+12${(1.5).toLocaleString().charAt(1)}35%`);
    expect(pctTip({ v2: true }, null)).toBe('−');
  });
});
