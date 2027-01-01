import { describe, it, expect } from 'vitest';
import {
  folderTree,
  folderOptions,
  sortStudies,
  studyDatasets,
  pendingByUniverse,
  blockedItems,
  basketItems,
  scopeOf,
  scopeActive,
  arityRange,
  checkArity,
  toggleSelection,
  enumOptions,
  paramDefaults,
  buildParams,
  isFlatTable,
  tableColumns,
  classifyResult,
  viewerKind,
  parseDelimited,
  sheetColumns,
  sheetDelimiter,
  groupLinks,
  tempName,
  isLiveStatus,
  holdsAgentSlot,
  runControls,
  canStartAgent,
  runDurationMs,
  sumUsage,
  effectiveModel,
  normalizeAgentEvent,
  initFeed,
  reduceFeed,
  reduceFeedAll,
  pushLocal,
  dropPending,
  waitsForAnswer,
  AGENT_DEFAULTS,
  settingsToForm,
  formToSettings,
  compactPlaceholder,
  agentBadge,
  graphTypesIn,
  filterGraph,
  laneLayout,
  nodeLanes,
  mergeDatasets,
  LANES,
  fitView,
  graphTarget,
  graphType,
  changesGraph,
  citeReport,
  linkCitations,
  placeFigures,
  splitFigures,
  buildCodeRequest,
  parseExtraPackages,
  laneOf,
  collapseFiles,
  paramVisible,
  visibleParams,
  splitList,
  keyLabel,
  resolvePath,
  viewOf,
  keyFigures,
  chartData,
  tableRows,
  sortComparison,
  columnSpan,
  cellBar,
  groupRuns,
  runParamEntries,
  runUsage,
  listedUsage,
  arityKey,
  wordKey,
  universeRefErrors,
  BATCH_MAX,
  pluralKey,
  parseIntList,
  formDefaults,
  formVariantOf,
  switchFormVariant,
  nestedErrors,
  weekdayKeys,
  displayValue,
  fundamentalsFixTickers,
  uniqueCategories,
  lineSeries,
  scatterPoints,
  seriesStyle,
  axisDecimals,
  pctDecimals,
  compactNumber,
  fillTemplate,
  labelParams,
  verdictOf,
  currencyOf,
  displayParams,
  displayDatasets,
  assetParts,
  defaultColumns,
  numericCells,
  runModel,
  fieldOf,
  isTickerKey,
  fillPeriods,
  resultNotes,
  rowVerdict,
  verdictTone,
  verdictRank,
  VERDICT_COLUMN,
  comparisonCsv,
  uniqueHeaders,
  sheetCell,
  intListPlaceholder,
  offloadTool,
  shownMetrics,
  SERIES_TOKENS
} from './logic.js';
import { decimalsOf, legendSwatch } from './logic.js';
import { fmtFigure, figureDigits, fmtSpan, datasetLabel, labelOf, wordText, fmtAxis, fmtMoneyShort, verdictText, fillCounts, tc, pctLabel, viewText, saidText, fmtUtc, fmtValue } from './format.js';
import codedTexts from './coded-texts.json';
import { renderMarkdown } from '$lib/modules/agent/markdown.js';
import enPack from '$lib/i18n/en.json';
import frPack from '$lib/i18n/fr.json';
import dePack from '$lib/i18n/de.json';
import esPack from '$lib/i18n/es.json';
import itPack from '$lib/i18n/it.json';
import ptPack from '$lib/i18n/pt.json';
import zhPack from '$lib/i18n/zh.json';

describe('folders', () => {
  const folders = [
    { id: 'b', name: 'Beta', parent_id: null, sort: 1 },
    { id: 'a', name: 'Alpha', parent_id: null, sort: 0 },
    { id: 'a1', name: 'Child', parent_id: 'a', sort: 0 },
    { id: 'o', name: 'Orphan', parent_id: 'gone', sort: 5 }
  ];
  it('nests by parent, sorts by sort, keeps orphans at the root', () => {
    const tree = folderTree(folders);
    expect(tree.map((f) => f.id)).toEqual(['a', 'b', 'o']);
    expect(tree[0].children.map((f) => f.id)).toEqual(['a1']);
  });
  it('flattens in tree order with depth', () => {
    expect(folderOptions(folders)).toEqual([
      { id: 'a', name: 'Alpha', depth: 0 },
      { id: 'a1', name: 'Child', depth: 1 },
      { id: 'b', name: 'Beta', depth: 0 },
      { id: 'o', name: 'Orphan', depth: 0 }
    ]);
  });
});

describe('studies', () => {
  it('sorts by last activity', () => {
    const s = sortStudies([
      { id: 1, updated_at: '2026-01-01T00:00:00Z' },
      { id: 2, updated_at: '2026-03-01T00:00:00Z' }
    ]);
    expect(s.map((x) => x.id)).toEqual([2, 1]);
  });
  it('lists the datasets of the attached universes once, in order', () => {
    const universes = [
      { id: 'u1', name: 'One', items: [{ dataset_id: 'd1' }, { dataset_id: 'd2' }] },
      { id: 'u2', name: 'Two', items: [{ dataset_id: 'd2' }, { dataset_id: 'd3', missing: true }] },
      { id: 'u3', name: 'Detached', items: [{ dataset_id: 'd9' }] }
    ];
    const rows = studyDatasets(universes, ['u2', 'u1', 'nope']);
    expect(rows.map((r) => [r.dataset_id, r.universe])).toEqual([
      ['d2', 'Two'],
      ['d3', 'Two'],
      ['d1', 'One']
    ]);
  });
  it('keys an instrument not downloaded yet by a placeholder and marks it pending', () => {
    const universes = [
      {
        id: 'u1',
        name: 'One',
        items: [
          { id: 'i1', dataset_id: 'd1', state: 'ready', ticker: 'BTC' },
          { id: 'i2', dataset_id: null, state: 'to_download', ticker: 'ETH' }
        ]
      }
    ];
    const rows = studyDatasets(universes, ['u1']);
    expect(rows.map((r) => [r.dataset_id, r.missing, r.pending])).toEqual([
      ['d1', false, false],
      ['item:i2', true, true]
    ]);
    expect([...pendingByUniverse(rows)]).toEqual([['u1', ['i2']]]);
    expect(blockedItems(universes[0], ['i1'])).toEqual([]);
    expect(blockedItems(universes[0]).map((i) => i.id)).toEqual(['i2']);
  });
  it('adds one instrument per picked timeframe, never one the list holds', () => {
    const coords = { connector_id: 'c1', provider: 'binance', asset_type: 'crypto', ticker: 'BTCUSDT' };
    const have = [{ provider: 'binance', asset_type: 'crypto', ticker: 'BTCUSDT', timeframe: '1d' }];
    const out = basketItems([{ coords, tfs: ['1d', '1h'] }, { coords, tfs: ['1h'] }], have);
    expect(out).toEqual([{ connector_id: 'c1', provider: 'binance', asset_type: 'crypto', ticker: 'BTCUSDT', timeframe: '1h' }]);
  });
  it('reads a run scope with every key and tells when it narrows nothing', () => {
    expect(scopeActive(scopeOf({}))).toBe(false);
    expect(scopeActive(scopeOf({ run_scope: { from: '2024-01-01' } }))).toBe(true);
    expect(scopeActive(scopeOf({ run_scope: { filters: { sessions: [{ from: '09:30', to: '16:00' }] } } }))).toBe(true);
  });
});

describe('arity', () => {
  it('maps each arity to a range', () => {
    expect(arityRange('one')).toEqual({ min: 1, max: 1 });
    expect(arityRange('two')).toEqual({ min: 2, max: 2 });
    expect(arityRange('many')).toEqual({ min: 2, max: Infinity });
    expect(arityRange('none')).toEqual({ min: 0, max: 0 });
  });
  it('accepts a selection that fits and names the rule otherwise', () => {
    expect(checkArity('one', 1)).toBeNull();
    expect(checkArity('one', 0)?.key).toBe('lab.arity.needOne');
    expect(checkArity('one', 2)?.key).toBe('lab.arity.needOne');
    expect(checkArity('two', 2)).toBeNull();
    expect(checkArity('two', 3)?.key).toBe('lab.arity.needTwo');
    expect(checkArity('many', 1)?.key).toBe('lab.arity.needMany');
    expect(checkArity('many', 12)).toBeNull();
    expect(checkArity('none', 0)).toBeNull();
    expect(checkArity('none', 1)?.key).toBe('lab.arity.needNone');
  });
  it('toggles in click order and keeps within the arity', () => {
    expect(toggleSelection([], 'a', 'one')).toEqual(['a']);
    expect(toggleSelection(['a'], 'b', 'one')).toEqual(['b']);
    expect(toggleSelection(['a', 'b'], 'c', 'two')).toEqual(['b', 'c']);
    expect(toggleSelection(['a', 'b'], 'a', 'two')).toEqual(['b']);
    expect(toggleSelection(['a', 'b'], 'c', 'many')).toEqual(['a', 'b', 'c']);
    expect(toggleSelection([], 'a', 'none')).toEqual([]);
  });
});

describe('params', () => {
  const params = [
    { key: 'confidence', type: 'number', required: false, default: 0.95 },
    { key: 'states', type: 'integer', required: true, default: 2 },
    { key: 'log', type: 'bool', required: false, default: true },
    { key: 'flag', type: 'bool', required: false },
    { key: 'measure', type: 'enum', required: false, default: null, options: ['auto', 'stored', '1w'] },
    { key: 'from', type: 'string', required: false },
    { key: 'win_rate', type: 'number', required: true }
  ];
  it('builds defaults from the catalog', () => {
    expect(paramDefaults(params)).toEqual({
      confidence: 0.95,
      states: 2,
      log: true,
      flag: false,
      measure: '',
      from: '',
      win_rate: ''
    });
  });
  it('normalises enum options given as strings or objects', () => {
    expect(enumOptions({ options: ['a'] })).toEqual([{ value: 'a', labelKey: null, label: 'a' }]);
    expect(enumOptions({ options: [{ value: 'x', label_key: 'k' }] })[0]).toMatchObject({ value: 'x', labelKey: 'k' });
  });
  it('flags a missing required value and leaves empty optional ones out', () => {
    const { body, errors } = buildParams(params, paramDefaults(params));
    expect(errors).toEqual({ win_rate: 'lab.param.err.required' });
    expect(body).toEqual({ confidence: 0.95, states: 2, log: true, flag: false });
  });
  it('parses numbers, refuses a fraction for an integer and an unknown option', () => {
    const { body, errors } = buildParams(params, {
      confidence: '0.99',
      states: '2.5',
      measure: 'daily',
      from: ' 2024-01-01 ',
      win_rate: 'abc'
    });
    expect(body.confidence).toBe(0.99);
    expect(body.from).toBe('2024-01-01');
    expect(errors).toEqual({
      states: 'lab.param.err.integer',
      measure: 'lab.param.err.option',
      win_rate: 'lab.param.err.number'
    });
  });
  it('refuses a negative whole number', () => {
    expect(buildParams(params, { states: -1, win_rate: 1 }).errors).toEqual({ states: 'lab.param.err.integer' });
  });
  it('sends a valid form as typed values', () => {
    const { body, errors } = buildParams(params, { states: 3, measure: '1w', win_rate: '0.55', log: false });
    expect(errors).toEqual({});
    expect(body).toEqual({ states: 3, measure: '1w', win_rate: 0.55, log: false, flag: false });
  });
});

describe('result classification', () => {
  it('recognises flat tables', () => {
    expect(isFlatTable([{ a: 1, b: 'x' }, { a: 2, c: null }])).toBe(true);
    expect(isFlatTable([])).toBe(false);
    expect(isFlatTable([1, 2])).toBe(false);
    expect(isFlatTable([{ a: [1] }])).toBe(false);
    expect(tableColumns([{ a: 1, b: 2 }, { c: 3, a: 4 }])).toEqual(['a', 'b', 'c']);
  });
  it('splits scalars, tables, nested objects and the rest', () => {
    const result = {
      ticker: 'SPY',
      timeframe: '1d',
      result: {
        sharpe: 1.2,
        max_drawdown: -0.31,
        curve: [1, 2, 3],
        trades: [{ id: 1, pnl: 2.5 }],
        deep: { a: { b: { c: { d: 1 } } } }
      }
    };
    const s = classifyResult(result);
    expect(s[0].path).toEqual([]);
    expect(s[0].tiles.map((t) => t.key)).toEqual(['ticker', 'timeframe']);
    const inner = s.find((x) => x.path.join('.') === 'result');
    expect(inner.tiles).toEqual([
      { key: 'sharpe', value: 1.2 },
      { key: 'max_drawdown', value: -0.31 }
    ]);
    expect(inner.tables[0]).toMatchObject({ key: 'trades', columns: ['id', 'pnl'] });
    expect(inner.tree).toEqual({ curve: [1, 2, 3] });
    // Nested objects become sections down to the depth cap, the rest stays a tree.
    const last = s.at(-1);
    expect(last.path).toEqual(['result', 'deep', 'a']);
    expect(last.tree).toEqual({ b: { c: { d: 1 } } });
  });
  it('handles a bare scalar, a bare table, a bare array and nothing', () => {
    expect(classifyResult(3)[0].tiles).toEqual([{ key: 'value', value: 3 }]);
    expect(classifyResult([{ a: 1 }])[0].tables[0].rows).toEqual([{ a: 1 }]);
    expect(classifyResult([[1, 2]])[0].tree).toEqual([[1, 2]]);
    expect(classifyResult(undefined)).toEqual([]);
    expect(classifyResult({})).toEqual([]);
  });
});

describe('viewerKind', () => {
  it('follows the sniffed mime, parameters and case ignored', () => {
    expect(viewerKind('image/png')).toBe('image');
    expect(viewerKind('IMAGE/JPEG')).toBe('image');
    expect(viewerKind('application/pdf')).toBe('pdf');
    expect(viewerKind('text/html; charset=utf-8')).toBe('html');
    expect(viewerKind('text/markdown')).toBe('markdown');
    expect(viewerKind('text/csv')).toBe('csv');
    expect(viewerKind('text/tab-separated-values')).toBe('tsv');
    expect(viewerKind('application/json')).toBe('json');
    expect(viewerKind('application/ld+json')).toBe('json');
    expect(viewerKind('text/plain')).toBe('text');
  });
  it('never shows svg as an image', () => {
    expect(viewerKind('image/svg+xml')).toBe('text');
  });
  it('falls back to a download for anything else', () => {
    expect(viewerKind('application/octet-stream')).toBe('binary');
    expect(viewerKind('application/zip')).toBe('binary');
    expect(viewerKind('')).toBe('binary');
    expect(viewerKind(null)).toBe('binary');
  });
});

describe('parseDelimited', () => {
  it('splits a plain csv into header and rows', () => {
    const r = parseDelimited('a,b\n1,2\n3,4\n');
    expect(r.header).toEqual(['a', 'b']);
    expect(r.rows).toEqual([['1', '2'], ['3', '4']]);
    expect(r.total).toBe(2);
    expect(r.truncated).toBe(false);
  });
  it('keeps commas, line breaks and doubled quotes inside quoted fields', () => {
    const r = parseDelimited('name,note\r\n"Smith, J","line 1\nline 2"\r\n"say ""hi""",x');
    expect(r.rows).toEqual([
      ['Smith, J', 'line 1\nline 2'],
      ['say "hi"', 'x']
    ]);
  });
  it('parses tsv with the tab delimiter', () => {
    const r = parseDelimited('a\tb\n1,5\t2', '\t');
    expect(r.header).toEqual(['a', 'b']);
    expect(r.rows).toEqual([['1,5', '2']]);
  });
  it('drops a byte order mark and blank lines, pads short rows', () => {
    const r = parseDelimited('\uFEFFa,b,c\n\n1\n');
    expect(r.header).toEqual(['a', 'b', 'c']);
    expect(r.rows).toEqual([['1', '', '']]);
  });
  it('caps the rows and says so', () => {
    const text = 'n\n' + Array.from({ length: 2500 }, (_, i) => i).join('\n');
    const r = parseDelimited(text);
    expect(r.rows).toHaveLength(2000);
    expect(r.total).toBe(2500);
    expect(r.truncated).toBe(true);
    expect(r.rows[1999]).toEqual(['1999']);
  });
  it('reads empty text as an empty sheet', () => {
    expect(parseDelimited('')).toEqual({ header: [], rows: [], total: 0, truncated: false });
  });
});

