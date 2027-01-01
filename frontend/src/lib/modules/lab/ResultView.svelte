<script>
  // A run's stored result. When the action's catalog entry carries a `view`, it drives the
  // page: key figure tiles by format, charts, tables with per-column formats, then the whole
  // raw result in a collapsed tree. Without a view, the generic split (`classifyResult`):
  // scalar metrics as stat tiles, arrays of flat objects as sortable tables, the rest as a
  // collapsible JSON tree.
  import Table from '$lib/ui/Table.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import PromptModal from '$lib/ui/PromptModal.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import JsonTree from './JsonTree.svelte';
  import Fig from './Fig.svelte';
  import LabChart from './LabChart.svelte';
  import { scrollCue } from './scrollCue.js';
  import { labApi } from './api.js';
  import {
    chartData,
    classifyResult,
    currencyOf,
    decimalsOf,
    fieldOf,
    fillTemplate,
    humanKey,
    isTickerKey,
    labelParams,
    resolvePath,
    resultNotes,
    shownMetrics,
    tableRows,
    tempName,
    verdictOf,
    viewOf
  } from './logic.js';
  import { fillCounts, fmtValue, isIsoDateTime, labelOf, linkKindLabel, saidText, tc, trOr, verdictText, viewText, wordText } from './format.js';
  import { fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: result, action (its catalog entry; its `view` drives the page when present),
  //        studyId (for "Add to a universe"), readonly, onfollow({ action_id, dataset_ids,
  //        batch, datasets }) (a run prefilled from picked rows: "Pair with target", "Profile
  //        these"; rows that carry a dataset can be picked only when given), onuniverse(u)
  let { result, action = null, studyId = null, readonly = false, onfollow = null, onuniverse = () => {} } = $props();

  const ROWS = 100;
  const view = $derived(viewOf(action));
  const sections = $derived(view ? [] : classifyResult(result));
  let sorts = $state({}); // table id -> { key, dir }
  let limits = $state({}); // table id -> rows shown

  const NUMERIC = new Set(['number', 'pct', 'ratio', 'int', 'money', 'signed', 'duration']);
  const intraday = $derived(typeof result?.intraday === 'boolean' ? result.intraday : undefined);
  const verdict = $derived(verdictOf(result, action?.id ?? ''));
  const sentence = $derived(verdictText($t, verdict));
  // How the verdict is decided, in words, from its coded sentence (the English as written by
  // a server that sends none).
  const ruleText = $derived(saidText($t, result?.verdict?.rule_coded, 'rule', typeof result?.verdict?.rule === 'string' ? result.verdict.rule : ''));
  // What the result says of itself (a horizon it could not read, a figure left out).
  const notes = $derived(resultNotes(result));
  // The clock assets on different calendars were compared on: said once, only when the
  // result says so (its rows then name theirs).
  const measured = $derived(
    typeof result?.measured_on === 'string' && result.measured_on
      ? $t('lab.result.measuredOn', { tf: result.measured_on })
      : saidText($t, result?.measured_note_coded, 'note', typeof result?.measured_note === 'string' ? result.measured_note : '')
  );
  const saveNote = $derived(saidText($t, result?.save_note_coded, 'note', typeof result?.save_note === 'string' ? result.save_note : ''));
  /** A text cell: the row's coded sentences (`<key>_coded`) in the active language, else the
   *  text as the server wrote it. */
  const codedCell = (row, key) => saidText($t, row?.[`${key}_coded`], 'note', fieldOf(row, key));
  // What a save as scanner made: one line each, with a link when its page can open it.
  const created = $derived((Array.isArray(result?.scanner?.objects) ? result.scanner.objects : []).filter((o) => o && (o.name || o.id)));
  // Columns the result names by horizon: key -> `{ h }`.
  const dynamic = $derived(
    Object.fromEntries((Array.isArray(result?.columns) ? result.columns : []).filter((c) => c?.key).map((c) => [c.key, c.horizon !== undefined && c.horizon !== null ? { h: c.horizon } : {}]))
  );

  // Which engine ran a backtest, and how a rule the Lab ran was executed (its costs among
  // them), as the server wrote it.
  const engine = $derived(result?.engine === 'lab' || result?.engine === 'backtest' ? result.engine : null);
  const execution = $derived.by(() => {
    const e = result?.execution;
    if (!e || typeof e !== 'object') return [];
    const coded = result?.execution_coded && typeof result.execution_coded === 'object' ? result.execution_coded : {};
    return Object.entries(e)
      .map(([key, v]) => {
        const said = coded[key] ? saidText($t, coded[key], 'exec', typeof v === 'string' ? v : '') : '';
        if (said) return { key, text: said };
        if (typeof v === 'string') return { key, text: v };
        if (key === 'costs' && v && typeof v === 'object') {
          const pct = (x) => (typeof x === 'number' ? `${fmtNum(x, 4)}\u202f%` : '');
          return { key, text: $t('lab.result.costs', { fee: pct(v.fee_pct), spread: pct(v.spread_pct), slippage: pct(v.slippage_pct), source: v.source ?? '' }) };
        }
        return null;
      })
      .filter(Boolean);
  });

  /** A view entry's label in the active language, its `{h}` style blanks filled from the
   *  result. */
  const viewLabel = (spec, fallback) => viewText($t, spec.label_key, spec.label || fallback, { ...labelParams(spec, result), ...(dynamic[spec.key] ?? {}) }, spec.format ?? null);

  function sortRows(id, rows, pick = (r, k) => r[k]) {
    const s = sorts[id];
    if (!s) return rows;
    const dir = s.dir === 'asc' ? 1 : -1;
    return [...rows].sort((a, b) => {
      const x = pick(a, s.key);
      const y = pick(b, s.key);
      if (x === y) return 0;
      if (x === null || x === undefined) return 1;
      if (y === null || y === undefined) return -1;
      return (typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y))) * dir;
    });
  }

  function columnsOf(tb) {
    return tb.columns.map((key) => ({
      key,
      label: humanKey(key),
      numeric: tb.rows.every((r) => r[key] === null || r[key] === undefined || typeof r[key] === 'number'),
      sortable: true
    }));
  }

  const specColumns = (spec, rows) =>
    (spec.columns?.length ? spec.columns : Object.keys(rows[0] ?? {}).map((key) => ({ key }))).map((c) => ({
      key: c.key,
      label: viewLabel(c, humanKey(c.key)),
      numeric: NUMERIC.has(c.format ?? (typeof rows[0]?.[c.key] === 'number' ? 'number' : 'text')),
      sortable: true,
      format: c.format ?? (rows.every((r) => r[c.key] === null || r[c.key] === undefined || typeof r[c.key] === 'number') ? 'number' : 'text'),
      signed: !!c.signed,
      sign: c.sign ?? null,
      spec: c
    }));

  /* ── Picked rows (a ranking of assets): follow-up runs and a universe from them. */

  let picked = $state([]); // dataset ids, in pick order
  let naming = $state(false);
  let followErr = $state('');
  const target = $derived(result?.target?.dataset_id ?? null);
  const pickable = (rows) => !!onfollow && !readonly && rows.some((r) => r?.dataset_id !== undefined && r?.dataset_id !== null);
  const togglePick = (id) => (picked = picked.includes(id) ? picked.filter((x) => x !== id) : [...picked, id]);
  const pickedRows = (rows) => picked.map((id) => rows.find((r) => r.dataset_id === id)).filter(Boolean);
  const dsOf = (r) => ({ dataset_id: r.dataset_id, ticker: r.ticker ?? r.label ?? String(r.dataset_id), timeframe: r.timeframe ?? '', provider: r.provider ?? '' });

  function follow(kind, rows) {
    const list = pickedRows(rows);
    if (kind === 'pair') {
      const tgt = result?.target ?? {};
      onfollow({ action_id: 'pairs', dataset_ids: [target, list[0].dataset_id], batch: false, datasets: [{ dataset_id: target, ticker: tgt.ticker ?? '', timeframe: tgt.timeframe ?? '', provider: tgt.provider ?? '' }, dsOf(list[0])] });
    } else {
      onfollow({ action_id: 'profile', dataset_ids: list.map((r) => r.dataset_id), batch: list.length > 1, datasets: list.map(dsOf) });
    }
  }

  async function addUniverse(values) {
    const name = (values.name ?? '').trim();
    if (!name || !studyId) return;
    try {
      const u = await labApi.universeFromDatasets(studyId, name, picked);
      followErr = '';
      picked = [];
      onuniverse(u);
    } catch (e) {
      followErr = e.message;
    }
  }

  const charts = $derived(
    (view?.charts ?? [])
      .map((c) => ({ spec: c, data: chartData(result, c) }))
      .filter((c) => c.data)
      // Category axes (weekdays, months, hours) read in the user's language.
      .map((c) => (c.data.xKind === 'category' ? { ...c, data: { ...c.data, x: c.data.x.map((v) => wordText($t, v)) } } : c))
  );
  const tables = $derived(
    (view?.tables ?? [])
      .map((spec) => ({ spec, rows: tableRows(result, spec) }))
      .filter((x) => x.rows.length)
  );
  // A series is named by its `y_label_keys` entry; a lone one by the chart; the keys of a
  // `y: ['*']` chart (tickers) by themselves.
  function seriesNames(spec, data) {
    const ys = Array.isArray(spec.y) ? spec.y : [spec.y];
    const out = {};
    for (const s of data.series ?? []) {
      const i = ys.indexOf(s.key);
      const key = i >= 0 ? spec.y_label_keys?.[i] : null;
      const en = i >= 0 ? spec.y_labels?.[i] : null;
      const name = key ? labelOf($t, key, en || humanKey(s.key)) : i < 0 ? s.key : ys.length === 1 ? labelOf($t, spec.label_key, spec.label || humanKey(s.key)) : en || humanKey(String(s.key).split('.').at(-1));
      const p = labelParams(spec, result);
      out[s.key] = fillTemplate(fillCounts($t, name, p), p);
    }
    return out;
  }

  // A chart whose series are named by their own keys (`y: ['*']`, one per asset): its legend
  // reads tickers, in the figure face.
  const tickerSeries = (spec) => (Array.isArray(spec.y) ? spec.y : [spec.y]).includes('*');

  // A chart's axis names: its own, else the keys it reads (a scatter always names both).
  const axisName = (key, en, path) => (key || en ? labelOf($t, key, en || humanKey(String(path ?? '').split('.').at(-1))) : '');
  function axisTitles(spec) {
    const ys = Array.isArray(spec.y) ? spec.y : [spec.y];
    if (spec.kind !== 'scatter') return { x: axisName(spec.x_label_key, spec.x_label, spec.x), y: axisName(spec.y_axis_label_key, spec.y_axis_label, ys[0]) };
    return {
      x: axisName(spec.x_label_key, spec.x_label || humanKey(String(spec.x).split('.').at(-1)), spec.x),
      y: axisName(spec.y_axis_label_key ?? spec.y_label_keys?.[0], spec.y_axis_label || spec.y_labels?.[0] || humanKey(String(ys[0]).split('.').at(-1)), ys[0])
    };
  }
