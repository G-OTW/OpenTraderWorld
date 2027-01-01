<script>
  // A batch's comparison: one row per asset, one column per figure of the action, sortable,
  // each number with an in-cell bar from a shared zero (the number always beside it; a signed
  // figure keeps its sign and arrow). The asset column stays in view while the figures scroll.
  // The columns shown are picked from every figure the server returns, the key ones first,
  // and the verdict of each asset when the server reads one (a chip, its arrow beside the
  // colour). A row opens that asset's run; a failed one says so. "Save as table" writes it to
  // a new study table (typed and rounded by the server); "Export CSV" downloads exactly the
  // columns shown, in their order and the rows' order.
  import Table from '$lib/ui/Table.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import MultiSelect from '$lib/ui/MultiSelect.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Fig from './Fig.svelte';
  import { scrollCue } from './scrollCue.js';
  import { STATUS_TONE, labApi, saveComparisonTable } from './api.js';
  import { labDemo } from './demo.svelte.js';
  import { VERDICT_COLUMN, assetParts, cellBar, columnSpan, comparisonCsv, currencyOf, defaultColumns, humanKey, rowVerdict, sortComparison, verdictTone } from './logic.js';
  import { trOr, viewText } from './format.js';
  import { t } from '$lib/i18n';

  // props: comparison, study, groupId (the batch, for the table and the export), readonly,
  //        title (default table title), tableId (already saved), inModal (the ground the
  //        sticky column paints), onopenrun(runId), onopentable(tableId)
  let {
    comparison,
    study,
    groupId = null,
    inModal = false,
    readonly = false,
    title = '',
    tableId = null,
    onopenrun = () => {},
    onopentable = () => {}
  } = $props();

  const NUMERIC = new Set(['number', 'pct', 'ratio', 'int', 'money', 'signed', 'duration']);

  let sort = $state(null);
  let saving = $state(false);
  let busy = $state('');
  let error = $state('');
  let savedId = $state(null);
  let chosen = $state(null); // the column keys picked; null = the defaults

  const cols = $derived(comparison?.columns ?? []);
  // The verdict column comes first after the asset, when any row carries a verdict.
  const hasVerdict = $derived((comparison?.rows ?? []).some((r) => rowVerdict(r)));
  const allKeys = $derived([...(hasVerdict ? [VERDICT_COLUMN] : []), ...cols.map((c) => c.key)]);
  const picks = $derived(chosen ?? (defaultColumns(cols).length < cols.length ? [...(hasVerdict ? [VERDICT_COLUMN] : []), ...defaultColumns(cols)] : []));
  const shownKeys = $derived(picks.length ? allKeys.filter((k) => picks.includes(k)) : allKeys);
  const colOf = (key) => cols.find((c) => c.key === key) ?? null;
  const rows = $derived(sortComparison(comparison?.rows ?? [], sort));
  const spans = $derived(Object.fromEntries(cols.map((c) => [c.key, NUMERIC.has(c.format ?? 'number') ? columnSpan(comparison?.rows ?? [], c.key) : null])));
  const failed = $derived((comparison?.rows ?? []).filter((r) => r.status === 'error').length);
  // A column per horizon carries it (`label_values`): its label template reads `{h}`.
  const colLabel = (c) => viewText($t, c.label_key, c.label || humanKey(c.key), c.label_values ?? {}, c.format ?? null);
  const verdictLabel = (code) => trOr($t, `lab.verdictCode.${code}`, humanKey(code));
  const headOf = (key) => (key === VERDICT_COLUMN ? $t('lab.batch.verdict') : colLabel(colOf(key) ?? { key }));
  const intraday = $derived(typeof comparison?.intraday === 'boolean' ? comparison.intraday : undefined);
  const columns = $derived([
    { key: 'label', label: $t('lab.batch.asset'), sortable: true },
    ...shownKeys.map((k) => ({ key: k, label: headOf(k), numeric: k !== VERDICT_COLUMN && NUMERIC.has(colOf(k)?.format ?? 'number'), sortable: true }))
  ]);
  const colOpts = $derived(allKeys.map((k) => ({ value: k, label: headOf(k) })));
  const saved = $derived(savedId ?? tableId ?? comparison?.table_id ?? null);

  async function save(values) {
    const name = (values.title ?? '').trim();
    if (!name) return;
    busy = 'save';
    try {
      if (groupId) {
        try {
          savedId = (await labApi.saveGroupTable(groupId, name))?.table_id ?? null;
        } catch (e) {
          // The batch has its table already: read which one, and open it from here.
          if (e.status === 409) savedId = (await labApi.runGroup(groupId))?.table_id ?? null;
          // A server without the route: the table is written from here, as before.
          else if (e.status === 404 || e.status === 405) savedId = await saveComparisonTable(study.id, name, comparison, colLabel, $t('lab.batch.asset'));
          else throw e;
        }
      } else savedId = await saveComparisonTable(study.id, name, comparison, colLabel, $t('lab.batch.asset'));
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  // The file holds what the table shows: the asset, then the columns shown in their order,
  // the rows in their order.
  function exportCsv() {
    const text = comparisonCsv(
      rows,
      [
        { key: 'label', label: $t('lab.batch.asset'), text: (r) => r.label ?? '' },
        ...shownKeys.map((k) =>
          k === VERDICT_COLUMN
            ? { key: k, label: headOf(k), text: (r) => (rowVerdict(r) ? verdictLabel(rowVerdict(r).code) : '') }
            : { key: k, label: headOf(k), format: colOf(k)?.format ?? 'number' }
        )
      ],
      intraday
    );
    const url = URL.createObjectURL(new Blob([text], { type: 'text/csv;charset=utf-8' }));
    const a = document.createElement('a');
    a.href = url;
    a.download = `${study?.code || 'lab'}-${comparison?.action_id ?? 'comparison'}${groupId ? `-${String(groupId).slice(0, 8)}` : ''}.csv`;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
</script>

<div class="cmp" class:modal={inModal}>
  <div class="bar">
    <span class="lab-muted grow">
      {rows.length === 1 ? $t('lab.batch.assetsOne') : $t('lab.batch.assets', { n: rows.length })}{#if failed}, <span class="bad">{failed === 1 ? $t('lab.batch.failedOne') : $t('lab.batch.failed', { n: failed })}</span>{/if}
    </span>
    {#if allKeys.length > 3}
      <span class="chooser" title={$t('lab.batch.columns')}>
        <MultiSelect value={picks} options={colOpts} allLabel={$t('lab.batch.allColumns')} width="200px" onchange={(v) => (chosen = v)} />
      </span>
    {/if}
    {#if !labDemo.on}
      <Button size="sm" variant="ghost" icon="download" onclick={exportCsv}>{$t('lab.batch.exportCsv')}</Button>
    {/if}
    {#if saved}
      <Button size="sm" variant="ghost" icon="database" onclick={() => onopentable(saved)}>{$t('lab.batch.openTable')}</Button>
    {:else if !readonly}
      <Button size="sm" icon="database" loading={busy === 'save'} onclick={() => (saving = true)}>{$t('lab.batch.saveTable')}</Button>
    {/if}
  </div>
  <ErrorText {error} />
  <div class="sticky" use:scrollCue={'.wrap'}><div class="scroll">
    <Table {columns} {rows} rowKey={(r, i) => r.run_id ?? r.dataset_id ?? i} {sort} onsort={(s) => (sort = s)}>
      {#snippet cell(row, col)}
        {#if col.key === 'label'}
          {@const a = assetParts(row.label)}
          <button type="button" class="asset" disabled={!row.run_id} title={row.status === 'error' && row.error ? row.error : $t('lab.batch.openRun')} onclick={() => onopenrun(row.run_id)}>
            <span class="tk">{a.main}</span>
            {#if a.provider}<span class="prov">{a.provider}</span>{/if}
            {#if row.status === 'error'}<Badge tone={STATUS_TONE.error}>{$t('lab.run.status.error')}</Badge>{/if}
          </button>
          {#if row.status === 'error' && row.error}<span class="why" title={row.error}>{row.error}</span>{/if}
        {:else if col.key === VERDICT_COLUMN}
          {@const v = rowVerdict(row)}
          {#if v}
            {@const tone = verdictTone(v.code)}
            <span class="lab-chip verdict" class:up={tone === 'up'} class:down={tone === 'down'}>
              {#if tone}<Icon name={tone === 'up' ? 'arrow-up' : 'arrow-down'} size={11} />{/if}{verdictLabel(v.code)}
            </span>
          {/if}
        {:else}
          {@const c = cols.find((x) => x.key === col.key)}
          {@const b = spans[col.key] ? cellBar(row.values?.[col.key], spans[col.key]) : null}
          <span class="cell">
            {#if b}<span class="track" aria-hidden="true"><span class="fill" class:up={c?.signed && !b.neg} class:neg={c?.signed && b.neg} style="left:{b.left * 100}%;width:{Math.max(b.width * 100, 0.5)}%"></span></span>{/if}
            <Fig value={row.values?.[col.key]} format={c?.format} signed={c?.signed} sign={c?.sign ?? null} currency={c?.format === 'money' ? currencyOf(c, row, null) : null} {intraday} />
          </span>
        {/if}
      {/snippet}
    </Table>
  </div></div>
</div>

<PromptModal
  bind:open={saving}
  title={$t('lab.batch.saveTable')}
  fields={[{ key: 'title', label: $t('lab.tables.title'), required: true, value: title }]}
  confirmLabel={$t('common.save')}
  onconfirm={save}
/>

<style>
  .cmp {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  /* The asset column stays put while the figures scroll sideways under it. It is as wide as
     its longest ticker and timeframe, up to a cap; past it the provider goes under. */
  .sticky :global(th:first-child),
  .sticky :global(td:first-child) {
    position: sticky;
    left: 0;
    z-index: 1;
    max-width: 16rem;
    background: var(--bg-surface);
    box-shadow: inset -1px 0 0 var(--border-subtle);
  }
  .modal .sticky :global(td:first-child) {
    background: var(--surface-raised);
  }
  .sticky :global(thead th:first-child) {
    z-index: 2;
  }
  .sticky :global(tbody tr:hover td:first-child) {
    background: var(--bg-subtle);
  }
  .bad {
    color: var(--down);
  }
  .scroll {
    max-height: 560px;
    overflow-y: auto;
  }
  .asset {
    display: inline-flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
    max-width: 100%;
    padding: var(--space-1) var(--space-2);
    margin-left: calc(-1 * var(--space-2));
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
    white-space: normal;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .asset:hover:not(:disabled) {
    background: var(--bg-subtle);
    color: var(--text-link);
  }
  .asset:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  .asset:disabled {
    cursor: default;
  }
  /* Why a row failed, as the server said it. */
  .why {
    display: block;
    max-width: 14rem;
    overflow: hidden;
    color: var(--down);
    font-size: var(--text-12);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The ticker and its timeframe stay whole on one line (cut only past the column's cap). */
  .tk {
    max-width: 100%;
    overflow: hidden;
    font-family: var(--font-mono);
    font-weight: var(--weight-semibold);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The provider is a word, not a figure: it reads in the text face. */
  .prov {
    color: var(--text-muted);
    font-size: var(--text-12);
    white-space: nowrap;
  }
  .cell {
    position: relative;
    display: inline-flex;
    justify-content: flex-end;
    min-width: 96px;
  }
  /* The bar sits under the number, quiet: the figure is what reads. */
  .track {
    position: absolute;
    inset: auto 0 -3px 0;
    height: 3px;
    border-radius: var(--radius-pill);
    background: var(--bg-sunken);
  }
  .fill {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: var(--radius-pill);
    background: var(--accent);
    opacity: 0.7;
  }
  /* A gain or loss column only: its figure carries the sign and arrow beside the colour. */
  .fill.up {
    background: var(--up);
  }
  .fill.neg {
    background: var(--down);
  }
  /* An asset's verdict: a gain or a loss carries its arrow beside its colour. */
  :global(:root) .verdict.up {
    background: var(--up-bg);
    color: var(--up);
  }
  :global(:root) .verdict.down {
    background: var(--down-bg);
    color: var(--down);
  }
  /* The column list stays inside the dialog it opens in: it scrolls instead. */
  .chooser :global(.ms-menu) {
    max-height: min(50vh, 15rem);
  }
</style>
