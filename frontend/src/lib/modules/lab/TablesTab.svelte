<script>
  // Tables: the Editor databases in the study's Editor folder. One source, no copy: a table
  // opens here in the Editor's own database view, and in the Editor at the same document.
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Database from '$lib/modules/editor/Database.svelte';
  import { docsApi } from '$lib/modules/editor/api.js';
  import '$lib/modules/editor/editor-v2.css';
  import { labApi } from './api.js';
  import { ago } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: study, readonly, initialId (a table to open on)
  let { study, readonly = false, initialId = null } = $props();

  let tables = $state([]);
  let loading = $state(true);
  let error = $state('');
  let creating = $state(false);
  let openId = $state(null);
  let doc = $state(null); // the open table's Editor document (its saved view config)

  async function reload() {
    try {
      tables = await labApi.tables(study.id);
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void study.id;
    reload();
  });

  // A table asked for from elsewhere (graph, report, code result) opens.
  $effect(() => {
    if (initialId) openId = initialId;
  });

  $effect(() => {
    const id = openId;
    doc = null;
    if (id === null) return;
    docsApi
      .get(id)
      .then((d) => {
        if (id === openId) doc = d;
      })
      .catch((e) => (error = e.message));
  });

  async function create(values) {
    const title = (values.title ?? '').trim();
    if (!title) return;
    try {
      const tb = await labApi.createTable(study.id, title);
      await reload();
      openId = tb.id;
    } catch (e) {
      error = e.message;
    }
  }

  // The view (table, kanban, gallery) is saved on the Editor document, as the Editor does.
  async function saveConfig(content) {
    doc = { ...doc, content };
    try {
      await docsApi.update(doc.id, { content });
    } catch (e) {
      error = e.message;
    }
  }
</script>

<div class="wrap">
  <div class="lab-card lab-bar">
    {#if !readonly}
      <Button variant="primary" icon="plus" onclick={() => (creating = true)}>{$t('lab.tables.new')}</Button>
    {/if}
    <span class="lab-muted">{$t('lab.tables.hint')}</span>
  </div>
  <ErrorText {error} />

  {#if loading}
    <Skeleton height="6rem" />
  {:else if !tables.length}
    <EmptyState icon="database" title={$t('lab.tables.emptyTitle')} description={$t('lab.tables.emptyBody')} />
  {:else}
    <ul class="lab-card lab-list list">
      {#each tables as tb (tb.id)}
        <li class:active={tb.id === openId}>
          <button type="button" class="row" onclick={() => (openId = openId === tb.id ? null : tb.id)} aria-expanded={tb.id === openId}>
            <Icon name="database" size={14} />
            <span class="name">{tb.title}</span>
            <span class="lab-muted">{$ago(tb.updated_at)}</span>
          </button>
          <a class="lab-ico" href="/editor?doc={tb.id}" title={$t('lab.tables.openEditor')} aria-label={$t('lab.tables.openEditor')}><Icon name="external-link" size={14} /></a>
        </li>
      {/each}
    </ul>
  {/if}

  {#if openId !== null}
    <section class="lab-card db">
      {#if doc}
        <div class="editor-module lab-embed">
          {#key doc.id}
            <Database docId={doc.id} content={doc.content} onConfigChange={saveConfig} />
          {/key}
        </div>
      {:else}
        <Skeleton height="8rem" />
      {/if}
    </section>
  {/if}
</div>

<PromptModal
  bind:open={creating}
  title={$t('lab.tables.new')}
  fields={[{ key: 'title', label: $t('lab.tables.title'), required: true }]}
  confirmLabel={$t('common.save')}
  onconfirm={create}
/>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .list li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    border-radius: var(--radius-sm);
  }
  .list li.active {
    background: var(--bg-selected);
    box-shadow: inset 3px 0 0 var(--otw-teal);
  }
  .row {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .row:hover {
    background: var(--bg-subtle);
  }
  .row:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .db {
    overflow-x: auto;
  }
</style>
