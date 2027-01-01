/** Lab (module id `lab`) API client.
 *
 * A study is a research container: a question, universes of Hist Data datasets, runs of
 * catalog actions over them, and tables (Editor databases in the study's own Editor folder).
 * Universes are a library shared between studies. Actions are a static catalog, each one an
 * existing analysis endpoint; a run stores the JSON that endpoint returned, as is.
 * Not the journal what-if lab (`/api/journal/lab/*`). */
import { get } from 'svelte/store';
import { redirectIfUnauthorized } from '$lib/auth.js';
import { liveStream } from '$lib/live/stream.js';
import { t } from '$lib/i18n';
import { dbApi } from '$lib/modules/editor/db-api.js';

async function req(path, opts = {}) {
  const res = await fetch(`/api${path}`, {
    headers: { 'content-type': 'application/json' },
    ...opts
  });
  let body = null;
  try {
    body = await res.json();
  } catch {
    /* 204 or no JSON body */
  }
  redirectIfUnauthorized(res);
  if (!res.ok) {
    const err = new Error(body?.error ?? `request failed (${res.status})`);
    err.status = res.status;
    // A machine readable way out the server names (`{ kind, ... }`), e.g. a company to add.
    err.fix = body?.fix ?? null;
    throw err;
  }
  return body;
}

const send = (method, body) => ({ method, body: JSON.stringify(body) });
const del = { method: 'DELETE' };

/** Query string from the set entries of `q` (empty and null values are left out). */
function qs(q = {}) {
  const p = new URLSearchParams();
  for (const [k, v] of Object.entries(q)) if (v !== null && v !== undefined && v !== '') p.set(k, String(v));
  const s = p.toString();
  return s ? `?${s}` : '';
}

