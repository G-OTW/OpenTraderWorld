<script>
  // Label left, control right (MODALS.md §4): title 13.5/500 and a muted one-line
  // description; the control (stepper, select, segmented, switch) is the child.
  //   <SettingRow title="Period" description="Lookback length in bars"><Stepper bind:value /></SettingRow>
  let { title = '', description = '', id, children } = $props();
  const uid = $props.id();
  const labelId = $derived(id ?? `mrow-${uid}`);
</script>

<div class="m-row" role="group" aria-labelledby={labelId}>
  <div class="m-row-l">
    <b id={labelId}>{title}</b>
    {#if description}<span>{description}</span>{/if}
  </div>
  <div class="m-row-c">{@render children?.()}</div>
</div>

<style>
  .m-row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: 6px 0;
  }
  .m-row-l {
    flex: 1;
    min-width: 0;
  }
  .m-row-l b {
    display: block;
    color: var(--text-primary, var(--text));
    font-size: 13.5px;
    font-weight: var(--weight-medium);
  }
  .m-row-l span {
    color: var(--text-muted, var(--dim));
    font-size: var(--text-12);
  }
  .m-row-c {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  @media (max-width: 639px) {
    .m-row {
      flex-wrap: wrap;
      gap: var(--space-2);
    }
  }
</style>
