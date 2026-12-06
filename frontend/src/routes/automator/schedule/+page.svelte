<script>
  // Every schedule of every workflow, in one table: what runs, on what rule, and when next.
  // Pausing lives here too, because "stop this thing" should never require opening an editor.
  import { onMount } from 'svelte';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import ModuleNav from '$lib/ui/ModuleNav.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import {
    automatorApi,
    NAV_LINKS,
    describeSchedule,
    fmtLocal
  } from '$lib/modules/automator/api.js';
  import '$lib/modules/automator/automator-v2.css';
  import { t } from '$lib/i18n';

  let schedules = $state([]);
  let workflows = $state([]);
  let loading = $state(true);
  let error = $state('');

  onMount(reload);

  async function reload() {
    loading = true;
    try {
      const r = await automatorApi.schedules();
      schedules = r.schedules ?? [];
      workflows = r.workflows ?? [];
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  const weekdayNames = $derived([
    $t('common.weekday.mon'),
    $t('common.weekday.tue'),
    $t('common.weekday.wed'),
    $t('common.weekday.thu'),
    $t('common.weekday.fri'),
    $t('common.weekday.sat'),
    $t('common.weekday.sun')
  ]);

  const nameOf = (id) => workflows.find((w) => w.id === id)?.name ?? id;

  async function toggle(s) {
    try {
      await automatorApi.updateSchedule(s.id, { active: !s.active });
      await reload();
    } catch (e) {
      error = e.message;
    }
  }

  async function remove(s) {
    try {
      await automatorApi.deleteSchedule(s.id);
      await reload();
    } catch (e) {
      error = e.message;
    }
  }
</script>

<div class="page automator">
  <ModuleNav links={NAV_LINKS} label="automator.nav.label" />
  <PageHeader
    title={$t('automator.schedules.title')}
    subtitle={$t('automator.schedules.count', { count: schedules.length })}
  >
    {#snippet subline()}
      <!-- Same sentence, the figure set apart so it shows in mono. -->
      {@const parts = $t('automator.schedules.count', { count: '\u0000' }).split('\u0000')}
      {parts[0]}<span data-num>{schedules.length}</span>{parts.slice(1).join(String(schedules.length))}
    {/snippet}
    <p class="hint">{$t('automator.schedules.hint')}</p>
  </PageHeader>

  <ErrorText error={error} />

  {#if loading}
    <Skeleton height="12rem" />
  {:else if !schedules.length}
    <EmptyState
      icon="clock"
      title={$t('automator.schedules.emptyTitle')}
      description={$t('automator.schedules.emptyBody')}
    />
  {:else}
    <div class="tablewrap">
      <table class="tbl">
        <thead>
          <tr>
            <th>{$t('automator.schedules.colWorkflow')}</th>
            <th>{$t('automator.schedules.colRule')}</th>
            <th>{$t('automator.schedules.colTimezone')}</th>
            <th>{$t('automator.schedules.colNext')}</th>
            <th>{$t('automator.schedules.colLast')}</th>
            <th>{$t('automator.schedules.colState')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each schedules as s (s.id)}
            <tr class:off={!s.active}>
              <td class="strong">
                <a href={`/automator/${s.workflow_id}`}>{nameOf(s.workflow_id)}</a>
              </td>
              <td data-label={$t('automator.schedules.colRule')}>{describeSchedule(s, $t, weekdayNames)}</td>
              <td class="mono tz" data-label={$t('automator.schedules.colTimezone')}>{s.timezone}</td>
              <td data-label={$t('automator.schedules.colNext')}>
                {#if s.active}<span class="at">{fmtLocal(s.next_run_at)}</span>{:else}-{/if}
              </td>
              <td data-label={$t('automator.schedules.colLast')}>
                {#if s.last_run_at}<span class="at">{fmtLocal(s.last_run_at)}</span>{:else}{$t('automator.never')}{/if}
              </td>
              <td class="state" data-label={$t('automator.schedules.colState')}>
                <Badge tone={s.active ? 'success' : 'neutral'}>
                  {s.active ? $t('automator.sched.active') : $t('automator.sched.paused')}
                </Badge>
                {#if s.catch_up}
                  <Badge tone="accent">{$t('automator.sched.catchUpShort')}</Badge>
                {/if}
              </td>
              <td class="actions">
                <button
                  class="icon"
                  title={s.active ? $t('automator.sched.pause') : $t('automator.sched.resume')}
                  onclick={() => toggle(s)}
                >
                  <Icon name={s.active ? 'pause' : 'play'} size={14} />
                </button>
                <button class="icon danger-hover" title={$t('common.delete')} onclick={() => remove(s)}>
                  <Icon name="trash" size={14} />
                </button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .page {
    height: 100%;
    overflow-y: auto;
    padding: var(--space-6);
  }
  .hint {
    margin: var(--space-2) 0 0;
  }
  .tablewrap {
    overflow-x: auto;
    border: 0.5px solid var(--border);
  }
  tr.off td {
    opacity: 0.6;
  }
  .strong a {
    color: var(--text);
    font-weight: var(--fw-medium);
    text-decoration: none;
  }
  .strong a:hover {
    text-decoration: underline;
  }
  .mono {
    font-family: var(--mono);
    font-size: var(--text-xs);
    color: var(--dim);
  }
  .actions {
    text-align: right;
    white-space: nowrap;
  }
  /* Below the desktop width: one labelled record per schedule, its pause and delete under
     it, instead of a table that pans sideways. */
  @media (max-width: 1099px) {
    .tablewrap { overflow-x: visible; border: 0; }
    .tablewrap table, .tablewrap tbody, .tablewrap td { display: block; width: 100%; }
    .tablewrap thead { display: none; }
    .tablewrap tbody { display: flex; flex-direction: column; gap: var(--space-2); }
    .tablewrap tr { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 140px), 1fr)); gap: var(--space-1) var(--space-3); border: 0.5px solid var(--border); background: var(--surface); padding: var(--space-2) var(--space-3); }
    .tablewrap td { height: auto; border: 0; padding: 0; white-space: normal; min-width: 0; overflow-wrap: anywhere; }
    .tablewrap td.strong, .tablewrap td:nth-child(2), .tablewrap td.actions { grid-column: 1 / -1; }
    .tablewrap td[data-label]::before { content: attr(data-label); display: block; font-family: var(--font); font-size: var(--text-xs); color: var(--muted); }
    .tablewrap td.actions { display: flex; justify-content: flex-end; gap: var(--space-2); }
    .actions .icon { min-width: 44px; min-height: 44px; }
  }
  @media (max-width: 767px) {
    /* Bottom room so the floating assistant and search buttons never sit on the last row. */
    .page { padding: var(--space-4) var(--space-4) 80px; }
  }
</style>
