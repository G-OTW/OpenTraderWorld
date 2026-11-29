<script>
  // Statistics tab of the quick backtest, laid out the way a strategy tester reads: the
  // headline numbers, the two gross sides split by direction, the streaks, then the two
  // distributions. Everything is derived from the closed trades — nothing is stored.
  import { t } from '$lib/i18n';
  import TradeDist from './TradeDist.svelte';
  import { sideStats, streaks } from './trades.js';

  let { s = {}, trades = [], open = null, live = 0 } = $props();

  const by = $derived(sideStats(trades));
  const runs = $derived(streaks(trades));

  const num = (v, d = 2) =>
    v == null || !Number.isFinite(v) ? '—' : v.toLocaleString(undefined, { maximumFractionDigits: d });
  const signed = (v, d = 2) => (v == null || !Number.isFinite(v) ? '—' : (v >= 0 ? '+' : '') + num(v, d));
  const pct = (v) => (v == null || !Number.isFinite(v) ? '—' : `${num(v, 2)}%`);
  // Ratios keep their decimals: a profit factor of 0.0004 must not print as a bare 0.
  const fixed = (v, d = 2) =>
    v == null || !Number.isFinite(v)
      ? '—'
      : v.toLocaleString(undefined, { minimumFractionDigits: d, maximumFractionDigits: d });

  /** A hold time reads in the unit that fits it — minutes for a scalp, days for a swing. */
  function duration(ms) {
    if (ms == null || !Number.isFinite(ms) || ms <= 0) return '—';
    const m = ms / 60000;
    if (m < 60) return `${num(m, 0)} min`;
    const h = m / 60;
    if (h < 48) return `${num(h, 1)} h`;
    return `${num(h / 24, 1)} d`;
  }

  // ── Headline ──
  const heads = $derived([
    { label: $t('analysis.netPnl'), value: signed(s.pnl), tone: s.pnl },
    { label: $t('analysis.maxDrawdown'), value: num(s.maxDrawdown), tone: s.maxDrawdown ? -1 : 0 },
    {
      label: $t('analysis.profitableTrades'),
      value: pct(s.winRate),
      sub: `${s.wins ?? 0}/${s.trades ?? 0}`
    },
    { label: $t('analysis.profitFactor'), value: fixed(s.profitFactor), tone: (s.profitFactor ?? 1) - 1 }
  ]);

  // ── Performance analysis ──
  const perf = $derived([
    { label: $t('analysis.grossProfit'), value: num(s.grossWin), tone: 1 },
    { label: $t('analysis.grossLoss'), value: num(s.grossLoss), tone: -1 },
    { label: $t('analysis.expectancy'), value: signed(s.expectancy), tone: s.expectancy },
    { label: $t('analysis.avgR'), value: fixed(s.avgR), tone: s.avgR, title: $t('analysis.rHint') },
    { label: $t('analysis.best'), value: signed(s.best), tone: s.best },
    { label: $t('analysis.worst'), value: signed(s.worst), tone: s.worst },
    { label: $t('analysis.avgWin'), value: signed(s.avgWin), tone: 1 },
    { label: $t('analysis.avgLoss'), value: signed(s.avgLoss), tone: -1 },
    { label: $t('analysis.avgRunup'), value: signed(s.avgRunup), tone: 1 },
    { label: $t('analysis.avgMae'), value: signed(s.avgMae), tone: -1 },
    { label: $t('analysis.avgHold'), value: duration(s.avgHoldMs) },
    { label: $t('analysis.avgPnlPct'), value: s.avgPnlPct == null ? '—' : `${signed(s.avgPnlPct)}%`, tone: s.avgPnlPct }
  ]);

  // ── Profits and losses, by side ──
  // One bar per side: the losing gross on the left of the zero mark, the winning gross on its
  // right, each scaled against the biggest gross of the three so the rows compare.
  const scale = $derived(
    Math.max(by.all.grossWin, by.all.grossLoss, by.long.grossWin, by.long.grossLoss, by.short.grossWin, by.short.grossLoss, 1e-9)
  );
  const bars = $derived(
    [
      { key: 'all', label: $t('analysis.allSides'), d: by.all },
      { key: 'long', label: $t('analysis.long'), d: by.long },
      { key: 'short', label: $t('analysis.short'), d: by.short }
    ].filter((r) => r.key === 'all' || r.d.trades > 0)
  );

  // Hovering a bar tells what it is made of — the two grosses that build it and the net they
  // come to. The card follows the pointer inside the list, which is the positioned parent.
  let tip = $state(null); // { x, y, row }
  function onRowMove(e, row) {
    const box = e.currentTarget.parentElement.getBoundingClientRect();
    tip = { x: e.clientX - box.left, y: e.clientY - box.top, row };
  }