export const labApi = {
  folders: () => req('/lab/folders'),
  createFolder: (name, parent_id = null) => req('/lab/folders', send('POST', { name, parent_id })),
  /** patch: { name?, parent_id?, sort? } */
  saveFolder: (id, patch) => req(`/lab/folders/${id}`, send('PATCH', patch)),
  /** Its studies and sub-folders move to the parent; nothing else is deleted. */
  deleteFolder: (id) => req(`/lab/folders/${id}`, del),

  /** filter: { status: 'active'|'archived'|'all', folder_id, tag, q } */
  studies: (filter = {}) => req(`/lab/studies${qs(filter)}`),
  study: (id) => req(`/lab/studies/${id}`),
  /** b: { title, question?, context?, folder_id?, tags?, universe_ids?, template_id? } */
  createStudy: (b) => req('/lab/studies', send('POST', b)),
  /** The study templates: `[{ id, title_key, desc_key, question_key, tags, suggested_actions,
   *  agent_goal_key, needs: 'one'|'universe'|'ticker'|'none' }]`. */
  templates: () => req('/lab/templates'),
  /** patch: { title?, question?, context?, folder_id?, tags?, status?, universe_ids?,
   *  run_scope?: { from, until, filters } } */
  saveStudy: (id, patch) => req(`/lab/studies/${id}`, send('PATCH', patch)),
  /** Runs, links and pieces go with the study; its Editor folder and tables only when
   *  `deleteTables`, its temporary objects (in their own modules) only when `deleteTemporary`. */
  deleteStudy: (id, deleteTables = false, deleteTemporary = false) =>
    req(
      `/lab/studies/${id}${qs({
        delete_tables: deleteTables ? 'true' : 'false',
        delete_temporary: deleteTemporary ? 'true' : 'false'
      })}`,
      del
    ),
  duplicateStudy: (id) => req(`/lab/studies/${id}/duplicate`, { method: 'POST' }),
  tags: () => req('/lab/tags'),

  universes: () => req('/lab/universes'),
  universe: (id) => req(`/lab/universes/${id}`),
  /** b: { name, description?, items?: [{ connector_id?, provider?, asset_type, ticker,
   *  timeframe }], dataset_ids?, date_from?, date_until? } */
  createUniverse: (b) => req('/lab/universes', send('POST', b)),
  /** patch: { name?, description?, items? (the whole ordered list), date_from?, date_until?
   *  ('' removes the bound) } */
  saveUniverse: (id, patch) => req(`/lab/universes/${id}`, send('PATCH', patch)),
  duplicateUniverse: (id) => req(`/lab/universes/${id}/duplicate`, send('POST', {})),
  /** Queue the downloads the universe still needs. Answers the universe with `queued` and
   *  `errors: [{ item_id, name, error }]`. */
  prepareUniverse: (id) => req(`/lab/universes/${id}/prepare`, send('POST', {})),
  deleteUniverse: (id) => req(`/lab/universes/${id}`, del),
  /** A new library universe from datasets, attached to the study: the Universe. */
  universeFromDatasets: (studyId, name, dataset_ids) =>
    req(`/lab/studies/${studyId}/universes/from-datasets`, send('POST', { name, dataset_ids })),

  actions: () => req('/lab/actions'),
  /** Newest first, without `result`. */
  runs: (studyId) => req(`/lab/studies/${studyId}/runs`),
  /** Runs synchronously and answers with the finished run (done or error). */
  run: (studyId, action_id, dataset_ids, params) =>
    req(`/lab/studies/${studyId}/runs`, send('POST', { action_id, dataset_ids, params })),
  runDetail: (id) => req(`/lab/runs/${id}`),
  /** One run per dataset of an arity-one action, sharing a `group_id`: `{ group_id, runs,
   *  comparison, table_id }`. With `table_title` the comparison is saved as a study table. */
  runBatch: (studyId, action_id, dataset_ids, params, table_title = null) =>
    req(
      `/lab/studies/${studyId}/runs/batch`,
      send('POST', table_title ? { action_id, dataset_ids, params, table_title } : { action_id, dataset_ids, params })
    ),
  /** A batch over every dataset of a library universe, in place of a dataset list; the server
   *  attaches the universe to the study. Same answer as `runBatch`. */
  runBatchUniverse: (studyId, action_id, universe_id, params, table_title = null) =>
    req(
      `/lab/studies/${studyId}/runs/batch`,
      send('POST', table_title ? { action_id, universe_id, params, table_title } : { action_id, universe_id, params })
    ),
  /** The comparison of a batch, recomputed from its stored results: `{ action_id, columns:
   *  [{ key, label_key, format, signed }], rows: [{ dataset_id, label, run_id, status, values }],
   *  table_id }`. */
  runGroup: (groupId) => req(`/lab/run-groups/${groupId}`),
  /** Save a batch's comparison as a study table, typed and rounded by the server: `{ table_id }`.
   *  409 when the batch already has its table. */
  saveGroupTable: (groupId, title) => req(`/lab/run-groups/${groupId}/table`, send('POST', { title })),
  /** Downloads a batch's comparison as CSV: its default columns, or every one with `all`. */
  exportGroup: (groupId, all = false) =>
    downloadFile(`/lab/run-groups/${groupId}/export${qs({ format: 'csv', columns: all ? 'all' : null })}`, 'comparison.csv'),
  deleteRun: (id) => req(`/lab/runs/${id}`, del),

  tables: (studyId) => req(`/lab/studies/${studyId}/tables`),
  createTable: (studyId, title) => req(`/lab/studies/${studyId}/tables`, send('POST', { title })),

  /** The object types a study can link: `[{ module, kind, label_key, can_delete, can_rename }]`. */
  linkKinds: () => req('/lab/link-kinds'),
  /** A study's links to objects of other modules; `temporary` true or false narrows the list.
   *  `label`, `broken` and `url` are resolved by the server on each read. */
  links: (studyId, temporary = null) =>
    req(`/lab/studies/${studyId}/links${qs({ temporary: temporary === null ? null : temporary ? 'true' : 'false' })}`),
  /** Link an existing object; it is never renamed. 400 when the object does not exist. */
  link: (studyId, module, kind, object_id, temporary = false) =>
    req(`/lab/studies/${studyId}/links`, send('POST', { module, kind, object_id, temporary })),
  /** Drop the link; with `deleteObject` the object goes too (temporary, deletable kinds only). */
  unlink: (id, deleteObject = false) =>
    req(`/lab/links/${id}${qs({ delete_object: deleteObject ? 'true' : 'false' })}`, del),
  /** Keep a temporary object: the link turns permanent and the `lab:<code>/` prefix is dropped. */
  promote: (id) => req(`/lab/links/${id}/promote`, { method: 'POST' }),
  /** Delete the study's temporary objects (of one run when `runId`) and their links:
   *  `{ deleted, failed: [{ link_id, error }] }`. Permanent links are never touched. */
  cleanup: (studyId, runId = null) =>
    req(`/lab/studies/${studyId}/cleanup`, send('POST', runId ? { run_id: runId } : {})),

  /** Files kept with a study (uploads, web pages, exports), newest first. */
  pieces: (studyId) => req(`/lab/studies/${studyId}/pieces`),
  /** Multipart upload of one file; the server sniffs its type from the bytes. */
  uploadPiece: (studyId, file) => {
    const form = new FormData();
    form.append('file', file);
    return req(`/lab/studies/${studyId}/pieces`, { method: 'POST', body: form, headers: {} });
  },
  /** The server downloads `url` and keeps it as a piece. */
  fetchPiece: (studyId, url, name = null) =>
    req(`/lab/studies/${studyId}/pieces/fetch`, send('POST', name ? { url, name } : { url })),
  deletePiece: (id) => req(`/lab/pieces/${id}`, del),
  /** A text piece written from content (kind export); the server sniffs its type. */
  textPiece: (studyId, name, content) => req(`/lab/studies/${studyId}/pieces/text`, send('POST', { name, content })),

  /* ── Agent runs: a goal delegated to an agent that runs detached on the server. */

  /** The study's agent settings, plus `effective` (the provider and model names in force). */
  agentSettings: (studyId) => req(`/lab/studies/${studyId}/agent/settings`),
  /** Replaces the settings object; 400 names the bad key. */
  saveAgentSettings: (studyId, settings) => req(`/lab/studies/${studyId}/agent/settings`, send('PUT', settings)),
  /** Starts a main run. 409 when the study already holds one (running, pausing, paused,
   *  stopping or interrupted) or is archived; 400 when no provider resolves. */
  startAgent: (studyId, goal) => req(`/lab/studies/${studyId}/agent/runs`, send('POST', { goal })),
  /** Main runs of the study, newest first. */
  agentRuns: (studyId) => req(`/lab/studies/${studyId}/agent/runs`),
  agentRun: (id) => req(`/lab/agent-runs/${id}`),
  /** History page of a root run (its sub-agents included): `{ events, last_id }`. With `run`
   *  (a sub-agent id) only that run's own events. */
  agentEvents: (id, after = 0, limit = 500, run = null) => req(`/lab/agent-runs/${id}/events${qs({ after, limit, run })}`),
  /** `{ status: 'pausing' }`: honoured at the next round boundary. */
  pauseAgent: (id) => req(`/lab/agent-runs/${id}/pause`, { method: 'POST' }),
  /** `{ status: 'running' }`, from paused or interrupted. */
  resumeAgent: (id) => req(`/lab/agent-runs/${id}/resume`, { method: 'POST' }),
  /** `{ status: 'stopping' }`. */
  stopAgent: (id) => req(`/lab/agent-runs/${id}/stop`, { method: 'POST' }),
  /** Running: `{ queued: true }` (read at the next round boundary). Done or stopped:
   *  `{ status: 'running' }` (the same conversation goes on). */
  messageAgent: (id, text) => req(`/lab/agent-runs/${id}/message`, send('POST', { text })),
  /** 409 while active. With `deleteTemporary` the temporary objects of the run go first. */
  deleteAgentRun: (id, deleteTemporary = false) =>
    req(`/lab/agent-runs/${id}${qs({ delete_temporary: deleteTemporary ? 'true' : 'false' })}`, del),
  /** `{ total, by_run, by_model, by_role }` for the whole study. */
  agentUsage: (studyId) => req(`/lab/studies/${studyId}/agent/usage`),

  /* ── Graph and report */

  /** `{ nodes, edges, truncated? }`, built on read from the study's runs, links and pieces. */
  graph: (studyId) => req(`/lab/studies/${studyId}/graph`),
  /** `{ doc_id, markdown, updated_at }`: the study's Report page in the Editor. */
  report: (studyId) => req(`/lab/studies/${studyId}/report`),
  saveReport: (studyId, markdown) => req(`/lab/studies/${studyId}/report`, send('PUT', { markdown })),
  /** A default report assembled from the study. 409 when the report has content and
   *  `overwrite` is not set. */
  buildReport: (studyId, overwrite = false) =>
    req(`/lab/studies/${studyId}/report/build${overwrite ? '?overwrite=true' : ''}`, { method: 'POST' }),
  /** What each `chart` block of the report draws, in order: `{ title, format, data | image }`
   *  or `{ error }`. */
  reportFigures: (studyId) => req(`/lab/studies/${studyId}/report/figures`),
  /** Downloads the report as `md`, `pdf` or `txt`. */
  exportReport: (studyId, format) => downloadFile(`/lab/studies/${studyId}/report/export${qs({ format })}`, `report.${format}`),

  /* ── Code sandbox (an optional service; started from the app only) */

  /** `{ available, packages: [{ name, version }], extra, needs_rebuild, command }`. */
  sandboxStatus: () => req('/lab/sandbox/status'),
  /** Replaces the extra package list (one specifier each); answers like `sandboxStatus`. */
  saveSandboxPackages: (extra) => req('/lab/sandbox/packages', send('PUT', { extra })),
  /** Runs a script and answers with the finished run (`action_id = "code"`). 409 when the
   *  sandbox is not running. body: { code, dataset_ids?, table_ids?, piece_ids?,
   *  tables_from_csv?, timeout_s? } */
  runCode: (studyId, body) => req(`/lab/studies/${studyId}/code`, send('POST', body))
};

