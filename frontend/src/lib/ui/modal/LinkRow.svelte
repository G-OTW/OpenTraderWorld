<script>
  import Icon from '../Icon.svelte';

  // A navigation inside a dialog (MODALS.md §4), e.g. "Link a portfolio or a broker
  // account": a sunken 44px row, icon + label + chevron. A link with `href`, else a button.
  let { icon = 'link', label = '', href = '', external = false, onclick, children } = $props();
</script>

{#if href}
  <a class="m-link" {href} target={external ? '_blank' : undefined} rel={external ? 'noopener noreferrer' : undefined} {onclick}>
    <Icon name={icon} size={15} /><span>{#if children}{@render children()}{:else}{label}{/if}</span><Icon name={external ? 'external-link' : 'chevron-right'} size={14} />
  </a>
{:else}
  <button type="button" class="m-link" {onclick}>
    <Icon name={icon} size={15} /><span>{#if children}{@render children()}{:else}{label}{/if}</span><Icon name="chevron-right" size={14} />
  </button>
{/if}

<style>
  .m-link {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 44px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken, var(--surface-2));
    color: var(--text-primary, var(--text));
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    text-decoration: none;
    cursor: pointer;
  }
  .m-link > :global(svg:first-child) {
    color: var(--text-link, var(--accent));
  }
  .m-link > span {
    flex: 1;
    min-width: 0;
  }
  .m-link > :global(svg:last-child) {
    color: var(--text-muted, var(--dim));
  }
  .m-link:hover {
    background: color-mix(in srgb, var(--bg-sunken, var(--surface-2)) 70%, var(--bg-kbd, var(--border)));
  }
</style>
