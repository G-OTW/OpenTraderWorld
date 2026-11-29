<script>
  // Design V2 body of the day report (DayReport keeps the data, the header and the modals):
  // the day on a dark band, the intraday curve beside the day's context (mindset, routine,
  // check-ins), the details in four columns, and positions / fills behind one switch.
  // Read-only, and every figure comes from DayReport: this file only lays them out. The one
  // sum it makes is the running net down the positions table.
  import Icon from '$lib/ui/Icon.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import DayPnlChart from './DayPnlChart.svelte';
  import { ASSET_CLASSES, fmtMoney } from './api.js';
  import { t } from '$lib/i18n';

  let {
    date = '',
    displayCurrency = 'USD',
    hero = [],
    stats,
    curve,
    tickers = [],
    points = [],
    positions = [],
    fills = [],
    stillOpen = 0,
    mistakes = null,
    mind,
    routines = null,
    routinesDone = 0,
    traded = false,
    stale = false,
    money,
    nativeMoney,
    num,
    qty,
    price,
    hold,
    hhmm,
    tone,
    openCheckin = () => {},
    openRoutine = () => {}
  } = $props();

  // Band: Net P&L leads, the win rate rides under it as one square per closed position.
  const net = $derived(hero[0]);
  const winRate = $derived(hero[1]);
  const rest = $derived(hero.slice(2));
  const outcomes = $derived((curve?.steps ?? []).map((s) => (s.net > 0 ? 'win' : s.net < 0 ? 'loss' : 'flat')));

  // Day context: check-ins filled of those owed.
  const filled = $derived(mind.templates.length);
  const owed = $derived(filled + mind.missing.length);

  // Long vs short by count, for the split bar.
  const longShare = $derived(stats.long.n + stats.short.n ? (stats.long.n / (stats.long.n + stats.short.n)) * 100 : 0);

  const classOf = $derived(new Map(points.map((p) => [p.ticker, p.asset_class])));
  const assetLabel = (id) => ASSET_CLASSES.find((a) => a.id === id)?.label ?? id ?? '';

  // Positions table: running net down the rows (display currency), the worst loss marked.
  const rows = $derived.by(() => {
    let run = 0;
    return positions.map((row, i) => {
      const n = row.p ? row.p.net : null;
      if (n != null) run += n;
      return { ...row, i: i + 1, net: row.p ? row.p.net : row.tr.net_pnl, running: n != null ? run : null };
    });
  });
  const worstId = $derived.by(() => {
    let w = null;
    for (const r of rows) if (r.p && r.p.net < 0 && (!w || r.p.net < w.p.net)) w = r;
    return w?.tr.id ?? null;
  });
  const signedNum = (n) => (n == null ? '' : `${n > 0 ? '+' : n < 0 ? '−' : ''}${num(Math.abs(n))}`);
</script>

