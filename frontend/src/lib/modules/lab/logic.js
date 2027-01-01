/** Lab: pure logic behind the screens (no fetch, no i18n, no DOM), so it is unit-tested. */

/* ── Folders */

/** Folders as a tree: `[{ ...folder, children }]`, by `sort` then name. A folder whose parent
 *  is gone sits at the root rather than vanishing. */
export function folderTree(folders = []) {
  const byId = new Map(folders.map((f) => [f.id, { ...f, children: [] }]));
  const roots = [];
  for (const f of byId.values()) {
    const parent = f.parent_id != null ? byId.get(f.parent_id) : null;
    (parent ? parent.children : roots).push(f);
  }
  const order = (a, b) => (a.sort ?? 0) - (b.sort ?? 0) || a.name.localeCompare(b.name);
  const sortAll = (list) => {
    list.sort(order);
    for (const f of list) sortAll(f.children);
    return list;
  };
  return sortAll(roots);
}

/** Flat `[{ id, name, depth }]` in tree order, for a folder select. */
export function folderOptions(folders = []) {
  const out = [];
  const walk = (list, depth) => {
    for (const f of list) {
      out.push({ id: f.id, name: f.name, depth });
      walk(f.children, depth + 1);
    }
  };
  walk(folderTree(folders), 0);
  return out;
}

/* ── Studies */

/** Last activity first. */
export function sortStudies(studies = []) {
  return [...studies].sort((a, b) => String(b.updated_at ?? '').localeCompare(String(a.updated_at ?? '')));
}

/** What a run names an instrument by: its dataset, or a placeholder until it is downloaded. */
export const itemRef = (it) => it.dataset_id ?? `item:${it.id}`;

/**
 * The instruments a study can run on: every item of its attached universes, once each (first
 * universe wins), in universe then item order. Each row keeps the universe it came from, is
 * keyed by `dataset_id` (a placeholder until its bars are stored), `missing` while Hist Data
 * holds no dataset for it and `pending` while its universe's window is not downloaded.
 */
export function studyDatasets(universes = [], universeIds = []) {
  const byId = new Map(universes.map((u) => [u.id, u]));
  const seen = new Set();
  const out = [];
  for (const uid of universeIds) {
    const u = byId.get(uid);
    if (!u) continue;
    for (const it of u.items ?? []) {
      const ref = itemRef(it);
      if (seen.has(ref)) continue;
      seen.add(ref);
      out.push({ ...it, dataset_id: ref, item_id: it.id, missing: !it.dataset_id, pending: it.state !== 'ready', universe: u.name, universe_id: u.id });
    }
  }
  return out;
}

/** A universe's items as the API takes them back. */
export const itemsBody = (items = []) =>
  items.map((it) => ({ connector_id: it.connector_id ?? null, provider: it.provider, asset_type: it.asset_type, ticker: it.ticker, timeframe: it.timeframe }));

const sameInstrument = (a, b) => a.provider === b.provider && a.asset_type === b.asset_type && a.ticker === b.ticker && a.timeframe === b.timeframe;

/**
 * The instruments a picker basket adds to a list: one per picked timeframe of each
 * instrument, less those the list already holds. basket: `[{ coords, tfs }]`.
 */
export function basketItems(basket = [], have = []) {
  const out = [];
  for (const b of basket) {
    for (const timeframe of b.tfs ?? []) {
      const it = { connector_id: b.coords.connector_id ?? null, provider: b.coords.provider, asset_type: b.coords.asset_type, ticker: b.coords.ticker, timeframe };
      if (![...have, ...out].some((x) => sameInstrument(x, it))) out.push(it);
    }
  }
  return out;
}

/**
 * What a run must download first: for each universe, the items it waits for. `picked` are
 * study datasets (`studyDatasets` rows); only the pending ones count.
 */
export function pendingByUniverse(picked = []) {
  const out = new Map();
  for (const d of picked) {
    if (!d?.pending || !d.universe_id) continue;
    if (!out.has(d.universe_id)) out.set(d.universe_id, []);
    out.get(d.universe_id).push(d.item_id);
  }
  return out;
}

/** The items of a prepared universe that still block a run, among `itemIds` (null = all). */
export function blockedItems(universe, itemIds = null) {
  return (universe?.items ?? []).filter((it) => (itemIds === null || itemIds.includes(it.id)) && it.state !== 'ready');
}

/** A study's run scope with every key present. */
export function scopeOf(study) {
  const s = study?.run_scope ?? {};
  const f = s.filters ?? {};
  return {
    from: s.from ?? '',
    until: s.until ?? '',
    filters: {
      tz_offset_min: f.tz_offset_min ?? 0,
      timezone: f.timezone ?? '',
      weekdays: f.weekdays ?? [],
      sessions: f.sessions ?? [],
      include_dates: f.include_dates ?? [],
      exclude_dates: f.exclude_dates ?? [],
      on_window_end: 'hold',
      block_adds: true
    }
  };
}

/** Whether a run scope narrows anything. */
export function scopeActive(scope) {
  const f = scope?.filters ?? {};
  return !!(scope?.from || scope?.until || f.weekdays?.length || f.sessions?.length || f.include_dates?.length || f.exclude_dates?.length);
}

/* ── Arity */

/** How many datasets an action takes: `{ min, max }`. "many" means two or more, or as many
 *  as the catalog's `min_datasets` says (one or more for a scan or a backtest). */
export function arityRange(arity, minDatasets = null) {
  switch (arity) {
    case 'one':
      return { min: 1, max: 1 };
    case 'two':
      return { min: 2, max: 2 };
    case 'many':
      return { min: Number.isInteger(minDatasets) && minDatasets > 0 ? minDatasets : 2, max: Infinity };
    default:
      return { min: 0, max: 0 };
  }
}

/** `null` when `n` datasets fit the arity, else an i18n `{ key, params }` naming the rule
 *  ("at least 1 dataset" in the singular). */
export function checkArity(arity, n, minDatasets = null) {
  const { min, max } = arityRange(arity, minDatasets);
  if (n >= min && n <= max) return null;
  if (arity === 'one') return { key: 'lab.arity.needOne', params: { n } };
  if (arity === 'two') return { key: 'lab.arity.needTwo', params: { n } };
  if (arity === 'many') return { key: pluralKey(min, 'lab.arity.needMany'), params: { n, min } };
  return { key: 'lab.arity.needNone', params: { n } };
}

/** The i18n key for a count: `<key>One` for exactly one, `key` for any other count. */
export const pluralKey = (n, key) => (Number(n) === 1 ? `${key}One` : key);

/**
 * Toggle a dataset in an ordered selection. Order matters (the first of a pair, the target of
 * a regression), so an added id goes last. A single-dataset action swaps instead of growing.
 */
export function toggleSelection(selection, id, arity) {
  if (selection.includes(id)) return selection.filter((x) => x !== id);
  const { max } = arityRange(arity);
  if (max === 0) return selection;
  if (max === 1) return [id];
  if (selection.length >= max) return [...selection.slice(1), id];
  return [...selection, id];
}

/* ── Params */

/** Enum options as `[{ value, labelKey }]`, whether the catalog sends strings or objects
 *  (`option_labels`, when sent, names each option). */
export function enumOptions(param) {
  const named = Array.isArray(param.option_labels) && param.option_labels.length ? param.option_labels : null;
  return (named ?? param.options ?? []).map((o) =>
    o !== null && typeof o === 'object'
      ? { value: o.value, labelKey: o.label_key ?? null, label: o.label ?? String(o.value) }
      : { value: o, labelKey: null, label: String(o) }
  );
}

/** The arity of an action as an i18n key: `many` from one dataset reads "1 or more". */
export const arityKey = (a) => (a?.arity === 'many' && a?.min_datasets === 1 ? 'lab.arity.oneOrMore' : `lab.arity.${a?.arity}`);

/** The form's starting values: the declared default, else false for a bool, an empty list
 *  for a list, else empty (an object default as its JSON text). `prefill` (key -> value)
 *  wins over the declared default. */
export function paramDefaults(params = [], prefill = {}) {
  const out = {};
  for (const p of params) {
    const d = prefill?.[p.key] !== undefined && prefill[p.key] !== null && prefill[p.key] !== '' ? prefill[p.key] : p.default;
    if (p.type === 'list') out[p.key] = Array.isArray(d) ? d.map(String) : typeof d === 'string' && d ? splitList(d) : [];
    else if (p.type === 'int_list') out[p.key] = Array.isArray(d) ? d.join(', ') : d === undefined || d === null ? '' : String(d);
    else if (p.type === 'form') out[p.key] = formDefaults(p, d);
    else if (p.type === 'object') out[p.key] = d && typeof d === 'object' ? JSON.stringify(d, null, 2) : typeof d === 'string' ? d : '';
    else if (d !== undefined && d !== null) out[p.key] = d;
    else out[p.key] = p.type === 'bool' ? false : '';
  }
  return out;
}

/** A typed list: one entry per comma or line, trimmed, blanks and repeats dropped. */
export function splitList(v) {
  const raw = Array.isArray(v) ? v : String(v ?? '').split(/[,\n]/);
  const out = [];
  for (const x of raw) {
    const s = String(x ?? '').trim();
    if (s && !out.includes(s)) out.push(s);
  }
  return out;
}

/**
 * A list of whole numbers typed as text (`1, 5, 10`) or given as a list: `{ list, error }`.
 * Blanks and repeats are dropped, the order is kept. `error` is an i18n key, or `{ key,
 * params }`, when an entry is not a whole number, falls outside the param's bounds
 * (`min_value` / `max_value`, 0 and none by default), or the list is longer than its
 * `max_items`.
 */
export function parseIntList(raw, param = {}) {
  const parts = Array.isArray(raw) ? raw.map((x) => String(x ?? '')) : String(raw ?? '').split(/[,;\s]+/);
  const list = [];
  for (const s of parts.map((x) => x.trim()).filter(Boolean)) {
    if (!/^[+-]?\d+$/.test(s)) return { list: [], error: 'lab.param.err.intList' };
    const n = Number(s);
    const lo = Number.isFinite(param.min_value) ? param.min_value : Number.isFinite(param.min) ? param.min : 0;
    const hi = Number.isFinite(param.max_value) ? param.max_value : Number.isFinite(param.max) ? param.max : null;
    if (n < lo || (hi !== null && n > hi)) {
      const error = hi !== null ? { key: 'lab.param.err.intRange', params: { min: lo, max: hi } } : { key: 'lab.param.err.intMin', params: { min: lo } };
      return { list: [], error };
    }
    if (!list.includes(n)) list.push(n);
  }
  if (Number.isInteger(param.max_items) && list.length > param.max_items) {
    return { list: [], error: { key: 'lab.param.err.tooMany', params: { max: param.max_items } } };
  }
  return { list, error: null };
}

/** The placeholder of a whole-number list field: its default as typed (`1, 5, 20`) when it
 *  has one, else null (the page shows its generic example). */
export function intListPlaceholder(param = {}) {
  const d = param?.default;
  const list = Array.isArray(d) ? d : typeof d === 'number' ? [d] : typeof d === 'string' ? d.split(/[,;\s]+/).filter(Boolean) : [];
  return list.length ? list.join(', ') : null;
}

/** The key a `form` param's value names its variant under (`kind` unless the catalog says). */
export const formDiscriminator = (param) => param?.discriminator || 'kind';

/** The variant a `form` value holds, or null. */
export function formVariantOf(param, value) {
  if (!isPlainObject(value)) return null;
  const id = value[formDiscriminator(param)];
  return (param?.variants ?? []).find((v) => String(v.id) === String(id ?? '')) ?? null;
}

/**
 * A `form` param's starting value: the variant its default (or prefill) names, else the first
 * one, with that variant's fields at their own defaults (a value given for a field wins).
 */
export function formDefaults(param, given = null) {
  const variants = param?.variants ?? [];
  const v = formVariantOf(param, given) ?? variants[0];
  if (!v) return {};
  return { [formDiscriminator(param)]: v.id, ...paramDefaults(v.fields ?? [], isPlainObject(given) ? given : {}) };
}

/** The value after picking variant `id`: its fields at their defaults, except a field of the
 *  same key the old variant had, whose value carries over. */
export function switchFormVariant(param, prev, id) {
  const v = (param?.variants ?? []).find((x) => String(x.id) === String(id));
  if (!v) return prev;
  const keep = {};
  for (const f of v.fields ?? []) {
    const old = prev?.[f.key];
    if (old !== undefined && old !== null && old !== '') keep[f.key] = old;
  }
  return { [formDiscriminator(param)]: v.id, ...paramDefaults(v.fields ?? []), ...keep };
}

/** The errors of one `form` param's fields, their `<key>.` prefix taken off. */
export function nestedErrors(errors = {}, key) {
  const pre = `${key}.`;
  return Object.fromEntries(Object.entries(errors).filter(([k]) => k.startsWith(pre)).map(([k, e]) => [k.slice(pre.length), e]));
}

const DAY_KEYS = ['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun'];

/** The days of a weekday list (1 = Monday to 7 = Sunday) as i18n keys, in the order typed;
 *  a number outside 1..7 is left out. */
export function weekdayKeys(list = []) {
  return list.filter((n) => Number.isInteger(n) && n >= 1 && n <= 7).map((n) => `lab.word.day.${DAY_KEYS[n - 1]}`);
}

/** Whether a param shows, by its `when: { key, in: [values] }`: shown only while the param it
 *  names holds one of those values and is itself shown. A param without `when` always shows. */
export function paramVisible(param, values = {}, params = [], depth = 0) {
  const w = param?.when;
  if (!w || !w.key) return true;
  if (depth > 8) return false;
  const list = Array.isArray(w.in) ? w.in : [w.in];
  const v = values?.[w.key];
  if (!list.some((x) => String(x) === String(v ?? ''))) return false;
  const parent = params.find((x) => x.key === w.key);
  return parent ? paramVisible(parent, values, params, depth + 1) : true;
}

