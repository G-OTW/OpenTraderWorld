<script>
  // Study folders as a tree: pick one to filter the list, add a folder (at the root or inside
  // one), rename it, delete it. Deleting a folder moves its studies and sub-folders to its
  // parent; nothing else is deleted.
  import Icon from '$lib/ui/Icon.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { labApi } from './api.js';
  import { folderTree } from './logic.js';
  import { t } from '$lib/i18n';

  // props: folders, selected (bindable folder id, null = every study), onchanged(), readonly
  let { folders = [], selected = $bindable(null), onchanged = () => {}, readonly = false } = $props();

  const tree = $derived(folderTree(folders));
  let naming = $state(null); // { id?, parent_id?, name }
  let deleting = $state(null);
  let error = $state('');

  async function saveName(values) {
    const name = (values.name ?? '').trim();
    if (!name) return;
    try {
      if (naming.id) await labApi.saveFolder(naming.id, { name });
      else await labApi.createFolder(name, naming.parent_id ?? null);
      error = '';
      onchanged();
    } catch (e) {
      error = e.message;
    } finally {
      naming = null;
    }
  }

  async function remove() {
    const f = deleting;
    deleting = null;
    try {
      await labApi.deleteFolder(f.id);
      if (selected === f.id) selected = null;
      error = '';
      onchanged();
    } catch (e) {
      error = e.message;
    }
  }
</script>

{#snippet node(f, depth)}
  <li>
    <div class="row" class:active={selected === f.id} style="--depth:{depth}">
      <button type="button" class="pick" onclick={() => (selected = f.id)} aria-current={selected === f.id ? 'true' : undefined}>
        <Icon name="folder" size={14} />
        <span class="name">{f.name}</span>
      </button>
      {#if !readonly}<span class="tools">
        <button type="button" class="ico" title={$t('lab.folders.newSub')} aria-label={$t('lab.folders.newSub')} onclick={() => (naming = { parent_id: f.id, name: '' })}><Icon name="folder-plus" size={13} /></button>
        <button type="button" class="ico" title={$t('lab.folders.rename')} aria-label={$t('lab.folders.rename')} onclick={() => (naming = { id: f.id, name: f.name })}><Icon name="pencil" size={13} /></button>
        <button type="button" class="ico del" title={$t('lab.folders.delete')} aria-label={$t('lab.folders.delete')} onclick={() => (deleting = f)}><Icon name="trash" size={13} /></button>
      </span>{/if}
    </div>
    {#if f.children.length}
      <ul>
        {#each f.children as c (c.id)}{@render node(c, depth + 1)}{/each}
      </ul>
    {/if}
  </li>
{/snippet}

<nav class="lab-folders" aria-label={$t('lab.folders.title')}>
  <div class="head">
    <span>{$t('lab.folders.title')}</span>
    {#if !readonly}
      <button type="button" class="ico" title={$t('lab.folders.new')} aria-label={$t('lab.folders.new')} onclick={() => (naming = { parent_id: null, name: '' })}><Icon name="folder-plus" size={14} /></button>
    {/if}
  </div>
  <ul>
    <li>
      <div class="row" class:active={selected === null} style="--depth:0">
        <button type="button" class="pick" onclick={() => (selected = null)} aria-current={selected === null ? 'true' : undefined}>
          <Icon name="inbox" size={14} />
          <span class="name">{$t('lab.folders.all')}</span>
        </button>
      </div>
    </li>
    {#each tree as f (f.id)}{@render node(f, 0)}{/each}
  </ul>
  <ErrorText {error} compact />
</nav>

<PromptModal
  open={!!naming}
  title={naming?.id ? $t('lab.folders.rename') : naming?.parent_id ? $t('lab.folders.newSub') : $t('lab.folders.new')}
  fields={[{ key: 'name', label: $t('lab.folders.name'), value: naming?.name ?? '', required: true }]}
  confirmLabel={$t('common.save')}
  onconfirm={saveName}
  oncancel={() => (naming = null)}
/>

<ConfirmModal
  open={!!deleting}
  title={$t('lab.folders.deleteTitle')}
  message={$t('lab.folders.deleteBody', { name: deleting?.name ?? '' })}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={remove}
  oncancel={() => (deleting = null)}
/>

<style>
  .lab-folders {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    display: flex;
    align-items: center;
    padding-left: calc(var(--depth) * var(--space-4));
    border-radius: var(--radius-sm);
  }
  .row:hover {
    background: var(--bg-subtle);
  }
  .row.active {
    background: var(--bg-selected);
    box-shadow: inset 3px 0 0 var(--otw-teal);
  }
  .pick {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2);
    border: none;
    background: none;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .pick:focus-visible,
  .ico:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tools {
    display: none;
    gap: var(--space-1);
  }
  .row:hover .tools,
  .row:focus-within .tools {
    display: inline-flex;
  }
  .ico {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-muted);
    cursor: pointer;
  }
  .ico:hover {
    color: var(--text-link);
  }
  .ico.del:hover {
    color: var(--down);
  }
  @media (hover: none) {
    .tools {
      display: inline-flex;
    }
    .ico {
      width: 44px;
      height: 44px;
    }
  }
</style>
