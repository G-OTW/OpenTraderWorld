<script>
  // A tool's error line. Design V2 (QUANT.md §5): the app's message on the down-soft ground,
  // still copyable, with a retry when the tool gives one; elsewhere the plain ErrorText.
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { t } from '$lib/i18n';
  import { getContext } from 'svelte';

  let { error = '', onretry = null, busy = false, copyable = false } = $props();
  // Only on the Quant page (the Options page renders some quant panels with its own look).
  const inQuant = getContext('otw-quant-page') === true;
</script>

{#if inQuant && error && onretry}
  <div class="qt-errbox">
    <ErrorText {error} {copyable} />
    <button class="qt-retry" onclick={onretry} disabled={busy}>{$t('common.retry')}</button>
  </div>
{:else}
  <ErrorText {error} {copyable} />
{/if}