describe('sheetColumns', () => {
  it('names blank headers and covers extra cells', () => {
    expect(sheetColumns(['a', ' '], [['1', '2', '3']])).toEqual([
      { key: '0', label: 'a' },
      { key: '1', label: '#2' },
      { key: '2', label: '#3' }
    ]);
  });
});

describe('groupLinks', () => {
  it('groups by module, modules and labels in order', () => {
    const g = groupLinks([
      { id: 1, module: 'scanner', label: 'Zeta' },
      { id: 2, module: 'editor', label: 'Notes' },
      { id: 3, module: 'scanner', label: 'Alpha' }
    ]);
    expect(g.map((x) => x.module)).toEqual(['editor', 'scanner']);
    expect(g[1].links.map((l) => l.id)).toEqual([3, 1]);
  });
  it('reads an empty list as no group', () => {
    expect(groupLinks([])).toEqual([]);
  });
});

describe('tempName', () => {
  it('drops the lab prefix and flags the name temporary', () => {
    expect(tempName('lab:S-0001/Momentum sheet')).toEqual({ name: 'Momentum sheet', code: 'S-0001', temporary: true });
    expect(tempName('lab:abc/a/b')).toEqual({ name: 'a/b', code: 'abc', temporary: true });
  });
  it('leaves other names as they are', () => {
    expect(tempName('Momentum sheet')).toEqual({ name: 'Momentum sheet', code: null, temporary: false });
    expect(tempName('lab:/x')).toEqual({ name: 'lab:/x', code: null, temporary: false });
    expect(tempName('notes lab:abc/x')).toEqual({ name: 'notes lab:abc/x', code: null, temporary: false });
    expect(tempName('lab:abc/')).toEqual({ name: 'lab:abc/', code: null, temporary: false });
    expect(tempName(null)).toEqual({ name: '', code: null, temporary: false });
  });
});

describe('sheetDelimiter', () => {
  it('takes the tab for tsv and the most frequent separator for csv', () => {
    expect(sheetDelimiter('a,b', 'tsv')).toBe('\t');
    expect(sheetDelimiter('date,close\n1,2', 'csv')).toBe(',');
    expect(sheetDelimiter('date;close;vol\n1,5;2;3', 'csv')).toBe(';');
    expect(sheetDelimiter('a\tb\tc', 'csv')).toBe('\t');
    expect(sheetDelimiter('single', 'csv')).toBe(',');
  });
});

describe('agent run status', () => {
  it('streams only the live statuses and holds the slot until ended', () => {
    expect(['running', 'pausing', 'stopping'].every(isLiveStatus)).toBe(true);
    expect(['paused', 'interrupted', 'done', 'stopped', 'error'].some(isLiveStatus)).toBe(false);
    expect(['running', 'pausing', 'paused', 'stopping', 'interrupted'].every(holdsAgentSlot)).toBe(true);
    expect(['done', 'stopped', 'error'].some(holdsAgentSlot)).toBe(false);
  });
  it('allows the buttons each status permits', () => {
    const on = (status) => Object.entries(runControls(status)).filter(([, v]) => v).map(([k]) => k).sort();
    expect(on('running')).toEqual(['pause', 'steer', 'stop']);
    expect(on('pausing')).toEqual(['stop']);
    expect(on('paused')).toEqual(['resume', 'stop']);
    expect(on('stopping')).toEqual([]);
    expect(on('interrupted')).toEqual(['resume', 'stop']);
    expect(on('done')).toEqual(['continue', 'remove']);
    expect(on('stopped')).toEqual(['continue', 'remove']);
    expect(on('error')).toEqual(['remove']);
    expect(on(undefined)).toEqual([]);
  });
  it('starts only when no run holds the study agent', () => {
    expect(canStartAgent([])).toBe(true);
    expect(canStartAgent([{ status: 'done' }, { status: 'error' }])).toBe(true);
    expect(canStartAgent([{ status: 'done' }, { status: 'interrupted' }])).toBe(false);
    expect(canStartAgent([{ status: 'paused' }])).toBe(false);
  });
  it('measures a run up to its end or now', () => {
    const started_at = '2026-01-01T00:00:00Z';
    expect(runDurationMs({ started_at, finished_at: '2026-01-01T00:01:00Z' })).toBe(60000);
    expect(runDurationMs({ started_at }, Date.parse('2026-01-01T00:00:05Z'))).toBe(5000);
    expect(runDurationMs({})).toBeNull();
  });
});

describe('agent usage', () => {
  it('sums counts and keeps the cost unknown when no provider reported one', () => {
    const a = { input_tokens: 10, output_tokens: 5, cache_read_tokens: 100, cache_write_tokens: 7, requests: 1, cost_usd: null };
    const b = { input_tokens: 1, output_tokens: 2, cache_read_tokens: 3, cache_write_tokens: 4, requests: 2 };
    expect(sumUsage([a, b, null])).toEqual({
      input_tokens: 11,
      output_tokens: 7,
      cache_read_tokens: 103,
      cache_write_tokens: 11,
      requests: 3,
      cost_usd: null
    });
  });
  it('adds the known costs only', () => {
    expect(sumUsage([{ cost_usd: 0.5 }, { cost_usd: null }, { cost_usd: 0.25 }]).cost_usd).toBeCloseTo(0.75);
    expect(sumUsage([]).cost_usd).toBeNull();
  });
  it('reads the effective model in either shape', () => {
    expect(effectiveModel({ main: 'p · m' }, 'main')).toBe('p · m');
    expect(effectiveModel({ main: { provider_label: 'P', model: 'm' } }, 'main')).toBe('P · m');
    expect(effectiveModel(null, 'main')).toBe('');
  });
});

describe('agent feed', () => {
  const ROOT = 'root';
  const CHILD = 'child';
  const row = (id, kind, data) => ({ id, run_id: data.run_id ?? ROOT, kind, at: null, data });
  const apply = (s, kind, data) => reduceFeed(s, normalizeAgentEvent(kind, data));

  it('normalizes enveloped and bare frames', () => {
    expect(normalizeAgentEvent('x', { id: 3, run_id: ROOT, kind: 'turn', at: 't', data: { text: 'a' } })).toEqual({
      id: 3,
      run_id: ROOT,
      kind: 'turn',
      at: 't',
      data: { text: 'a' }
    });
    const bare = normalizeAgentEvent('delta', { run_id: ROOT, turn: 1, text: 'a' });
    expect(bare.kind).toBe('delta');
    expect(bare.id).toBeNull();
    expect(bare.data.text).toBe('a');
  });

  it('builds the live turn from deltas, then the turn event replaces it', () => {
    let s = initFeed(ROOT);
    s = apply(s, 'delta', { run_id: ROOT, turn: 1, text: 'Hel' });
    s = apply(s, 'thinking', { run_id: ROOT, turn: 1, text: 'hmm' });
    s = apply(s, 'delta', { run_id: ROOT, turn: 1, text: 'lo' });
    expect(s.live).toEqual({ run_id: ROOT, turn: 1, text: 'Hello', thinking: 'hmm' });
    s = apply(s, 'turn', { id: 1, run_id: ROOT, turn: 1, text: 'Hello world' });
    expect(s.live).toBeNull();
    expect(s.items).toHaveLength(1);
    expect(s.items[0]).toMatchObject({ type: 'turn', key: 'e1', text: 'Hello world', thinking: 'hmm', tools: [] });
    // A late delta of a closed turn is ignored.
    s = apply(s, 'delta', { run_id: ROOT, turn: 1, text: 'late' });
    expect(s.live).toBeNull();
  });

  it('attaches tool results to the turn that made the call', () => {
    let s = initFeed(ROOT);
    s = apply(s, 'turn', { id: 1, run_id: ROOT, turn: 1, text: '' });
    s = apply(s, 'tool', { id: 2, run_id: ROOT, tool_use_id: 'tu1', name: 'lab_study', input: {}, result: '{}', is_error: false });
    s = apply(s, 'tool', { id: 3, run_id: ROOT, tool_use_id: 'tu2', name: 'chart', input: {}, result: 'x', is_error: true });
    expect(s.items).toHaveLength(1);
    expect(s.items[0].tools.map((t) => [t.id, t.is_error])).toEqual([
      ['tu1', false],
      ['tu2', true]
    ]);
  });

  it('replays history then the stream without duplicates, and drops out of order ids', () => {
    const history = [
      row(1, 'status', { status: 'running' }),
      row(2, 'turn', { run_id: ROOT, turn: 1, text: 'a' }),
      row(3, 'piece', { run_id: ROOT, piece_id: 'p1', name: 'x.csv', mime: 'text/csv', size: 3, kind: 'export' })
    ];
    let s = reduceFeedAll(initFeed(ROOT), history);
    expect(s.lastId).toBe(3);
    const once = s.items.length;
    // The stream replays from the cursor: an id already applied changes nothing.
    s = reduceFeedAll(s, history);
    expect(s.items).toHaveLength(once);
    s = apply(s, 'link', { id: 5, run_id: ROOT, link_id: 'l1', module: 'scanner', kind: 'hive', object_id: 'h', label: 'H', temporary: true });
    s = apply(s, 'table', { id: 4, run_id: ROOT, table_id: 't1', title: 'T', rows_added: 2 });
    expect(s.lastId).toBe(5);
    expect(s.items.map((i) => i.type)).toEqual(['status', 'turn', 'piece', 'link']);
    expect(s.items[2].piece).toEqual({ id: 'p1', name: 'x.csv', mime: 'text/csv', size: 3, kind: 'export' });
  });

  it('keeps one row per table and per action run, updated in place', () => {
    let s = initFeed(ROOT);
    s = apply(s, 'table', { id: 1, run_id: ROOT, table_id: 't1', title: 'T', rows_added: 0 });
    s = apply(s, 'action_run', { id: 2, run_id: ROOT, action_run_id: 'r1', action_id: 'stats', status: 'running' });
    s = apply(s, 'table', { id: 3, run_id: ROOT, table_id: 't1', title: 'T', rows_added: 5 });
    s = apply(s, 'action_run', { id: 4, run_id: ROOT, action_run_id: 'r1', action_id: 'stats', status: 'done' });
    expect(s.items).toHaveLength(2);
    expect(s.items[0]).toMatchObject({ key: 'e1', rows_added: 5 });
    expect(s.items[1]).toMatchObject({ key: 'e2', status: 'done' });
  });

  it('holds a confirmation until its tool result arrives', () => {
    // The confirm event's own `id` is the tool_use id; its event id is in the envelope.
    let s = reduceFeed(initFeed(ROOT), { id: 7, run_id: ROOT, kind: 'confirm', data: { run_id: ROOT, conversation_id: 'c1', id: 'tu9', method: 'DELETE', path: '/api/x', body: null, destructive: true } });
    expect(waitsForAnswer(s)).toBe(true);
    expect(s.pending.tu9).toMatchObject({ conversation_id: 'c1', method: 'DELETE', destructive: true, child: false });
    s = reduceFeed(s, { id: 8, run_id: ROOT, kind: 'tool', data: { run_id: ROOT, tool_use_id: 'tu9', name: 'otw_write', input: {}, result: 'declined', is_error: true } });
    expect(waitsForAnswer(s)).toBe(false);
  });

  it('drops an expired confirmation and clears them all when the run ends', () => {
    const conf = (id, tu) => ({ id, run_id: ROOT, kind: 'confirm', data: { run_id: ROOT, conversation_id: 'c', id: tu, method: 'POST', path: '/p' } });
    let s = reduceFeed(reduceFeed(initFeed(ROOT), conf(1, 'a')), conf(2, 'b'));
    s = dropPending(s, 'a');
    expect(Object.keys(s.pending)).toEqual(['b']);
    s = reduceFeed(s, { id: 3, run_id: ROOT, kind: 'status', data: { status: 'interrupted' } });
    expect(waitsForAnswer(s)).toBe(false);
    expect(s.status).toBe('interrupted');
  });

  it('records status changes once, local ones without moving the cursor', () => {
    let s = initFeed(ROOT);
    s = reduceFeed(s, { id: 1, kind: 'status', data: { status: 'running' } });
    s = reduceFeed(s, { id: null, kind: 'status', data: { status: 'pausing' } });
    s = reduceFeed(s, { id: 2, kind: 'status', data: { status: 'pausing' } });
    expect(s.lastId).toBe(2);
    expect(s.items.map((i) => i.status)).toEqual(['running', 'pausing']);
  });

  it('keeps a lane per sub-agent and shows its study objects and confirmations', () => {
    let s = initFeed(ROOT);
    s = apply(s, 'subagent', { id: 1, run_id: CHILD, title: 'Scan', status: 'running' });
    s = apply(s, 'delta', { run_id: CHILD, turn: 1, text: 'noise' });
    s = apply(s, 'turn', { id: 2, run_id: CHILD, turn: 1, text: 'x' });
    s = apply(s, 'tool', { id: 3, run_id: CHILD, tool_use_id: 'c1', name: 'lab_study', input: {}, result: '' });
    s = apply(s, 'piece', { id: 4, run_id: CHILD, piece_id: 'p', name: 'n', mime: 'text/plain', size: 1, kind: 'export' });
    s = reduceFeed(s, { id: 5, run_id: CHILD, kind: 'confirm', data: { run_id: CHILD, conversation_id: 'cc', id: 'w', method: 'DELETE', path: '/x' } });
    s = reduceFeed(s, { id: 6, run_id: CHILD, kind: 'status', data: { status: 'done' } });
    s = apply(s, 'subagent', { id: 7, run_id: CHILD, title: 'Scan', status: 'done', summary: 'ok' });
    expect(s.live).toBeNull();
    expect(s.status).toBeNull();
    expect(s.children[CHILD]).toMatchObject({ title: 'Scan', status: 'done', summary: 'ok', turns: 1, tools: 1 });
    expect(s.items.map((i) => i.type)).toEqual(['subagent', 'piece']);
    expect(s.items[1].child).toBe(true);
    expect(waitsForAnswer(s)).toBe(false);
  });

  it('bumps the notes revision, keeps usage and local rows', () => {
    let s = initFeed(ROOT);
    s = apply(s, 'notes', { id: 1, run_id: ROOT, section: 'plan', mode: 'replace' });
    s = apply(s, 'usage', { id: 2, input_tokens: 5, output_tokens: 1, cache_read_tokens: 0, cache_write_tokens: 0, cost_usd: null });
    s = pushLocal(s, { type: 'user', text: 'focus on volume' });
    expect(s.notesRev).toBe(1);
    expect(s.usage).toEqual({ input_tokens: 5, output_tokens: 1, cache_read_tokens: 0, cache_write_tokens: 0, cost_usd: null });
    expect(s.items.at(-1)).toMatchObject({ type: 'user', key: 'l1' });
    expect(s.lastId).toBe(2);
  });
});