/** The params that show for these values, in catalog order. */
export const visibleParams = (params = [], values = {}) => params.filter((p) => paramVisible(p, values, params));

const isEmpty = (v) =>
  v === undefined || v === null || (typeof v === 'string' && v.trim() === '') || (Array.isArray(v) && v.length === 0);

const ISO_DAY = /^\d{4}-\d\d-\d\d$/;

/**
 * Turn form values into the request `params`. Returns `{ body, errors }`: `errors` maps a
 * param key to an i18n key, and is empty when the form can be sent. An optional field left
 * empty is left out of the body, so the server's own default applies. A param its `when`
 * hides is neither checked nor sent. A `date` goes as `YYYY-MM-DD`, a `list` as an array of
 * strings, a `ref` as the id or ticker picked.
 */
export function buildParams(params = [], values = {}) {
  const body = {};
  const errors = {};
  for (const p of params) {
    if (!paramVisible(p, values, params)) continue;
    const raw = values[p.key];
    if (p.type === 'bool') {
      body[p.key] = !!raw;
      continue;
    }
    if (isEmpty(raw)) {
      if (p.required) errors[p.key] = 'lab.param.err.required';
      continue;
    }
    if (p.type === 'number' || p.type === 'integer') {
      const n = typeof raw === 'number' ? raw : Number(String(raw).trim());
      if (!Number.isFinite(n)) errors[p.key] = 'lab.param.err.number';
      else if (p.type === 'integer' && (!Number.isInteger(n) || n < 0)) errors[p.key] = 'lab.param.err.integer';
      else body[p.key] = n;
    } else if (p.type === 'enum') {
      const opt = enumOptions(p).find((o) => String(o.value) === String(raw));
      if (!opt) errors[p.key] = 'lab.param.err.option';
      else body[p.key] = opt.value;
    } else if (p.type === 'list') {
      const list = splitList(raw);
      if (!list.length) {
        if (p.required) errors[p.key] = 'lab.param.err.required';
      } else body[p.key] = list;
    } else if (p.type === 'int_list') {
      const r = parseIntList(raw, p);
      if (r.error) errors[p.key] = r.error;
      else if (r.list.length) body[p.key] = r.list;
      else if (p.required) errors[p.key] = 'lab.param.err.required';
    } else if (p.type === 'form') {
      const variant = formVariantOf(p, raw);
      if (!variant) {
        errors[p.key] = 'lab.param.err.option';
        continue;
      }
      const sub = buildParams(variant.fields ?? [], raw);
      for (const [k, e] of Object.entries(sub.errors)) errors[`${p.key}.${k}`] = e;
      body[p.key] = { [formDiscriminator(p)]: variant.id, ...sub.body };
    } else if (p.type === 'object') {
      let v = raw;
      if (typeof raw === 'string') {
        try {
          v = JSON.parse(raw);
        } catch {
          v = null;
        }
      }
      if (!isPlainObject(v)) errors[p.key] = 'lab.param.err.object';
      else body[p.key] = v;
    } else if (p.type === 'date') {
      const s = String(raw).trim();
      if (!ISO_DAY.test(s) || Number.isNaN(Date.parse(`${s}T00:00:00Z`))) errors[p.key] = 'lab.param.err.date';
      else body[p.key] = s;
    } else {
      body[p.key] = String(raw).trim();
    }
  }
  return { body, errors };
}

/** The most datasets one batch runs over (the server refuses more). */
export const BATCH_MAX = 100;

/**
 * A universe the server cannot guess: a shown `ref: 'universe'` param left empty while the
 * study has several universes (with one, the server takes it). `{ key: i18n key }` errors.
 */
export function universeRefErrors(params = [], values = {}, universeCount = 0) {
  const errors = {};
  if (universeCount < 2) return errors;
  for (const p of visibleParams(params, values)) {
    if (p.type === 'ref' && p.ref === 'universe' && isEmpty(values[p.key])) errors[p.key] = 'lab.param.err.universe';
  }
  return errors;
}

/** A label key as readable text when no pack holds it: its last segment, words split, the
 *  first letter up (`lab.metric.profile.max_drawdown` -> `Max drawdown`). */
export function keyLabel(key) {
  const last = String(key ?? '').split('.').filter(Boolean).at(-1) ?? '';
  const s = humanKey(last);
  return s ? s[0].toUpperCase() + s.slice(1) : '';
}

/* ── Result */

export const isScalar = (v) => v === null || ['number', 'string', 'boolean'].includes(typeof v);
const isPlainObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

/** A non-empty array of objects whose values are all scalars: it reads as a table. */
export function isFlatTable(v) {
  return (
    Array.isArray(v) &&
    v.length > 0 &&
    v.every((r) => isPlainObject(r) && Object.values(r).every(isScalar))
  );
}

/** Column keys of a flat table, in order of first appearance across the rows. */
export function tableColumns(rows) {
  const cols = [];
  const seen = new Set();
  for (const r of rows) {
    for (const k of Object.keys(r)) {
      if (!seen.has(k)) {
        seen.add(k);
        cols.push(k);
      }
    }
  }
  return cols;
}

/**
 * Split a stored result into sections for the generic renderer. A section is
 * `{ path, tiles, tables, tree }`: scalars become stat tiles, arrays of flat objects become
 * tables, nested objects become sections of their own (down to `maxDepth`), and anything else
 * (series, nested arrays, deeper objects) is kept in `tree`, shown as a collapsible JSON tree.
 * Empty sections are dropped; the order is the result's own key order.
 */
export function classifyResult(value, maxDepth = 3) {
  const sections = [];
  const walk = (v, path, depth) => {
    const sec = { path, tiles: [], tables: [], tree: null };
    const nested = [];
    const keep = (k, x) => {
      sec.tree ??= {};
      sec.tree[k] = x;
    };
    if (isScalar(v)) {
      sec.tiles.push({ key: path.at(-1) ?? 'value', value: v });
    } else if (isFlatTable(v)) {
      sec.tables.push({ key: path.at(-1) ?? 'rows', columns: tableColumns(v), rows: v });
    } else if (Array.isArray(v)) {
      sec.tree = v;
    } else {
      for (const [k, x] of Object.entries(v)) {
        if (isScalar(x)) sec.tiles.push({ key: k, value: x });
        else if (isFlatTable(x)) sec.tables.push({ key: k, columns: tableColumns(x), rows: x });
        else if (isPlainObject(x) && depth < maxDepth) nested.push([k, x]);
        else keep(k, x);
      }
    }
    const treeEmpty = sec.tree === null || (isPlainObject(sec.tree) && !Object.keys(sec.tree).length);
    if (sec.tiles.length || sec.tables.length || !treeEmpty) sections.push(sec);
    for (const [k, x] of nested) walk(x, [...path, k], depth + 1);
  };
  if (value !== undefined) walk(value, [], 0);
  return sections;
}

/** A key as a readable label: `max_drawdown` -> `max drawdown`. */
export const humanKey = (k) => String(k).replace(/[_.]+/g, ' ').trim();

/* ── Result view (the catalog `view` of an action) */

/**
 * The value at a dotted path: `a.b`, `rows.0.x` and `rows[0].x` all read; an empty path is
 * the value itself; a step through a missing or scalar value gives undefined.
 */
export function resolvePath(obj, path) {
  if (path === undefined || path === null || path === '') return obj;
  const parts = String(path)
    .replace(/\[(\d+)\]/g, '.$1')
    .split('.')
    .filter((p) => p !== '');
  let cur = obj;
  for (const p of parts) {
    if (cur === null || cur === undefined || typeof cur !== 'object') return undefined;
    cur = cur[Array.isArray(cur) && /^\d+$/.test(p) ? Number(p) : p];
  }
  return cur;
}

/**
 * A field of a row by its data key: the row's own property of that exact name first (a
 * series or a column named after a ticker such as `CSPX.L` is a literal name, never a path),
 * else the key read as a path (`a.b`).
 */
export function fieldOf(obj, key) {
  if (key === undefined || key === null || key === '') return obj;
  if (obj !== null && typeof obj === 'object' && Object.hasOwn(obj, String(key))) return obj[String(key)];
  return resolvePath(obj, key);
}

/** A key that names an asset (a ticker or a symbol): it reads in the figure face. */
export const isTickerKey = (key) => /(^|\.)(ticker|symbol)$/.test(String(key ?? ''));

const WORDS = new Set(['low', 'normal', 'high', 'n/a', 'up', 'down', 'range']);
const WEEKDAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/**
 * The i18n key of a data word a result writes in English (a volatility regime, a trend state,
 * a weekday, a month, an hour bucket `00h`): `{ key, params? }`, or null for any other text
 * (a ticker, a note), which shows as written.
 */
export function wordKey(v) {
  if (typeof v !== 'string') return null;
  if (WORDS.has(v)) return { key: `lab.word.${v === 'n/a' ? 'na' : v}` };
  if (WEEKDAYS.includes(v)) return { key: `lab.word.day.${v.toLowerCase()}` };
  if (MONTHS.includes(v)) return { key: `lab.word.month.${v.toLowerCase()}` };
  const h = /^(\d\d)h$/.exec(v);
  return h ? { key: 'lab.word.hour', params: { h: h[1] } } : null;
}

/** An action's result view `{ metrics, charts, tables }`, each a list (malformed entries
 *  dropped), or null when the action declares nothing to show. */
export function viewOf(action) {
  const v = action?.view;
  if (!isPlainObject(v)) return null;
  const list = (x) => (Array.isArray(x) ? x.filter(isPlainObject) : []);
  const out = {
    metrics: list(v.metrics).filter((m) => typeof m.path === 'string'),
    charts: list(v.charts).filter((c) => typeof c.path === 'string' || typeof c.x === 'string'),
    tables: list(v.tables).filter((tb) => typeof tb.path === 'string')
  };
  return out.metrics.length || out.charts.length || out.tables.length ? out : null;
}

/** The key figures of a run: the first `max` metrics of its action's view (those the
 *  catalog marks `key: false` left out), each with the value read from the result
 *  (`undefined` when the path is not there). */
export function keyFigures(action, result, max = 8) {
  const v = viewOf(action);
  if (!v) return [];
  return shownMetrics(v.metrics.filter((m) => m.key !== false), result)
    .slice(0, max)
    .map((m) => ({ ...m, value: resolvePath(result, m.path), decimals: decimalsOf(m, result) }));
}

/** The decimals a plain number of `spec` is written with: the whole number at its
 *  `decimals_path` in the result (the precision of its source), else undefined. */
export function decimalsOf(spec, result) {
  const d = spec?.decimals_path ? resolvePath(result, spec.decimals_path) : undefined;
  return Number.isInteger(d) && d >= 0 && d <= 10 ? d : undefined;
}

/** A figure that says nothing: absent, null, zero or an empty text. */
const emptyFigure = (v) => v === undefined || v === null || v === 0 || v === '' || (typeof v === 'string' && !v.trim());

/** The metrics a result shows: one the catalog marks `hide_empty` (a figure only some results
 *  hold, such as the count of failed assets) only when the result has a value for it. */
export const shownMetrics = (metrics = [], result) => metrics.filter((m) => !((m.hide_empty === true || m.name === 'failed') && emptyFigure(resolvePath(result, m.path))));

const DATE_LIKE = /^\d{4}-\d\d-\d\d(?:[T ]\d\d:\d\d(?::\d\d(?:\.\d+)?)?(?:Z|[+-]\d\d:?\d\d)?)?$/;
const numOrNull = (v) => {
  if (typeof v === 'number') return Number.isFinite(v) ? v : null;
  if (typeof v === 'string' && v.trim() !== '' && Number.isFinite(Number(v))) return Number(v);
  return null;
};

/**
 * The data of a catalog chart from a stored result, ready to draw:
 * `{ kind, xKind: 'time'|'value'|'category', x: [..], series: [{ key, values: [..] }] }`, or
 * for a heatmap `{ kind: 'heatmap', xCats, yCats, cells: [[xi, yi, v]] }`; null when the
 * data is not there.
 *
 * `shape: 'rows'`: `path` is an array of rows (objects, or arrays read by index `"0"`, `"1"`),
 * `x` and each `y` are keys (or dotted paths) inside a row; `y: ['*']` is every numeric key
 * of the rows other than `x`, each its own series. `shape: 'columns'`: `x` and each `y` are paths to parallel arrays,
 * read inside the object at `path` first, then from the result's root. Without `shape`, an
 * array of objects at `path` reads as rows. A heatmap in rows reads `x` as the column, `y[0]`
 * as the row and `y[1]` as the value; in columns, `x` is the labels and `y[0]` the matrix
 * (`y[1]`, when given, the row labels). Time x values are epoch ms. Points without an x are
 * dropped; a value that is not a number is a gap (null).
 */
