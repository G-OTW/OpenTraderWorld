/** The second half of the chart's indicator catalog: the studies a trader expects to find by
 *  name (Ichimoku, session VWAP, Squeeze, WaveTrend, the Bill Williams and Elder sets, …).
 *
 *  `indicators.js` spreads `studies()` into its CATALOG, so this file imports nothing back from
 *  it. The math is the engine's (`$lib/indicators/studyMath.js`, twin of the Rust
 *  `backtest/studies.rs`): what is drawn here is what a strategy or an alert reads.
 *
 *  Outputs follow the catalog contract:
 *  { name, kind: 'line'|'bar'|'scatter', data, color?, dashed?, role?, bounds?, step? }.
 *  The price pane draws lines and dots only, a sub-pane draws lines and bars only. */

import {
  accelerator,
  adl,
  adrPercent,
  alligator,
  alma,
  aroon,
  awesome,
  bandWidth,
  bands,
  chaikinOsc,
  chandelier,
  choppiness,
  cmf,
  cmo,
  connorsRsi,
  coppock,
  darvas,
  dmi,
  dpo,
  elderRay,
  fisher,
  forceIndex,
  fractals,
  halfTrend,
  historicalVol,
  ichimoku,
  impulse,
  kama,
  kst,
  linreg,
  map,
  mayer,
  mcginley,
  percentB,
  pivots,
  ppo,
  qqe,
  rangeFilter,
  raschke310,
  relativeVolume,
  rma,
  sequential,
  sessionVwap,
  sma,
  squeeze,
  ssl,
  stochRsi,
  t3,
  times,
  trendTemplate,
  tsi,
  turtle,
  ultimate,
  utBot,
  vixFix,
  vol,
  vortex,
  waddah,
  waveTrend,
  zigzag,
  zip
} from '$lib/indicators/studyMath.js';

export * from '$lib/indicators/studyMath.js';

// ── Catalog entries ──────────────────────────────────────────────────────────────

const P = (key, label, def, min = 1, max = 500, step = 1) => ({ key, label, default: def, min, max, step });
/** A choice among a few numbered options, stored as its number. */
const O = (key, label, def, options) => ({
  key,
  label,
  default: def,
  min: options[0].value,
  max: options[options.length - 1].value,
  step: 1,
  options
});

const PCT = [0, 100];
const ANCHORS = [
  { value: 1, label: 'Day' },
  { value: 2, label: 'Week' },
  { value: 3, label: 'Month' }
];
const line = (name, data, color = 'accent', extra = null) => ({ name, kind: 'line', data, color, ...extra });
const bar = (name, data, color = 'updown') => ({ name, kind: 'bar', data, color });
const dots = (name, data, color) => ({ name, kind: 'scatter', data, color });
const band = (tag, b, withMid = true) => [
  line(`${tag} up`, b.upper, 'muted', { dashed: true, role: 'upper' }),
  ...(withMid ? [line(`${tag} mid`, b.mid, 'muted', { role: 'mid' })] : []),
  line(`${tag} low`, b.lower, 'muted', { dashed: true, role: 'lower' })
];

/** The entries, given the host catalog's source resolver and source label. `short` is the
 *  name an instance shows in the legend. */