describe('agent settings form', () => {
  it('leaves every number empty by default, with the stated placeholders', () => {
    const f = settingsToForm({});
    expect(f.context_tokens).toBe('');
    expect(f.max_output_tokens).toBe('');
    expect(f.reasoning).toBe('');
    expect(f.main).toBeNull();
    expect(f.prompt_cache).toBe(true);
    expect(f.auto_mode).toBe(false);
    expect(AGENT_DEFAULTS).toMatchObject({ context_tokens: 200000, compact_pct: 70, max_tool_rounds: 500, offload_chars: 8000 });
    expect(compactPlaceholder(f)).toBe(140000);
    expect(compactPlaceholder({ context_tokens: '100000' })).toBe(70000);
  });
  it('round trips a settings object and keeps keys it does not edit', () => {
    const base = {
      persona_id: 'p',
      mcp_server_ids: ['s1'],
      main: { provider_id: 'prov', model: 'm' },
      context_tokens: 100000,
      compact_at: 60000,
      reasoning: 'high',
      auto_mode: true,
      params: { top_p: 0.9 },
      future_key: 1
    };
    const { settings, errors } = formToSettings(settingsToForm(base), base);
    expect(errors).toEqual({});
    expect(settings).toEqual({ ...base, prompt_cache: true, memory: true, envelope: 'lab' });
  });
  it('drops empty fields so the server default applies', () => {
    const { settings } = formToSettings(settingsToForm({}));
    expect(settings).toEqual({ prompt_cache: true, auto_mode: false, memory: true, envelope: 'lab' });
  });
  it('reads and writes the envelope, the token only with its own', () => {
    expect(settingsToForm({}).envelope).toBe('lab');
    expect(settingsToForm({ mcp_token_id: 't' }).envelope).toBe('token');
    expect(settingsToForm({ envelope: 'none', mcp_token_id: 't' }).envelope).toBe('none');
    expect(formToSettings({ ...settingsToForm({ mcp_token_id: 't' }), envelope: 'lab' }).settings.mcp_token_id).toBeUndefined();
    expect(formToSettings(settingsToForm({ mcp_token_id: 't' })).settings).toMatchObject({ envelope: 'token', mcp_token_id: 't' });
    expect(formToSettings({ ...settingsToForm({}), envelope: 'token' }).errors.mcp_token_id).toEqual({ key: 'lab.agentSettings.err.token' });
  });
  it('names out of range numbers, a bad threshold and bad params', () => {
    const f = { ...settingsToForm({}), max_tool_rounds: '5', offload_chars: 'abc', compact_at: '250000', params: '[1]', limit_cost_usd: '0' };
    const { errors } = formToSettings(f);
    expect(errors.max_tool_rounds).toEqual({ key: 'lab.agentSettings.err.range', params: { min: '10', max: '10000' } });
    expect(errors.offload_chars.key).toBe('lab.agentSettings.err.range');
    expect(errors.compact_at).toEqual({ key: 'lab.agentSettings.err.compactAt' });
    expect(errors.params).toEqual({ key: 'lab.agentSettings.err.params' });
    expect(errors.limit_cost_usd.key).toBe('lab.agentSettings.err.range');
    expect(formToSettings({ ...settingsToForm({}), limit_cost_usd: '2.5' }).settings.limit_cost_usd).toBe(2.5);
  });
});

describe('study list agent badge', () => {
  it('shows only what asks for attention or is under way', () => {
    expect(agentBadge('running')).toEqual({ tone: 'accent', key: 'lab.agentStatus.running' });
    expect(agentBadge('pausing').key).toBe('lab.agentStatus.running');
    expect(agentBadge('waiting')).toEqual({ tone: 'warn', key: 'lab.agentStatus.waiting' });
    expect(agentBadge('paused').key).toBe('lab.agentStatus.paused');
    expect(agentBadge('interrupted').key).toBe('lab.agentStatus.interrupted');
    for (const s of ['done', 'stopped', 'error', null, undefined]) expect(agentBadge(s)).toBeNull();
  });
});

describe('study graph', () => {
  const U = (n) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
  const node = (id, type, at, extra = {}) => ({ id, type, label: id, status: null, at, ref: { kind: 'x', id }, url: null, temporary: false, broken: false, ...extra });
  const g = {
    nodes: [
      node('table:t', 'table', '2026-01-01T00:00:04Z'),
      node('study:s', 'study', '2026-01-01T00:00:00Z'),
      node('action_run:b', 'action_run', '2026-01-01T00:00:02Z'),
      node('action_run:a', 'action_run', '2026-01-01T00:00:01Z'),
      node('dataset:d', 'dataset', '2026-01-01T00:00:00Z'),
      node('piece:p', 'piece', '2026-01-01T00:00:05Z'),
      node('web_source:w', 'web_source', '2026-01-01T00:00:05Z'),
      node('object:o', 'object', '2026-01-01T00:00:06Z'),
      node('object:lone', 'mystery', '2026-01-01T00:00:07Z')
    ],
    edges: [
      { from: 'study:s', to: 'action_run:a', kind: 'spawned' },
      { from: 'study:s', to: 'action_run:b', kind: 'spawned' },
      { from: 'action_run:a', to: 'dataset:d', kind: 'used' },
      { from: 'action_run:b', to: 'table:t', kind: 'produced' },
      { from: 'action_run:b', to: 'piece:p', kind: 'produced' },
      { from: 'web_source:w', to: 'piece:p', kind: 'produced' },
      { from: 'study:s', to: 'object:o', kind: 'produced' },
      { from: 'study:s', to: 'nowhere', kind: 'used' },
      { from: 'study:s', to: 'object:o', kind: 'produced' }
    ]
  };
  const opts = { nodeW: 100, nodeH: 40, gapX: 50, gapY: 10 };

  it('puts each node in its lane, in time order down the lane', () => {
    const l = laneLayout(g, opts);
    const at = Object.fromEntries(l.nodes.map((n) => [n.id, n]));
    // Inputs, study, runs, outputs: the lanes that hold a node, left to right.
    expect(l.lanes.map((x) => x.lane)).toEqual(['input', 'study', 'run', 'output']);
    expect(at['dataset:d'].lane).toBe('input');
    expect(at['web_source:w'].lane).toBe('input');
    expect(at['study:s'].lane).toBe('study');
    expect(at['action_run:a'].lane).toBe('run');
    // A linked object the study made is an output; one nothing points at, an input.
    expect(at['object:o'].lane).toBe('output');
    expect(at['object:lone'].lane).toBe('input');
    const col = (lane) => l.nodes.filter((x) => x.lane === lane).sort((a, b) => a.y - b.y).map((x) => x.id);
    expect(col('run')).toEqual(['action_run:a', 'action_run:b']);
    expect(col('output')).toEqual(['table:t', 'piece:p', 'object:o']);
    // Columns at fixed places, rows under the lane headers.
    expect(at['study:s'].x).toBe(150);
    expect(at['action_run:a'].y).toBe(28 + 10);
    expect(at['action_run:b'].y).toBe(28 + 10 + 50);
    // The edge to a missing node and the repeated one are dropped.
    expect(l.edges).toHaveLength(7);
    expect(l.width).toBe(4 * 100 + 3 * 50);
    expect(l.height).toBe(28 + 10 + 3 * 50 - 10);
  });

  it('grows down, never sideways, and never wraps a lane into sub-columns', () => {
    const many = {
      nodes: [node('study:s', 'study', '2026-01-01T00:00:00Z'), ...Array.from({ length: 20 }, (_, i) => node(`action_run:${String(i).padStart(2, '0')}`, 'action_run', `2026-01-01T00:01:${String(i).padStart(2, '0')}Z`))],
      edges: Array.from({ length: 20 }, (_, i) => ({ from: 'study:s', to: `action_run:${String(i).padStart(2, '0')}`, kind: 'spawned' }))
    };
    const l = laneLayout(many, opts);
    const runs = l.nodes.filter((n) => n.type === 'action_run');
    expect(new Set(runs.map((n) => n.x)).size).toBe(1);
    expect(runs.map((n) => n.id)).toEqual(runs.map((n) => n.id).sort());
    expect(l.width).toBe(2 * 100 + 50);
    expect(l.height).toBe(28 + 10 + 20 * 50 - 10);
  });

  it('reads sub-runs from who started them, and takes the lane the server sends', () => {
    const sg = {
      nodes: [
        node('study:s', 'study', '1'),
        node('agent_run:a', 'agent_run', '2'),
        node('subagent:b', 'subagent', '3'),
        node('action_run:x', 'action_run', '4'),
        node('action_run:y', 'action_run', '5'),
        node('code_run:z', 'code_run', '6'),
        node('report:r', 'report', '7'),
        node('object:k', 'object', '8', { lane: 'output' })
      ],
      edges: [
        { from: 'study:s', to: 'agent_run:a', kind: 'spawned' },
        { from: 'agent_run:a', to: 'subagent:b', kind: 'spawned' },
        { from: 'subagent:b', to: 'action_run:x', kind: 'spawned' },
        { from: 'study:s', to: 'action_run:y', kind: 'spawned' },
        { from: 'agent_run:a', to: 'code_run:z', kind: 'spawned' },
        { from: 'agent_run:a', to: 'report:r', kind: 'produced' }
      ]
    };
    const lanes = nodeLanes(sg);
    expect(lanes.get('agent_run:a')).toBe('run');
    expect(lanes.get('subagent:b')).toBe('subrun');
    expect(lanes.get('action_run:x')).toBe('subrun');
    expect(lanes.get('action_run:y')).toBe('run');
    expect(lanes.get('code_run:z')).toBe('subrun');
    expect(lanes.get('report:r')).toBe('report');
    expect(lanes.get('object:k')).toBe('output');
    expect(LANES).toEqual(['input', 'study', 'run', 'subrun', 'output', 'report']);
  });

  it('draws straight edges that run through the gaps, never across a node', () => {
    const l = laneLayout(g, opts);
    const at = Object.fromEntries(l.nodes.map((n) => [n.id, n]));
    // Neighbouring lanes: one segment between the facing sides.
    const e = l.edges.find((x) => x.from === 'study:s' && x.to === 'action_run:a');
    expect(e.points).toEqual([
      [at['study:s'].x + 100, at['study:s'].y + 20],
      [at['action_run:a'].x, at['action_run:a'].y + 20]
    ]);
    expect(e.reversed).toBe(false);
    // A run that used a dataset to its left: drawn left to right, the head on the left end.
    const used = l.edges.find((x) => x.from === 'action_run:a' && x.to === 'dataset:d');
    expect(used.reversed).toBe(true);
    // Across lanes (a web source to its piece): through the gap columns and a row gutter.
    const w = l.edges.find((x) => x.from === 'web_source:w');
    expect(w.points).toHaveLength(6);
    const boxes = l.nodes.map((n) => [n.x, n.y, n.x + n.w, n.y + n.h]);
    for (const edge of l.edges) {
      for (let i = 1; i < edge.points.length; i++) {
        const [[x1, y1], [x2, y2]] = [edge.points[i - 1], edge.points[i]];
        // Every segment is straight (horizontal, vertical or one diagonal between neighbours).
        if (edge.points.length > 2) expect(x1 === x2 || y1 === y2).toBe(true);
        // Its middle is inside no node.
        const [mx, my] = [(x1 + x2) / 2, (y1 + y2) / 2];
        expect(boxes.some(([a, b, c, d]) => mx > a && mx < c && my > b && my < d)).toBe(false);
      }
    }
  });

  it('keeps one node per dataset', () => {
    const dg = {
      nodes: [node('dataset:1', 'dataset', '1', { ref: { kind: 'dataset', id: 'D' } }), node('dataset:2', 'dataset', '2', { ref: { kind: 'dataset', id: 'D' } }), node('action_run:a', 'action_run', '3')],
      edges: [
        { from: 'action_run:a', to: 'dataset:1', kind: 'used' },
        { from: 'action_run:a', to: 'dataset:2', kind: 'used' }
      ]
    };
    const m = mergeDatasets(dg);
    expect(m.nodes.map((n) => n.id)).toEqual(['dataset:1', 'action_run:a']);
    expect(m.edges).toEqual([{ from: 'action_run:a', to: 'dataset:1', kind: 'used' }]);
    expect(mergeDatasets(g)).toBe(g);
  });

  it('folds the files of one run into one node, unless the run is opened', () => {
    const fg = {
      nodes: [
        node('study:s', 'study', '2026-01-01T00:00:00Z'),
        node('code_run:r', 'code_run', '2026-01-01T00:00:01Z'),
        node('piece:1', 'piece', '2026-01-01T00:00:03Z'),
        node('piece:2', 'piece', '2026-01-01T00:00:02Z', { temporary: true }),
        node('piece:3', 'piece', '2026-01-01T00:00:04Z'),
        node('web_source:w', 'web_source', '2026-01-01T00:00:00Z'),
        node('action_run:x', 'action_run', '2026-01-01T00:00:05Z'),
        node('piece:alone', 'piece', '2026-01-01T00:00:06Z')
      ],
      edges: [
        { from: 'study:s', to: 'code_run:r', kind: 'spawned' },
        { from: 'code_run:r', to: 'piece:1', kind: 'produced' },
        { from: 'code_run:r', to: 'piece:2', kind: 'produced' },
        { from: 'code_run:r', to: 'piece:3', kind: 'produced' },
        { from: 'web_source:w', to: 'piece:2', kind: 'produced' },
        { from: 'study:s', to: 'action_run:x', kind: 'spawned' },
        { from: 'action_run:x', to: 'piece:alone', kind: 'produced' }
      ]
    };
    const c = collapseFiles(fg);
    const files = c.nodes.find((n) => n.type === 'files');
    expect(files).toMatchObject({ id: 'files:code_run:r', count: 3, run: 'code_run:r', at: '2026-01-01T00:00:02Z', temporary: true });
    expect(c.nodes.some((n) => n.id === 'piece:1')).toBe(false);
    // A run with one file keeps it as is.
    expect(c.nodes.some((n) => n.id === 'piece:alone')).toBe(true);
    expect(c.edges.filter((e) => e.to === 'files:code_run:r').map((e) => e.from).sort()).toEqual(['code_run:r', 'web_source:w']);
    expect(graphTarget(files)).toEqual({ to: 'files', id: 'code_run:r' });
    expect(collapseFiles(fg, ['code_run:r'])).toBe(fg);
    expect(laneLayout(c, opts).nodes.find((n) => n.id === 'files:code_run:r').lane).toBe('output');
  });

  it('never overlaps two nodes of a lane and gives the same answer twice', () => {
    const l = laneLayout(g, opts);
    for (const lane of new Set(l.nodes.map((n) => n.lane))) {
      const ys = l.nodes.filter((n) => n.lane === lane).map((n) => n.y).sort((a, b) => a - b);
      for (let i = 1; i < ys.length; i++) expect(ys[i] - ys[i - 1]).toBeGreaterThanOrEqual(opts.nodeH);
    }
    const shuffled = { nodes: [...g.nodes].reverse(), edges: [...g.edges].reverse() };
    const pos = (x) => Object.fromEntries(x.nodes.map((n) => [n.id, [n.x, n.y]]));
    expect(pos(laneLayout(shuffled, opts))).toEqual(pos(laneLayout(g, opts)));
  });

  it('lays out an empty graph and a graph without a study', () => {
    expect(laneLayout({ nodes: [], edges: [] })).toMatchObject({ nodes: [], edges: [], lanes: [], width: 0, height: 0 });
    const l = laneLayout({ nodes: [node('piece:x', 'piece', 't')], edges: [] }, opts);
    expect(l.nodes[0]).toMatchObject({ lane: 'output', x: 0, y: 38 });
  });

  it('filters node types, keeps the study, lists types in legend order', () => {
    expect(graphTypesIn(g)).toEqual(['study', 'action_run', 'dataset', 'table', 'piece', 'web_source', 'object', 'mystery']);
    const f = filterGraph(g, ['action_run', 'study']);
    expect(f.nodes.some((n) => n.type === 'action_run')).toBe(false);
    expect(f.nodes.some((n) => n.type === 'study')).toBe(true);
    expect(f.edges.every((e) => !e.from.startsWith('action_run') && !e.to.startsWith('action_run'))).toBe(true);
    expect(graphType('mystery').type).toBe('object');
    expect(graphType('code_run')).toMatchObject({ icon: 'code', shape: 'run' });
  });

  it('fits the drawing in the view, never above full size', () => {
    expect(fitView(1000, 500, 524, 524, 12)).toEqual({ k: 0.5, x: 12, y: 137 });
    expect(fitView(100, 100, 1000, 1000).k).toBe(1);
  });

  it('fits a tall drawing by its width from the top, never under the readable scale', () => {
    // 1000 x 5000 in a 1024 x 600 view: the whole would need 0.11; the width fits at ~0.98.
    const w = fitView(1000, 5000, 1024, 600, 12, 1, 0.75);
    expect(w.k).toBe(1);
    expect(w.y).toBe(12);
    // Wider than the view at the readable scale: the scale holds and the drawing starts left.
    const n = fitView(1600, 5000, 1024, 600, 12, 1, 0.75);
    expect(n).toEqual({ k: 0.75, x: 12, y: 12 });
  });

  it('opens each node where it lives', () => {
    expect(graphTarget({ type: 'action_run', ref: { kind: 'run', id: U(1) } })).toEqual({ to: 'run', id: U(1) });
    expect(graphTarget({ type: 'agent_run', ref: { kind: 'agent_run', id: U(2) } })).toEqual({ to: 'agent', id: U(2) });
    expect(graphTarget({ type: 'piece', ref: { kind: 'piece', id: U(3) } })).toEqual({ to: 'piece', id: U(3) });
    expect(graphTarget({ type: 'table', ref: { kind: 'table', id: U(4) }, url: '/editor?doc=x' })).toEqual({ to: 'table', id: U(4) });
    expect(graphTarget({ type: 'report', ref: { kind: 'report', id: U(5) }, url: '/editor?doc=y' })).toEqual({ to: 'report' });
    expect(graphTarget({ type: 'object', ref: { kind: 'link', id: U(6) }, url: '/scanner?hive=1' })).toEqual({ to: 'url', url: '/scanner?hive=1' });
    expect(graphTarget({ type: 'web_source', ref: { kind: 'piece', id: U(7) }, url: 'https://example.org/a' })).toEqual({ to: 'external', url: 'https://example.org/a' });
    expect(graphTarget({ type: 'web_source', ref: { kind: 'piece', id: U(7) }, url: 'javascript:alert(1)' })).toBeNull();
    expect(graphTarget({ type: 'object', ref: { kind: 'link', id: U(8) }, url: '//evil.example' })).toBeNull();
    expect(graphTarget({ type: 'object', ref: { kind: 'link', id: U(8) }, url: null })).toBeNull();
  });

  it('reloads on the stream events that change the graph only', () => {
    expect(changesGraph('piece')).toBe(true);
    expect(changesGraph('subagent')).toBe(true);
    expect(changesGraph('delta')).toBe(false);
    expect(changesGraph('usage')).toBe(false);
  });
});

