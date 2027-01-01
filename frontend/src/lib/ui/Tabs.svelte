<script>
  // Accessible underline tabs. Controlled via bindable `value`.
  //   <Tabs tabs={[{id:'a',label:'A'},…]} bind:value={tab} />
  // A tab may carry a `count` (shown after the label: in brackets, as a mono figure in the
  // segmented control and in a modal). `variant="seg"` draws the segmented control (the bot
  // tabs); the default keeps the underline.
  // A tab may also carry an `icon` (an Icon name) drawn before the label, and a `badge` (a
  // short mono chip after it, e.g. `V5 · V6`).
  // Styling comes from the global `.tabs` class (theme/components.css); this
  // component owns the roving-tabindex keyboard behavior and ARIA wiring.
  import Icon from './Icon.svelte';
  let { tabs = [], value = $bindable(tabs[0]?.id), ariaLabel = 'Tabs', variant = '' } = $props();

  let els = $state([]);

  function onKeydown(e, i) {
    const last = tabs.length - 1;
    let next = null;
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') next = i === last ? 0 : i + 1;
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') next = i === 0 ? last : i - 1;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = last;
    if (next === null) return;
    e.preventDefault();
    value = tabs[next].id;
    els[next]?.focus();
  }
</script>

<div class="tabs" class:seg={variant === 'seg'} role="tablist" aria-label={ariaLabel}>
  {#each tabs as tab, i (tab.id)}
    <button
      bind:this={els[i]}
      type="button"
      role="tab"
      id="tab-{tab.id}"
      aria-selected={value === tab.id}
      aria-controls="panel-{tab.id}"
      tabindex={value === tab.id ? 0 : -1}
      onclick={() => (value = tab.id)}
      onkeydown={(e) => onKeydown(e, i)}
    >
      {#if tab.icon}<Icon name={tab.icon} size={13} strokeWidth={2} />{/if}{tab.label}{#if tab.badge}<span class="tab-badge">{tab.badge}</span>{/if}{#if tab.count !== undefined && tab.count !== null}<span class="tab-count">{tab.count}</span>{/if}
    </button>
  {/each}
</div>