</script>

<div class="wrap">
  <div class="heads">
    {#if open}
      <!-- The live position sits with the numbers it will change once it is closed. -->
      <div class="head live">
        <span class="lbl">{$t('analysis.openPosition')}</span>
        <b class="val" class:up={live > 0} class:down={live < 0}>{signed(live)}</b>
        <span class="sub">{open.dir > 0 ? $t('analysis.long') : $t('analysis.short')} {num(open.qty, 6)}</span>
      </div>
    {/if}
    {#each heads as x (x.label)}
      <div class="head">
        <span class="lbl">{x.label}</span>
        <b class="val" class:up={x.tone > 0} class:down={x.tone < 0}>{x.value}</b>
        {#if x.sub}<span class="sub">{x.sub}</span>{/if}
      </div>
    {/each}
  </div>

  <section>
    <h4>{$t('analysis.performanceAnalysis')}</h4>
    <div class="cells">
      {#each perf as x (x.label)}
        <div class="cell" title={x.title ?? ''}>
          <span class="lbl">{x.label}</span>
          <b class="val" class:up={x.tone > 0} class:down={x.tone < 0}>{x.value}</b>
        </div>
      {/each}
    </div>
  </section>

  <section>
    <h4>{$t('analysis.profitsLosses')}</h4>
    <ul class="pl">
      {#each bars as r (r.key)}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <li
          onpointermove={(e) => onRowMove(e, r)}
          onpointerleave={() => (tip = null)}
          title="{r.label} · {signed(r.d.pnl)}"
        >
          <span class="side-lbl">{r.label}</span>
          <div class="track">
            <div class="half loss">
              <span class="fill" style:width="{(r.d.grossLoss / scale) * 100}%"></span>
            </div>
            <div class="half win">
              <span class="fill" style:width="{(r.d.grossWin / scale) * 100}%"></span>
            </div>
          </div>
          <b class="net" class:up={r.d.pnl > 0} class:down={r.d.pnl < 0}>{signed(r.d.pnl)}</b>
        </li>
      {/each}

      {#if tip}
        <div class="tip" style:left="{tip.x}px" style:top="{tip.y}px" aria-hidden="true">
          <span class="t-ttl">{tip.row.label}</span>
          <span class="t-row">
            <i>{$t('analysis.grossProfit')}</i><b class="up">{signed(tip.row.d.grossWin)}</b>
          </span>
          <span class="t-row">
            <i>{$t('analysis.grossLoss')}</i><b class="down">{signed(-tip.row.d.grossLoss)}</b>
          </span>
          <span class="t-row net-row">
            <i>{$t('analysis.netPnl')}</i>
            <b class:up={tip.row.d.pnl > 0} class:down={tip.row.d.pnl < 0}>{signed(tip.row.d.pnl)}</b>
          </span>
          <span class="t-row">
            <i>{$t('analysis.trades')}</i><b>{tip.row.d.trades}</b>
          </span>
          <span class="t-row">
            <i>{$t('analysis.winRate')}</i><b>{pct(tip.row.d.winRate)}</b>
          </span>
        </div>
      {/if}
    </ul>
    <div class="streaks">
      <span>{$t('analysis.winStreak')} <b class="up">{runs.maxWins}</b></span>
      <span>{$t('analysis.lossStreak')} <b class="down">{runs.maxLosses}</b></span>
      <span>
        {$t('analysis.currentStreak')}
        <b class:up={runs.current > 0} class:down={runs.current < 0}>
          {runs.current > 0 ? `+${runs.current}` : runs.current}
        </b>
      </span>
    </div>
  </section>

  <TradeDist {trades} {s} />
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-3) 0 var(--space-4);
  }
  h4 {
    margin: 0 0 var(--space-2);
  }
  .heads {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
  }
  .head {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .head.live {
    padding-left: var(--space-2);
  }
  .cells {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: var(--space-2);
  }
  .cell {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  /* Profits and losses: a mirrored bar per side, losses growing leftwards from the middle. */
  .pl {
    position: relative;
    list-style: none;
    margin: 0 0 var(--space-2);
    padding: 0;
    display: flex;
    flex-direction: column;
  }
  .pl li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .pl li:last-child {
    border-bottom: none;
  }
  .side-lbl {
    flex: 0 0 84px;
  }
  .track {
    flex: 1;
    display: flex;
    min-width: 0;
  }
  .half {
    flex: 1;
    display: flex;
    min-width: 0;
  }
  .half.loss {
    justify-content: flex-end;
  }
  .half .fill {
    border-radius: 0;
  }
  .net {
    flex: 0 0 92px;
    text-align: right;
    color: var(--text);
  }
  .pl li:hover .half .fill {
    filter: brightness(1.15);
  }
  /* Hover card: rides the pointer, above the row, and never eats the pointer itself. */
  .tip {
    position: absolute;
    z-index: var(--z-dropdown, 50);
    transform: translate(-50%, calc(-100% - 12px));
    display: grid;
    min-width: 168px;
    pointer-events: none;
    white-space: nowrap;
  }
  .t-ttl {
    margin-bottom: 2px;
  }
  .t-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-4);
  }
  .t-row b {
    font-weight: var(--fw-medium);
  }
  .t-row.net-row {
    padding-top: 3px;
    margin-top: 1px;
  }
  .streaks {
    display: flex;
    flex-wrap: wrap;
  }

  /* ── Design V2: same layout, V2 objects. The headline is one band of hairline-split cells,
     each section a surface card (radius 14, ring), the cells sit on the subtle fill, bars are
     rounded, figures mono tabular with up / down tokens. */
  :global(:root) .heads {
    gap: 0;
    padding: var(--space-4) 0;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .head {
    gap: 3px;
    padding: 2px var(--space-4);
    box-shadow: inset 1px 0 0 var(--border-subtle);
  }
  :global(:root) .head:first-child {
    box-shadow: none;
  }
  :global(:root) .head.live {
    border-left: none;
    box-shadow: inset 2px 0 0 var(--text-link);
  }
  :global(:root) .head .val {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: 20px;
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
    color: var(--text-primary);
  }
  :global(:root) .lbl {
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  :global(:root) .sub {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-muted);
  }
  :global(:root) section {
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) h4 {
    margin-bottom: var(--space-3);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
    color: var(--text-primary);
  }
  :global(:root) .cell {
    gap: 3px;
    padding: 10px var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  :global(:root) .cell .val {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    color: var(--text-primary);
  }
  :global(:root) .pl li {
    padding: 10px 0;
    border-bottom: none;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .pl li:last-of-type {
    box-shadow: none;
  }
  :global(:root) .side-lbl {
    font-size: 12.5px;
    color: var(--text-secondary);
  }
  :global(:root) .half .fill {
    height: 8px;
  }
  :global(:root) .half.loss .fill {
    border-radius: var(--radius-pill) 0 0 var(--radius-pill);
    background: var(--down);
  }
  :global(:root) .half.win .fill {
    border-radius: 0 var(--radius-pill) var(--radius-pill) 0;
    background: var(--up);
  }
  :global(:root) .net {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: 12.5px;
    font-weight: var(--weight-medium);
  }
  :global(:root) .tip {
    gap: 3px;
    padding: 10px var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface), var(--shadow-modal);
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  :global(:root) .t-ttl {
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .t-row b {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    color: var(--text-primary);
  }
  :global(:root) .t-row.net-row {
    border-top: none;
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  :global(:root) .streaks {
    gap: var(--space-2);
    font-size: var(--text-12);
    color: var(--text-secondary);
  }
  :global(:root) .streaks > span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border-radius: var(--radius-pill);
    background: var(--bg-subtle);
  }
  :global(:root) .streaks b {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-weight: var(--weight-semibold);
    color: var(--text-primary);
  }
  :global(:root) .up,
  :global(:root) .head .val.up,
  :global(:root) .cell .val.up,
  :global(:root) .streaks b.up {
    color: var(--up);
  }
  :global(:root) .down,
  :global(:root) .head .val.down,
  :global(:root) .cell .val.down,
  :global(:root) .streaks b.down {
    color: var(--down);
  }
  /* Narrow: the headline cells wrap, so they lose the column hairline. */
  @media (max-width: 767px) {
    :global(:root) .head {
      padding: var(--space-2) var(--space-4);
      box-shadow: none;
    }
  }
</style>
