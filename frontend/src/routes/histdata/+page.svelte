<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Historical Data module — two tabs: Download (form + live job progress) and Datasets
  // (management). Provider accounts are not a tab here: they belong to the shared data
  // broker, one click away in the header (same modal from every data module). Jobs poll
  // while the Download tab is open so progress bars move.
  import { onDestroy } from 'svelte';
  import { histdataApi } from '$lib/modules/histdata/api.js';
  import DownloadForm from '$lib/modules/histdata/DownloadForm.svelte';
  import JobList from '$lib/modules/histdata/JobList.svelte';
  import DatasetManager from '$lib/modules/histdata/DatasetManager.svelte';
  import ConnectorsModal from '$lib/connectors/ConnectorsModal.svelte';
  import { connectorsApi } from '$lib/connectors/api.js';
  import { t } from '$lib/i18n';
  import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import '$lib/modules/histdata/histdata-v2.css';

  // Active tab persists across refresh (a user preference), like the journal/findb pages.
  const PREFS_KEY = 'otw.histdata.prefs.v1';
  const TABS = ['download', 'datasets'];
  // The JSON last read from or written to the preference: the save effect skips it, so
  // restoring it is never echoed back as a write.
  let stored = '';

  let tab = $state('download');
  function applyTab(p) {
    if (TABS.includes(p?.tab)) tab = p.tab;
    stored = JSON.stringify({ tab });
  }
  applyTab(getPref(PREFS_KEY, {}));
  // The stored tab may arrive from the server after the page opened.
  $effect(() => onPref(PREFS_KEY, applyTab));
  $effect(() => {
    const snap = { tab };
    const json = JSON.stringify(snap);
    if (json === stored) return;
    stored = json;
    setPref(PREFS_KEY, snap);
  });

  let connectors = $state([]);
  let brokerOpen = $state(false);
  let jobs = $state([]);
  let datasets = $state([]);
  let error = $state('');

  async function loadConnectors() {
    connectors = await connectorsApi.list('histdata');
  }
  async function loadJobs() {
    jobs = await histdataApi.jobs();
  }
  async function loadDatasets() {
    datasets = await histdataApi.datasets();
  }

  $effect(() => {
    loadConnectors().catch((e) => (error = e.message));
    loadJobs().catch(() => {});
    loadDatasets().catch(() => {});
  });

  // Poll jobs while any are active (and the download tab is visible). Connectors ride
  // along so the quota usage pies advance while the worker downloads. A queue where the
  // only live jobs are parked (waiting out a quota or a rate limit) moves on the scale of
  // minutes, so it polls slowly — the countdown itself ticks client-side.
  const WORKING = new Set(['queued', 'running', 'cancelling']);
  let timer;
  $effect(() => {
    clearInterval(timer);
    const working = jobs.some((j) => WORKING.has(j.status));
    const parked = jobs.some((j) => j.status === 'waiting');
    if (tab === 'download' && (working || parked)) {
      timer = setInterval(
        () => {
          loadJobs().catch(() => {});
          loadConnectors().catch(() => {});
        },
        working ? 1500 : 15000
      );
    }
    return () => clearInterval(timer);
  });
  onDestroy(() => clearInterval(timer));

  async function onQueued() {
    await loadJobs();
    await loadDatasets();
  }
</script>

<div class="page histdata-module">
  <header>
    <h1>{$t('histdata.page.title')}</h1>
    <!-- The views as the segmented control (icon, datasets count), Connectors at the right. -->
    <div class="tabs seg" role="tablist" aria-label={$t('histdata.page.title')}>
      <button role="tab" aria-selected={tab === 'download'} onclick={() => (tab = 'download')}>
        <Icon name="download" size={13} />{$t('histdata.page.tabDownload')}
      </button>
      <button role="tab" aria-selected={tab === 'datasets'} onclick={() => (tab = 'datasets')}>
        <Icon name="layers" size={13} />{$t('histdata.page.tabDatasets')}<span class="tab-count">{datasets.length}</span>
      </button>
    </div>
    <button class="broker" onclick={() => (brokerOpen = true)} title={$t('connectors.manageTitle')}>
      <Icon name="plug" size={14} /> {$t('connectors.manage')}
    </button>
  </header>

  <ErrorText error={error} copyable />

  <div class="content">
    {#if tab === 'download'}
      <!-- The dark download band (icon tile, title, dark fields, mint Download). -->
      <section class="card dlband">
        <div class="band-head">
          <span class="band-tile" aria-hidden="true"><Icon name="download" size={16} /></span>
          <h2>{$t('histdata.page.newDownload')}</h2>
        </div>
        <DownloadForm {connectors} onqueued={onQueued} onconfigure={() => (brokerOpen = true)} />
      </section>
      <section class="card jobs-card">
        <h2>{$t('histdata.page.jobs')}</h2>
        <JobList {jobs} onchanged={onQueued} />
      </section>
    {:else}
      <section class="card ds-card">
        <div class="card-head">
          <h2>{$t('histdata.page.storedDatasets')}</h2>
          <button class="reload" onclick={() => loadDatasets().catch((e) => (error = e.message))}>
            <Icon name="refresh-cw" size={13} /> {$t('histdata.page.reload')}
          </button>
        </div>
        <DatasetManager {datasets} onchanged={onQueued} />
      </section>
    {/if}
  </div>
</div>

<ConnectorsModal bind:open={brokerOpen} module="histdata" onchanged={loadConnectors} />

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: var(--space-6);
    gap: var(--space-4);
    overflow-y: auto;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-6);
  }
  h1 {
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
  }
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    font-size: var(--text-md);
    font-weight: var(--fw-medium);
  }
  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .reload {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-1) var(--space-3);
    color: var(--text);
    font-size: var(--text-base);
    cursor: pointer;
  }
  @media (max-width: 767px) {
    .page { padding: var(--space-4); }
    header { flex-wrap: wrap; gap: var(--space-2); }
  }
</style>
