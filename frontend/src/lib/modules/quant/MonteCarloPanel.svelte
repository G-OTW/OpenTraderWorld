<script>
  // Monte-Carlo of a saved backtest run's realized trade sequence. Pick a run from the
  // Backtest history; the server replays it to regenerate the exact trades, resamples them into
  // many equity paths, and returns percentile bands + a max-drawdown / final-equity distribution
  // and the risk of ruin. Left: run picker + parameters. Right: fan chart, stat cards, histograms.
  import { quantApi, fmtNum, fmtRatioPct } from '$lib/modules/quant/api.js';
  import { t } from '$lib/i18n';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import QtError from './QtError.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import McFanChart from '$lib/modules/quant/McFanChart.svelte';
  import McDistChart from '$lib/modules/quant/McDistChart.svelte';

  let runs = $state([]);
  let runId = $state(null);
  let error = $state('');
  let busy = $state(false);
  let mc = $state(null); // { name, ticker, timeframe, result }

  // Parameters.
  let iterations = $state(5000);
  let block = $state(1); // 1 = IID bootstrap; >1 = block bootstrap (streak-preserving)
  let ruinPct = $state(50); // whole percent of starting capital
  let horizon = $state(''); // blank → use the run's own trade count

  const ITER_PRESETS = [1000, 5000, 20000];

  $effect(() => {
    quantApi
      .backtestRuns()
      .then((r) => {
        runs = r;
        if (!runId && r.length) runId = r[0].id;
      })
      .catch((e) => (error = e.message));
  });

  const selectedRun = $derived(runs.find((r) => r.id === runId) ?? null);

  async function run() {
    if (!runId) return;
    error = '';
    busy = true;
    try {
      // Empty/cleared field (bind gives '' or null) → null → the run's own trade count.
      const n = Math.round(Number(horizon));
      mc = await quantApi.monteCarlo(runId, {
        iterations,
        block: Math.max(1, Math.round(Number(block))),
        ruin_pct: Math.min(0.99, Math.max(0, Number(ruinPct) / 100)),
        horizon: horizon !== '' && horizon != null && Number.isFinite(n) && n >= 1 ? n : null
      });
    } catch (e) {
      error = e.message;
      mc = null;
    } finally {
      busy = false;
    }
  }

  const cards = $derived.by(() => {
    if (!mc) return [];
    const r = mc.result;
    return [
      {
        label: $t('quant.mc.riskOfRuin', { pct: fmtRatioPct(r.ruin_level / r.start_capital, 0) }),
        value: fmtRatioPct(r.risk_of_ruin, 1),
        // No ruin at all reads in ink (a colour needs a sign; this is a share, not a gain).
        tone: r.risk_of_ruin > 0.05 ? 'red' : r.risk_of_ruin > 0 ? 'amber' : '',
        hint: $t('quant.mc.riskOfRuinHint')
      },
      {
        label: $t('quant.mc.medianMaxDd'),
        value: `−${fmtRatioPct(r.max_drawdown.p50, 1)}`,
        tone: 'red',
        hint: $t('quant.mc.medianMaxDdHint', { p95: fmtRatioPct(r.max_drawdown.p95, 1) })
      },
      {
        label: $t('quant.mc.probLoss'),
        value: fmtRatioPct(r.prob_loss, 1),
        tone: r.prob_loss > 0.5 ? 'red' : 'amber',
        hint: $t('quant.mc.probLossHint')
      },
      {
        label: $t('quant.mc.medianFinal'),
        // The toned final equity carries its direction against the start (▲ / ▼).
        value: `${r.median_return >= 0 ? '▲ ' : '▼ '}${fmtNum(r.final_equity.p50, 0)}`,
        tone: r.median_return >= 0 ? 'green' : 'red',
        hint: $t('quant.mc.medianFinalHint', {
          p5: fmtNum(r.final_equity.p5, 0),
          p95: fmtNum(r.final_equity.p95, 0)
        })
      }
    ];
  });
</script>