</script>

{#snippet more(id, total)}
  {#if total > (limits[id] ?? ROWS)}
    <Button size="sm" variant="ghost" onclick={() => (limits[id] = (limits[id] ?? ROWS) + ROWS * 5)}>
      {tc($t, 'lab.result.more', { n: total - (limits[id] ?? ROWS) })}
    </Button>
  {/if}
{/snippet}

{#if view}
  <div class="result">
    {#if sentence}
      <div class="verdict" data-code={verdict.code}>
        <Icon name="info" size={14} />
        <div>
          <p>{sentence}</p>
          {#if ruleText}<p class="rule">{$t('lab.result.rule', { rule: ruleText })}</p>{/if}
        </div>
      </div>
    {/if}
    {#if engine}
      <div class="notice">
        <Icon name="settings" size={14} />
        <div>
          <p>{$t(engine === 'lab' ? 'lab.result.engine.lab' : 'lab.result.engine.backtest')}</p>
          {#if execution.length}
            <dl class="exec">
              {#each execution as x (x.key)}<dt>{trOr($t, `lab.result.exec.${x.key}`, humanKey(x.key))}</dt><dd>{x.text}</dd>{/each}
            </dl>
          {/if}
          {#if saveNote}<p>{saveNote}</p>{/if}
        </div>
      </div>
    {/if}
    {#each notes as note (note.text)}
      <p class="notice"><Icon name="info" size={14} /><span>{saidText($t, note.coded, 'note', note.text)}</span></p>
    {/each}
    {#if measured}
      <p class="notice"><Icon name="clock" size={14} /><span>{measured}</span></p>
    {/if}
    {#if created.length}
      <div class="created">
        <h4>{$t('lab.result.createdTitle')}</h4>
        <ul>
          {#each created as o, i (o.link_id ?? o.id ?? i)}
            {@const n = tempName(o.name || o.id)}
            <li>
              <Icon name="link" size={13} />
              {#if typeof o.url === 'string' && o.url.startsWith('/') && !o.url.startsWith('//')}
                <a href={o.url}>{n.name}</a>
              {:else}
                <span>{n.name}</span>
              {/if}
              {#if o.module && o.kind}<span class="lab-muted">{linkKindLabel($t, o.module, o.kind)}</span>{/if}
              {#if typeof o.temporary === 'boolean' ? o.temporary : n.temporary}<span class="lab-chip warn">{$t('lab.graph.temporary')}</span>{/if}
            </li>
          {/each}
        </ul>
      </div>
    {/if}
    {#if view.metrics.length}
      <div class="tiles">
        {#each shownMetrics(view.metrics, result) as m (m.path)}
          {@const v = resolvePath(result, m.path)}
          {@const unit = m.unit_path ? resolvePath(result, m.unit_path) : null}
          <div class="tile">
            <span class="lbl">{viewLabel(m, humanKey(m.path.split('.').at(-1)))}</span>
            <span class="val">{#if (m.format ?? 'text') === 'text' && typeof v === 'string' && isTickerKey(m.path)}<span class="tk">{v}</span>{:else}<Fig value={v} format={m.format} signed={m.signed} sign={m.sign ?? null} currency={currencyOf(m, null, result)} decimals={decimalsOf(m, result)} {intraday} />{/if}{#if typeof unit === 'string' && unit}<span class="unit">{unit}</span>{/if}</span>
          </div>
        {/each}
      </div>
    {/if}

    {#each charts as c (c.spec.id ?? c.spec.path)}
      {@const ax = axisTitles(c.spec)}
      <figure class="chart">
        <figcaption>{viewLabel(c.spec, humanKey(c.spec.id ?? c.spec.path))}</figcaption>
        <LabChart data={c.data} names={seriesNames(c.spec, c.data)} format={c.spec.y_format ?? 'number'} currency={currencyOf(c.spec, null, result)} xTitle={ax.x} yTitle={ax.y} tickers={tickerSeries(c.spec)} {intraday} />
      </figure>
    {/each}

    {#each tables as tb, ti (tb.spec.name ?? tb.spec.path)}
      {@const id = `v${ti}`}
      {@const canPick = pickable(tb.rows)}
      {@const cols = [...(canPick ? [{ key: '__pick', label: '', sortable: false }] : []), ...specColumns(tb.spec, tb.rows)]}
      <div class="table">
        <h4>{viewLabel(tb.spec, humanKey(tb.spec.path))} <span class="lab-muted lab-num">{tb.rows.length}</span></h4>
        {#if canPick}
          <div class="pickbar">
            <span class="lab-muted">{picked.length ? tc($t, 'lab.result.picked', { n: picked.length }) : $t('lab.result.pickHint')}</span>
            {#if picked.length}
              {#if target && picked.length === 1}
                <Button size="sm" icon="git-compare" onclick={() => follow('pair', tb.rows)}>{$t('lab.result.pairTarget')}</Button>
              {/if}
              <Button size="sm" icon="trending-up" onclick={() => follow('profile', tb.rows)}>{$t('lab.result.profileThese')}</Button>
              {#if studyId}<Button size="sm" icon="layers" onclick={() => (naming = true)}>{$t('lab.result.addUniverse')}</Button>{/if}
              <Button size="sm" variant="ghost" onclick={() => (picked = [])}>{$t('lab.batch.none')}</Button>
            {/if}
          </div>
          <ErrorText error={followErr} />
        {/if}
        <div use:scrollCue={'.wrap'}><div class="tscroll">
          <Table columns={cols} rows={sortRows(id, tb.rows, (r, k) => fieldOf(r, k)).slice(0, limits[id] ?? ROWS)} rowKey={(_, i) => i} sort={sorts[id] ?? null} onsort={(s) => (sorts[id] = s)}>
            {#snippet cell(row, col)}
              {#if col.key === '__pick'}
                {#if row.dataset_id !== undefined && row.dataset_id !== null}
                  <input type="checkbox" checked={picked.includes(row.dataset_id)} aria-label={$t('lab.result.pickRow', { name: row.ticker ?? row.label ?? '' })} onchange={() => togglePick(row.dataset_id)} />
                {/if}
              {:else if col.format === 'text' && row?.[`${col.key}_coded`]}
                <span class="longtext">{codedCell(row, col.key)}</span>
              {:else if col.format === 'text' && typeof fieldOf(row, col.key) === 'string' && isTickerKey(col.key)}
                <span class="tk">{fieldOf(row, col.key)}</span>
              {:else if col.format === 'text' && typeof fieldOf(row, col.key) === 'string' && fieldOf(row, col.key).length > 24}
                <span class="longtext">{fieldOf(row, col.key)}</span>
              {:else}
                <Fig value={fieldOf(row, col.key)} format={col.format} signed={col.signed} sign={col.sign} currency={col.format === 'money' ? currencyOf(col.spec, row, result) : null} decimals={decimalsOf(col.spec, result)} {intraday} />
              {/if}
            {/snippet}
          </Table>
        </div></div>
        {@render more(id, tb.rows.length)}
      </div>
    {/each}

    <details class="raw">
      <summary><Icon name="chevron-right" size={13} />{$t('lab.result.raw')}</summary>
      <div class="tree"><JsonTree value={result} /></div>
    </details>
  </div>
{:else if !sections.length}
  <p class="lab-muted">{$t('lab.result.empty')}</p>
{:else}
  <div class="result">
    {#each sections as sec, si (si)}
      <section>
        {#if sec.path.length}<h3>{sec.path.map(humanKey).join(' › ')}</h3>{/if}
        {#if sec.tiles.length}
          <div class="tiles">
            {#each sec.tiles as tile (tile.key)}
              <div class="tile">
                <span class="lbl">{humanKey(tile.key)}</span>
                <span class="val" class:num={typeof tile.value === 'number'} class:date={isIsoDateTime(tile.value)}>{fmtValue(tile.value, $t, { intraday })}</span>
              </div>
            {/each}
          </div>
        {/if}
        {#each sec.tables as tb, ti (tb.key)}
          {@const id = `${si}.${ti}`}
          <div class="table">
            <h4>{humanKey(tb.key)} <span class="lab-muted lab-num">{tb.rows.length}</span></h4>
            <div use:scrollCue={'.wrap'}><div class="tscroll">
              <Table
                columns={columnsOf(tb)}
                rows={sortRows(id, tb.rows).slice(0, limits[id] ?? ROWS)}
                rowKey={(_, i) => i}
                sort={sorts[id] ?? null}
                onsort={(s) => (sorts[id] = s)}
              >
                {#snippet cell(row, col)}{fmtValue(row[col.key], $t, { intraday })}{/snippet}
              </Table>
            </div></div>
            {@render more(id, tb.rows.length)}
          </div>
        {/each}
        {#if sec.tree !== null}
          <div class="tree"><JsonTree value={sec.tree} /></div>
        {/if}
      </section>
    {/each}
  </div>
{/if}

<PromptModal
  bind:open={naming}
  title={$t('lab.result.addUniverse')}
  fields={[{ key: 'name', label: $t('lab.result.universeName'), required: true, value: '' }]}
  confirmLabel={$t('common.save')}
  onconfirm={addUniverse}
/>

<style>
  .result {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  h3 {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
  }
  h4,
  figcaption {
    margin: 0 0 var(--space-2);
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: var(--space-2);
  }
  .tile {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }
  .val {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    overflow-wrap: anywhere;
  }
  .val.num {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: var(--text-16);
  }
  .val :global(.fig.mono) {
    font-size: var(--text-16);
  }
  /* A tile's figure wraps between its words (a date and its time) instead of running out of
     the tile; a figure alone never breaks. */
  .val :global(.fig) {
    flex-wrap: wrap;
    white-space: normal;
    overflow-wrap: normal;
  }
  /* A ticker reads in the figure face, as in the comparison. */
  .tk {
    font-family: var(--font-mono);
    font-weight: var(--weight-semibold);
    white-space: nowrap;
  }
  /* The unit a series reads in (a macro series), beside its figure, in words. */
  .unit {
    margin-left: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  /* A timestamp breaks between its words, never inside a figure. */
  .val.date {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    overflow-wrap: normal;
  }
  .chart {
    min-width: 0;
    margin: 0;
  }
  /* What the figures say, in one sentence the server's figures fill. */
  .verdict,
  .notice {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-selected);
    color: var(--text-primary);
    font-size: var(--text-13);
    line-height: 1.5;
  }
  .verdict :global(svg),
  .notice :global(svg) {
    flex: none;
    margin-top: 2px;
    color: var(--text-link);
  }
  .verdict p,
  .notice p {
    margin: 0;
  }
  .rule {
    margin-top: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .exec {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    margin: var(--space-2) 0 0;
    font-size: var(--text-12);
  }
  .exec dt {
    color: var(--text-muted);
  }
  .exec dd {
    margin: 0;
  }
  .notice {
    background: var(--bg-sunken);
    color: var(--text-secondary);
  }
  .created ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .created li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-13);
  }
  .created a {
    color: var(--text-link);
  }
  .pickbar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  /* A note reads in full: it wraps in its cell, narrow enough for the table to fit its
     dialog (past that the table scrolls, its edge faded). */
  .longtext {
    display: block;
    min-width: 10rem;
    max-width: 22rem;
    white-space: normal;
    line-height: 1.4;
  }
  .table {
    min-width: 0;
  }
  .tscroll {
    max-height: 480px;
    overflow-y: auto;
  }
  .tree {
    padding: var(--space-2);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    overflow-x: auto;
  }
  .raw summary {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-link);
    font-size: var(--text-13);
    cursor: pointer;
    list-style: none;
  }
  .raw summary::-webkit-details-marker {
    display: none;
  }
  .raw[open] summary :global(svg) {
    rotate: 90deg;
  }
  .raw[open] summary {
    margin-bottom: var(--space-2);
  }
</style>
