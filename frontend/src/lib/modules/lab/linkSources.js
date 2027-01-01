/** Lab: where "link an existing object" finds the objects of a kind. Each source is the owning
 *  module's own list call, loaded on demand, mapped to `[{ id, label }]`. A kind without a
 *  source here is linked by pasting its id. */

const docs = (keep) => () =>
  import('$lib/modules/editor/api.js').then(({ docsApi }) =>
    docsApi.list().then((rows) => rows.filter((d) => keep(d.kind)).map((d) => ({ id: d.id, label: d.title || d.id })))
  );

const named = (rows) => (rows ?? []).map((r) => ({ id: r.id, label: r.name || r.id }));

export const LINK_SOURCES = {
  // A page or a folder, as the server's resolver reads an Editor `document`.
  'editor/document': docs((k) => k !== 'database'),
  'editor/database': docs((k) => k === 'database'),
  'histdata/dataset': () =>
    import('$lib/modules/histdata/api.js').then(({ histdataApi }) =>
      histdataApi
        .datasets()
        .then((rows) => rows.map((d) => ({ id: d.id, label: d.label?.trim() || `${d.ticker} · ${d.timeframe} · ${d.provider}` })))
    ),
  'backtest/run': () => import('$lib/modules/backtest/api.js').then(({ backtestApi }) => backtestApi.runs('saved').then(named)),
  'scanner/signal': () => import('$lib/modules/scanner/api.js').then(({ scannerApi }) => scannerApi.signals().then(named)),
  'scanner/alert': () => import('$lib/modules/scanner/api.js').then(({ scannerApi }) => scannerApi.alerts().then(named)),
  'scanner/hive': () => import('$lib/modules/scanner/api.js').then(({ scannerApi }) => scannerApi.hives().then((r) => named(r.hives))),
  // Saved indicators of both kinds (node graph and script), the chart's custom indicators.
  'backtest/indicator': () => import('$lib/indicators/api.js').then(({ indicatorLib }) => indicatorLib.list().then(named)),
  'backtest/strategy': () => import('$lib/modules/backtest/api.js').then(({ backtestApi }) => backtestApi.strategies().then(named)),
  // The chart page's own symbol lists (the rail), not the Watchlists module.
  'histviz/list': () => import('$lib/modules/histviz/api.js').then(({ histvizApi }) => histvizApi.lists().then(named))
};

/** The list call for `module/kind`, or null when the id has to be pasted. */
export const linkSource = (module, kind) => LINK_SOURCES[`${module}/${kind}`] ?? null;
