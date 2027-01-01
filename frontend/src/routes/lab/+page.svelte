<script>
  // Lab: the study list. Folders on the left; search, status and tag filters over the list;
  // last activity first. Each study opens on its own page.
  import Shell from '$lib/modules/lab/Shell.svelte';
  import FolderTree from '$lib/modules/lab/FolderTree.svelte';
  import StudyModal from '$lib/modules/lab/StudyModal.svelte';
  import NewStudyModal from '$lib/modules/lab/NewStudyModal.svelte';
  import DeleteStudyModal from '$lib/modules/lab/DeleteStudyModal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { labApi } from '$lib/modules/lab/api.js';
  import { sortStudies, folderOptions, agentBadge } from '$lib/modules/lab/logic.js';
  import { labDemo } from '$lib/modules/lab/demo.svelte.js';
  import { ago } from '$lib/format.js';
  import { t } from '$lib/i18n';

  let folders = $state([]);
  let tags = $state([]);
  let studies = $state([]);
  let loading = $state(true);
  let error = $state('');

  let folderId = $state(null);
  let status = $state('active');
  let tag = $state('');
  let q = $state('');
  let qDebounced = $state('');

  let editOpen = $state(false);
  let editStudy = $state(null); // null = create
  let newOpen = $state(false); // the template cards of "New study"
  let moving = $state(null); // { study, folder }
  let deleting = $state(null);

  const statusTabs = $derived(['active', 'archived', 'all'].map((id) => ({ id, label: $t(`lab.status.${id}`) })));
  const tagOpts = $derived([{ value: '', label: $t('lab.list.allTags') }, ...tags.map((x) => ({ value: x, label: x }))]);
  const folderName = $derived(new Map(folders.map((f) => [f.id, f.name])));
  const moveOpts = $derived([
    { value: '', label: $t('lab.folders.none') },
    ...folderOptions(folders).map((f) => ({ value: String(f.id), label: `${'\u00a0\u00a0\u00a0'.repeat(f.depth)}${f.name}` }))
  ]);

  $effect(() => {
    const v = q;
    const timer = setTimeout(() => (qDebounced = v.trim()), 250);
    return () => clearTimeout(timer);
  });

  async function loadSide() {
    try {
      [folders, tags] = await Promise.all([labApi.folders(), labApi.tags()]);
    } catch (e) {
      error = e.message;
    }
  }

  async function loadStudies() {
    try {
      const rows = await labApi.studies({ status, folder_id: folderId, tag, q: qDebounced });
      studies = sortStudies(rows);
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    loadSide();
  });
  $effect(() => {
    // Re-read whenever a filter changes.
    void [status, folderId, tag, qDebounced];
    loadStudies();
  });

  function reload() {
    loadSide();
    loadStudies();
  }

  async function act(fn) {
    try {
      await fn();
      error = '';
      reload();
    } catch (e) {
      error = e.message;
    }
  }

  function edit(s) {
    editStudy = s;
    editOpen = true;
  }

  const setStatus = (s, value) => act(() => labApi.saveStudy(s.id, { status: value }));
  const duplicate = (s) => act(() => labApi.duplicateStudy(s.id));

  async function saveMove() {
    const m = moving;
    const target = m.folder === '' ? null : (folders.find((f) => String(f.id) === m.folder)?.id ?? null);
    moving = null;
    await act(() => labApi.saveStudy(m.study.id, { folder_id: target }));
  }
</script>

