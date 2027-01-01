<script>
  // Agent: a goal delegated to an agent that works on the study detached on the server. The
  // page follows the open run live (history first, then the stream from the last event id, so
  // a reconnect replays only what was missed), and can pause, resume, stop, steer it, answer
  // its write confirmations, and continue it once done. A run waiting for an answer stays
  // waiting, page open or not. After a server restart a run reads `interrupted` until resumed.
  // One main run per study at a time. A sub-agent opens on its own: its turns, calls and what
  // it made, followed live through its root's stream, with a way back to the main run.
  import { untrack } from 'svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Editor from '$lib/modules/editor/Editor.svelte';
  import { docsApi } from '$lib/modules/editor/api.js';
  import '$lib/modules/editor/editor-v2.css';
  import { agentApi } from '$lib/modules/agent/api.js';
  import AgentFeed from './AgentFeed.svelte';
  import AgentRunSettings from './AgentRunSettings.svelte';
  import AgentUsage from './AgentUsage.svelte';
  import PieceViewer from './PieceViewer.svelte';
  import { labApi, agentStream, STATUS_TONE } from './api.js';
  import { labDemo } from './demo.svelte.js';
  import {
    canStartAgent,
    dropPending,
    initFeed,
    isLiveStatus,
    normalizeAgentEvent,
    pushLocal,
    listedUsage,
    reduceFeed,
    reduceFeedAll,
    runControls,
    runDurationMs,
    runModel,
    runUsage,
    sumUsage,
    waitsForAnswer
  } from './logic.js';
  import { dropStartGoal } from './start.js';
  import { fmtMs, trOr } from './format.js';
  import { fmtDateTime, fmtMoney, fmtTokens } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: study, readonly, actions (the action catalog), initialRunId (an agent run to open,
  //        a sub-agent opens on its own), initialGoal (a goal to pre-fill when the study has
  //        no run yet; never started by itself), onopenrun(actionRunId), ongo(tab),
  //        onrunschanged()
  let {
    study,
    readonly = false,
    actions = [],
    initialRunId = null,
    initialGoal = '',
    onopenrun = () => {},
    ongo = () => {},
    onrunschanged = () => {}
  } = $props();

  const PAGE = 500;

  let runs = $state([]);
  let loadingRuns = $state(true);
  let selectedId = $state(null); // the root run the page follows (highlighted in the list)
  let run = $state(null); // the run shown: the root, or a sub-agent of it
  let sub = $state(false); // the run shown is a sub-agent
  let feed = $state.raw(initFeed(null));
  let loadingFeed = $state(false);
  let streamState = $state('');
  let text = $state('');
  let busy = $state('');
  let error = $state('');
  let notice = $state('');
  let deciding = $state(null);
  let settingsOpen = $state(false);
  let usageOpen = $state(false);
  let viewing = $state(null);
  let removing = $state(null);
  let removeTemp = $state(false);
  let notesId = $state(null);
  let notesDoc = $state(null);
  let notesErr = $state('');
  let now = $state(Date.now());

  let stream = null;
  let openSeq = 0;

  const status = $derived(feed.status ?? run?.status ?? null);
  const controls = $derived(runControls(status));
  const waiting = $derived(waitsForAnswer(feed));
  // The header counts the run with its sub-agents; a sub-agent shown alone counts its own.
  const spent = $derived(runUsage(feed, run, run?.children ?? []));
  const usage = $derived(sub ? spent.own : spent.total);
  const round = $derived(Math.max(Number(run?.rounds) || 0, feed.round ?? 0));
  const notesRev = $derived(feed.notesRev);
  const canStart = $derived(!readonly && canStartAgent(runs));
  // What the text box does: start a run, steer the running one, or continue a finished one.
  // A sub-agent takes no message: it answers to its parent.
  const mode = $derived(sub ? null : !run ? 'start' : controls.steer ? 'steer' : controls.continue ? 'continue' : null);
  const studyUsage = $derived(sumUsage(runs.map(listedUsage)));
  // The model at work, from the start of the run (its first status event says it).
  const modelLine = $derived(runModel(run, feed));
  const statusLabel = (s) => trOr($t, `lab.run.status.${s}`, s ?? '');

  /* ── Runs and the open one */

  async function loadRuns() {
    try {
      runs = await labApi.agentRuns(study.id);
    } catch (e) {
      error = e.message;
    } finally {
      loadingRuns = false;
    }
  }

  async function init() {
    await loadRuns();
    const first = initialRunId ?? runs.find((r) => isLiveStatus(r.status) || r.status === 'paused' || r.status === 'interrupted')?.id ?? runs[0]?.id ?? null;
    if (first) openRun(first);
    // A study made from a template offers its goal until a first run starts.
    else if (initialGoal && !text) text = initialGoal;
  }

  $effect(() => {
    void study.id;
    notesId = untrack(() => study.notes_doc_id ?? null);
    untrack(init);
    return () => closeStream();
  });

  async function openRun(id) {
    const seq = ++openSeq;
    closeStream();
    const listed = runs.find((r) => r.id === id) ?? null;
    selectedId = listed ? id : selectedId;
    run = listed;
    sub = false;
    feed = initFeed(id);
    loadingFeed = true;
    notice = '';
    try {
      const r = await labApi.agentRun(id);
      if (seq !== openSeq) return;
      const root = r.root_run_id ?? id;
      sub = root !== id;
      selectedId = root;
      run = r;
      // A sub-agent's own events: asked by run, and kept by run here too (the stream of its
      // root carries the whole tree).
      let after = 0;
      for (;;) {
        const page = await labApi.agentEvents(root, after, PAGE, sub ? id : null);
        if (seq !== openSeq) return;
        const events = page?.events ?? [];
        feed = reduceFeedAll(feed, sub ? events.filter((e) => !e.run_id || e.run_id === id) : events);
        if (events.length < PAGE) break;
        after = page.last_id ?? events[events.length - 1].id;
      }
      if (isLiveStatus(feed.status ?? run.status)) openStream(root);
      error = '';
    } catch (e) {
      if (seq === openSeq) error = e.message;
    } finally {
      if (seq === openSeq) loadingFeed = false;
    }
  }

  function newRun() {
    openSeq++;
    closeStream();
    selectedId = null;
    run = null;
    sub = false;
    feed = initFeed(null);
    notice = '';
  }

  /* ── Live stream */

  function openStream(rootId) {
    if (stream) return;
    stream = agentStream(
      rootId,
      () => feed.lastId,
      (kind, data) => onEvent(rootId, kind, data),
      (st, info) => {
        streamState = st;
        // The server ends the stream of a run it no longer holds: read where the run stands.
        if (st === 'reconnecting' && info?.reason === 'end') {
          closeStream();
          syncRun(rootId);
        }
      }
    );
  }

  function closeStream() {
    stream?.close();
    stream = null;
    streamState = '';
  }

  function onEvent(rootId, kind, data) {
    if (rootId !== selectedId) return;
    if (kind === 'resync') {
      stream?.reconnect();
      return;
    }
    const ev = normalizeAgentEvent(kind, data);
    // A sub-agent shown alone keeps its own events (a cursor still moves past the others').
    if (sub && ev.run_id && ev.run_id !== feed.rootId) {
      if (ev.id !== null && Number(ev.id) > feed.lastId) feed = { ...feed, lastId: Number(ev.id) };
      return;
    }
    const prev = feed.status;
    feed = reduceFeed(feed, ev);
    if (kind === 'notes' && !notesId) refreshNotesId();
    afterStatus(prev);
  }

  /** A status known to the page (from an answer or a read), not from the stream. */
  function applyStatus(s) {
    if (!s || !feed.rootId) return;
    const prev = feed.status;
    feed = reduceFeed(feed, { id: null, run_id: feed.rootId, kind: 'status', data: { status: s } });
    afterStatus(prev);
  }

  function afterStatus(prev) {
    const s = feed.status;
    if (!s || s === prev) return;
    if (!sub) runs = runs.map((r) => (r.id === selectedId ? { ...r, status: s } : r));
    if (isLiveStatus(s)) openStream(selectedId);
    else {
      closeStream();
      reloadEnded(feed.rootId);
    }
  }

  async function reloadEnded(id) {
    try {
      const [r, list] = await Promise.all([labApi.agentRun(id), labApi.agentRuns(study.id)]);
      runs = list;
      if (id === feed.rootId) run = r;
    } catch {
      /* the next action reads again */
    }
    onrunschanged();
  }

  async function syncRun(id) {
    try {
      const r = await labApi.agentRun(feed.rootId ?? id);
      if (id !== selectedId) return;
      run = r;
      applyStatus(r.status);
      if (isLiveStatus(feed.status)) openStream(id);
    } catch (e) {
      error = e.message;
    }
  }

  /* ── Actions */

  async function start() {
    const goal = text.trim();
    if (!goal || !canStart) return;
    busy = 'start';
    try {
      const r = await labApi.startAgent(study.id, goal);
      text = '';
      dropStartGoal(study.id);
      runs = [r, ...runs.filter((x) => x.id !== r.id)];
      onrunschanged();
      if (!notesId) refreshNotesId();
      error = '';
      await openRun(r.id);
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  async function send() {
    const msg = text.trim();
    if (!msg || !run || !mode || mode === 'start') return;
    busy = 'send';
    try {
      const r = await labApi.messageAgent(run.id, msg);
      text = '';
      // Confirmed in place when the run reads it (its `user` event).
      feed = pushLocal(feed, { type: 'user', text: msg, pending: true });
      if (r?.status) applyStatus(r.status);
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  async function control(name, fn) {
    if (!run) return;
    busy = name;
    try {
      const r = await fn(run.id);
      applyStatus(r?.status);
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  async function decide(p, approve) {
    if (deciding) return;
    deciding = p.id;
    notice = '';
    try {
      await agentApi.confirmWrite(p.conversation_id, p.id, approve);
    } catch (e) {
      if (e.status === 404) {
        feed = dropPending(feed, p.id);
        notice = $t('lab.agent.expired');
      } else error = e.message;
    } finally {
      deciding = null;
    }
  }

  async function removeRun() {
    const r = removing;
    busy = 'remove';
    try {
      await labApi.deleteAgentRun(r.id, removeTemp);
      removing = null;
      if (selectedId === r.id) newRun();
      await loadRuns();
      onrunschanged();
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = '';
    }
  }

  function onkeydown(e) {
    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      if (mode === 'start') start();
      else send();
    }
  }

  /* ── Notes: the study's Notes page in the Editor, read only here */

  async function refreshNotesId() {
    try {
      const s = await labApi.study(study.id);
      notesId = s.notes_doc_id ?? null;
    } catch {
      /* the panel says there are no notes yet */
    }
  }

  $effect(() => {
    const id = notesId;
    void notesRev;
    if (!id) {
      notesDoc = null;
      return;
    }
    docsApi
      .get(id)
      .then((d) => {
        if (id === notesId) {
          notesDoc = d;
          notesErr = '';
        }
      })
      .catch((e) => (notesErr = e.message));
  });

  // Durations of live runs tick.
  $effect(() => {
    if (!isLiveStatus(status) && !runs.some((r) => isLiveStatus(r.status))) return;
    const h = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(h);
  });
</script>

{#snippet usageLine(u)}
  <span class="usage">
    <span title={$t('lab.agent.usage.input_tokens')}>{$t('lab.agent.usage.in')} <span class="lab-num">{fmtTokens(u?.input_tokens ?? 0)}</span></span>
    <span title={$t('lab.agent.usage.output_tokens')}>{$t('lab.agent.usage.out')} <span class="lab-num">{fmtTokens(u?.output_tokens ?? 0)}</span></span>
    <span title={$t('lab.agent.usage.cache_read_tokens')}>{$t('lab.agent.usage.cacheRead')} <span class="lab-num">{fmtTokens(u?.cache_read_tokens ?? 0)}</span></span>
    <span title={$t('lab.agent.usage.cache_write_tokens')}>{$t('lab.agent.usage.cacheWrite')} <span class="lab-num">{fmtTokens(u?.cache_write_tokens ?? 0)}</span></span>
    {#if u?.cost_usd !== null && u?.cost_usd !== undefined}<span class="lab-num">{fmtMoney(u.cost_usd, 'USD', 4)}</span>{/if}
  </span>
{/snippet}

<div class="layout">
  <div class="main">
    <section class="lab-card">
      <header>
        <div class="title">
          {#if run && sub}
            <button type="button" class="back" onclick={() => openRun(run.parent_run_id ?? run.root_run_id)}>
              <Icon name="arrow-left" size={13} />{run.parent_run_id && run.parent_run_id !== run.root_run_id ? $t('lab.agent.sub.backParent') : $t('lab.agent.sub.back')}
            </button>
            <span class="lab-chip"><Icon name="bot" size={11} />{$t('lab.agent.feed.subagent')}</span>
            <Badge tone={STATUS_TONE[status] ?? 'neutral'}>{statusLabel(status)}</Badge>
            {#if modelLine}<span class="model" title={modelLine}><Icon name="bot" size={12} />{modelLine}</span>{/if}
          {:else if run}
            <Badge tone={STATUS_TONE[status] ?? 'neutral'}>{statusLabel(status)}</Badge>
            {#if waiting}<Badge tone="warn" icon="clock">{$t('lab.agent.waiting')}</Badge>{/if}
            {#if modelLine}<span class="model" title={modelLine}><Icon name="bot" size={12} />{modelLine}</span>{/if}
          {:else}
            <h2>{$t('lab.agent.newRun')}</h2>
          {/if}
        </div>
        {#if run && !sub && !labDemo.on}
          {#if controls.pause}
            <Button size="sm" icon="pause" loading={busy === 'pause'} onclick={() => control('pause', labApi.pauseAgent)}>{$t('lab.agent.pause')}</Button>
          {/if}
          {#if controls.resume}
            <Button size="sm" variant="primary" icon="play" loading={busy === 'resume'} onclick={() => control('resume', labApi.resumeAgent)}>{$t('lab.agent.resume')}</Button>
          {/if}
          {#if controls.stop}
            <Button size="sm" variant="danger" icon="square" loading={busy === 'stop'} onclick={() => control('stop', labApi.stopAgent)}>{$t('lab.agent.stop')}</Button>
          {/if}
          {#if controls.remove}
            <Button size="sm" variant="ghost" icon="trash" onclick={() => ((removing = run), (removeTemp = false))}>{$t('lab.agent.delete')}</Button>
          {/if}
        {/if}
        <Button size="sm" variant="ghost" icon="settings" onclick={() => (settingsOpen = true)}>{$t('lab.agent.settings')}</Button>
      </header>
      {#if run}
        {#if sub && run.task?.title}<p class="subtitle">{run.task.title}</p>{/if}
        <div class="sub">
          {@render usageLine(usage)}
          {#if !sub && spent.subagents > 0}<span class="lab-muted">{$t('lab.agent.withSubagents')}</span>{/if}
          <span class="lab-muted">
            {run.max_tool_rounds != null
              ? $t('lab.agent.rounds', { n: round, max: run.max_tool_rounds })
              : $t('lab.agent.roundsN', { n: round })}
          </span>
        </div>
        {#if status === 'interrupted'}<p class="note">{$t('lab.agent.interruptedHint')}</p>{/if}
        {#if status === 'pausing'}<p class="note">{$t('lab.agent.pausingHint')}</p>{/if}
        {#if run.error}<ErrorText error={run.error} copyable />{/if}
      {:else}
        <p class="lab-muted">{$t('lab.agent.intro')}</p>
      {/if}

      {#if streamState === 'reconnecting'}
        <p class="lab-muted live">{$t('lab.agent.reconnecting')}</p>
      {:else if streamState === 'refused'}
        <p class="lab-muted live">
          {$t('lab.agent.refused')}
          <Button size="sm" variant="ghost" icon="refresh-cw" onclick={() => stream?.reconnect()}>{$t('lab.agent.retry')}</Button>
        </p>
      {/if}

      {#if run}
        {#if loadingFeed && !feed.items.length}
          <Skeleton height="12rem" />
        {:else}
          <AgentFeed
            goal={run.goal}
            {feed}
            {status}
            {actions}
            children={run.children ?? []}
            {deciding}
            ondecide={decide}
            onpiece={(p) => (viewing = p)}
            onrun={onopenrun}
            onsub={openRun}
            {ongo}
          />
        {/if}
      {/if}

      <ErrorText error={notice} />
      <ErrorText {error} />

      {#if !sub}<div class="composer">
        <Input
          multiline
          rows={3}
          bind:value={text}
          placeholder={mode === 'steer'
            ? $t('lab.agent.steerPh')
            : mode === 'continue'
              ? $t('lab.agent.continuePh')
              : $t('lab.agent.goalPh')}
          disabled={readonly || !mode || (mode === 'start' && !canStart)}
          {onkeydown}
        />
        <div class="send">
          {#if mode === 'start'}
            <Button variant="primary" icon="play" loading={busy === 'start'} disabled={!canStart || !text.trim()} onclick={start}>{$t('lab.agent.start')}</Button>
          {:else if mode === 'steer'}
            <Button variant="primary" icon="send" loading={busy === 'send'} disabled={readonly || !text.trim()} onclick={send}>{$t('lab.agent.send')}</Button>
          {:else if mode === 'continue'}
            <Button variant="primary" icon="send" loading={busy === 'send'} disabled={readonly || !text.trim()} onclick={send}>{$t('lab.agent.continue')}</Button>
          {/if}
          {#if run}
            <Button icon="plus" disabled={!canStart} onclick={newRun}>{$t('lab.agent.newRun')}</Button>
          {/if}
        </div>
        {#if mode === 'start' && !canStart && !readonly}<p class="lab-muted">{$t('lab.agent.oneAtATime')}</p>{/if}
        {#if mode === 'steer'}<p class="lab-muted">{$t('lab.agent.steerHint')}</p>{/if}
      </div>{/if}
    </section>
  </div>

  <aside class="side">
    <section class="lab-card">
      <header>
        <h2>{$t('lab.agent.notes')}</h2>
        {#if notesId}
          <a class="lab-ico" href="/editor?doc={notesId}" title={$t('lab.tables.openEditor')} aria-label={$t('lab.tables.openEditor')}><Icon name="external-link" size={14} /></a>
        {/if}
      </header>
      <ErrorText error={notesErr} />
      {#if notesDoc}
        <div class="notes editor-module lab-embed lab-notes">
          {#key notesDoc}
            <Editor content={notesDoc.content} readonly embedded />
          {/key}
        </div>
      {:else}
        <p class="lab-muted">{$t('lab.agent.notesNone')}</p>
      {/if}
    </section>

    <section class="lab-card">
      <header>
        <h2>{$t('lab.agent.runs')}</h2>
        <button type="button" class="lab-ico" title={$t('lab.agent.usage.title')} aria-label={$t('lab.agent.usage.title')} onclick={() => (usageOpen = true)}><Icon name="bar-chart" size={14} /></button>
      </header>
      {#if loadingRuns}
        <Skeleton height="6rem" />
      {:else if !runs.length}
        <EmptyState compact icon="bot" title={$t('lab.agent.emptyTitle')} description={$t('lab.agent.emptyBody')} />
      {:else}
        <ul class="runs">
          {#each runs as r (r.id)}
            <li>
              <button type="button" class="runrow" class:on={r.id === selectedId} onclick={() => openRun(r.id)}>
                <span class="top">
                  <Badge tone={STATUS_TONE[r.status] ?? 'neutral'}>{statusLabel(r.status)}</Badge>
                  {#if r.id === selectedId && waiting}<Badge tone="warn" icon="clock">{$t('lab.agent.waitingShort')}</Badge>{/if}
                  <span class="lab-muted lab-num when">{fmtDateTime(r.started_at)}</span>
                </span>
                <span class="goal">{r.goal}</span>
                <span class="lab-muted">
                  <span class="lab-num">{fmtMs(runDurationMs(r, now), $t)}</span> · {$t('lab.agent.usage.in')} <span class="lab-num">{fmtTokens(listedUsage(r)?.input_tokens ?? 0)}</span> · {$t('lab.agent.usage.out')} <span class="lab-num">{fmtTokens(listedUsage(r)?.output_tokens ?? 0)}</span>
                </span>
              </button>
            </li>
          {/each}
        </ul>
        <div class="total">
          <span class="lab-muted">{$t('lab.agent.studyTotal')}</span>
          {@render usageLine(studyUsage)}
        </div>
      {/if}
    </section>
  </aside>
</div>

<PieceViewer piece={viewing} onclose={() => (viewing = null)} />
<AgentRunSettings bind:open={settingsOpen} {study} {readonly} />
<AgentUsage bind:open={usageOpen} {study} />

<Modal open={!!removing} title={$t('lab.agent.deleteTitle')} variant="confirm" onclose={() => (removing = null)}>
  <p class="msg">{$t('lab.agent.deleteBody')}</p>
  <label class="chk">
    <input type="checkbox" bind:checked={removeTemp} />
    <span>{$t('lab.agent.deleteTemporary')}</span>
  </label>
  {#snippet footer()}
    <Button onclick={() => (removing = null)}>{$t('common.cancel')}</Button>
    <Button variant="danger" loading={busy === 'remove'} onclick={removeRun}>{$t('common.delete')}</Button>
  {/snippet}
</Modal>

<style>
  .layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 320px;
    gap: var(--space-3);
    align-items: start;
  }
  .main,
  .side {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }
  .title {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    min-width: 0;
  }
  /* The model at work: a name, in the text face. */
  .model {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    max-width: 24rem;
    overflow: hidden;
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-size: var(--text-12);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sub {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3);
  }
  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-link);
    font: inherit;
    font-size: var(--text-12);
    cursor: pointer;
  }
  .back:hover {
    background: var(--bg-subtle);
  }
  .back:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  .subtitle {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  .usage {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    color: var(--text-secondary);
    font-size: var(--text-12);
  }
  .note {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  .live {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
  }
  .composer {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .composer p {
    margin: 0;
  }
  .send {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .notes {
    max-height: 50vh;
    overflow-y: auto;
    margin: 0 calc(-1 * var(--space-4));
  }
  .runs {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-height: 50vh;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }
  .runrow {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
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
  .runrow:hover {
    background: var(--bg-subtle);
  }
  .runrow.on {
    background: var(--bg-selected);
    box-shadow: inset 3px 0 0 var(--otw-teal);
  }
  .runrow:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .top {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .when {
    margin-left: auto;
  }
  .goal {
    display: -webkit-box;
    overflow: hidden;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
  .total {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding-top: var(--space-2);
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  .msg {
    margin: 0 0 var(--space-3);
    color: var(--text-primary);
  }
  .chk {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
  @media (max-width: 1100px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