describe('report citations', () => {
  const R = '11111111-2222-4333-8444-555555555555';
  const P = 'aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee';
  const T = 'AAAAAAAA-BBBB-4CCC-8DDD-FFFFFFFFFFFF';

  it('numbers sources by first appearance, the same source keeps its number', () => {
    const { source, refs } = citeReport(`Sharpe 1.2 [run:${R}], file [piece:${P}], again [run:${R}] and [table:${T}].`);
    expect(refs).toEqual([
      { n: 1, kind: 'run', id: R },
      { n: 2, kind: 'piece', id: P },
      { n: 3, kind: 'table', id: T.toLowerCase() }
    ]);
    expect(source).not.toContain('[run:');
    expect(source.match(/\uE000(\d+)\uE001/g)).toHaveLength(4);
  });

  it('gives a chart block its place, cited in reading order', () => {
    const md = `Before [piece:${P}]\n\`\`\`chart\n{"run": "${R}", "chart": "equity"}\n\`\`\`\nAfter\n\n\`\`\`js\nx\n\`\`\`\n\n\`\`\`chart\nnot json\n\`\`\``;
    const placed = placeFigures(md);
    expect(placed.count).toBe(2);
    const { source, refs } = citeReport(placed.source);
    expect(refs.map((r) => r.kind)).toEqual(['piece', 'run']);
    const parts = splitFigures(linkCitations(renderMarkdown(source), refs));
    expect(parts.map((p) => p.figure ?? 'html')).toEqual(['html', 0, 'html', 1]);
    expect(parts[1].cite).toContain('data-cite="2"');
    expect(parts[2].html).toContain('After');
    expect(placeFigures('\uE0020\uE003').count).toBe(0);
  });

  it('leaves code, malformed ids and other brackets alone', () => {
    const md = ['`[run:' + R + ']`', '```', `[piece:${P}]`, '```', '[run:not-a-uuid] [note:' + R + ']'].join('\n');
    const { source, refs } = citeReport(md);
    expect(refs).toEqual([]);
    expect(source).toBe(md);
  });

  it('renders numbered buttons through the escaping renderer only', () => {
    const md = `<img src=x onerror=alert(1)> **bold** [run:${R}]`;
    const { source, refs } = citeReport(md);
    const html = linkCitations(renderMarkdown(source), refs);
    expect(html).toContain('&lt;img');
    expect(html).not.toContain('<img');
    expect(html).toContain('<sup class="lab-cite"><button type="button" data-cite="1">1</button></sup>');
    expect(html).not.toContain(R);
  });

  it('names each citation button with the escaped label', () => {
    const { source, refs } = citeReport(`see [run:${R}]`);
    const html = linkCitations(renderMarkdown(source), refs, (n) => `Source "${n}" <x>`);
    expect(html).toContain('aria-label="Source &quot;1&quot; &lt;x&gt;">1</button>');
  });

  it('drops marks the citation pass did not make', () => {
    const { source, refs } = citeReport('a \uE0007\uE001 b');
    expect(source).toBe('a 7 b');
    expect(linkCitations('x \uE0009\uE001', refs)).toBe('x ');
  });
});

describe('code runs', () => {
  it('builds the request, leaving out what is empty', () => {
    const { body, errors } = buildCodeRequest({ code: 'print(1)', dataset_ids: ['d1', 'd1', ''], table_ids: [], piece_ids: ['p'], tables_from_csv: false, timeout_s: '' });
    expect(errors).toEqual({});
    expect(body).toEqual({ code: 'print(1)', dataset_ids: ['d1'], piece_ids: ['p'] });
  });

  it('sends the checkbox and the timeout when set, refuses bad ones', () => {
    expect(buildCodeRequest({ code: 'x', tables_from_csv: true, timeout_s: '300' }).body).toEqual({ code: 'x', tables_from_csv: true, timeout_s: 300 });
    expect(buildCodeRequest({ code: 'x', timeout_s: '1801' }).errors).toEqual({ timeout_s: 'lab.code.err.timeout' });
    expect(buildCodeRequest({ code: 'x', timeout_s: '2.5' }).errors.timeout_s).toBe('lab.code.err.timeout');
    expect(buildCodeRequest({ code: '   ' }).errors).toEqual({ code: 'lab.code.err.code' });
  });

  it('reads the extra packages one plain specifier per line', () => {
    const { extra, bad } = parseExtraPackages('arch\n\n  pandas-ta==0.3.14b0 \nscipy>=1.11,<2\nfoo; rm -rf /\ngit+https://x/y\n-e .');
    expect(extra).toEqual(['arch', 'pandas-ta==0.3.14b0', 'scipy>=1.11,<2']);
    expect(bad).toEqual([5, 6, 7]);
  });
});

describe('sub-agent lanes', () => {
  const ROOT = 'root';
  const C = 'child';
  const apply = (s, kind, data) => reduceFeed(s, normalizeAgentEvent(kind, data));

  it('collects the tool calls and usage of each sub-agent from its events', () => {
    let s = initFeed(ROOT);
    s = apply(s, 'turn', { id: 1, run_id: ROOT, turn: 0, text: 'spawning' });
    s = apply(s, 'subagent', { id: 2, run_id: C, title: 'Volatility', status: 'running', summary: null });
    s = apply(s, 'tool', { id: 3, run_id: C, tool_use_id: 'a', name: 'lab_run_action', input: { x: 1 }, result: null, is_error: false });
    s = apply(s, 'tool', { id: 4, run_id: C, tool_use_id: 'a', name: 'lab_run_action', input: { x: 1 }, result: '{}', is_error: false });
    s = apply(s, 'tool', { id: 5, run_id: C, tool_use_id: 'b', name: 'lab_return', input: {}, result: 'ok', is_error: true });
    s = reduceFeed(s, { id: 6, run_id: C, kind: 'usage', data: { run_id: C, usage: { input_tokens: 10, output_tokens: 2, cache_read_tokens: 1, cache_write_tokens: 0, requests: 1, cost_usd: null } } });
    s = apply(s, 'subagent', { id: 7, run_id: C, title: 'Volatility', status: 'done', summary: 'vol up' });
    const lane = s.children[C];
    expect(lane.calls.map((c) => [c.id, c.result, c.is_error])).toEqual([
      ['a', '{}', false],
      ['b', 'ok', true]
    ]);
    expect(lane.tools).toBe(2);
    expect(lane.usage).toMatchObject({ input_tokens: 10, output_tokens: 2 });
    expect(lane).toMatchObject({ status: 'done', summary: 'vol up' });
    // The root's usage is untouched by a child's, the lane row sits under the turn.
    expect(s.usage).toBeNull();
    expect(s.items.map((i) => i.type)).toEqual(['turn', 'subagent']);
    expect(s.items[0].tools).toEqual([]);
  });

  it('reads the root usage under `usage`', () => {
    const s = reduceFeed(initFeed(ROOT), { id: 1, run_id: ROOT, kind: 'usage', data: { run_id: ROOT, usage: { input_tokens: 3, output_tokens: 1 } } });
    expect(s.usage).toEqual({ input_tokens: 3, output_tokens: 1 });
  });

  it('completes a lane from the run children where events say nothing', () => {
    let s = apply(initFeed(ROOT), 'subagent', { id: 1, run_id: C, title: '', status: null });
    const children = [{ id: C, title: 'Stored title', status: 'done', usage: { input_tokens: 9 } }];
    expect(laneOf(s, children, C)).toMatchObject({ title: 'Stored title', status: 'done', usage: { input_tokens: 9 } });
    s = apply(s, 'subagent', { id: 2, run_id: C, title: 'Live title', status: 'running' });
    expect(laneOf(s, children, C)).toMatchObject({ title: 'Live title', status: 'running' });
    expect(laneOf(initFeed(ROOT), [], 'x')).toMatchObject({ run_id: 'x', calls: [], usage: null });
  });
});

describe('feed fixes (real event order)', () => {
  const ROOT = 'root';
  const C = 'child';
  // As stored: a child's own events carry its id in the envelope; the `subagent` note is the
  // parent's event (its envelope run_id is the parent) naming the child in its data.
  const ev = (id, run_id, kind, data) => ({ id, run_id, kind, at: null, data });

  it('renders the lane of a sub-agent whose status event came first', () => {
    const history = [
      ev(1, ROOT, 'status', { status: 'running', waiting: false }),
      ev(2, ROOT, 'turn', { run_id: ROOT, turn: 0, text: 'spawning' }),
      ev(3, C, 'status', { status: 'running', waiting: false }),
      ev(4, ROOT, 'subagent', { run_id: C, title: 'Stats BTC', status: 'running', summary: null }),
      ev(5, C, 'turn', { run_id: C, turn: 0, text: 'x' }),
      ev(6, C, 'tool', { run_id: C, tool_use_id: 't1', name: 'lab_run_action', input: {}, result: '{}', is_error: false }),
      ev(7, C, 'status', { status: 'done', reason: null, waiting: false }),
      ev(8, ROOT, 'subagent', { run_id: C, title: 'Stats BTC', status: 'done', summary: 'ok' })
    ];
    const s = reduceFeedAll(initFeed(ROOT), history);
    expect(s.items.filter((i) => i.type === 'subagent')).toEqual([{ type: 'subagent', key: `c${C}`, run_id: C }]);
    expect(s.children[C]).toMatchObject({ title: 'Stats BTC', status: 'done', summary: 'ok', tools: 1 });
    // Replayed (a reconnect), still one lane row.
    expect(reduceFeedAll(s, history).items.filter((i) => i.type === 'subagent')).toHaveLength(1);
  });

  it('keeps the user messages in the feed on reload, at the place they were read', () => {
    const history = [
      ev(1, ROOT, 'status', { status: 'running', waiting: false }),
      ev(2, ROOT, 'turn', { run_id: ROOT, turn: 0, text: 'first' }),
      ev(3, ROOT, 'user', { run_id: ROOT, text: 'focus on volume' }),
      ev(4, ROOT, 'turn', { run_id: ROOT, turn: 1, text: 'ok, volume' })
    ];
    const s = reduceFeedAll(initFeed(ROOT), history);
    expect(s.items.map((i) => i.type)).toEqual(['status', 'turn', 'user', 'turn']);
    expect(s.items[2]).toMatchObject({ key: 'e3', text: 'focus on volume' });
  });

  it('confirms the row added when sending instead of doubling it', () => {
    let s = reduceFeedAll(initFeed(ROOT), [ev(1, ROOT, 'status', { status: 'running' })]);
    s = pushLocal(s, { type: 'user', text: 'go on', pending: true });
    s = reduceFeed(s, normalizeAgentEvent('user', ev(2, ROOT, 'user', { run_id: ROOT, text: 'go on' })));
    const users = s.items.filter((i) => i.type === 'user');
    expect(users).toHaveLength(1);
    expect(users[0]).toMatchObject({ key: 'l1', pending: false });
    expect(s.lastId).toBe(2);
    // A second message with the same text is a new row.
    s = reduceFeed(s, normalizeAgentEvent('user', ev(3, ROOT, 'user', { run_id: ROOT, text: 'go on' })));
    expect(s.items.filter((i) => i.type === 'user')).toHaveLength(2);
  });

  it('counts the rounds live from the root turns, a sent round winning', () => {
    let s = initFeed(ROOT);
    s = reduceFeed(s, normalizeAgentEvent('turn', ev(1, ROOT, 'turn', { run_id: ROOT, turn: 0, text: '' })));
    s = reduceFeed(s, normalizeAgentEvent('turn', ev(2, C, 'turn', { run_id: C, turn: 7, text: '' })));
    s = reduceFeed(s, normalizeAgentEvent('turn', ev(3, ROOT, 'turn', { run_id: ROOT, turn: 1, text: '' })));
    expect(s.round).toBe(2);
    s = reduceFeed(s, normalizeAgentEvent('status', ev(4, ROOT, 'status', { status: 'running', round: 5 })));
    expect(s.round).toBe(5);
  });

  it('adds the sub-agents to the run usage, or reads the stored total', () => {
    let s = initFeed(ROOT);
    s = reduceFeed(s, ev(1, ROOT, 'usage', { run_id: ROOT, usage: { input_tokens: 10, output_tokens: 2, cost_usd: 0.1 } }));
    s = reduceFeed(s, ev(2, C, 'usage', { run_id: C, usage: { input_tokens: 5, output_tokens: 1, cost_usd: null } }));
    const u = runUsage(s, { usage: { input_tokens: 99 } }, [{ id: 'other', usage: { input_tokens: 1 } }]);
    expect(u.own).toMatchObject({ input_tokens: 10 });
    expect(u.total).toMatchObject({ input_tokens: 16, output_tokens: 3, cost_usd: 0.1 });
    expect(u.subagents).toBe(2);
    const stored = runUsage(initFeed(ROOT), { usage: { input_tokens: 3 }, usage_total: { input_tokens: 8 } });
    expect(stored).toMatchObject({ own: { input_tokens: 3 }, total: { input_tokens: 8 } });
    expect(listedUsage({ usage: { input_tokens: 3 }, usage_total: { input_tokens: 8 } })).toEqual({ input_tokens: 8 });
    expect(listedUsage({ usage: { input_tokens: 3 } })).toEqual({ input_tokens: 3 });
  });

  it('shows the inherited model from the flat settings answer', () => {
    const eff = { provider_label: 'Router', model: 'm-1', context_tokens: 1 };
    expect(effectiveModel(eff, 'main')).toBe('Router · m-1');
    expect(effectiveModel(eff, 'subagent')).toBe('Router · m-1');
    expect(effectiveModel({ ...eff, subagent: { provider_label: 'Other', model: 's' } }, 'subagent')).toBe('Other · s');
    expect(effectiveModel({ context_tokens: 1 }, 'main')).toBe('');
  });
});

