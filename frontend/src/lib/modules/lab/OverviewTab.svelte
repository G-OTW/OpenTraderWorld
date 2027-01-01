<script>
  // Overview: what the study asks and in which context, its tags, the universes it runs on,
  // the key findings (the key figures of the latest runs and batches, by their catalog view),
  // its last report and its latest runs.
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Fig from './Fig.svelte';
  import { labApi, STATUS_TONE } from './api.js';
  import { actionLabel, fmtMs, runLabel, trOr, viewText } from './format.js';
  import { assetParts, currencyOf, defaultColumns, humanKey, keyFigures, labelParams, pluralKey, resolvePath, viewOf } from './logic.js';
  import { ago, fmtDateTime } from '$lib/format.js';
  import { t } from '$lib/i18n';

  const LAST = 5;
  const FINDINGS = 4; // single runs shown
  const BATCHES = 2; // batches shown
  const FIGS = 4; // key figures per run
  const ROWS = 5; // assets per batch

  // props: study, universes (the library), runs, actions, template (the study's, if any),
  //        ongo(tab), onopen(runId), onopengroup(groupId)
  let {
    study,
    universes = [],
    runs = [],
    actions = [],
    template = null,
    ongo = () => {},
    onopen = () => {},
    onopengroup = () => {}
  } = $props();

  let singles = $state([]); // [{ run, action, figures }]
  let batches = $state([]); // [{ group_id, action, comparison }]

  const actionOf = (id) => actions.find((a) => a.id === id) ?? null;

  // The latest done runs of actions that declare a view, one per action, and the latest
  // batches. Runs are listed without results: the few shown are read in full.
  $effect(() => {
    const list = runs;
    const cat = actions;
    let gone = false;
    const seen = new Set();
    const picks = [];
    const groups = [];
    for (const r of list) {
      if (r.status !== 'done') continue;
      if (r.group_id) {
        if (!groups.includes(r.group_id) && groups.length < BATCHES) groups.push(r.group_id);
        continue;
      }
      const a = cat.find((x) => x.id === r.action_id);
      if (!viewOf(a) || seen.has(r.action_id) || picks.length >= FINDINGS) continue;
      seen.add(r.action_id);
      picks.push({ run: r, action: a });
    }
    Promise.all(
      picks.map((p) =>
        labApi
          .runDetail(p.run.id)
          .then((d) => ({
            ...p,
            figures: keyFigures(p.action, d.result, FIGS).map((m) => {
              const unit = m.unit_path ? resolvePath(d.result, m.unit_path) : null;
              return { ...m, params: labelParams(m, d.result), currency: currencyOf(m, null, d.result), unit: typeof unit === 'string' && unit ? unit : null };
            }),
            intraday: typeof d.result?.intraday === 'boolean' ? d.result.intraday : undefined
          }))
          .catch(() => null)
      )
    ).then((x) => {
      if (!gone) singles = x.filter(Boolean);
    });
    Promise.all(groups.map((g) => labApi.runGroup(g).then((c) => ({ group_id: g, comparison: c, action: cat.find((a) => a.id === c?.action_id) ?? null })).catch(() => null))).then((x) => {
      if (!gone) batches = x.filter((b) => b?.comparison);
    });
    return () => (gone = true);
  });

  let report = $state(null);

  $effect(() => {
    const id = study.id;
    labApi
      .report(id)
      .then((r) => {
        if (id === study.id) report = r;
      })
      .catch(() => (report = null));
  });

  // The report's first line of text, its markup dropped, as a teaser.
  const teaser = $derived(
    (report?.markdown ?? '')
      .split('\n')
      .map((l) => l.replace(/^[#>*\-\s]+/, '').replace(/\[(run|piece|table|group):[0-9a-fA-F-]+\]/g, '').trim())
      .find(Boolean) ?? ''
  );

  const attached = $derived(
    (study.universe_ids ?? []).map((id) => universes.find((u) => u.id === id)).filter(Boolean)
  );
</script>

<div class="grid">
  <section class="lab-card wide">
    <h2>{$t('lab.study.question')}</h2>
    <p class="text" class:empty={!study.question}>{study.question || $t('lab.overview.noQuestion')}</p>
    {#if study.context}
      <h2>{$t('lab.study.context')}</h2>
      <p class="text">{study.context}</p>
    {/if}
    {#if study.tags?.length}
      <div class="chips">{#each study.tags as tg (tg)}<span class="lab-chip">{tg}</span>{/each}</div>
    {/if}
  </section>

  <section class="lab-card">
    <header>
      <h2>{$t('lab.tab.universe')}</h2>
      <button type="button" class="link" onclick={() => ongo('universe')}>{$t('lab.overview.manage')}</button>
    </header>
    {#if !attached.length}
      <p class="lab-muted">{$t('lab.universe.emptyTitle')}</p>
    {:else}
      <ul class="plain">
        {#each attached as u (u.id)}
          <li>
            <Icon name="layers" size={13} />
            <span class="name">{u.name}</span>
            <span class="lab-muted lab-num">{u.items?.length ?? 0}</span>
            {#if !u.ready}<span class="lab-chip warn">{$t('lab.universe.notReady')}</span>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="lab-card wide">
    <header>
      <h2>{$t('lab.overview.findings')}</h2>
      <button type="button" class="link" onclick={() => ongo('actions')}>{$t('lab.overview.allRuns')}</button>
    </header>
    {#if !singles.length && !batches.length}
      <p class="lab-muted">
        {template ? trOr($t, 'lab.overview.findingsTemplate', $t('lab.overview.findingsNone')) : $t('lab.overview.findingsNone')}
      </p>
    {:else}
      <div class="finds">
        {#each singles as f (f.run.id)}
          <button type="button" class="find" onclick={() => onopen(f.run.id)}>
            <span class="fhead">
              <span class="name">{actionLabel($t, f.action)}</span>
              <span class="lab-muted lab-num">{fmtDateTime(f.run.started_at)}</span>
            </span>
            <span class="figs">
              {#each f.figures as m (m.path)}
                {@const lbl = viewText($t, m.label_key, m.label || humanKey(m.path.split('.').at(-1)), m.params, m.format)}
                <span class="kf">
                  <span class="kflbl" title={lbl}>{lbl}</span>
                  <span class="kfval"><Fig value={m.value} format={m.format} signed={m.signed} sign={m.sign ?? null} currency={m.currency} decimals={m.decimals} intraday={f.intraday} />{#if m.unit}<span class="unit">{m.unit}</span>{/if}</span>
                </span>
              {/each}
            </span>
          </button>
        {/each}
        {#each batches as b (b.group_id)}
          {@const keys = defaultColumns(b.comparison.columns ?? [])}
          {@const cols = (b.comparison.columns ?? []).filter((c) => keys.includes(c.key)).slice(0, 3)}
          <button type="button" class="find batch" onclick={() => onopengroup(b.group_id)}>
            <span class="fhead">
              <span class="name">{b.action ? actionLabel($t, b.action) : b.comparison.action_id}</span>
              <span class="lab-chip">{$t(pluralKey(b.comparison.rows?.length ?? 0, 'lab.batch.assets'), { n: b.comparison.rows?.length ?? 0 })}</span>
            </span>
            <span class="mini">
              <span class="mrow mh">
                <span></span>
                {#each cols as c (c.key)}
                  {@const lbl = viewText($t, c.label_key, c.label || humanKey(c.key), c.label_values ?? {}, c.format)}
                  <span title={lbl}>{lbl}</span>
                {/each}
              </span>
              {#each (b.comparison.rows ?? []).slice(0, ROWS) as r (r.run_id ?? r.dataset_id)}
                {@const a = assetParts(r.label)}
                <span class="mrow">
                  <span class="tk" title={r.label}><span class="lab-num">{a.main}</span>{#if a.provider}<span class="prov">{a.provider}</span>{/if}</span>
                  {#each cols as c (c.key)}<Fig value={r.values?.[c.key]} format={c.format} signed={c.signed} sign={c.sign ?? null} intraday={typeof b.comparison.intraday === 'boolean' ? b.comparison.intraday : undefined} />{/each}
                </span>
              {/each}
            </span>
          </button>
        {/each}
      </div>
    {/if}
  </section>

  <section class="lab-card">
    <header>
      <h2>{$t('lab.overview.lastReport')}</h2>
      <button type="button" class="link" onclick={() => ongo('report')}>{$t('lab.overview.openReport')}</button>
    </header>
    {#if report?.markdown?.trim()}
      <p class="text clamp">{teaser}</p>
      {#if report.updated_at}<span class="lab-muted" title={report.updated_at}>{$t('lab.report.updated', { when: $ago(report.updated_at) })}</span>{/if}
    {:else}
      <p class="lab-muted">{$t('lab.report.none')}</p>
    {/if}
  </section>

  <section class="lab-card wide">
    <header>
      <h2>{$t('lab.overview.lastRuns')}</h2>
      <button type="button" class="link" onclick={() => ongo('actions')}>{$t('lab.overview.allRuns')}</button>
    </header>
    {#if !runs.length}
      <p class="lab-muted">{$t('lab.runs.none')}</p>
    {:else}
      <ul class="plain">
        {#each runs.slice(0, LAST) as r (r.id)}
          <li>
            <button type="button" class="runrow" onclick={() => onopen(r.id)}>
              <Badge tone={STATUS_TONE[r.status] ?? 'neutral'}>{$t(`lab.run.status.${r.status}`)}</Badge>
              <span class="name">{runLabel($t, r, actions)}</span>
              <span class="lab-muted lab-num">{fmtMs(r.duration_ms, $t)}</span>
              <span class="lab-muted lab-num">{fmtDateTime(r.started_at)}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
    align-items: start;
  }
  .wide {
    grid-column: 1 / -1;
  }
  .lab-card h2 {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  .text {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
    white-space: pre-wrap;
  }
  .clamp {
    display: -webkit-box;
    overflow: hidden;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
  }
  .text.empty {
    color: var(--text-muted);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .link {
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-link);
    font: inherit;
    font-size: var(--text-12);
    cursor: pointer;
  }
  .link:hover {
    background: var(--bg-subtle);
  }
  .link:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  .plain {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .plain li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-13);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .runrow {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .runrow:hover {
    background: var(--bg-subtle);
  }
  .runrow:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .finds {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: var(--space-2);
  }
  .find {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
    padding: var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .find:hover {
    background: var(--bg-subtle);
  }
  .find:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .find.batch {
    grid-column: span 2;
  }
  .fhead {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  /* A card title reads whole: it wraps on two lines between its words, never cut inside one. */
  .fhead .name {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    white-space: normal;
    overflow-wrap: normal;
  }
  .fhead > :not(.name) {
    flex: none;
    white-space: nowrap;
  }
  .figs {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2) var(--space-3);
  }
  /* The figure sits at the foot of its cell, so a label on two lines keeps a row aligned. */
  .kf {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 2px;
    min-width: 0;
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  /* A figure's label wraps on two lines between its words. */
  .kflbl {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 1.3;
  }
  .mini {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-12);
  }
  .mrow {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) repeat(3, minmax(0, 1fr));
    gap: var(--space-2);
    align-items: center;
  }
  .mrow > :global(*:not(:first-child)) {
    justify-self: end;
  }
  .mh {
    color: var(--text-muted);
    font-size: var(--text-11);
  }
  /* A column title stays in its own column: two lines at most, then cut, never over the next. */
  .mh > span {
    justify-self: stretch;
    display: -webkit-box;
    min-width: 0;
    overflow: hidden;
    line-height: 1.25;
    text-align: right;
    overflow-wrap: anywhere;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
  .mh {
    align-items: end;
  }
  /* The provider is a word beside the ticker and its timeframe, apart from them, muted. */
  .prov {
    margin-left: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-regular);
  }
  /* A figure and its unit (a macro series), apart. */
  .kfval {
    display: inline-flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-1);
    min-width: 0;
  }
  .kfval :global(.fig) {
    white-space: normal;
  }
  .unit {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .tk {
    overflow: hidden;
    font-weight: var(--weight-semibold);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @media (max-width: 900px) {
    .find.batch {
      grid-column: auto;
    }
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