export function chartData(result, chart) {
  if (!chart) return null;
  let ys = (Array.isArray(chart.y) ? chart.y : chart.y !== undefined && chart.y !== null ? [chart.y] : []).map(String);
  const base = resolvePath(result, chart.path);
  const isRow = (r) => r !== null && typeof r === 'object';
  const shape = chart.shape ?? (Array.isArray(base) && base.some(isRow) && chart.path ? 'rows' : 'columns');
  const scope = isPlainObject(base) ? base : result;
  const at = (p) => {
    const v = fieldOf(scope, p);
    return v === undefined && scope !== result ? fieldOf(result, p) : v;
  };

  if (chart.kind === 'heatmap') {
    if (shape === 'rows') {
      if (!Array.isArray(base) || ys.length < 2) return null;
      const rows = base.filter(isRow);
      const xCats = [];
      const yCats = [];
      const cells = [];
      for (const r of rows) {
        const cx = fieldOf(r, chart.x);
        const cy = fieldOf(r, ys[0]);
        if (cx === undefined || cx === null || cy === undefined || cy === null) continue;
        if (!xCats.includes(String(cx))) xCats.push(String(cx));
        if (!yCats.includes(String(cy))) yCats.push(String(cy));
        cells.push([xCats.indexOf(String(cx)), yCats.indexOf(String(cy)), numOrNull(fieldOf(r, ys[1]))]);
      }
      return cells.length ? { kind: 'heatmap', xCats, yCats, cells } : null;
    }
    const labels = at(chart.x);
    const matrix = at(ys[0]);
    if (!Array.isArray(labels) || !Array.isArray(matrix)) return null;
    const rowLabels = ys[1] ? at(ys[1]) : labels;
    const yCats = (Array.isArray(rowLabels) ? rowLabels : labels).map(String);
    const cells = [];
    matrix.forEach((row, yi) => {
      if (Array.isArray(row)) row.forEach((v, xi) => cells.push([xi, yi, numOrNull(v)]));
    });
    return cells.length ? { kind: 'heatmap', xCats: labels.map(String), yCats, cells } : null;
  }

  let xs = [];
  let cols = [];
  let rows = null;
  if (shape === 'rows') {
    if (!Array.isArray(base)) return null;
    rows = base.filter(isRow);
    if (ys.length === 1 && ys[0] === '*') {
      ys = [];
      for (const r of rows) for (const [k, v] of Object.entries(r)) if (k !== String(chart.x) && typeof v === 'number' && !ys.includes(k)) ys.push(k);
    }
    xs = rows.map((r) => fieldOf(r, chart.x));
    cols = ys.map((k) => rows.map((r) => fieldOf(r, k)));
  } else {
    const xv = at(chart.x);
    if (!Array.isArray(xv)) return null;
    xs = xv;
    cols = ys.map((k) => {
      const v = at(k);
      return Array.isArray(v) ? v : [];
    });
  }
  const keep = xs.map((x, i) => i).filter((i) => xs[i] !== undefined && xs[i] !== null && xs[i] !== '');
  if (!keep.length || !ys.length) return null;
  const xVals = keep.map((i) => xs[i]);
  const allNum = xVals.every((v) => typeof v === 'number' && Number.isFinite(v));
  const allDate = xVals.every((v) => typeof v === 'string' && DATE_LIKE.test(v) && Number.isFinite(Date.parse(v)));
  const xKind = chart.kind === 'bar' && !allDate ? 'category' : allDate ? 'time' : allNum ? 'value' : 'category';
  let x = xKind === 'time' ? xVals.map((v) => Date.parse(v)) : xKind === 'category' ? xVals.map(String) : xVals;
  const series = ys.map((key, j) => ({ key, values: keep.map((i) => numOrNull(cols[j][i])) }));
  // Whole numbers on a value axis (bars before and after an event) read as whole numbers.
  const xFormat = xKind === 'value' && xVals.every((v) => Number.isInteger(v)) ? 'int' : undefined;
  const out = { kind: chart.kind ?? 'line', xKind, x, series, ...(xFormat ? { xFormat } : {}) };
  if (!rows) return fillPeriods(out, chart);
  const kept = keep.map((i) => rows[i]);
  if (xKind === 'category') out.x = uniqueCategories(x, kept);
  // Each point's name (an asset on a scatter): the chart's `point_label` key, else the row's
  // own label, ticker or name.
  out.labels = kept.map((r) => {
    const v = chart.point_label ? fieldOf(r, chart.point_label) : r.label ?? r.ticker ?? r.name;
    return v === undefined || v === null ? null : String(v);
  });
  return fillPeriods(out, chart);
}

/** A period label and its place on a calendar count: `2025` (years), `2025-03` (months),
 *  `2025-Q2` (quarters). Null for anything else. */
function periodIndex(v) {
  const s = String(v);
  let m = /^(\d{4})$/.exec(s);
  if (m) return { unit: 'y', i: Number(m[1]) };
  m = /^(\d{4})-(\d\d)$/.exec(s);
  if (m && Number(m[2]) >= 1 && Number(m[2]) <= 12) return { unit: 'm', i: Number(m[1]) * 12 + Number(m[2]) - 1 };
  m = /^(\d{4})-?Q([1-4])$/i.exec(s);
  if (m) return { unit: 'q', i: Number(m[1]) * 4 + Number(m[2]) - 1 };
  return null;
}

const periodLabel = (unit, i, like) => {
  if (unit === 'y') return String(i);
  if (unit === 'm') return `${Math.floor(i / 12)}-${String((i % 12) + 1).padStart(2, '0')}`;
  return `${Math.floor(i / 4)}${/-Q/i.test(like) ? '-' : ''}Q${(i % 4) + 1}`;
};

/**
 * A bar chart of counts (`y_format: 'int'`) over a regular period sequence (years, quarters
 * or months, in order) with the periods nothing happened in filled with zero, so the axis is
 * the calendar and an empty month shows as an empty month. Any other chart comes back as is.
 */
export function fillPeriods(data, chart = {}) {
  if (!data || data.kind !== 'bar' || data.xKind !== 'category' || chart?.y_format !== 'int' || data.x.length < 2) return data;
  const idx = data.x.map(periodIndex);
  if (idx.some((p) => !p || p.unit !== idx[0].unit)) return data;
  for (let k = 1; k < idx.length; k++) if (idx[k].i <= idx[k - 1].i) return data;
  const first = idx[0].i;
  const last = idx[idx.length - 1].i;
  if (last - first + 1 === idx.length || last - first > 2000) return data;
  const at = new Map(idx.map((p, k) => [p.i, k]));
  const x = [];
  const series = data.series.map((s) => ({ ...s, values: [] }));
  const labels = data.labels ? [] : null;
  for (let i = first; i <= last; i++) {
    const k = at.get(i);
    x.push(k === undefined ? periodLabel(idx[0].unit, i, data.x[0]) : data.x[k]);
    series.forEach((s, j) => s.values.push(k === undefined ? 0 : data.series[j].values[k]));
    if (labels) labels.push(k === undefined ? null : data.labels[k]);
  }
  return { ...data, x, series, ...(labels ? { labels } : {}) };
}

/**
 * Category labels made unique: a label two rows share gets the row's `provider` added
 * (`AAPL (alpaca)`), and if that still repeats, its rank (`AAPL #2`), so no two bars or ticks
 * read the same.
 */
export function uniqueCategories(labels = [], rows = []) {
  const count = (list) => list.reduce((m, v) => m.set(v, (m.get(v) ?? 0) + 1), new Map());
  const first = count(labels);
  let out = labels.map((v, i) => (first.get(v) > 1 && rows[i]?.provider ? `${v} (${rows[i].provider})` : v));
  const second = count(out);
  const seen = new Map();
  out = out.map((v) => {
    if (second.get(v) < 2) return v;
    const n = (seen.get(v) ?? 0) + 1;
    seen.set(v, n);
    return n === 1 ? v : `${v} #${n}`;
  });
  return out;
}

/**
 * The series of a line or area chart as drawn. On a time or value axis each series is the
 * list of its own `[x, y]` points in x order, the points where it has no value left out: a
 * series that shares the axis with others stamped on other dates (a union axis) is still one
 * continuous straight line over its own points, never broken into dashes. On a category axis
 * the values stay by index (the axis is the categories) and the chart joins over a gap.
 */
export function lineSeries(data) {
  if (!data || data.kind === 'heatmap' || !Array.isArray(data.series)) return [];
  if (data.xKind === 'category') return data.series.map((s) => ({ key: s.key, data: s.values.slice() }));
  return data.series.map((s) => {
    const pts = [];
    s.values.forEach((v, i) => {
      const x = data.x[i];
      if (v !== null && v !== undefined && Number.isFinite(v) && Number.isFinite(x)) pts.push([x, v]);
    });
    pts.sort((a, b) => a[0] - b[0]);
    return { key: s.key, data: pts };
  });
}

/** The points of a scatter: `{ value: [x, y], name }`, a point without both numbers dropped. */
export function scatterPoints(data, j = 0) {
  const s = data?.series?.[j];
  if (!s) return [];
  const out = [];
  s.values.forEach((v, i) => {
    const x = data.x[i];
    if (v !== null && Number.isFinite(v) && typeof x === 'number' && Number.isFinite(x)) out.push({ value: [x, v], name: data.labels?.[i] ?? null });
  });
  return out;
}

const DASHES = ['solid', 'dashed', 'dotted'];

/**
 * The series colours of a Lab chart, as theme tokens in draw order: the design system's data
 * hues that stay apart from each other and readable on the surface in both themes (the
 * dominant data colour, amber, teal, violet). The paler steps of the teal ramp are left out:
 * they read as one mint on a light surface. Past these, `seriesStyle` changes the line style.
 */
export const SERIES_TOKENS = ['--data-1', '--otw-amber', '--data-2', '--otw-violet'];

/** How series `i` is drawn when the palette has `slots` colours: its colour slot, and a line
 *  style that changes each time the colours come round again, so two series never look the
 *  same. */
export function seriesStyle(i, slots = 8) {
  const n = Math.max(1, slots);
  return { slot: i % n, dash: DASHES[Math.floor(i / n) % DASHES.length] };
}

/** The legend swatch of a line series: a short stroke drawn in its dash (`solid`, `dashed`,
 *  `dotted`), as a chart path the legend fills with the series colour (dimmed when hidden). */
export function legendSwatch(dash = 'solid') {
  const seg = (x, w) => `M${x} 0h${w}v2h-${w}z`;
  if (dash === 'dashed') return `path://${seg(0, 7)}${seg(9, 7)}${seg(18, 7)}`;
  if (dash === 'dotted') return `path://${[0, 5.75, 11.5, 17.25, 23].map((x) => seg(x, 2)).join('')}`;
  return `path://${seg(0, 25)}`;
}

/**
 * How many decimals an axis needs so its ticks read apart: from the span of the values drawn
 * (`lo` to `hi`, times `scale`, 100 for a fraction shown as a percent). A flat span reads by
 * the size of the value itself.
 */
export function axisDecimals(lo, hi, scale = 1) {
  if (!Number.isFinite(lo) || !Number.isFinite(hi)) return 2;
  const span = Math.abs(hi - lo) * scale;
  // About five ticks over the span (the chart's own split), each a round step.
  const ref = span > 0 ? span / 5 : (Math.max(Math.abs(hi), Math.abs(lo)) * scale) / 10;
  if (!(ref > 0)) return 0;
  return Math.min(8, Math.max(0, -Math.floor(Math.log10(ref))));
}

/**
 * The decimals of a fraction shown as a percent: 2, or more for a small one so it keeps two
 * significant digits (0.00002 reads 0.0020 %, never a bare 0.00 %). Exactly zero keeps 2.
 */
export function pctDecimals(fraction) {
  const p = Math.abs(Number(fraction)) * 100;
  if (!Number.isFinite(p) || p === 0 || p >= 0.1) return 2;
  return Math.min(8, Math.ceil(-Math.log10(p)) + 1);
}

/** [from, unit, suffix]: thousands only from ten thousand up. */
const COMPACT = [
  [1e12, 1e12, 'T'],
  [1e9, 1e9, 'B'],
  [1e6, 1e6, 'M'],
  [1e4, 1e3, 'K']
];

/**
 * A large amount in short form: `{ value, digits, suffix }` with three significant digits
 * (4942319057000 -> 4.94 T, 416161000000 -> 416 B, 12345 -> 12.3 K). Under ten thousand
 * the value stays whole with 2 decimals and no suffix. The sign stays on `value`.
 */
export function compactNumber(n) {
  const a = Math.abs(n);
  const digits = (m) => (m >= 100 ? 0 : m >= 10 ? 1 : 2);
  for (let i = 0; i < COMPACT.length; i++) {
    const [from, unit, suffix] = COMPACT[i];
    if (a < from) continue;
    const m = a / unit;
    // 999.96 B rounds to 1.00 T, not 1000 B.
    if (i > 0 && Number(m.toPrecision(3)) >= 1000) {
      const [, up, upSuffix] = COMPACT[i - 1];
      return { value: Math.sign(n) * (a / up), digits: digits(a / up), suffix: upSuffix };
    }
    return { value: Math.sign(n) * m, digits: digits(m), suffix };
  }
  return { value: n, digits: 2, suffix: '' };
}

/** `{name}` placeholders of a label filled from `params`; a name without a value stays. */
export function fillTemplate(text, params = {}) {
  return String(text ?? '').replace(/\{(\w+)\}/g, (m, k) => (params?.[k] === undefined || params[k] === null ? m : String(params[k])));
}

/**
 * The values a label template of a view entry is filled with: its `label_args` (name -> path
 * into the result), and `h` read from `key.horizon` when the entry says nothing of it (the
 * horizon the key figures are read at). Only values the result holds.
 */
export function labelParams(spec, result) {
  const out = {};
  for (const [name, path] of Object.entries(isPlainObject(spec?.label_args) ? spec.label_args : {})) {
    const v = typeof path === 'string' ? resolvePath(result, path) : path;
    if (v !== undefined && v !== null) out[name] = v;
  }
  if (out.h === undefined) {
    const h = resolvePath(result, 'key.horizon');
    if (h !== undefined && h !== null) out.h = h;
  }
  return out;
}

/** Formats of the figures a verdict names, where the verdict does not give its own. */
const VERDICT_FORMATS = {
  mean: 'pct',
  base_mean: 'pct',
  hit_rate: 'pct',
  base_hit_rate: 'pct',
  edge: 'pct',
  total_return: 'pct',
  mean_return: 'pct',
  correlation: 'number',
  score: 'number',
  p_vs_base: 'number',
  p: 'number',
  p_value: 'number',
  n: 'int',
  horizon: 'int',
  h: 'int',
  overlap: 'int',
  profitable: 'int',
  assets: 'int'
};

