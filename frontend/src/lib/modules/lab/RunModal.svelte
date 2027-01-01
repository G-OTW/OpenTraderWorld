<script>
  // One run: what ran on which datasets with which parameters, how it ended, and its stored
  // result through the generic renderer (a code run: its exit code, output and products).
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import ResultView from './ResultView.svelte';
  import CodeResult from './CodeResult.svelte';
  import PieceViewer from './PieceViewer.svelte';
  import { addFundamentalsCompanies, labApi, STATUS_TONE } from './api.js';
  import { datasetLabel, fmtMs, fmtValue, isIsoDateTime, labelOf, runLabel, trOr } from './format.js';
  import { assetParts, displayDatasets, displayParams, displayValue, fundamentalsFixTickers, humanKey, runParamEntries } from './logic.js';
  import { fmtNum } from '$lib/format.js';
  import { fmtDateTime } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: runId (null = closed), actions, datasets (Map dataset_id -> item), readonly,
  //        onclose(), ondeleted(), onopentable(tableId), ongroup(groupId), onfollow(request)
  //        (a run prefilled from the result's picked rows), onuniverse(universe) (one made
  //        from them), onrerun(run) (the same run again, after its fix)
  let {
    runId = null,
    actions = [],
    datasets = new Map(),
    readonly = false,
    onclose = () => {},
    ondeleted = () => {},
    onopentable = () => {},
    ongroup = null,
    onfollow = null,
    onuniverse = () => {},
    onrerun = () => {}
  } = $props();

  let viewing = $state(null);

  let run = $state(null);
  let error = $state('');
  let confirmDelete = $state(false);
  let names = $state({}); // piece and table id -> name, for the param chips of a code run

  const action = $derived(actions.find((a) => a.id === run?.action_id) ?? null);
  // The server's names for the params (no id, enum labels), else the params as stored.
  const named = $derived(displayParams(run));
  const entries = $derived(named ? [] : runParamEntries(run?.params));
  const dsNames = $derived(displayDatasets(run));
  // Only what differs from the defaults, unless every param is asked for.
  let allParams = $state(false);
  const shownNamed = $derived(named ? (allParams ? named : named.filter((p) => !p.isDefault)) : null);
  const hiddenCount = $derived(named ? named.length - named.filter((p) => !p.isDefault).length : 0);
  // The companies Fundamentals does not hold yet (the whole run, or some rows of it).
  const missing = $derived(run ? fundamentalsFixTickers(run) : []);
  let fixing = $state(false);

  /** A display param's value in the active language: yes or no, numbers with their unit. */
  function paramText(p) {
    const d = displayValue(p);
    if ('bool' in d) return $t(d.bool ? 'lab.value.true' : 'lab.value.false');
    if (d.nums) {
      // One of a counted unit reads in the singular ("1 bar"), where the language has one.
      if (d.nums.length === 1 && d.nums[0] === 1) {
        const key = `lab.count.${d.unit}One`;
        const one = $t(key, { n: 1 });
        if (one && one !== key) return one;
      }
      const unit = trOr($t, `lab.unitName.${d.unit}`, d.unit);
      return `${d.nums.map((n) => fmtNum(n, 6)).join(', ')}${d.unit === 'percent' ? '\u202f' : '\u00a0'}${unit}`;
    }
    return d.text;
  }

  // Companies Fundamentals does not hold yet: add them there, then run the same again.
  async function applyFix() {
    fixing = true;
    try {
      await addFundamentalsCompanies(missing);
      const r = await labApi.run(run.study_id, run.action_id, run.dataset_ids ?? [], run.params ?? {});
      error = '';
      onrerun(r);
    } catch (e) {
      error = e.message;
    } finally {
      fixing = false;
    }
  }

  // A code run names the pieces and tables it read: their names, not their ids.
  $effect(() => {
    const r = run;
    names = {};
    if (!r || !(r.params?.piece_ids?.length || r.params?.table_ids?.length)) return;
    Promise.all([
      r.params.piece_ids?.length ? labApi.pieces(r.study_id).catch(() => []) : [],
      r.params.table_ids?.length ? labApi.tables(r.study_id).catch(() => []) : []
    ]).then(([p, tb]) => {
      if (r !== run) return;
      names = Object.fromEntries([...p.map((x) => [x.id, x.name]), ...tb.map((x) => [x.id, x.title])]);
    });
  });

  /** A chip of a listed param: a dataset by ticker, a piece or table by name, else as is. */
  function chip(key, id) {
    if (key === 'dataset_ids' || key === 'dataset_id') return datasetLabel(datasets, id);
    if (names[id]) return names[id];
    return /^[0-9a-f]{8}-[0-9a-f-]{27}$/i.test(id) ? id.slice(0, 8) : id;
  }

  $effect(() => {
    const id = runId;
    run = null;
    error = '';
    if (id === null || id === undefined) return;
    labApi
      .runDetail(id)
      .then((r) => {
        if (id === runId) run = r;
      })
      .catch((e) => (error = e.message));
  });

  async function remove() {
    try {
      await labApi.deleteRun(runId);
      ondeleted();
    } catch (e) {
      error = e.message;
    }
  }
</script>

