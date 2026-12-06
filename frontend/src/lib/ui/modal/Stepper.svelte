<script>
  import Icon from '../Icon.svelte';
  import { t } from '$lib/i18n';

  // Number stepper (MODALS.md §4): a sunken group, the value in mono, − and + buttons 34px.
  //   <Stepper bind:value min={1} max={500} step={1} label="Period" />
  // The input accepts typing too; the buttons clamp to min/max.
  let { value = $bindable(0), min = -Infinity, max = Infinity, step = 1, label = '', unit = '', disabled = false, id, onchange = () => {} } = $props();

  function clamp(n) {
    return Math.min(max, Math.max(min, n));
  }
  function decimals(n) {
    const s = String(n);
    return s.includes('.') ? s.split('.')[1].length : 0;
  }
  function bump(dir) {
    const base = Number(value);
    const next = clamp((Number.isFinite(base) ? base : 0) + dir * step);
    value = Number(next.toFixed(Math.max(decimals(step), decimals(base || 0))));
    onchange(value);
  }
</script>

<span class="m-step" class:disabled>
  <input
    {id}
    type="number"
    inputmode="decimal"
    bind:value
    {min}
    {max}
    {step}
    {disabled}
    aria-label={label || undefined}
    onchange={() => onchange(value)}
  />
  {#if unit}<span class="unit">{unit}</span>{/if}
  <button type="button" aria-label={$t('common.decrease')} disabled={disabled || Number(value) <= min} onclick={() => bump(-1)}><Icon name="minus" size={14} /></button>
  <button type="button" aria-label={$t('common.increase')} disabled={disabled || Number(value) >= max} onclick={() => bump(1)}><Icon name="plus" size={14} /></button>
</span>

<style>
  .m-step {
    display: inline-flex;
    align-items: center;
    height: 36px;
    overflow: hidden;
    border-radius: 10px;
    background: var(--field-bg, var(--surface-2));
    transition: background-color var(--dur-fast) ease;
  }
  .m-step:focus-within {
    background: var(--field-bg-focus, var(--surface-2));
  }
  .m-step input {
    width: 64px;
    height: 36px;
    padding: 0 10px;
    border: none !important;
    border-radius: 0;
    background: transparent !important;
    color: var(--text-primary, var(--text));
    font-family: var(--font-mono, var(--mono));
    font-size: var(--text-13);
    font-variant-numeric: tabular-nums;
    -moz-appearance: textfield;
    appearance: textfield;
    scale: none !important;
  }
  .m-step input::-webkit-outer-spin-button,
  .m-step input::-webkit-inner-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }
  .unit {
    padding-right: var(--space-2);
    color: var(--text-muted, var(--dim));
    font-family: var(--font-mono, var(--mono));
    font-size: 11.5px;
  }
  .m-step button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 36px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-secondary, var(--muted));
    cursor: pointer;
    box-shadow: inset 1px 0 0 var(--border-subtle, var(--border));
  }
  .m-step button:hover:not(:disabled) {
    color: var(--text-primary, var(--text));
  }
  .m-step button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .m-step.disabled {
    opacity: 0.55;
  }
</style>