describe('params: conditional, list, date', () => {
  const params = [
    { key: 'condition.kind', type: 'enum', required: true, options: ['big_up', 'rsi_below', 'streak_up'] },
    { key: 'condition.move', type: 'number', when: { key: 'condition.kind', in: ['big_up'] } },
    { key: 'condition.level', type: 'number', required: true, when: { key: 'condition.kind', in: ['rsi_below'] } },
    { key: 'condition.period', type: 'integer', when: { key: 'condition.level', in: ['30'] } },
    { key: 'from', type: 'date' },
    { key: 'tickers', type: 'list', required: true },
    { key: 'strategy_id', type: 'ref', ref: 'strategy' }
  ];

  it('shows a param only while its controller holds one of its values', () => {
    const v = { 'condition.kind': 'big_up', 'condition.level': 30 };
    expect(visibleParams(params, v).map((p) => p.key)).toEqual(['condition.kind', 'condition.move', 'from', 'tickers', 'strategy_id']);
    // A param hanging off a hidden one is hidden too.
    expect(paramVisible(params[3], v, params)).toBe(false);
    expect(paramVisible(params[3], { 'condition.kind': 'rsi_below', 'condition.level': 30 }, params)).toBe(true);
    expect(paramVisible({ key: 'x' }, {})).toBe(true);
  });

  it('neither checks nor sends a hidden param', () => {
    const { body, errors } = buildParams(params, { 'condition.kind': 'big_up', 'condition.move': '0.03', 'condition.level': '', tickers: 'AAPL, msft,AAPL', from: '2024-01-01' });
    expect(errors).toEqual({});
    expect(body).toEqual({ 'condition.kind': 'big_up', 'condition.move': 0.03, from: '2024-01-01', tickers: ['AAPL', 'msft'] });
    expect(buildParams(params, { 'condition.kind': 'rsi_below', tickers: [] }).errors).toEqual({
      'condition.level': 'lab.param.err.required',
      tickers: 'lab.param.err.required'
    });
  });

  it('sends a date as YYYY-MM-DD and refuses anything else, a ref as picked', () => {
    const base = { 'condition.kind': 'big_up', tickers: ['X'] };
    expect(buildParams(params, { ...base, from: '2024-13-45' }).errors.from).toBe('lab.param.err.date');
    expect(buildParams(params, { ...base, from: '01/02/2024' }).errors.from).toBe('lab.param.err.date');
    expect(buildParams(params, { ...base, strategy_id: ' s-1 ' }).body.strategy_id).toBe('s-1');
  });

  it('starts lists empty and takes a prefill over the default', () => {
    expect(paramDefaults(params)).toMatchObject({ tickers: [], from: '', strategy_id: '' });
    expect(paramDefaults([{ key: 'ticker', type: 'ref', ref: 'ticker', default: null }], { ticker: 'AAPL' })).toEqual({ ticker: 'AAPL' });
    expect(paramDefaults([{ key: 't', type: 'list', default: ['A'] }])).toEqual({ t: ['A'] });
    expect(splitList('a\nb, ,a')).toEqual(['a', 'b']);
  });
});

describe('one or more datasets, JSON object params', () => {
  it('reads min_datasets for a many action', () => {
    expect(arityRange('many', 1)).toEqual({ min: 1, max: Infinity });
    expect(checkArity('many', 1, 1)).toBeNull();
    // One dataset reads in the singular.
    expect(checkArity('many', 0, 1)).toEqual({ key: 'lab.arity.needManyOne', params: { n: 0, min: 1 } });
    expect(checkArity('many', 1)).toEqual({ key: 'lab.arity.needMany', params: { n: 1, min: 2 } });
    expect(arityKey({ arity: 'many', min_datasets: 1 })).toBe('lab.arity.oneOrMore');
    expect(arityKey({ arity: 'many', min_datasets: 2 })).toBe('lab.arity.many');
  });

  it('sends an object param parsed, refuses what is not an object', () => {
    const params = [{ key: 'settings', type: 'object' }, { key: 'config', type: 'object', required: true }];
    expect(paramDefaults([{ key: 'settings', type: 'object', default: { a: 1 } }]).settings).toBe('{\n  "a": 1\n}');
    expect(buildParams(params, { settings: '', config: '{"k": 2}' })).toEqual({ body: { config: { k: 2 } }, errors: {} });
    expect(buildParams(params, { settings: '[1]', config: 'nope' }).errors).toEqual({ settings: 'lab.param.err.object', config: 'lab.param.err.object' });
    expect(buildParams(params, {}).errors).toEqual({ config: 'lab.param.err.required' });
  });
});

describe('result view', () => {
  const result = {
    summary: { ann_return: 0.123, sharpe: 1.5, max_dd: -0.31 },
    curve: [
      { t: '2024-01-01', price: 10, dd: 0 },
      { t: '2024-01-02', price: '11', dd: -0.1 },
      { t: null, price: 12, dd: 0 }
    ],
    cols: { x: ['Mon', 'Tue'], mean: [0.1, null] },
    corr: { labels: ['A', 'B'], m: [[1, 0.5], [0.5, 1]] },
    rows: [{ asset: 'A', v: 1 }, 'noise']
  };
  const action = {
    id: 'profile',
    view: {
      metrics: [
        { path: 'summary.ann_return', label_key: 'lab.metric.profile.ann_return', format: 'pct', signed: true },
        { path: 'summary.sharpe', label_key: 'lab.metric.profile.sharpe', format: 'ratio' },
        { path: 'summary.nope', label_key: 'k', format: 'number' },
        { bad: true }
      ],
      charts: [{ id: 'price', kind: 'line', path: 'curve', x: 't', y: ['price', 'dd'] }],
      tables: [{ path: 'rows', label_key: 'x', columns: [] }]
    }
  };

  it('reads dotted paths into rows and columns', () => {
    expect(resolvePath(result, 'summary.sharpe')).toBe(1.5);
    expect(resolvePath(result, 'curve.1.price')).toBe('11');
    expect(resolvePath(result, 'curve[0].t')).toBe('2024-01-01');
    expect(resolvePath(result, 'summary.sharpe.deeper')).toBeUndefined();
    expect(resolvePath(result, '')).toBe(result);
  });

  it('keeps the well formed view entries and reads the key figures', () => {
    expect(viewOf({})).toBeNull();
    expect(viewOf({ view: { metrics: [], charts: [], tables: [] } })).toBeNull();
    expect(viewOf(action).metrics).toHaveLength(3);
    expect(keyFigures(action, result, 2).map((m) => m.value)).toEqual([0.123, 1.5]);
    expect(keyFigures(action, result)[2].value).toBeUndefined();
    expect(tableRows(result, { path: 'rows' })).toEqual([{ asset: 'A', v: 1 }]);
    expect(tableRows({ by: { a: { n: 1 }, b: { n: 2 } } }, { path: 'by' })).toEqual([{ key: 'a', n: 1 }, { key: 'b', n: 2 }]);
  });

  it('builds chart data from rows and from parallel columns', () => {
    const rows = chartData(result, action.view.charts[0]);
    expect(rows.xKind).toBe('time');
    expect(rows.x).toEqual([Date.parse('2024-01-01'), Date.parse('2024-01-02')]);
    expect(rows.series).toEqual([{ key: 'price', values: [10, 11] }, { key: 'dd', values: [0, -0.1] }]);
    const cols = chartData(result, { id: 's', kind: 'bar', path: 'cols', x: 'x', y: ['mean'], shape: 'columns' });
    expect(cols).toEqual({ kind: 'bar', xKind: 'category', x: ['Mon', 'Tue'], series: [{ key: 'mean', values: [0.1, null] }] });
    // Paths not found inside `path` are read from the root.
    expect(chartData(result, { kind: 'line', path: 'summary', x: 'cols.x', y: ['cols.mean'], shape: 'columns' }).x).toEqual(['Mon', 'Tue']);
    expect(chartData(result, { kind: 'line', path: 'missing', x: 'a', y: ['b'] })).toBeNull();
  });

  it('reads rows that are arrays by index, and every numeric key for y *', () => {
    const r = { price: [['2024-01-01T00:00:00Z', 1], ['2024-01-02T00:00:00Z', 2]], equity: [{ ts: '2024-01-01', AAPL: 100, MSFT: 100, note: 'x' }, { ts: '2024-01-02', AAPL: 101, MSFT: 99 }] };
    expect(chartData(r, { kind: 'line', path: 'price', x: '0', y: ['1'], shape: 'rows' }).series).toEqual([{ key: '1', values: [1, 2] }]);
    const eq = chartData(r, { kind: 'line', path: 'equity', x: 'ts', y: ['*'], shape: 'rows' });
    expect(eq.series.map((x) => x.key)).toEqual(['AAPL', 'MSFT']);
    expect(eq.series[1].values).toEqual([100, 99]);
    // Columns with an empty path read from the root.
    expect(chartData({ hrp: { labels: ['A', 'B'], weights: [0.6, 0.4] } }, { kind: 'bar', path: '', x: 'hrp.labels', y: ['hrp.weights'], shape: 'columns' }).series[0].values).toEqual([0.6, 0.4]);
  });

  it('builds heatmap cells from a matrix and from rows', () => {
    const m = chartData(result, { kind: 'heatmap', path: 'corr', x: 'labels', y: ['m'], shape: 'columns' });
    expect(m.xCats).toEqual(['A', 'B']);
    expect(m.cells).toContainEqual([1, 0, 0.5]);
    const r = chartData({ c: [{ a: 'X', b: 'Y', v: 2 }] }, { kind: 'heatmap', path: 'c', x: 'a', y: ['b', 'v'] });
    expect(r).toEqual({ kind: 'heatmap', xCats: ['X'], yCats: ['Y'], cells: [[0, 0, 2]] });
  });
});

describe('figures by format', () => {
  it('formats each catalog format, with a sign when signed', () => {
    expect(fmtFigure(0.1234, 'pct').text).toMatch(/12[.,]34\s?%/);
    expect(fmtFigure(-0.05, 'pct', true)).toMatchObject({ tone: 'down', mono: true });
    expect(fmtFigure(-0.05, 'pct', true).text.startsWith('\u2212')).toBe(true);
    expect(fmtFigure(0.05, 'signed').text.startsWith('+')).toBe(true);
    expect(fmtFigure(0, 'number', true).tone).toBe('flat');
    expect(fmtFigure(1.23456, 'ratio').text).toMatch(/^1[.,]23$/);
    expect(fmtFigure(12.6, 'int').text).toBe('13');
    expect(fmtFigure(42, 'number').tone).toBeNull();
    expect(fmtFigure(null, 'pct').text).toBe('\u2014');
    expect(fmtFigure('n/a', 'pct')).toMatchObject({ text: 'n/a', mono: false });
    expect(fmtFigure('AAPL', 'text')).toMatchObject({ text: 'AAPL', mono: false });
    expect(fmtFigure(true, 'number', false, (k) => k).text).toBe('lab.value.true');
  });

  it('shortens long floats to the digits that matter', () => {
    expect(figureDigits(0.0000165001969035)).toBe(8);
    expect(figureDigits(0.354703)).toBe(4);
    expect(figureDigits(12.3456789)).toBe(4);
    expect(figureDigits(1234.5678)).toBe(2);
    expect(fmtFigure(0.0000165001969035).text).toMatch(/^0[.,]0000165$/);
  });

  it('reads durations in seconds and dates in either form', () => {
    expect(fmtSpan(42)).toBe('42 s');
    expect(fmtSpan(725)).toBe('12 min 5 s');
    expect(fmtSpan(3 * 86400 + 4 * 3600 + 60)).toBe('3 d 4 h');
    expect(fmtFigure(3600, 'duration').text).toBe('1 h');
    expect(fmtFigure('2024-03-14', 'date').mono).toBe(true);
    expect(fmtFigure('2024-03-14T00:00:00Z', 'date').text).toBe(fmtFigure('2024-03-14', 'date').text);
    expect(fmtFigure('soon', 'date')).toMatchObject({ text: 'soon', mono: false });
  });

  it('labels from the key when no pack holds it, never the raw key', () => {
    const t = (k) => (k === 'lab.metric.x.known' ? 'Known' : k);
    expect(labelOf(t, 'lab.metric.x.known')).toBe('Known');
    expect(labelOf(t, 'lab.metric.profile.max_drawdown')).toBe('Max drawdown');
    expect(keyLabel('lab.col.similar.feature_distance')).toBe('Feature distance');
    expect(labelOf(t, null, 'fallback')).toBe('fallback');
  });

  it('names the provider when two datasets share ticker and timeframe', () => {
    const m = new Map([
      ['a', { dataset_id: 'a', ticker: 'BTCUSDT', timeframe: '1h', provider: 'binance' }],
      ['b', { dataset_id: 'b', ticker: 'BTCUSDT', timeframe: '1h', provider: 'kraken' }],
      ['c', { dataset_id: 'c', ticker: 'ETHUSDT', timeframe: '1h', provider: 'binance' }]
    ]);
    expect(datasetLabel(m, 'a')).toBe('BTCUSDT · 1h (binance)');
    expect(datasetLabel(m, 'c')).toBe('ETHUSDT · 1h');
    expect(datasetLabel(m, 'zz')).toBe('zz');
  });
});

describe('comparison and run history', () => {
  const rows = [
    { dataset_id: 'a', label: 'BBB', values: { r: 0.2, s: null } },
    { dataset_id: 'b', label: 'AAA', values: { r: -0.1, s: 1 } },
    { dataset_id: 'c', label: 'CCC', values: { r: 0.5, s: 'x' } },
    { dataset_id: 'd', label: 'DDD', values: {} }
  ];

  it('sorts by any column, empty cells last both ways', () => {
    expect(sortComparison(rows, { key: 'r', dir: 'desc' }).map((r) => r.dataset_id)).toEqual(['c', 'a', 'b', 'd']);
    expect(sortComparison(rows, { key: 'r', dir: 'asc' }).map((r) => r.dataset_id)).toEqual(['b', 'a', 'c', 'd']);
    expect(sortComparison(rows, { key: 'label', dir: 'asc' }).map((r) => r.label)).toEqual(['AAA', 'BBB', 'CCC', 'DDD']);
    expect(sortComparison(rows, null)).toBe(rows);
  });

  it('scales in-cell bars from a shared zero', () => {
    const span = columnSpan(rows, 'r');
    expect(span).toEqual({ lo: -0.1, hi: 0.5 });
    const neg = cellBar(-0.1, span);
    expect(neg.neg).toBe(true);
    expect(neg.left).toBeCloseTo(0);
    expect(neg.width).toBeCloseTo(1 / 6);
    const pos = cellBar(0.5, span);
    expect(pos.left).toBeCloseTo(1 / 6);
    expect(pos.left + pos.width).toBeCloseTo(1);
    expect(cellBar('x', span)).toBeNull();
    expect(columnSpan(rows, 'none')).toBeNull();
  });

  it('folds the runs of a batch into one history row', () => {
    const runs = [
      { id: '1', group_id: 'g', action_id: 'profile', status: 'done', started_at: '2026-01-01T00:00:03Z' },
      { id: '2', group_id: null, action_id: 'stats', status: 'done', started_at: '2026-01-01T00:00:02Z' },
      { id: '3', group_id: 'g', action_id: 'profile', status: 'error', started_at: '2026-01-01T00:00:01Z' }
    ];
    const g = groupRuns(runs);
    expect(g.map((x) => x.type)).toEqual(['group', 'run']);
    expect(g[0]).toMatchObject({ group_id: 'g', done: 1, error: 1, started_at: '2026-01-01T00:00:01Z' });
    expect(g[0].runs.map((r) => r.id)).toEqual(['1', '3']);
  });

  it('shows a run params as chips, empty ones left out', () => {
    expect(runParamEntries({ dataset_ids: ['a', 'b'], piece_ids: [], table_ids: [], tables_from_csv: false, timeout_s: 120, cfg: { a: 1 }, x: null })).toEqual([
      { key: 'dataset_ids', kind: 'list', items: ['a', 'b'] },
      { key: 'tables_from_csv', kind: 'value', value: false },
      { key: 'timeout_s', kind: 'value', value: 120 },
      { key: 'cfg', kind: 'json', value: '{"a":1}' }
    ]);
  });
});