<Modal open={runId !== null && runId !== undefined} size="wide" title={run ? runLabel($t, run, actions) : $t('lab.run.title')} {onclose}>
  {#if run}
    <div class="run">
      <div class="meta">
        <Badge tone={STATUS_TONE[run.status] ?? 'neutral'}>{$t(`lab.run.status.${run.status}`)}</Badge>
        <span class="lab-muted lab-num">{fmtDateTime(run.started_at)}</span>
        <span class="lab-muted lab-num">{fmtMs(run.duration_ms, $t)}</span>
        <span class="lab-muted">{trOr($t, `lab.run.actor.${run.actor}`, run.actor)}</span>
      </div>
      {#if run.dataset_ids?.length}
        <div class="chips">
          {#each run.dataset_ids as id, i (i)}
            {@const a = assetParts(dsNames.get(id) ?? datasetLabel(datasets, id))}
            <span class="lab-chip">{run.dataset_ids.length > 1 ? `${i + 1}. ` : ''}{a.main}{#if a.provider}<span class="prov">{a.provider}</span>{/if}</span>
          {/each}
        </div>
      {/if}
      {#if named?.length}
        <dl class="params">
          {#each shownNamed as p (p.key)}
            <div>
              <dt>{labelOf($t, p.labelKey, p.label || trOr($t, `lab.params.${p.key.replace(/\./g, '_')}`, humanKey(p.key)))}</dt>
              <dd class:lab-num={typeof p.value === 'number'} class:dflt={p.isDefault}>{paramText(p)}</dd>
            </div>
          {/each}
          {#if hiddenCount}
            <button type="button" class="more" onclick={() => (allParams = !allParams)}>
              {allParams ? $t('lab.run.changedParams') : hiddenCount === 1 ? $t('lab.run.allParamsOne') : $t('lab.run.allParams', { n: hiddenCount })}
            </button>
          {/if}
        </dl>
      {:else if entries.length}
        <dl class="params">
          {#each entries as p (p.key)}
            <div>
              <dt>{trOr($t, `lab.params.${p.key.replace(/\./g, '_')}`, humanKey(p.key))}</dt>
              {#if p.kind === 'list'}
                <dd class="list">{#each p.items as id, i (i)}<span class="lab-chip" title={id}>{chip(p.key, id)}</span>{/each}</dd>
              {:else if p.kind === 'json'}
                <dd class="lab-num">{p.value}</dd>
              {:else}
                <dd class:lab-num={typeof p.value === 'number' || isIsoDateTime(p.value)}>{fmtValue(p.value, $t)}</dd>
              {/if}
            </div>
          {/each}
        </dl>
      {/if}
      {#if run.result?.scope}
        {@const sc = run.result.scope}
        <p class="lab-muted scope">
          {$t('lab.run.scope')}: <span class="lab-num">{sc.from ? fmtDateTime(sc.from) : '…'} → {sc.until ? fmtDateTime(sc.until) : '…'}</span>{#if sc.filters}, {$t(sc.applies_to === 'entries' ? 'lab.run.scopeEntries' : 'lab.run.scopeBars')}{/if}
        </p>
      {/if}
      {#if run.group_id && ongroup}
        <button type="button" class="grp" onclick={() => ongroup(run.group_id)}><span class="lab-chip">{$t('lab.batch.part')}</span>{$t('lab.batch.openComparison')}</button>
      {/if}
      {#if run.error}<ErrorText error={run.error} copyable />{/if}
      {#if missing.length && !readonly}
        <div class="fix">
          <Button size="sm" variant="primary" icon="plus" loading={fixing} onclick={applyFix}>
            {missing.length === 1 ? $t('lab.run.fixFundamentals', { ticker: missing[0] }) : $t('lab.run.fixFundamentalsMany', { n: missing.length, tickers: missing.join(', ') })}
          </Button>
        </div>
      {/if}
      {#if run.action_id === 'code' && run.result}
        <CodeResult studyId={run.study_id} result={run.result} onpiece={(p) => (viewing = p)} ontable={onopentable} />
      {:else if run.result !== null && run.result !== undefined}
        <ResultView result={run.result} {action} studyId={run.study_id} {readonly} {onfollow} {onuniverse} />
      {/if}
    </div>
  {:else if !error}
    <Skeleton height="12rem" />
  {/if}
  <ErrorText {error} />
  {#snippet footerStart()}
    {#if run && !readonly}
      <Button variant="danger" icon="trash" onclick={() => (confirmDelete = true)}>{$t('lab.run.delete')}</Button>
    {/if}
  {/snippet}
  {#snippet footer()}
    <Button onclick={onclose}>{$t('common.close')}</Button>
  {/snippet}
</Modal>

<PieceViewer piece={viewing} onclose={() => (viewing = null)} />

<ConfirmModal
  bind:open={confirmDelete}
  title={$t('lab.run.deleteTitle')}
  message={$t('lab.run.deleteBody')}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={remove}
/>

<style>
  .scope {
    margin: 0;
    font-size: var(--text-12);
  }
  .run {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  .meta,
  .chips {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .params {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
    margin: 0;
  }
  .params div {
    display: flex;
    gap: var(--space-2);
    align-items: baseline;
  }
  dt {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  dd {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-12);
  }
  dd.list {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .fix {
    display: flex;
  }
  /* A param left at its default reads quieter than one that was set. */
  dd.dflt {
    color: var(--text-muted);
  }
  .more {
    padding: 0;
    border: none;
    background: none;
    color: var(--text-link);
    font: inherit;
    font-size: var(--text-12);
    cursor: pointer;
  }
  .more:hover {
    text-decoration: underline;
  }
  .more:focus-visible {
    outline: none;
    background: var(--focus-bg);
  }
  /* The provider beside a ticker is a word: the text face. */
  .prov {
    margin-left: var(--space-1);
    font-family: var(--font-sans);
  }
  .grp {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    align-self: flex-start;
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-link);
    font: inherit;
    font-size: var(--text-13);
    cursor: pointer;
  }
  .grp:hover {
    background: var(--bg-subtle);
  }
  .grp:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
</style>
