<script>
  // Kelly Criterion calculator from manual inputs: win rate, average win, average loss.
  // Shows full / half / quarter Kelly. Half-Kelly is the common practical pick.
  import { quantApi, fmtRatioPct, fmtNum } from '$lib/modules/quant/api.js';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';

  let winRate = $state(55); // percent
  let avgWin = $state(1.5);
  let avgLoss = $state(1.0);
  let result = $state(null);
  let error = $state('');

  async function calc() {
    error = '';
    try {
      result = await quantApi.kelly(winRate / 100, avgWin, avgLoss);
    } catch (e) {
      error = e.message;
      result = null;
    }
  }

  // Auto-recalc on input change.
  $effect(() => {
    winRate;
    avgWin;
    avgLoss;
    calc();
  });
</script>

<div class="kelly">
  <div class="inputs">
    <label>
      <span>{$t('quant.kelly.winRate')}</span>
      <input type="number" min="0" max="100" step="1" bind:value={winRate} />
    </label>
    <label>
      <span>{$t('quant.kelly.avgWin')}</span>
      <input type="number" min="0" step="0.1" bind:value={avgWin} />
    </label>
    <label>
      <span>{$t('quant.kelly.avgLoss')}</span>
      <input type="number" min="0" step="0.1" bind:value={avgLoss} />
    </label>
  </div>

  <ErrorText error={error} copyable />

  {#if result}
    <div class="out">
      <div class="big" class:neg={result.kelly < 0}>
        <span class="lbl">{$t('quant.kelly.suggestedSize')}</span>
        <span class="v">{fmtRatioPct(result.kelly_clamped, 1)}</span>
        {#if result.kelly < 0}<span class="warn">{$t('quant.kelly.negativeEdge')}</span>{/if}
      </div>
      <div class="frac">
        <div><span>{$t('quant.kelly.halfKelly')}</span><b>{fmtRatioPct(result.half_kelly, 1)}</b></div>
        <div><span>{$t('quant.kelly.quarterKelly')}</span><b>{fmtRatioPct(result.quarter_kelly, 1)}</b></div>
        <div><span>{$t('quant.kelly.payoff')}</span><b>{fmtNum(result.payoff, 2)}</b></div>
      </div>
      <p class="note">
        {$t('quant.kelly.note')}
      </p>
    </div>
  {/if}
</div>

<style>
  .kelly {
    flex-direction: column;
  }
  .inputs {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--fs-body);
    color: var(--muted);
  }
  .big {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .big .v {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    font-weight: var(--fw-medium);
  }
  .frac {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .frac div {
    display: flex;
    flex-direction: column;
  }
  .frac b {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    font-weight: var(--fw-medium);
  }

  label, .frac div {
    min-width: 0;
  }
  input {
    width: 100%;
    min-width: 0;
  }
  .out {
    display: flex;
    flex-direction: column;
  }
  @container quant-page (max-width: 440px) {
    .inputs {
      grid-template-columns: minmax(0, 1fr);
    }
    .frac {
      grid-template-columns: repeat(auto-fit, minmax(100px, 1fr));
    }
  }


  /* ── Design V2, a live calculator in template B (QUANT.md §2 B.3): the inputs as the 320px
     settings column, the outputs beside it (headline tile, fractions as a tile grid, the note);
     no Run button, it stays live. */
  :global(:root) .kelly {
    display: grid;
    grid-template-columns: 320px minmax(0, 1fr);
    gap: 0 var(--space-3);
    align-items: start;
  }
  :global(:root) .inputs {
    grid-row: 1 / span 2;
    display: flex;
    flex-direction: column;
    gap: 0;
    padding: var(--space-1) 0 var(--space-2);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .inputs label {
    gap: 6px;
    padding: 14px var(--space-4);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .inputs label:last-child {
    box-shadow: none;
  }
  :global(:root) input[type='number'] {
    height: 36px;
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    box-shadow: none;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    text-align: right;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) input[type='number']:focus {
    outline: none;
    border: none;
    box-shadow: none;
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) input[type='number']:disabled {
    color: var(--text-muted);
    opacity: 0.6;
  }
  :global(:root) .kelly > :global(.ui-error),
  :global(:root) .out {
    grid-column: 2;
  }
  :global(:root) .out {
    gap: var(--space-3);
  }
  :global(:root) .big {
    padding: 14px var(--space-4);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .big .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .big .v {
    color: var(--text-primary);
    font-size: 28px;
    letter-spacing: -0.03em;
  }
  :global(:root) .big.neg .v,
  :global(:root) .warn {
    color: var(--down);
  }
  :global(:root) .warn {
    font-size: var(--text-12);
  }
  :global(:root) .frac {
    gap: 0;
    overflow: hidden;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .frac div {
    gap: var(--space-1);
    padding: 14px var(--space-4);
    box-shadow: inset -1px 0 0 var(--border-subtle);
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .frac b {
    color: var(--text-primary);
    font-size: 20px;
    letter-spacing: -0.02em;
  }
  :global(:root) .note {
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.5;
  }
  @container quant-page (max-width: 900px) {
    :global(:root) .kelly {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-3);
    }
    :global(:root) .inputs,
    :global(:root) .kelly > :global(.ui-error),
    :global(:root) .out {
      grid-row: auto;
      grid-column: 1;
    }
  }
</style>
