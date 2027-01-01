import { describe, it, expect } from 'vitest';
import { boldParts } from './boldParts.js';

describe('boldParts', () => {
  it('turns paired markers into bold runs', () => {
    expect(boldParts('An API key with **Enable Reading**, plus **Trading** only')).toEqual([
      { text: 'An API key with ', bold: false },
      { text: 'Enable Reading', bold: true },
      { text: ', plus ', bold: false },
      { text: 'Trading', bold: true },
      { text: ' only', bold: false }
    ]);
  });
  it('keeps plain text and empty input as one run', () => {
    expect(boldParts('plain')).toEqual([{ text: 'plain', bold: false }]);
    expect(boldParts(null)).toEqual([{ text: '', bold: false }]);
  });
  it('leaves an unpaired marker literal', () => {
    expect(boldParts('a **b** c **d')).toEqual([
      { text: 'a ', bold: false },
      { text: 'b', bold: true },
      { text: ' c ', bold: false },
      { text: '**d', bold: false }
    ]);
  });
});