<Shell title={$t('lab.title')} subtitle={loading ? '' : studies.length === 1 ? $t('lab.list.subtitleOne') : $t('lab.list.subtitle', { n: studies.length })}>
  {#snippet actions()}
    {#if !labDemo.on}
      <Button variant="primary" icon="plus" onclick={() => (newOpen = true)}>{$t('lab.study.new')}</Button>
    {/if}
  {/snippet}

  <div class="layout">
    <aside class="lab-card side">
      <FolderTree {folders} bind:selected={folderId} onchanged={reload} readonly={labDemo.on} />
    </aside>

    <section class="main">
      <div class="lab-card lab-bar">
        <input class="lab-search" type="search" bind:value={q} placeholder={$t('lab.list.search')} aria-label={$t('lab.list.search')} />
        <Tabs tabs={statusTabs} bind:value={status} ariaLabel={$t('lab.list.status')} variant="seg" />
        <div class="tagsel"><Select options={tagOpts} bind:value={tag} placeholder={$t('lab.list.allTags')} /></div>
      </div>

      <ErrorText {error} />

      {#if loading}
        <Skeleton height="10rem" />
      {:else if !studies.length}
        <EmptyState icon="flask" title={$t('lab.list.emptyTitle')} description={$t('lab.list.emptyBody')}>
          {#snippet action()}
            {#if !labDemo.on}
              <Button variant="primary" icon="plus" onclick={() => (newOpen = true)}>{$t('lab.study.new')}</Button>
            {/if}
          {/snippet}
        </EmptyState>
      {:else}
        <ul class="lab-card lab-list list">
          {#each studies as s (s.id)}
            {@const badge = agentBadge(s.agent_status)}
            <li class:archived={s.status === 'archived'}>
              <a class="open" href="/lab/study/{s.id}">
                <span class="top">
                  <span class="title">{s.title}</span>
                  <span class="lab-chip">{s.code}</span>
                  {#if s.status === 'archived'}<span class="lab-chip warn">{$t('lab.status.archivedOne')}</span>{/if}
                  {#if badge}<Badge tone={badge.tone} icon="bot">{$t(badge.key)}</Badge>{/if}
                </span>
                {#if s.question}<span class="q">{s.question}</span>{/if}
                <span class="meta">
                  {#if s.folder_id != null && folderName.get(s.folder_id)}
                    <span class="lab-muted"><Icon name="folder" size={12} /> {folderName.get(s.folder_id)}</span>
                  {/if}
                  {#each s.tags ?? [] as tg (tg)}<span class="lab-chip">{tg}</span>{/each}
                  <span class="lab-muted when" title={s.updated_at}>{$ago(s.updated_at)}</span>
                </span>
              </a>
              {#if !labDemo.on}<span class="tools">
                <button class="lab-ico" title={$t('lab.study.edit')} aria-label={$t('lab.study.edit')} onclick={() => edit(s)}><Icon name="pencil" size={14} /></button>
                <button class="lab-ico" title={$t('lab.study.move')} aria-label={$t('lab.study.move')} onclick={() => (moving = { study: s, folder: String(s.folder_id ?? '') })}><Icon name="folder" size={14} /></button>
                <button class="lab-ico" title={$t('lab.study.duplicate')} aria-label={$t('lab.study.duplicate')} onclick={() => duplicate(s)}><Icon name="copy-plus" size={14} /></button>
                {#if s.status === 'archived'}
                  <button class="lab-ico" title={$t('lab.study.unarchive')} aria-label={$t('lab.study.unarchive')} onclick={() => setStatus(s, 'active')}><Icon name="rotate-ccw" size={14} /></button>
                {:else}
                  <button class="lab-ico" title={$t('lab.study.archive')} aria-label={$t('lab.study.archive')} onclick={() => setStatus(s, 'archived')}><Icon name="inbox" size={14} /></button>
                {/if}
                <button class="lab-ico del" title={$t('common.delete')} aria-label={$t('common.delete')} onclick={() => (deleting = s)}><Icon name="trash" size={14} /></button>
              </span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>

  <StudyModal bind:open={editOpen} study={editStudy} {folders} {tags} {folderId} onsaved={reload} />
  <NewStudyModal bind:open={newOpen} folderId={folders.some((f) => f.id === folderId) ? folderId : null} onblank={() => edit(null)} />

  <Modal open={!!moving} title={$t('lab.study.move')} onclose={() => (moving = null)}>
    {#if moving}
      <Select label={$t('lab.study.folder')} options={moveOpts} bind:value={moving.folder} float />
    {/if}
    {#snippet footer()}
      <Button onclick={() => (moving = null)}>{$t('common.cancel')}</Button>
      <Button variant="primary" onclick={saveMove}>{$t('lab.study.move')}</Button>
    {/snippet}
  </Modal>

  <DeleteStudyModal
    study={deleting}
    oncancel={() => (deleting = null)}
    ondone={() => {
      deleting = null;
      reload();
    }}
  />
</Shell>

<style>
  .layout {
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr);
    gap: var(--space-3);
    align-items: start;
  }
  .main {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  .tagsel {
    min-width: 160px;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  .list li:last-child {
    box-shadow: none;
  }
  .list li:hover {
    background: var(--bg-subtle);
  }
  .list li.archived .title {
    color: var(--text-muted);
  }
  .open {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: inherit;
    text-decoration: none;
    border-radius: var(--radius-sm);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .open:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .top,
  .meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .title {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  .q {
    color: var(--text-secondary);
    font-size: var(--text-13);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta .lab-muted {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .when {
    margin-left: auto;
  }
  .tools {
    display: inline-flex;
    gap: var(--space-1);
    flex: none;
  }
  @media (max-width: 900px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
    }
    .list li {
      flex-wrap: wrap;
    }
  }
</style>
