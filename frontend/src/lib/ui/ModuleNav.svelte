<script>
  // The module's fixed top menu. Both pages open with it, so switching between the day
  // board and the template library is one click from anywhere in the module and the
  // current page is always legible.
  //
  // Links, not tabs: each page is a real route with its own URL, so it is bookmarkable
  // and the back button behaves. The `.tabs` look is borrowed for familiarity only.
  import { page } from '$app/state';
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';

  // props: links ([{ href, icon, key }]), label (aria-label i18n key)
  let { links = [], label = 'routines.nav.label' } = $props();

  // Exact match only: a module root must not light up while a sub-page is open.
  const current = $derived(page.url.pathname.replace(/\/$/, '') || links[0]?.href);
</script>

<nav class="modnav" aria-label={$t(label)}>
  {#each links as l (l.href)}
    <a href={l.href} class:active={current === l.href} aria-current={current === l.href ? 'page' : undefined}>
      <Icon name={l.icon} size={14} />
      {$t(l.key)}
    </a>
  {/each}
</nav>

<style>
  .modnav {
    align-items: center;
  }

  a {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    color: var(--muted);
    font-size: var(--text-base);
    text-decoration: none;
    /* The underline is the selected state, so it has to exist unpainted on every tab —
       otherwise the row shifts by a pixel when one becomes active. */
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
  }
  a:hover {
    color: var(--text);
  }
  a.active {
    color: var(--text);
    font-weight: var(--fw-medium);
    border-bottom-color: var(--accent);
  }
  a:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: var(--radius);
  }
  /* Design V2: the toolbar segmented control (white track, dark "on" part). */
  :global(:root) .modnav {
    display: inline-flex;
    align-self: flex-start;
    gap: 0;
    padding: 3px;
    border-bottom: none;
    border-radius: 11px;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    margin-bottom: var(--space-3);
  }
  :global(:root) .modnav a {
    height: 28px;
    padding: 0 var(--space-3);
    margin: 0;
    border: none;
    border-radius: 8px;
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  :global(:root) .modnav a :global(svg) {
    display: none;
  }
  :global(:root) .modnav a:hover {
    background: var(--bg-subtle);
    color: var(--text-primary);
  }
  :global(:root) .modnav a.active {
    background: var(--bg-active);
    color: var(--text-on-active);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .modnav a:focus-visible {
    outline: none;
    transform: scale(var(--focus-scale-btn));
  }
  /* Phone: the tabs wrap into equal cells across the full width. Prefixed with :root like
     the V2 rules above, or their inline-flex wins and every tab shrinks to a letter column. */
  @media (max-width: 767px) {
    :global(:root) .modnav {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(min(100%, 88px), 1fr));
      align-self: stretch;
      gap: 2px;
    }
    :global(:root) .modnav a {
      min-width: 0;
      height: auto;
      min-height: 44px;
      justify-content: center;
      padding: var(--space-1) var(--space-2);
      text-align: center;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    a :global(svg) { flex: none; }
  }
</style>
