<script>
  // Webhooks module. Inbound endpoints that redirect each received payload to an
  // existing module (RemindMe → notification, Automator → a workflow run, Historical data →
  // bars or ticks pushed into a custom source). Sender-agnostic:
  // anything that can POST a small text/JSON body works. The endpoint URL embeds the
  // credential token, shown exactly once at creation.
  import { onMount } from 'svelte';
  import { webhooksApi } from '$lib/modules/webhooks/api.js';
  import { automatorApi } from '$lib/modules/automator/api.js';
  import { connectorsApi } from '$lib/connectors/api.js';
  import { settingsApi } from '$lib/settings/api.js';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { copyLog } from '$lib/ui/copyLog.js';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Select from '$lib/ui/Select.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import CommandBlock from '$lib/settings/CommandBlock.svelte';
  import ChannelButton from '$lib/notifications/ChannelButton.svelte';
  import { t } from '$lib/i18n';
  import { fmtDateTime } from '$lib/format.js';
  import '$lib/modules/webhooks/webhooks-v2.css';

  let webhooks = $state([]);
  let targets = $state([]);
  // Workflows a target that needs one can be bound to (Automator).
  let workflows = $state([]);
  // Custom sources a `histdata` endpoint can push into: push and HTTP kinds only.
  let sources = $state([]);
  let loading = $state(true);
  let error = $state('');
  // Network mode, to warn when external senders can't reach this host ('' until known).
  let netMode = $state('');

  // Create/edit modal
  let modalOpen = $state(false);
  let editing = $state(null);
  let formName = $state('');
  let formTarget = $state('remindme');
  let formWorkflow = $state('');
  let formConnector = $state('');
  let formError = $state('');
  let saving = $state(false);

  // One-time full-URL display after create
  let createdOpen = $state(false);
  let createdUrl = $state('');

  // Events viewer
  let eventsOpen = $state(false);
  let eventsFor = $state(null);
  let events = $state([]);
  let eventsLoading = $state(false);

  // Delete confirmation
  let confirmOpen = $state(false);
  let deleting = $state(null);

  const origin = typeof location !== 'undefined' ? location.origin : '';

  onMount(reload);

  async function reload() {
    loading = true;
    error = '';
    try {
      const r = await webhooksApi.list();
      webhooks = r.webhooks ?? [];
      targets = r.targets ?? [];
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
    // Best-effort: the warning is advisory, never block the page on it.
    try {
      netMode = (await settingsApi.getNetwork())?.mode ?? '';
    } catch {
      netMode = '';
    }
    // Same: an empty list only costs the picker its options.
    try {
      workflows = (await automatorApi.list())?.workflows ?? [];
    } catch {
      workflows = [];
    }
    try {
      sources = ((await connectorsApi.list()) ?? []).filter(
        (c) => (c.kind === 'push' || c.kind === 'http') && c.provider !== c.kind
      );
    } catch {
      sources = [];
    }
  }

  // Only 'web' is internet-reachable by itself; the other modes need a tunnel/relay.
  const netUnreachable = $derived(!!netMode && netMode !== 'web');

  // Target labels are i18n'd by id; the backend label is the fallback for targets
  // added before their translation lands.
  function targetLabel(id) {
    const key = `webhooks.target.${id}`;
    const label = $t(key);
    return label !== key ? label : (targets.find((x) => x.id === id)?.label ?? id);
  }
  const targetOptions = $derived(targets.map((x) => ({ value: x.id, label: targetLabel(x.id) })));
  const workflowOptions = $derived(workflows.map((w) => ({ value: w.id, label: w.name })));
  // A target declaring `needs` is only storable once the object is picked.
  const needsWorkflow = $derived(
    targets.find((x) => x.id === formTarget)?.needs === 'workflow_id'
  );
  const workflowName = (id) => workflows.find((w) => w.id === id)?.name ?? '';
  const sourceOptions = $derived(sources.map((c) => ({ value: c.id, label: c.name })));
  const needsConnector = $derived(
    targets.find((x) => x.id === formTarget)?.needs === 'connector_id'
  );
  const sourceName = (id) => sources.find((c) => c.id === id)?.name ?? '';

  function openCreate() {
    editing = null;
    formName = '';
    formTarget = targets[0]?.id ?? 'remindme';
    formWorkflow = '';
    formConnector = '';
    formError = '';
    modalOpen = true;
  }

  function openEdit(wh) {
    editing = wh;
    formName = wh.name;
    formTarget = wh.target;
    formWorkflow = wh.config?.workflow_id ?? '';
    formConnector = wh.config?.connector_id ?? '';
    formError = '';
    modalOpen = true;
  }

  // A workflow target with nothing to run gets one here: created empty through the automator
  // API and selected, so the webhook form is not left for Automator and lost on the way.
  let wfName = $state('');
  let wfCreating = $state(false);
  async function createWorkflow() {
    const name = wfName.trim();
    if (!name) return;
    wfCreating = true;
    formError = '';
    try {
      const wf = await automatorApi.create({ name });
      workflows = [...workflows, wf];
      formWorkflow = wf.id;
      wfName = '';
    } catch (e) {
      formError = e.message;
    } finally {
      wfCreating = false;
    }
  }

  async function save() {
    if (!formName.trim()) {
      formError = $t('webhooks.err.nameRequired');
      return;
    }
    if (needsWorkflow && !formWorkflow) {
      formError = $t('webhooks.err.workflowRequired');
      return;
    }
    if (needsConnector && !formConnector) {
      formError = $t('webhooks.err.connectorRequired');
      return;
    }
    saving = true;
    formError = '';
    // The config belongs to the target: switching away from it drops the binding.
    const config = needsWorkflow
      ? { workflow_id: formWorkflow }
      : needsConnector
        ? { connector_id: formConnector }
        : {};
    try {
      if (editing) {
        await webhooksApi.update(editing.id, { name: formName, target: formTarget, config });
      } else {
        const r = await webhooksApi.create({ name: formName, target: formTarget, config });
        createdUrl = `${origin}${r.path}`;
        createdOpen = true;
      }
      modalOpen = false;
      await reload();
    } catch (e) {
      formError = e.message;
    } finally {
      saving = false;
    }
  }

  async function toggleEnabled(wh) {
    try {
      const updated = await webhooksApi.update(wh.id, { enabled: !wh.enabled });
      webhooks = webhooks.map((w) => (w.id === wh.id ? updated : w));
    } catch (e) {
      error = e.message;
    }
  }

  function askDelete(wh) {
    deleting = wh;
    confirmOpen = true;
  }

  async function confirmDelete() {
    confirmOpen = false;
    if (!deleting) return;
    try {
      await webhooksApi.remove(deleting.id);
      await reload();
    } catch (e) {
      error = e.message;
    } finally {
      deleting = null;
    }
  }

  async function openEvents(wh) {
    eventsFor = wh;
    eventsOpen = true;
    eventsLoading = true;
    events = [];
    try {
      events = await webhooksApi.events(wh.id);
    } catch (e) {
      error = e.message;
    } finally {
      eventsLoading = false;
    }
  }

  const STATUS_TONE = { ok: 'success', error: 'danger', ignored: 'neutral' };

  const fmtTime = (iso) => {
    if (!iso) return $t('webhooks.never');
    try {
      return fmtDateTime(iso);
    } catch {
      return iso;
    }
  };
</script>

<div class="page webhooks-module">
  <PageHeader title={$t('webhooks.title')}>
    {#snippet subline()}
      <!-- Same sentence, the figure set apart so it shows in mono. -->
      {@const parts = $t('webhooks.count', { count: '\u0000', s: webhooks.length === 1 ? '' : 's' }).split('\u0000')}
      {parts[0]}<span data-num>{webhooks.length}</span>{parts.slice(1).join(String(webhooks.length))}
    {/snippet}
    {#snippet actions()}
      <ChannelButton module="webhooks" />
      <Button variant="primary" icon="plus" onclick={openCreate}>{$t('webhooks.add')}</Button>
    {/snippet}
    <p class="hint">{$t('webhooks.hint')}</p>
  </PageHeader>

  <ErrorText error={error} />

  {#if netUnreachable}
    <div class="netwarn" role="status">
      <Icon name="alert-triangle" size={15} />
      <div>
        <p>{$t('webhooks.netWarn', { mode: netMode })}</p>
        <p>
          <a href="/settings#network">{$t('webhooks.netWarnLink')}</a>
          {$t('webhooks.netWarnOr')}
        </p>
      </div>
    </div>
  {/if}

  {#if loading}
    <div class="tablewrap" aria-busy="true">
      <table class="tbl">
        <tbody>
          {#each Array.from({ length: 3 }, (_, i) => i) as i (i)}
            <tr>
              <td><Skeleton height="0.85rem" width="70%" /></td>
              <td><Skeleton height="0.85rem" width="60%" /></td>
              <td><Skeleton height="0.85rem" width="80%" /></td>
              <td><Skeleton height="0.85rem" width="40%" /></td>
              <td><Skeleton height="0.85rem" width="60%" /></td>
              <td><Skeleton height="0.85rem" width="50%" /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if !webhooks.length}
    <EmptyState
      icon="webhook"
      title={$t('webhooks.emptyTitle')}
      description={$t('webhooks.emptyBody')}
    >
      {#snippet action()}
        <Button variant="primary" icon="plus" onclick={openCreate}>{$t('webhooks.add')}</Button>
      {/snippet}
    </EmptyState>
  {:else}
    <div class="tablewrap">
      <table class="tbl">
        <thead>
          <tr>
            <th>{$t('webhooks.colName')}</th>
            <th>{$t('webhooks.colTarget')}</th>
            <th>{$t('webhooks.colUrl')}</th>
            <th class="num">{$t('webhooks.colReceived')}</th>
            <th>{$t('webhooks.colLast')}</th>
            <th>{$t('webhooks.colStatus')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each webhooks as wh (wh.id)}
            <tr class:off={!wh.enabled}>
              <td class="strong">{wh.name}</td>
              <td data-label={$t('webhooks.colTarget')}>
                {targetLabel(wh.target)}
                {#if wh.config?.workflow_id}
                  <span class="hintline">{workflowName(wh.config.workflow_id)}</span>
                {:else if wh.config?.connector_id}
                  <span class="hintline">{sourceName(wh.config.connector_id)}</span>
                {/if}
              </td>
              <td
                class="mono"
                data-label={$t('webhooks.colUrl')}
                title={$t('common.clickToCopy')}
                use:copyLog={`/api/hooks/${wh.prefix}…`}
              ><span class="wh-url">/api/hooks/{wh.prefix}…</span></td>
              <td class="num" data-label={$t('webhooks.colReceived')}>{wh.received_count}</td>
              <td class="when" class:never={!wh.last_received_at} data-label={$t('webhooks.colLast')}>{fmtTime(wh.last_received_at)}</td>
              <td data-label={$t('webhooks.colStatus')}>
                <Badge tone={wh.enabled ? 'success' : 'neutral'}>
                  {wh.enabled ? $t('webhooks.enabled') : $t('webhooks.disabled')}
                </Badge>
              </td>
              <td class="actions">
                <button
                  class="icon"
                  title={wh.enabled ? $t('webhooks.disable') : $t('webhooks.enable')}
                  aria-label={wh.enabled ? $t('webhooks.disable') : $t('webhooks.enable')}
                  onclick={() => toggleEnabled(wh)}
                >
                  <Icon name={wh.enabled ? 'pause' : 'play'} size={14} />
                </button>
                <button class="icon" title={$t('webhooks.events')} aria-label={$t('webhooks.events')} onclick={() => openEvents(wh)}>
                  <Icon name="list" size={14} />
                </button>
                <button class="icon" title={$t('webhooks.edit')} aria-label={$t('webhooks.edit')} onclick={() => openEdit(wh)}>
                  <Icon name="pencil" size={14} />
                </button>
                <button
                  class="icon danger-hover"
                  title={$t('webhooks.delete')}
                  aria-label={$t('webhooks.delete')}
                  onclick={() => askDelete(wh)}
                >
                  <Icon name="trash" size={14} />
                </button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}

  <div class="card setup">
    <h3>{$t('webhooks.setupTitle')}</h3>
    <ol class="hint steps">
      <li>{$t('webhooks.setup1')}</li>
      <li>{$t('webhooks.setup2')}</li>
      <li>{$t('webhooks.setup3')}</li>
      <li>{$t('webhooks.setup4')}</li>
    </ol>
  </div>
</div>

<Modal
  bind:open={modalOpen}
  title={editing ? $t('webhooks.editTitle') : $t('webhooks.add')}
  size="md"
  shell
>
  <div class="form wh-form">
    <Input
      label={$t('webhooks.name')}
      bind:value={formName}
      placeholder={$t('webhooks.namePlaceholder')}
      maxlength="80"
      required
    />
    <Select label={$t('webhooks.target')} options={targetOptions} bind:value={formTarget} />
    {#if needsWorkflow}
      {#if workflowOptions.length}
        <Select
          label={$t('webhooks.workflow')}
          options={workflowOptions}
          bind:value={formWorkflow}
          placeholder={$t('webhooks.workflowPlaceholder')}
          hint={$t('webhooks.workflowHint')}
          required
        />
      {:else}
        <p class="hint">{$t('webhooks.noWorkflowsInline')}</p>
      {/if}
      <div class="newwf">
        <Input
          bind:value={wfName}
          placeholder={$t('automator.namePlaceholder')}
          maxlength="80"
          onkeydown={(e) => e.key === 'Enter' && (e.preventDefault(), createWorkflow())}
        />
        <Button icon="plus" loading={wfCreating} disabled={!wfName.trim()} onclick={createWorkflow}>
          {$t('automator.new')}
        </Button>
      </div>
    {/if}
    {#if needsConnector}
      {#if sourceOptions.length}
        <Select
          label={$t('webhooks.connector')}
          options={sourceOptions}
          bind:value={formConnector}
          placeholder={$t('webhooks.connectorPlaceholder')}
          hint={$t('webhooks.connectorHint')}
          required
        />
      {:else}
        <p class="hint">{$t('webhooks.noConnectors')}</p>
      {/if}
    {/if}
    <ErrorText error={formError} />
  </div>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (modalOpen = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" loading={saving} onclick={save}>
      {editing ? $t('common.save') : $t('webhooks.create')}
    </Button>
  {/snippet}
</Modal>

<Modal
  bind:open={createdOpen}
  title={$t('webhooks.createdTitle')}
  size="md"
  fit
  shell
  onclose={() => (createdUrl = '')}
>
  <div class="wh-created">
    <p class="hint">{$t('webhooks.createdBody')}</p>
    <CommandBlock command={createdUrl} />
  </div>
</Modal>

<Modal bind:open={eventsOpen} title={eventsFor?.name ?? ''} size="lg" shell>
  {#if eventsLoading}
    <Skeleton height="0.85rem" width="60%" />
  {:else if !events.length}
    <EmptyState icon="inbox" compact title={$t('webhooks.noEvents')} />
  {:else}
    <ul class="card-list events-list wh-events">
      {#each events as ev (ev.id)}
        <li class="event">
          <div class="event-head">
            <Badge tone={STATUS_TONE[ev.status] ?? 'neutral'}>
              {$t(`webhooks.status.${ev.status}`)}
            </Badge>
            <span class="hint ev-time">{fmtTime(ev.received_at)}</span>
            <span class="hint ev-detail">{ev.detail}</span>
          </div>
          {#if ev.payload}
            <pre class="payload">{ev.payload}</pre>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('webhooks.delete')}
  message={$t('webhooks.deleteBody', { name: deleting?.name ?? '' })}
  confirmLabel={$t('webhooks.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  shell
  onconfirm={confirmDelete}
/>

<style>
  .page {
    height: 100%;
    overflow-y: auto;
    padding: var(--space-6);
  }
  .hint {
    margin: var(--space-2) 0 0;
  }
  /* Advisory banner (same shape as the MCP off-note): amber accent, never blocking. */
  .netwarn {
    display: flex;
    gap: var(--space-2);
    align-items: flex-start;
    border: 0.5px solid var(--border);
    border-left: 1.5px solid var(--amber);
    background: var(--surface-2);
    border-radius: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-sm);
    color: var(--dim);
    margin-bottom: var(--space-4);
  }
  .netwarn :global(.icon-svg) {
    color: var(--amber-ink);
    margin-top: 2px;
  }
  .netwarn p {
    margin: 0;
  }
  .netwarn p + p {
    margin-top: var(--space-1);
  }
  .netwarn a {
    color: var(--text);
    text-decoration: underline;
  }
  .tablewrap {
    overflow-x: auto;
    border: 0.5px solid var(--border);
    border-radius: 0;
  }
  tr.off td {
    opacity: 0.6;
  }
  .strong {
    font-weight: var(--fw-medium);
  }
  /* Second line under a target: which workflow the endpoint is bound to. */
  .hintline {
    display: block;
    color: var(--dim);
    font-size: var(--text-xs);
  }
  .mono {
    font-family: var(--mono);
    color: var(--dim);
    font-size: var(--text-xs);
  }
  .actions {
    text-align: right;
    white-space: nowrap;
  }
  .setup {
    margin-top: var(--space-6);
  }
  .steps {
    margin: var(--space-2) 0 0;
    padding-left: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .newwf {
    display: flex;
    align-items: flex-end;
    gap: var(--space-2);
  }
  .newwf > :global(:first-child) {
    flex: 1;
    min-width: 0;
  }
  /* The delivery log scrolls in place instead of stretching the modal. */
  .events-list {
    max-height: 55vh;
    overflow-y: auto;
    padding-right: var(--space-1);
  }
  /* Event rows hold a payload block under the head line, so they stack. */
  li.event {
    flex-direction: column;
    align-items: stretch;
  }
  .event-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .event-head .hint {
    margin: 0;
  }
  .payload {
    margin: var(--space-1) 0 0;
    padding: var(--space-2);
    background: var(--surface-2);
    border-radius: 0;
    font-family: var(--mono);
    font-size: var(--text-xs);
    white-space: pre-wrap;
    word-break: break-word;
    max-height: 160px;
    overflow-y: auto;
  }
  /* Phone: each endpoint becomes a card, the header text moves next to each value, the
     long endpoint wraps and the row actions stay on screen instead of past the scroll. */
  @media (max-width: 600px) {
    .page {
      padding: var(--space-4) var(--space-4) calc(var(--space-4) + 64px);
    }
    .tablewrap {
      overflow-x: visible;
    }
    .tablewrap table,
    .tablewrap tbody,
    .tablewrap tr,
    .tablewrap td {
      display: block;
      width: 100%;
    }
    .tablewrap thead {
      display: none;
    }
    .tablewrap tr {
      padding: var(--space-2) 0;
      border-bottom: var(--hairline) solid var(--border);
    }
    .tablewrap tr:last-child {
      border-bottom: 0;
    }
    .tablewrap td {
      position: relative;
      height: auto;
      border: 0;
      padding: var(--space-1) var(--space-3);
      text-align: left;
      white-space: normal;
      overflow-wrap: anywhere;
      min-width: 0;
    }
    .tablewrap td[data-label] {
      padding-left: calc(38% + var(--space-3));
    }
    .tablewrap td[data-label]::before {
      content: attr(data-label);
      position: absolute;
      left: var(--space-3);
      width: calc(38% - var(--space-3));
      color: var(--dim);
      font-family: var(--font);
      font-size: var(--text-xs);
    }
    .tablewrap td.actions {
      display: flex;
      justify-content: flex-end;
    }
    .actions .icon {
      min-width: 44px;
      min-height: 44px;
    }
  }
</style>
