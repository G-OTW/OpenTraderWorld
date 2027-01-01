<script>
  // Actions: the catalog by family (the study template's suggested ones pinned on top), the
  // datasets of the study's universes picked in order within the action's arity, the
  // generated parameter form, Run, and the run history (a batch folded into one row).
  // A run is synchronous: the server answers with the finished run, done or error.
  // An instrument whose bars are not stored yet is downloaded first (its universe is
  // prepared, then waited for), so a run starts from the universe, not from Hist Data.
  // An action on one dataset can also run on every asset of a universe or of the picked
  // datasets at once (a batch): its comparison shows here, and can be saved as a table.
  // The Code card runs a script in the optional sandbox; without it, it says how to start it.
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Segmented from '$lib/ui/modal/Segmented.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Input from '$lib/ui/Input.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ParamForm from './ParamForm.svelte';
  import CodeModal from './CodeModal.svelte';
  import CopyCommand from './CopyCommand.svelte';
  import PieceViewer from './PieceViewer.svelte';
  import ComparisonView from './ComparisonView.svelte';
  import { addFundamentalsCompanies, labApi, STATUS_TONE } from './api.js';
  import { labDemo } from './demo.svelte.js';
  import { BATCH_MAX, blockedItems, fundamentalsFixTickers, arityKey, arityRange, buildParams, checkArity, groupRuns, itemRef, paramDefaults, pendingByUniverse, scopeActive, scopeOf, toggleSelection, universeRefErrors } from './logic.js';
  import { actionDesc, actionLabel, datasetLabel, fmtMs, runLabel, tc, trOr } from './format.js';
  import { fmtDateTime, fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: study, actions, datasets (study datasets, logic.studyDatasets), universes (the
  //        library), runs, readonly, pinned (action ids the study template suggests), prefill
  //        (param key -> starting value, from the template), request (a run to prefill from
  //        elsewhere: `{ seq, action_id, dataset_ids, batch, datasets }`), onran(run),
  //        onopen(runId), onopentable(tableId), onopengroup(groupId), onstudychanged() (the
  //        server attached a universe to the study)
  let {
    study,
    actions = [],
    datasets = [],
    universes = [],
    runs = [],
    readonly = false,
    pinned = [],
    prefill = {},
    request = null,
    onran = () => {},
    onopen = () => {},
    onopentable = () => {},
    onopengroup = () => {},
    onstudychanged = () => {}
  } = $props();

  let sandbox = $state(null);
  let codeOpen = $state(false);
  let viewing = $state(null);

  // The demo refuses the sandbox routes: nothing to ask there.
  $effect(() => {
    if (labDemo.on) return;
    labApi
      .sandboxStatus()
      .then((s) => (sandbox = s))
      .catch(() => (sandbox = null));
  });

  let actionId = $state(null);
  let selection = $state([]);
  let values = $state({});
  let errors = $state({});
  let running = $state(false);
  let error = $state('');
  let mode = $state('one'); // 'one' | 'batch' (arity-one actions only)
  let batchFrom = $state(''); // '' = the picked datasets, else a universe id
  let saveTable = $state(false);
  let tableTitle = $state('');
  let batch = $state(null); // the last batch answer: { group_id, comparison, table_id }
  let fix = $state(null); // the companies the last refusal asked to add to Fundamentals
  let extra = $state([]); // datasets a prefilled run picked outside the study's universes
  let fetching = $state(null); // downloads a run waits for: { done, total }

  /** How often a universe that is downloading is read again. */
  const POLL_MS = 2500;

  const families = $derived.by(() => {
    const out = new Map();
    for (const a of actions) {
      if (!out.has(a.family)) out.set(a.family, []);
      out.get(a.family).push(a);
    }
    return [...out.entries()];
  });
  const suggested = $derived(pinned.map((id) => actions.find((a) => a.id === id)).filter(Boolean));
  const action = $derived(actions.find((a) => a.id === actionId) ?? null);
  const byId = $derived(new Map([...datasets, ...extra].map((d) => [d.dataset_id, d])));
  const usable = $derived([...datasets, ...extra.filter((x) => !datasets.some((d) => d.dataset_id === x.dataset_id))]);
  const scoped = $derived(scopeActive(scopeOf(study)));
  const canBatch = $derived(action?.arity === 'one');
  const batching = $derived(canBatch && mode === 'batch');
  const arityError = $derived(action && !batching ? checkArity(action.arity, selection.length, action.min_datasets) : null);
  const range = $derived(batching ? { min: 1, max: Infinity } : arityRange(action?.arity, action?.min_datasets));
  const attached = $derived((study.universe_ids ?? []).map((id) => universes.find((u) => u.id === id)).filter(Boolean));
  // Any universe of the library can feed a batch: the study's own first, then the others
  // (the server attaches the one picked).
  const others = $derived(universes.filter((u) => !(study.universe_ids ?? []).includes(u.id)));
  const fromOpts = $derived([
    { value: '', label: $t('lab.batch.fromPicked') },
    ...attached.map((u) => ({ value: String(u.id), label: `${u.name} (${u.items?.length ?? 0})` })),
    ...(others.length ? [{ value: '__others', label: $t('lab.batch.fromLibrary'), header: true }] : []),
    ...others.map((u) => ({ value: String(u.id), label: `${u.name} (${u.items?.length ?? 0})` }))
  ]);
  const fromOther = $derived(batching && !!batchFrom && others.some((u) => String(u.id) === batchFrom));
  // The datasets a batch runs on: every usable one of the chosen universe, else the picked ones.
  const batchIds = $derived.by(() => {
    if (!batching) return [];
    if (!batchFrom) return selection;
    if (fromOther) return (others.find((u) => String(u.id) === batchFrom)?.items ?? []).map(itemRef);
    const u = attached.find((x) => String(x.id) === batchFrom);
    const ok = new Set(usable.map((d) => d.dataset_id));
    return (u?.items ?? []).map(itemRef).filter((id) => ok.has(id));
  });
  const history = $derived(groupRuns(runs));
  const tooMany = $derived(batching && batchIds.length > BATCH_MAX);
  // A universe param the server cannot fill by itself says so before the run.
  const hints = $derived(
    attached.length > 1
      ? Object.fromEntries((action?.params ?? []).filter((p) => p.type === 'ref' && p.ref === 'universe').map((p) => [p.key, $t('lab.param.universeHint')]))
      : {}
  );
  const statusLabel = (s) => trOr($t, `lab.run.status.${s}`, s);

  function pick(a) {
    actionId = a.id;
    values = paramDefaults(a.params ?? [], prefill);
    errors = {};
    error = '';
    fix = null;
    batch = null;
    tableTitle = actionLabel($t, a);
    if (a.arity !== 'one') mode = 'one';
    // Keep what still fits the new action's arity, in order; a study of one dataset has it
    // picked from the start.
    const max = arityRange(a.arity, a.min_datasets).max;
    selection = selection.slice(0, max);
    if (!selection.length && max > 0 && usable.length === 1) selection = [usable[0].dataset_id];
  }

  // A study made from a template lands on its first suggested action, until something ran.
  let landed = false;
  $effect(() => {
    if (landed || actionId || !suggested.length || runs.length || request) return;
    landed = true;
    pick(suggested[0]);
  });

  // A run prefilled from elsewhere (picked rows of a result): its action, datasets and mode.
  let applied = null;
  $effect(() => {
    const r = request;
    if (!r || r.seq === applied) return;
    const a = actions.find((x) => x.id === r.action_id);
    if (!a) return;
    applied = r.seq;
    landed = true;
    extra = (r.datasets ?? []).filter((d) => d?.dataset_id !== undefined && !datasets.some((x) => x.dataset_id === d.dataset_id)).map((d) => ({ ...d, universe: $t('lab.actions.fromResult') }));
    pick(a);
    mode = r.batch && a.arity === 'one' ? 'batch' : 'one';
    batchFrom = '';
    selection = [...(r.dataset_ids ?? [])];
  });

  // A mode switch clears the last comparison; back to one dataset keeps the first pick only.
  function setMode(m) {
    batch = null;
    if (m === 'one') selection = selection.slice(0, 1);
  }

  function toggle(id) {
    if (batching) selection = selection.includes(id) ? selection.filter((x) => x !== id) : [...selection, id];
    else selection = toggleSelection(selection, id, action.arity);
  }

  function selectAll(on) {
    selection = on ? usable.map((d) => d.dataset_id) : [];
  }

  /**
   * Download what the run needs and is not stored: prepare each universe concerned, wait for
   * its downloads, and answer the placeholder -> dataset id map. An instrument that cannot be
   * downloaded stops the run with its reason.
   */
  async function ensureData() {
    const whole = batching && batchFrom;
    const need = whole
      ? new Map([[batchFrom, null]])
      : pendingByUniverse((batching ? batchIds : selection).map((id) => byId.get(id)));
    const refs = new Map();
    if (whole && !universes.some((u) => String(u.id) === batchFrom && !u.ready)) return refs;
    for (const [uid, itemIds] of need) {
      let u = await labApi.prepareUniverse(uid);
      const mine = (it) => itemIds === null || itemIds.includes(it.id);
      const refused = (u.errors ?? []).filter((e) => itemIds === null || itemIds.includes(e.item_id));
      if (refused.length) throw new Error(refused.map((e) => `${e.name}: ${e.error}`).join('\n'));
      while (u.items.some((it) => mine(it) && it.state === 'downloading')) {
        const list = u.items.filter(mine);
        fetching = { done: list.filter((it) => it.state !== 'downloading').length, total: list.length };
        await new Promise((r) => setTimeout(r, POLL_MS));
        u = await labApi.universe(uid);
      }
      const blocked = blockedItems(u, itemIds);
      if (blocked.length) {
        throw new Error(blocked.map((it) => `${it.ticker} ${it.timeframe} (${it.provider}): ${it.error ?? $t('lab.universe.state.toDownload')}`).join('\n'));
      }
      for (const it of u.items) refs.set(`item:${it.id}`, it.dataset_id);
    }
    if (need.size) onstudychanged();
    return refs;
  }

  async function run() {
    if (!action || arityError) return;
    const built = buildParams(action.params ?? [], values);
    errors = { ...universeRefErrors(action.params ?? [], values, attached.length), ...built.errors };
    if (Object.keys(errors).length) return;
    running = true;
    error = '';
    fix = null;
    try {
      if (batching && !batchIds.length) return;
      const refs = await ensureData();
      fetching = null;
      const real = (ids) => ids.map((id) => refs.get(id) ?? id);
      if (batching) {
        const title = saveTable ? tableTitle.trim() || actionLabel($t, action) : null;
        if (fromOther) {
          batch = await labApi.runBatchUniverse(study.id, action.id, batchFrom, built.body, title);
          onstudychanged();
        } else batch = await labApi.runBatch(study.id, action.id, real(batchIds), built.body, title);
        onran(batch);
      } else {
        selection = real(selection);
        const r = await labApi.run(study.id, action.id, selection, built.body);
        onran(r);
        onopen(r.id);
      }
    } catch (e) {
      error = e.message;
      const tickers = fundamentalsFixTickers(e);
      fix = tickers.length ? tickers : null;
    } finally {
      running = false;
      fetching = null;
    }
  }

  // The companies a run needs are not in Fundamentals yet: add them there, then run again.
  async function applyFix() {
    const tickers = fix;
    running = true;
    try {
      await addFundamentalsCompanies(tickers);
      fix = null;
      error = '';
    } catch (e) {
      error = e.message;
      return;
    } finally {
      running = false;
    }
    await run();
  }
</script>

{#snippet actRow(a)}
  <button type="button" class="act" class:active={a.id === actionId} onclick={() => pick(a)}>
    <span>{actionLabel($t, a)}</span>
    <span class="lab-muted">{trOr($t, arityKey(a), a.arity)}</span>
  </button>
{/snippet}

<div class="layout">
  <nav class="lab-card catalog" aria-label={$t('lab.actions.catalog')}>
    {#if suggested.length}
      <div class="family pinned">
        <h3><Icon name="sparkles" size={11} />{$t('lab.actions.suggested')}</h3>
        {#each suggested as a (a.id)}{@render actRow(a)}{/each}
      </div>
    {/if}
    <div class="family">
      <h3>{$t('lab.code.family')}</h3>
      <button type="button" class="act" onclick={() => (codeOpen = true)}>
        <span>{$t('lab.code.title')}</span>
        <Icon name="code" size={13} />
      </button>
      {#if sandbox && !sandbox.available}
        <p class="lab-muted">{$t('lab.code.unavailable')}</p>
        {#if sandbox.command}<CopyCommand command={sandbox.command} />{/if}
      {/if}
    </div>
    {#each families as [family, list] (family)}
      <div class="family">
        <h3>{trOr($t, `lab.family.${family}`, family)}</h3>
        {#each list as a (a.id)}{@render actRow(a)}{/each}
      </div>
    {/each}
    {#if !actions.length}<p class="lab-muted">{$t('lab.actions.none')}</p>{/if}
  </nav>

  <div class="main">
    {#if !action}
      <EmptyState compact icon="play" title={$t('lab.actions.pickTitle')} description={$t('lab.actions.pickBody')} />
    {:else}
      <section class="lab-card">
        <header>
          <h2>{actionLabel($t, action)}</h2>
          <Button variant="primary" icon="play" loading={running} disabled={readonly || !!arityError || (batching && (!batchIds.length || tooMany))} onclick={run}>
            {batching ? tc($t, 'lab.batch.run', { n: batchIds.length }) : $t('lab.actions.run')}
          </Button>
        </header>
        {#if actionDesc($t, action)}<p class="desc">{actionDesc($t, action)}</p>{/if}
        {#if scoped}<p class="lab-muted scopeline"><Icon name="filter" size={12} />{$t('lab.scope.applied')}</p>{/if}
        {#if fetching}<p class="lab-muted scopeline"><Icon name="download" size={12} />{$t('lab.actions.downloading', { done: fetching.done, total: fetching.total })}</p>{/if}

        {#if canBatch}
          <div class="modes">
            <Segmented
              options={[
                { value: 'one', label: $t('lab.batch.modeOne') },
                { value: 'batch', label: $t('lab.batch.modeAll') }
              ]}
              bind:value={mode}
              label={$t('lab.batch.mode')}
              disabled={readonly}
              onchange={setMode}
            />
            {#if batching}<span class="lab-muted">{$t('lab.batch.hint')}</span>{/if}
          </div>
        {/if}

        {#if range.max > 0}
          <div class="block">
            <div class="blockhead">
              <span class="lbl">{$t('lab.actions.datasets')}</span>
              {#if batching}
                <div class="from" title={$t('lab.batch.from')}><Select options={fromOpts} bind:value={batchFrom} /></div>
              {/if}
              <span class="lab-muted">{tc($t, 'lab.actions.picked', { n: batching ? batchIds.length : selection.length })}</span>
            </div>
            {#if batching && batchFrom}
              <p class="lab-muted">{$t('lab.batch.fromUniverse', { n: fmtNum(batchIds.length, 0) })}{#if fromOther} {$t('lab.batch.attachHint')}{/if}</p>
            {:else if !usable.length}
              <p class="lab-muted">{$t('lab.actions.noDatasets')}</p>
            {:else}
              {#if range.max === Infinity && usable.length > 2}
                <div class="all">
                  <Button size="sm" variant="ghost" onclick={() => selectAll(true)}>{$t('lab.batch.all')}</Button>
                  <Button size="sm" variant="ghost" disabled={!selection.length} onclick={() => selectAll(false)}>{$t('lab.batch.none')}</Button>
                </div>
              {/if}
              <ul class="ds">
                {#each usable as d (d.dataset_id)}
                  {@const pos = selection.indexOf(d.dataset_id)}
                  <li>
                    <label class:on={pos >= 0}>
                      <input
                        type={range.max === 1 ? 'radio' : 'checkbox'}
                        name="lab-ds"
                        checked={pos >= 0}
                        disabled={readonly}
                        onchange={() => toggle(d.dataset_id)}
                      />
                      {#if pos >= 0 && range.max > 1 && !batching}<span class="pos lab-num">{pos + 1}</span>{/if}
                      <span class="tk lab-num">{d.ticker}</span>
                      {#if d.timeframe}<span class="lab-chip">{d.timeframe}</span>{/if}
                      {#if d.provider}<span class="lab-muted">{d.provider}</span>{/if}
                      {#if d.pending}<span class="lab-chip warn" title={d.error ?? ''}><Icon name="download" size={11} />{$t('lab.universe.state.toDownload')}</span>{/if}
                      <span class="lab-muted src">{d.universe}</span>
                    </label>
                  </li>
                {/each}
              </ul>
            {/if}
            {#if arityError}<p class="hint" class:idle={!selection.length}>{tc($t, arityError.key, arityError.params)}</p>{/if}
            {#if tooMany}<p class="hint">{$t('lab.batch.tooMany', { max: BATCH_MAX, n: batchIds.length })}</p>{/if}
          </div>
        {/if}

        <ParamForm params={action.params ?? []} bind:values {errors} {hints} disabled={readonly} {datasets} />

        {#if batching && !readonly}
          <div class="save">
            <label class="chk">
              <input type="checkbox" bind:checked={saveTable} />
              <span>{$t('lab.batch.saveAs')}</span>
            </label>
            {#if saveTable}<div class="ttl"><Input bind:value={tableTitle} placeholder={$t('lab.tables.title')} aria-label={$t('lab.tables.title')} /></div>{/if}
          </div>
        {/if}
        <ErrorText {error} />
        {#if fix && !readonly}
          <div><Button size="sm" variant="primary" icon="plus" loading={running} onclick={applyFix}>{fix.length === 1 ? $t('lab.run.fixFundamentals', { ticker: fix[0] }) : $t('lab.run.fixFundamentalsMany', { n: fix.length, tickers: fix.join(', ') })}</Button></div>
        {/if}
      </section>

      {#if batch?.comparison}
        <section class="lab-card">
          <header>
            <h2>{$t('lab.batch.titleOf', { action: actionLabel($t, action) })}</h2>
          </header>
          <ComparisonView comparison={batch.comparison} {study} groupId={batch.group_id ?? null} {readonly} title={tableTitle} tableId={batch.table_id ?? null} onopenrun={onopen} {onopentable} />
        </section>
      {/if}
    {/if}

    <section class="lab-card">
      <header><h2>{$t('lab.runs.title')}</h2></header>
      {#if !history.length}
        <p class="lab-muted">{$t('lab.runs.none')}</p>
      {:else}
        <ul class="runs">
          {#each history as h (h.key)}
            <li>
              {#if h.type === 'group'}
                <button type="button" class="runrow" onclick={() => onopengroup(h.group_id)}>
                  <Badge tone={h.error && !h.done ? STATUS_TONE.error : STATUS_TONE.done}>{$t('lab.batch.badge')}</Badge>
                  <span class="name">{runLabel($t, h.runs[0], actions)}</span>
                  <span class="lab-muted dsl">
                    {h.runs.length === 1 ? $t('lab.batch.assetsOne') : $t('lab.batch.assets', { n: h.runs.length })}{#if h.error}, <span class="bad">{h.error === 1 ? $t('lab.batch.failedOne') : $t('lab.batch.failed', { n: h.error })}</span>{/if}
                  </span>
                  <span class="lab-muted lab-num">{fmtDateTime(h.started_at)}</span>
                  <Icon name="chevron-right" size={14} />
                </button>
              {:else}
                {@const r = h.run}
                <button type="button" class="runrow" onclick={() => onopen(r.id)}>
                  <Badge tone={STATUS_TONE[r.status] ?? 'neutral'}>{statusLabel(r.status)}</Badge>
                  <span class="name">{runLabel($t, r, actions)}</span>
                  <span class="lab-muted lab-num dsl">{(r.dataset_ids ?? []).map((id) => datasetLabel(byId, id)).join(', ')}</span>
                  <span class="lab-muted lab-num">{fmtMs(r.duration_ms, $t)}</span>
                  <span class="lab-muted lab-num">{fmtDateTime(r.started_at)}</span>
                  <Icon name="chevron-right" size={14} />
                </button>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>
</div>

<CodeModal
  bind:open={codeOpen}
  {study}
  {datasets}
  {sandbox}
  {readonly}
  onran={onran}
  onpiece={(p) => (viewing = p)}
  ontable={(id) => {
    codeOpen = false;
    onopentable(id);
  }}
/>
<PieceViewer piece={viewing} onclose={() => (viewing = null)} />

<style>
  .scopeline {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    font-size: var(--text-12);
  }
  .layout {
    display: grid;
    grid-template-columns: 260px minmax(0, 1fr);
    gap: var(--space-3);
    align-items: start;
  }
  .main {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  .family {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .family p {
    margin: 0;
  }
  .family h3 {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0 0 var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .family.pinned h3 {
    color: var(--text-link);
  }
  .act,
  .runrow {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .act > span:first-child {
    flex: 1;
    min-width: 0;
  }
  .act:hover,
  .runrow:hover {
    background: var(--bg-subtle);
  }
  .act.active {
    background: var(--bg-selected);
    box-shadow: inset 3px 0 0 var(--otw-teal);
  }
  .act:focus-visible,
  .runrow:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .desc {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  .modes {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3);
  }
  .block {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .blockhead {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .blockhead .lbl {
    margin-right: auto;
  }
  .from {
    min-width: 200px;
  }
  .all {
    display: flex;
    gap: var(--space-1);
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .ds,
  .runs {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .ds {
    max-height: 260px;
    overflow-y: auto;
    padding: var(--space-1);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .ds label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .ds label:hover {
    background: var(--bg-subtle);
  }
  .ds label.on {
    background: var(--bg-selected);
  }
  .pos {
    min-width: 1.5em;
    color: var(--text-link);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
  }
  .tk {
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  .src {
    margin-left: auto;
  }
  .hint {
    margin: 0;
    color: var(--warn);
    font-size: var(--text-12);
  }
  /* Nothing picked yet: what the action needs, not a warning. */
  .hint.idle {
    color: var(--text-muted);
  }
  .block > p {
    margin: 0;
  }
  .save {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3);
  }
  .ttl {
    flex: 1 1 240px;
    max-width: 420px;
  }
  .chk {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .bad {
    color: var(--down);
  }
  .runs li {
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  .runs li:last-child {
    box-shadow: none;
  }
  .runrow .name {
    font-weight: var(--weight-medium);
  }
  .runrow .dsl {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @media (max-width: 900px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
    }
    .runrow {
      flex-wrap: wrap;
    }
  }
  @media (max-width: 767px), (hover: none) {
    .act,
    .runrow,
    .ds label {
      min-height: 44px;
    }
  }
</style>