const VERDICT_META = new Set(['code', 'key', 'text', 'sentence', 'sentence_key', 'rule', 'label', 'formats']);
/** Verdict figures that are a gain or a loss: written with their sign. */
const VERDICT_SIGNED = new Set(['mean', 'base_mean', 'edge', 'total_return', 'mean_return']);

/**
 * A result's verdict as the page writes it: `{ code, keys, generic, params, text }`. `keys`
 * are the i18n templates to try in order (the verdict's `sentence_key`, then the action's);
 * `generic` the shared one for its code, tried after the server's own sentence `text`.
 * `params` maps each placeholder to `{ value, format, signed }`: the verdict's `args` as the
 * server wrote them, else each figure it carries (a number or a word, never computed here).
 * Null without a verdict code.
 */
export function verdictOf(result, actionId = '') {
  const v = result?.verdict;
  if (!isPlainObject(v) || typeof v.code !== 'string' || !v.code) return null;
  const params = {};
  if (isPlainObject(v.args)) {
    for (const [k, a] of Object.entries(v.args)) {
      if (isPlainObject(a) && a.value !== null && a.value !== undefined) params[k] = { value: a.value, format: a.format || 'number', signed: !!a.signed };
    }
  } else {
    const formats = isPlainObject(v.formats) ? v.formats : {};
    const take = (k, x) => {
      if (x === null || x === undefined || VERDICT_META.has(k) || typeof x === 'object') return;
      params[k] = { value: x, format: formats[k] ?? (typeof x === 'number' ? VERDICT_FORMATS[k] ?? 'number' : 'text'), signed: typeof x === 'number' && VERDICT_SIGNED.has(k) };
    };
    for (const [k, x] of Object.entries(v)) take(k, x);
    if (isPlainObject(v.figures)) for (const [k, x] of Object.entries(v.figures)) take(k, x);
  }
  const own = [v.sentence_key, v.key].find((k) => typeof k === 'string' && k) ?? null;
  const keys = [...new Set([own, actionId ? `lab.verdict.${actionId}.${v.code}` : null].filter(Boolean))];
  const text = typeof v.sentence === 'string' ? v.sentence : typeof v.text === 'string' ? v.text : '';
  return { code: v.code, keys, generic: `lab.verdict.${v.code}`, params, text };
}

/** A table column's currency: its own code, else the row's `currency` (or the field the
 *  column names), else the result's. Null when none is known. */
export function currencyOf(spec, row = null, result = null) {
  const code = (x) => (typeof x === 'string' && /^[A-Za-z]{3,5}$/.test(x.trim()) ? x.trim().toUpperCase() : null);
  return (
    code(spec?.currency) ??
    (spec?.currency_key && row ? code(resolvePath(row, spec.currency_key)) : null) ??
    (spec?.currency_path && result ? code(resolvePath(result, spec.currency_path)) : null) ??
    code(row?.currency) ??
    code(result?.currency) ??
    null
  );
}

/** The rows of a catalog table from a stored result: the objects of the array at `path`
 *  (an object of objects reads as its values); [] when there is none. */
export function tableRows(result, spec) {
  const v = resolvePath(result, spec?.path);
  if (Array.isArray(v)) return v.filter(isPlainObject);
  if (isPlainObject(v) && Object.values(v).every(isPlainObject)) return Object.entries(v).map(([k, r]) => ({ key: k, ...r }));
  return [];
}

/* ── Comparison (a batch of one action over several datasets) */

/** A cell value as a number to sort or scale on; null when it is not one. */
export const figureNumber = numOrNull;

/**
 * Comparison rows sorted on `sort = { key, dir }`: key `label` sorts by the row label, any
 * other by `values[key]` (numbers as numbers, the rest as text). Empty cells and failed rows
 * go last either way. Without a sort the server's order stays.
 */
export function sortComparison(rows = [], sort = null) {
  if (!sort?.key) return rows;
  const dir = sort.dir === 'desc' ? -1 : 1;
  const val = (r) => (sort.key === 'label' ? r.label : sort.key === VERDICT_COLUMN ? verdictRank(rowVerdict(r)) : r.values?.[sort.key]);
  return [...rows].sort((a, b) => {
    const x = val(a);
    const y = val(b);
    const nx = x === null || x === undefined || x === '';
    const ny = y === null || y === undefined || y === '';
    if (nx || ny) return nx === ny ? 0 : nx ? 1 : -1;
    const fx = numOrNull(x);
    const fy = numOrNull(y);
    if (fx !== null && fy !== null) return (fx - fy) * dir;
    return String(x).localeCompare(String(y)) * dir;
  });
}

/** The key of the verdict column of a comparison (never a figure key: those are words). */
export const VERDICT_COLUMN = '__verdict';

/** How a verdict code reads beside a figure: `up` (above its baseline, beats buy and hold),
 *  `down` (below it, trails it), else null (no edge, too few, a match quality). */
const VERDICT_TONE = { above: 'up', beats_hold: 'up', cointegrated: 'up', below: 'down', trails_hold: 'down' };
export const verdictTone = (code) => VERDICT_TONE[code] ?? null;

/** A comparison row's verdict as the server sends it, a code (`"above"`) or `{ code, params }`:
 *  `{ code, params }`, or null when the row has none. */
export function rowVerdict(row) {
  const v = row?.verdict;
  if (typeof v === 'string' && v) return { code: v, params: {} };
  if (isPlainObject(v) && typeof v.code === 'string' && v.code) return { code: v.code, params: isPlainObject(v.params) ? v.params : isPlainObject(v.args) ? v.args : {} };
  return null;
}

/** A verdict's place in a sort: up first in a descending sort, down last, the rest between;
 *  null without a verdict (it goes last either way). */
export function verdictRank(v) {
  if (!v) return null;
  const tone = verdictTone(v.code);
  return tone === 'up' ? 2 : tone === 'down' ? 0 : 1;
}

/** Headers made unique: a header two columns share gets its column key added, so each
 *  header of a file reads once. */
export function uniqueHeaders(headers = [], keys = []) {
  const count = headers.reduce((m, h) => m.set(h, (m.get(h) ?? 0) + 1), new Map());
  const out = headers.map((h, i) => (count.get(h) > 1 ? `${h} (${keys[i] ?? i + 1})` : h));
  const seen = new Set();
  return out.map((h, i) => {
    let v = h;
    for (let n = 2; seen.has(v); n++) v = `${h} #${n}`;
    seen.add(v);
    return v;
  });
}

/** One CSV field (RFC 4180 quoting). */
const csvField = (v) => {
  const s = v === null || v === undefined ? '' : String(v);
  return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
};

/** A comparison cell as a file holds it: a percent as percent points, a day as `YYYY-MM-DD`,
 *  a bar time as `YYYY-MM-DD HH:MM` (UTC as stored), a number as is, the rest as text. */
export function sheetCell(v, format = 'number', intraday = undefined) {
  if (v === null || v === undefined || v === '') return '';
  if (format === 'text' || typeof v === 'boolean') return typeof v === 'object' ? JSON.stringify(v) : String(v);
  if (format === 'date' || format === 'datetime') {
    const s = String(v);
    if (!/^\d{4}-\d\d-\d\d/.test(s)) return s;
    if (format === 'date' || intraday === false) return s.slice(0, 10);
    const t = /T(\d\d:\d\d)/.exec(s);
    return t ? `${s.slice(0, 10)} ${t[1]}` : s.slice(0, 10);
  }
  const n = numOrNull(v);
  if (n === null) return typeof v === 'object' ? JSON.stringify(v) : String(v);
  if (format === 'pct') return String(Number((n * 100).toPrecision(12)));
  if (format === 'int') return String(Math.round(n));
  return String(n);
}

/**
 * A comparison as CSV text: exactly the `columns` given, in their order (`[{ key, label,
 * format, text? }]`, `text(row)` for a column that is not a figure, such as the asset or the
 * verdict), one line per row in the order given, each header once (`uniqueHeaders`). A
 * percent column says so in its header.
 */
export function comparisonCsv(rows = [], columns = [], intraday = undefined) {
  const heads = uniqueHeaders(
    columns.map((c) => (c.format === 'pct' && !/%/.test(c.label) ? `${c.label} (%)` : c.label)),
    columns.map((c) => c.key)
  );
  const lines = [heads.map(csvField).join(',')];
  for (const r of rows) lines.push(columns.map((c) => csvField(c.text ? c.text(r) : sheetCell(r.values?.[c.key], c.format, intraday))).join(','));
  return `${lines.join('\n')}\n`;
}

/** The notes a result writes for itself (`note` or `notes`, on the result or on one of its
 *  blocks such as `strength` or `key`), each once, in order: `{ text, coded }`, `coded` the
 *  note's sentences when the server coded them (`note_coded`, or the entry of `notes_coded`
 *  at the same place), else null. Row notes (inside a list) are their table's. */
export function resultNotes(result) {
  const out = [];
  const take = (x, coded) => {
    const list = Array.isArray(x) ? x : [x];
    list.forEach((v, i) => {
      const s = typeof v === 'string' ? v.trim() : '';
      if (!s || out.some((n) => n.text === s)) return;
      const c = Array.isArray(x) ? (Array.isArray(coded) ? coded[i] : null) : coded;
      out.push({ text: s, coded: c && typeof c === 'object' ? c : null });
    });
  };
  if (!isPlainObject(result)) return out;
  take(result.note, result.note_coded);
  take(result.notes, result.notes_coded);
  for (const [k, v] of Object.entries(result)) {
    if (k === 'verdict' || !isPlainObject(v)) continue;
    take(v.note, v.note_coded);
    take(v.notes, v.notes_coded);
  }
  return out;
}

/** The span of a numeric column: `{ lo, hi }` always holding zero, or null when the column has
 *  no number. */
export function columnSpan(rows = [], key) {
  const nums = rows.map((r) => numOrNull(r.values?.[key])).filter((n) => n !== null);
  if (!nums.length) return null;
  return { lo: Math.min(0, ...nums), hi: Math.max(0, ...nums) };
}

/** Where an in-cell bar sits for `v` on a column `span`, as fractions of the cell width from a
 *  shared zero: `{ left, width, neg }`, or null for a non number. */
export function cellBar(v, span) {
  const n = numOrNull(v);
  if (n === null || !span) return null;
  const range = span.hi - span.lo || 1;
  const zero = (0 - span.lo) / range;
  const pos = (n - span.lo) / range;
  return { left: Math.min(zero, pos), width: Math.abs(pos - zero), neg: n < 0 };
}

/**
 * Run history rows: a run alone, or the runs of one batch (`group_id`) folded into one row at
 * the place of its newest run: `{ type: 'group', group_id, action_id, runs, done, error,
 * started_at }` (`started_at` the earliest).
 */
export function groupRuns(runs = []) {
  const out = [];
  const groups = new Map();
  for (const r of runs) {
    if (!r?.group_id) {
      out.push({ type: 'run', key: String(r?.id), run: r });
      continue;
    }
    let g = groups.get(r.group_id);
    if (!g) {
      g = { type: 'group', key: `g:${r.group_id}`, group_id: r.group_id, action_id: r.action_id, runs: [], done: 0, error: 0, started_at: r.started_at };
      groups.set(r.group_id, g);
      out.push(g);
    }
    g.runs.push(r);
    if (r.status === 'error') g.error++;
    else if (r.status === 'done') g.done++;
    if (String(r.started_at ?? '') < String(g.started_at ?? '')) g.started_at = r.started_at;
  }
  return out;
}

/** A run's stored params as rows for the run view: empty values left out, a list of ids or
 *  words as `{ key, kind: 'list', items }`, an object as `{ kind: 'json' }`, else a value. */
export function runParamEntries(params = {}) {
  const out = [];
  for (const [key, v] of Object.entries(params ?? {})) {
    if (v === null || v === undefined || v === '' || (Array.isArray(v) && !v.length)) continue;
    if (Array.isArray(v) && v.every((x) => typeof x === 'string' || typeof x === 'number')) out.push({ key, kind: 'list', items: v.map(String) });
    else if (v !== null && typeof v === 'object') out.push({ key, kind: 'json', value: JSON.stringify(v) });
    else out.push({ key, kind: 'value', value: v });
  }
  return out;
}

/**
 * A run's params as the server resolved them for display (`run.display.params`: names in
 * place of ids, enum labels): `[{ key, labelKey, label, text, value }]`, empty values left
 * out; null when the run carries no display (an older server), so the raw params are shown.
 */
export function displayParams(run) {
  const list = run?.display?.params;
  if (!Array.isArray(list)) return null;
  return list
    .filter((p) => isPlainObject(p) && typeof p.key === 'string')
    .map((p) => {
      const raw = p.value_label ?? p.value;
      const text = Array.isArray(raw) ? raw.map(String).join(', ') : raw === null || raw === undefined ? '' : typeof raw === 'object' ? JSON.stringify(raw) : String(raw);
      return { key: p.key, labelKey: p.label_key ?? null, label: p.label ?? null, text, value: p.value, unit: p.unit ?? null, isDefault: p.default === true };
    })
    .filter((p) => p.text !== '');
}

/** What a run's display param reads as, as parts the page translates: a yes or no, numbers
 *  with their unit (`{ nums, unit }`), else the server's text. */
export function displayValue(p) {
  const v = p?.value;
  if (typeof v === 'boolean') return { bool: v };
  const nums = typeof v === 'number' ? [v] : Array.isArray(v) && v.length && v.every((x) => typeof x === 'number') ? v : null;
  if (nums && p.unit) return { nums, unit: p.unit };
  return { text: p?.text ?? '' };
}

/**
 * The Fundamentals companies a run asks to add: from its top-level `fix` (one ticker, or all
 * of `tickers`), else from the `fix` of its result rows (a comparison where some companies
 * are missing). Tickers once each, in order; [] when there is nothing to add.
 */
