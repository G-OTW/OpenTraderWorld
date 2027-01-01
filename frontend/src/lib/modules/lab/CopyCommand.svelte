<script>
  // A host command to run by hand, shown whole and copied on click.
  import { copyLog } from '$lib/ui/copyLog.js';
  import { t } from '$lib/i18n';

  // props: command
  let { command = '' } = $props();
</script>

<code class="cmd" use:copyLog={command} title={$t('lab.sandbox.copy')}>{command}</code>

<style>
  .cmd {
    display: block;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    white-space: pre-wrap;
    word-break: break-all;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .cmd:hover {
    background: var(--bg-subtle);
  }
  .cmd:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .cmd:global([data-copied]) {
    background: var(--bg-selected);
  }
</style>
