<script>
  // A study's pieces: files uploaded or dropped here, pages fetched from the web by the
  // server, exports. Each opens in the viewer; deleting one removes its file from the server.
  // Several can be ticked and deleted in one go.
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import PieceViewer from './PieceViewer.svelte';
  import { labApi } from './api.js';
  import { viewerKind } from './logic.js';
  import { fmtBytes, ago } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: study, readonly
  let { study, readonly = false } = $props();

  const KIND_ICON = { image: 'image', pdf: 'file-text', html: 'globe', markdown: 'file-text', csv: 'rows', tsv: 'rows', json: 'code', text: 'file-text', binary: 'download' };

  let pieces = $state([]);
  let loading = $state(true);
  let error = $state('');
  let uploading = $state(0);
  let fetching = $state(false);
  let fetchOpen = $state(false);
  let dragging = $state(false);
  let viewing = $state(null);
  let deleting = $state(null);
  let input = $state(null);

  let selected = $state(new Set());
  let bulkBusy = $state(false);
  let bulkDeleteOpen = $state(false);
  const picked = $derived(pieces.filter((p) => selected.has(p.id)));
  const allPicked = $derived(pieces.length > 0 && picked.length === pieces.length);

  function togglePick(id) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    selected = next;
  }
  const toggleAll = () => (selected = allPicked ? new Set() : new Set(pieces.map((p) => p.id)));
  const clearPicked = () => (selected = new Set());

  async function reload() {
    try {
      pieces = await labApi.pieces(study.id);
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void study.id;
    clearPicked();
    reload();
  });

  // One file after the other: the server caps each one and answers with its sniffed type.
  async function upload(files) {
    const list = [...(files ?? [])];
    if (!list.length || readonly) return;
    uploading = list.length;
    error = '';
    for (const f of list) {
      try {
        await labApi.uploadPiece(study.id, f);
      } catch (e) {
        error = `${f.name}: ${e.message}`;
      }
      uploading--;
    }
    await reload();
  }

  async function fetchUrl(values) {
    const url = (values.url ?? '').trim();
    if (!url) return;
    fetching = true;
    try {
      await labApi.fetchPiece(study.id, url, (values.name ?? '').trim() || null);
      await reload();
    } catch (e) {
      error = e.message;
    } finally {
      fetching = false;
    }
  }

  async function remove() {
    const p = deleting;
    deleting = null;
    try {
      await labApi.deletePiece(p.id);
      if (viewing?.id === p.id) viewing = null;
      await reload();
    } catch (e) {
      error = e.message;
    }
  }

  // One after the other; the first refusal stops, and what is left stays ticked.
  async function removePicked() {
    const ids = picked.map((p) => p.id);
    let done = 0;
    let failed = '';
    bulkBusy = true;
    try {
      for (const id of ids) {
        await labApi.deletePiece(id);
        if (viewing?.id === id) viewing = null;
        done++;
      }
    } catch (e) {
      failed = $t('lab.pieces.bulkFailed', { done, total: ids.length, error: e.message });
    }
    await reload();
    if (failed) error = failed;
    bulkBusy = false;
  }

  function onDragOver(e) {
    if (readonly || !e.dataTransfer?.types?.includes('Files')) return;
    e.preventDefault();
    dragging = true;
  }
  function onDrop(e) {
    if (readonly) return;
    e.preventDefault();
    dragging = false;
    upload(e.dataTransfer?.files);
  }
</script>

<section
  class="lab-card drop"
  class:dragging
  aria-label={$t('lab.pieces.title')}
  ondragover={onDragOver}
  ondragleave={(e) => {
    if (!e.currentTarget.contains(e.relatedTarget)) dragging = false;
  }}
  ondrop={onDrop}