export function fundamentalsFixTickers(run) {
  const out = [];
  const add = (t) => {
    const s = typeof t === 'string' ? t.trim() : '';
    if (s && !out.includes(s)) out.push(s);
  };
  const take = (f) => {
    if (!isPlainObject(f) || f.kind !== 'fundamentals_add') return;
    if (Array.isArray(f.tickers) && f.tickers.length) f.tickers.forEach(add);
    else add(f.ticker);
  };
  take(run?.fix);
  if (!out.length) take(run?.result?.fix);
  if (!out.length) for (const r of Array.isArray(run?.result?.rows) ? run.result.rows : []) take(r?.fix);
  return out;
}

/** The dataset names a run's display gives: dataset id -> label. Empty without a display. */
export function displayDatasets(run) {
  const list = run?.display?.datasets;
  return new Map(Array.isArray(list) ? list.filter((d) => d && d.id !== undefined && d.label).map((d) => [d.id, String(d.label)]) : []);
}

/** An asset label as the server writes it (`AAPL 1d (alpaca)`) split into the asset and its
 *  provider, so the provider can read as a word beside the ticker. */
export function assetParts(label) {
  const s = String(label ?? '');
  const m = /^(.*\S)\s+\(([^()]+)\)$/.exec(s);
  return m ? { main: m[1], provider: m[2] } : { main: s, provider: '' };
}

/** A comparison column the server marks as a key figure (shown by default). The column's
 *  `key` is its id, so the mark has a name of its own. */
const isKeyColumn = (c) => c?.default === true || c?.key_figure === true || c?.is_key === true;

/**
 * The columns a comparison shows before the user picks: the key figures when the server
 * marks some, else every column (an older server sends only those).
 */
export function defaultColumns(columns = []) {
  const keys = columns.filter(isKeyColumn).map((c) => c.key);
  return keys.length ? keys : columns.map((c) => c.key);
}

const FIGURE_CELL = /^[+\u2212-]?\s*[$€£¥₿]?\s*\d[\d.,\u202f\u00a0 ]*(?:\s?(?:%|[KMBT]|bp|x|×))?(?:\s?[A-Z]{3,5})?(?:\s?[A-Za-zµ]{1,6}(?:\/[A-Za-z]{1,6})?)?$/;
/** A cell that holds no figure: it neither makes its column a figure column nor text. */
const EMPTY_CELL = new Set(['', '\u2014', '\u2013', '-', 'n/a', 'N/A', 'na', 'NA', 'NaN', 'null', 'none']);

/**
 * Report tables with their figure columns marked: a column whose filled cells are all
 * figures (`+0.45%`, `−1.25`, `4.94 T USD`) gets `class="num"` on its header and cells, so
 * it reads right aligned in mono. Rendered (escaped) HTML in and out; other tables untouched.
 */
export function numericCells(html) {
  return String(html ?? '').replace(/<table class="md-table">([\s\S]*?)<\/table>/g, (whole, inner) => {
    const rowsOf = (part) => [...part.matchAll(/<tr>([\s\S]*?)<\/tr>/g)].map((m) => [...m[1].matchAll(/<(td|th)([^>]*)>([\s\S]*?)<\/\1>/g)]);
    const body = /<tbody>([\s\S]*?)<\/tbody>/.exec(inner)?.[1] ?? '';
    const rows = rowsOf(body);
    const width = Math.max(0, ...rows.map((r) => r.length));
    // A citation beside a figure does not make it text.
    const text = (h) => h.replace(/<sup class="lab-cite">[\s\S]*?<\/sup>/g, '').replace(/<[^>]*>/g, '').replace(/&nbsp;/g, ' ').trim();
    const numeric = Array.from({ length: width }, (_, k) => {
      const cells = rows.map((r) => (r[k] ? text(r[k][3]) : '')).filter((s) => !EMPTY_CELL.has(s));
      return cells.length > 0 && cells.every((s) => FIGURE_CELL.test(s));
    });
    if (!numeric.some(Boolean)) return whole;
    const mark = (part) =>
      part.replace(/<tr>([\s\S]*?)<\/tr>/g, (_, tr) => {
        let k = -1;
        const cells = tr.replace(/<(td|th)([^>]*)>/g, (m, tag, attrs) => {
          k += 1;
          return numeric[k] ? `<${tag} class="num"${attrs}>` : m;
        });
        return `<tr>${cells}</tr>`;
      });
    return `<table class="md-table">${mark(inner)}</table>`;
  });
}

/* ── Pieces */

/** Raster types a browser shows in an `<img>`. SVG is not one: it can carry script, so the
 *  server sends it as text and it reads as text here. */
const RASTER = new Set(['image/png', 'image/jpeg', 'image/gif', 'image/webp', 'image/bmp', 'image/avif', 'image/x-icon', 'image/vnd.microsoft.icon']);

/** Which viewer a piece opens in, from the server's sniffed mime (parameters ignored):
 *  image, pdf, html, markdown, csv, tsv, json, text or binary. */
export function viewerKind(mime) {
  const m = String(mime ?? '').split(';')[0].trim().toLowerCase();
  if (RASTER.has(m)) return 'image';
  if (m === 'application/pdf') return 'pdf';
  if (m === 'text/html' || m === 'application/xhtml+xml') return 'html';
  if (m === 'text/markdown' || m === 'text/x-markdown') return 'markdown';
  if (m === 'text/csv') return 'csv';
  if (m === 'text/tab-separated-values') return 'tsv';
  if (m === 'application/json' || m.endsWith('+json')) return 'json';
  if (m.startsWith('text/') || m === 'image/svg+xml' || m === 'application/xml' || m.endsWith('+xml') || m === 'application/javascript') return 'text';
  return 'binary';
}

/**
 * Parse delimited text (CSV by default, `'\t'` for TSV) into `{ header, rows, total, truncated }`.
 * Quoted fields may hold the delimiter, line breaks and doubled quotes (`""`). The first record
 * is the header and blank lines are skipped; at most `maxRows` data rows are kept, `total`
 * counts them all. A short row is padded with empty cells, a long one keeps its extra cells.
 */
export function parseDelimited(text, delimiter = ',', maxRows = 2000) {
  const src = String(text ?? '').replace(/^\uFEFF/, '');
  const records = [];
  let row = [];
  let field = '';
  let quoted = false;
  let i = 0;
  const endField = () => {
    row.push(field);
    field = '';
  };
  const endRow = () => {
    endField();
    records.push(row);
    row = [];
  };
  while (i < src.length) {
    const c = src[i];
    if (quoted) {
      if (c === '"') {
        if (src[i + 1] === '"') {
          field += '"';
          i += 2;
          continue;
        }
        quoted = false;
      } else field += c;
      i++;
      continue;
    }
    if (c === '"' && field === '') quoted = true;
    else if (c === delimiter) endField();
    else if (c === '\r' && src[i + 1] === '\n') {
      endRow();
      i++;
    } else if (c === '\n' || c === '\r') endRow();
    else field += c;
    i++;
  }
  if (field !== '' || row.length) endRow();
  // A blank line is not a record.
  const all = records.filter((r) => !(r.length === 1 && r[0] === ''));
  const header = all.shift() ?? [];
  const total = all.length;
  const rows = all.slice(0, maxRows).map((r) => (r.length < header.length ? [...r, ...Array(header.length - r.length).fill('')] : r));
  return { header, rows, total, truncated: total > maxRows };
}

/** The delimiter of a sheet: a tab for tsv; for csv the most frequent of comma, semicolon
 *  and tab on the first line (a semicolon csv is common where the comma is the decimal mark),
 *  the comma on a tie. */
export function sheetDelimiter(text, kind) {
  if (kind === 'tsv') return '\t';
  const first = String(text ?? '').split(/\r?\n/, 1)[0];
  const count = (c) => first.split(c).length - 1;
  let best = ',';
  for (const c of [';', '\t']) if (count(c) > count(best)) best = c;
  return best;
}

/** Table columns for a parsed sheet: one per header cell (a blank header gets its number),
 *  plus one per extra cell a longer row carries. Keys are column indexes as strings. */
export function sheetColumns(header = [], rows = []) {
  const width = Math.max(header.length, ...rows.map((r) => r.length), 0);
  return Array.from({ length: width }, (_, i) => ({ key: String(i), label: header[i]?.trim() || `#${i + 1}` }));
}

/* ── Links */

/** Links grouped by module: `[{ module, links }]`, modules by id, links by label. */
export function groupLinks(links = []) {
  const by = new Map();
  for (const l of links) {
    if (!by.has(l.module)) by.set(l.module, []);
    by.get(l.module).push(l);
  }
  return [...by.keys()]
    .sort((a, b) => a.localeCompare(b))
    .map((module) => ({
      module,
      links: by.get(module).sort((a, b) => String(a.label ?? '').localeCompare(String(b.label ?? '')))
    }));
}

const TEMP_PREFIX = /^lab:([^/]+)\/(.*)$/s;

/** A name as shown: a temporary object's `lab:<code>/` prefix is dropped and flagged, so the
 *  row reads `{ name, code, temporary: true }`; any other name comes back as is. Same rule as
 *  the server's `strip_temp_prefix` (a non-empty code up to the first slash). */
export function tempName(name) {
  const m = TEMP_PREFIX.exec(String(name ?? ''));
  if (!m || !m[2]) return { name: String(name ?? ''), code: null, temporary: false };
  return { name: m[2], code: m[1], temporary: true };
}

const OFFLOAD = /^tool-(.+)-([A-Za-z0-9_]+)\.(json|txt)$/;

/** A tool answer the agent offloaded to a piece (`tool-<tool>-<call id>.<ext>`): the tool's
 *  name, else null for any other piece name. */
export function offloadTool(name) {
  const m = OFFLOAD.exec(String(name ?? ''));
  return m ? m[1] : null;
}

/* ── Agent runs */

/** Statuses the server streams live (the run sits in its registry). */
const LIVE_STATUS = new Set(['running', 'pausing', 'stopping']);
/** Statuses that hold the study's one main agent: a new start is refused while one is listed. */
const HOLDING_STATUS = new Set(['running', 'pausing', 'paused', 'stopping', 'interrupted']);
/** Statuses after which a write confirmation can no longer be answered. */
const ENDED_STATUS = new Set(['done', 'stopped', 'error', 'interrupted']);

export const isLiveStatus = (status) => LIVE_STATUS.has(status);
export const holdsAgentSlot = (status) => HOLDING_STATUS.has(status);

/**
 * What the user may do with a main run in `status`: pause a running run, resume a paused or
 * interrupted one, stop any run not ended yet, steer a running one (the text is read at the
 * next round boundary), continue a done or stopped one (same conversation), delete an ended one.
 */
export function runControls(status) {
  return {
    pause: status === 'running',
    resume: status === 'paused' || status === 'interrupted',
    stop: status === 'running' || status === 'pausing' || status === 'paused' || status === 'interrupted',
    steer: status === 'running',
    continue: status === 'done' || status === 'stopped',
    remove: status === 'done' || status === 'stopped' || status === 'error'
  };
}

/** A new main run may start only when no listed run holds the study's agent. */
export const canStartAgent = (runs = []) => !runs.some((r) => holdsAgentSlot(r.status));

/** Run length in ms: up to `finished_at`, else up to `now`; null without a start. */
export function runDurationMs(run, now = Date.now()) {
  const start = Date.parse(run?.started_at ?? '');
  if (!Number.isFinite(start)) return null;
  const end = run?.finished_at ? Date.parse(run.finished_at) : now;
  return Number.isFinite(end) ? Math.max(0, end - start) : null;
}

const USAGE_COUNTS = ['input_tokens', 'output_tokens', 'cache_read_tokens', 'cache_write_tokens', 'requests'];

/** Usage with every count at zero and no cost known. */
export function emptyUsage() {
  return { input_tokens: 0, output_tokens: 0, cache_read_tokens: 0, cache_write_tokens: 0, requests: 0, cost_usd: null };
}

/** Sum of usage objects. A cost counts only where the provider reported one: the total cost
 *  stays null when none did. */
export function sumUsage(list = []) {
  const out = emptyUsage();
  for (const u of list) {
    if (!u) continue;
    for (const k of USAGE_COUNTS) out[k] += Number(u[k]) || 0;
    const c = u.cost_usd;
    if (c !== null && c !== undefined && c !== '' && Number.isFinite(Number(c))) out.cost_usd = (out.cost_usd ?? 0) + Number(c);
  }
  return out;
}

/** The provider and model in force for `role` (main, subagent, summary), from the `effective`
 *  part of the settings answer, as one line; '' when unknown. */
export function effectiveModel(effective, role) {
  const line = (v) => [v.provider_label ?? v.provider_name ?? v.provider ?? '', v.model].filter(Boolean).join(' · ');
  const v = effective?.[role];
  if (typeof v === 'string') return v;
  if (v && typeof v === 'object') return line(v);
  // The flat answer (`provider_label`, `model`) is the main agent's, which a sub-agent and
  // the summary inherit when nothing else is set for them.
  if (effective && typeof effective === 'object' && (effective.provider_label || effective.model)) return line(effective);
  return '';
}

/** The provider and model a run uses, as one line: the run's own, else what its first
 *  `status` event said (so it shows from the start); '' when neither is known yet. */
export function runModel(run, feed = null) {
  const model = run?.model || feed?.model || '';
  const provider = run?.provider_label || feed?.provider || '';
  return [provider, model].filter(Boolean).join(' · ');
}

/**
 * One stream frame or history row as `{ id, run_id, kind, at, data }`. A history row and an
 * enveloped frame carry `kind` and `data`; a bare frame is the data itself, named by the
 * stream event (`type`). Ephemeral frames (delta, thinking) have no id.
 */