describe('round 8 backend facts', () => {
  it('translates the data words a result writes in English, nothing else', () => {
    expect(wordKey('low')).toEqual({ key: 'lab.word.low' });
    expect(wordKey('n/a')).toEqual({ key: 'lab.word.na' });
    expect(wordKey('Wed')).toEqual({ key: 'lab.word.day.wed' });
    expect(wordKey('Dec')).toEqual({ key: 'lab.word.month.dec' });
    expect(wordKey('07h')).toEqual({ key: 'lab.word.hour', params: { h: '07' } });
    expect(wordKey('LOW')).toBeNull();
    expect(wordKey('AAPL')).toBeNull();
    expect(wordKey(3)).toBeNull();
    const t = (k, p) => ({ 'lab.word.up': 'hausse', 'lab.word.hour': `${p?.h} h` })[k] ?? k;
    // A trend up carries its tone, so the figure shows an arrow, not a colour alone.
    expect(fmtFigure('up', 'text', false, t)).toMatchObject({ text: 'hausse', tone: 'up' });
    expect(fmtFigure('range', 'text', false, t)).toMatchObject({ text: 'range', tone: null });
    expect(fmtFigure(true, 'text', false, (k) => k).text).toBe('lab.value.true');
    expect(wordText(t, '13h')).toBe('13 h');
    expect(wordText(t, 'BTCUSDT')).toBe('BTCUSDT');
  });

  it('asks for the universe only when the study has several', () => {
    const params = [
      { key: 'scope', type: 'enum', options: ['universe', 'catalog'] },
      { key: 'universe_id', type: 'ref', ref: 'universe', when: { key: 'scope', in: ['universe'] } }
    ];
    expect(universeRefErrors(params, { scope: 'universe', universe_id: '' }, 1)).toEqual({});
    expect(universeRefErrors(params, { scope: 'universe', universe_id: '' }, 2)).toEqual({ universe_id: 'lab.param.err.universe' });
    expect(universeRefErrors(params, { scope: 'universe', universe_id: 'u1' }, 2)).toEqual({});
    expect(universeRefErrors(params, { scope: 'catalog' }, 2)).toEqual({});
    expect(BATCH_MAX).toBe(100);
  });

  it('cites a batch comparison like the other sources', () => {
    const G = '11111111-2222-4333-8444-666666666666';
    const { refs } = citeReport(`See [group:${G}] and [group:${G}].`);
    expect(refs).toEqual([{ n: 1, kind: 'group', id: G }]);
  });
});

describe('round 9: charts', () => {
  it('draws each series of a union axis as one line over its own points (N1)', () => {
    // Two equity curves thinned on different stamps, merged on one axis by stamp: each row
    // holds only the curves that have a point there.
    const result = {
      equity: [
        { ts: '2024-01-01', AAPL: 100 },
        { ts: '2024-01-02', MSFT: 100 },
        { ts: '2024-01-03', AAPL: 101 },
        { ts: '2024-01-04', MSFT: 99, AAPL: 102 },
        { ts: '2024-01-05', MSFT: 98 },
        { ts: '2024-01-06', AAPL: null }
      ]
    };
    const data = chartData(result, { kind: 'line', path: 'equity', x: 'ts', y: ['*'], shape: 'rows' });
    expect(data.xKind).toBe('time');
    const lines = lineSeries(data);
    const d = (s) => Date.parse(s);
    // No null inside a line: a gap of one series is not a break in it.
    expect(lines.find((l) => l.key === 'AAPL').data).toEqual([
      [d('2024-01-01'), 100],
      [d('2024-01-03'), 101],
      [d('2024-01-04'), 102]
    ]);
    expect(lines.find((l) => l.key === 'MSFT').data).toEqual([
      [d('2024-01-02'), 100],
      [d('2024-01-04'), 99],
      [d('2024-01-05'), 98]
    ]);
    expect(lines.every((l) => l.data.every((p) => p.every(Number.isFinite)))).toBe(true);
    // Points come out in x order whatever the row order.
    const shuffled = chartData({ equity: [...result.equity].reverse() }, { kind: 'line', path: 'equity', x: 'ts', y: ['*'], shape: 'rows' });
    expect(lineSeries(shuffled).find((l) => l.key === 'AAPL').data.map((p) => p[0])).toEqual([d('2024-01-01'), d('2024-01-03'), d('2024-01-04')]);
    // A category axis keeps its values by index.
    expect(lineSeries({ kind: 'line', xKind: 'category', x: ['a', 'b'], series: [{ key: 'v', values: [1, null] }] })).toEqual([{ key: 'v', data: [1, null] }]);
    expect(lineSeries({ kind: 'heatmap' })).toEqual([]);
  });

  it('reuses palette slots with another line style past the palette', () => {
    expect(seriesStyle(0, 8)).toEqual({ slot: 0, dash: 'solid' });
    expect(seriesStyle(7, 8)).toEqual({ slot: 7, dash: 'solid' });
    expect(seriesStyle(8, 8)).toEqual({ slot: 0, dash: 'dashed' });
    expect(seriesStyle(17, 8)).toEqual({ slot: 1, dash: 'dotted' });
    const keys = Array.from({ length: 12 }, (_, i) => seriesStyle(i, 8)).map((s) => `${s.slot}/${s.dash}`);
    expect(new Set(keys).size).toBe(12);
  });

  it('names scatter points and keeps bar labels apart (G15, N15)', () => {
    const r = {
      rows: [
        { ticker: 'AAPL', provider: 'alpaca', d: 1.1, c: 0.5 },
        { ticker: 'AAPL', provider: 'yahoo', d: 1.3, c: 0.4 },
        { ticker: 'VT', provider: 'yahoo', d: null, c: 0.2 }
      ]
    };
    const sc = chartData(r, { kind: 'scatter', path: 'rows', x: 'd', y: ['c'], shape: 'rows' });
    // A point without its x is not drawn, nor named.
    expect(sc.labels).toEqual(['AAPL', 'AAPL']);
    expect(scatterPoints(sc)).toEqual([
      { value: [1.1, 0.5], name: 'AAPL' },
      { value: [1.3, 0.4], name: 'AAPL' }
    ]);
    const bars = chartData(r, { kind: 'bar', path: 'rows', x: 'ticker', y: ['c'], shape: 'rows' });
    expect(bars.x).toEqual(['AAPL (alpaca)', 'AAPL (yahoo)', 'VT']);
    expect(uniqueCategories(['A', 'A', 'B'], [{}, {}, {}])).toEqual(['A', 'A #2', 'B']);
    expect(uniqueCategories(['Mon', 'Tue'], [])).toEqual(['Mon', 'Tue']);
  });

  it('gives axis ticks enough decimals to read apart (N16)', () => {
    // Fractions from -0.0002 to 0.0001 as percents: steps of 0.003 %.
    expect(axisDecimals(-0.0002, 0.0001, 100)).toBe(3);
    expect(fmtAxis(0.00005, 'pct', axisDecimals(-0.0002, 0.0001, 100))).toMatch(/^0[.,]005%$/);
    expect(fmtAxis(-0.0001, 'pct', 3)).toMatch(/^\u22120[.,]010%$/);
    expect(axisDecimals(0, 500, 1)).toBe(0);
    expect(axisDecimals(94, 101, 1)).toBe(0);
    expect(axisDecimals(0.1, 0.1, 1)).toBe(2);
    expect(fmtAxis(4.2e12, 'money', 0, 'USD')).toBe('4.20\u00a0T\u00a0USD');
  });
});

describe('round 9: figures', () => {
  it('compacts money with its currency (N8)', () => {
    expect(compactNumber(4942319057000)).toEqual({ value: 4.942319057, digits: 2, suffix: 'T' });
    expect(compactNumber(416161000000)).toMatchObject({ digits: 0, suffix: 'B' });
    expect(compactNumber(12345)).toMatchObject({ digits: 1, suffix: 'K' });
    expect(compactNumber(999.5)).toEqual({ value: 999.5, digits: 2, suffix: '' });
    expect(compactNumber(-2.5e6)).toMatchObject({ value: -2.5, suffix: 'M' });
    // 999.96 B rounds up to a trillion, not to 1000 B.
    expect(compactNumber(999.96e9)).toMatchObject({ suffix: 'T', digits: 2 });
    expect(fmtMoneyShort(4942319057000, 'USD')).toMatch(/^4[.,]94\u00a0T\u00a0USD$/);
    expect(fmtFigure(4942319057000, 'money', false, null, { currency: 'USD' }).text).toMatch(/^4[.,]94\u00a0T\u00a0USD$/);
    expect(fmtFigure(416161000000, 'money').text).toBe('416\u00a0B');
    expect(fmtFigure(-1500000, 'money').text).toMatch(/^\u22121[.,]50\u00a0M$/);
    expect(currencyOf({ currency: 'eur' })).toBe('EUR');
    expect(currencyOf({}, { currency: 'USD' })).toBe('USD');
    expect(currencyOf({ currency_path: 'meta.ccy' }, null, { meta: { ccy: 'JPY' } })).toBe('JPY');
    expect(currencyOf({}, null, { currency: 'GBP' })).toBe('GBP');
    expect(currencyOf({}, null, {})).toBeNull();
  });

  it('keeps two significant digits on a small percent, never a bare 0.00 % (N16)', () => {
    expect(pctDecimals(0.1234)).toBe(2);
    expect(pctDecimals(0)).toBe(2);
    expect(pctDecimals(0.00002)).toBe(4);
    expect(pctDecimals(-0.0002)).toBe(3);
    expect(fmtFigure(0.00002, 'pct').text).toMatch(/^0[.,]0020%$/);
    expect(fmtFigure(-0.00002, 'pct', true).text).toMatch(/^\u22120[.,]0020%$/);
    expect(fmtFigure(0, 'pct', true).text).toMatch(/^0[.,]00%$/);
  });

  it('shows a drawdown as a loss (N20) and dates by the bars (date vs datetime)', () => {
    const dd = fmtFigure(0.3022, 'pct', false, null, { sign: 'loss' });
    expect(dd.text).toMatch(/^\u221230[.,]22%$/);
    expect(dd.tone).toBe('down');
    expect(fmtFigure(0, 'pct', false, null, { sign: 'loss' }).tone).toBe('flat');
    // A daily bar stamped at an exchange open reads as its day.
    const daily = fmtFigure('2024-11-06T14:30:00Z', 'date', false, null, { intraday: false }).text;
    expect(daily).not.toMatch(/\d:\d\d/);
    expect(fmtFigure('2024-11-06T14:30:00Z', 'date', false, null, { intraday: true }).text).toMatch(/\d:\d\d/);
    expect(fmtFigure('2024-11-06T14:30:00Z', 'datetime').text).toMatch(/\d:\d\d/);
    expect(fmtFigure('2024-11-06T00:00:00Z', 'date').text).not.toMatch(/\d:\d\d/);
    // A null stays the app's one empty glyph, never a zero (N10).
    expect(fmtFigure(null, 'pct', true).text).toBe('\u2014');
  });

  it('fills label templates only with figures the result holds', () => {
    expect(fillTemplate('Mean forward return, {h} bars', { h: 5 })).toBe('Mean forward return, 5 bars');
    expect(fillTemplate('Return, {h} bars', {})).toBe('Return, {h} bars');
    expect(labelParams({}, { key: { horizon: 10 } })).toEqual({ h: 10 });
    expect(labelParams({ label_args: { h: 'horizons.1' } }, { horizons: [1, 5], key: { horizon: 10 } })).toEqual({ h: 5 });
    expect(labelParams({ label_args: { n: 'missing' } }, {})).toEqual({});
  });

  it('writes a verdict from its template and the returned figures only', () => {
    const result = { verdict: { code: 'above', horizon: 5, mean: 0.024, base_mean: 0.004, p_vs_base: 0.059, n: 36 } };
    const v = verdictOf(result, 'events');
    expect(v.keys).toEqual(['lab.verdict.events.above']);
    expect(v.generic).toBe('lab.verdict.above');
    expect(v.params.mean).toEqual({ value: 0.024, format: 'pct', signed: true });
    expect(v.params.n).toEqual({ value: 36, format: 'int', signed: false });
    const pack = {
      'lab.verdict.events.above': 'Over {horizon} bars: {mean} against {base_mean} (p = {p_vs_base}, {n} events).',
      'lab.verdict.above': 'Above.',
      'lab.verdict.too_few': 'Too few.'
    };
    const t = (k, p) => {
      let s = pack[k] ?? k;
      for (const [a, b] of Object.entries(p ?? {})) s = s.replaceAll(`{${a}}`, b);
      return s;
    };
    expect(verdictText(t, v)).toMatch(/^Over 5 bars: \+2[.,]40% against \+0[.,]40% \(p = 0[.,]059, 36 events\)\.$/);
    // A template asking for a figure the verdict lacks is passed over.
    expect(verdictText(t, verdictOf({ verdict: { code: 'above', n: 3 } }, 'events'))).toBe('Above.');
    expect(verdictText(t, verdictOf({ verdict: { code: 'weird', text: 'Server says.' } }, 'x'))).toBe('Server says.');
    expect(verdictOf({}, 'events')).toBeNull();
    expect(verdictOf({ verdict: { code: '' } })).toBeNull();
    expect(verdictOf({ verdict: { code: 'above', key: 'lab.verdict.custom', figures: { edge: 0.01 } } }, 'pairs').keys[0]).toBe('lab.verdict.custom');
    // The server's shape: its sentence key, its placeholders with their formats, its sentence.
    const server = {
      verdict: {
        code: 'cointegrated',
        sentence_key: 'lab.verdict.pairs.cointegrated',
        sentence: 'The pair is cointegrated: Engle-Granger p = 0.012 over 400 common periods.',
        args: { p: { value: 0.012, format: 'number', signed: false }, periods: { value: 400, format: 'int', signed: false }, gone: { value: null, format: 'int' } },
        rule: 'p < 0.05',
        p_value: 0.012
      }
    };
    const sv = verdictOf(server, 'pairs');
    expect(sv.keys).toEqual(['lab.verdict.pairs.cointegrated']);
    expect(sv.params).toEqual({ p: { value: 0.012, format: 'number', signed: false }, periods: { value: 400, format: 'int', signed: false } });
    // No pack holds the key yet: the server's English sentence shows.
    expect(verdictText((k) => k, sv)).toBe(server.verdict.sentence);
    const fr = (k, p) => (k === 'lab.verdict.pairs.cointegrated' ? `Cointégrée : p = ${p.p} sur ${p.periods} périodes.` : k);
    expect(verdictText(fr, sv)).toMatch(/^Cointégrée : p = 0[.,]012 sur 400 périodes\.$/);
  });
});

