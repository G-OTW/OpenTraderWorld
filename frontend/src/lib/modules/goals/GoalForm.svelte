<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Add/edit a goal: name, deadline, details, an editable KPI table (name, target, current,
  // points, reached) and the statistics of the Trading Journal the goal follows.
  import { untrack } from 'svelte';
  import { blankKpi, COLOR_SWATCHES } from './api.js';
  import { blankJournalKpi, describe, fmtMetric, isAutoName, isJournalKpi, JOURNAL_METRICS, metricOf } from './journal.js';
  import { journalApi } from '$lib/modules/journal/api.js';
  import { installedIds } from '$lib/modules/installed.js';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import QuickReminderButton from '$lib/modules/remindme/QuickReminderButton.svelte';
  import { t } from '$lib/i18n';

  // `journal`: a new goal starts on a journal statistic ({ category_id, currency }) instead
  // of a metric filled by hand.
  let { initial = null, categories = [], journal = null, onsubmit = () => {}, oncancel = () => {} } = $props();

  let g = $state(blank());
  // "No limit" keeps the typed date aside, so switching back does not lose it.
  let when = $state(untrack(() => (initial?.deadline ? 'before' : 'none')));
  let busy = $state(false);
  let err = $state('');

  // The journal's lists, for the statistics section. Without the journal module the section
  // only shows on a goal that already follows it, so an edit never drops those metrics.
  let ctx = $state(null);
  const hasJournal = $derived($installedIds === null || $installedIds.has('journal'));
  $effect(() => {
    if (!hasJournal) return;
    Promise.all([journalApi.listCategories(), journalApi.listStrategies(), journalApi.getSettings()])
      .then(([cats, strategies, settings]) => {
        ctx = { categories: cats, strategies, currency: settings.display_currency };
      })
      .catch((e) => (err = e.message));
  });

  function blank() {
    const base = {
      name: '', deadline: '', details: '', category: '', color: '',
      kpis: journal ? [] : [blankKpi()],
      stats: journal ? [blankJournalKpi(journal)] : []
    };
    if (initial) {
      return {
        // A generated name is written again on save, so it follows the new target.
        name: isAutoName($t, initial.name ?? '') ? '' : (initial.name ?? ''),
        deadline: initial.deadline ?? '',
        details: initial.details ?? '',
        category: initial.category ?? '',
        color: initial.color ?? '',
        kpis: (initial.kpis ?? []).filter((k) => !isJournalKpi(k)).map((k) => ({ ...blankKpi(), ...k })),
        stats: (initial.kpis ?? [])
          .filter(isJournalKpi)
          .map((k) => ({ target: k.target, points: k.points ?? 1, source: { ...k.source } }))
      };
    }
    return base;
  }

  function addKpi() {
    g.kpis = [...g.kpis, blankKpi()];
  }
  function removeKpi(i) {
    g.kpis = g.kpis.filter((_, idx) => idx !== i);
  }

  function addStat() {
    g.stats = [...g.stats, blankJournalKpi({ ...journal, currency: ctx?.currency ?? journal?.currency })];
  }
  function removeStat(i) {
    g.stats = g.stats.filter((_, idx) => idx !== i);
  }
  /** A new statistic takes the bound that makes sense for it (a drawdown: at most). */
  function pickMetric(s, key) {
    s.source.metric = key;
    s.source.op = metricOf(key)?.cap ? 'lte' : 'gte';
  }

  const metricOptions = $derived(JOURNAL_METRICS.map((m) => ({ value: m.key, label: $t(m.label) })));
  const boundOptions = $derived([
    { value: 'gte', label: $t('goals.journal.atLeast') },
    { value: 'lte', label: $t('goals.journal.atMost') }
  ]);
  /** "All", the journal's own entries, and the goal's one if it was deleted since. */
  function scopeOptions(all, list, id) {
    const opts = [{ value: '', label: all }, ...(list ?? []).map((c) => ({ value: c.id, label: c.name, color: c.color ?? undefined }))];
    // Not in the list: deleted since, or the list is still loading.
    if (id && !list?.some((c) => c.id === id)) opts.push({ value: id, label: list ? $t('goals.journal.deleted') : '…' });
    return opts;
  }
  function unitOf(source) {
    const unit = metricOf(source.metric)?.unit;
    return unit === 'money' ? source.currency : unit === 'pct' ? '%' : '';
  }

  // Left empty, the name is the first statistic in words: "Current equity: at least $15,000".
  const autoName = $derived.by(() => {
    const first = g.stats.find((s) => s.target !== null && s.target !== '');
    return first ? describe($t, first.source, Number(first.target)) : '';
  });
  const weighted = $derived(g.stats.length + g.kpis.length > 1);

  function num(v) {
    return v === '' || v === null || v === undefined ? 0 : Number(v);
  }

  function payload() {
    return {
      name: g.name.trim() || autoName,
      deadline: (when === 'before' && g.deadline) || null,
      details: g.details,
      category: (g.category || '').trim(),
      color: g.color || null,
      kpis: [
        ...g.stats.map((s) => ({
          name: $t(metricOf(s.source.metric)?.label ?? s.source.metric),
          target: num(s.target),
          points: num(s.points),
          source: { ...s.source, category_id: s.source.category_id || null, strategy_id: s.source.strategy_id || null }
        })),
        ...g.kpis
          .filter((k) => (k.name || '').trim() !== '')
          .map((k) => ({
            name: k.name.trim(),
            target: num(k.target),
            current: num(k.current),
            points: num(k.points),
            reached: !!k.reached
          }))
      ]
    };
  }

  async function submit() {
    if (busy) return;
    busy = true;
    err = '';
    try {
      await onsubmit(payload());
    } catch (e) {
      err = e.message;
    } finally {
      busy = false;
    }
  }

  // For the reminder button: ensure the goal exists (saving on create) and return its
  // link info. Returns null if the goal has no name yet.
  async function resolveLink() {
    const name = g.name.trim() || autoName;
    if (!name) return null;
    if (initial?.id) return { linkedId: initial.id, linkedName: name, defaultName: name };
    const saved = await onsubmit(payload(), { keepOpen: true });
    if (!saved?.id) return null;
    return { linkedId: saved.id, linkedName: name, defaultName: name };
  }
</script>

{#snippet journalStats()}
  <div class="kpis stats">
    <div class="kpi-head">
      <span>{$t('goals.journal.title')} <span class="hint">{$t('goals.journal.hint')}</span></span>
      <button type="button" class="mini" onclick={addStat} disabled={!ctx}><Icon name="plus" size={12} /> {$t('goals.journal.add')}</button>
    </div>
    {#each g.stats as s, i (s)}
      <div class="stat-row" role="group" aria-label={$t(metricOf(s.source.metric)?.label ?? s.source.metric)}>
        <div class="line what">
          <Dropdown
            float
            value={s.source.metric}
            options={metricOptions}
            ariaLabel={$t('goals.journal.statistic')}
            onpick={(v) => pickMetric(s, v)}
          />
          <Dropdown float bind:value={s.source.op} options={boundOptions} ariaLabel={$t('goals.journal.bound')} />
          <span class="target">
            <input
              type="number"
              step="any"
              required
              bind:value={s.target}
              aria-label={$t('goals.detail.target')}
              placeholder={$t('goals.detail.target')}
            />
            {#if unitOf(s.source)}<span class="unit">{unitOf(s.source)}</span>{/if}
          </span>
          <button type="button" class="x" onclick={() => removeStat(i)} aria-label={$t('goals.form.remove')}><Icon name="x" size={13} /></button>
        </div>
        <div class="line scope" class:weighted>
          <Dropdown
            float
            value={s.source.category_id ?? ''}
            options={scopeOptions($t('journal.page.categories.all'), ctx?.categories, s.source.category_id)}
            ariaLabel={$t('goals.form.category')}
            onpick={(v) => (s.source.category_id = v || null)}
          />
          <Dropdown
            float
            value={s.source.strategy_id ?? ''}
            options={scopeOptions($t('journal.breakdown.filter.anyStrategy'), ctx?.strategies, s.source.strategy_id)}
            ariaLabel={$t('journal.breakdown.filter.strategy')}
            onpick={(v) => (s.source.strategy_id = v || null)}
          />
          {#if weighted}
            <label class="target">
              <input type="number" step="any" min="0" bind:value={s.points} aria-label={$t('goals.form.points')} />
              <span class="unit">{$t('goals.detail.pts')}</span>
            </label>
          {/if}
        </div>
        {#if metricOf(s.source.metric)?.loss}
          <p class="note">{$t('goals.journal.lossHint')}</p>
        {/if}
        {#if s.source.op === 'lte' && Number(s.target) < 0}
          <p class="note warn">{$t('goals.journal.floorHint', { target: fmtMetric(s.source, Number(s.target)) })}</p>
        {/if}
      </div>
    {/each}
  </div>
{/snippet}

<form
  class="goal-form goals-modal"
  onsubmit={(e) => {
    e.preventDefault();
    submit();
  }}
>
  <label class="field">
    <span>{$t('goals.form.name')}</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input bind:value={g.name} autofocus placeholder={autoName || $t('goals.form.namePlaceholder')} />
  </label>

  {#if journal}{@render journalStats()}{/if}

  <div class="field">
    <span>{$t('goals.form.deadline')}</span>
    <div class="when">
      <Tabs
        variant="seg"
        ariaLabel={$t('goals.form.deadline')}
        tabs={[
          { id: 'none', label: $t('goals.form.noLimit') },
          { id: 'before', label: $t('goals.form.beforeDate') }
        ]}
        bind:value={when}
      />
      {#if when === 'before'}
        <input type="date" required bind:value={g.deadline} aria-label={$t('goals.form.deadline')} />
      {/if}
    </div>
  </div>

  <label class="field">
    <span>{$t('goals.form.category')}</span>
    <input bind:value={g.category} list="goal-categories" placeholder={$t('goals.form.categoryPlaceholder')} />
    <datalist id="goal-categories">
      {#each categories as c}<option value={c}></option>{/each}
    </datalist>
  </label>

  <div class="field">
    <span>{$t('goals.form.color')}</span>
    <div class="swatches">
      {#each COLOR_SWATCHES as sw}
        <button
          type="button"
          class="swatch"
          class:none={sw.hex === ''}
          class:active={(g.color || '') === sw.hex}
          style:background={sw.hex || 'transparent'}
          title={sw.hex ? sw.name : $t('common.colorNone')}
          aria-label={sw.hex ? sw.name : $t('common.colorNone')}
          onclick={() => (g.color = sw.hex)}
        ></button>
      {/each}
    </div>
  </div>

  {#if !journal && (hasJournal || g.stats.length)}{@render journalStats()}{/if}

  <div class="kpis">
    <div class="kpi-head">
      <span>{$t('goals.form.metrics')}</span>
      <button type="button" class="mini" onclick={addKpi}><Icon name="plus" size={12} /> {$t('goals.form.addMetric')}</button>
    </div>
    <!-- The rows live in a bounded box: past 5 metrics it scrolls instead of growing the
         modal, and the scrollbar stays hidden so the panel keeps a clean edge. -->
    {#if g.kpis.length}
    <div class="kpi-box">
      <div class="kpi-row labels">
        <span>{$t('goals.form.metricName')}</span>
        <span>{$t('goals.detail.target')}</span>
        <span>{$t('goals.detail.now')}</span>
        <span>{$t('goals.form.points')}</span>
        <span class="ctr">{$t('goals.form.done')}</span>
        <span></span>
      </div>
      <div class="kpi-scroll">
        {#each g.kpis as k, i}
          <div class="kpi-row">
            <input bind:value={k.name} placeholder={$t('goals.form.metricName')} />
            <input type="number" step="any" bind:value={k.target} aria-label={$t('goals.detail.target')} placeholder={$t('goals.detail.target')} />
            <input type="number" step="any" bind:value={k.current} aria-label={$t('goals.detail.now')} placeholder={$t('goals.detail.now')} />
            <input type="number" step="any" bind:value={k.points} aria-label={$t('goals.form.points')} placeholder={$t('goals.form.points')} />
            <input type="checkbox" bind:checked={k.reached} aria-label={$t('goals.form.done')} />
            <button type="button" class="x" onclick={() => removeKpi(i)} aria-label={$t('goals.form.remove')}><Icon name="x" size={13} /></button>
          </div>
        {/each}
      </div>
    </div>
    {/if}
  </div>

  <label class="field">
    <span>{$t('goals.detail.details')}</span>
    <textarea bind:value={g.details} rows="3" placeholder={$t('goals.form.optional')}></textarea>
  </label>

  <QuickReminderButton variant="inline" title={$t('goals.addReminder')} kind="goal" {resolveLink} />

  <ErrorText error={err} />

  <div class="actions modal-actions">
    <button type="button" class="ghost" onclick={oncancel}>{$t('common.cancel')}</button>
    <button type="submit" class="primary" disabled={busy}>{initial ? $t('common.save') : $t('goals.addGoal')}</button>
  </div>
</form>

<style>
  .goal-form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .kpi-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin-bottom: var(--space-1);
  }
  .mini {
    background: transparent;
    border: 1px solid var(--border);
    color: var(--text);
    border-radius: var(--radius);
    padding: 3px var(--space-2);
    cursor: pointer;
    font-size: var(--text-xs);
    text-transform: none;
    letter-spacing: 0;
  }
  /* Bounded panel around the rows so the metric block reads as one object. */
  .kpi-box {
    border: 0.5px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
    padding: var(--space-2);
  }
  /* 5 rows (row + gap) then it scrolls; the bar is hidden on every engine. */
  .kpi-scroll {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-height: calc(5 * 32px + 4 * var(--space-2));
    overflow-y: auto;
    scrollbar-width: none; /* Firefox */
    -ms-overflow-style: none; /* IE/Edge */
  }
  .kpi-scroll::-webkit-scrollbar {
    display: none; /* Chrome/Safari */
  }
  .kpi-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 86px 86px 72px 32px 26px;
    gap: var(--space-2);
    align-items: center;
  }
  .kpi-row input {
    height: 32px;
  }
  .kpi-row.labels {
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    padding-bottom: var(--space-2);
    margin-bottom: var(--space-2);
    border-bottom: 0.5px solid var(--border);
  }
  .kpi-row.labels span {
    padding-left: 2px;
  }
  .kpi-row.labels .ctr {
    text-align: center;
    padding-left: 0;
  }
  .kpi-row input[type='checkbox'] {
    width: 16px;
    height: auto;
    justify-self: center;
  }
  /* Journal statistics: two lines each (what and how much, then which trades), one hairline
     between them. */
  .hint {
    color: var(--text-muted);
    font-weight: var(--weight-regular);
  }
  .stat-row {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) 0;
  }
  .stat-row + .stat-row {
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  .line {
    display: grid;
    gap: var(--space-2);
    align-items: center;
  }
  .line.what {
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr) minmax(0, 1.1fr) 28px;
  }
  .line.scope {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 28px;
  }
  .line.scope.weighted {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 104px 28px;
  }
  /* The unit sits inside the figure's field. */
  .target {
    position: relative;
    display: block;
  }
  .target input {
    width: 100%;
  }
  .target input:not(:only-child) {
    padding-right: 48px;
  }
  .unit {
    position: absolute;
    inset: 0 10px 0 auto;
    display: flex;
    align-items: center;
    color: var(--text-muted);
    font-size: var(--text-12);
    pointer-events: none;
  }
  .note {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .note.warn {
    color: var(--warn);
  }
  .when {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .swatches {
    display: flex;
    gap: 6px;
  }
  .swatch {
    width: 22px;
    height: 22px;
    border-radius: 0;
    border: 0.5px solid var(--border-control);
    cursor: pointer;
  }
  /* "No colour": a neutral tile with a diagonal slash. */
  .swatch.none {
    background-image: linear-gradient(
      to top right,
      transparent calc(50% - 0.5px),
      var(--border-control) calc(50% - 0.5px),
      var(--border-control) calc(50% + 0.5px),
      transparent calc(50% + 0.5px)
    );
  }
  .swatch.active {
    border: 1.5px solid var(--text);
    outline: 1px solid var(--accent);
    outline-offset: 1px;
  }
  .x {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
  }
  .x:hover {
    color: var(--red);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  /* A metric reflows into three lines: its name, the three figures side by side, then
     done and remove. The legend row takes the same shape, so each figure keeps its name. */
  @media (max-width: 600px) {
    .line.what,
    .line.scope,
    .line.scope.weighted {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .line.what > :first-child {
      grid-column: 1 / -1;
    }
    .line.what .x {
      grid-column: 2;
      justify-self: end;
    }
    .kpi-row,
    .kpi-row:not(.labels) {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      row-gap: var(--space-2);
    }
    .kpi-row > :first-child {
      grid-column: 1 / -1;
    }
    .kpi-row > :nth-child(5) {
      grid-column: 1;
    }
    .kpi-row > :nth-child(6) {
      grid-column: 3;
      justify-self: end;
    }
    .kpi-row.labels .ctr {
      text-align: left;
      padding-left: 2px;
    }
    .kpi-row:not(.labels) {
      padding-bottom: var(--space-2);
      border-bottom: 0.5px solid var(--border);
    }
    .kpi-row:not(.labels):last-child {
      border-bottom: 0;
    }
    .kpi-row input {
      height: 40px;
    }
    .kpi-row input[type='checkbox'] {
      width: 24px;
      height: 24px;
      justify-self: start;
    }
    .kpi-scroll {
      max-height: none;
    }
    .x,
    .mini {
      min-width: 44px;
      min-height: 44px;
    }
    .swatches {
      flex-wrap: wrap;
      gap: var(--space-2);
    }
    .swatch {
      width: 32px;
      height: 32px;
    }
    .actions button {
      min-height: 44px;
    }
  }
</style>
