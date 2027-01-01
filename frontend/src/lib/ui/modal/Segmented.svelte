<script>
  // Single choice among 2 to 4 options (MODALS.md §4), or a dialog's tab strip with `full`.
  //   <Segmented options={[{ value: 'a', label: 'First' }, …]} bind:value />
  // An option may carry a `badge` (mono chip) and be `disabled`. Arrow keys move the choice.
  let { options = [], value = $bindable(), full = false, label = '', disabled = false, onchange = () => {} } = $props();

  let els = $state([]);
  function pick(v) {
    if (v === value) return;
    value = v;
    onchange(v);
  }
  function onKeydown(e, i) {
    const n = options.length;
    let j = null;
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') j = (i + 1) % n;
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') j = (i - 1 + n) % n;
    if (j === null) return;
    e.preventDefault();
    pick(options[j].value);
    els[j]?.focus();
  }
</script>

<div class="m-seg" class:full role="radiogroup" aria-label={label || undefined}>
  {#each options as o, i (o.value)}
    <button
      bind:this={els[i]}
      type="button"
      role="radio"
      aria-checked={value === o.value}
      tabindex={value === o.value || (value === undefined && i === 0) ? 0 : -1}
      class:on={value === o.value}
      disabled={disabled || o.disabled}
      onclick={() => pick(o.value)}
      onkeydown={(e) => onKeydown(e, i)}
    >{o.label}{#if o.badge}<span class="badge">{o.badge}</span>{/if}</button>
  {/each}
</div>

<style>
  .m-seg {
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken, var(--surface-2));
  }
  .m-seg button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text-secondary, var(--muted));
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
    white-space: nowrap;
  }
  .m-seg button.on {
    background: var(--bg-surface, var(--surface));
    color: var(--text-primary, var(--text));
    font-weight: var(--weight-semibold);
    box-shadow: var(--ring-surface, 0 0 0 1px var(--border));
  }
  .m-seg button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .m-seg.full {
    display: flex;
    padding: 3px;
    border-radius: 12px;
  }
  .m-seg.full button {
    flex: 1;
    height: 34px;
    border-radius: var(--radius-md);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    color: var(--text-muted, var(--muted));
  }
  .m-seg.full button.on {
    color: var(--text-primary, var(--text));
    font-weight: var(--weight-semibold);
    box-shadow: 0 1px 2px rgb(7 11 13 / 0.08);
  }
  .badge {
    padding: 0 5px;
    border-radius: 5px;
    background: var(--neutral-chip-bg, var(--surface-2));
    color: var(--neutral-chip, var(--muted));
    font-family: var(--font-mono, var(--mono));
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 18px;
  }
</style>
