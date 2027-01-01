<script>
  // Graph: how the study went, read from its runs, links and pieces (nothing stored for it).
  // One fixed column per lane, left to right: inputs, the study, its runs, the runs its agents
  // started, what it made, its report; each column titled, its nodes down it in time order (a
  // tall lane makes the drawing taller, never wider). One node per dataset; the files one run
  // made fold into one node that opens on a click. Edges are straight segments that run
  // through the gaps, never across a node. Drag or scroll to move, zoom with Ctrl and the
  // wheel or the buttons; fit shows the whole study, or its width from the top when the
  // whole would be too small to read. Hide node types from the legend. A node opens what it
  // stands for. While an agent run of the study is live, the graph reloads on its stream
  // events (debounced), never on a timer.
  import { goto } from '$app/navigation';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import PieceViewer from './PieceViewer.svelte';
  import { labApi, agentStream } from './api.js';
  import {
    EDGE_KINDS,
    changesGraph,
    collapseFiles,
    filterGraph,
    fitView,
    graphTarget,
    graphType,
    graphTypesIn,
    isLiveStatus,
    laneLayout,
    mergeDatasets,
    normalizeAgentEvent,
    offloadTool,
    tempName
  } from './logic.js';
  import { trOr } from './format.js';
  import { fmtStamp } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: study, onopenrun(runId), onagent(agentRunId), onopentable(tableId), ongo(tab)
  let { study, onopenrun = () => {}, onagent = () => {}, onopentable = () => {}, ongo = () => {} } = $props();

  const uid = $props.id();
  const NODE = { nodeW: 196, nodeH: 52, gapX: 64, gapY: 16, headerH: 28 };
  const REFRESH_MS = 600;
  const ZOOM = { min: 0.2, max: 2.5 };
  // Under this scale node text stops being readable: Fit goes no lower, the rest scrolls.
  const MIN_FIT = 0.75;

  let graph = $state.raw(null);
  let loading = $state(true);
  let error = $state('');
  let hidden = $state([]);
  let expanded = $state([]); // run node ids whose files show one by one
  let view = $state({ k: 1, x: 24, y: 24 });
  let viewport = $state(null);
  let live = $state(false);
  let viewing = $state(null);
  let pieces = null;
  let fitted = false;

  const types = $derived(graph ? graphTypesIn(graph) : []);
  const layout = $derived(graph ? laneLayout(collapseFiles(mergeDatasets(filterGraph(graph, hidden)), expanded), NODE) : null);
  const pathOf = (pts) => pts.map(([x, y], i) => `${i ? 'L' : 'M'}${x} ${y}`).join(' ');
  const typeLabel = (type) => trOr($t, `lab.graph.type.${type}`, type);
  const statusLabel = (s) => trOr($t, `lab.run.status.${s}`, s);

  async function load() {
    try {
      graph = await labApi.graph(study.id);
      error = '';
      if (!fitted && graph?.nodes?.length) {
        fitted = true;
        requestAnimationFrame(fit);
      }
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  function fit() {
    if (!viewport || !layout) return;
    view = fitView(layout.width, layout.height, viewport.clientWidth, viewport.clientHeight, 24, 1, MIN_FIT);
  }

  function zoomAt(factor, cx, cy) {
    const k = Math.min(ZOOM.max, Math.max(ZOOM.min, view.k * factor));
    const f = k / view.k;
    view = { k, x: cx - (cx - view.x) * f, y: cy - (cy - view.y) * f };
  }

  const zoomBy = (factor) => viewport && zoomAt(factor, viewport.clientWidth / 2, viewport.clientHeight / 2);

  /* ── Pan and wheel zoom on the ground (nodes stay clickable). */

  let drag = null;
  let dragging = $state(false);

  function onpointerdown(e) {
    if (e.button !== 0 || e.target.closest('.node')) return;
    drag = { id: e.pointerId, sx: e.clientX, sy: e.clientY, x: view.x, y: view.y };
    dragging = true;
    viewport.setPointerCapture(e.pointerId);
  }
  function onpointermove(e) {
    if (!drag || e.pointerId !== drag.id) return;
    view = { ...view, x: drag.x + e.clientX - drag.sx, y: drag.y + e.clientY - drag.sy };
  }
  function onpointerup(e) {
    if (drag && e.pointerId === drag.id) {
      drag = null;
      dragging = false;
    }
  }

  // A node type's colour. Data slots 5 and 6 sit close to the ground in both themes (pale on
  // light, dark on dark): they are pulled half way to the text colour so they keep contrast.
  const slotColor = (slot) =>
    slot === 5 || slot === 6 ? `color-mix(in srgb, var(--chart-${slot}) 50%, var(--text-primary))` : `var(--chart-${slot})`;

  // The wheel scrolls the drawing (a tall study reads down), Ctrl or a pinch zooms it; never
  // the page: the listener must be able to cancel.
  function wheel(node) {
    const h = (e) => {
      e.preventDefault();
      if (e.ctrlKey || e.metaKey) {
        const r = node.getBoundingClientRect();
        zoomAt(Math.exp(-e.deltaY * 0.0025), e.clientX - r.left, e.clientY - r.top);
        return;
      }
      const dx = e.shiftKey && !e.deltaX ? e.deltaY : e.deltaX;
      const dy = e.shiftKey && !e.deltaX ? 0 : e.deltaY;
      view = { ...view, x: view.x - dx, y: view.y - dy };
    };
    node.addEventListener('wheel', h, { passive: false });
    return { destroy: () => node.removeEventListener('wheel', h) };
  }

  /* ── Open what a node stands for. */

  async function open(node) {
    const to = graphTarget(node);
    if (!to) return;
    switch (to.to) {
      case 'files':
        expanded = [...expanded, to.id];
        return;
      case 'run':
        return onopenrun(to.id);
      case 'agent':
        return onagent(to.id);
      case 'table':
        return onopentable(to.id);
      case 'report':
        return ongo('report');
      case 'study':
        return ongo('overview');
      case 'url':
        return goto(to.url);
      case 'external':
        return window.open(to.url, '_blank', 'noopener,noreferrer');
      case 'piece':
        try {
          pieces ??= await labApi.pieces(study.id);
          let p = pieces.find((x) => x.id === to.id);
          if (!p) {
            pieces = await labApi.pieces(study.id);
            p = pieces.find((x) => x.id === to.id);
          }
          if (p) viewing = p;
          else error = $t('lab.graph.gone');
        } catch (e) {
          error = e.message;
        }
    }
  }

  /* ── Live: follow the study's running agent run, if any. */

  let stream = null;
  let timer = null;
  let cursor = 0;

  function refreshSoon() {
    clearTimeout(timer);
    timer = setTimeout(() => {
      pieces = null;
      load();
    }, REFRESH_MS);
  }

  function stopWatching() {
    stream?.close();
    stream = null;
    live = false;
  }

  async function watch(studyId) {
    try {
      const runs = await labApi.agentRuns(studyId);
      const running = runs.find((r) => isLiveStatus(r.status));
      if (!running || studyId !== study.id) return;
      const run = await labApi.agentRun(running.id);
      if (!isLiveStatus(run.status) || stream) return;
      cursor = Number(run.last_event_id) || 0;
      live = true;
      stream = agentStream(
        running.id,
        () => cursor,
        (kind, data) => {
          const ev = normalizeAgentEvent(kind, data);
          if (ev.id !== null && Number(ev.id) > cursor) cursor = Number(ev.id);
          if (kind === 'resync') return stream?.reconnect();
          if (changesGraph(kind)) refreshSoon();
          const of = ev.data?.run_id ?? ev.run_id;
          if (kind === 'status' && of === running.id && !isLiveStatus(ev.data?.status)) stopWatching();
        },
        (st, info) => {
          // The server ended the stream: the run is over.
          if (st === 'reconnecting' && info?.reason === 'end') {
            stopWatching();
            refreshSoon();
          }
        }
      );
    } catch {
      /* no live follow; the graph still reads */
    }
  }

  $effect(() => {
    const id = study.id;
    fitted = false;
    loading = true;
    load();
    watch(id);
    return () => {
      clearTimeout(timer);
      stopWatching();
    };
  });

  function toggleType(type) {
    hidden = hidden.includes(type) ? hidden.filter((x) => x !== type) : [...hidden, type];
  }
</script>

<div class="wrap">
  <div class="lab-card lab-bar">
    <div class="legend" role="group" aria-label={$t('lab.graph.legend')}>
      {#each types as type (type)}
        {@const g = graphType(type)}
        <button
          type="button"
          class="lg"
          class:off={hidden.includes(type)}
          style="--slot: {slotColor(g.slot)}"
          aria-pressed={!hidden.includes(type)}
          disabled={type === 'study'}
          title={hidden.includes(type) ? $t('lab.graph.show') : $t('lab.graph.hide')}
          onclick={() => toggleType(type)}
        >
          <span class="sw {g.shape}"><Icon name={g.icon} size={11} /></span>
          {typeLabel(type)}
        </button>
      {/each}
      {#each EDGE_KINDS as kind (kind)}
        <span class="lg edge">
          <svg width="22" height="8" aria-hidden="true"><line x1="1" y1="4" x2="21" y2="4" class="e {kind}" /></svg>
          {$t(`lab.graph.edge.${kind}`)}
        </span>
      {/each}
    </div>
    {#if live}<span class="lab-chip"><Icon name="radio" size={11} />{$t('lab.graph.live')}</span>{/if}
    {#if expanded.length}
      <Button size="sm" variant="ghost" icon="folder" onclick={() => (expanded = [])}>{$t('lab.graph.foldFiles')}</Button>
    {/if}
    <span class="zoom">
      <button type="button" class="lab-ico" title={$t('lab.graph.zoomOut')} aria-label={$t('lab.graph.zoomOut')} onclick={() => zoomBy(1 / 1.25)}><Icon name="minus" size={14} /></button>
      <span class="lab-muted lab-num pct">{Math.round(view.k * 100)}%</span>
      <button type="button" class="lab-ico" title={$t('lab.graph.zoomIn')} aria-label={$t('lab.graph.zoomIn')} onclick={() => zoomBy(1.25)}><Icon name="plus" size={14} /></button>
      <Button size="sm" variant="ghost" icon="maximize" onclick={fit}>{$t('lab.graph.fit')}</Button>
      <button type="button" class="lab-ico" title={$t('lab.graph.reload')} aria-label={$t('lab.graph.reload')} onclick={load}><Icon name="refresh-cw" size={14} /></button>
    </span>
  </div>

  {#if graph?.truncated}
    <p class="note"><Icon name="info" size={14} />{$t('lab.graph.truncated', { n: graph.nodes?.length ?? 0 })}</p>
  {/if}
  <ErrorText {error} />

  {#if loading && !graph}
    <Skeleton height="24rem" />
  {:else if !graph?.nodes?.length}
    <EmptyState icon="share-2" title={$t('lab.graph.emptyTitle')} description={$t('lab.graph.emptyBody')} />
  {:else if layout}
    <div
      class="lab-card viewport"
      class:dragging
      bind:this={viewport}
      use:wheel
      {onpointerdown}
      {onpointermove}
      {onpointerup}
      onpointercancel={onpointerup}
      role="group"
      aria-label={layout.nodes.length === 1 ? $t('lab.graph.ariaOne') : $t('lab.graph.aria', { n: layout.nodes.length })}
    >
      <div class="layer" style="width:{layout.width}px;height:{layout.height}px;transform:translate({view.x}px,{view.y}px) scale({view.k})">
        {#each layout.lanes as l (l.lane)}
          <div class="laneband" style="left:{l.x - NODE.gapX / 4}px;width:{NODE.nodeW + NODE.gapX / 2}px;height:{layout.height + NODE.gapY}px" aria-hidden="true"></div>
          <div class="lanehead" style="left:{l.x}px;width:{NODE.nodeW}px;height:{NODE.headerH}px">
            <span>{$t(`lab.graph.lane.${l.lane}`)}</span>
            <span class="lab-num">{l.count}</span>
          </div>
        {/each}
        <svg class="edges" width={layout.width} height={layout.height} aria-hidden="true">
          <defs>
            {#each EDGE_KINDS as kind (kind)}
              <marker id="{uid}-{kind}" viewBox="0 0 8 8" refX="8" refY="4" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
                <path d="M0 0 L8 4 L0 8 Z" class="head {kind}" />
              </marker>
            {/each}
          </defs>
          {#each layout.edges as e (`${e.from}>${e.to}>${e.kind}`)}
            {@const m = `url(#${uid}-${EDGE_KINDS.includes(e.kind) ? e.kind : 'used'})`}
            <path d={pathOf(e.points)} class="e {e.kind}" marker-end={e.reversed ? undefined : m} marker-start={e.reversed ? m : undefined} />
          {/each}
        </svg>
        {#each layout.nodes as n (n.id)}
          {@const g = graphType(n.type)}
          {@const name = n.type === 'files' ? { name: n.count === 1 ? $t('lab.graph.filesOne') : $t('lab.graph.files', { n: n.count }), temporary: false } : tempName(n.label)}
          <!-- A tool answer the agent set aside reads as its tool, when it was set aside under
               it; the whole name and its file name stay in the tooltip. -->
          {@const tool = n.type === 'piece' ? offloadTool(name.name) : null}
          {@const when = tool && n.at ? fmtStamp(n.at) : ''}
          <button
            type="button"
            class="node {g.shape}"
            class:broken={n.broken}
            style="left:{n.x}px;top:{n.y}px;width:{n.w}px;height:{n.h}px;--slot: {slotColor(g.slot)}"
            title={n.type === 'files' ? $t('lab.graph.filesOpen') : tool ? `${tool}${when ? ` · ${when}` : ''}\n${n.label}` : n.label}
            disabled={!graphTarget(n)}
            onclick={() => open(n)}
          >
            <span class="tile"><Icon name={g.icon} size={14} /></span>
            <span class="txt">
              <span class="label">{tool ?? (name.name || typeLabel(n.type))}</span>
              <span class="meta">
                <span>{typeLabel(n.type)}{when ? ` · ${when}` : ''}{n.status ? ` · ${statusLabel(n.status)}` : ''}</span>
                {#if n.temporary || name.temporary}<span class="lab-chip warn">{$t('lab.graph.temporary')}</span>{/if}
                {#if n.broken}<span class="lab-chip bad">{$t('lab.graph.broken')}</span>{/if}
              </span>
            </span>
          </button>
        {/each}
      </div>
    </div>
    <p class="lab-muted">{$t('lab.graph.hintLanes')}</p>
  {/if}
</div>

<PieceViewer piece={viewing} onclose={() => (viewing = null)} />

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  p {
    margin: 0;
  }
  .legend {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
  }
  .lg {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-12);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  button.lg {
    cursor: pointer;
  }
  button.lg:hover:not(:disabled) {
    background: var(--bg-subtle);
  }
  button.lg:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  button.lg:disabled {
    cursor: default;
  }
  .lg.off {
    color: var(--text-muted);
    text-decoration: line-through;
  }
  .lg.off .sw {
    opacity: 0.35;
  }
  .sw {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--slot) 24%, transparent);
    color: var(--text-primary);
  }
  .sw.run {
    border-radius: var(--radius-pill);
  }
  .zoom {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .pct {
    min-width: 3.5em;
    text-align: center;
  }
  .note {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }

  :global(:root .lab-module) .viewport {
    position: relative;
    height: 62vh;
    min-height: 320px;
    padding: 0;
    overflow: hidden;
    background: var(--bg-surface);
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  :global(:root .lab-module) .viewport.dragging {
    cursor: grabbing;
  }
  .layer {
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: 0 0;
  }
  .edges {
    position: absolute;
    inset: 0;
    overflow: visible;
  }
  /* Each lane: a title above its column and a faint band down it. */
  .lanehead {
    position: absolute;
    top: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: 0 var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .laneband {
    position: absolute;
    top: 0;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    opacity: 0.5;
    pointer-events: none;
  }
  .e {
    stroke: var(--text-muted);
    stroke-width: 1.5;
    fill: none;
  }
  .e.produced {
    stroke: var(--text-link);
  }
  .e.used {
    stroke-dasharray: 4 3;
  }
  .e.spawned {
    stroke-dasharray: 1 3;
    stroke-linecap: round;
  }
  .head {
    fill: var(--text-muted);
  }
  .head.produced {
    fill: var(--text-link);
  }

  .node {
    position: absolute;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-2) 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface), inset 3px 0 0 var(--slot);
    color: var(--text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .node.run {
    border-radius: var(--radius-pill);
    box-shadow: var(--ring-surface);
  }
  .node.hub {
    background: var(--bg-selected);
    box-shadow: var(--ring-surface), inset 4px 0 0 var(--slot);
  }
  .node.source {
    background: var(--bg-sunken);
  }
  .node:hover:not(:disabled) {
    background: var(--bg-subtle);
  }
  .node:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  .node:disabled {
    cursor: default;
  }
  .node.broken .label {
    color: var(--text-muted);
    text-decoration: line-through;
  }
  .tile {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--slot) 24%, transparent);
    color: var(--text-primary);
  }
  .node.run .tile {
    border-radius: var(--radius-pill);
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }
  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    color: var(--text-muted);
    font-size: var(--text-11);
    white-space: nowrap;
    overflow: hidden;
  }
  .meta > span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @media (prefers-reduced-motion: reduce) {
    .node:focus-visible,
    button.lg:focus-visible {
      scale: none;
    }
  }
</style>
