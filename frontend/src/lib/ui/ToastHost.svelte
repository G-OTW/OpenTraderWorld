<script>
  // Renders the app-wide toast queue in the bottom-right. Mount once at the root.
  import { toast } from '$lib/ui/toast.svelte.js';
  import { t } from '$lib/i18n';
  import { fly, fade } from 'svelte/transition';
  import Icon from '$lib/ui/Icon.svelte';

  const ICON = { ok: 'check-circle', warn: 'alert-triangle', err: 'alert-triangle' };
</script>

<div class="toast-host" role="region" aria-live="polite" aria-label={$t('common.notifications')}>
  <!-- `item`, not `t`: `t` is the i18n translator imported above, and an {#each ... as t}
       would shadow it for every $t() inside the block. -->
  {#each toast.items as item (item.id)}
    <!-- An error interrupts the screen reader; a success waits its turn.
         The store emits 'err', never 'error' — this compared against the wrong string,
         so every toast, errors included, was announced politely and queued behind
         whatever was already being read. The .toast.err CSS rule had it right. -->
    <div
      class="toast {item.kind}"
      role={item.kind === 'err' ? 'alert' : 'status'}
      in:fly={{ y: 12, duration: 160 }}
      out:fade={{ duration: 120 }}
    >
      <span class="ico"><Icon name={ICON[item.kind] ?? 'info'} size={15} /></span>
      <span class="txt">
        {item.text}
        {#if item.link}<a href={item.link.href} onclick={() => toast.dismiss(item.id)}>{item.link.label}</a>{/if}
      </span>
      <button class="x" aria-label={$t('common.dismiss')} onclick={() => toast.dismiss(item.id)}>×</button>
      <!-- Fills left to right over the toast's lifetime; the store closes it when full. -->
      {#if item.ttl > 0}<span class="progress" style="animation-duration: {item.ttl}ms" aria-hidden="true"></span>{/if}
    </div>
  {/each}
</div>

<style>
  .toast-host {
    position: fixed;
    right: var(--space-4);
    bottom: var(--space-4);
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
  }
  .txt {
    flex: 1;
    min-width: 0;
  }
  .txt a {
    margin-left: var(--space-1);
    white-space: nowrap;
  }
  .x {
    background: none;
    border: none;
    font-size: var(--text-md);
    line-height: 1;
    cursor: pointer;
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

  /* Design V2: same card as the reminder toast (ring + pop shadow, no hairline frame), the
     kind carried by a tinted icon tile and the progress line, never by colour alone. */
  :global(:root) .toast-host {
    max-width: min(380px, calc(100vw - 2 * var(--space-4)));
  }
  :global(:root) .toast {
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-3) calc(var(--space-3) + 2px);
    background: var(--bg-surface);
    border: none;
    border-radius: var(--radius-lg);
    box-shadow: var(--ring-surface), var(--shadow-pop);
    font-size: var(--text-13);
    color: var(--text-primary);
  }
  :global(:root) .ico {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    background: var(--channel-1-bg);
    color: var(--channel-1);
  }
  :global(:root) .toast.ok .ico {
    background: var(--up-bg);
    color: var(--up);
  }
  :global(:root) .toast.warn .ico {
    background: var(--warn-bg);
    color: var(--warn);
  }
  :global(:root) .toast.err .ico {
    background: var(--down-bg);
    color: var(--down);
  }
  :global(:root) .txt a {
    color: var(--text-link);
  }
  :global(:root) .x {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border-radius: var(--radius-md);
    color: var(--text-muted);
  }
  :global(:root) .x:hover {
    color: var(--text-primary);
    background: var(--bg-subtle);
  }
  :global(:root) .progress {
    background: var(--channel-1);
  }
  :global(:root) .toast.ok .progress {
    background: var(--up);
  }
  :global(:root) .toast.warn .progress {
    background: var(--channel-2);
  }
  :global(:root) .toast.err .progress {
    background: var(--down);
  }
</style>
