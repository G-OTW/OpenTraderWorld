<script>
  // Two columns of short fields on M and wider (name / email, server / port); one column
  // on a phone. A Field with `wide` takes the whole row.
  let { cols = 2, children } = $props();
</script>

<div class="m-grid" style:--m-cols={cols}>
  {@render children?.()}
</div>

<style>
  .m-grid {
    display: grid;
    grid-template-columns: repeat(var(--m-cols), minmax(0, 1fr));
    gap: 14px;
  }
  @media (max-width: 639px) {
    .m-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
