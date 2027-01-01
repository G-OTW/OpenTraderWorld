import { describe, expect, test } from 'vitest';
import { fmtScaleTick } from './format.js';

const num = (v, d = 10) => v.toLocaleString(undefined, { maximumFractionDigits: d });

describe('fmtScaleTick', () => {
  test('neighbouring ticks keep distinct labels', () => {
    const ticks = [0.99985, 0.9999, 0.99995, 1, 1.00005, 1.0001];
    expect(ticks.map((v) => fmtScaleTick(v, 0.0003))).toEqual(ticks.map((v) => num(v)));
  });

  test('a raw float is cut to the scale step', () => {
    expect(fmtScaleTick(0.9998002126144467, 0.0003)).toBe(num(0.9998));
    expect(fmtScaleTick(0.1 + 0.2, 1)).toBe(num(0.3));
    expect(fmtScaleTick(61234.56789, 5000)).toBe(num(61235));
  });

  test('zero has no sign, a negative carries the app minus', () => {
    expect(fmtScaleTick(-1e-17, 1)).toBe('0');
    expect(fmtScaleTick(-0, 1)).toBe('0');
    expect(fmtScaleTick(-20, 100)).toBe('−20');
  });

  test('tiny values are compact and stay distinct', () => {
    expect(fmtScaleTick(0.0000012, 0.000001)).toBe('0.0₅12');
    expect(fmtScaleTick(0.0000014, 0.000001)).toBe('0.0₅14');
  });

  test('no span or no value', () => {
    expect(fmtScaleTick(NaN, 1)).toBe('');
    expect(fmtScaleTick(1 / 3, NaN).length).toBeLessThan(6);
  });
});