/** Fetch a file and hand it to the browser as a download; an error answer throws. */
async function downloadFile(path, fallbackName) {
  const res = await fetch(`/api${path}`);
  redirectIfUnauthorized(res);
  if (!res.ok) {
    let body = null;
    try {
      body = await res.json();
    } catch {
      /* not JSON */
    }
    throw new Error(body?.error ?? `request failed (${res.status})`);
  }
  const blob = await res.blob();
  const name = res.headers.get('content-disposition')?.match(/filename="([^"]+)"/)?.[1] ?? fallbackName;
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  return name;
}

/** Live stream of a root run: persisted events after `after`, then live ones. */
export const agentStreamUrl = (rootId, after = 0) => `/api/lab/agent/stream${qs({ run: rootId, after })}`;

/** Every event kind of an agent run. */
export const AGENT_STREAM_KINDS = [
  'status',
  'turn',
  'delta',
  'thinking',
  'tool',
  'confirm',
  'action_run',
  'table',
  'piece',
  'link',
  'untracked_creation',
  'notes',
  'compaction',
  'usage',
  'subagent',
  'error',
  'done',
  'user',
  'resync'
];

/**
 * Follow a root run live. `cursor()` gives the last event id the page holds; it is re-read on
 * every (re)subscribe, so a reconnect replays only what was missed. `onevent(kind, data)` per
 * frame, `onstate(state, info)` as in `liveStream`. Returns `{ close, reconnect }`.
 */
