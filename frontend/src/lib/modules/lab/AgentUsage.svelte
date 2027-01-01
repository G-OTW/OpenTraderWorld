<script>
  // What the study's agent runs spent: the study total, by role, by run and by model. Token
  // counts are summed by the server from the stored turns; a cost shows only where the
  // provider reported one.
  import Modal from '$lib/ui/Modal.svelte';
  import Table from '$lib/ui/Table.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { scrollCue } from './scrollCue.js';
  import { labApi } from './api.js';
  import { fmtMoney, fmtTokens, fmtNum, EM_DASH } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), study
  let { open = $bindable(false), study } = $props();

  let data = $state(null);
  let loading = $state(false);
  let error = $state('');

  $effect(() => {
    if (!open) return;
    const id = study.id;
    loading = true;
    error = '';
    labApi
      .agentUsage(id)
      .then((r) => (data = r))
      .catch((e) => (error = e.message))
      .finally(() => (loading = false));
  });

  const ROLES = ['main', 'subagent', 'summary'];
  const cost = (u) => (u?.cost_usd === null || u?.cost_usd === undefined ? EM_DASH : fmtMoney(u.cost_usd, 'USD', 4));
  const usageCols = ['input_tokens', 'output_tokens', 'cache_read_tokens', 'cache_write_tokens', 'cost_usd'].map((key) => ({
    key,
    numeric: true
  }));
  const cols = $derived(usageCols.map((c) => ({ ...c, label: $t(`lab.agent.usage.${c.key}`) })));
  const runCols = $derived([
    { key: 'goal', label: $t('lab.agent.usage.run') },
    { key: 'role', label: $t('lab.agent.usage.role') },
    ...cols
  ]);
  const modelCols = $derived([{ key: 'model', label: $t('lab.agent.usage.model') }, ...cols]);
  const roleRows = $derived(ROLES.filter((r) => data?.by_role?.[r]).map((r) => ({ role: r, usage: data.by_role[r] })));
  const roleCols = $derived([{ key: 'role', label: $t('lab.agent.usage.role') }, ...cols]);
</script>

{#snippet usageCell(u, key)}
  <span class="lab-num">{key === 'cost_usd' ? cost(u) : fmtTokens(u?.[key] ?? 0)}</span>
{/snippet}

<Modal bind:open title={$t('lab.agent.usage.title')} size="wide">
  <ErrorText {error} />
  {#if loading && !data}
    <Skeleton height="12rem" />
  {:else if data}
    <div class="body">
      <div class="totals">
        {#each usageCols as c (c.key)}
          <div class="stat">
            <span class="lab-muted">{$t(`lab.agent.usage.${c.key}`)}</span>
            <strong class="lab-num">{c.key === 'cost_usd' ? cost(data.total) : fmtTokens(data.total?.[c.key] ?? 0)}</strong>
          </div>
        {/each}
        <div class="stat">
          <span class="lab-muted">{$t('lab.agent.usage.requests')}</span>
          <strong class="lab-num">{fmtNum(data.total?.requests ?? 0, 0)}</strong>
        </div>
      </div>

      {#if roleRows.length}
        <h3>{$t('lab.agent.usage.byRole')}</h3>
        <div class="tbl" use:scrollCue={'.wrap'}>
          <Table columns={roleCols} rows={roleRows} rowKey={(r) => r.role}>
            {#snippet cell(row, col)}
              {#if col.key === 'role'}{$t(`lab.agentSettings.role.${row.role}`)}{:else}{@render usageCell(row.usage, col.key)}{/if}
            {/snippet}
          </Table>
        </div>
      {/if}

      <h3>{$t('lab.agent.usage.byRun')}</h3>
      <div class="tbl" use:scrollCue={'.wrap'}>
        <Table columns={runCols} rows={data.by_run ?? []} rowKey={(r, i) => r.run_id ?? i}>
          {#snippet cell(row, col)}
            {#if col.key === 'goal'}<span class="goal" title={row.title || row.goal}>{row.title || row.goal}</span>{:else if col.key === 'role'}{$t(`lab.agentSettings.role.${row.role}`)}{:else}{@render usageCell(row.usage, col.key)}{/if}
          {/snippet}
        </Table>
      </div>

      <h3>{$t('lab.agent.usage.byModel')}</h3>
      <div class="tbl" use:scrollCue={'.wrap'}>
        <Table columns={modelCols} rows={data.by_model ?? []} rowKey={(r, i) => r.model ?? i}>
          {#snippet cell(row, col)}
            {#if col.key === 'model'}<span class="model" title={row.model}>{row.model}</span>{:else}{@render usageCell(row.usage, col.key)}{/if}
          {/snippet}
        </Table>
      </div>
    </div>
  {/if}
</Modal>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .totals {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
    gap: var(--space-2);
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  .stat strong {
    color: var(--text-primary);
    font-size: var(--text-16);
    font-weight: var(--weight-semibold);
  }
  h3 {
    margin: var(--space-2) 0 0;
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  /* The long text cells give way so the figures fit the dialog; the rest scrolls, with a cue. */
  .tbl {
    min-width: 0;
  }
  .tbl :global(td) {
    white-space: nowrap;
  }
  .goal,
  .model {
    display: block;
    max-width: 18rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
