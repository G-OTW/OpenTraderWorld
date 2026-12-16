<script>
  // Single choice among 5 or more options as round chips (MODALS.md §4): active = ink with
  // mint text. `multiple` turns it into a set of toggles bound to an array.
  //   <ChoiceChips options={[{ value: 'cash', label: 'Cash / money' }, …]} bind:value />
  let { options = [], value = $bindable(), multiple = false, label = '', disabled = false, onchange = () => {} } = $props();

  function on(v) {
    return multiple ? (value ?? []).includes(v) : value === v;
  }
  function pick(v) {
    if (multiple) value = on(v) ? (value ?? []).filter((x) => x !== v) : [...(value ?? []), v];
    else if (value === v) return;
    else value = v;
    onchange(value);
  }
</script>

<div class="m-chips" role={multiple ? 'group' : 'radiogroup'} aria-label={label || undefined}>
  {#each options as o (o.value)}
    <button
      type="button"
      role={multiple ? 'checkbox' : 'radio'}
      aria-checked={on(o.value)}
      class:on={on(o.value)}
      disabled={disabled || o.disabled}
      title={o.title || undefined}
      onclick={() => pick(o.value)}
    >{o.label}</button>
  {/each}
</div>

<style>
  .m-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .m-chips button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-pill);
    background: var(--bg-sunken, var(--surface-2));
    color: var(--text-secondary, var(--muted));
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .m-chips button:hover:not(:disabled, .on) {
    color: var(--text-primary, var(--text));
  }
  .m-chips button.on {
    background: var(--bg-active, var(--text));
    color: var(--text-on-band-accent, var(--surface));
  }
  :global(:root:root[data-theme='dark']) .m-chips button.on {
    color: var(--text-on-active);
  }
  .m-chips button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