<div class="mc-layout">
  <aside class="panel">
    <h3>{$t('quant.mc.sourceRun')}</h3>
    <p class="muted small">{$t('quant.mc.sourceRunHint')}</p>
    {#if runs.length === 0}
      <p class="muted small">{@html $t('quant.mc.noRunsHint')}</p>
    {:else}
      <Dropdown
        bind:value={runId}
        ariaLabel={$t('quant.mc.trades')}
        options={runs.map((r) => ({
          value: r.id,
          label: `${r.name} · ${r.ticker} ${r.timeframe} · ${fmtNum(r.stats?.trades ?? 0, 0)} ${$t('quant.mc.trades')}`
        }))}
      />
    {/if}

    <div class="field">
      <span class="ctrl-label">{$t('quant.mc.iterations')}</span>
      <div class="seg iters">
        {#each ITER_PRESETS as n (n)}
          <button class="preset" class:active={iterations === n} onclick={() => (iterations = n)}>
            {n >= 1000 ? `${n / 1000}k` : n}
          </button>
        {/each}
      </div>
    </div>

    <div class="field">
      <span class="ctrl-label">{$t('quant.mc.method')}</span>
      <div class="seg">
        <button class="preset" class:active={block <= 1} onclick={() => (block = 1)}>{$t('quant.mc.bootstrap')}</button>
        <button class="preset" class:active={block > 1} onclick={() => (block = block > 1 ? block : 5)}>{$t('quant.mc.block')}</button>
      </div>
      {#if block > 1}
        <label class="inline">
          <span class="muted small">{$t('quant.mc.blockLen')}</span>
          <input type="number" min="2" max="50" step="1" bind:value={block} />
        </label>
      {/if}
    </div>

    <div class="field">
      <label class="inline">
        <span class="ctrl-label">{$t('quant.mc.ruinThreshold')}</span>
        <span class="num-wrap"><input type="number" min="1" max="99" step="1" bind:value={ruinPct} /><span class="suffix">%</span></span>
      </label>
      <span class="muted small">{$t('quant.mc.ruinThresholdHint')}</span>
    </div>

    <div class="field">
      <label class="inline">
        <span class="ctrl-label">{$t('quant.mc.horizon')}</span>
        <input type="number" min="1" step="1" placeholder={selectedRun ? fmtNum(selectedRun.stats?.trades ?? 0, 0) : ''} bind:value={horizon} />
      </label>
      <span class="muted small">{$t('quant.mc.horizonHint')}</span>
    </div>

    <button class="primary" onclick={run} disabled={!runId || busy}>
      {busy ? $t('quant.mc.running') : $t('quant.mc.runSimulation')}
    </button>
  </aside>

  <main class="mc-main">
    <QtError {error} {busy} onretry={run} copyable />
    {#if mc}
      <div class="head">
        <span class="title">{mc.name}</span>
        <span class="sub">{mc.ticker} · {mc.timeframe} · {$t('quant.mc.summary', {
          iters: fmtNum(mc.result.iterations, 0),
          n: fmtNum(mc.result.source_trades, 0),
          h: fmtNum(mc.result.horizon, 0)
        })}</span>
      </div>

      <div class="cards">
        {#each cards as c (c.label)}
          <div class="card">
            <span class="lbl">{c.label}</span>
            <span class="val" class:red={c.tone === 'red'} class:amber={c.tone === 'amber'} class:green={c.tone === 'green'}>{c.value}</span>
            <span class="note">{c.hint}</span>
          </div>
        {/each}
      </div>

      <section class="block">
        <h3>{$t('quant.mc.equityFan')}</h3>
        <p class="muted small">{$t('quant.mc.equityFanHint')}</p>
        <McFanChart result={mc.result} />
      </section>

      <section class="block">
        <h3>{$t('quant.mc.distributions')}</h3>
        <p class="muted small">{$t('quant.mc.distributionsHint')}</p>
        <McDistChart result={mc.result} />
      </section>
    {:else if busy}
      <!-- Loading: skeleton blocks where the header, tiles and charts arrive. -->
      <div class="qt-skel" aria-busy="true">
        <Skeleton height="18px" width="320px" />
        <div class="qt-skel-tiles">{#each [0, 1, 2, 3] as i (i)}<Skeleton height="88px" />{/each}</div>
        <Skeleton height="420px" />
        <Skeleton height="300px" />
      </div>
    {:else if !busy}
      <p class="hint">
        <span class="qt-empty-ico"><Icon name="layers" size={20} /></span>
        {$t('quant.mc.pickRunHint')}
      </p>
    {/if}
  </main>
</div>

<style>
  .mc-layout {
    min-width: 0;
    align-items: start;
    display: grid;
  }
  .panel {
    display: flex;
    flex-direction: column;
    height: fit-content;
  }
  .panel h3 {
    font-size: var(--fs-item-title);
    font-weight: var(--fw-medium);
  }
  .panel > .primary {
    margin-top: var(--space-2);
  }
  input[type='number'] {
    background: var(--surface-2);
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius-sm);
    color: var(--text);
    padding: var(--space-2);
    font-size: var(--fs-body);
    width: 100%;
  }
  .field {
    display: flex;
    flex-direction: column;
    padding-top: var(--space-4);
  }
  .ctrl-label {
    font-size: var(--fs-metric-label);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
  }
  .seg {
    display: flex;
  }
  .preset {
    flex: 1;
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }
  .preset:hover:not(.active) {
    border-color: var(--border-control);
  }
  .preset.active {
    border-color: var(--accent);
  }
  .inline {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .inline input[type='number'] {
    width: 120px;
  }
  .num-wrap {
    position: relative;
    display: inline-flex;
    align-items: center;
  }
  .num-wrap input {
    width: 120px;
  }
  .num-wrap .suffix {
    position: absolute;
    pointer-events: none;
  }
  .mc-main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .title {
    font-weight: var(--fw-medium);
  }
  .sub {
    color: var(--muted);
    font-size: var(--fs-body);
  }
  /* Continuous filet grid: cells on --bg separated by 0.5px --border hairlines. */
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 180px), 1fr));
  }
  .card {
    border-radius: 0;
    display: flex;
    flex-direction: column;
  }
  .val {
    font-family: var(--mono);
    font-weight: var(--fw-medium);
    font-variant-numeric: tabular-nums;
  }
  .block {
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--fs-body);
  }
  .hint {
    color: var(--muted);
    padding: var(--space-4);
  }

  .panel, .field {
    min-width: 0;
  }
  .panel input[type='number'] {
    border-color: var(--border-control);
  }
  .preset:focus-visible {
    outline-offset: 2px;
  }
  .hint {
    font-size: var(--fs-body);
    line-height: 1.6;
    border: var(--hairline) dashed var(--border-control);
    border-radius: var(--radius);
    background: var(--surface);
  }
  /* ── Design V2, template B (QUANT.md §2 B): a 320px config column on one surface, sections
     split by hairlines with a 12/600 sentence-case label, segmented choices on a sunken track,
     number fields filled with the unit inside (focus C), help text muted 12, the primary full
     width at the bottom; results as in template A (mono header, tiles on one surface). */
  :global(:root) .mc-layout {
    grid-template-columns: 320px minmax(0, 1fr);
    gap: var(--space-3);
  }
  :global(:root) .panel {
    gap: 0;
    padding: 14px 0 var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .panel > h3,
  :global(:root) .panel > p,
  :global(:root) .panel > :global(.dd) {
    margin: 0 var(--space-4);
  }
  :global(:root) .panel > h3 {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .panel > p {
    margin-top: var(--space-1);
    margin-bottom: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.45;
  }
  :global(:root) .panel :global(.dd .trigger) {
    height: 36px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    box-shadow: none;
  }
  :global(:root) .panel > :global(.dd) {
    margin-bottom: 14px;
  }
  :global(:root) .field {
    gap: var(--space-2);
    padding: 14px var(--space-4);
    border-top: none;
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  :global(:root) .field .ctrl-label {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .field > .muted,
  :global(:root) .inline .muted {
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.45;
  }
  :global(:root) .seg {
    gap: 2px;
    padding: 2px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  :global(:root) .preset {
    min-height: 32px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12.5px;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .seg.iters .preset {
    font-family: var(--font-mono);
  }
  :global(:root) .preset:hover:not(.active) {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  :global(:root) .preset.active {
    border: none;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .preset:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  :global(:root) .panel input[type='number'] {
    height: 36px;
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    text-align: right;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .panel input[type='number']:focus {
    outline: none;
    box-shadow: none;
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) .num-wrap input {
    padding-right: 30px;
  }
  :global(:root) .num-wrap .suffix {
    right: 10px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: 11.5px;
  }
  :global(:root) .panel > .primary {
    width: calc(100% - 2 * var(--space-4));
    min-height: 40px;
    margin: var(--space-2) var(--space-4) 0;
  }
  :global(:root) .mc-main {
    gap: var(--space-3);
  }
  :global(:root) .head .title {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 15px;
    font-weight: var(--weight-semibold);
  }
  :global(:root) .head .sub {
    color: var(--text-muted);
    font-size: 12.5px;
  }
  :global(:root) .cards {
    gap: 0;
    overflow: hidden;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .card {
    gap: var(--space-1);
    padding: 14px var(--space-4);
    border: none;
    background: transparent;
    box-shadow: inset -1px 0 0 var(--border-subtle), inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .val {
    color: var(--text-primary);
    font-size: 22px;
    letter-spacing: -0.03em;
    line-height: 1.3;
  }
  :global(:root) .val.red {
    color: var(--down);
  }
  :global(:root) .val.amber {
    color: var(--warn);
  }
  :global(:root) .val.green {
    color: var(--up);
  }
  :global(:root) .note {
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.45;
  }
  :global(:root) .block {
    gap: var(--space-2);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .block h3 {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .block > .muted {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  @container quant-page (max-width: 900px) {
    :global(:root) .mc-layout {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  /* Phone: the settings pane sits above the results; presets and labelled inputs wrap. */
  @media (max-width: 767px) {
    .mc-layout {
      gap: var(--space-4);
    }
    .panel {
      padding: var(--space-4);
    }
    .seg,
    .inline {
      flex-wrap: wrap;
    }
    .inline > span,
    .card,
    .title {
      min-width: 0;
      overflow-wrap: anywhere;
    }
  }

</style>
