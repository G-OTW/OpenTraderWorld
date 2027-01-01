<script>
  // One result figure by its catalog format (`fmtFigure`): numbers in mono tabular, a signed
  // one in the up or down colour, always with its sign and an arrow, never the colour alone.
  import Icon from '$lib/ui/Icon.svelte';
  import { fmtFigure } from './format.js';
  import { t } from '$lib/i18n';

  // props: value, format, signed, currency (a code for money), intraday (the result's bars),
  //        sign ('loss' for a positive figure that is a loss), decimals (a plain number's
  //        fixed decimals, the precision of its source)
  let { value, format = 'number', signed = false, currency = null, intraday = undefined, sign = null, decimals = undefined } = $props();

  const f = $derived(fmtFigure(value, format, signed, $t, { currency, intraday, sign, decimals }));
</script>

<span class="fig" class:mono={f.mono} class:up={f.tone === 'up'} class:down={f.tone === 'down'}>
  {#if f.tone === 'up' || f.tone === 'down'}<Icon name={f.tone === 'up' ? 'arrow-up' : 'arrow-down'} size={11} />{/if}{f.text}
</span>

<style>
  .fig {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    white-space: nowrap;
  }
  .mono {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  .up {
    color: var(--up);
  }
  .down {
    color: var(--down);
  }
</style>