export function studies({ priceSource, srcLabel }) {
  const src = (b, p) => priceSource(b, p.source);
  return [
    // Trend and averages
    {
      type: 'ichimoku',
      short: 'Ichimoku',
      label: 'Ichimoku Cloud',
      kind: 'overlay',
      fillable: true,
      cloud: true,
      params: [P('conv', 'Conversion', 9), P('base', 'Base', 26), P('spanb', 'Span B', 52), P('disp', 'Displacement', 26)],
      compute: (b, p) => {
        const k = ichimoku(b.h, b.l, b.c, p.conv, p.base, p.spanb, p.disp);
        return [
          line('Tenkan', k.tenkan, 'accent'),
          line('Kijun', k.kijun, 'amber'),
          line('Chikou', k.chikou, 'muted'),
          line('Span A', k.spanA, 'green', { role: 'upper' }),
          line('Span B', k.spanB, 'red', { role: 'lower' })
        ];
      }
    },
    {
      type: 'svwap',
      short: 'VWAP',
      label: 'VWAP (session, with bands)',
      kind: 'overlay',
      fillable: true,
      params: [O('anchor', 'Resets every', 1, ANCHORS), P('mult', 'Bands mult', 1, 0, 5, 0.5)],
      compute: (b, p) => {
        const w = sessionVwap(times(b), b.h, b.l, b.c, vol(b), p.anchor, p.mult);
        const mid = line('VWAP', w.vwap, 'amber', { role: 'mid' });
        if (!p.mult) return [mid];
        return [line('VWAP up', w.upper, 'muted', { dashed: true, role: 'upper' }), mid, line('VWAP low', w.lower, 'muted', { dashed: true, role: 'lower' })];
      }
    },
    {
      type: 'rma',
      label: 'RMA (Wilder, SMMA)',
      kind: 'overlay',
      sourceable: true,
      params: [P('period', 'Period', 14)],
      compute: (b, p) => [line(`RMA ${p.period}${srcLabel(p)}`, rma(src(b, p), p.period), 'amber')]
    },
    {
      type: 'kama',
      label: 'KAMA (Kaufman Adaptive MA)',
      kind: 'overlay',
      sourceable: true,
      params: [P('period', 'Period', 10), P('fast', 'Fast', 2), P('slow', 'Slow', 30)],
      compute: (b, p) => [line(`KAMA ${p.period}${srcLabel(p)}`, kama(src(b, p), p.period, p.fast, p.slow), 'accent')]
    },
    {
      type: 'alma',
      label: 'ALMA (Arnaud Legoux MA)',
      kind: 'overlay',
      sourceable: true,
      params: [P('period', 'Period', 9, 2), P('offset', 'Offset', 0.85, 0, 1, 0.05), P('sigma', 'Sigma', 6, 1, 20, 0.5)],
      compute: (b, p) => [line(`ALMA ${p.period}${srcLabel(p)}`, alma(src(b, p), p.period, p.offset, p.sigma), 'green')]
    },
    {
      type: 'lsma',
      label: 'LSMA (Least Squares MA)',
      kind: 'overlay',
      sourceable: true,
      params: [P('period', 'Period', 25, 2)],
      compute: (b, p) => [line(`LSMA ${p.period}${srcLabel(p)}`, linreg(src(b, p), p.period).mid, 'accent')]
    },
    {
      type: 'linreg',
      short: 'LinReg',
      label: 'Linear Regression Channel (rolling)',
      kind: 'overlay',
      sourceable: true,
      fillable: true,
      params: [P('period', 'Period', 100, 2), P('mult', 'Deviation mult', 2, 0.5, 5, 0.5)],
      compute: (b, p) => {
        const r = linreg(src(b, p), p.period);
        return band('LR', {
          mid: r.mid,
          upper: zip(r.mid, r.dev, (m, d) => m + p.mult * d),
          lower: zip(r.mid, r.dev, (m, d) => m - p.mult * d)
        });
      }
    },
    {
      type: 't3',
      label: 'T3 (Tillson)',
      kind: 'overlay',
      sourceable: true,
      params: [P('period', 'Period', 5), P('factor', 'Volume factor', 0.7, 0, 1, 0.05)],
      compute: (b, p) => [line(`T3 ${p.period}${srcLabel(p)}`, t3(src(b, p), p.period, p.factor), 'accent')]
    },
    {
      type: 'mcginley',
      short: 'McGinley',
      label: 'McGinley Dynamic',
      kind: 'overlay',
      sourceable: true,
      params: [P('period', 'Period', 14)],
      compute: (b, p) => [line(`McGinley ${p.period}${srcLabel(p)}`, mcginley(src(b, p), p.period), 'amber')]
    },
    {
      type: 'envelope',
      short: 'Envelope',
      label: 'MA Envelope',
      kind: 'overlay',
      sourceable: true,
      fillable: true,
      params: [P('period', 'Period', 20), P('pct', 'Percent', 10, 0.1, 50, 0.1)],
      compute: (b, p) => {
        const mid = sma(src(b, p), p.period);
        return band('Env', { mid, upper: map(mid, (m) => m * (1 + p.pct / 100)), lower: map(mid, (m) => m * (1 - p.pct / 100)) });
      }
    },
    {
      type: 'alligator',
      short: 'Alligator',
      label: 'Alligator (Bill Williams)',
      kind: 'overlay',
      params: [P('jaw', 'Jaw', 13), P('teeth', 'Teeth', 8), P('lips', 'Lips', 5)],
      compute: (b, p) => {
        const a = alligator(b.h, b.l, p.jaw, p.teeth, p.lips);
        return [line('Jaw', a.jaw, 'accent'), line('Teeth', a.teeth, 'red'), line('Lips', a.lips, 'green')];
      }
    },
    {
      type: 'pivots',
      short: 'Pivots',
      label: 'Pivot Points (Standard, Fibonacci, Camarilla)',
      kind: 'overlay',
      params: [
        O('kind', 'Type', 1, [
          { value: 1, label: 'Standard' },
          { value: 2, label: 'Fibonacci' },
          { value: 3, label: 'Camarilla' }
        ]),
        O('anchor', 'Based on previous', 1, ANCHORS)
      ],
      compute: (b, p) => {
        const lv = pivots(times(b), b.h, b.l, b.c, p.kind, p.anchor);
        const names = ['P', 'R1', 'R2', 'R3', 'S1', 'S2', 'S3'];
        return lv.map((data, i) => line(names[i], data, i === 0 ? 'amber' : i < 4 ? 'red' : 'green', { step: true, dashed: i > 0 }));
      }
    },
    {
      type: 'zigzag',
      short: 'ZigZag',
      label: 'ZigZag',
      kind: 'overlay',
      params: [P('pct', 'Reversal %', 5, 0.1, 50, 0.1)],
      compute: (b, p) => [line(`ZigZag ${p.pct}%`, zigzag(b.h, b.l, p.pct), 'accent')]
    },
    {
      type: 'fractals',
      short: 'Fractals',
      label: 'Fractals (Bill Williams)',
      kind: 'overlay',
      params: [P('n', 'Bars each side', 2, 1, 10)],
      compute: (b, p) => {
        const f = fractals(b.h, b.l, p.n);
        return [dots('Fractal up', f.up, 'green'), dots('Fractal down', f.down, 'red')];
      }
    },
    {
      type: 'darvas',
      short: 'Darvas',
      label: 'Darvas Box',
      kind: 'overlay',
      fillable: true,
      params: [P('period', 'Period', 5, 3, 100)],
      compute: (b, p) => {
        const d = darvas(b.h, b.l, p.period);
        return [line('Box top', d.top, 'green', { step: true, role: 'upper' }), line('Box bottom', d.bottom, 'red', { step: true, role: 'lower' })];
      }
    },
    {
      type: 'turtle',
      short: 'Turtle',
      label: 'Turtle Channels (Dennis)',
      kind: 'overlay',
      fillable: true,
      params: [P('entry', 'Entry breakout', 20), P('exit', 'Exit breakout', 10)],
      compute: (b, p) => {
        const t = turtle(b.h, b.l, p.entry, p.exit);
        return [
          line('Entry high', t.upper, 'green', { role: 'upper' }),
          line('Entry low', t.lower, 'red', { role: 'lower' }),
          line('Exit long', t.exitLong, 'muted', { dashed: true }),
          line('Exit short', t.exitShort, 'muted', { dashed: true })
        ];
      }
    },
    // Stops and trend followers
    {
      type: 'chandelier',
      short: 'Chandelier',
      label: 'Chandelier Exit (LeBeau)',
      kind: 'overlay',
      params: [P('period', 'Period', 22), P('mult', 'ATR mult', 3, 0.5, 10, 0.5)],
      compute: (b, p) => {
        // Only the stop in force is drawn.
        const x = chandelier(b.h, b.l, b.c, p.period, p.mult);
        return [
          line('Long stop', x.long.map((y, i) => (x.dir[i] === 1 ? y : null)), 'green'),
          line('Short stop', x.short.map((y, i) => (x.dir[i] === -1 ? y : null)), 'red')
        ];
      }
    },
    {
      type: 'utbot',
      short: 'UT Bot',
      label: 'UT Bot (ATR trailing stop)',
      kind: 'overlay',
      params: [P('key', 'Key value', 1, 0.1, 20, 0.1), P('period', 'ATR period', 10)],
      compute: (b, p) => {
        const u = utBot(b.h, b.l, b.c, p.key, p.period);
        return [line('UT stop', u.stop, 'amber'), dots('UT buy', u.buy, 'green'), dots('UT sell', u.sell, 'red')];
      }
    },
    {
      type: 'halftrend',
      short: 'HalfTrend',
      label: 'HalfTrend',
      kind: 'overlay',
      params: [P('amp', 'Amplitude', 2, 1, 100)],
      compute: (b, p) => {
        const x = halfTrend(b.h, b.l, b.c, p.amp);
        return [line('HalfTrend up', x.up, 'green'), line('HalfTrend down', x.down, 'red')];
      }
    },
    {
      type: 'ssl',
      label: 'SSL Channel',
      kind: 'overlay',
      params: [P('period', 'Period', 10)],
      compute: (b, p) => {
        const x = ssl(b.h, b.l, b.c, p.period);
        return [line('SSL up', x.up, 'green'), line('SSL down', x.down, 'red')];
      }
    },
    {
      type: 'rangefilter',
      short: 'Range Filter',
      label: 'Range Filter',
      kind: 'overlay',
      sourceable: true,
      fillable: true,
      params: [P('period', 'Period', 100), P('mult', 'Range mult', 3, 0.1, 10, 0.1)],
      compute: (b, p) => band('RF', rangeFilter(src(b, p), p.period, p.mult))
    },
    // Momentum
    {
      type: 'stochrsi',
      short: 'Stoch RSI',
      label: 'Stochastic RSI',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'RSI period', 14), P('stoch', 'Stochastic period', 14), P('ksmooth', '%K smoothing', 3), P('dsmooth', '%D smoothing', 3)],
      compute: (b, p) => {
        const s = stochRsi(src(b, p), p.period, p.stoch, p.ksmooth, p.dsmooth);
        return [line('%K', s.k, 'accent', { bounds: PCT }), line('%D', s.d, 'amber', { bounds: PCT })];
      }
    },
    {
      type: 'dmi',
      label: 'DMI (+DI, -DI, ADX)',
      kind: 'oscillator',
      params: [P('period', 'DI period', 14), P('adx', 'ADX smoothing', 14)],
      compute: (b, p) => {
        const d = dmi(b.h, b.l, b.c, p.period, p.adx);
        return [line('+DI', d.plus, 'green', { bounds: PCT }), line('-DI', d.minus, 'red', { bounds: PCT }), line('ADX', d.adx, 'amber', { bounds: PCT })];
      }
    },
    {
      type: 'aroon',
      short: 'Aroon',
      label: 'Aroon',
      kind: 'oscillator',
      params: [P('period', 'Period', 14)],
      compute: (b, p) => {
        const a = aroon(b.h, b.l, p.period);
        return [line('Aroon up', a.up, 'green', { bounds: PCT }), line('Aroon down', a.down, 'red', { bounds: PCT })];
      }
    },
    {
      type: 'ao',
      label: 'Awesome Oscillator (Bill Williams)',
      kind: 'oscillator',
      params: [P('fast', 'Fast', 5), P('slow', 'Slow', 34)],
      compute: (b, p) => [bar('AO', awesome(b.h, b.l, p.fast, p.slow))]
    },
    {
      type: 'accelerator',
      short: 'AC',
      label: 'Accelerator Oscillator (Bill Williams)',
      kind: 'oscillator',
      params: [P('fast', 'Fast', 5), P('slow', 'Slow', 34)],
      compute: (b, p) => [bar('AC', accelerator(b.h, b.l, p.fast, p.slow))]
    },
    {
      type: 'uo',
      label: 'Ultimate Oscillator (Larry Williams)',
      kind: 'oscillator',
      params: [P('fast', 'Fast', 7), P('mid', 'Middle', 14), P('slow', 'Slow', 28)],
      compute: (b, p) => [line('UO', ultimate(b.h, b.l, b.c, p.fast, p.mid, p.slow), 'accent', { bounds: PCT })]
    },
    {
      type: 'tsi',
      label: 'TSI (True Strength Index)',
      kind: 'oscillator',
      sourceable: true,
      params: [P('slow', 'Long', 25), P('fast', 'Short', 13), P('signal', 'Signal', 13)],
      compute: (b, p) => {
        const t = tsi(src(b, p), p.slow, p.fast, p.signal);
        return [line(`TSI${srcLabel(p)}`, t.tsi, 'accent', { bounds: [-100, 100] }), line('Signal', t.signal, 'amber', { bounds: [-100, 100] })];
      }
    },
    {
      type: 'ppo',
      label: 'PPO (Percentage Price Oscillator)',
      kind: 'oscillator',
      sourceable: true,
      params: [P('fast', 'Fast', 12), P('slow', 'Slow', 26), P('signal', 'Signal', 9)],
      compute: (b, p) => {
        const x = ppo(src(b, p), p.fast, p.slow, p.signal);
        return [bar('Hist', x.hist), line(`PPO${srcLabel(p)}`, x.ppo, 'accent'), line('Signal', x.signal, 'amber')];
      }
    },
    {
      type: 'cmo',
      label: 'CMO (Chande Momentum Oscillator)',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'Period', 9)],
      compute: (b, p) => [line(`CMO ${p.period}${srcLabel(p)}`, cmo(src(b, p), p.period), 'accent', { bounds: [-100, 100] })]
    },
    {
      type: 'fisher',
      short: 'Fisher',
      label: 'Fisher Transform (Ehlers)',
      kind: 'oscillator',
      params: [P('period', 'Period', 9)],
      compute: (b, p) => {
        const f = fisher(b.h, b.l, p.period);
        return [line('Fisher', f.fisher, 'accent'), line('Trigger', f.trigger, 'amber')];
      }
    },
    {
      type: 'vortex',
      short: 'Vortex',
      label: 'Vortex Indicator',
      kind: 'oscillator',
      params: [P('period', 'Period', 14, 2)],
      compute: (b, p) => {
        const x = vortex(b.h, b.l, b.c, p.period);
        return [line('VI+', x.plus, 'green'), line('VI-', x.minus, 'red')];
      }
    },
    {
      type: 'coppock',
      short: 'Coppock',
      label: 'Coppock Curve',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'WMA period', 10), P('long', 'Long ROC', 14), P('short', 'Short ROC', 11)],
      compute: (b, p) => [line(`Coppock${srcLabel(p)}`, coppock(src(b, p), p.period, p.long, p.short), 'accent')]
    },
    {
      type: 'kst',
      label: 'KST (Know Sure Thing, Pring)',
      kind: 'oscillator',
      sourceable: true,
      params: [P('signal', 'Signal', 9)],
      compute: (b, p) => {
        const x = kst(src(b, p), p.signal);
        return [line(`KST${srcLabel(p)}`, x.kst, 'accent'), line('Signal', x.signal, 'amber')];
      }
    },
    {
      type: 'dpo',
      label: 'DPO (Detrended Price Oscillator)',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'Period', 21, 2)],
      compute: (b, p) => [line(`DPO ${p.period}${srcLabel(p)}`, dpo(src(b, p), p.period), 'accent')]
    },
    {
      type: 'connorsrsi',
      short: 'CRSI',
      label: 'Connors RSI',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'RSI period', 3), P('streak', 'Streak period', 2), P('rank', 'Rank period', 100, 2)],
      compute: (b, p) => [line(`CRSI${srcLabel(p)}`, connorsRsi(src(b, p), p.period, p.streak, p.rank), 'accent', { bounds: PCT })]
    },
    {
      type: 'raschke310',
      short: '3/10',
      label: '3/10 Oscillator (Raschke)',
      kind: 'oscillator',
      sourceable: true,
      params: [P('fast', 'Fast', 3), P('slow', 'Slow', 10), P('signal', 'Signal', 16)],
      compute: (b, p) => {
        const x = raschke310(src(b, p), p.fast, p.slow, p.signal);
        return [bar('Hist', x.hist), line(`3/10${srcLabel(p)}`, x.fast, 'accent'), line('Slow', x.slow, 'amber')];
      }
    },
    {
      type: 'wavetrend',
      short: 'WaveTrend',
      label: 'WaveTrend',
      kind: 'oscillator',
      params: [P('channel', 'Channel', 10), P('average', 'Average', 21)],
      compute: (b, p) => {
        const w = waveTrend(b.h, b.l, b.c, p.channel, p.average);
        return [line('WT1', w.wt1, 'accent'), line('WT2', w.wt2, 'amber', { dashed: true })];
      }
    },
    {
      type: 'qqe',
      label: 'QQE',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'RSI period', 14), P('smooth', 'Smoothing', 5), P('factor', 'Factor', 4.236, 0.1, 20, 0.001)],
      compute: (b, p) => {
        const q = qqe(src(b, p), p.period, p.smooth, p.factor);
        return [line(`QQE${srcLabel(p)}`, q.line, 'accent', { bounds: PCT }), line('Trailing', q.trail, 'amber', { dashed: true, bounds: PCT })];
      }
    },
    {
      type: 'squeeze',
      short: 'Squeeze',
      label: 'Squeeze Momentum (TTM Squeeze)',
      kind: 'oscillator',
      params: [P('period', 'Period', 20, 2), P('mult', 'Bollinger mult', 2, 0.5, 5, 0.1), P('kc', 'Keltner mult', 1.5, 0.5, 5, 0.1)],
      compute: (b, p) => {
        const s = squeeze(b.h, b.l, b.c, p.period, p.mult, p.kc);
        return [bar('Momentum', s.momentum), line('Squeeze on', s.on.map((x) => (x ? 0 : null)), 'amber')];
      }
    },
    {
      type: 'waddah',
      short: 'WAE',
      label: 'Waddah Attar Explosion',
      kind: 'oscillator',
      params: [P('sens', 'Sensitivity', 150, 1, 1000), P('fast', 'Fast', 20), P('slow', 'Slow', 40), P('period', 'Channel period', 20), P('mult', 'Channel mult', 2, 0.5, 5, 0.5)],
      compute: (b, p) => {
        const w = waddah(b.c, p.sens, p.fast, p.slow, p.period, p.mult);
        return [bar('Trend', w.trend), line('Explosion', w.explosion, 'amber'), line('Explosion (down)', map(w.explosion, (x) => -x), 'amber', { dashed: true })];
      }
    },
    {
      type: 'elderray',
      short: 'Elder Ray',
      label: 'Elder Ray (Bull and Bear Power)',
      kind: 'oscillator',
      params: [P('period', 'Period', 13)],
      compute: (b, p) => {
        const e = elderRay(b.h, b.l, b.c, p.period);
        return [line('Bull power', e.bull, 'green'), line('Bear power', e.bear, 'red')];
      }
    },
    {
      type: 'impulse',
      short: 'Impulse',
      label: 'Impulse System (Elder)',
      kind: 'oscillator',
      params: [P('period', 'EMA period', 13), P('fast', 'Fast', 12), P('slow', 'Slow', 26), P('signal', 'Signal', 9)],
      compute: (b, p) => [bar('Impulse', impulse(b.c, p.period, p.fast, p.slow, p.signal))]
    },
    {
      type: 'sequential',
      short: 'Sequential',
      label: 'Sequential counts (DeMark, 9 and 13)',
      kind: 'oscillator',
      params: [],
      compute: (b) => {
        const s = sequential(b.h, b.l, b.c);
        return [bar('Setup', s.setup), line('Countdown', s.countdown, 'amber', { step: true })];
      }
    },
    {
      type: 'trendtemplate',
      short: 'Trend Template',
      label: 'Trend Template (Minervini, daily)',
      kind: 'oscillator',
      params: [P('year', 'Bars in 52 weeks', 252, 50, 400)],
      compute: (b, p) => {
        const score = trendTemplate(b.h, b.l, b.c, p.year);
        return [
          { ...bar('Conditions met', score, 'muted'), bounds: [0, 7] },
          line('All 7 met', score.map((x) => (x === 7 ? 7 : null)), 'green', { bounds: [0, 7] })
        ];
      }
    },
    {
      type: 'mayer',
      short: 'Mayer',
      label: 'Mayer Multiple',
      kind: 'oscillator',
      params: [P('period', 'Period', 200)],
      compute: (b, p) => [line(`Mayer ${p.period}`, mayer(b.c, p.period), 'accent')]
    },
    // Volume
    {
      type: 'volma',
      short: 'Vol',
      label: 'Volume with MA',
      kind: 'oscillator',
      params: [P('period', 'Period', 20)],
      compute: (b, p) => [bar('Volume', vol(b), 'muted'), line(`Vol MA ${p.period}`, sma(vol(b), p.period), 'amber')]
    },
    {
      type: 'rvol',
      label: 'RVOL (Relative Volume)',
      kind: 'oscillator',
      params: [P('period', 'Period', 20)],
      compute: (b, p) => [bar(`RVOL ${p.period}`, relativeVolume(vol(b), p.period), 'muted')]
    },
    {
      type: 'cmf',
      label: 'CMF (Chaikin Money Flow)',
      kind: 'oscillator',
      params: [P('period', 'Period', 20)],
      compute: (b, p) => [line(`CMF ${p.period}`, cmf(b.h, b.l, b.c, vol(b), p.period), 'accent', { bounds: [-1, 1] })]
    },
    {
      type: 'adl',
      short: 'A/D',
      label: 'Accumulation/Distribution',
      kind: 'oscillator',
      params: [],
      compute: (b) => [line('A/D', adl(b.h, b.l, b.c, vol(b)), 'accent')]
    },
    {
      type: 'chaikinosc',
      short: 'Chaikin Osc',
      label: 'Chaikin Oscillator',
      kind: 'oscillator',
      params: [P('fast', 'Fast', 3), P('slow', 'Slow', 10)],
      compute: (b, p) => [line('Chaikin Osc', chaikinOsc(b.h, b.l, b.c, vol(b), p.fast, p.slow), 'accent')]
    },
    {
      type: 'forceindex',
      short: 'Force',
      label: 'Force Index (Elder)',
      kind: 'oscillator',
      params: [P('period', 'Period', 13)],
      compute: (b, p) => [line(`Force ${p.period}`, forceIndex(b.c, vol(b), p.period), 'accent')]
    },
    // Volatility
    {
      type: 'bbpercent',
      short: '%B',
      label: 'Bollinger %B',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'Period', 20), P('mult', 'StdDev mult', 2, 0.5, 5, 0.5)],
      compute: (b, p) => [line(`%B ${p.period}${srcLabel(p)}`, percentB(src(b, p), p.period, p.mult), 'accent')]
    },
    {
      type: 'bbwidth',
      short: 'BBW',
      label: 'Bollinger BandWidth',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'Period', 20), P('mult', 'StdDev mult', 2, 0.5, 5, 0.5)],
      compute: (b, p) => [line(`BBW ${p.period}${srcLabel(p)}`, bandWidth(src(b, p), p.period, p.mult), 'accent')]
    },
    {
      type: 'chop',
      label: 'Choppiness Index',
      kind: 'oscillator',
      params: [P('period', 'Period', 14, 2)],
      compute: (b, p) => [line(`CHOP ${p.period}`, choppiness(b.h, b.l, b.c, p.period), 'accent', { bounds: PCT })]
    },
    {
      type: 'hv',
      label: 'Historical Volatility',
      kind: 'oscillator',
      sourceable: true,
      params: [P('period', 'Period', 10, 2), P('year', 'Bars per year', 252, 1, 600000)],
      compute: (b, p) => [line(`HV ${p.period}${srcLabel(p)}`, historicalVol(src(b, p), p.period, p.year), 'accent')]
    },
    {
      type: 'vixfix',
      short: 'Vix Fix',
      label: 'Williams Vix Fix',
      kind: 'oscillator',
      params: [P('period', 'Period', 22), P('bb', 'Band period', 20), P('mult', 'Band mult', 2, 0.5, 5, 0.5)],
      compute: (b, p) => {
        const w = vixFix(b.c, b.l, p.period);
        return [bar('Vix Fix', w, 'muted'), line('Upper band', bands(w, p.bb, p.mult).upper, 'amber')];
      }
    },
    {
      type: 'adr',
      label: 'ADR % (Average Daily Range)',
      kind: 'oscillator',
      params: [P('period', 'Period', 20)],
      compute: (b, p) => [line(`ADR% ${p.period}`, adrPercent(b.h, b.l, p.period), 'accent')]
    }
  ];
}