<div class="dv2" class:stale>
  <!-- The day on the dark band. -->
  <section class="band">
    <div class="lead">
      <span class="k">{net.label}</span>
      <span class="big num" class:pos={net.signed > 0} class:neg={net.signed < 0}>{net.value}</span>
      <span class="s">{net.sub}</span>
      {#if outcomes.length}
        <div class="strip">
          <span class="sqs" aria-hidden="true">
            {#each outcomes as o, i (i)}<span class="sq {o}"></span>{/each}
          </span>
          <span class="wr num">{winRate.value}</span>
          <span class="wl">{winRate.sub}</span>
        </div>
      {/if}
    </div>
    {#each rest as c (c.label)}
      <div class="cell">
        <span class="k">{c.label}</span>
        <span class="v num" class:pos={c.signed > 0} class:neg={c.signed < 0}>{c.value}</span>
        {#if c.sub}<span class="s">{c.sub}</span>{/if}
      </div>
    {/each}
  </section>

  <div class="row2">
    <section class="w chartw">
      <header class="wh">
        <span class="wt">{$t('journal.day.chart.title')}</span>
        <span class="wm">{$t('journal.day.chart.sub')}</span>
        <span class="legend">
          <span class="lg"><span class="ld pos"></span>{$t('journal.calendar.legend.win')}</span>
          <span class="lg"><span class="ld neg"></span>{$t('journal.calendar.legend.loss')}</span>
        </span>
      </header>
      {#if curve.steps.length}
        <DayPnlChart
          {curve}
          fmt={money}
          axis={(n) => fmtMoney(n, displayCurrency, 0)}
          marks
          bars
          highLabel={$t('journal.day.chart.high')}
          lowLabel={$t('journal.day.chart.low')}
          barsLabel={$t('journal.day.chart.perTrade')}
        />
      {:else}
        <p class="muted pad">{$t('journal.day.chart.empty')}</p>
      {/if}
    </section>

    <section class="w ctx">
      <header class="wh">
        <span class="wt">{$t('journal.day.context.title')}</span>
        {#if owed}
          <span class="xc {filled === owed ? 'up' : filled === 0 && traded ? 'warn' : 'neutral'}">
            {$t('journal.day.context.filled', { done: filled, total: owed })}
          </span>
        {/if}
      </header>

      <div class="part">
        <div class="ph">
          <Icon name="brain" size={14} />
          <span>{$t('journal.day.mindset.title')}</span>
          {#if mind.score != null}<span class="xc {tone(mind.score) === 'pos' ? 'up' : tone(mind.score) === 'neg' ? 'down' : 'warn'}">{Math.round(mind.score)}</span>{/if}
          <button
            class="tile-btn"
            onclick={() => openCheckin(null)}
            disabled={mind.templates.length === 0 && mind.missing.length === 0 && !mind.note}
            title={$t('journal.day.mindset.sheetTitle', { date })}
            aria-label={$t('journal.day.mindset.title')}
          >
            <Icon name="maximize" size={13} />
          </button>
        </div>
        {#if mind.templates.length === 0 && mind.missing.length === 0}
          <p class="muted">{$t('journal.day.mindset.none')}</p>
        {/if}
        <ul class="rows">
          {#each mind.templates as tpl (tpl.id)}
            <li>
              <button class="row" onclick={() => openCheckin(tpl)}>
                <span class="ic up"><Icon name="check" size={13} /></span>
                <span class="nm">{tpl.name}</span>
                {#if tpl.score != null}<span class="xc {tone(tpl.score) === 'pos' ? 'up' : tone(tpl.score) === 'neg' ? 'down' : 'warn'}">{Math.round(tpl.score)}</span>{/if}
                <Icon name="chevron-right" size={14} />
              </button>
            </li>
          {/each}
          {#each mind.missing as tpl (tpl.id)}
            <li>
              <button class="row" onclick={() => openCheckin(tpl)}>
                <span class="ic warn"><Icon name="clock" size={13} /></span>
                <span class="nm">{tpl.name}</span>
                <span class="xc {traded ? 'warn' : 'neutral'}">{$t('journal.day.mindset.notFilled')}</span>
                <Icon name="chevron-right" size={14} />
              </button>
            </li>
          {/each}
        </ul>
      </div>

      <div class="part">
        <div class="ph">
          <Icon name="list" size={14} />
          <span>{$t('journal.day.routines.title')}</span>
          {#if routines?.length}
            <span class="xc {routinesDone === routines.length ? 'up' : routinesDone === 0 && traded ? 'down' : 'warn'}">
              {$t('journal.day.routines.summary', { done: routinesDone, total: routines.length })}
            </span>
          {/if}
        </div>
        {#if routines == null}
          <p class="muted">{$t('journal.day.routines.pickBook')}</p>
        {:else if routines.length === 0}
          <div class="line">
            <p class="muted">{$t('journal.day.routines.none')}</p>
            <a class="lnk" href="/routines?date={date}">{$t('journal.day.routines.link')}</a>
          </div>
        {:else}
          <ul class="rows">
            {#each routines as r (r.link_id)}
              <li>
                <button class="row" onclick={() => openRoutine(r)}>
                  <span class="ic {r.done ? 'up' : traded ? 'down' : 'neutral'}"><Icon name={r.done ? 'check' : 'x'} size={13} /></span>
                  <span class="nm">{r.name}</span>
                  <span class="val">{r.done ? $t('journal.routines.done') : $t('journal.routines.notDone')}</span>
                  <Icon name="chevron-right" size={14} />
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>

      <div class="part">
        <div class="ph">
          <Icon name="check-circle" size={14} />
          <span>{$t('journal.day.mindset.answers')}</span>
        </div>
        {#if mind.templates.length === 0 && !mind.note}
          <div class="line">
            <p class="muted">{$t('journal.day.mindset.none')}</p>
            <a class="lnk" href="/mindset?date={date}"><Icon name="plus" size={13} />{$t('journal.day.mindset.checkIn')}</a>
          </div>
        {/if}
        {#each mind.templates as tpl (tpl.id)}
          <div class="tpl">
            <button class="tpl-name" onclick={() => openCheckin(tpl)}>{tpl.name}</button>
            {#if tpl.phase}<span class="phase">{$t(`mindset.phase.${tpl.phase}`)}</span>{/if}
            <dl class="ans">
              {#each tpl.answers as a (a.id)}
                <div class:wide={a.kind === 'text' || a.kind === 'tags'}>
                  <dt>{a.label}</dt>
                  <dd>
                    {#if a.kind === 'scale'}
                      <span class="pips {tone(a.norm)}" title="{a.value}/5">
                        {#each [1, 2, 3, 4, 5] as i (i)}<span class:on={i <= a.value}></span>{/each}
                      </span>
                    {:else if a.kind === 'tags'}
                      <span class="tags">
                        {#each Array.isArray(a.value) ? a.value : [a.value] as tg (tg)}<span class="xc neutral">{tg}</span>{/each}
                      </span>
                    {:else if a.kind === 'text'}
                      <span class="quote">{a.value}</span>
                    {:else}
                      <span class={tone(a.norm)}>{a.value}</span>
                    {/if}
                  </dd>
                </div>
              {/each}
            </dl>
          </div>
        {/each}
        {#if mind.note}
          <p class="quote">{mind.note}</p>
        {/if}
      </div>
    </section>
  </div>

  <section class="w details">
    <header class="wh"><span class="wt">{$t('journal.day.detail.title')}</span></header>
    <div class="cols4">
      <div class="col">
        <span class="ct">{$t('journal.day.detail.extremes')}</span>
        <dl class="kv">
          <div><dt>{$t('journal.day.detail.best')}</dt><dd class="num" class:pos={stats.best > 0} class:neg={stats.best < 0}>{money(stats.best)}</dd></div>
          <div><dt>{$t('journal.day.detail.worst')}</dt><dd class="num" class:pos={stats.worst > 0} class:neg={stats.worst < 0}>{money(stats.worst)}</dd></div>
          <div><dt>{$t('journal.day.detail.open')}</dt><dd class="num">{stillOpen}</dd></div>
          {#if mistakes?.tagged}
            <div><dt>{$t('journal.day.detail.mistakes')}</dt><dd class="num neg">{$t('journal.day.detail.mistakesValue', { count: mistakes.tagged, net: money(mistakes.tagged_net) })}</dd></div>
          {/if}
        </dl>
      </div>
      <div class="col">
        <span class="ct">{$t('journal.day.detail.longShort')}</span>
        <div class="split" aria-hidden="true">
          <span class="sl" style="width: {longShare}%"></span>
          <span class="ss" style="width: {100 - longShare}%"></span>
        </div>
        <dl class="kv">
          <div>
            <dt><span class="sw sl"></span>{$t('journal.side.long')} · {stats.long.n}</dt>
            <dd class="num" class:pos={stats.long.net > 0} class:neg={stats.long.net < 0}>{money(stats.long.net)}</dd>
          </div>
          <div>
            <dt><span class="sw ss"></span>{$t('journal.side.short')} · {stats.short.n}</dt>
            <dd class="num" class:pos={stats.short.net > 0} class:neg={stats.short.net < 0}>{money(stats.short.net)}</dd>
          </div>
        </dl>
      </div>
      <div class="col">
        <span class="ct">{$t('journal.day.detail.execution')}</span>
        <dl class="kv">
          <div><dt>{$t('journal.day.detail.fills')}</dt><dd class="num">{fills.length}</dd></div>
          <div>
            <dt>{$t('journal.day.detail.window')}</dt>
            <dd class="num">{fills.length ? `${hhmm(fills[0].at)} → ${hhmm(fills[fills.length - 1].at)}` : '—'}</dd>
          </div>
          <div><dt>{$t('journal.day.detail.hold')}</dt><dd class="num">{hold(stats.avgHold)}</dd></div>
        </dl>
      </div>
      <div class="col">
        <span class="ct">{$t('journal.day.detail.byInstrument')}</span>
        {#if tickers.length}
          <div class="ihead"><span>{$t('journal.day.col.instrument')}</span><span>{$t('journal.day.detail.instrHead')}</span></div>
          <ul class="instr">
            {#each tickers as row (row.ticker)}
              <li>
                <span class="who">
                  <span class="tk">{row.ticker}</span>
                  {#if classOf.get(row.ticker)}<span class="xc neutral">{assetLabel(classOf.get(row.ticker))}</span>{/if}
                </span>
                <span class="tw num">{row.trades} · {row.wins}/{row.trades}</span>
                <span class="xc {row.net > 0 ? 'up' : row.net < 0 ? 'down' : 'neutral'} num">{money(row.net)}</span>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="muted">—</p>
        {/if}
      </div>
    </div>
  </section>

  <section class="w posw">
    <header class="wh">
      <span class="wt">{$t('journal.day.positions.title')}</span>
      <span class="xc neutral num">{positions.length}</span>
    </header>

    {#if positions.length === 0}
        <EmptyState icon="receipt" title={$t('journal.day.positions.empty')} compact />
      {:else}
        <div class="scroll">
          <table class="tbl">
            <thead>
              <tr>
                <th>#</th>
                <th>{$t('journal.day.col.time')}</th>
                <th>{$t('journal.day.col.instrument')}</th>
                <th>{$t('journal.day.col.side')}</th>
                <th class="r">{$t('journal.day.col.qty')}</th>
                <th class="r">{$t('journal.day.col.entry')}</th>
                <th class="r">{$t('journal.day.col.exit')}</th>
                <th class="r">{$t('journal.day.col.hold')}</th>
                <th class="r">R</th>
                <th class="r">{$t('journal.day.col.net')}</th>
                <th class="r">{$t('journal.day.col.running')}</th>
              </tr>
            </thead>
            <tbody>
              {#each rows as row (row.tr.id)}
                <tr>
                  <td class="idx num">{String(row.i).padStart(2, '0')}</td>
                  <td class="num l">{hhmm(row.entryMs)}{#if row.exitMs && hhmm(row.exitMs) !== hhmm(row.entryMs)} → {hhmm(row.exitMs)}{/if}</td>
                  <td>
                    <span class="tk">{row.tr.ticker}</span>
                    {#if row.status !== 'closed'}<span class="xc warn">{$t(`journal.day.status.${row.status}`)}</span>{/if}
                    {#each row.tags as tg (tg.id)}<span class="xc {tg.kind === 'mistake' ? 'down' : 'neutral'}">{tg.name}</span>{/each}
                    {#if row.p?.strategy}<span class="strat">{row.p.strategy}</span>{/if}
                  </td>
                  <td><span class="side {row.tr.side}">{$t(`journal.side.${row.tr.side}`)}</span></td>
                  <td class="r num">{qty(row.tr.quantity)}</td>
                  <td class="r num">{price(row.tr.avg_entry ?? row.tr.entry_price)}</td>
                  <td class="r num">{price(row.tr.exit_price)}</td>
                  <td class="r num">{hold(row.p?.hold_min)}</td>
                  <td class="r num" class:pos={row.p?.r > 0} class:neg={row.p?.r < 0}>{row.p?.r == null ? '—' : num(row.p.r)}</td>
                  <td class="r">
                    {#if row.tr.id === worstId}<span class="xc neutral">{$t('journal.day.worst')}</span>{/if}
                    {#if row.net != null}
                      <span class="xc num {row.net > 0 ? 'up' : row.net < 0 ? 'down' : 'neutral'}">
                        {row.p ? money(row.net) : nativeMoney(row.net, row.tr.currency)}
                      </span>
                    {/if}
                  </td>
                  <td class="r num run" class:neg={row.running < 0}>{signedNum(row.running)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
    {/if}
  </section>

  <!-- Every fill stamped on the day, in its own block as before the redesign. -->
  <section class="w posw fillsw">
    <header class="wh">
      <span class="wt">{$t('journal.day.fills.title')}</span>
      <span class="xc neutral num">{fills.length}</span>
    </header>
    {#if fills.length === 0}
      <EmptyState icon="list" title={$t('journal.day.fills.empty')} compact />
    {:else}
      <div class="scroll">
        <table class="tbl">
          <thead>
            <tr>
              <th>{$t('journal.day.col.time')}</th>
              <th>{$t('journal.day.col.instrument')}</th>
              <th>{$t('journal.day.col.action')}</th>
              <th class="r">{$t('journal.day.col.qty')}</th>
              <th class="r">{$t('journal.day.col.price')}</th>
              <th class="r">{$t('journal.day.col.fees')}</th>
            </tr>
          </thead>
          <tbody>
            {#each fills as f (f.key)}
              <tr>
                <td class="num l">{new Date(f.at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })}</td>
                <td>
                  <span class="tk">{f.ticker}</span>
                  {#if f.signal}<span class="strat">{f.signal}</span>{/if}
                </td>
                <td>
                  <span class="act {f.action}">{$t(`journal.day.fills.${f.action}`)}</span>
                  <span class="dim">{$t(`journal.day.fills.${f.effect}`)}</span>
                </td>
                <td class="r num">{qty(f.qty)}</td>
                <td class="r num">{price(f.price)}</td>
                <td class="r num dim">{f.fees ? `${num(f.fees)} ${f.currency}` : ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>

<style>
  .dv2 {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    transition: opacity var(--dur-fast) ease;
  }
  .dv2.stale {
    opacity: 0.6;
  }
  .num {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  .pos {
    color: var(--up);
  }
  .neg {
    color: var(--down);
  }
  .mid {
    color: var(--warn);
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  .muted.pad {
    padding: var(--space-8) 0;
    text-align: center;
  }

  /* ── Band ── */
  .band {
    display: grid;
    grid-template-columns: minmax(280px, 1.6fr) repeat(auto-fit, minmax(140px, 1fr));
    align-items: start;
    gap: 0;
    padding: var(--space-5) var(--space-6);
    border-radius: var(--radius-xl);
    background: var(--bg-band);
    color: var(--text-on-band);
    box-shadow: var(--shadow-band);
  }
  .band .k {
    color: var(--text-on-band-muted);
    font-size: var(--text-13);
  }
  .band .lead .k {
    color: var(--text-on-band-accent);
  }
  .band .lead {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-right: var(--space-6);
  }
  .band .big {
    color: var(--text-on-band);
    font-size: 40px;
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
    line-height: 1.15;
  }
  :global(:root) .band.band .big.pos {
    color: var(--text-on-band-accent);
  }
  :global(:root) .band.band .big.neg {
    color: color-mix(in srgb, var(--down) 55%, var(--text-on-band));
  }
  .band .s {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
  }
  .strip {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  .sqs {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 4px;
    max-width: 100%;
  }
  .sq {
    width: 18px;
    height: 18px;
    border-radius: 4px;
    background: var(--bg-band-raised);
  }
  .sq.win {
    background: var(--text-on-band-accent);
  }
  .sq.loss {
    background: color-mix(in srgb, var(--down) 65%, var(--text-on-band));
  }
  .wr {
    color: var(--text-on-band);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  .wl {
    color: var(--text-on-band-muted);
    font-size: var(--text-12);
  }
  .band .cell {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    padding: var(--space-2) var(--space-4);
    box-shadow: inset 1px 0 0 var(--border-band);
  }
  .band .v {
    margin-top: var(--space-1);
    color: var(--text-on-band);
    font-size: 22px;
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
  }
  :global(:root) .band.band .v.pos {
    color: var(--text-on-band-accent);
  }
  :global(:root) .band.band .v.neg {
    color: color-mix(in srgb, var(--down) 55%, var(--text-on-band));
  }

  /* ── Widgets ── */
  .w {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  .wh {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    min-height: 52px;
    padding: 0 var(--space-4);
  }
  .wt {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
  }
  .wm {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .legend {
    display: inline-flex;
    gap: var(--space-3);
    margin-left: auto;
    color: var(--text-secondary);
    font-size: var(--text-12);
  }
  .lg {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .ld {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  .ld.pos {
    background: var(--up);
  }
  .ld.neg {
    background: var(--down);
  }
  .xc {
    display: inline-flex;
    align-items: center;
    padding: 0 6px;
    border-radius: 5px;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
    white-space: nowrap;
  }
  .xc.neutral {
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
  }
  .xc.up {
    background: var(--up-bg);
    color: var(--up);
  }
  .xc.down {
    background: var(--down-bg);
    color: var(--down);
  }
  .xc.warn {
    background: var(--warn-bg);
    color: var(--warn);
  }
  .wh .xc {
    margin-left: auto;
  }
  .wt + .xc {
    margin-left: 0;
  }

  .row2 {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    gap: var(--space-3);
    align-items: stretch;
  }
  .chartw {
    padding-bottom: var(--space-3);
  }
  .chartw :global(.wrap) {
    padding: 0 var(--space-3);
  }

  /* ── Day context ── */
  .part {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  .part:first-of-type {
    box-shadow: none;
    padding-top: 0;
  }
  .ph {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  .ph .xc {
    margin-left: var(--space-1);
  }
  .tile-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    margin-left: auto;
    padding: 0;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
  }
  .tile-btn:hover:not(:disabled) {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  .tile-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: 44px;
    padding: 0 var(--space-2);
    border: none;
    border-radius: 9px;
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-14);
    text-align: left;
    cursor: pointer;
  }
  .row:hover {
    background: var(--bg-subtle);
  }
  .row > :global(svg:last-child) {
    color: var(--text-muted);
  }
  .nm {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .val {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-12);
  }
  .ic {
    display: inline-grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 8px;
  }
  .ic.up {
    background: var(--up-bg);
    color: var(--up);
  }
  .ic.down {
    background: var(--down-bg);
    color: var(--down);
  }
  .ic.warn {
    background: var(--warn-bg);
    color: var(--warn);
  }
  .ic.neutral {
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
  }
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .lnk {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 9px;
    border-radius: 8px;
    color: var(--text-link);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    text-decoration: none;
    white-space: nowrap;
  }
  .lnk:hover {
    background: var(--bg-sunken);
  }
  .tpl {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-2);
  }
  .tpl-name {
    padding: 0;
    border: none;
    background: none;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    cursor: pointer;
  }
  .phase {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .ans {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px var(--space-4);
    width: 100%;
    margin: 0;
  }
  .ans div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-width: 0;
  }
  .ans div.wide {
    grid-column: 1 / -1;
    flex-direction: column;
    align-items: flex-start;
  }
  .ans dt {
    overflow: hidden;
    color: var(--text-secondary);
    font-size: var(--text-13);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ans dd {
    margin: 0;
    font-size: var(--text-13);
  }
  .pips {
    display: inline-flex;
    gap: 3px;
  }
  .pips span {
    width: 10px;
    height: 6px;
    border-radius: 2px;
    background: var(--bg-sunken);
  }
  .pips span.on {
    background: var(--text-link);
  }
  .pips.pos span.on {
    background: var(--up);
  }
  .pips.neg span.on {
    background: var(--down);
  }
  .pips.mid span.on {
    background: var(--otw-amber);
  }
  .tags {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .quote {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
  }

  /* ── Details: four columns split by hairlines ── */
  .cols4 {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    padding-bottom: var(--space-4);
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
    padding: 0 var(--space-4);
    box-shadow: inset -1px 0 0 var(--border-subtle);
  }
  .col:last-child {
    box-shadow: none;
  }
  .ct {
    color: var(--text-secondary);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  .kv {
    display: flex;
    flex-direction: column;
    margin: 0;
  }
  .kv div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: 36px;
  }
  .kv dt {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-secondary);
    font-size: var(--text-14);
  }
  .kv dd {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-13);
    white-space: nowrap;
  }
  .kv dd.pos {
    color: var(--up);
  }
  .kv dd.neg {
    color: var(--down);
  }
  .split {
    display: flex;
    gap: 3px;
    height: 8px;
    margin: var(--space-1) 0;
  }
  .split span {
    border-radius: 4px;
  }
  .sl {
    background: var(--otw-teal);
  }
  .ss {
    background: var(--otw-mint);
  }
  .sw {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 3px;
  }
  .ihead {
    display: flex;
    justify-content: space-between;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .instr {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .instr li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-2);
  }
  .who {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .instr .tw {
    color: var(--text-primary);
    font-size: var(--text-12);
    white-space: nowrap;
  }
  .tk {
    font-family: var(--font-mono);
    font-weight: var(--weight-semibold);
  }

  /* ── Positions and orders filled ── */
  .scroll {
    overflow-x: auto;
  }
  /* Times read left, like the text columns (the table's .num aligns right). */
  .scroll td.num.l {
    text-align: left;
  }
  .idx {
    color: var(--text-muted);
  }
  td .xc + .xc {
    margin-left: 4px;
  }
  td .tk + .xc,
  td .xc + .strat,
  td .tk + .strat {
    margin-left: var(--space-2);
  }
  .strat {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .run {
    color: var(--text-secondary);
  }
  .run.neg {
    color: var(--down);
  }
  .act {
    margin-right: var(--space-1);
    font-weight: var(--weight-medium);
  }
  .act.buy {
    color: var(--up);
  }
  .act.sell {
    color: var(--down);
  }
  .dim {
    color: var(--text-secondary);
  }
  .r {
    text-align: right;
  }

  @media (max-width: 1100px) {
    .row2 {
      grid-template-columns: minmax(0, 1fr);
    }
    .cols4 {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      row-gap: var(--space-4);
    }
    .col:nth-child(2) {
      box-shadow: none;
    }
  }
  @media (max-width: 767px) {
    .band {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      padding: var(--space-4);
    }
    .band .lead {
      grid-column: 1 / -1;
      padding: 0 0 var(--space-3);
    }
    .band .cell {
      padding: var(--space-2) 0;
      box-shadow: none;
    }
    .band .big {
      font-size: 32px;
    }
    .cols4 {
      grid-template-columns: minmax(0, 1fr);
    }
    .col {
      box-shadow: none;
    }
  }
</style>
