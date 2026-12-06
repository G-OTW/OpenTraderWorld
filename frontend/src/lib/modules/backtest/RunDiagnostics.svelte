<script>
  // Everything a finished run warns about, as one list with a row per diagnostic (icon tile,
  // mono code chip, sentence, action). It reads the data holes, the trades they cut, and the
  // engine's warning strings. The strings are the engine's; known ones get a code, a sentence and an
  // action here, any other is shown as it came, so a new engine note is never lost.
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';

  let { gaps = [], excluded = [], warnings = [], onfill = null, onstep = null } = $props();

  let busy = $state(false);
  let error = $state('');
  let tradesOpen = $state(false);
  let collapsed = $state(false);

  const when = (v) => (v ? new Date(v).toLocaleString() : '–');
  const missing = $derived(gaps.filter((g) => g.status === 'missing'));
  const lowerFirst = (s) => (s ? s[0].toLowerCase() + s.slice(1) : s);
  const sentence = (s) => {
    const x = s.trim();
    if (!x) return x;
    const up = x[0].toUpperCase() + x.slice(1);
    return /[.!?)]$/.test(up) ? up : `${up}.`;
  };
  // Backticks mark code in a note: rendered mono, without the ticks.
  const parts = (s) => s.split('`').map((text, i) => ({ text, code: i % 2 === 1 }));

  // A short `label: rest` lead becomes the chip, the rest the sentence.
  function generic(w) {
    const m = /^([^:]{1,28}):\s+(.+)$/s.exec(w);
    if (m && m[1].trim().split(/\s+/).length <= 3) return { code: m[1].trim(), text: sentence(m[2]) };
    return { code: $t('backtest.diag.note'), text: sentence(w) };
  }

  const notes = $derived.by(() => {
    const rows = [];
    const sides = [];
    let reverseAt = -1;
    for (const w of warnings) {
      let m;
      if (w.startsWith('frictionless run')) {
        rows.push({ code: $t('backtest.diag.frictionless'), text: $t('backtest.diag.frictionlessText'), action: 'sizing' });
      } else if ((m = /^avg_bars_held is ([\d.]+)/.exec(w))) {
        rows.push({ code: `avg_bars_held ${m[1]}`, text: $t('backtest.diag.oneBarText'), action: 'strategy' });
      } else if ((m = /^(long|short): `exit_on_reverse` with a crossover entry/.exec(w))) {
        if (reverseAt < 0) reverseAt = rows.length;
        sides.push(m[1]);
      } else {
        rows.push(generic(w));
      }
    }
    // Both sides say the same thing: one row naming them.
    if (sides.length) {
      rows.splice(reverseAt, 0, {
        code: `exit_on_reverse · ${sides.map((s) => $t(`backtest.side.${s}`)).join(' & ')}`,
        text: $t(sides.length > 1 ? 'backtest.diag.reverseBoth' : 'backtest.diag.reverseOne'),
        action: 'strategy'
      });
    }
    return rows;
  });

  const hasGaps = $derived(gaps.length > 0 || excluded.length > 0);
  const count = $derived(notes.length + (hasGaps ? 1 : 0));
  const ACTION = { sizing: 'backtest.diag.setCosts', strategy: 'backtest.diag.openStrategy' };

  async function fill() {
    busy = true;
    error = '';
    try {
      await onfill(missing);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

{#if count}
  <section class="diag" aria-label={$t('backtest.diag.title')}>
    <div class="head">
      <span class="title">{$t('backtest.diag.title')}</span>
      <span class="count">{count}</span>
      <span class="sub">{$t('backtest.diag.sub')}</span>
      <button class="ghost" aria-expanded={!collapsed} onclick={() => (collapsed = !collapsed)}>
        <Icon name={collapsed ? 'chevron-right' : 'chevron-down'} size={14} />
        {$t(collapsed ? 'backtest.diag.expand' : 'backtest.diag.collapse')}
      </button>
    </div>
    {#if !collapsed}
      {#if hasGaps}
        <div class="row" role="status">
          <span class="tile"><Icon name="database" size={14} /></span>
          <div class="body">
            <span class="chip">{$t('backtest.diag.dataGap')} · {gaps.length}</span>
            {#each gaps as g, i (g.dataset_id + g.from)}
              <p class="line">
                {#if g.ticker}<b class="mono">{g.ticker}</b>{/if}
                <span class="mono">{when(g.from)} → {when(g.to)}</span>
                <span class:filling={g.status === 'filling'} class:confirmed={g.status === 'confirmed'}
                  >· {lowerFirst($t(`backtest.gaps.status.${g.status ?? 'missing'}`))}.</span
                >
                {#if i === gaps.length - 1}{$t(gaps.length > 1 ? 'backtest.diag.gapSkippedMany' : 'backtest.diag.gapSkippedOne')}{/if}
              </p>
            {/each}
            {#if excluded.length}
              <p class="line">{$t('backtest.gaps.excluded', { n: excluded.length })}</p>
              <button class="link" onclick={() => (tradesOpen = !tradesOpen)} aria-expanded={tradesOpen}>
                {$t(tradesOpen ? 'backtest.gaps.hideTrades' : 'backtest.gaps.showTrades')}
              </button>
              {#if tradesOpen}
                <ul>
                  {#each excluded as x (x.ticker + x.entry_ts)}
                    <li class="mono">
                      {#if x.ticker}<b>{x.ticker}</b>{/if}
                      <span>{$t(`backtest.gaps.side.${x.direction}`)}</span>
                      <span>{when(x.entry_ts)} → {when(x.exit_ts)}</span>
                    </li>
                  {/each}
                </ul>
              {/if}
            {/if}
            {#if error}<p class="error">{error}</p>{/if}
          </div>
          {#if onfill && missing.length}
            <button class="btn" disabled={busy} onclick={fill}>{$t('backtest.gaps.fill')}</button>
          {/if}
        </div>
      {/if}
      {#each notes as n, i (i)}
        <div class="row">
          <span class="tile"><Icon name="alert-triangle" size={14} /></span>
          <div class="body">
            <span class="chip">{n.code}</span>
            <p class="line">
              {#each parts(n.text) as p, j (j)}{#if p.code}<span class="mono">{p.text}</span>{:else}{p.text}{/if}{/each}
            </p>
          </div>
          {#if n.action && onstep}
            <button class="btn" onclick={() => onstep(n.action)}>{$t(ACTION[n.action])}</button>
          {/if}
        </div>
      {/each}
    {/if}
  </section>
{/if}

<style>
  .diag {
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    min-height: 46px;
    padding: 0 var(--space-4);
  }
  .title {
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
    color: var(--text-primary);
  }
  .count {
    padding: 2px 7px;
    border-radius: var(--radius-sm);
    background: var(--warn-bg);
    color: var(--warn);
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-weight: var(--weight-medium);
  }
  .sub {
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  .ghost {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 9px;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-secondary);
    font: inherit;
    font-size: 12.5px;
    font-weight: var(--weight-medium);
    cursor: pointer;
  }
  .ghost:hover {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  .row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  .tile {
    flex: 0 0 26px;
    height: 26px;
    border-radius: 8px;
    background: var(--warn-bg);
    color: var(--warn);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
  }
  .chip {
    padding: 2px 7px;
    border-radius: var(--radius-sm);
    background: var(--bg-subtle);
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: 0.02em;
  }
  .line {
    margin: 0;
    max-width: 860px;
    color: var(--text-primary);
    font-size: var(--text-13);
    line-height: 1.5;
  }
  .mono {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  b.mono {
    font-weight: var(--weight-semibold);
  }
  .filling {
    color: var(--text-link);
  }
  .confirmed {
    color: var(--down);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12.5px;
    color: var(--text-primary);
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-link);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .btn {
    flex: 0 0 auto;
    height: 32px;
    padding: 0 12px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--ring-surface);
    font: inherit;
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }
  .btn:hover:not(:disabled) {
    background: var(--bg-subtle);
  }
  .btn:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .error {
    margin: 0;
    color: var(--down);
    font-size: var(--text-13);
  }
  @media (max-width: 767px) {
    .row {
      flex-wrap: wrap;
    }
    .row .btn {
      margin-left: 38px;
    }
  }
</style>
