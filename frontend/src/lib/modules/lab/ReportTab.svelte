<script>
  // Report: the study's Report page (an Editor page, written by the agent or by hand), read
  // here through the app's escaping markdown renderer. Citations `[run:<uuid>]`,
  // `[piece:<uuid>]`, `[table:<uuid>]` and `[group:<uuid>]` (a batch's comparison) read as
  // numbered links to their source, listed under
  // the report. A fenced `chart` block draws stored data (ReportFigure). "Write with AI" starts
  // the study's agent on the report and the page follows it; edit in place, insert the raw
  // results, export md, pdf or txt.
  import { onDestroy, untrack } from 'svelte';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import PieceViewer from './PieceViewer.svelte';
  import ReportFigure from './ReportFigure.svelte';
  import { renderMarkdown } from '$lib/modules/agent/markdown.js';
  import { labApi } from './api.js';
  import { canStartAgent, citeReport, holdsAgentSlot, isLiveStatus, linkCitations, numericCells, placeFigures, splitFigures } from './logic.js';
  import { runLabel, trOr } from './format.js';
  import { ago } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: study, runs, actions (the catalog), readonly, onopenrun(runId), onopentable(tableId),
  //        onopengroup(groupId) (a batch's comparison), onagent(agentRunId) (its run in the
  //        Agent tab), onrunschanged() (the agent started or ended)
  let { study, runs = [], actions = [], readonly = false, onopenrun = () => {}, onopentable = () => {}, onopengroup = () => {}, onagent = () => {}, onrunschanged = () => {} } = $props();

  const FORMATS = ['md', 'pdf', 'txt'];
  const POLL_MS = 3000;

  let report = $state(null);
  let figures = $state.raw([]); // what each chart block of `report` draws, null while it loads
  let agents = $state([]); // the study's main agent runs
  let ended = $state(null); // the run that just ended without `done`
  let pieces = $state([]);
  let tables = $state([]);
  let loading = $state(true);
  let error = $state('');
  let editing = $state(false);
  let draft = $state('');
  let busy = $state('');
  let confirmBuild = $state(false);
  let viewing = $state(null);

  const cited = $derived(citeReport(placeFigures(report?.markdown ?? '').source));
  // Escaped by renderMarkdown before any rule runs; the citation pass only adds buttons
  // carrying a number, and the figure columns of its tables are marked to read right aligned.
  const html = $derived(numericCells(linkCitations(renderMarkdown(cited.source), cited.refs, (n) => $t('lab.report.citeAria', { n }))));
  const parts = $derived(splitFigures(html));
  const working = $derived(agents.find((r) => holdsAgentSlot(r.status)) ?? null);
  const hasContent = $derived(!!report?.markdown?.trim());

  async function load() {
    loading = true;
    try {
      const [r, p, tb] = await Promise.all([labApi.report(study.id), labApi.pieces(study.id), labApi.tables(study.id)]);
      pieces = p;
      tables = tb;
      error = '';
      show(r);
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  /** The report on screen, then its figures. */
  let shown = 0;
  async function show(r) {
    const turn = ++shown;
    report = r;
    figures = [];
    if (!placeFigures(r?.markdown).count) return;
    try {
      const list = await labApi.reportFigures(study.id);
      if (turn === shown) figures = list;
    } catch (e) {
      if (turn === shown) error = e.message;
    }
  }

  /* ── The agent at work on the report */

  let timer = null;
  let gone = false;
  onDestroy(() => {
    gone = true;
    clearTimeout(timer);
  });

  async function follow() {
    clearTimeout(timer);
    const id = study.id;
    const before = working;
    let failed = false;
    try {
      const list = await labApi.agentRuns(id);
      if (gone || id !== study.id) return;
      agents = list;
      if (before) {
        // What it wrote shows as it goes, never over a text being edited.
        const r = await labApi.report(id);
        if (gone || id !== study.id) return;
        if (!editing && r.updated_at !== report?.updated_at) await show(r);
        if (!working) {
          const now = list.find((x) => x.id === before.id);
          ended = now && now.status !== 'done' ? now : null;
          onrunschanged();
          [pieces, tables] = await Promise.all([labApi.pieces(id), labApi.tables(id)]);
        }
      }
    } catch {
      failed = true; // read again at the next turn
    }
    if (!gone && working && (failed || isLiveStatus(working.status))) timer = setTimeout(follow, POLL_MS);
  }

  async function write() {
    busy = 'write';
    ended = null;
    try {
      const r = await labApi.startAgent(study.id, $t('lab.report.goal'));
      agents = [r, ...agents.filter((x) => x.id !== r.id)];
      error = '';
      onrunschanged();
      timer = setTimeout(follow, POLL_MS);
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  $effect(() => {
    void study.id;
    untrack(() => {
      agents = [];
      ended = null;
      load();
      follow();
    });
  });

  /** The name of a cited source, from what the study holds; a gone one says so. */
  function refName(ref) {
    if (ref.kind === 'run') {
      const r = runs.find((x) => x.id === ref.id);
      return r ? runLabel($t, r, actions) : null;
    }
    if (ref.kind === 'piece') return pieces.find((x) => x.id === ref.id)?.name ?? null;
    if (ref.kind === 'group') {
      const r = runs.find((x) => x.group_id === ref.id);
      return r ? $t('lab.batch.titleOf', { action: runLabel($t, r, actions) }) : null;
    }
    return tables.find((x) => x.id === ref.id)?.title ?? null;
  }

  function openRef(ref) {
    if (!ref) return;
    if (ref.kind === 'run') onopenrun(ref.id);
    else if (ref.kind === 'table') onopentable(ref.id);
    else if (ref.kind === 'group') onopengroup(ref.id);
    else {
      const p = pieces.find((x) => x.id === ref.id);
      if (p) viewing = p;
      else error = $t('lab.report.gone');
    }
  }

  // The citation buttons live in rendered HTML: one listener on the container.
  function onclick(e) {
    const b = e.target.closest?.('button[data-cite]');
    if (!b) return;
    openRef(cited.refs[Number(b.dataset.cite) - 1]);
  }

  function edit() {
    draft = report?.markdown ?? '';
    editing = true;
  }

  async function save() {
    busy = 'save';
    try {
      const r = await labApi.saveReport(study.id, draft);
      editing = false;
      error = '';
      show(r);
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  async function build(overwrite = false) {
    // A report with content is never posted over without asking first (no refused call).
    if (!overwrite && hasContent) {
      confirmBuild = true;
      return;
    }
    busy = 'build';
    try {
      const r = await labApi.buildReport(study.id, overwrite);
      editing = false;
      error = '';
      show(r);
    } catch (e) {
      if (e.status === 409 && !overwrite) confirmBuild = true;
      else error = e.message;
    } finally {
      busy = '';
    }
  }

  async function exportAs(format) {
    busy = format;
    try {
      await labApi.exportReport(study.id, format);
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }
</script>

{#snippet writeButton(size)}
  <Button
    {size}
    variant="primary"
    icon="sparkles"
    loading={busy === 'write'}
    disabled={loading || !canStartAgent(agents)}
    title={canStartAgent(agents) ? undefined : $t('lab.agent.oneAtATime')}
    onclick={write}>{$t('lab.report.write')}</Button
  >
{/snippet}

<div class="wrap">
  <div class="lab-card lab-bar">
    {#if !readonly && !editing}
      {#if hasContent}{@render writeButton('sm')}{/if}
      <Button size="sm" icon="pencil" disabled={loading} onclick={edit}>{$t('common.edit')}</Button>
      <Button size="sm" icon="rows" loading={busy === 'build'} disabled={loading} onclick={() => build(false)}>{$t('lab.report.build')}</Button>
    {/if}
    {#if report?.doc_id}
      <a class="lab-ico" href="/editor?doc={report.doc_id}" title={$t('lab.tables.openEditor')} aria-label={$t('lab.tables.openEditor')}><Icon name="external-link" size={14} /></a>
    {/if}
    <span class="grow">
      {#if report?.updated_at}<span class="lab-muted" title={report.updated_at}>{$t('lab.report.updated', { when: $ago(report.updated_at) })}</span>{/if}
    </span>
    {#each FORMATS as f (f)}
      <Button size="sm" variant="ghost" icon="download" loading={busy === f} disabled={!hasContent} onclick={() => exportAs(f)}>{f.toUpperCase()}</Button>
    {/each}
  </div>

  <ErrorText {error} />

  {#if working ?? ended}
    {@const r = working ?? ended}
    <div class="lab-card lab-bar" role="status">
      <Icon name="sparkles" size={14} />
      <span class="grow">
        {isLiveStatus(r.status) ? $t('lab.report.writing') : $t('lab.report.notFinished', { status: trOr($t, `lab.run.status.${r.status}`, r.status) })}
      </span>
      <Button size="sm" onclick={() => onagent(r.id)}>{$t('lab.report.openAgent')}</Button>
    </div>
  {/if}

  {#if loading}
    <Skeleton height="12rem" />
  {:else if editing}
    <section class="lab-card">
      <textarea class="lab-field src" rows="24" bind:value={draft} spellcheck="false" aria-label={$t('lab.report.source')}></textarea>
      <p class="lab-muted">{$t('lab.report.citeHint')}</p>
      <div class="foot">
        <Button onclick={() => (editing = false)}>{$t('common.cancel')}</Button>
        <Button variant="primary" loading={busy === 'save'} onclick={save}>{$t('common.save')}</Button>
      </div>
    </section>
  {:else if !hasContent}
    <EmptyState icon="book-open" title={$t('lab.report.emptyTitle')} description={$t('lab.report.emptyBody')}>
      {#snippet action()}
        {#if !readonly}
          {@render writeButton('md')}
        {/if}
      {/snippet}
    </EmptyState>
  {:else}
    <section class="lab-card">
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div {onclick}>
        {#each parts as p, i (i)}
          {#if p.html}<div class="lab-md">{@html p.html}</div>{:else}<div class="lab-md"><ReportFigure figure={figures[p.figure] ?? null} cite={p.cite} /></div>{/if}
        {/each}
      </div>
    </section>
    {#if cited.refs.length}
      <section class="lab-card">
        <h2>{$t('lab.report.sources')}</h2>
        <ol class="refs">
          {#each cited.refs as ref (ref.n)}
            {@const name = refName(ref)}
            <li>
              <button type="button" class="ref" onclick={() => openRef(ref)}>
                <span class="n lab-num">{ref.n}</span>
                <Icon name={ref.kind === 'run' ? 'play' : ref.kind === 'table' ? 'database' : ref.kind === 'group' ? 'git-compare' : 'file-text'} size={13} />
                <span class="what" class:gone={!name}>{name ?? $t('lab.report.goneShort')}</span>
                <span class="lab-muted">{$t(`lab.report.kind.${ref.kind}`)}</span>
              </button>
            </li>
          {/each}
        </ol>
      </section>
    {/if}
  {/if}
</div>

<PieceViewer piece={viewing} onclose={() => (viewing = null)} />

<ConfirmModal
  bind:open={confirmBuild}
  title={$t('lab.report.overwriteTitle')}
  message={$t('lab.report.overwriteBody')}
  confirmLabel={$t('lab.report.overwrite')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={() => build(true)}
/>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  :global(:root .lab-module) .src {
    height: auto;
    min-height: 24rem;
    padding: var(--space-3);
    font-family: var(--font-mono);
    font-size: var(--text-13);
    line-height: 1.5;
    resize: vertical;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  p {
    margin: 0;
  }
  .refs {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .ref {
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
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .ref:hover {
    background: var(--bg-subtle);
  }
  .ref:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .n {
    min-width: 1.5em;
    color: var(--text-link);
    font-weight: var(--weight-semibold);
  }
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .what.gone {
    color: var(--text-muted);
    font-style: italic;
  }
</style>
