<script>
  // A write the agent wants to make, parked server-side until answered (R5). Nothing is
  // written until this is answered. The exact call is shown, because approving a summary of a
  // call is not consent to the call. Shared by the Agent page and the Lab's Agent tab.
  import { t } from '$lib/i18n';
  import Icon from '$lib/ui/Icon.svelte';
  import Button from '$lib/ui/Button.svelte';

  // props: intent ({ method, path, body, destructive }), deciding, ondecide(approve)
  let { intent, deciding = false, ondecide = () => {} } = $props();
  const headId = $props.id();
</script>

<!-- Inline and non-modal: a named group, not a dialog. -->
<div class="confirm" class:destructive={intent.destructive} role="group" aria-labelledby={headId}>
  <div class="confirm-head">
    <Icon name={intent.destructive ? 'alert-triangle' : 'lock'} size={14} />
    <strong id={headId}>
      {intent.destructive
        ? $t('agent.confirmWrite.titleDestructive')
        : $t('agent.confirmWrite.title')}
    </strong>
    <!-- Focusable so a keyboard user can read the tip (it shows on focus). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <span class="confirm-skip" tabindex="0" data-tip={$t('agent.confirmWrite.skipTip')}>
      <Icon name="info" size={12} />
      {$t('agent.confirmWrite.skip')}
    </span>
  </div>
  <code class="confirm-call">{intent.method} {intent.path}</code>
  {#if intent.body != null}
    <pre class="confirm-body">{JSON.stringify(intent.body, null, 2)}</pre>
  {/if}
  <div class="confirm-actions">
    <Button size="sm" variant="primary" loading={deciding} onclick={() => ondecide(true)}>
      {$t('agent.confirmWrite.approve')}
    </Button>
    <Button size="sm" variant="ghost" onclick={() => ondecide(false)}>
      {$t('agent.confirmWrite.decline')}
    </Button>
  </div>
</div>

<style>
  .confirm {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: 1px solid var(--amber);
    border-radius: var(--radius);
    background: var(--surface-2);
    padding: var(--space-3);
    margin-left: var(--space-3);
  }
  .confirm.destructive {
    border-color: var(--red);
  }
  .confirm-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--amber-text, var(--amber));
    font-size: var(--text-sm);
  }
  .confirm-skip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-left: auto;
    color: var(--muted);
    font-size: var(--text-xs);
    cursor: help;
    position: relative;
  }
  .confirm-skip:hover::after,
  .confirm-skip:focus-visible::after {
    content: attr(data-tip);
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: var(--z-dropdown);
    width: max-content;
    max-width: 260px;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    font-size: var(--text-xs);
    line-height: 1.4;
    text-align: left;
    white-space: normal;
    pointer-events: none;
  }
  .confirm.destructive .confirm-head {
    color: var(--red);
  }
  .confirm-call {
    font-size: var(--text-xs);
    color: var(--text);
    overflow-wrap: anywhere;
  }
  .confirm-body {
    margin: 0;
    max-height: 200px;
    overflow: auto;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-2);
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .confirm-actions {
    display: flex;
    gap: var(--space-2);
  }

  /* Design V2, moved from agent-v2.css with the card: same selectors and weight, plus the
     Lab's agent feed (`.lab-feed`, which holds no modal). */
  /* Write confirmation: a subtle surface with a 3px inset bar (warn, down when destructive); the
     exact call in mono, the body on the sunken ground. */
  :global(:root:root :is(.agent-page, .lab-feed) .confirm) {
    margin-left: 0;
    padding: var(--space-3) var(--space-4);
    border: none;
    border-radius: 12px;
    background: var(--bg-subtle);
    box-shadow: 0 0 0 1px var(--border), inset 3px 0 0 var(--warn);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm.destructive) {
    box-shadow: 0 0 0 1px var(--border), inset 3px 0 0 var(--down);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-head) {
    color: var(--warn);
    font-size: var(--text-13);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm.destructive .confirm-head) {
    color: var(--down);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-head strong) {
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-skip) {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-skip:hover::after),
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-skip:focus-visible::after) {
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface), var(--shadow-pop);
    color: var(--text-primary);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-skip:focus-visible) {
    outline: none;
    color: var(--text-primary);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-call) {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
  }
  :global(:root:root :is(.agent-page, .lab-feed) .confirm-body) {
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-family: var(--font-mono);
  }
  /* In the Lab feed the card already stands in a ring card: no second ring (one frame), the
     inset bar alone marks it, on the widget radius. */
  :global(:root:root .lab-feed .confirm) {
    border-radius: var(--radius-lg);
    box-shadow: inset 3px 0 0 var(--warn);
  }
  :global(:root:root .lab-feed .confirm.destructive) {
    box-shadow: inset 3px 0 0 var(--down);
  }
  :global(:root:root .lab-feed .confirm-skip:focus-visible) {
    border-radius: var(--radius-sm);
    background: var(--focus-bg);
  }
</style>
