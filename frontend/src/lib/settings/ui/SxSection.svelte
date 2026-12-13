<script>
  // One Settings section (SETTINGS.md §2): a two-column row (240px title column, controls on
  // the right) or, with `stacked`, the title and description on one line over the controls;
  // `danger` paints the title in the down colour. Outside the Settings page the section adds
  // no box and no text, and its children render exactly where they did.
  import '../settings-v2.css';

  let { title = '', desc = '', stacked = false, danger = false, id = undefined, children, aside } = $props();
</script>

<section class="sx-sec" class:st={stacked} class:danger {id}>
  {#if title || desc || aside}
    <div class="sx-sec-h sx-v2">
      {#if title}<h3>{title}</h3>{/if}
      {#if desc}<p class="sx-d">{desc}</p>{/if}
      {@render aside?.()}
    </div>
  {/if}
  <div class="sx-body">{@render children?.()}</div>
</section>
