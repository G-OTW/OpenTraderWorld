<script>
  // A JSON value as a collapsible tree: objects and arrays fold (closed below the first
  // level), scalars show inline, numbers in mono. A folded branch renders nothing, and an open
  // one shows its first entries, so a long series stays cheap.
  import { untrack } from 'svelte';
  import JsonTree from './JsonTree.svelte';
  import { fmtValue, tc } from './format.js';
  import { isScalar } from './logic.js';
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';

  // props: value, name (the key it sits under), depth
  let { value, name = null, depth = 0 } = $props();

  const STEP = 200;
  const all = $derived(Array.isArray(value) ? value.map((v, i) => [i, v]) : Object.entries(value ?? {}));
  const summary = $derived(Array.isArray(value) ? `[${value.length}]` : `{${all.length}}`);
  // Only the first level starts open; later toggles are the reader's.
  let open = $state(untrack(() => depth === 0));
  let shown = $state(STEP);
</script>

{#if isScalar(value)}
  <div class="leaf">
    {#if name !== null}<span class="k">{name}</span>{/if}
    <span class="v" class:num={typeof value === 'number'} class:str={typeof value === 'string'}>{typeof value === 'string' ? value : fmtValue(value)}</span>
  </div>
{:else}
  <details {open} ontoggle={(e) => (open = e.currentTarget.open)}>
    <summary>
      <Icon name={open ? 'chevron-down' : 'chevron-right'} size={12} />
      {#if name !== null}<span class="k">{name}</span>{/if}
      <span class="count">{summary}</span>
    </summary>
    {#if open}
      <div class="kids">
        {#each all.slice(0, shown) as [k, v] (k)}
          <JsonTree value={v} name={k} depth={depth + 1} />
        {/each}
        {#if all.length > shown}
          <button type="button" class="more" onclick={() => (shown += STEP)}>{tc($t, 'lab.result.more', { n: all.length - shown })}</button>
        {/if}
      </div>
    {/if}
  </details>
{/if}

<style>
  details > summary {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1);
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    cursor: pointer;
    list-style: none;
  }
  details > summary::-webkit-details-marker {
    display: none;
  }
  details > summary:hover {
    background: var(--bg-subtle);
  }
  details > summary:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .kids {
    padding-left: var(--space-4);
  }
  .more {
    margin: var(--space-1) 0 0 calc(var(--space-1) + 12px + var(--space-2));
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-link);
    font: inherit;
    font-size: var(--text-12);
    cursor: pointer;
  }
  .more:hover {
    background: var(--bg-subtle);
  }
  .more:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  .leaf {
    display: flex;
    gap: var(--space-2);
    padding: var(--space-1);
    padding-left: calc(var(--space-1) + 12px + var(--space-2));
    min-width: 0;
  }
  .k {
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
  }
  .count {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-11);
  }
  .v {
    color: var(--text-primary);
    font-size: var(--text-12);
    overflow-wrap: anywhere;
  }
  .v.num {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
</style>
