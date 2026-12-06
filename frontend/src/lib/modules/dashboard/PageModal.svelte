<script>
  // Create or edit a dashboard page: name (the title), description (the subtitle), tag
  // (the switcher chip label) and which modules to place on it. For an existing page the
  // module multi-select reflects what's currently on the page; toggling off removes the
  // tile, toggling on appends one. New pages start from the chosen module set.
  import Modal from '$lib/ui/Modal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';
  import { visibleModules } from '$lib/modules/registry';
  import { installedIds } from '$lib/modules/installed.js';

  let {
    open = $bindable(false),
    page = null, // existing page to edit, or null to create
    placedIds = [], // moduleIds currently on the page (edit mode)
    onsave = () => {},
    ondelete = null // shown only when editing and >1 page exists
  } = $props();

  const installed = $derived(visibleModules($installedIds).filter((m) => !m.home));

  let name = $state('');
  let description = $state('');
  let tag = $state('');
  let selected = $state(new Set());

  // Re-seed the form whenever the modal opens (for the given page or a fresh create).
  $effect(() => {
    if (!open) return;
    name = page?.name ?? '';
    description = page?.description ?? '';
    tag = page?.tag ?? '';
    selected = new Set(placedIds);
  });

  function toggle(id) {
    const next = new Set(selected);
    next.has(id) ? next.delete(id) : next.add(id);
    selected = next;
  }

  function submit() {
    if (!name.trim()) return;
    onsave({
      name: name.trim(),
      description: description.trim(),
      tag: tag.trim(),
      moduleIds: [...selected]
    });
    open = false;
  }
</script>

<Modal bind:open size="md" title={page ? $t('dashboard.editPage') : $t('dashboard.newPage')}>
  <div class="form">
    <label>
      <span>{$t('dashboard.pageName')}</span>
      <input bind:value={name} placeholder="My dashboard" />
    </label>
    <label>
      <span>{$t('dashboard.pageDesc')}</span>
      <input bind:value={description} placeholder="A short sentence shown under the title." />
    </label>
    <label>
      <span>{$t('dashboard.pageTag')}</span>
      <input bind:value={tag} maxlength="24" placeholder={name || 'Tag'} />
      <small>{$t('dashboard.pageTagHint')}</small>
    </label>

    <fieldset>
      <legend>{$t('dashboard.pageModules')}</legend>
      <div class="mods">
        {#each installed as m}
          <button
            type="button"
            class="mod"
            class:on={selected.has(m.id)}
            onclick={() => toggle(m.id)}
          >
            <span class="mi"><Icon name={m.icon} size={15} /></span>
            <span class="mn">{m.name}</span>
            <span class="chk">{#if selected.has(m.id)}<Icon name="check" size={13} />{/if}</span>
          </button>
        {/each}
      </div>
    </fieldset>
  </div>

  {#snippet footer()}
    {#if ondelete}
      <button class="danger del" onclick={() => { ondelete(); open = false; }}>
        {$t('dashboard.deletePage')}
      </button>
    {/if}
    <button class="ghost" onclick={() => (open = false)}>Cancel</button>
    <button class="primary" onclick={submit} disabled={!name.trim()}>Save</button>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  label {
    display: flex;
    flex-direction: column;
  }
  fieldset {
    border-radius: 0;
  }
  .mods {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: var(--space-2);
  }
  .mod {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-family: inherit;
    text-align: left;
    border-left: 1.5px solid transparent;
    cursor: pointer;
  }
  .mod.on {
    border-left-color: var(--accent);
  }
  .mod .mn {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .del {
    margin-right: auto;
  }
  .mi {
    display: inline-flex;
    color: var(--muted);
  }
  .mod.on .mi {
    color: var(--text-link);
  }
  .chk {
    display: inline-flex;
    color: var(--text-link);
    width: 14px;
  }

  /* Design V2: labels 12/500 above sunken fields, the module list as one section under a
     hairline with small-caps title (no frame around the grid), rows sunken, the picked ones
     frosted with the check. */
  :global(:root) label {
    gap: 6px;
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) small {
    color: var(--text-muted);
    font-size: 11.5px;
    font-weight: var(--weight-regular);
  }
  :global(:root) fieldset {
    margin: var(--space-1) 0 0;
    padding: var(--space-4) 0 0;
    border: none;
    box-shadow: inset 0 1px 0 var(--border);
  }
  :global(:root) legend {
    float: left;
    width: 100%;
    margin: 0 0 var(--space-3);
    padding: 0;
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  :global(:root) .mods {
    clear: both;
  }
  :global(:root) .mod {
    height: 40px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .mod:hover {
    background: var(--bg-subtle);
  }
  :global(:root) .mod.on {
    background: var(--otw-frost);
    font-weight: var(--weight-medium);
  }
  :global(:root:root[data-theme='dark']) .mod.on {
    background: var(--bg-selected);
  }
  :global(:root) .mod:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  :global(:root) .mod.on .mi,
  :global(:root) .chk {
    color: var(--text-primary);
  }
</style>