>
  <header>
    <h2>{$t('lab.pieces.title')} <span class="lab-muted lab-num">{pieces.length}</span></h2>
    {#if !readonly}
      <Button size="sm" icon="globe" loading={fetching} onclick={() => (fetchOpen = true)}>{$t('lab.pieces.fetch')}</Button>
      <Button size="sm" variant="primary" icon="upload" loading={uploading > 0} onclick={() => input?.click()}>{$t('lab.pieces.upload')}</Button>
      <input
        bind:this={input}
        class="file"
        type="file"
        multiple
        tabindex="-1"
        aria-hidden="true"
        onchange={(e) => {
          upload(e.currentTarget.files);
          e.currentTarget.value = '';
        }}
      />
    {/if}
  </header>
  <p class="lab-muted">{readonly ? $t('lab.pieces.hintReadonly') : $t('lab.pieces.hint')}</p>
  <ErrorText {error} />

  {#if loading}
    <Skeleton height="4rem" />
  {:else if !pieces.length}
    <EmptyState compact icon="file-text" title={$t('lab.pieces.emptyTitle')} description={$t('lab.pieces.emptyBody')} />
  {:else}
    {#if !readonly}
      <label class="all">
        <input type="checkbox" checked={allPicked} indeterminate={picked.length > 0 && !allPicked} disabled={bulkBusy} onchange={toggleAll} />
        {$t('lab.pieces.selectAll')}
      </label>
    {/if}
    <ul class="list">
      {#each pieces as p (p.id)}
        <li class:picked={selected.has(p.id)}>
          {#if !readonly}
            <input class="pick" type="checkbox" checked={selected.has(p.id)} disabled={bulkBusy} aria-label={p.name} onchange={() => togglePick(p.id)} />
          {/if}
          <button type="button" class="row" onclick={() => (viewing = p)} title={$t('lab.pieces.open')}>
            <Icon name={KIND_ICON[viewerKind(p.mime)]} size={14} />
            <span class="name">{p.name}</span>
            <span class="lab-chip">{$t(`lab.pieces.kind.${p.kind}`)}</span>
            <span class="lab-muted lab-num">{fmtBytes(p.size)}</span>
            <span class="lab-muted when">{$ago(p.created_at)}</span>
          </button>
          {#if !readonly}
            <button type="button" class="lab-ico del" title={$t('lab.pieces.delete')} aria-label={$t('lab.pieces.delete')} disabled={bulkBusy} onclick={() => (deleting = p)}>
              <Icon name="trash" size={14} />
            </button>
          {/if}
        </li>
      {/each}
    </ul>
    {#if picked.length}
      <!-- Below the list and stuck to the bottom of the screen: ticking never moves the rows. -->
      <div class="bulk" role="group" aria-label={$t('common.nSelected', { count: picked.length })}>
        <span class="lab-num" aria-live="polite">{$t('common.nSelected', { count: picked.length })}</span>
        <Button size="sm" variant="danger" icon="trash" loading={bulkBusy} onclick={() => (bulkDeleteOpen = true)}>{$t('common.delete')}</Button>
        <Button size="sm" icon="x" disabled={bulkBusy} onclick={clearPicked}>{$t('common.clearSelection')}</Button>
      </div>
    {/if}
  {/if}
  {#if dragging}<div class="veil" aria-hidden="true"><Icon name="upload" size={20} />{$t('lab.pieces.drop')}</div>{/if}
</section>

<PieceViewer piece={viewing} onclose={() => (viewing = null)} />

<PromptModal
  bind:open={fetchOpen}
  title={$t('lab.pieces.fetchTitle')}
  fields={[
    { key: 'url', label: $t('lab.pieces.url'), placeholder: 'https://', required: true },
    { key: 'name', label: $t('lab.pieces.name') }
  ]}
  confirmLabel={$t('lab.pieces.fetch')}
  onconfirm={fetchUrl}
/>

<ConfirmModal
  open={!!deleting}
  title={$t('lab.pieces.deleteTitle')}
  message={$t('lab.pieces.deleteBody', { name: deleting?.name ?? '' })}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={remove}
  oncancel={() => (deleting = null)}
/>

<ConfirmModal
  bind:open={bulkDeleteOpen}
  title={$t('lab.pieces.bulkDeleteTitle')}
  message={$t('lab.pieces.bulkDeleteBody', { count: picked.length })}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={removePicked}
/>

<style>
  .drop {
    position: relative;
  }
  .file {
    display: none;
  }
  p.lab-muted {
    margin: 0;
  }
  .list {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .list li.picked {
    border-radius: var(--radius-sm);
    background: var(--bg-selected);
  }
  .pick {
    flex: none;
    margin: 0 0 0 var(--space-3);
  }
  .all {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
    font-size: var(--text-12);
    cursor: pointer;
  }
  .all input {
    margin: 0;
  }
  .bulk {
    position: sticky;
    bottom: var(--space-3);
    z-index: 1;
    align-self: flex-start;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    max-width: 100%;
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow-pop);
    font-size: var(--text-13);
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
  .veil {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    border-radius: var(--radius-lg);
    background: var(--bg-selected);
    color: var(--text-link);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    pointer-events: none;
  }
  @media (max-width: 767px) {
    .when {
      display: none;
    }
  }
</style>
