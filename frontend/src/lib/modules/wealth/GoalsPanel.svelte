<script>
  // Goals and FIRE: a target net worth and date, what a month costs, and what the curve says
  // about them. Growth is measured from the curve over at least 12 months; with less, the
  // projection says so instead of drawing a date from two points.
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Delta from '$lib/ui/charts/Delta.svelte';
  import { wealthApi } from './api.js';
  import { money, pct } from './view.js';
  import { t } from '$lib/i18n';
  import Icon from '$lib/ui/Icon.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { fmtDate } from '$lib/format.js';

  let { settings = $bindable(), reloadKey = 0 } = $props();

  let goals = $state(null);
  let error = $state('');
  let saveError = $state('');
  let saving = $state(false);
  let form = $state({ goal_value: '', goal_date: '', monthly_expenses: '' });

  $effect(() => {
    form = {
      goal_value: settings?.goal_value ?? '',
      goal_date: settings?.goal_date ?? '',
      monthly_expenses: settings?.monthly_expenses ?? ''
    };
  });

  $effect(() => {
    void reloadKey;
    void settings;
    load();
  });

  async function load() {
    error = '';
    try {
      goals = await wealthApi.goals();
    } catch (e) {
      error = e.message;
    }
  }

  const num = (v) => (v === '' || v == null ? null : Number(v));

  async function save() {
    saving = true;
    saveError = '';
    try {
      settings = await wealthApi.savePreferences({
        goal_value: num(form.goal_value),
        goal_date: form.goal_date || null,
        monthly_expenses: num(form.monthly_expenses),
        stale_notify: settings.stale_notify,
        stale_channels: settings.stale_channels ?? [],
        cpi_series_id: settings.cpi_series_id ?? null
      });
    } catch (e) {
      saveError = e.message;
    }
    saving = false;
  }

  const cur = $derived(goals?.display_currency ?? settings?.display_currency ?? 'USD');
  const p = $derived(goals?.projection ?? null);
  const na = $derived($t('wealth.page.na'));
  // Progress toward the target net worth, 0..100 for the meter (the label keeps the true
  // share, which can pass 100).
  const progress = $derived(
    goals?.goal_value > 0 && goals?.net_worth != null ? (goals.net_worth / goals.goal_value) * 100 : null
  );
  const noHistory = $derived(goals?.growth_unavailable === 'insufficient_history');
  // Dates read in the app locale.
  const day = (v) => fmtDate(v);
  // One sentence, in words, of what the measured curve says about the goal.
  const sentence = $derived.by(() => {
    if (!goals) return '';
    const state = p?.state ?? 'no_goal';
    if (state === 'projected' && p?.date)
      return $t('wealth.goals.sentence.projected', {
        growth: pct(goals.growth_pct_year),
        target: money(goals.goal_value, cur),
        date: day(p.date)
      });
    if (state === 'reached') return $t('wealth.goals.sentence.reached', { target: money(goals.goal_value, cur) });
    if (state === 'unreachable') return $t('wealth.goals.sentence.unreachable', { growth: pct(goals.growth_pct_year) });
    if (state === 'no_goal') return $t('wealth.goals.sentence.noGoal');
    return '';
  });
  const round1 = (v) => (v == null ? null : Math.round(v * 10) / 10);

  // The figures inside a translated sentence are set in mono. Splits the text on
  // each figure it was built from; the words stay as the translation wrote them.
  function figures(text, vals) {
    let parts = [{ t: text, m: false }];
    for (const v of vals.filter(Boolean)) {
      parts = parts.flatMap((x) =>
        x.m ? [x] : x.t.split(v).flatMap((seg, i) => (i ? [{ t: v, m: true }, { t: seg, m: false }] : [{ t: seg, m: false }]))
      );
    }
    return parts.filter((x) => x.t);
  }
  const sentenceFigs = $derived(
    goals ? [money(goals.goal_value, cur), pct(goals.growth_pct_year), p?.date ? day(p.date) : ''] : []
  );
</script>

