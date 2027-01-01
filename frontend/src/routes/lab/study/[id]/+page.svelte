<script>
  // One study, in tabs: Overview, Universe, Actions, Tables, Pieces and links, Agent, Graph,
  // Report. An archived study reads only: nothing runs, nothing is attached or created until it
  // is unarchived; the public demo reads only too. `?tab=` names the tab to open on.
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import Shell from '$lib/modules/lab/Shell.svelte';
  import OverviewTab from '$lib/modules/lab/OverviewTab.svelte';
  import UniverseTab from '$lib/modules/lab/UniverseTab.svelte';
  import ActionsTab from '$lib/modules/lab/ActionsTab.svelte';
  import TablesTab from '$lib/modules/lab/TablesTab.svelte';
  import PiecesTab from '$lib/modules/lab/PiecesTab.svelte';
  import AgentTab from '$lib/modules/lab/AgentTab.svelte';
  import GraphTab from '$lib/modules/lab/GraphTab.svelte';
  import ReportTab from '$lib/modules/lab/ReportTab.svelte';
  import RunModal from '$lib/modules/lab/RunModal.svelte';
  import ComparisonModal from '$lib/modules/lab/ComparisonModal.svelte';
  import StudyModal from '$lib/modules/lab/StudyModal.svelte';
  import DeleteStudyModal from '$lib/modules/lab/DeleteStudyModal.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { labApi } from '$lib/modules/lab/api.js';
  import { labDemo } from '$lib/modules/lab/demo.svelte.js';
  import { studyDatasets } from '$lib/modules/lab/logic.js';
  import { studyStart } from '$lib/modules/lab/start.js';
  import { t } from '$lib/i18n';

  const TABS = ['overview', 'universe', 'actions', 'tables', 'pieces', 'agent', 'graph', 'report'];
  const id = $derived(page.params.id);
  const asked = page.url.searchParams.get('tab');

  let tab = $state(TABS.includes(asked) ? asked : 'overview');
  let study = $state(null);
  let universes = $state([]);
  let catalog = $state([]); // the action catalog
  let runs = $state([]);
  let folders = $state([]);
  let tags = $state([]);
  let templates = $state([]);
  let loading = $state(true);
  let error = $state('');

  let editOpen = $state(false);
  let deleting = $state(null);
  let runId = $state(null);
  let agentRunId = $state(null); // the agent run the Agent tab opens on
  let tableId = $state(null); // the table the Tables tab opens on
  let groupId = $state(null); // the batch whose comparison is open
  let request = $state(null); // a run the Actions tab opens prefilled (from a result's rows)
  let seq = 0;

  function openAgent(id) {
    agentRunId = id;
    tab = 'agent';
  }

  function openTable(id) {
    tableId = id;
    tab = 'tables';
  }

  // An agent run opens in the Agent tab, any other run in the run modal.
  function openRun(id) {
    if (runs.find((r) => r.id === id)?.action_id === 'agent') {
      agentRunId = id;
      tab = 'agent';
    } else runId = id;
  }

  const archived = $derived(study?.status === 'archived');
  const readonly = $derived(archived || labDemo.on);
  const tabs = $derived(TABS.map((x) => ({ id: x, label: $t(`lab.tab.${x}`), count: x === 'actions' ? runs.length : undefined })));
  const datasets = $derived(study ? studyDatasets(universes, study.universe_ids ?? []) : []);
  const datasetMap = $derived(new Map(datasets.map((d) => [d.dataset_id, d])));
  const folderName = $derived(folders.find((f) => f.id === study?.folder_id)?.name ?? '');
  // A study made from a template: its suggested actions pinned, its inputs and agent goal.
  const template = $derived(templates.find((x) => x.id === study?.template_id) ?? null);
  const start = $derived(study ? studyStart(study.id) : null);
  const pinned = $derived(template?.suggested_actions ?? []);
  const prefill = $derived(start?.prefill ?? {});
  const startGoal = $derived(start?.goal || (template ? (study?.question ?? '') : ''));

  async function load(studyId) {
    loading = true;
    try {
      const [s, u, a, r, f, tg, tp] = await Promise.all([
        labApi.study(studyId),
        labApi.universes(),
        labApi.actions(),
        labApi.runs(studyId),
        labApi.folders(),
        labApi.tags(),
        labApi.templates().catch(() => [])
      ]);
      if (studyId !== id) return;
      study = s;
      universes = u;
      catalog = a;
      runs = r;
      folders = f;
      tags = tg;
      templates = Array.isArray(tp) ? tp : [];
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  // A study deleted here is gone: nothing reads it again on the way out.
  let deleted = false;
  $effect(() => {
    if (id && !deleted) load(id);
  });

  function onDeleted() {
    deleted = true;
    deleting = null;
    study = null;
    goto('/lab');
  }

  async function reloadRuns() {
    try {
      runs = await labApi.runs(study.id);
    } catch (e) {
      error = e.message;
    }
  }

  // The study and the library again: a universe was made or attached by the server.
  async function reloadStudy() {
    try {
      const [s, u] = await Promise.all([labApi.study(study.id), labApi.universes()]);
      study = s;
      universes = u;
    } catch (e) {
      error = e.message;
    }
  }

  // A result's picked rows open a run of another action, prefilled, in the Actions tab.
  function follow(r) {
    runId = null;
    request = { ...r, seq: ++seq };
    tab = 'actions';
  }

  async function act(fn) {
    try {
      await fn();
      error = '';
    } catch (e) {
      error = e.message;
    }
  }

  const setStatus = (status) => act(async () => (study = await labApi.saveStudy(study.id, { status })));
  const duplicate = () =>
    act(async () => {
      const copy = await labApi.duplicateStudy(study.id);
      goto(`/lab/study/${copy.id}`);
    });
</script>

<Shell title={study?.title ?? $t('lab.title')}>
  {#snippet actions()}
    {#if study && !labDemo.on}
      <Button size="sm" icon="pencil" disabled={readonly} onclick={() => (editOpen = true)}>{$t('common.edit')}</Button>
      <Button size="sm" icon="copy-plus" onclick={duplicate}>{$t('lab.study.duplicate')}</Button>
      {#if archived}
        <Button size="sm" icon="rotate-ccw" onclick={() => setStatus('active')}>{$t('lab.study.unarchive')}</Button>
      {:else}
        <Button size="sm" icon="inbox" onclick={() => setStatus('archived')}>{$t('lab.study.archive')}</Button>
      {/if}
      <Button size="sm" variant="danger" icon="trash" onclick={() => (deleting = study)}>{$t('common.delete')}</Button>
    {/if}
  {/snippet}
  {#snippet header()}
    {#if study}
      <div class="meta">
        <a class="back" href="/lab"><Icon name="arrow-left" size={13} />{$t('lab.nav.studies')}</a>
        <span class="lab-chip">{study.code}</span>
        {#if folderName}<span class="lab-muted"><Icon name="folder" size={12} /> {folderName}</span>{/if}
        {#if archived}<span class="lab-chip warn">{$t('lab.status.archivedOne')}</span>{/if}
      </div>
      <div class="tabsrow">
        <Tabs {tabs} bind:value={tab} ariaLabel={study.title} variant="seg" />
      </div>
    {/if}
  {/snippet}

  <ErrorText {error} />

  {#if loading && !study}
    <Skeleton height="12rem" />
  {:else if study}
    {#if archived}
      <p class="ro"><Icon name="lock" size={14} />{$t('lab.study.readonly')}</p>
    {/if}
    <div class="panel" role="tabpanel" id="panel-{tab}" aria-labelledby="tab-{tab}">
    {#if tab === 'overview'}
      <OverviewTab {study} {universes} {runs} actions={catalog} {template} ongo={(x) => (tab = x)} onopen={openRun} onopengroup={(g) => (groupId = g)} />
    {:else if tab === 'universe'}
      <UniverseTab {study} {universes} {readonly} onchanged={(s) => (study = s)} onreload={reloadStudy} />
    {:else if tab === 'actions'}
      <ActionsTab
        {study}
        actions={catalog}
        {datasets}
        {universes}
        {runs}
        {readonly}
        {pinned}
        {prefill}
        {request}
        onstudychanged={reloadStudy}
        onran={reloadRuns}
        onopen={openRun}
        onopentable={openTable}
        onopengroup={(g) => (groupId = g)}
      />
    {:else if tab === 'tables'}
      <TablesTab {study} {readonly} initialId={tableId} />
    {:else if tab === 'pieces'}
      <PiecesTab {study} {readonly} />
    {:else if tab === 'graph'}
      <GraphTab {study} onopenrun={openRun} onagent={openAgent} onopentable={openTable} ongo={(x) => (tab = x)} />
    {:else if tab === 'report'}
      <ReportTab
        {study}
        {runs}
        actions={catalog}
        {readonly}
        onopenrun={openRun}
        onopentable={openTable}
        onopengroup={(g) => (groupId = g)}
        onagent={openAgent}
        onrunschanged={reloadRuns}
      />
    {:else}
      <AgentTab
        {study}
        {readonly}
        actions={catalog}
        initialRunId={agentRunId}
        initialGoal={startGoal}
        onopenrun={(r) => (runId = r)}
        ongo={(x) => (tab = x)}
        onrunschanged={reloadRuns}
      />
    {/if}
    </div>

    <RunModal
      {runId}
      actions={catalog}
      datasets={datasetMap}
      {readonly}
      onclose={() => (runId = null)}
      onopentable={(tid) => {
        runId = null;
        openTable(tid);
      }}
      ondeleted={() => {
        runId = null;
        reloadRuns();
      }}
      ongroup={(g) => {
        runId = null;
        groupId = g;
      }}
      onfollow={readonly ? null : follow}
      onuniverse={reloadStudy}
      onrerun={(r) => {
        runId = r.id;
        reloadRuns();
      }}
    />
    <ComparisonModal
      {groupId}
      {study}
      actions={catalog}
      {readonly}
      onclose={() => (groupId = null)}
      onopenrun={(r) => {
        groupId = null;
        openRun(r);
      }}
      onopentable={(tid) => {
        groupId = null;
        openTable(tid);
      }}
    />
    <StudyModal bind:open={editOpen} {study} {folders} {tags} onsaved={(s) => (study = s)} />
    <DeleteStudyModal study={deleting} oncancel={() => (deleting = null)} ondone={onDeleted} />
  {/if}
</Shell>

<style>
  .meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  .meta .lab-muted {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-link);
    font-size: var(--text-12);
    text-decoration: none;
  }
  .back:hover {
    text-decoration: underline;
  }
  .tabsrow {
    margin-top: var(--space-3);
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  .ro {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
</style>
