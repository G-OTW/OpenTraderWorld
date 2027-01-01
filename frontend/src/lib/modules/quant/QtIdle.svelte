<script>
  // What a tool shows before its result. Design V2 (QUANT.md §2 B.2 and §5): skeleton blocks
  // while the first result loads, else the empty state block with its frost icon tile and the
  // tool's own sentence. Elsewhere the plain hint, hidden while busy.
  import Icon from '$lib/ui/Icon.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { getContext } from 'svelte';

  let { busy = false, hint = '', icon = 'bar-chart' } = $props();
  // Only on the Quant page (the Options page renders some quant panels with its own look).
  const inQuant = getContext('otw-quant-page') === true;
</script>

{#if busy && inQuant}
  <div class="qt-skel" aria-busy="true">
    <div class="qt-skel-tiles">
      {#each [0, 1, 2, 3] as i (i)}<Skeleton height="88px" />{/each}
    </div>
    <Skeleton height="260px" />
    <Skeleton rows={3} height="38px" />
  </div>
{:else if !busy}
  <p class="qp-hint">
    {#if inQuant}<span class="qt-empty-ico"><Icon name={icon} size={20} /></span>{/if}
    {hint}
  </p>
{/if}
