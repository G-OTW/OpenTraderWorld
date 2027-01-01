import { describe, expect, it } from 'vitest';
import { conditionLabel, conditionMessage, operandLabel } from './alertText.js';

const t = (k, v) => (v ? `${k}${JSON.stringify(v)}` : k);
const library = [
  {
    id: 'row',
    name: 'Signals',
    kind: 'script',
    meta: {
      plots: [
        { title: 'price', causal: true },
        { title: 'Up', causal: true, condition: true, message: 'went up' },
        { title: 'alert #1', causal: true, condition: true, freq: 'once_per_bar' }
      ]
    }
  }
];
const fires = (plot) => ({ op: 'fires', lhs: { kind: 'custom_indicator', id: 'row', plot }, rhs: { kind: 'const', value: 0 } });

describe('a script alert condition', () => {
  it('reads as the script and its condition', () => {
    expect(conditionLabel(fires('Up'), library, t)).toBe('Signals: Up');
    expect(conditionLabel(fires('alert #1'), library, t)).toBe('Signals: alert #1');
    // A plot compared with a level still reads as a comparison.
    const above = { op: 'above', lhs: { kind: 'custom_indicator', id: 'row', plot: 'price' }, rhs: { kind: 'const', value: 5 } };
    expect(conditionLabel(above, library, t)).toBe(`${operandLabel(above.lhs, library, t)} histviz.alerts.opAbove 5`);
  });

  it('shows its alertcondition message in the list', () => {
    expect(conditionMessage(fires('Up'), library)).toBe('went up');
    // alert() says its message per bar: nothing fixed to show.
    expect(conditionMessage(fires('alert #1'), library)).toBe('');
    expect(conditionMessage({ ...fires('Up'), op: 'above' }, library)).toBe('');
    expect(conditionMessage(fires('Up'), [])).toBe('');
  });
});
