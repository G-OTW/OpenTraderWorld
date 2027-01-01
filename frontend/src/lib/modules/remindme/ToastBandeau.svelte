<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Slide-in notification toasts, stacked at the top-right. Each shows the reminder name
  // and links to its target (goal/todo/reminders). Mounted once in the global layout.
  import { goto } from '$app/navigation';
  import { notifStore } from './store.svelte.js';
  import { linkFor, kindLabel } from './api.js';
  import { t } from '$lib/i18n';

  function open(n) {
    goto(linkFor(n));
    notifStore.dismiss(n.id);
  }
</script>

<div class="bandeau" aria-live="polite">
  {#each notifStore.toasts as n (n.id)}
    <div class="toast">
      <span class="bell"><Icon name="bell" size={16} /></span>
      <button class="content" onclick={() => open(n)}>
        <span class="name">{n.name}</span>
        <span class="meta">{$t('remindme.toast.meta', { kind: kindLabel(n.kind) })} <Icon name="external-link" size={11} /></span>
      </button>
      {#if n.url}
        <a
          class="urllink"
          href={n.url}
          target="_blank"
          rel="noopener noreferrer nofollow"
          title={n.link_label || n.url}
          onclick={() => notifStore.dismiss(n.id)}
        >
          <Icon name="link" size={13} />
        </a>
      {/if}
      <button class="close" onclick={() => notifStore.dismiss(n.id)} aria-label={$t('remindme.dismiss')}><Icon name="x" size={13} /></button>
      <!-- Fills left to right over the toast's lifetime; the store closes it when full. -->
      {#if n.ttl > 0}<span class="progress" style="animation-duration: {n.ttl}ms" aria-hidden="true"></span>{/if}
    </div>
  {/each}
</div>

<style>
  /* A fired reminder must show over anything, including an open dialog. The raw 300 tied
     --z-modal, so a modal rendered later in DOM order painted over the toast. */
  .bandeau {
    position: fixed;
    top: var(--space-4);
    right: var(--space-4);
    z-index: var(--z-toast);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    position: relative;
    overflow: hidden;
    display: flex;
    align-items: center;
    max-width: calc(100vw - 2 * var(--space-4));
    border-left: 1.5px solid var(--accent);
  }
  @keyframes slide-in {
    from {
      transform: translateX(calc(100% + var(--space-4)));
      opacity: 0;
    }
  }
  .bell {
    font-size: var(--text-md);
    flex: none;
  }
  .content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: transparent;
    border: none;
    text-align: left;
    cursor: pointer;
    color: var(--text);
  }
  .name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .urllink {
    flex: none;
    color: var(--text-link);
  }
  .close {
    flex: none;
    background: transparent;
    border: none;
    cursor: pointer;
    font-size: var(--text-sm);
  }
  .progress {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    transform-origin: left center;
    animation-name: toast-progress;
    animation-timing-function: linear;
    animation-fill-mode: forwards;
  }
  @keyframes toast-progress {
    from {
      transform: scaleX(0);
    }
    to {
      transform: scaleX(1);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .progress {
      display: none;
    }
  }

  /* A raised popover card (ring + pop shadow, no hairline frame), the bell in a
     tinted tile, icon buttons that fill on hover, and the progress line in the channel tone. */
  :global(:root) .toast {
    width: 340px;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-3) calc(var(--space-3) + 2px);
    background: var(--bg-surface);
    border: none;
    border-radius: var(--radius-lg);
    box-shadow: var(--ring-surface), var(--shadow-pop);
    animation: slide-in var(--dur-base) var(--ease-out);
  }
  :global(:root) .bell {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    background: var(--channel-1-bg);
    color: var(--channel-1);
  }
  :global(:root) .content {
    padding: 0;
    gap: 3px;
  }
  :global(:root) .name {
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    color: var(--text-primary);
  }
  :global(:root) .meta {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-12);
    color: var(--text-muted);
  }
  :global(:root) .content:hover .meta {
    color: var(--text-link);
  }
  :global(:root) .urllink,
  :global(:root) .close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border-radius: var(--radius-md);
  }
  :global(:root) .urllink:hover {
    background: var(--channel-1-bg);
  }
  :global(:root) .close {
    color: var(--text-muted);
  }
  :global(:root) .close:hover {
    color: var(--text-primary);
    background: var(--bg-subtle);
  }
  :global(:root) .progress {
    background: var(--channel-1);
  }
</style>