export function agentStream(rootId, cursor, onevent, onstate) {
  return liveStream({
    url: () => agentStreamUrl(rootId, cursor()),
    events: Object.fromEntries(AGENT_STREAM_KINDS.map((k) => [streamEventName(k), (data) => onevent(k, data)])),
    onstate
  });
}

/** The stream event name of a kind. `error` is reserved by the live transport (a refused
 *  subscription, `core/otw-core/src/live_ws.rs`), so a run's error travels as `run_error`. */
export const streamEventName = (kind) => (kind === 'error' ? 'run_error' : kind);

/** Where a piece's bytes are served (sandboxed, never run in the app origin). */
export const pieceRawUrl = (id) => `/api/lab/pieces/${id}/raw`;

/** A piece's bytes as text, for the viewers that read it (html, markdown, csv, json, text). */
export async function pieceText(id) {
  const res = await fetch(pieceRawUrl(id));
  redirectIfUnauthorized(res);
  if (!res.ok) throw new Error(get(t)('lab.err.request', { status: res.status }));
  return res.text();
}

export const NAV_LINKS = [
  { href: '/lab', icon: 'flask', key: 'lab.nav.studies' },
  { href: '/lab/universes', icon: 'layers', key: 'lab.nav.universes' }
];

export const STATUS_TONE = {
  running: 'accent',
  pausing: 'warn',
  paused: 'warn',
  stopping: 'warn',
  stopped: 'neutral',
  interrupted: 'warn',
  done: 'success',
  error: 'danger'
};

