<script>
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';

  // A copy-to-clipboard command block for operator/host commands.
  let { command } = $props();
  let copied = $state(false);

  async function copy() {
    let ok = false;
    // navigator.clipboard is undefined outside secure contexts (plain-HTTP LAN
    // access over an IP), so fall back to a hidden-textarea execCommand copy.
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(command);
        ok = true;
      }
    } catch {
      /* fall through to legacy path */
    }
    if (!ok) {
      try {
        const ta = document.createElement('textarea');
        ta.value = command;
        ta.setAttribute('readonly', '');
        ta.style.position = 'fixed';
        ta.style.top = '-1000px';
        document.body.appendChild(ta);
        ta.select();
        ok = document.execCommand('copy');
        document.body.removeChild(ta);
      } catch {
        /* clipboard unavailable */
      }
    }
    if (ok) {
      copied = true;
      setTimeout(() => (copied = false), 1500);
    }
  }
</script>

<div class="block">
  <pre>{command}</pre>
  <button class="copy" onclick={copy}>
    <Icon name={copied ? 'check' : 'copy'} size={12} />
    {copied ? $t('common.copied') : $t('common.copy')}
  </button>
</div>

<style>
  /* `isolation: isolate` keeps the copy button's z-index a private local order rather
     than letting it compete with the global --z-* ladder. */
  .block {
    position: relative;
    isolation: isolate;
    background: var(--surface-2);
    border: var(--hairline) solid var(--border);
    border-radius: 0;
    margin: var(--space-2) 0;
  }
  pre {
    margin: 0;
    padding: var(--space-3) 70px var(--space-3) var(--space-3);
    overflow-x: auto;
    font-family: var(--mono);
    font-size: var(--text-sm);
    color: var(--text);
    white-space: pre;
  }
  .copy {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    position: absolute;
    top: 8px;
    right: 8px;
    z-index: 1;
    background: var(--surface);
    border: var(--hairline) solid var(--border-control);
    color: var(--dim);
    border-radius: 0;
    padding: var(--space-1) 10px;
    font-size: var(--text-xs);
    cursor: pointer;
  }
  .copy:hover {
    color: var(--text);
  }
  /* Phone: the command keeps its own sideways scroll, and Copy moves under it instead
     of covering the end of the first line. */
  @media (max-width: 600px) {
    .block {
      display: flex;
      flex-direction: column;
    }
    pre {
      padding-right: var(--space-3);
    }
    .copy {
      position: static;
      align-self: flex-end;
      justify-content: center;
      min-height: 44px;
      margin: 0 var(--space-2) var(--space-2);
    }
  }
</style>
