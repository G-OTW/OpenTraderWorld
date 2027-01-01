<script>
  // A group of a dialog body (MODALS.md §3): sections are separated by a hairline, with an
  // optional title in small caps.
  //   <Section title="Inputs">…</Section>
  let { title = '', children } = $props();
</script>

<section class="m-sect">
  {#if title}<h4 class="m-st">{title}</h4>{/if}
  {@render children?.()}
</section>

<style>
  .m-sect {
    padding: var(--space-4) 0;
    box-shadow: inset 0 -1px 0 var(--border-subtle, var(--border));
  }
  .m-sect:first-child {
    padding-top: var(--space-1);
  }
  .m-sect:last-child {
    padding-bottom: 0;
    box-shadow: none;
  }
  .m-st {
    margin: 0 0 10px;
    color: var(--text-muted, var(--dim));
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
</style>
