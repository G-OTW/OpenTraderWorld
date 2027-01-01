<script>
  // The shared insights page: predefined researchers over one source (the journal, a
  // backtest run, a paper session). It reads like a research note: the strongest finding
  // first, one sentence per card with its evidence, and the one action that measures it
  // (the journal lab, or the strategy with the filter applied as an unsaved draft).
  // The server decides what fires; this page only words and formats it.
  import { page } from '$app/state';
  import Icon from '$lib/ui/Icon.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import { t, locale } from '$lib/i18n';
  import { fmtMoney, fmtSignedMoney, fmtNum, fmtPct, fmtSignedPct } from '$lib/format.js';
  import { installedIds, ensureInstalled } from '$lib/modules/installed.js';
  import { journalApi } from '$lib/modules/journal/api.js';
  import { SEVERITY_ICON } from '$lib/modules/journal/insights.js';
  import { insightsApi } from './api.js';
  import {
    sourceFromQuery,
    bodyOf,
    SOURCE_MODULE,
    insightParams,
    journalParams,
    evidenceParts,
    actionOf,
    weekdayName,
    duration
  } from './insights.js';

  const parsed = $derived(sourceFromQuery(page.url.searchParams));
  const source = $derived(parsed.source ?? null);
  const needed = $derived(source ? SOURCE_MODULE[source.kind] : null);
  const missing = $derived(!!needed && $installedIds != null && !$installedIds.has(needed));

  let data = $state(null);
  let error = $state('');
  let loading = $state(false);
  let categoryName = $state('');

  $effect(() => {
    ensureInstalled().catch(() => {});
  });

  // One request per address. A late answer for an address left behind is dropped.
  let seq = 0;
  $effect(() => {
    const src = source;
    const blocked = missing || $installedIds == null;
    if (!src || blocked) return;
    const mine = ++seq;
    loading = true;
    error = '';
    insightsApi
      .run(bodyOf(src, new Date().getTimezoneOffset()))
      .then((d) => mine === seq && (data = d))
      .catch((e) => mine === seq && ((error = e.message), (data = null)))
      .finally(() => mine === seq && (loading = false));
  });

  $effect(() => {
    const id = source?.kind === 'journal' ? source.filters?.category_id : null;
    categoryName = '';
    if (!id) return;
    journalApi
      .listCategories()
      .then((cats) => (categoryName = cats.find((c) => c.id === id)?.name ?? ''))
      .catch(() => {});
  });

  const cur = $derived(data?.currency ?? null);
  const plain = (v) => fmtNum(v, 2);
  const signedPlain = (v) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${fmtNum(Math.abs(v), 2)}`;
  const units = $derived({
    min: (n) => $t('insights.unit.min', { n }),
    hour: (n) => $t('insights.unit.hour', { n }),
    day: (n) => $t('insights.unit.day', { n })
  });
  const fmt = $derived({
    money: (v) => (cur ? fmtMoney(v, cur) : plain(v)),
    signedMoney: (v) => (cur ? fmtSignedMoney(v, cur) : signedPlain(v)),
    int: (v) => fmtNum(Math.round(v), 0),
    num: (v) => fmtNum(v, 2),
    pct: (v) => fmtPct(v, 1),
    signedPct: (v) => fmtSignedPct(v, 1),
    factor: (v) => `×${fmtNum(v, 2)}`,
    ratio: (v) => `${fmtNum(v, 1)}×`,
    hour: (v) => `${String(v).padStart(2, '0')}:00`,
    weekday: (v) => weekdayName(v, $locale),
    minutes: (v) => duration(v, units, (x) => fmtNum(x, 1))
  });
  const sideLabel = (label, key) => (key === 'side_drag' ? $t(`insights.side.${label}`) : label);
  const statement = (i) => $t(`insights.statement.${i.key}`, insightParams(i, fmt, sideLabel));
  const evidence = (i) => evidenceParts(i.evidence, fmt).map(([k, p]) => $t(k, p));
  const journalText = (i, prefix) => $t(`${prefix}.${i.key}`, journalParams(i, fmt));

  const title = $derived.by(() => {
    if (!source) return '';
    if (source.kind === 'journal') return categoryName ? $t('insights.source.journalIn', { name: categoryName }) : $t('insights.source.journal');
    const name = data?.source?.name ?? '';
    return $t(`insights.source.${source.kind}`, { name });
  });
  const back = $derived.by(() => {
    if (!source) return '/';
    if (source.kind === 'journal') return '/journal';
    if (source.kind === 'backtest') return `/backtest?run=${source.run}`;
    return `/robots/${source.session}`;
  });

  const findings = $derived(data?.insights ?? []);
  const journalOwn = $derived([
    ...(data?.behavior ?? []).map((i) => ({ ...i, prefix: 'journal.behavior.insight' })),
    ...(data?.exposure ?? []).map((i) => ({ ...i, prefix: 'journal.exposure.warning' }))
  ]);
  const few = $derived(!!data && data.sample < data.min_sample);
</script>

<div class="insights-page">
  <PageHeader title={$t('insights.title')} subtitle={title}>
    {#snippet actions()}
      <a class="back" href={back}><Icon name="arrow-left" size={14} /> {$t('insights.back')}</a>
    {/snippet}
  </PageHeader>

  {#if parsed.error}
    <p class="note">{$t(parsed.error)}</p>
  {:else if missing}
    <div class="note card">
      <p>{$t('insights.missing', { module: $t(`insights.module.${needed}`) })}</p>
      <a href="/settings">{$t('insights.openSettings')}</a>
    </div>
  {:else}
    <ErrorText {error} />
    {#if loading && !data}
      <p class="note" aria-live="polite">{$t('insights.loading')}</p>
    {/if}
    {#if data}
      <p class="sample">
        {$t('insights.sample', { n: fmt.int(data.sample) })}
        {#if data.unmeasured > 0}{$t('insights.unmeasured', { n: fmt.int(data.unmeasured) })}{/if}
        {#if data.currency == null}{$t('insights.accountCurrency')}{/if}
      </p>

      {#if few}
        <div class="empty card">
          <span class="icon"><Icon name="lightbulb" size={16} /></span>
          <p>{$t('insights.empty.few', { min: fmt.int(data.min_sample), n: fmt.int(data.sample) })}</p>
          <!-- The way to a larger sample, per source: more trades in the journal, a longer
               run, or more time for the paper session. -->
          <div class="next">
            {#if source.kind === 'journal'}
              <a class="act" href="/journal?view=import"><Icon name="download" size={13} /> {$t('insights.few.import')}</a>
              <a class="act" href="/journal?view=trades"><Icon name="plus" size={13} /> {$t('insights.few.log')}</a>
            {:else if source.kind === 'backtest'}
              <a class="act" href="/backtest?run={source.run}"><Icon name="play" size={13} /> {$t('insights.few.backtest')}</a>
            {:else if source.kind === 'paper'}
              <a class="act" href="/robots/{source.session}"><Icon name="clock" size={13} /> {$t('insights.few.paper')}</a>
            {/if}
          </div>
        </div>
      {:else if !findings.length}
        <div class="empty card good">
          <span class="icon"><Icon name="check-circle" size={16} /></span>
          <p>{$t('insights.empty.none', { n: fmt.int(data.sample) })}</p>
        </div>
      {:else}
        <ol class="cards">
          {#each findings as i, n (i.key)}
            {@const act = actionOf(i, source)}
            <li class="card finding {i.severity}" class:lead={n === 0}>
              <span class="icon"><Icon name={SEVERITY_ICON[i.severity] ?? 'lightbulb'} size={n === 0 ? 17 : 15} /></span>
              <div class="body">
                <p class="text">{statement(i)}</p>
                <p class="evidence">{evidence(i).join(' · ')}</p>
              </div>
              {#if act}
                <a class="act" href={act.href}>
                  <Icon name={act.kind === 'lab' ? 'flask' : 'filter'} size={13} />
                  {$t(act.kind === 'lab' ? 'insights.action.lab' : 'insights.action.filter')}
                </a>
              {:else if i.key === 'fees_no_schedule'}
                <a class="act" href="/journal?view=fees">
                  <Icon name="coins" size={13} />
                  {$t('insights.action.addSchedule')}
                </a>
              {/if}
            </li>
          {/each}
        </ol>
      {/if}

      {#if journalOwn.length}
        <section class="journal-own">
          <h2>{$t('insights.journalOwn')}</h2>
          <ul class="cards">
            {#each journalOwn as i, n (n)}
              <li class="card finding {i.severity}">
                <span class="icon"><Icon name={SEVERITY_ICON[i.severity] ?? 'lightbulb'} size={15} /></span>
                <div class="body"><p class="text">{journalText(i, i.prefix)}</p></div>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    {/if}
  {/if}
</div>

<style>
  /* Design V2: the module header, surface cards on the page background (ring, no border),
     a severity edge and icon tile per finding, evidence in mono tabular. Rules carry a
     leading :root so they win over the base element styles. */
  :global(:root) .insights-page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 100%;
    padding: var(--space-3) var(--space-3) var(--space-6);
    background: var(--bg-page);
  }
  :global(:root) .insights-page :global(.page-header) {
    margin-bottom: 0;
  }
  :global(:root) .insights-page :global(.page-header h1) {
    color: var(--text-primary);
    font-size: 22px;
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-title);
    line-height: 1.3;
  }
  :global(:root) .insights-page :global(.page-header .titles p) {
    color: var(--text-muted);
    font-size: var(--text-13);
  }

  /* Back: the 36px surface chip the other module headers use. */
  :global(:root) .insights-page .back {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding: 0 12px;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    text-decoration: none;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .insights-page .back:hover {
    background: var(--bg-subtle);
  }

  :global(:root) .insights-page :is(.sample, .note) {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  :global(:root) .insights-page h2 {
    margin: 0 0 var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  :global(:root) .insights-page .card {
    --edge: var(--border);
    --tile: var(--neutral-chip-bg);
    --tile-fg: var(--neutral-chip);
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: inset 3px 0 0 var(--edge), var(--ring-surface);
    padding: 14px var(--space-4) 14px 18px;
  }
  :global(:root) .insights-page .card.good {
    --edge: var(--up);
    --tile: var(--up-bg);
    --tile-fg: var(--up);
  }
  :global(:root) .insights-page .card.warn {
    --edge: var(--otw-amber);
    --tile: var(--warn-bg);
    --tile-fg: var(--warn);
  }
  :global(:root) .insights-page .note.card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    color: var(--text-secondary);
  }
  :global(:root) .insights-page .note.card a {
    color: var(--text-link);
    font-weight: var(--weight-medium);
  }

  :global(:root) .insights-page .icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 30px;
    height: 30px;
    border-radius: var(--radius-md);
    background: var(--tile);
    color: var(--tile-fg);
  }
  :global(:root) .insights-page .lead .icon {
    width: 34px;
    height: 34px;
  }

  :global(:root) .insights-page .empty {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  :global(:root) .insights-page .empty p {
    margin: 0;
  }
  :global(:root) .insights-page .next {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-left: auto;
  }

  :global(:root) .insights-page .cards {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  :global(:root) .insights-page .finding {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
  }
  :global(:root) .insights-page .finding.lead {
    padding: 18px var(--space-5) 18px 22px;
  }
  :global(:root) .insights-page .body {
    flex: 1;
    min-width: 0;
    padding-top: 5px;
  }
  :global(:root) .insights-page .lead .body {
    padding-top: 6px;
  }
  :global(:root) .insights-page .text {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-14);
    line-height: 1.5;
  }
  :global(:root) .insights-page .lead .text {
    font-size: var(--text-16);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-title);
  }
  :global(:root) .insights-page .evidence {
    margin: 6px 0 0;
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    font-variant-numeric: tabular-nums;
  }

  /* Action: a small chip inside the card, sunken fill, link-coloured icon. */
  :global(:root) .insights-page .act {
    flex: none;
    align-self: center;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 10px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
    text-decoration: none;
    white-space: nowrap;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .insights-page .act :global(svg) {
    color: var(--text-link);
  }
  :global(:root) .insights-page .act:hover {
    background: var(--bg-subtle);
  }
  :global(:root) .insights-page :is(.back, .act, .note.card a):focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }

  :global(:root) .insights-page .journal-own {
    margin-top: var(--space-3);
  }

  @media (max-width: 640px) {
    :global(:root) .insights-page .finding {
      flex-wrap: wrap;
    }
    :global(:root) .insights-page .finding .act {
      margin-left: calc(30px + var(--space-3));
    }
  }
</style>
