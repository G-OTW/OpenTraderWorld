<script>
  import Icon from '../Icon.svelte';

  // A note inside a dialog (MODALS.md §4). info: sunken with an info icon; warning: the
  // alert tint with a warning icon, the `title` (first sentence) in 600. Links inside are
  // teal and underlined.
  //   <Note tone="warning" title="Irreversible.">The rows are deleted for good.</Note>
  let { tone = 'info', title = '', children } = $props();
</script>

<div class="m-note {tone}" role={tone === 'warning' ? 'note' : undefined}>
  <Icon name={tone === 'warning' ? 'alert-triangle' : 'info'} size={15} />
  <span>{#if title}<b>{title}</b> {/if}{@render children?.()}</span>
</div>

<style>
  .m-note {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 10px var(--space-3);
    border-radius: 12px;
    font-size: 12.5px;
    line-height: 1.5;
  }
  .m-note > :global(svg) {
    flex: none;
    margin-top: 2px;
  }
  .m-note.info {
    background: var(--bg-sunken, var(--surface-2));
    color: var(--text-secondary, var(--muted));
  }
  .m-note.warning {
    background: var(--warn-bg, var(--warning-soft));
    color: var(--warn, var(--amber));
  }
  .m-note b {
    font-weight: var(--weight-semibold);
  }
  .m-note :global(a) {
    color: var(--text-link, var(--accent));
    text-decoration: underline;
  }
</style>
