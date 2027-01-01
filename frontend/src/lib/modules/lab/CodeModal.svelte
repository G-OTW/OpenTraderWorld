<script>
  // A Python script run in the optional sandbox. The Lab hands it its inputs: the datasets
  // picked from the study's universes (as data/<ticker>_<timeframe>.csv), tables (tables/) and
  // pieces (pieces/); everything it writes under out/ comes back as pieces, out/*.csv as tables
  // when asked. No network inside. The script and its output are kept as pieces of the run.
  import { untrack } from 'svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Input from '$lib/ui/Input.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import CodeResult from './CodeResult.svelte';
  import CopyCommand from './CopyCommand.svelte';
  import { labApi } from './api.js';
  import { buildCodeRequest, CODE_TIMEOUT } from './logic.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), study, datasets (logic.studyDatasets), sandbox (status or null),
  //        readonly, onran(run), onpiece(piece), ontable(tableId)
  let {
    open = $bindable(false),
    study,
    datasets = [],
    sandbox = null,
    readonly = false,
    onran = () => {},
    onpiece = () => {},
    ontable = () => {}
  } = $props();

  // The editor brings CodeMirror: loaded when the modal first opens, not with the page.
  let editor = $state(null);

  const STARTER = 'import pandas as pd\nimport json\n\ninputs = json.load(open("inputs.json"))\nprint(inputs)\n';

  let form = $state({ code: STARTER, dataset_ids: [], table_ids: [], piece_ids: [], tables_from_csv: false, timeout_s: '' });
  let tables = $state([]);
  let pieces = $state([]);
  let errors = $state({});
  let running = $state(false);
  let error = $state('');
  let run = $state(null);

  const usable = $derived(datasets.filter((d) => !d.missing));
  const available = $derived(sandbox?.available !== false);

  $effect(() => {
    if (!open) return;
    untrack(() => (editor ??= import('./CodeEditor.svelte')));
    run = null;
    error = '';
    Promise.all([labApi.tables(study.id), labApi.pieces(study.id)])
      .then(([tb, pc]) => {
        tables = tb;
        pieces = pc;
      })
      .catch((e) => (error = e.message));
  });

  const toggle = (key, id) =>
    (form[key] = form[key].includes(id) ? form[key].filter((x) => x !== id) : [...form[key], id]);

  async function go() {
    const built = buildCodeRequest(form);
    errors = built.errors;
    if (Object.keys(errors).length || readonly) return;
    running = true;
    error = '';
    try {
      run = await labApi.runCode(study.id, built.body);
      onran(run);
    } catch (e) {
      error = e.message;
    } finally {
      running = false;
    }
  }
</script>

{#snippet picker(key, rows, label, empty)}
  <div class="pick">
    <span class="lbl">{label}</span>
    {#if !rows.length}
      <p class="lab-muted">{empty}</p>
    {:else}
      <ul>
        {#each rows as r (r.id)}
          <li>
            <label class:on={form[key].includes(r.id)}>
              <input type="checkbox" checked={form[key].includes(r.id)} disabled={readonly} onchange={() => toggle(key, r.id)} />
              <span class="name">{r.label}</span>
              {#if r.meta}<span class="lab-chip">{r.meta}</span>{/if}
            </label>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/snippet}

<Modal bind:open size="wide" title={$t('lab.code.title')} dirty={false}>
  <div class="body">
    {#if !available}
      <div class="note">
        <p>{$t('lab.code.unavailable')}</p>
        {#if sandbox?.command}<CopyCommand command={sandbox.command} />{/if}
      </div>
    {/if}
    <p class="lab-muted">{$t('lab.code.hint')}</p>

    {#await editor ?? new Promise(() => {})}
      <Skeleton height="320px" />
    {:then m}
      <m.default bind:value={form.code} {readonly} label={$t('lab.code.editor')} />
    {:catch}
      <textarea class="lab-field plain" rows="14" bind:value={form.code} disabled={readonly} spellcheck="false" aria-label={$t('lab.code.editor')}></textarea>
    {/await}
    {#if errors.code}<p class="bad">{$t(errors.code)}</p>{/if}

    <div class="pickers">
      {@render picker(
        'dataset_ids',
        usable.map((d) => ({ id: d.dataset_id, label: d.ticker, meta: d.timeframe })),
        $t('lab.code.datasets'),
        $t('lab.actions.noDatasets')
      )}
      {@render picker('table_ids', tables.map((tb) => ({ id: tb.id, label: tb.title })), $t('lab.code.inTables'), $t('lab.code.noTables'))}
      {@render picker('piece_ids', pieces.map((p) => ({ id: p.id, label: p.name, meta: p.mime })), $t('lab.code.inPieces'), $t('lab.code.noPieces'))}
    </div>

    <div class="opts">
      <label class="chk">
        <input type="checkbox" bind:checked={form.tables_from_csv} disabled={readonly} />
        <span>{$t('lab.code.tablesFromCsv')}</span>
      </label>
      <div class="timeout">
        <Input
          type="number"
          label={$t('lab.code.timeout')}
          placeholder={String(CODE_TIMEOUT.def)}
          bind:value={form.timeout_s}
          error={errors.timeout_s ? $t(errors.timeout_s, { max: CODE_TIMEOUT.max }) : ''}
          disabled={readonly}
        />
      </div>
    </div>

    <ErrorText {error} copyable />

    {#if run}
      <section class="result">
        <h3>{$t('lab.code.result')}</h3>
        {#if run.error}<ErrorText error={run.error} copyable />{/if}
        <CodeResult studyId={study.id} result={run.result} {onpiece} {ontable} />
      </section>
    {/if}
  </div>

  {#snippet footer()}
    <Button onclick={() => (open = false)}>{$t('common.close')}</Button>
    {#if !readonly}
      <Button variant="primary" icon="play" loading={running} disabled={!available} onclick={go}>{$t('lab.code.run')}</Button>
    {/if}
  {/snippet}
</Modal>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  p {
    margin: 0;
  }
  .note {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root .lab-module) .plain {
    height: auto;
    padding: var(--space-2) var(--space-3);
    font-family: var(--font-mono);
    font-size: var(--text-13);
    resize: vertical;
  }
  .bad {
    color: var(--down);
    font-size: var(--text-12);
  }
  .pickers {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3);
  }
  .pick {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .pick ul {
    max-height: 180px;
    margin: 0;
    padding: var(--space-1);
    overflow-y: auto;
    list-style: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .pick label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .pick label:hover {
    background: var(--bg-subtle);
  }
  .pick label.on {
    background: var(--bg-selected);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .opts {
    display: flex;
    align-items: flex-end;
    flex-wrap: wrap;
    gap: var(--space-4);
  }
  .chk {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-bottom: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .timeout {
    width: 160px;
  }
  .result {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-top: var(--space-3);
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  .result h3 {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  @media (max-width: 900px) {
    .pickers {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
