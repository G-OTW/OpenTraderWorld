/** Live stop (`brokers::live_stop` on the server): the server measures the result of the period
 *  and closes the account at its limit, with or without a page open. Here: what a chart page
 *  adds (its prices), and the assets a live stop is limited to. */

const positive = (v) => (Number(v) > 0 ? Number(v) : null);

/** The positions the panes show, each once: `[{ id, price, point_value }]`, the chart's last
 *  price for a broker that streams none, and the point value set in Symbol info for a future
 *  whose broker states none.
 *  `rows`: `[{ positions, last, pointValue }]`, one per pane, `positions` those on its
 *  instrument. */
export function shownPositions(rows) {
  const out = new Map();
  for (const r of rows) {
    for (const p of r.positions ?? []) {
      if (!p.native_id || !(Math.abs(Number(p.qty)) > 0)) continue;
      out.set(p.native_id, { id: p.native_id, price: positive(r.last), point_value: positive(r.pointValue) });
    }
  }
  return [...out.values()];
}

const bare = (s) => String(s ?? '').toUpperCase().replace(/[^A-Z0-9]/g, '');
const isFuture = (cls) => cls === 'future' || cls === 'futures';

/** What an instrument is listed as: a future by its root, whatever its month (`MNQH7` and
 *  `MNQ.20261218@CME` are `MNQ`), anything else by its own name. */
export function assetOf(symbol, cls) {
  if (!isFuture(cls)) return String(symbol ?? '').toUpperCase();
  const s = bare(String(symbol ?? '').split(/[.@ ]/)[0]);
  return s.replace(/^(.+)[FGHJKMNQUVXZ]\d{1,2}$/, '$1');
}

/** Whether a list of assets holds this instrument, named by any of `names`; an empty or
 *  missing list holds them all. The same rule as the server's `covers`. */
export function covers(list, names, cls) {
  if (!list?.length) return true;
  const mine = new Set();
  for (const n of names.filter(Boolean)) {
    mine.add(bare(n));
    if (isFuture(cls)) mine.add(assetOf(n, cls));
  }
  return list.some((e) => mine.has(bare(e)));
}
