/** Live stop: the loss limit read every second from the chart page, for the positions its
 *  panes show.
 *
 *  The server answers the loss of the period and the limit (`GET /brokers/{id}/risk/live`),
 *  read from the broker's equity. Between two reads the page moves that loss by what the live
 *  marks of the positions on screen moved since the read: no average price is needed, only
 *  the size, the point value (a future's multiplier) and the mark at the read. Reached on that
 *  estimate, the page asks the server (`POST`), which reads the loss again and only then halts
 *  the account and closes it. */

/** The positions a reading measures: by the broker's id, signed size, point value and the
 *  live mark now. A position without an id, a mark, or in another currency than the
 *  account's loss is left out: its move cannot be added to that loss. */
export function exposure(positions, marks, currency) {
  const out = {};
  for (const p of positions ?? []) {
    const id = p.native_id;
    const px = Number(marks?.[id]);
    const qty = Math.abs(Number(p.qty) || 0);
    if (!id || !(px > 0) || !qty) continue;
    if (currency && p.currency && p.currency !== currency) continue;
    const mult = Number(p.multiplier) > 0 ? Number(p.multiplier) : 1;
    out[id] = { q: p.side === 'short' ? -qty : qty, mult, px };
  }
  return out;
}

/** What a set of positions is, for telling a read still applies: ids and signed sizes. */
export function signature(exp) {
  return Object.keys(exp)
    .sort()
    .map((id) => `${id}:${exp[id].q}`)
    .join('|');
}

/** The loss now: the loss read, less what the positions gained since (a gain lowers it).
 *  `base` is `{ loss, marks }` with `marks` an `exposure` taken at the read; `now` the
 *  exposure now. A position in only one of them counts nothing. */
export function estimate(base, now) {
  let loss = Number(base.loss) || 0;
  for (const [id, n] of Object.entries(now)) {
    const b = base.marks?.[id];
    if (!b || b.q !== n.q) continue;
    loss -= (n.px - b.px) * n.q * n.mult;
  }
  return loss;
}

/** Whether the estimate reached the limit (a loss above zero, at or past the cap). */
export function reached(loss, cap) {
  const c = Number(cap);
  return loss > 0 && c > 0 && loss >= c;
}