/**
 * The choices of a `ref` param, from the module that owns them: `[{ value, label, hint? }]`.
 * A module the user has not installed or that refuses answers an empty list, and the form
 * falls back to a plain field. `ticker` has no list: it is searched (see `searchTickers`).
 */
export async function refOptions(kind, datasets = []) {
  switch (kind) {
    case 'strategy': {
      // Loaded on demand: the other modules' clients stay out of the Lab page until asked.
      const { backtestApi } = await import('$lib/modules/backtest/api.js');
      return (await backtestApi.strategies()).map((s) => ({ value: s.id, label: s.name }));
    }
    case 'signal': {
      const { scannerApi } = await import('$lib/modules/scanner/api.js');
      return (await scannerApi.signals()).map((s) => ({ value: s.id, label: s.name, hint: s.builder }));
    }
    case 'universe':
      return (await labApi.universes()).map((u) => ({ value: u.id, label: u.name, hint: String(u.items?.length ?? 0) }));
    case 'series': {
      const { fundamentalsApi } = await import('$lib/modules/fundamentals/api.js');
      return (await fundamentalsApi.series()).map((s) => ({ value: s.uuid, label: s.title || s.code, hint: s.provider }));
    }
    case 'dataset':
      return datasets.filter((d) => !d.missing).map((d) => ({ value: d.dataset_id, label: `${d.ticker} · ${d.timeframe}`, hint: d.provider }));
    default:
      return [];
  }
}

/** The companies the Fundamentals module holds, for the ticker picker's own list. */
export async function storedTickers() {
  const { fundamentalsApi } = await import('$lib/modules/fundamentals/api.js');
  return fundamentalsApi.companies();
}

/** Store a company in Fundamentals through its own client (as its page opens one): the way
 *  out of a run refused because the company is not stored yet. */
export async function addFundamentalsCompany(ticker) {
  const { fundamentalsApi } = await import('$lib/modules/fundamentals/api.js');
  return fundamentalsApi.company(ticker);
}

/** Add each company to Fundamentals, one after the other (the call its own page makes). */
export async function addFundamentalsCompanies(tickers = []) {
  for (const t of tickers) await addFundamentalsCompany(t);
}

/** The Fundamentals company search (the lookup its own pages use), for the ticker picker. */
export async function searchTickers(q) {
  const s = q.trim();
  if (!s) return [];
  const { fundamentalsApi } = await import('$lib/modules/fundamentals/api.js');
  const hits = await fundamentalsApi.searchCompanies(s).catch(() => []);
  return hits.map((h) => ({ ticker: h.ticker, name: h.name, detail: h.exchange ?? '' }));
}

/**
 * Save a comparison as a new study table (an Editor database in the study's folder): one
 * text column for the asset, one per figure (number columns for numbers), one row per asset,
 * values as stored. `label(column)` names a column. Answers the table id.
 */
export async function saveComparisonTable(studyId, title, comparison, label, assetLabel) {
  const tb = await labApi.createTable(studyId, title);
  const asset = await dbApi.addColumn(tb.id, assetLabel, 'text');
  const rows = comparison?.rows ?? [];
  const cols = [];
  for (const c of comparison?.columns ?? []) {
    const numeric = rows.some((r) => typeof r.values?.[c.key] === 'number');
    cols.push({ key: c.key, col: await dbApi.addColumn(tb.id, label(c), numeric ? 'number' : 'text') });
  }
  for (const r of rows) {
    const cells = { [asset.id]: r.label ?? '' };
    for (const { key, col } of cols) {
      const v = r.values?.[key];
      cells[col.id] = v === undefined ? null : typeof v === 'object' && v !== null ? JSON.stringify(v) : v;
    }
    await dbApi.addRow(tb.id, cells);
  }
  return tb.id;
}