export function normalizeAgentEvent(type, payload) {
  const p = payload && typeof payload === 'object' ? payload : {};
  if (typeof p.kind === 'string' && p.data && typeof p.data === 'object') {
    return { id: p.id ?? null, run_id: p.run_id ?? p.data.run_id ?? null, kind: p.kind, at: p.at ?? null, data: p.data };
  }
  return { id: p.id ?? null, run_id: p.run_id ?? null, kind: type, at: p.at ?? null, data: p };
}

/** An empty feed for the root run `rootId`. */
export function initFeed(rootId) {
  return {
    rootId,
    lastId: 0, // the replay cursor: the highest persisted event id applied
    status: null,
    reason: null,
    usage: null,
    items: [], // the ordered feed rows
    live: null, // the assistant turn being streamed: { run_id, turn, text, thinking }
    finalTurns: {}, // run id -> last turn closed by a `turn` event
    pending: {}, // tool_use id -> write confirmation waiting for an answer
    children: {}, // sub-agent run id -> { run_id, title, status, summary, turns, tools, calls, usage }
    notesRev: 0, // bumped on every notes write, so the notes panel reloads
    round: 0, // the root run's current round, from its turns (or a `round` the server sends)
    model: null, // the root run's model and provider, from its first `status` event
    provider: null,
    seq: 0 // local row keys
  };
}

const pick = (o, keys) => Object.fromEntries(keys.filter((k) => o[k] !== undefined).map((k) => [k, o[k]]));

function lane(s, runId) {
  return s.children[runId] ?? { run_id: runId, title: '', status: null, summary: '', turns: 0, tools: 0, calls: [], usage: null };
}

function withLane(s, runId, patch) {
  return { ...s, children: { ...s.children, [runId]: { ...lane(s, runId), ...patch } } };
}

function withoutPending(s, keep) {
  const pending = Object.fromEntries(Object.entries(s.pending).filter(([, p]) => keep(p)));
  return { ...s, pending };
}

/** Insert or replace the row whose `field` equals `value`; a new row goes last. */
function upsertItem(s, type, field, value, row) {
  const i = s.items.findIndex((it) => it.type === type && it[field] === value);
  if (i < 0) return { ...s, items: [...s.items, row] };
  const items = s.items.slice();
  items[i] = { ...items[i], ...row, key: items[i].key };
  return { ...s, items };
}

function keyed(s, ev) {
  if (ev.id !== null) return { s, key: `e${ev.id}` };
  return { s: { ...s, seq: s.seq + 1 }, key: `l${s.seq + 1}` };
}

/**
 * Apply one event to the feed. A persisted event (with an id) at or below the cursor was
 * already applied (a replay after a reconnect, or a frame out of order) and is ignored, so a
 * replay never duplicates a row. Text deltas build the live turn of the root run until its
 * `turn` event replaces it; a delta of a turn already closed is ignored. Events of a
 * sub-agent (a `run_id` other than the root) update its lane; the study objects it makes and
 * its write confirmations show in the feed like the root's.
 */
export function reduceFeed(state, ev) {
  if (!ev || !ev.kind) return state;
  let s = state;
  if (ev.id !== null && ev.id !== undefined) {
    const id = Number(ev.id);
    if (!Number.isFinite(id) || id <= s.lastId) return state;
    s = { ...s, lastId: id };
    ev = { ...ev, id };
  } else {
    ev = { ...ev, id: null };
  }
  const d = ev.data ?? {};
  const runId = d.run_id ?? ev.run_id ?? s.rootId;
  const child = runId !== s.rootId;

  switch (ev.kind) {
    case 'status': {
      const status = d.status ?? null;
      if (!status) return s;
      if (child) {
        s = withLane(s, runId, { status });
        return ENDED_STATUS.has(status) ? withoutPending(s, (p) => p.run_id !== runId) : s;
      }
      const r = Number(d.round);
      if (Number.isFinite(r) && r > s.round) s = { ...s, round: r };
      if (d.model || d.provider_label) s = { ...s, model: d.model ?? s.model, provider: d.provider_label ?? s.provider };
      if (status === s.status) return s;
      s = { ...s, status, reason: d.reason ?? null };
      if (ENDED_STATUS.has(status)) s = { ...withoutPending(s, () => false), live: null };
      const k = keyed(s, ev);
      return { ...k.s, items: [...k.s.items, { type: 'status', key: k.key, status, reason: d.reason ?? null }] };
    }
    case 'delta':
    case 'thinking': {
      if (child) return s;
      const turn = Number(d.turn);
      if (Number.isFinite(turn) && turn <= (s.finalTurns[runId] ?? -Infinity)) return s;
      const cur = s.live && s.live.run_id === runId && s.live.turn === turn ? s.live : { run_id: runId, turn, text: '', thinking: '' };
      const add = String(d.text ?? '');
      return {
        ...s,
        live: ev.kind === 'delta' ? { ...cur, text: cur.text + add } : { ...cur, thinking: cur.thinking + add }
      };
    }
    case 'turn': {
      const turn = Number(d.turn);
      if (Number.isFinite(turn)) s = { ...s, finalTurns: { ...s.finalTurns, [runId]: Math.max(turn, s.finalTurns[runId] ?? -Infinity) } };
      if (child) return withLane(s, runId, { turns: lane(s, runId).turns + 1 });
      // The turn counter starts at 0: turn n closes round n + 1. A `round` sent wins.
      const r = Number.isFinite(Number(d.round)) && d.round !== null && d.round !== undefined ? Number(d.round) : Number.isFinite(turn) ? turn + 1 : s.round + 1;
      if (r > s.round) s = { ...s, round: r };
      const thinking = s.live && s.live.run_id === runId && s.live.turn === turn ? s.live.thinking : '';
      if (s.live && s.live.run_id === runId && (!Number.isFinite(turn) || s.live.turn <= turn)) s = { ...s, live: null };
      const k = keyed(s, ev);
      const row = { type: 'turn', key: k.key, run_id: runId, turn, text: String(d.text ?? ''), thinking, tools: [] };
      return { ...k.s, items: [...k.s.items, row] };
    }
    case 'tool': {
      const toolId = d.tool_use_id ?? null;
      if (toolId !== null) s = withoutPending(s, (p) => p.id !== toolId);
      const tool = { id: toolId ?? `t${ev.id ?? s.seq}`, name: d.name ?? '', input: d.input ?? {}, result: d.result ?? '', is_error: !!d.is_error };
      if (child) {
        // A sub-agent's calls go to its lane, one per tool_use id.
        const l = lane(s, runId);
        const known = l.calls.some((x) => x.id === tool.id);
        const calls = known ? l.calls.map((x) => (x.id === tool.id ? tool : x)) : [...l.calls, tool];
        return withLane(s, runId, { tools: calls.length, calls });
      }
      let at = -1;
      for (let i = s.items.length - 1; i >= 0; i--) {
        if (s.items[i].type === 'turn' && s.items[i].run_id === runId) {
          at = i;
          break;
        }
      }
      if (at < 0) {
        const k = keyed(s, ev);
        return { ...k.s, items: [...k.s.items, { type: 'tools', key: k.key, run_id: runId, tools: [tool] }] };
      }
      const items = s.items.slice();
      const it = items[at];
      const tools = it.tools.some((x) => x.id === tool.id) ? it.tools.map((x) => (x.id === tool.id ? tool : x)) : [...it.tools, tool];
      items[at] = { ...it, tools };
      return { ...s, items };
    }
    case 'confirm': {
      if (d.id === undefined || d.id === null) return s;
      const p = { ...pick(d, ['id', 'conversation_id', 'method', 'path', 'body', 'destructive']), run_id: runId, child };
      return { ...s, pending: { ...s.pending, [d.id]: p } };
    }
    case 'action_run': {
      const k = keyed(s, ev);
      const row = { type: 'action_run', key: k.key, run_id: runId, child, ...pick(d, ['action_run_id', 'action_id', 'status']) };
      return upsertItem(k.s, 'action_run', 'action_run_id', d.action_run_id, row);
    }
    case 'table': {
      const k = keyed(s, ev);
      const prev = k.s.items.find((it) => it.type === 'table' && it.table_id === d.table_id);
      const row = {
        type: 'table',
        key: k.key,
        run_id: runId,
        child,
        table_id: d.table_id,
        title: d.title ?? prev?.title ?? '',
        rows_added: (prev?.rows_added ?? 0) + (Number(d.rows_added) || 0)
      };
      return upsertItem(k.s, 'table', 'table_id', d.table_id, row);
    }
    case 'piece': {
      const k = keyed(s, ev);
      const piece = { id: d.piece_id, name: d.name ?? '', mime: d.mime ?? '', size: d.size ?? null, kind: d.kind ?? null };
      return upsertItem(k.s, 'piece', 'piece_id', d.piece_id, { type: 'piece', key: k.key, run_id: runId, child, piece_id: d.piece_id, piece });
    }
    case 'link': {
      const k = keyed(s, ev);
      const row = { type: 'link', key: k.key, run_id: runId, child, ...pick(d, ['link_id', 'module', 'kind', 'object_id', 'label', 'temporary']) };
      return upsertItem(k.s, 'link', 'link_id', d.link_id, row);
    }
    case 'untracked_creation': {
      const k = keyed(s, ev);
      return { ...k.s, items: [...k.s.items, { type: 'untracked', key: k.key, run_id: runId, child, ...pick(d, ['method', 'path', 'module']) }] };
    }
    case 'notes': {
      const k = keyed(s, ev);
      const row = { type: 'notes', key: k.key, run_id: runId, section: d.section ?? '', mode: d.mode ?? '' };
      return { ...k.s, notesRev: k.s.notesRev + 1, items: [...k.s.items, row] };
    }
    case 'compaction': {
      const k = keyed(s, ev);
      const row = { type: 'compaction', key: k.key, run_id: runId, ...pick(d, ['covered_messages', 'prompt_tokens_before']) };
      return { ...k.s, items: [...k.s.items, row] };
    }
    case 'usage': {
      // The run's running total, under `usage` (a flat frame is read the same way).
      const u = pick(d.usage && typeof d.usage === 'object' ? d.usage : d, [...USAGE_COUNTS, 'cost_usd']);
      return child ? withLane(s, runId, { usage: u }) : { ...s, usage: u };
    }
    case 'user': {
      // A message the user sent: the row the page added when sending is confirmed in place,
      // so it neither doubles nor moves; on a reload it comes from history where it was read.
      if (child) return s;
      const text = String(d.text ?? '');
      const i = s.items.findIndex((it) => it.type === 'user' && it.pending && it.text === text);
      if (i >= 0) {
        const items = s.items.slice();
        items[i] = { ...items[i], pending: false };
        return { ...s, items };
      }
      const k = keyed(s, ev);
      return { ...k.s, items: [...k.s.items, { type: 'user', key: k.key, run_id: runId, text }] };
    }
    case 'subagent': {
      // The child's own `status` event usually comes first and opens its lane: the feed row
      // is keyed on the row itself, not on the lane.
      const isNew = !s.items.some((it) => it.type === 'subagent' && it.run_id === runId);
      s = withLane(s, runId, { title: d.title ?? lane(s, runId).title, status: d.status ?? lane(s, runId).status, summary: d.summary ?? lane(s, runId).summary });
      if (!isNew) return s;
      return { ...s, items: [...s.items, { type: 'subagent', key: `c${runId}`, run_id: runId }] };
    }
    case 'error': {
      const k = keyed(s, ev);
      return { ...k.s, items: [...k.s.items, { type: 'error', key: k.key, run_id: runId, child, message: String(d.message ?? '') }] };
    }
    default:
      // done, resync and kinds this page does not show: only the cursor moves.
      return s;
  }
}

/**
 * A sub-agent's lane as shown: what its events built, completed by the run's `children`
 * entry (`{ id, title, status, usage }` from the run read) where the events have nothing yet,
 * so a lane whose usage was never streamed still shows the stored one.
 */
export function laneOf(feed, children = [], runId) {
  const l = feed?.children?.[runId] ?? lane({ children: {} }, runId);
  const c = (children ?? []).find((x) => x.id === runId);
  if (!c) return l;
  return { ...l, title: l.title || c.title || '', status: l.status ?? c.status ?? null, usage: l.usage ?? c.usage ?? null };
}

/**
 * What a run spent, own and with its sub-agents: `{ own, total, subagents }`. The feed's
 * running figures win while it has them (own from the run's `usage` events, each sub-agent
 * from its lane, else its stored `children` entry); without them the run's stored
 * `usage_total` (else `usage`) is the total.
 */
export function runUsage(feed, run, children = []) {
  const ids = new Set([...Object.keys(feed?.children ?? {}), ...(children ?? []).map((c) => c.id)]);
  const lanes = [...ids].map((id) => laneOf(feed, children, id).usage).filter(Boolean);
  const own = feed?.usage ?? run?.usage ?? null;
  if (!feed?.usage && run?.usage_total) return { own, total: run.usage_total, subagents: ids.size };
  return { own, total: lanes.length ? sumUsage([own, ...lanes]) : own, subagents: ids.size };
}

/** The rows of a run list as one usage per run: with its sub-agents where the server says. */
export const listedUsage = (run) => run?.usage_total ?? run?.usage ?? null;

/** Apply a list of events (a history page) in order. */
export const reduceFeedAll = (state, events = []) => events.reduce((s, e) => reduceFeed(s, normalizeAgentEvent(e?.kind, e)), state);

/** A row of the page's own (the instruction just sent), keyed apart from server events. */
export function pushLocal(state, row) {
  const seq = state.seq + 1;
  return { ...state, seq, items: [...state.items, { ...row, key: `l${seq}` }] };
}

/** Forget a write confirmation the server no longer holds (it answered 404). */
export const dropPending = (state, id) => withoutPending(state, (p) => p.id !== id);

/** True while the run waits on the user for a write confirmation. */
export const waitsForAnswer = (feed) => Object.keys(feed?.pending ?? {}).length > 0;