describe('round 9: params', () => {
  const condition = {
    key: 'condition',
    type: 'form',
    required: true,
    variants: [
      { id: 'big_down', label: 'Big down', fields: [{ key: 'pct', type: 'number', unit: 'percent', default: 2, required: true }] },
      {
        id: 'rsi',
        label: 'RSI',
        fields: [
          { key: 'period', type: 'integer', default: 14 },
          { key: 'below', type: 'number', required: true }
        ]
      }
    ]
  };

  it('starts a form on its first variant, or the one its default names', () => {
    expect(formDefaults(condition)).toEqual({ kind: 'big_down', pct: 2 });
    expect(formDefaults(condition, { kind: 'rsi', below: 30 })).toEqual({ kind: 'rsi', period: 14, below: 30 });
    expect(formDefaults({ ...condition, discriminator: 'type' })).toEqual({ type: 'big_down', pct: 2 });
    expect(formVariantOf(condition, { kind: 'rsi' }).id).toBe('rsi');
    expect(formVariantOf(condition, 'rsi')).toBeNull();
    expect(paramDefaults([condition])).toEqual({ condition: { kind: 'big_down', pct: 2 } });
  });

  it('switches variant keeping the fields both share', () => {
    expect(switchFormVariant(condition, { kind: 'big_down', pct: 3 }, 'rsi')).toEqual({ kind: 'rsi', period: 14, below: '' });
    const shared = { ...condition, variants: [...condition.variants, { id: 'big_up', fields: [{ key: 'pct', type: 'number', default: 2 }] }] };
    expect(switchFormVariant(shared, { kind: 'big_down', pct: 3 }, 'big_up')).toEqual({ kind: 'big_up', pct: 3 });
    expect(switchFormVariant(condition, { kind: 'big_down' }, 'nope')).toEqual({ kind: 'big_down' });
  });

  it('builds and checks a form value, its errors under the form key', () => {
    expect(buildParams([condition], { condition: { kind: 'big_down', pct: '2.5' } })).toEqual({ body: { condition: { kind: 'big_down', pct: 2.5 } }, errors: {} });
    const bad = buildParams([condition], { condition: { kind: 'rsi', period: 14, below: '' } });
    expect(bad.errors).toEqual({ 'condition.below': 'lab.param.err.required' });
    expect(nestedErrors(bad.errors, 'condition')).toEqual({ below: 'lab.param.err.required' });
    expect(buildParams([condition], { condition: { kind: 'zzz' } }).errors).toEqual({ condition: 'lab.param.err.option' });
    expect(buildParams([condition], {}).errors).toEqual({ condition: 'lab.param.err.required' });
    // A form inside a form (a strategy whose entry is a condition).
    const strategy = { key: 'strategy', type: 'form', variants: [{ id: 'condition_hold', fields: [condition, { key: 'hold', type: 'integer', default: 5 }] }] };
    const built = buildParams([strategy], paramDefaults([strategy]));
    expect(built).toEqual({ body: { strategy: { kind: 'condition_hold', condition: { kind: 'big_down', pct: 2 }, hold: 5 } }, errors: {} });
  });

  it('reads the option labels the catalog sends', () => {
    const p = { key: 'k', type: 'enum', options: ['a'], option_labels: [{ value: 'a', label_key: 'lab.o.a', label: 'Alpha' }] };
    expect(enumOptions(p)).toEqual([{ value: 'a', labelKey: 'lab.o.a', label: 'Alpha' }]);
    expect(parseIntList('5, 600', { max_items: 6, max_value: 500 }).error).toEqual({ key: 'lab.param.err.intRange', params: { min: 0, max: 500 } });
  });

  it('reads a list of whole numbers', () => {
    const p = { key: 'horizons', type: 'int_list', default: [1, 5, 10, 20], max_items: 6, min: 1 };
    expect(paramDefaults([p])).toEqual({ horizons: '1, 5, 10, 20' });
    expect(parseIntList('1, 5 10;20, 5', p)).toEqual({ list: [1, 5, 10, 20], error: null });
    expect(parseIntList(['3', 4], p).list).toEqual([3, 4]);
    expect(parseIntList('1, 2.5', p).error).toBe('lab.param.err.intList');
    expect(parseIntList('0, 5', p).error).toEqual({ key: 'lab.param.err.intMin', params: { min: 1 } });
    expect(parseIntList('5, 50', { max: 20 }).error).toEqual({ key: 'lab.param.err.intRange', params: { min: 0, max: 20 } });
    expect(parseIntList('1,2,3,4,5,6,7', p).error).toEqual({ key: 'lab.param.err.tooMany', params: { max: 6 } });
    expect(buildParams([p], { horizons: '1, 5' })).toEqual({ body: { horizons: [1, 5] }, errors: {} });
    expect(buildParams([p], { horizons: '' })).toEqual({ body: {}, errors: {} });
    expect(buildParams([{ ...p, required: true }], { horizons: ' ' }).errors).toEqual({ horizons: 'lab.param.err.required' });
  });

  it('reads a weekday list back as days, 1 = Monday', () => {
    expect(weekdayKeys([1, 3, 7])).toEqual(['lab.word.day.mon', 'lab.word.day.wed', 'lab.word.day.sun']);
    expect(weekdayKeys([0, 8, 2])).toEqual(['lab.word.day.tue']);
    expect(weekdayKeys([])).toEqual([]);
  });

  it('names counts in the singular for one (N19)', () => {
    expect(pluralKey(1, 'lab.x')).toBe('lab.xOne');
    expect(pluralKey(0, 'lab.x')).toBe('lab.x');
    expect(pluralKey(2, 'lab.x')).toBe('lab.x');
    expect(checkArity('many', 0, 1).key).toBe('lab.arity.needManyOne');
    expect(checkArity('many', 1, 2).key).toBe('lab.arity.needMany');
  });
});

describe('round 9: display, comparison, report, agent', () => {
  it('reads params and datasets as the server named them, else nothing (N14)', () => {
    const run = {
      display: {
        params: [
          { key: 'strategy_id', label_key: 'lab.params.strategy_id', label: 'Strategy', value: 'e66daf99-9c0d-49cd-b330-40901560833d', value_label: 'Trend pullback, daily' },
          { key: 'horizons', label: 'Horizons', value: [1, 5, 10] },
          { key: 'empty', value: null },
          { bad: true }
        ],
        datasets: [{ id: 'd1', label: 'AAPL 1d (alpaca)' }]
      }
    };
    expect(displayParams(run)).toEqual([
      { key: 'strategy_id', labelKey: 'lab.params.strategy_id', label: 'Strategy', text: 'Trend pullback, daily', value: 'e66daf99-9c0d-49cd-b330-40901560833d', unit: null, isDefault: false },
      { key: 'horizons', labelKey: null, label: 'Horizons', text: '1, 5, 10', value: [1, 5, 10], unit: null, isDefault: false }
    ]);
    // The server says which params sit at their default, and in which unit they read.
    const d = displayParams({ display: { params: [{ key: 'pct', value: 2, value_label: '2 %', unit: 'percent', default: true }] } })[0];
    expect(d).toMatchObject({ isDefault: true, unit: 'percent' });
    expect(displayValue(d)).toEqual({ nums: [2], unit: 'percent' });
    expect(displayValue({ value: [1, 5], unit: 'bars', text: '1, 5 bars' })).toEqual({ nums: [1, 5], unit: 'bars' });
    expect(displayValue({ value: true, text: 'yes' })).toEqual({ bool: true });
    expect(displayValue({ value: 'big_down', text: 'Big down close' })).toEqual({ text: 'Big down close' });
    expect(displayDatasets(run).get('d1')).toBe('AAPL 1d (alpaca)');
    expect(displayParams({ params: { a: 1 } })).toBeNull();
    expect(displayDatasets({}).size).toBe(0);
  });

  it('splits an asset label from its provider', () => {
    expect(assetParts('AAPL 1d (alpaca)')).toEqual({ main: 'AAPL 1d', provider: 'alpaca' });
    expect(assetParts('SOLUSDT 1d (binance_futures)')).toEqual({ main: 'SOLUSDT 1d', provider: 'binance_futures' });
    expect(assetParts('VT')).toEqual({ main: 'VT', provider: '' });
  });

  it('shows the key columns of a comparison first, all of them on an older server (G7)', () => {
    const cols = [{ key: 'events', default: true, key_figure: true }, { key: 'mean_5', key_figure: true }, { key: 'skew', default: false, key_figure: false }];
    expect(defaultColumns(cols)).toEqual(['events', 'mean_5']);
    expect(defaultColumns([{ key: 'a' }, { key: 'b' }])).toEqual(['a', 'b']);
    expect(defaultColumns([])).toEqual([]);
  });

  it('marks the figure columns of report tables (F11)', () => {
    const html =
      '<div class="md-table-wrap"><table class="md-table"><thead><tr><th>Asset</th><th>Return</th><th>Note</th></tr></thead>' +
      '<tbody><tr><td>AAPL</td><td>+0.45% <sup class="lab-cite"><button type="button" data-cite="1">1</button></sup></td><td>ok</td></tr>' +
      '<tr><td>VT</td><td>\u22121.25%</td><td>2025-01-10</td></tr><tr><td>X</td><td>\u2014</td><td>n</td></tr></tbody></table></div>';
    const out = numericCells(html);
    expect(out).toContain('<th>Asset</th><th class="num">Return</th><th>Note</th>');
    expect(out).toContain('<td>AAPL</td><td class="num">+0.45%');
    expect(out).toContain('<td>VT</td><td class="num">\u22121.25%</td><td>2025-01-10</td>');
    expect(numericCells('<p>no table</p>')).toBe('<p>no table</p>');
    const words = '<table class="md-table"><thead><tr><th>a</th></tr></thead><tbody><tr><td>x</td></tr></tbody></table>';
    expect(numericCells(words)).toBe(words);
  });

  it('shows the model from the first status event (N23)', () => {
    let f = initFeed('r1');
    expect(runModel({ id: 'r1' }, f)).toBe('');
    f = reduceFeed(f, { id: 1, run_id: 'r1', kind: 'status', data: { status: 'running', model: 'model-a', provider_label: 'Provider' } });
    expect(f.model).toBe('model-a');
    expect(runModel({ id: 'r1' }, f)).toBe('Provider · model-a');
    expect(runModel({ id: 'r1', model: 'model-b' }, f)).toBe('Provider · model-b');
    // A sub-agent's status does not change the root's model.
    const g = reduceFeed(f, { id: 2, run_id: 'child', kind: 'status', data: { status: 'running', model: 'other' } });
    expect(g.model).toBe('model-a');
  });
});

describe('round 9 reconcile: fundamentals fix', () => {
  it('lists the companies to add from the run, its result or its rows', () => {
    const fix = (t, extra = {}) => ({ kind: 'fundamentals_add', ticker: t, method: 'POST', path: '/api/fundamentals/companies', body: { ticker: t }, ...extra });
    expect(fundamentalsFixTickers({ fix: fix('AAPL') })).toEqual(['AAPL']);
    expect(fundamentalsFixTickers({ fix: fix('AAPL', { tickers: ['AAPL', 'MSFT', 'AAPL'] }) })).toEqual(['AAPL', 'MSFT']);
    expect(fundamentalsFixTickers({ result: { fix: fix('NVDA') } })).toEqual(['NVDA']);
    // A comparison where some companies are missing: one per missing row.
    expect(fundamentalsFixTickers({ result: { rows: [{ ticker: 'A' }, { ticker: 'B', fix: fix('B') }, { ticker: 'C', fix: fix('C') }] } })).toEqual(['B', 'C']);
    expect(fundamentalsFixTickers({ fix: { kind: 'other', ticker: 'X' } })).toEqual([]);
    expect(fundamentalsFixTickers(null)).toEqual([]);
    // An HTTP refusal carries it the same way.
    const err = Object.assign(new Error('not stored'), { fix: fix('TSLA') });
    expect(fundamentalsFixTickers(err)).toEqual(['TSLA']);
  });
});

/* ── Round 9 end to end findings */


/** A translation function over a real pack, English behind it, as the app's `t`. */
const packT = (pack) => (k, p) => {
  let s = pack[k] ?? enPack[k] ?? k;
  for (const [a, b] of Object.entries(p ?? {})) s = s.replaceAll(`{${a}}`, b);
  return s;
};
const tEn = packT(enPack);
const tFr = packT(frPack);

describe('round 9: series keys are names, not paths', () => {
  it('draws a series whose key holds a dot (CSPX.L) from rows and from columns', () => {
    const r = { equity: [{ ts: '2025-01-02', AAPL: 100, 'CSPX.L': 100 }, { ts: '2025-01-03', AAPL: 101, 'CSPX.L': 99 }] };
    const d = chartData(r, { kind: 'line', path: 'equity', x: 'ts', y: ['*'] });
    expect(d.series.map((s) => s.key)).toEqual(['AAPL', 'CSPX.L']);
    expect(d.series[1].values).toEqual([100, 99]);
    const named = chartData(r, { kind: 'line', path: 'equity', x: 'ts', y: ['CSPX.L'] });
    expect(named.series[0].values).toEqual([100, 99]);
    const cols = chartData({ curves: { x: [1, 2], 'CSGOLD.SW': [5, 6] } }, { kind: 'line', path: 'curves', shape: 'columns', x: 'x', y: ['CSGOLD.SW'] });
    expect(cols.series[0].values).toEqual([5, 6]);
  });
  it('reads an own field first, a path otherwise', () => {
    expect(fieldOf({ 'a.b': 1, a: { b: 2 } }, 'a.b')).toBe(1);
    expect(fieldOf({ a: { b: 2 } }, 'a.b')).toBe(2);
    expect(fieldOf({ x: 3 }, '')).toEqual({ x: 3 });
    expect(isTickerKey('ticker')).toBe(true);
    expect(isTickerKey('best.ticker')).toBe(true);
    expect(isTickerKey('tickers')).toBe(false);
  });
  it('reads whole-number x values as whole numbers', () => {
    const d = chartData({ path: [{ k: -10, m: 0.1 }, { k: 0, m: 0 }, { k: 10, m: 0.2 }] }, { kind: 'line', path: 'path', x: 'k', y: ['m'] });
    expect(d.xFormat).toBe('int');
    const f = chartData({ path: [{ k: 0.5, m: 1 }, { k: 1.5, m: 2 }] }, { kind: 'line', path: 'path', x: 'k', y: ['m'] });
    expect(f.xFormat).toBeUndefined();
  });
  it('colours eight series apart: four design hues, then the same hues dashed', () => {
    expect(SERIES_TOKENS.every((n) => n.startsWith('--'))).toBe(true);
    const styles = Array.from({ length: 8 }, (_, i) => seriesStyle(i, SERIES_TOKENS.length));
    expect(new Set(styles.map((s) => `${s.slot}/${s.dash}`)).size).toBe(8);
  });
});

describe('round 9: bar stamps by the result bars', () => {
  it('a datetime of daily bars reads as its day, an intraday one keeps its time', () => {
    const v = '2025-01-03T14:30:00Z';
    expect(fmtFigure(v, 'datetime', false, null, { intraday: false }).text).not.toMatch(/\d:\d\d/);
    expect(fmtFigure(v, 'datetime', false, null, { intraday: false }).text).toMatch(/2025/);
    expect(fmtFigure(v, 'datetime', false, null, { intraday: true }).text).toMatch(/\d:\d\d/);
    expect(fmtFigure(v, 'datetime').text).toMatch(/\d:\d\d/);
    // A declared date is a day, with its time only on intraday bars (the server serves a bar
    // stamp as `date`).
    expect(fmtFigure(v, 'date').text).not.toMatch(/\d:\d\d/);
    expect(fmtFigure(v, 'date', false, null, { intraday: true }).text).toMatch(/\d:\d\d/);
    expect(fmtFigure(Date.parse(v), 'datetime', false, null, { intraday: false }).text).not.toMatch(/\d:\d\d/);
  });
});