{#snippet rich(text, vals)}{#each figures(text, vals) as part, i (i)}{#if part.m}<span class="mono">{part.t}</span>{:else}{part.t}{/if}{/each}{/snippet}

<div class="mw-goals">
  <div class="mw-g12">
    <form class="mw-card mw-goal" onsubmit={(e) => { e.preventDefault(); save(); }}>
      <div class="mw-card-h"><h3>{$t('wealth.goals.setTitle')}</h3></div>
      <div class="mw-card-b">
        <label class="mw-fl"><span class="mw-lab">{$t('wealth.goals.goalValueShort')}</span>
          <span class="mw-in"><input type="number" min="0" step="any" bind:value={form.goal_value} /><span class="mw-unit">{cur}</span></span></label>
        <label class="mw-fl"><span class="mw-lab">{$t('wealth.goals.goalDate')}</span>
          <span class="mw-in"><input type="date" bind:value={form.goal_date} /></span></label>
        <label class="mw-fl"><span class="mw-lab">{$t('wealth.goals.expensesShort')}</span>
          <span class="mw-in"><input type="number" min="0" step="any" bind:value={form.monthly_expenses} /><span class="mw-unit">{cur}</span></span></label>
        <ErrorText error={saveError} />
        <div class="mw-card-act"><button class="primary" type="submit" disabled={saving}>{saving ? $t('common.saving') : $t('wealth.goals.save')}</button></div>
      </div>
    </form>

    <section class="mw-card mw-prog" aria-busy={!goals && !error}>
      <header class="mw-prog-h">
        <h3>{$t('wealth.goals.progress')}</h3>
        {#if goals?.goal_date}<span class="mw-prog-date">{$t('wealth.goals.targetDate')} <span class="mono">{day(goals.goal_date)}</span></span>{/if}
      </header>
      {#if error}
        <ErrorText {error} />
      {:else if !goals}
        <Skeleton rows={3} height="1.6rem" gap="var(--space-3)" />
      {:else}
        {#if progress != null}
          <div class="mw-prog-fig">
            <span class="mw-prog-nw">{money(goals.net_worth, cur)}</span>
            <span class="mw-prog-of">{@render rich($t('wealth.goals.ofTargetShort', { target: money(goals.goal_value, cur) }), [money(goals.goal_value, cur)])}</span>
            <span class="mw-chip">{pct(progress)}</span>
          </div>
          <!-- The fill carries the progress, capped at the full bar; the label keeps the true share. -->
          <div class="mw-meter" role="meter" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.min(100, Math.round(progress))} aria-label={$t('wealth.goals.progress')}>
            <span class="mw-meter-fill" style:width="{Math.max(0, Math.min(100, progress))}%"></span>
          </div>
        {/if}
        {#if noHistory}
          <EmptyState icon="timeline" title={$t('wealth.goals.noProjection')} description={$t('wealth.goals.reason.insufficient_history')} compact />
        {:else}
          <div class="mw-status">
            <span class="mw-sentence"><Icon name="flag" size={15} /><span>{@render rich(sentence, sentenceFigs)}</span></span>
            {#if goals.on_track != null}
              <span class="mw-track" class:ok={goals.on_track} class:late={!goals.on_track}>
                <span class="dot" aria-hidden="true"></span>{goals.on_track ? $t('wealth.goals.onTrack') : $t('wealth.goals.late', { date: day(goals.goal_date) })}
              </span>
            {/if}
          </div>
        {/if}
      {/if}
    </section>
  </div>

  {#if goals}
    {@const fireNa = goals.fire_number == null}
    {@const savedNa = goals.savings_12m == null}
    <section class="mw-kpis" aria-label={$t('wealth.goals.tab')}>
      <div class="mw-kpi">
        <p>{$t('wealth.page.netWorth')}</p>
        <div class="mw-kpi-v">{money(goals.net_worth, cur)}</div>
      </div>
      <div class="mw-kpi">
        <p>{$t('wealth.goals.fire')}</p>
        <div class="mw-kpi-v" class:na={fireNa}>{money(goals.fire_number, cur, na)}</div>
        <div class="mw-kpi-s">{#if fireNa}{$t('wealth.goals.needExpenses')}{:else}{@render rich($t('wealth.goals.fireProgress', { pct: pct(goals.fire_progress_pct) }), [pct(goals.fire_progress_pct)])}{/if}</div>
      </div>
      <div class="mw-kpi">
        <p>{$t('wealth.goals.savings')}</p>
        <div class="mw-kpi-v" class:na={savedNa}>{money(goals.savings_12m, cur, na)}</div>
        <div class="mw-kpi-s">{#if savedNa}{$t('wealth.goals.reason.insufficient_history')}{:else}{@render rich($t('wealth.goals.marketEffect', { amount: money(goals.market_effect_12m, cur) }), [money(goals.market_effect_12m, cur)])}{/if}</div>
      </div>
      <div class="mw-kpi">
        <p>{$t('wealth.goals.savingsRate')}</p>
        <div class="mw-kpi-v" class:na={goals.savings_rate_pct == null}><Delta value={round1(goals.savings_rate_pct)} digits={1} size="md" empty={na} /></div>
        <div class="mw-kpi-s">
          {#if goals.savings_rate_pct == null}{goals.monthly_expenses ? $t('wealth.goals.reason.insufficient_history') : $t('wealth.goals.needExpenses')}
          {:else}{$t('wealth.goals.ofIncome')}{/if}
        </div>
      </div>
      <div class="mw-kpi">
        <p>{$t('wealth.goals.growth')}</p>
        <div class="mw-kpi-v" class:na={goals.growth_pct_year == null}><Delta value={round1(goals.growth_pct_year)} digits={1} size="md" empty={na} /></div>
        <div class="mw-kpi-s">
          {#if goals.growth_unavailable}{$t(`wealth.goals.reason.${goals.growth_unavailable}`)}
          {:else}{@render rich($t('wealth.goals.over', { n: goals.history_months }), [String(goals.history_months)])}{/if}
        </div>
      </div>
    </section>
    <p class="mw-note"><Icon name="info" size={13} /><span>{$t('wealth.goals.method')}</span></p>
  {/if}
</div>

<style>
  h3 {
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    margin: 0 0 var(--space-3);
  }
</style>