/* ── Agent settings form */

/** What the server applies when a key is left out, shown as placeholders only. */
export const AGENT_DEFAULTS = {
  context_tokens: 200000,
  compact_pct: 70,
  max_tool_rounds: 500,
  offload_chars: 8000,
  idle_timeout_s: 300,
  max_parallel_subagents: 3,
  subagent_max_tool_rounds: 60,
  summary_max_tokens: 4000
};

export const REASONING_LEVELS = ['off', 'low', 'medium', 'high'];

/** The number keys of the settings: whole numbers in [min, max], except the cost limit. */
export const AGENT_NUMBERS = [
  { key: 'context_tokens', min: 1000, max: 10000000 },
  { key: 'compact_at', min: 1000, max: 10000000 },
  { key: 'max_output_tokens', min: 1, max: 1000000 },
  { key: 'max_tool_rounds', min: 10, max: 10000 },
  { key: 'idle_timeout_s', min: 30, max: 1800 },
  { key: 'offload_chars', min: 2000, max: 100000 },
  { key: 'summary_max_tokens', min: 1, max: 1000000 },
  { key: 'max_parallel_subagents', min: 0, max: 16 },
  { key: 'subagent_max_tool_rounds', min: 5, max: 2000 },
  { key: 'limit_output_tokens', min: 1, max: 1000000000 },
  { key: 'limit_cost_usd', min: 0, max: 1000000, decimal: true }
];

/** What an agent run reaches other modules with: the built-in Lab research envelope, a token
 *  of the user's, or nothing beyond the Lab's own tools. */
export const ENVELOPES = ['lab', 'token', 'none'];

const FORM_KEYS = [
  'envelope',
  'persona_id',
  'mcp_token_id',
  'mcp_server_ids',
  'main',
  'subagent',
  'summary_model',
  'reasoning',
  'prompt_cache',
  'auto_mode',
  'memory',
  'params',
  ...AGENT_NUMBERS.map((n) => n.key)
];

const roleOf = (v) => (v && (v.provider_id || v.model) ? { provider_id: v.provider_id ?? null, model: v.model ?? '' } : null);

/** The settings object as form values (numbers as text, '' = left to the default). */
export function settingsToForm(settings = {}) {
  const s = settings ?? {};
  const form = {
    // As the server reads it: as set, else `token` when a token is named, else `lab`.
    envelope: ENVELOPES.includes(s.envelope) ? s.envelope : s.mcp_token_id ? 'token' : 'lab',
    persona_id: s.persona_id ?? '',
    mcp_token_id: s.mcp_token_id ?? '',
    mcp_server_ids: Array.isArray(s.mcp_server_ids) ? [...s.mcp_server_ids] : [],
    main: roleOf(s.main),
    subagent: roleOf(s.subagent),
    summary_model: s.summary_model ?? '',
    reasoning: s.reasoning ?? '',
    prompt_cache: s.prompt_cache ?? true,
    auto_mode: s.auto_mode ?? false,
    memory: s.memory ?? true,
    params: s.params && typeof s.params === 'object' && Object.keys(s.params).length ? JSON.stringify(s.params, null, 2) : ''
  };
  for (const n of AGENT_NUMBERS) form[n.key] = s[n.key] === null || s[n.key] === undefined ? '' : String(s[n.key]);
  return form;
}

/** The compaction threshold placeholder: 70 % of the context window typed, else of the default. */
export function compactPlaceholder(form) {
  const ctx = /^\d+$/.test(String(form?.context_tokens ?? '').trim()) ? Number(form.context_tokens) : AGENT_DEFAULTS.context_tokens;
  return Math.round((ctx * AGENT_DEFAULTS.compact_pct) / 100);
}

/**
 * Form values back to the settings object, with `errors` keyed by field (an i18n `{ key,
 * params }` each). Empty fields are left out, so the server applies its default; keys of
 * `base` this form does not edit are kept as they were.
 */
export function formToSettings(form, base = {}) {
  const errors = {};
  const out = Object.fromEntries(Object.entries(base ?? {}).filter(([k]) => !FORM_KEYS.includes(k)));
  if (form.persona_id) out.persona_id = form.persona_id;
  const envelope = ENVELOPES.includes(form.envelope) ? form.envelope : 'lab';
  out.envelope = envelope;
  // A token is kept only when it is the envelope.
  if (envelope === 'token') {
    if (form.mcp_token_id) out.mcp_token_id = form.mcp_token_id;
    else errors.mcp_token_id = { key: 'lab.agentSettings.err.token' };
  }
  if (form.mcp_server_ids?.length) out.mcp_server_ids = [...form.mcp_server_ids];
  for (const role of ['main', 'subagent']) {
    const r = roleOf(form[role]);
    if (r) out[role] = r;
  }
  const summary = String(form.summary_model ?? '').trim();
  if (summary) out.summary_model = summary;
  if (form.reasoning) {
    if (REASONING_LEVELS.includes(form.reasoning)) out.reasoning = form.reasoning;
    else errors.reasoning = { key: 'lab.agentSettings.err.reasoning' };
  }
  out.prompt_cache = !!form.prompt_cache;
  out.auto_mode = !!form.auto_mode;
  out.memory = !!form.memory;
  for (const n of AGENT_NUMBERS) {
    const raw = String(form[n.key] ?? '').trim();
    if (!raw) continue;
    const ok = n.decimal ? /^\d+(\.\d+)?$/.test(raw) : /^\d+$/.test(raw);
    const v = Number(raw);
    if (!ok || v < n.min || v > n.max || (n.decimal && v <= 0)) {
      errors[n.key] = { key: 'lab.agentSettings.err.range', params: { min: n.decimal ? '0' : String(n.min), max: String(n.max) } };
      continue;
    }
    out[n.key] = v;
  }
  if (out.compact_at !== undefined && !errors.compact_at) {
    const ctx = out.context_tokens ?? AGENT_DEFAULTS.context_tokens;
    if (out.compact_at >= ctx) errors.compact_at = { key: 'lab.agentSettings.err.compactAt' };
  }
  const params = String(form.params ?? '').trim();
  if (params) {
    try {
      const v = JSON.parse(params);
      if (!v || typeof v !== 'object' || Array.isArray(v)) throw new Error('not an object');
      out.params = v;
    } catch {
      errors.params = { key: 'lab.agentSettings.err.params' };
    }
  }
  return { settings: out, errors };
}

/* ── Study list */

/** The study row's agent badge for the `agent_status` the list sends (the latest main run,
 *  `waiting` while it asks for an answer): `{ tone, key }`, or null when nothing is going on. */
export function agentBadge(status) {
  switch (status) {
    case 'running':
    case 'pausing':
    case 'stopping':
      return { tone: 'accent', key: 'lab.agentStatus.running' };
    case 'waiting':
      return { tone: 'warn', key: 'lab.agentStatus.waiting' };
    case 'paused':
      return { tone: 'warn', key: 'lab.agentStatus.paused' };
    case 'interrupted':
      return { tone: 'warn', key: 'lab.agentStatus.interrupted' };
    default:
      return null;
  }
}

/* ── Graph */

/** Every node type of a study graph, in legend order, with its icon, its colour slot
 *  (`--chart-N`) and its shape (`hub`, `run`, `data`, `source`). */
export const GRAPH_TYPES = [
  { type: 'study', icon: 'flask', slot: 1, shape: 'hub' },
  { type: 'agent_run', icon: 'bot', slot: 8, shape: 'run' },
  { type: 'subagent', icon: 'bot', slot: 8, shape: 'run' },
  { type: 'action_run', icon: 'play', slot: 2, shape: 'run' },
  { type: 'code_run', icon: 'code', slot: 7, shape: 'run' },
  { type: 'dataset', icon: 'candlestick', slot: 3, shape: 'data' },
  { type: 'table', icon: 'database', slot: 4, shape: 'data' },
  { type: 'piece', icon: 'file-text', slot: 5, shape: 'data' },
  { type: 'files', icon: 'folder', slot: 5, shape: 'data' },
  { type: 'web_source', icon: 'globe', slot: 6, shape: 'source' },
  { type: 'object', icon: 'link', slot: 6, shape: 'data' },
  { type: 'report', icon: 'book-open', slot: 1, shape: 'hub' }
];

const GRAPH_TYPE = new Map(GRAPH_TYPES.map((g) => [g.type, g]));
/** The look of a node type; an unknown type reads as a linked object. */
export const graphType = (type) => GRAPH_TYPE.get(type) ?? GRAPH_TYPE.get('object');

/** Edge kinds, in legend order. */
export const EDGE_KINDS = ['spawned', 'produced', 'used'];

/** The node types present in a graph, in legend order (unknown types last, by name). */
export function graphTypesIn(graph) {
  const present = new Set((graph?.nodes ?? []).map((n) => n.type));
  const known = GRAPH_TYPES.map((g) => g.type).filter((t) => present.has(t));
  const other = [...present].filter((t) => !GRAPH_TYPE.has(t)).sort();
  return [...known, ...other];
}

/** The graph without the nodes of the `hidden` types and the edges that touch them. The
 *  study node always stays: it is where the layout starts. */
export function filterGraph(graph, hidden = []) {
  const off = new Set(hidden);
  off.delete('study');
  const nodes = (graph?.nodes ?? []).filter((n) => !off.has(n.type));
  const keep = new Set(nodes.map((n) => n.id));
  const edges = (graph?.edges ?? []).filter((e) => keep.has(e.from) && keep.has(e.to));
  return { ...graph, nodes, edges };
}

const byAt = (a, b) => String(a.at ?? '').localeCompare(String(b.at ?? '')) || String(a.id).localeCompare(String(b.id));

/** Node types that run something: what they produce may fold into one files node. */
const RUN_TYPES = new Set(['agent_run', 'subagent', 'action_run', 'code_run']);

/**
 * The graph with the files each run produced folded into one node per run, when the run made
 * at least `min` of them and is not in `expanded` (a set or list of run node ids): the node is
 * `{ id: 'files:<run node id>', type: 'files', count, members, run }`, dated by its first
 * file, and every edge of a folded file goes to it instead (repeats dropped).
 */
export function collapseFiles(graph, expanded = [], min = 2) {
  const open = new Set(expanded);
  const nodes = graph?.nodes ?? [];
  const edges = graph?.edges ?? [];
  const byId = new Map(nodes.map((n) => [n.id, n]));
  const groups = new Map(); // run node id -> piece node ids
  for (const e of edges) {
    const from = byId.get(e.from);
    const to = byId.get(e.to);
    if (!from || !to || e.kind !== 'produced' || !RUN_TYPES.has(from.type) || to.type !== 'piece') continue;
    if (!groups.has(from.id)) groups.set(from.id, []);
    const list = groups.get(from.id);
    if (!list.includes(to.id)) list.push(to.id);
  }
  const into = new Map(); // piece node id -> files node id
  const added = [];
  for (const [run, members] of groups) {
    if (members.length < min || open.has(run)) continue;
    const id = `files:${run}`;
    const first = members.map((m) => byId.get(m)).sort(byAt)[0];
    for (const m of members) if (!into.has(m)) into.set(m, id);
    added.push({ id, type: 'files', label: '', status: null, at: first?.at ?? null, ref: { kind: 'files', id: run }, url: null, temporary: members.some((m) => byId.get(m)?.temporary), broken: false, count: members.length, members, run });
  }
  if (!added.length) return graph;
  const seen = new Set();
  const out = [];
  for (const e of edges) {
    const x = { ...e, from: into.get(e.from) ?? e.from, to: into.get(e.to) ?? e.to };
    const key = `${x.from}>${x.to}>${x.kind}`;
    if (x.from === x.to || seen.has(key)) continue;
    seen.add(key);
    out.push(x);
  }
  return { ...graph, nodes: [...nodes.filter((n) => !into.has(n.id)), ...added], edges: out };
}

/** The lanes of a study graph, left to right: what it read, the study, its runs, the runs its
 *  agents started, what it made, its report. */
export const LANES = ['input', 'study', 'run', 'subrun', 'output', 'report'];

const AGENT_TYPES = new Set(['agent_run', 'subagent']);

/**
 * The lane of each node: the server's `lane` when it sends one, else read from the node type
 * and the edges. A dataset, a web source and a linked object the study only consulted are
 * inputs; an action or code run is a run, or a sub-run when an agent started it; a sub-agent
 * is a sub-run; tables, pieces, folded files and linked objects something produced are
 * outputs. Returns a map node id -> lane.
 */
export function nodeLanes(graph) {
  const nodes = graph?.nodes ?? [];
  const byId = new Map(nodes.map((n) => [n.id, n]));
  const into = new Map(nodes.map((n) => [n.id, []]));
  for (const e of graph?.edges ?? []) if (into.has(e.to) && byId.has(e.from)) into.get(e.to).push(e);
  const out = new Map();
  for (const n of nodes) {
    if (LANES.includes(n.lane)) {
      out.set(n.id, n.lane);
      continue;
    }
    const from = into.get(n.id);
    switch (n.type) {
      case 'study':
      case 'report':
        out.set(n.id, n.type);
        break;
      case 'dataset':
      case 'web_source':
        out.set(n.id, 'input');
        break;
      case 'agent_run':
        out.set(n.id, 'run');
        break;
      case 'subagent':
        out.set(n.id, 'subrun');
        break;
      case 'action_run':
      case 'code_run':
        out.set(n.id, from.some((e) => e.kind === 'spawned' && AGENT_TYPES.has(byId.get(e.from)?.type)) ? 'subrun' : 'run');
        break;
      case 'table':
      case 'piece':
      case 'files':
        out.set(n.id, 'output');
        break;
      default:
        // A linked object: made by the study's work, or only read by it.
        out.set(n.id, from.some((e) => e.kind === 'produced') ? 'output' : 'input');
    }
  }
  return out;
}

