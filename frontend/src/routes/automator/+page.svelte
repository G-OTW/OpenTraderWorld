<script>
  // Automator, workflow list. Favorites first, then most recently edited: the list is a
  // launcher, not an archive.
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import ModuleNav from '$lib/ui/ModuleNav.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Select from '$lib/ui/Select.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import ChannelButton from '$lib/notifications/ChannelButton.svelte';
  import {
    automatorApi,
    NAV_LINKS,
    STATUS_TONE,
    describeSchedule,
    fmtLocal
  } from '$lib/modules/automator/api.js';
  import '$lib/modules/automator/automator-v2.css';
  import { t } from '$lib/i18n';

  let workflows = $state([]);
  let schedules = $state([]);
  let lastRuns = $state({});
  let loading = $state(true);
  let error = $state('');
  // The way out of the last error, when there is one: `{ href, label }`.
  let fix = $state(null);

  let createOpen = $state(false);
  let newName = $state('');
  let creating = $state(false);

  let confirmOpen = $state(false);
  let deleting = $state(null);

  let search = $state('');
  let sortKey = $state('default'); // 'default' | 'name' | 'updated' | 'lastRun' | 'status'
  let sortDir = $state(1);

  onMount(reload);

  async function reload() {
    loading = true;
    error = '';
    fix = null;
    try {
      const r = await automatorApi.list();
      workflows = r.workflows ?? [];
      schedules = r.schedules ?? [];
      lastRuns = r.last_runs ?? {};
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

  const rulesOf = (id) => schedules.filter((s) => s.workflow_id === id);
  // One card, one switch: a workflow is scheduled as long as one of its rules is active.
  const scheduled = (id) => rulesOf(id).some((r) => r.active);

  const SORT_DEFAULT_DIR = { name: 1, updated: -1, lastRun: -1, status: 1 };

  const sortOptions = $derived([
    { value: 'default', label: $t('automator.sortDefault') },
    { value: 'name', label: $t('automator.sortName') },
    { value: 'updated', label: $t('automator.sortUpdated') },
    { value: 'lastRun', label: $t('automator.sortLastRun') },
    { value: 'status', label: $t('automator.sortStatus') }
  ]);

  // Picking a key opens it the way that key reads best: names A-Z, dates newest first.
  // The arrow button then flips whichever one is showing.
  function pickSort(key) {
    sortKey = key;
    sortDir = SORT_DEFAULT_DIR[key] ?? 1;
  }

  const statusOf = (wf) => lastRuns[wf.id]?.status ?? '';
  const statusLabel = (wf) => (statusOf(wf) ? $t(`automator.status.${statusOf(wf)}`) : '');
  const lastRunAt = (wf) => Date.parse(lastRuns[wf.id]?.at ?? '') || 0;

  // The search reads the card: its name, its description, its status badge and the plain
  // wording of its schedules, so typing "daily" or "failed" finds what the eye would.
  const query = $derived(search.trim().toLowerCase());

  const shown = $derived.by(() => {
    const q = query;
    let out = workflows;
    if (q) {
      out = out.filter((wf) => {
        const rules = rulesOf(wf.id)
          .map((r) => describeSchedule(r, $t, weekdayNames))
          .join(' ');
        return `${wf.name} ${wf.description} ${statusLabel(wf)} ${rules}`.toLowerCase().includes(q);
      });
    }
    if (sortKey === 'default') return out; // favorites first, then most recently edited
    return [...out].sort((a, b) => {
      if (sortKey === 'name') return a.name.localeCompare(b.name) * sortDir;
      if (sortKey === 'updated')
        return ((Date.parse(a.updated_at) || 0) - (Date.parse(b.updated_at) || 0)) * sortDir;
      if (sortKey === 'lastRun') {
        // A workflow that never ran has no date to compare, so it sits at the end either way.
        const x = lastRunAt(a);
        const y = lastRunAt(b);
        if (!x || !y) return (x ? 0 : 1) - (y ? 0 : 1);
        return (x - y) * sortDir;
      }
      const d = statusLabel(a).localeCompare(statusLabel(b)) * sortDir;
      return d || a.name.localeCompare(b.name);
    });
  });

  async function create() {
    if (!newName.trim()) return;
    creating = true;
    try {
      const wf = await automatorApi.create({ name: newName.trim() });
      createOpen = false;
      newName = '';
      goto(`/automator/${wf.id}`);
    } catch (e) {
      error = e.message;
    } finally {
      creating = false;
    }
  }

  // A failed list action says what to do next, not only what the server said. The server
  // answers in plain English with no error code, so the known cases are read off the text;
  // anything unrecognised is shown as it came.
  const VALIDATION =
    /^block "|cycle|a link |link port|unknown block type|duplicate block|invalid block|at most \d+ (blocks|links)|missing field|unknown field|invalid type/i;

  function explain(e, wf, action) {
    const msg = String(e?.message ?? e ?? '');
    const editor = { href: `/automator/${wf.id}`, label: $t('automator.err.openEditor') };
    if (msg === 'demo_disabled') return { text: $t('automator.err.demo') };
    if (/no access token/i.test(msg)) return { text: $t('automator.err.noToken'), fix: editor };
    if (/does not grant/i.test(msg))
      return {
        text: $t('automator.err.tokenScope'),
        fix: { href: '/settings#mcp', label: $t('automator.err.openTokens') }
      };
    if (/already running/i.test(msg))
      return {
        text: $t('automator.err.running'),
        fix: { href: '/automator/runs', label: $t('automator.err.openRuns') }
      };
    if (/no blocks yet/i.test(msg)) return { text: $t('automator.err.empty'), fix: editor };
    if (/already passed|never comes round/i.test(msg))
      return {
        text: $t('automator.err.schedule'),
        fix: { href: '/automator/schedule', label: $t('automator.err.openSchedules') }
      };
    if (/not found/i.test(msg)) return { text: $t('automator.err.gone'), reload: true };
    if (action === 'run' && VALIDATION.test(msg))
      return { text: $t('automator.err.invalid', { reason: msg }), fix: editor };
    return { text: msg };
  }

  async function fail(e, wf, action) {
    const r = explain(e, wf, action);
    if (r.reload) await reload();
    error = r.text;
    fix = r.fix ?? null;
  }

  async function toggleFavorite(wf) {
    try {
      const updated = await automatorApi.patch(wf.id, { favorite: !wf.favorite });
      workflows = workflows.map((w) => (w.id === wf.id ? updated : w));
    } catch (e) {
      await fail(e, wf, 'favorite');
    }
  }

  // An `api` block with no token on the workflow fails as soon as it runs, so say so before
  // spending a run on it.
  const needsToken = (wf) =>
    !wf.mcp_token_id && (wf.graph?.nodes ?? []).some((n) => n.kind === 'api');

  async function runNow(wf) {
    error = '';
    fix = null;
    if (needsToken(wf)) {
      error = $t('automator.err.noToken');
      fix = { href: `/automator/${wf.id}`, label: $t('automator.err.openEditor') };
      return;
    }
    try {
      await automatorApi.run(wf.id);
      await reload();
    } catch (e) {
      await fail(e, wf, 'run');
    }
  }

  async function toggleSchedules(wf) {
    const rules = rulesOf(wf.id);
    if (!rules.length) return;
    const next = !scheduled(wf.id);
    try {
      const updated = await Promise.all(
        rules.map((r) => automatorApi.updateSchedule(r.id, { active: next }))
      );
      const byId = new Map(updated.map((s) => [s.id, s]));
      schedules = schedules.map((s) => byId.get(s.id) ?? s);
    } catch (e) {
      await fail(e, wf, 'schedule');
    }
  }

  async function confirmDelete() {
    confirmOpen = false;
    if (!deleting) return;
    try {
      await automatorApi.remove(deleting.id);
      await reload();
    } catch (e) {
      error = e.message;
    } finally {
      deleting = null;
    }
  }
</script>

<div class="page automator">
  <ModuleNav links={NAV_LINKS} label="automator.nav.label" />

  <PageHeader
    title={$t('automator.title')}
    subtitle={$t('automator.count', { count: workflows.length })}
  >
    {#snippet subline()}
      <!-- Same sentence, the figure set apart so it shows in mono. -->
      {@const parts = $t('automator.count', { count: '\u0000' }).split('\u0000')}
      {parts[0]}<span data-num>{workflows.length}</span>{parts.slice(1).join(String(workflows.length))}
    {/snippet}
    {#snippet actions()}
      <ChannelButton module="automator" />
      <Button variant="primary" icon="plus" onclick={() => (createOpen = true)}>
        {$t('automator.new')}
      </Button>
    {/snippet}
    <p class="hint">{$t('automator.hint')}</p>
  </PageHeader>

  <ErrorText error={error} />
  {#if error && fix}
    <p class="fix">
      <a href={fix.href}>{fix.label} <Icon name="arrow-right" size={12} /></a>
    </p>
  {/if}

  {#if loading}
    <div class="grid">
      {#each Array.from({ length: 3 }, (_, i) => i) as i (i)}
        <div class="card"><Skeleton height="3.5rem" /></div>
      {/each}
    </div>
  {:else if !workflows.length}
    <EmptyState
      icon="zap"
      title={$t('automator.emptyTitle')}
      description={$t('automator.emptyBody')}
    >
      {#snippet action()}
        <Button variant="primary" icon="plus" onclick={() => (createOpen = true)}>
          {$t('automator.new')}
        </Button>
      {/snippet}
    </EmptyState>
  {:else}
    <div class="controls">
      <div class="search solo-field">
        <span class="v2-only" aria-hidden="true"><Icon name="search" size={14} /></span>
        <Input
          bind:value={search}
          placeholder={$t('automator.searchPlaceholder')}
          aria-label={$t('automator.searchPlaceholder')}
        />
      </div>
      <div class="sort">
        <span class="v2-only" aria-hidden="true"><Icon name="arrow-up-down" size={14} /></span>
        <Select options={sortOptions} value={sortKey} onpick={pickSort} />
      </div>
      <button
        class="icon dir"
        class:hidden={sortKey === 'default'}
        title={sortDir === 1 ? $t('automator.sortAsc') : $t('automator.sortDesc')}
        onclick={() => (sortDir = -sortDir)}
      >
        <Icon name={sortDir === 1 ? 'chevron-up' : 'chevron-down'} size={14} />
      </button>
    </div>

    {#if !shown.length}
      <p class="nomatch">{$t('automator.noMatch')}</p>
    {/if}

    <div class="grid">
      {#each shown as wf (wf.id)}
        <article
          class="card"
          class:off={!wf.enabled}
          class:failed={STATUS_TONE[statusOf(wf)] === 'danger'}
        >
          <header>
            <button class="star" onclick={() => toggleFavorite(wf)} title={$t('automator.favorite')}>
              <Icon name="star" size={14} />
            </button>
            <a class="name" href={`/automator/${wf.id}`} title={wf.name}>{wf.name}</a>
            {#if lastRuns[wf.id]}
              <Badge tone={STATUS_TONE[lastRuns[wf.id].status] ?? 'neutral'}>
                {$t(`automator.status.${lastRuns[wf.id].status}`)}
              </Badge>
            {/if}
          </header>

          {#if wf.description}
            <p class="desc">{wf.description}</p>
          {/if}

          <ul class="rules">
            {#each rulesOf(wf.id) as rule (rule.id)}
              <li class:paused={!rule.active}>
                <Icon name="clock" size={12} />
                <span class="rule">{describeSchedule(rule, $t, weekdayNames)}</span>
                {#if rule.next_run_at && rule.active}
                  <span class="next">{fmtLocal(rule.next_run_at)}</span>
                {/if}
              </li>
            {/each}
            {#if !rulesOf(wf.id).length}
              <li class="muted">{$t('automator.noSchedule')}</li>
            {/if}
          </ul>

          <footer>
            <span class="when">
              {#if lastRuns[wf.id]}
                <!-- Same sentence, the date set apart so it shows in mono. -->
                {@const parts = $t('automator.lastRun', { at: '\u0000' }).split('\u0000')}
                {parts[0]}<span class="at">{fmtLocal(lastRuns[wf.id].at)}</span>{parts.slice(1).join('')}
              {:else}
                {$t('automator.neverRun')}
              {/if}
            </span>
            <div class="actions">
              <button class="icon" title={$t('automator.runNow')} onclick={() => runNow(wf)}>
                <Icon name="play" size={14} />
              </button>
              {#if rulesOf(wf.id).length}
                <button
                  class="icon sched"
                  class:paused={!scheduled(wf.id)}
                  title={scheduled(wf.id) ? $t('automator.sched.pause') : $t('automator.sched.resume')}
                  onclick={() => toggleSchedules(wf)}
                >
                  <Icon name={scheduled(wf.id) ? 'pause' : 'clock'} size={14} />
                </button>
              {/if}
              <a class="icon" href={`/automator/${wf.id}`} title={$t('automator.edit')}>
                <Icon name="pencil" size={14} />
              </a>
              <button
                class="icon danger-hover"
                title={$t('common.delete')}
                onclick={() => {
                  deleting = wf;
                  confirmOpen = true;
                }}
              >
                <Icon name="trash" size={14} />
              </button>
            </div>
          </footer>
        </article>
      {/each}
    </div>
  {/if}
</div>

<Modal bind:open={createOpen} title={$t('automator.new')} size="sm" fit>
  <Input
    label={$t('automator.name')}
    bind:value={newName}
    placeholder={$t('automator.namePlaceholder')}
    maxlength="80"
  />
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (createOpen = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" loading={creating} onclick={create}>{$t('automator.create')}</Button>
  {/snippet}
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('automator.deleteTitle')}
  message={$t('automator.deleteBody', { name: deleting?.name ?? '' })}
  confirmLabel={$t('common.delete')}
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
  .fix {
    margin: var(--space-1) 0 var(--space-3);
    font-size: var(--text-sm);
  }
  .fix a {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-link);
  }
  .controls {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .controls .search {
    flex: 1;
    min-width: 180px;
  }
  .controls .sort {
    min-width: 190px;
  }
  /* The field icons belong to the V2 search and sort fields only. */
  .dir.hidden {
    visibility: hidden;
  }
  .nomatch {
    margin: 0 0 var(--space-3);
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
    gap: var(--space-3);
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: 0.5px solid var(--border);
    background: var(--surface);
    padding: var(--space-3);
  }
  .card.off {
    opacity: 0.6;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .star {
    background: none;
    border: 0;
    color: var(--muted);
    cursor: pointer;
    padding: 0;
  }
  .card:not(.off) .star:hover {
    color: var(--amber-text, var(--amber));
  }
  .name {
    font-weight: var(--fw-medium);
    color: var(--text);
    text-decoration: none;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name:hover {
    text-decoration: underline;
  }
  .desc {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--dim);
  }
  .rules {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .rules li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs);
    color: var(--dim);
  }
  .rules li.paused {
    opacity: 0.5;
  }
  .rules li.muted {
    color: var(--muted);
  }
  .next {
    margin-left: auto;
    font-family: var(--mono);
    color: var(--muted);
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-top: 0.5px solid var(--border);
    padding-top: var(--space-2);
    margin-top: auto;
  }
  .when {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .actions {
    display: flex;
    gap: var(--space-1);
  }
  .icon.sched.paused {
    color: var(--amber-text, var(--amber));
  }
  @media (max-width: 767px) {
    /* Bottom room so the floating assistant and search buttons never sit on the last row. */
    .page { padding: var(--space-4) var(--space-4) 80px; }
    .controls { flex-wrap: wrap; }
    .controls .search { flex: 1 1 100%; min-width: 0; }
    .controls .sort { flex: 1; min-width: 0; }
    .dir { min-width: 44px; min-height: 44px; }
    .star { min-width: 44px; min-height: 44px; margin: calc(-1 * var(--space-3)) 0; display: inline-flex; align-items: center; justify-content: center; }
    footer { flex-wrap: wrap; gap: var(--space-2); }
    .actions .icon { min-width: 44px; min-height: 44px; }
  }
</style>
