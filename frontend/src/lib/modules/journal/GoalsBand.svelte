<script>
  // The goals that follow this journal, folded between the equity curve and the figures.
  // They are ordinary goals of the Goals module (same store, same form): this band only
  // shows those with a journal statistic, and where each one stands. The figures come
  // computed from the trades, so they ignore the page's own filters.
  import Icon from '$lib/ui/Icon.svelte';
  import Button from '$lib/ui/Button.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import GoalForm from '$lib/modules/goals/GoalForm.svelte';
  import { goalsApi, daysLeft, fmtDate, progressPct, status } from '$lib/modules/goals/api.js';
  import { fmtMetric, isJournalKpi, metricOf, standing } from '$lib/modules/goals/journal.js';
  import { installedIds } from '$lib/modules/installed.js';
  import { fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import { pref } from '$lib/prefs.svelte.js';
  import '$lib/modules/goals/goals-v2.css';

  let { categoryId = '', displayCurrency = 'USD' } = $props();

  const available = $derived($installedIds === null || $installedIds.has('goals'));

  // Collapsed by default; the choice is a user preference.
  const openPref = pref('otw.journal.breakdown.goalsOpen.v1', false);
  const open = $derived(openPref.value === true);

  let all = $state(null); // null until the first load
  let err = $state('');

  async function load() {
    err = '';
    try {
      all = await goalsApi.list();
    } catch (e) {
      err = e.message;
    }
  }
  $effect(() => {
    if (available) load();
  });

  // A goal on every category concerns each of them; one on another category does not.
  const goals = $derived(
    (all ?? []).filter((g) =>
      g.kpis.some(
        (k) => isJournalKpi(k) && (!categoryId || !k.source.category_id || k.source.category_id === categoryId)
      )
    )
  );
  const reached = $derived(goals.filter((g) => status(g) === 'reached').length);
  const goalCategories = $derived(
    [...new Set((all ?? []).map((g) => (g.category || '').trim()).filter(Boolean))].sort()
  );

  let showForm = $state(false);
  let editing = $state(null);
  function openAdd() {
    editing = null;
    showForm = true;
  }
  function openEdit(g) {
    editing = g;
    showForm = true;
  }

  // Returns the saved goal so the form can link a reminder to it (as on the Goals page).
  async function save(payload, { keepOpen = false } = {}) {
    let saved;
    if (editing) {
      await goalsApi.update(editing.id, payload);
      saved = { ...editing, ...payload };
    } else {
      saved = await goalsApi.add(payload);
      openPref.value = true; // show what was just added
    }
    if (keepOpen) editing = saved;
    else showForm = false;
    await load();
    return saved;
  }

  let confirmOpen = $state(false);
  let pendingDelete = $state(null);
  function askDelete(g) {
    pendingDelete = g;
    confirmOpen = true;
  }
  async function confirmDelete() {
    const g = pendingDelete;
    pendingDelete = null;
    if (!g) return;
    try {
      await goalsApi.remove(g.id);
      await load();
    } catch (e) {
      err = e.message;
    }
  }

  function deadlineText(g) {
    const d = daysLeft(g.deadline);
    if (d === null) return $t('goals.form.noLimit');
    if (d === 0) return $t('goals.deadline.today');
    return d > 0 && d <= 30 ? $t('goals.deadline.soon', { days: d }) : fmtDate(g.deadline);
  }
  const label = (k) => (isJournalKpi(k) ? $t(metricOf(k.source.metric)?.label ?? k.name) : k.name);
  const scope = (k) =>
    isJournalKpi(k)
      ? [k.live?.category ?? (k.source.category_id ? '' : $t('journal.page.categories.all')), k.live?.strategy]
          .filter(Boolean)
          .join(' · ')
      : '';
  const now = (k) => (isJournalKpi(k) ? fmtMetric(k.source, k.live?.value) : fmtNum(k.current));
  const target = (k) =>
    isJournalKpi(k) ? `${k.source.op === 'lte' ? '≤' : '≥'} ${fmtMetric(k.source, k.target)}` : fmtNum(k.target);
</script>

{#if available}
  <section class="details goals-band" aria-label={$t('goals.title')}>
    <div class="band-head">
      <button class="details-bar" onclick={() => (openPref.value = !open)} aria-expanded={open}>
        <span class="chev" class:open><Icon name="chevron-right" size={13} /></span>
        <span class="details-title">{$t('goals.title')}</span>
        {#if all}<span class="count" data-num>{goals.length}</span>{/if}
        {#if goals.length}
          <span class="details-peek">{$t('goals.journal.summary', { reached, total: goals.length })}</span>
        {/if}
      </button>
      <Button size="sm" icon="plus" onclick={openAdd}>{$t('goals.addGoal')}</Button>
    </div>

    {#if err}<div class="band-err"><ErrorText error={err} compact /></div>{/if}

    {#if open && all}
      {#if goals.length === 0}
        <p class="band-empty">{$t('goals.journal.empty')}</p>
      {:else}
        <ul class="goal-list">
          {#each goals as g (g.id)}
            {@const pct = progressPct(g.kpis)}
            <li class="goal" style:--goal-color={g.color || null}>
              <div class="goal-head">
                <h4 title={g.name}>{g.name}</h4>
                {#if g.kpis.length > 1}<span class="pct" data-num>{pct}%</span>{/if}
                <span class="acts">
                  <button class="act" onclick={() => openEdit(g)} aria-label="{$t('goals.edit')}: {g.name}" title={$t('goals.edit')}><Icon name="pencil" size={13} /></button>
                  <button class="act" onclick={() => askDelete(g)} aria-label="{$t('goals.delete')}: {g.name}" title={$t('goals.delete')}><Icon name="trash" size={13} /></button>
                </span>
              </div>
              <p class="when" class:late={status(g) === 'overdue'}><Icon name="calendar" size={12} /> {deadlineText(g)}</p>
              {#each g.kpis as k, i (i)}
                {@const s = standing(k, g.deadline)}
                <div class="metric">
                  <div class="m-line">
                    <span class="m-name">{label(k)}{#if scope(k)}<span class="m-scope">{scope(k)}</span>{/if}</span>
                    <span class="m-fig" data-num><b>{now(k)}</b> / {target(k)}</span>
                  </div>
                  <div
                    class="track"
                    role="progressbar"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow={Math.round(s.fill * 100)}
                    aria-label={label(k)}
                  >
                    <div class="fill {s.tone}" style:width="{s.fill * 100}%"></div>
                  </div>
                  <span class="state {s.tone}">{$t(`goals.journal.state.${s.state}`)}</span>
                </div>
              {/each}
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </section>

  <Modal bind:open={showForm} title={editing ? $t('goals.form.editTitle') : $t('goals.form.newTitle')} size="md">
    <GoalForm
      initial={editing}
      categories={goalCategories}
      journal={{ category_id: categoryId || null, currency: displayCurrency }}
      onsubmit={save}
      oncancel={() => (showForm = false)}
    />
  </Modal>

  <ConfirmModal
    bind:open={confirmOpen}
    title={$t('goals.delete')}
    message={pendingDelete ? $t('goals.confirmDelete', { name: pendingDelete.name }) : ''}
    confirmLabel={$t('goals.delete')}
    cancelLabel={$t('common.cancel')}
    danger
    onconfirm={confirmDelete}
    oncancel={() => (pendingDelete = null)}
  />
{/if}

<style>
  /* Same surface as the "Details" banner above the filters (journal-v2.css dresses both). */
  .goals-band {
    overflow: hidden;
  }
  .band-head {
    display: flex;
    align-items: center;
    padding-right: var(--space-3);
  }
  .details-bar {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    border: none;
    background: transparent;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .details-bar:focus-visible {
    outline: none;
    background: var(--focus-bg);
  }
  .chev {
    display: inline-flex;
    transition: transform var(--dur-fast) var(--ease);
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .count {
    padding: 1px 7px;
    border-radius: var(--radius-pill);
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-variant-numeric: tabular-nums;
  }
  .details-peek {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .band-err {
    padding: 0 var(--space-4) var(--space-3);
  }
  .band-empty {
    margin: 0;
    padding: var(--space-2) var(--space-4) var(--space-5);
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  /* Cells split by hairlines on the band's own surface, like the figures below it. */
  .goal-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    margin: 0;
    padding: 0;
    list-style: none;
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  .goal {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    padding: var(--space-4);
    box-shadow: inset -1px 0 0 var(--border-subtle), inset 0 -1px 0 var(--border-subtle);
  }
  .goal-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  h4 {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pct {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-13);
    font-variant-numeric: tabular-nums;
  }
  .acts {
    display: inline-flex;
    gap: 2px;
  }
  .act {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
  }
  .act:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  .act:focus-visible {
    outline: none;
    background: var(--focus-bg);
    color: var(--text-primary);
    scale: var(--focus-scale-btn);
  }
  .when {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: calc(-1 * var(--space-2)) 0 0;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .when.late {
    color: var(--down);
  }
  .metric {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .m-line {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 2px var(--space-3);
  }
  .m-name {
    min-width: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  .m-scope {
    margin-left: 6px;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .m-fig {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    font-variant-numeric: tabular-nums;
  }
  .m-fig b {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-medium);
  }
  .track {
    height: 6px;
    border-radius: 3px;
    background: var(--bg-sunken);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    border-radius: 3px;
    background: var(--goal-color, var(--otw-teal-mid));
    transition: width var(--dur-fast) var(--ease);
  }
  .fill.warn {
    background: var(--warn);
  }
  .fill.bad {
    background: var(--down);
  }
  .state {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .state.good {
    color: var(--up);
  }
  .state.warn {
    color: var(--warn);
  }
  .state.bad {
    color: var(--down);
  }
  @media (max-width: 767px) {
    .goal-list {
      grid-template-columns: minmax(0, 1fr);
    }
    .act {
      width: 44px;
      height: 44px;
    }
  }
</style>