/** The graph with one node per dataset: a dataset drawn twice (same `ref.id`) keeps its first
 *  node, and the edges of the others go to it (repeats dropped). */
export function mergeDatasets(graph) {
  const nodes = graph?.nodes ?? [];
  const first = new Map();
  const into = new Map();
  for (const n of nodes) {
    if (n.type !== 'dataset') continue;
    const k = String(n.ref?.id ?? n.id);
    if (first.has(k)) into.set(n.id, first.get(k));
    else first.set(k, n.id);
  }
  if (!into.size) return graph;
  const seen = new Set();
  const edges = [];
  for (const e of graph.edges ?? []) {
    const x = { ...e, from: into.get(e.from) ?? e.from, to: into.get(e.to) ?? e.to };
    const key = `${x.from}>${x.to}>${x.kind}`;
    if (x.from === x.to || seen.has(key)) continue;
    seen.add(key);
    edges.push(x);
  }
  return { ...graph, nodes: nodes.filter((n) => !into.has(n.id)), edges };
}

/**
 * Lane layout of a study graph: one fixed column per lane that holds a node (inputs, study,
 * runs, sub-runs, outputs, report, left to right), a header above each, nodes stacked down
 * their column by time (`at`, then id). A tall lane makes the drawing taller, never wider.
 * Edges are straight segments that never cross a node: between neighbouring lanes one line
 * from side to side; across lanes they go through the gaps between columns and between rows;
 * inside one lane a bracket on its right side. Same input, same output.
 *
 * Returns `{ nodes: [{ ...node, lane, col, row, x, y, w, h }], edges: [{ ...edge, points:
 * [[x, y], ..], reversed }], lanes: [{ lane, col, x, count }], width, height, headerH }`;
 * `reversed` is true when the edge is drawn right to left (its head on the left end). An
 * edge whose end is missing, a loop and a repeated edge are dropped.
 */
export function laneLayout(graph, { nodeW = 200, nodeH = 52, gapX = 72, gapY = 16, headerH = 28 } = {}) {
  const ids = new Set();
  const nodes = [...(graph?.nodes ?? [])].sort(byAt).filter((n) => !ids.has(n.id) && ids.add(n.id));
  const once = new Set();
  const edges = (graph?.edges ?? []).filter((e) => {
    const key = `${e.from}>${e.to}>${e.kind}`;
    if (!ids.has(e.from) || !ids.has(e.to) || e.from === e.to || once.has(key)) return false;
    once.add(key);
    return true;
  });
  const laneOf = nodeLanes({ nodes, edges });
  const used = LANES.filter((l) => nodes.some((n) => laneOf.get(n.id) === l));
  const rowH = nodeH + gapY;
  const top = headerH + gapY;
  const placed = new Map();
  const lanes = used.map((lane, col) => {
    const x = col * (nodeW + gapX);
    const list = nodes.filter((n) => laneOf.get(n.id) === lane);
    list.forEach((n, row) => placed.set(n.id, { ...n, lane, col, row, x, y: top + row * rowH, w: nodeW, h: nodeH }));
    return { lane, col, x, count: list.length };
  });
  const tallest = Math.max(0, ...lanes.map((l) => l.count));
  const gutter = (row) => top + row * rowH - gapY / 2;

  const out = edges.map((e) => {
    let a = placed.get(e.from);
    let b = placed.get(e.to);
    const reversed = a.col > b.col;
    if (reversed) [a, b] = [b, a];
    const ya = a.y + nodeH / 2;
    const yb = b.y + nodeH / 2;
    let points;
    if (a.col === b.col) {
      // Same lane: out of the right side, down the gap, back in.
      const xr = a.x + nodeW;
      const off = Math.min(gapX / 3, 24);
      points = [
        [xr, ya],
        [xr + off, ya],
        [xr + off, yb],
        [xr, yb]
      ];
    } else if (b.col - a.col === 1) {
      points = [
        [a.x + nodeW, ya],
        [b.x, yb]
      ];
    } else {
      // Across lanes: down the gap after the first lane to the row gutter above the far end,
      // along the gutter, down the gap before the far lane.
      const c1 = a.x + nodeW + gapX / 2;
      const c2 = b.x - gapX / 2;
      const gy = gutter(b.row);
      points = [
        [a.x + nodeW, ya],
        [c1, ya],
        [c1, gy],
        [c2, gy],
        [c2, yb],
        [b.x, yb]
      ];
    }
    return { ...e, points, reversed };
  });
  const width = used.length ? used.length * nodeW + (used.length - 1) * gapX : 0;
  const height = tallest ? top + tallest * rowH - gapY : 0;
  return { nodes: nodes.map((n) => placed.get(n.id)), edges: out, lanes, width, height, headerH };
}

/**
 * The scale and offset that fit a `width` x `height` drawing in a `vw` x `vh` view with `pad`
 * around it, between `minScale` and `maxScale`: `{ k, x, y }`. When the whole drawing would
 * need a scale under `minScale` (a tall study), it fits the width instead (still not under
 * `minScale`) and starts at the top, the rest reached by scrolling. Centred on an axis that
 * fits.
 */
export function fitView(width, height, vw, vh, pad = 24, maxScale = 1, minScale = 0.1) {
  if (!width || !height || !vw || !vh) return { k: 1, x: pad, y: pad };
  let k = Math.min(maxScale, (vw - 2 * pad) / width, (vh - 2 * pad) / height);
  if (k < minScale) k = Math.max(minScale, Math.min(maxScale, (vw - 2 * pad) / width));
  const x = width * k + 2 * pad <= vw ? (vw - width * k) / 2 : pad;
  const y = height * k + 2 * pad <= vh ? (vh - height * k) / 2 : pad;
  return { k, x, y };
}

/** What a click on a node opens: `{ to: 'run'|'agent'|'piece'|'table'|'report'|'study'|'files'|'url'|'external', id?, url? }`,
 *  or null when there is nothing to open. The Lab opens its own objects; a node with a `url`
 *  goes to that page of the app, and a web source opens outside the app. */
export function graphTarget(node) {
  if (!node) return null;
  const ref = node.ref ?? {};
  const url = typeof node.url === 'string' ? node.url : '';
  const external = /^https?:\/\//i.test(url);
  if (node.type === 'web_source') return external ? { to: 'external', url } : null;
  if (node.type === 'files') return { to: 'files', id: node.run ?? ref.id };
  switch (ref.kind) {
    case 'run':
      return { to: 'run', id: ref.id };
    case 'agent_run':
      return { to: 'agent', id: ref.id };
    case 'piece':
      return { to: 'piece', id: ref.id };
    case 'table':
      return { to: 'table', id: ref.id };
    case 'report':
      return { to: 'report' };
    case 'study':
      return { to: 'study' };
  }
  if (url.startsWith('/') && !url.startsWith('//')) return { to: 'url', url };
  if (external) return { to: 'external', url };
  return null;
}

/** Agent stream kinds that change what the graph shows (the text deltas and usage do not). */
const GRAPH_KINDS = new Set(['status', 'action_run', 'table', 'piece', 'link', 'subagent', 'tool', 'notes', 'done', 'error']);
export const changesGraph = (kind) => GRAPH_KINDS.has(kind);

/* ── Report citations */

const UUID = '[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}';
const CITE = new RegExp(`\\[(run|piece|table|group):(${UUID})\\]`, 'g');
/** The marks a citation leaves in the markdown: private-use characters, which the markdown
 *  renderer neither escapes nor reads as markup. */
const MARK_OPEN = '\uE000';
const MARK_CLOSE = '\uE001';
const MARK = new RegExp(`${MARK_OPEN}(\\d+)${MARK_CLOSE}`, 'g');

/**
 * The citation pass over a report's markdown. Every `[run:<uuid>]`, `[piece:<uuid>]`,
 * `[table:<uuid>]` and `[group:<uuid>]` (a batch's comparison) outside code (fenced blocks and inline spans) becomes a numbered mark;
 * the same source cited twice keeps its number, numbers go by first appearance. Returns
 * `{ source, refs: [{ n, kind, id }] }`: `source` goes to the markdown renderer, then
 * `linkCitations` turns the marks into links.
 */
export function citeReport(markdown) {
  const refs = [];
  const seen = new Map();
  const mark = (text) =>
    text.replace(CITE, (_, kind, id) => {
      const key = `${kind}:${id.toLowerCase()}`;
      if (!seen.has(key)) {
        refs.push({ n: refs.length + 1, kind, id: id.toLowerCase() });
        seen.set(key, refs.length);
      }
      return `${MARK_OPEN}${seen.get(key)}${MARK_CLOSE}`;
    });
  // Strip stray marks first, so only this pass can produce one.
  const src = String(markdown ?? '').replace(/[\uE000\uE001]/g, '');
  const out = [];
  let fenced = false;
  for (const line of src.split('\n')) {
    if (/^\s*```/.test(line)) {
      fenced = !fenced;
      out.push(line);
      continue;
    }
    if (fenced) {
      out.push(line);
      continue;
    }
    // Inline code spans are kept as written.
    out.push(line.split(/(`[^`]*`)/).map((part, i) => (i % 2 ? part : mark(part))).join(''));
  }
  return { source: out.join('\n'), refs };
}

/** Rendered (escaped) HTML with the citation marks turned into numbered buttons. Only the
 *  number is written: the click handler finds the source by it. `label(n)`, when given, names
 *  the button for assistive tech (escaped here, it is translated text). */
export function linkCitations(html, refs, label = null) {
  const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  return String(html ?? '').replace(MARK, (_, n) => {
    const i = Number(n);
    const ref = refs[i - 1];
    if (!ref) return '';
    const aria = label ? ` aria-label="${esc(label(i))}"` : '';
    return `<sup class="lab-cite"><button type="button" data-cite="${i}"${aria}>${i}</button></sup>`;
  });
}

const FIGURE_OPEN = '\uE002';
const FIGURE_CLOSE = '\uE003';
const UUID_ONLY = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/**
 * A report's text with each fenced `chart` block replaced by a marked paragraph that cites its
 * source, in the order of `GET .../report/figures` (same scan of the fences as the server).
 * Returns `{ source, count }`; `splitFigures` finds the places in the rendered HTML.
 */
export function placeFigures(markdown) {
  const lines = String(markdown ?? '').replace(/[\uE002\uE003]/g, '').split('\n');
  const isFence = (l) => l.trimStart().startsWith('```');
  const out = [];
  let count = 0;
  for (let i = 0; i < lines.length; ) {
    if (!isFence(lines[i])) {
      out.push(lines[i++]);
      continue;
    }
    const start = i++;
    while (i < lines.length && !isFence(lines[i])) i++;
    const end = Math.min(i + 1, lines.length);
    if (lines[start].trimStart().slice(3).trim().toLowerCase() === 'chart') {
      out.push('', `${FIGURE_OPEN}${count++}${FIGURE_CLOSE}${figureCite(lines.slice(start + 1, i).join('\n'))}`, '');
    } else out.push(...lines.slice(start, end));
    i = end;
  }
  return { source: out.join('\n'), count };
}

function figureCite(body) {
  try {
    const spec = JSON.parse(body);
    const kind = ['run', 'group', 'table', 'piece'].find((k) => UUID_ONLY.test(spec?.[k] ?? ''));
    return kind ? `[${kind}:${spec[kind]}]` : '';
  } catch {
    return '';
  }
}

/** Rendered HTML cut at the figures: `[{ html } | { figure, cite }]`. */
export function splitFigures(html) {
  const parts = String(html ?? '').split(/<p>\uE002(\d+)\uE003([\s\S]*?)<\/p>/);
  const out = [];
  for (let i = 0; i < parts.length; i += 3) {
    if (parts[i].trim()) out.push({ html: parts[i] });
    if (i + 1 < parts.length) out.push({ figure: Number(parts[i + 1]), cite: parts[i + 2] });
  }
  return out;
}

/* ── Code runs */

export const CODE_TIMEOUT = { def: 120, min: 1, max: 1800 };

/**
 * The body of `POST .../code` from the form. Returns `{ body, errors }` (`errors` maps a field
 * to an i18n key). Empty pickers and an empty timeout are left out, so the server's defaults
 * apply; the checkbox is sent only when ticked.
 */
export function buildCodeRequest(form = {}) {
  const errors = {};
  const code = String(form.code ?? '');
  if (!code.trim()) errors.code = 'lab.code.err.code';
  const body = { code };
  for (const key of ['dataset_ids', 'table_ids', 'piece_ids']) {
    const list = [...new Set((form[key] ?? []).filter((x) => x !== null && x !== undefined && x !== ''))];
    if (list.length) body[key] = list;
  }
  if (form.tables_from_csv) body.tables_from_csv = true;
  const raw = String(form.timeout_s ?? '').trim();
  if (raw) {
    const n = Number(raw);
    if (!/^\d+$/.test(raw) || n < CODE_TIMEOUT.min || n > CODE_TIMEOUT.max) errors.timeout_s = 'lab.code.err.timeout';
    else body.timeout_s = n;
  }
  return { body, errors };
}

/** The extra sandbox packages typed one per line: `{ extra, bad }`, blank lines dropped,
 *  `bad` the 1-based numbers of the lines that are not a plain specifier (a name and an
 *  optional version constraint, nothing else). The server checks again. */
export function parseExtraPackages(text) {
  const extra = [];
  const bad = [];
  const constraint = '(==|!=|<=|>=|~=|<|>)\\s*[A-Za-z0-9][A-Za-z0-9.*+!_-]*';
  const spec = new RegExp(`^[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?(?:\\s*${constraint}(?:\\s*,\\s*${constraint})*)?$`);
  String(text ?? '')
    .split('\n')
    .forEach((line, i) => {
      const s = line.trim();
      if (!s) return;
      if (spec.test(s)) extra.push(s);
      else bad.push(i + 1);
    });
  return { extra, bad };
}