describe('round 9: notes, verdicts, metrics a result holds', () => {
  it('collects the notes a result writes for itself, not its rows', () => {
    const r = { note: 'Top.', strength: { note: 'Momentum unread.', rows: [{ note: 'row' }] }, key: { note: 'Key horizon moved.' }, notes: ['Top.', 'Two.'], verdict: { note: 'no' } };
    expect(resultNotes(r).map((n) => n.text)).toEqual(['Top.', 'Two.', 'Momentum unread.', 'Key horizon moved.']);
    // A coded note travels with its sentences.
    const coded = [{ code: 'momentum_none', args: {}, text: 'Momentum unread.' }];
    expect(resultNotes({ strength: { note: 'Momentum unread.', note_coded: coded } })).toEqual([{ text: 'Momentum unread.', coded }]);
    expect(resultNotes(null)).toEqual([]);
  });
  it('reads a row verdict as a code or as code and params, tones it and sorts on it', () => {
    expect(rowVerdict({ verdict: 'above' })).toEqual({ code: 'above', params: {} });
    expect(rowVerdict({ verdict: { code: 'below', params: { h: 5 } } })).toEqual({ code: 'below', params: { h: 5 } });
    expect(rowVerdict({ verdict: null })).toBeNull();
    expect([verdictTone('above'), verdictTone('trails_hold'), verdictTone('too_few')]).toEqual(['up', 'down', null]);
    expect(verdictRank({ code: 'above' })).toBeGreaterThan(verdictRank({ code: 'no_edge' }));
    const rows = [{ label: 'A', verdict: 'below' }, { label: 'B', verdict: null }, { label: 'C', verdict: 'above' }, { label: 'D', verdict: 'no_edge' }];
    expect(sortComparison(rows, { key: VERDICT_COLUMN, dir: 'desc' }).map((r) => r.label)).toEqual(['C', 'D', 'A', 'B']);
    expect(sortComparison(rows, { key: VERDICT_COLUMN, dir: 'asc' }).map((r) => r.label)).toEqual(['A', 'D', 'C', 'B']);
  });
  it('shows a hide_empty metric only when the result has a value for it', () => {
    const metrics = [{ path: 'a', name: 'a' }, { path: 'measured_on', name: 'measured_on', hide_empty: true }, { path: 'summary.failed', name: 'failed' }];
    expect(shownMetrics(metrics, { a: 1, measured_on: null, summary: { failed: 0 } }).map((m) => m.name)).toEqual(['a']);
    expect(shownMetrics(metrics, { a: 1, measured_on: '1w', summary: { failed: 2 } }).map((m) => m.name)).toEqual(['a', 'measured_on', 'failed']);
    expect(keyFigures({ view: { metrics } }, { a: 1 }).map((m) => m.name)).toEqual(['a']);
  });
});

describe('round 9: comparison export', () => {
  const rows = [
    { label: 'AAPL 1d (alpaca)', verdict: 'above', values: { mean: 0.024, n: 36, last: '2025-01-03T14:30:00Z', note: 'a, "b"' } },
    { label: 'VT 1d (yahoo)', verdict: null, values: { mean: null, n: 12, last: null, note: null } }
  ];
  it('writes exactly the columns given, in their order, each header once', () => {
    const csv = comparisonCsv(
      rows,
      [
        { key: 'label', label: 'Asset', text: (r) => r.label },
        { key: 'n', label: 'Events', format: 'int' },
        { key: VERDICT_COLUMN, label: 'Verdict', text: (r) => r.verdict ?? '' },
        { key: 'mean', label: 'Mean', format: 'pct' },
        { key: 'last', label: 'Events', format: 'datetime' },
        { key: 'note', label: 'Note', format: 'text' }
      ],
      false
    );
    const lines = csv.trim().split('\n');
    expect(lines[0]).toBe('Asset,Events (n),Verdict,Mean (%),Events (last),Note');
    expect(lines[1]).toBe('AAPL 1d (alpaca),36,above,2.4,2025-01-03,"a, ""b"""');
    expect(lines[2]).toBe('VT 1d (yahoo),12,,,,');
  });
  it('keeps headers unique and cells as a file reads them', () => {
    expect(uniqueHeaders(['A', 'B', 'A'], ['x', 'y', 'z'])).toEqual(['A (x)', 'B', 'A (z)']);
    expect(uniqueHeaders(['A', 'A'], ['k', 'k'])).toEqual(['A (k)', 'A (k) #2']);
    expect(sheetCell('2025-01-03T14:30:00Z', 'datetime', true)).toBe('2025-01-03 14:30');
    expect(sheetCell('2025-01-03T14:30:00Z', 'date')).toBe('2025-01-03');
    expect(sheetCell(2.6, 'int')).toBe('3');
  });
});

describe('round 9: counted words in every language', () => {
  it('reads one in the singular, other counts in the plural', () => {
    expect(fillCounts(tEn, 'Over {h:bars}', { h: 1 })).toBe('Over 1 bar');
    expect(fillCounts(tEn, 'Over {h:bars}', { h: 5 })).toBe('Over 5 bars');
    expect(fillCounts(tFr, 'Sur {h:bars}', { h: 1 })).toBe('Sur 1 barre');
    expect(fillCounts(tEn, 'Keep {x:bars}', {})).toBe('Keep {x:bars}');
    expect(tc(tEn, 'lab.batch.run', { n: 1 })).toBe('Run on 1 asset');
    expect(tc(tFr, 'lab.temp.cleaned', { n: 1 })).toBe('1 supprimé.');
    expect(tc(tFr, 'lab.temp.cleaned', { n: 5 })).toBe('5 supprimés.');
    expect(tc(tFr, 'lab.result.more', { n: 1 })).toBe('Afficher plus (1 restant)');
    expect(tc(tEn, 'lab.arity.needTwo', { n: 1 })).toBe('Pick exactly two datasets (1 picked).');
  });
  it('labels a one-bar horizon in the singular', () => {
    expect(viewText(tEn, 'lab.col.signal_scan.fwd_1', 'Forward return, {h} bars', { h: 1 })).toBe('Forward return, 1 bar');
    expect(viewText(tEn, 'lab.metric.events.mean', '', { h: 20 })).toBe('Mean forward return, 20 bars');
    expect(viewText(packT(dePack), 'lab.metric.events.n', '', { h: 1 })).toBe('Ereignisse mit vollem Fenster, 1 Balken');
  });
  it('writes a verdict with one bar, one trade and one asset in the singular', () => {
    const v = verdictOf(
      {
        verdict: {
          code: 'above',
          sentence_key: 'lab.verdict.signal_scan.above',
          args: { h: { value: 1, format: 'int' }, n: { value: 1, format: 'int' }, mean: { value: 0.0013, format: 'pct', signed: true }, base: { value: 0.0003, format: 'pct', signed: true }, p: { value: 0.8, format: 'number' } }
        }
      },
      'signal_scan'
    );
    const s = verdictText(tEn, v);
    expect(s).toMatch(/^Over 1 bar after a hit/);
    expect(s).toMatch(/\(1 hit, p = /);
    const b = verdictOf(
      {
        verdict: {
          code: 'beats_hold',
          sentence_key: 'lab.verdict.backtest.beats_hold',
          args: { mean: { value: 0.1, format: 'pct', signed: true }, hold: { value: 0.05, format: 'pct', signed: true }, beat: { value: 1, format: 'int' }, ran: { value: 1, format: 'int' }, trades: { value: 1, format: 'int' } }
        }
      },
      'backtest'
    );
    expect(verdictText(tEn, b)).toMatch(/beat it on 1 of 1 asset \(1 trade\)\.$/);
    expect(verdictText(tFr, b)).toMatch(/sur 1 actif sur 1 \(1 trade\)\.$/);
  });
  it('every counted word of a lab text has its two forms in every pack', async () => {
    const packs = [enPack, frPack, dePack];
    for (const p of packs) {
      for (const [k, v] of Object.entries(p)) {
        if (!k.startsWith('lab.')) continue;
        for (const [, word] of String(v).matchAll(/\{\w+:(\w+)\}/g)) {
          expect(p[`lab.count.${word}`], `${k} lab.count.${word}`).toBeTruthy();
          expect(p[`lab.count.${word}One`], `${k} lab.count.${word}One`).toBeTruthy();
        }
      }
    }
  });
});

describe('round 9: labels, fields, pieces, report tables, periods', () => {
  it('drops a percent unit from the label of a percent figure only', () => {
    expect(pctLabel('Annual mean (%)', 'pct')).toBe('Annual mean');
    expect(pctLabel('年化均值（%）', 'pct')).toBe('年化均值');
    expect(pctLabel('Annual mean (%)', 'number')).toBe('Annual mean (%)');
    expect(viewText(tEn, 'lab.metric.regimes.state1_mean', '', {}, 'pct')).toBe('State 1 annual mean');
  });
  it('shows an int list default as its placeholder', () => {
    expect(intListPlaceholder({ default: [1, 5, 20] })).toBe('1, 5, 20');
    expect(intListPlaceholder({ default: '1,5' })).toBe('1, 5');
    expect(intListPlaceholder({})).toBeNull();
  });
  it('names an offloaded tool answer by its tool', () => {
    expect(offloadTool('tool-otw_read-call_3a9f.json')).toBe('otw_read');
    expect(offloadTool('tool-mcp__x-y-toolu_01A.txt')).toBe('mcp__x-y');
    expect(offloadTool('report.md')).toBeNull();
  });
  it('marks a report column numeric when its filled cells are figures, n/a and units included', () => {
    const html = renderMarkdown('| Asset | Mean | Price | Note |\n|---|---|---|---|\n| AAPL | +2.40% | 3.29 USD/MMBtu | ok |\n| CBU7.L | n/a | 12 bars | late |');
    const out = numericCells(html);
    expect(out).toContain('<th>Asset</th><th class="num">Mean</th><th class="num">Price</th><th>Note</th>');
    expect(out).toContain('<td class="num">n/a</td>');
  });
  it('fills the missing periods of a count chart with zero', () => {
    const data = { kind: 'bar', xKind: 'category', x: ['2025-01', '2025-03', '2025-04'], series: [{ key: 'hits', values: [3, 1, 2] }] };
    const out = fillPeriods(data, { y_format: 'int' });
    expect(out.x).toEqual(['2025-01', '2025-02', '2025-03', '2025-04']);
    expect(out.series[0].values).toEqual([3, 0, 1, 2]);
    expect(fillPeriods({ ...data, x: ['2024-Q4', '2025-Q2'], series: [{ key: 'h', values: [1, 1] }] }, { y_format: 'int' }).x).toEqual(['2024-Q4', '2025-Q1', '2025-Q2']);
    // Not a count, or not a period sequence: left as is.
    expect(fillPeriods(data, { y_format: 'pct' })).toBe(data);
    expect(fillPeriods({ ...data, x: ['Mon', 'Wed'] }, { y_format: 'int' }).x).toEqual(['Mon', 'Wed']);
    const scan = chartData({ timeline: [{ period: '2025-01', hits: 2 }, { period: '2025-03', hits: 4 }] }, { kind: 'bar', path: 'timeline', x: 'period', y: ['hits'], y_format: 'int' });
    expect(scan.x).toEqual(['2025-01', '2025-02', '2025-03']);
    expect(scan.series[0].values).toEqual([2, 0, 4]);
  });
});

/* ── Round 10: texts the server writes, coded */

describe('round 10: every coded text the server writes reads in every language', () => {
  // `coded-texts.json` mirrors the server's registry (`lab::texts::CODED`): a Rust test keeps
  // it equal to the registry, this one checks the packs against it.
  const packs = { en: enPack, fr: frPack, de: dePack, es: esPack, it: itPack, pt: ptPack, zh: zhPack };
  const names = (s) => new Set([...String(s).matchAll(/\{(\w+)(?::\w+)?\}/g)].map((m) => m[1]));
  const entries = Object.entries(codedTexts).flatMap(([kind, codes]) => Object.entries(codes).map(([code, en]) => ({ key: `lab.${kind}.${code}`, en })));
  it('lists notes, execution assumptions and rules', () => {
    expect(Object.keys(codedTexts).sort()).toEqual(['exec', 'note', 'rule']);
    expect(entries.length).toBeGreaterThan(20);
  });
  it('has a key for every code in all seven packs, with only the blanks the server fills', () => {
    for (const { key, en } of entries) {
      const allowed = names(en);
      for (const [l, p] of Object.entries(packs)) {
        expect(typeof p[key] === 'string' && p[key].length > 0, `${l} ${key}`).toBe(true);
        for (const n of names(p[key])) expect(allowed.has(n), `${l} ${key} {${n}}`).toBe(true);
        for (const [, word] of String(p[key]).matchAll(/\{\w+:(\w+)\}/g)) {
          expect(p[`lab.count.${word}`] && p[`lab.count.${word}One`], `${l} ${key} lab.count.${word}`).toBeTruthy();
        }
        expect(/\u2014|--/.test(p[key]), `${l} ${key}`).toBe(false);
      }
    }
  });
  it('writes French with a narrow no-break space before its high punctuation', () => {
    for (const { key } of entries) expect(/ [:;?!%]/.test(frPack[key]), key).toBe(false);
  });
});

describe('round 10: coded texts on the page', () => {
  const note = (code, args = {}, text = 'English.') => ({ code, args, text });
  it('reads a note from its key with its counted words, in English and in French', () => {
    const c = [note('condition_never_traded', { n: { value: 1, format: 'int' } })];
    expect(saidText(tEn, c, 'note', 'x')).toBe('The condition fired 1 time and no trade could open.');
    expect(saidText(tFr, [note('condition_never_traded', { n: { value: 3, format: 'int' } })], 'note')).toBe("La condition s'est déclenchée 3 fois et aucun trade n'a pu s'ouvrir.");
    expect(saidText(tEn, [note('corr_too_few', { n: { value: 1, format: 'int' }, min: { value: 30, format: 'int' } })], 'note')).toBe('Only 1 common period: at least 30 are needed for a correlation.');
  });
  it('joins several sentences, falls back to the English of an unknown code, then to the field', () => {
    const c = [note('corr_no_bars'), note('nope', {}, 'Server English.')];
    expect(saidText(tEn, c, 'note', 'field')).toBe('No bars are stored for this dataset. Server English.');
    expect(saidText(tEn, null, 'note', 'field')).toBe('field');
    expect(saidText(tEn, [], 'note')).toBe('');
    // A key whose blank the sentence does not carry is passed over.
    expect(saidText(tEn, [note('corr_too_few', {}, 'As written.')], 'note')).toBe('As written.');
  });
  it('writes a verdict rule in words, never its codes', () => {
    const rule = { code: 'backtest', args: { min_trades: { value: 10, format: 'int' } }, text: 'x' };
    const s = saidText(tEn, [rule], 'rule');
    expect(s).toMatch(/^too few under 10 trades in all; beats buy and hold/);
    expect(s).not.toMatch(/_/);
    const fr = saidText(tFr, [{ code: 'events', args: { min_n: { value: 10, format: 'int' }, alpha: { value: 0.05, format: 'ratio' } }, text: 'x' }], 'rule');
    expect(fr).toMatch(/^trop peu sous 10 événements/);
    expect(fr).toMatch(/0[.,]05/);
  });
  it('writes the costs of an execution with their percents', () => {
    const c = { code: 'backtest_costs', args: { fee: { value: 0.001, format: 'pct' }, spread: { value: 0, format: 'pct' }, slippage: { value: 0.0005, format: 'pct' } }, text: 'x' };
    expect(saidText(tEn, c, 'exec')).toMatch(/^fee 0\.10\s?%, spread 0(\.00)?\s?%, slippage 0\.050\s?% on each fill/);
  });
});

describe('round 10: bar stamps, precision, legend', () => {
  it('stamps an intraday bar in UTC and says so; a daily one is its day', () => {
    const v = '2025-12-15T23:00:00Z';
    const t = fmtFigure(v, 'date', false, null, { intraday: true }).text;
    expect(t).toMatch(/15/);
    expect(t).toMatch(/UTC$/);
    expect(t).not.toMatch(/16/);
    expect(fmtUtc(Date.parse(v))).toBe(t);
    expect(fmtFigure('2025-12-15T00:00:00Z', 'date', false, null, { intraday: false }).text).not.toMatch(/UTC/);
    expect(fmtValue(v, null, { intraday: true })).toMatch(/UTC$/);
  });
  it('writes a number with its source precision when the view names one', () => {
    expect(fmtFigure(2.9, 'number', false, null, { decimals: 2 }).text).toMatch(/^2[.,]90$/);
    expect(fmtFigure(0.13, 'number', true, null, { decimals: 2 }).text).toMatch(/^\+0[.,]13$/);
    expect(decimalsOf({ decimals_path: 'decimals' }, { decimals: 2 })).toBe(2);
    expect(decimalsOf({ decimals_path: 'decimals' }, {})).toBeUndefined();
    expect(decimalsOf({}, { decimals: 2 })).toBeUndefined();
  });
  it('draws a line swatch in its own dash', () => {
    expect(legendSwatch('solid')).toBe('path://M0 0h25v2h-25z');
    expect(legendSwatch('dashed').match(/M/g).length).toBe(3);
    expect(legendSwatch('dotted').match(/M/g).length).toBe(5);
  });
});
