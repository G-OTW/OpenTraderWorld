<script>
  // The feed of one agent run, in event order: the goal, the assistant turns with their tool
  // calls (the chat's own message view, chips and charts), the study objects the run made
  // (each opens where it lives), notes writes, compactions, status changes, sub-agents, and
  // the write confirmations waiting for an answer. The feed only shows; every action goes
  // back to the tab through the callbacks.
  import MessageView from '$lib/modules/agent/MessageView.svelte';
  import ConfirmCard from '$lib/modules/agent/ConfirmCard.svelte';
  import ToolChip from '$lib/modules/agent/ToolChip.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { STATUS_TONE } from './api.js';
  import { isLiveStatus, laneOf } from './logic.js';
  import { actionLabel, linkKindLabel, trOr } from './format.js';
  import { fmtBytes, fmtNum, fmtTokens } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: goal, feed (logic.initFeed / reduceFeed), status, actions (the action catalog),
  //        children (the run's sub-agent runs), deciding (tool_use id being answered),
  //        ondecide(pending, approve), onpiece(piece), onrun(actionRunId), onsub(subRunId)
  //        (open a sub-agent on its own), ongo(tab)
  let {
    goal = '',
    feed,
    children = [],
    status = null,
    actions = [],
    deciding = null,
    ondecide = () => {},
    onpiece = () => {},
    onrun = () => {},
    onsub = null,
    ongo = () => {}
  } = $props();

  let box = $state(null);
  let follow = true;
  let open = $state({}); // sub-agent run id -> lane unfolded

  const pending = $derived(Object.values(feed.pending));
  const working = $derived(isLiveStatus(status) && !feed.live?.text && !pending.length);
  const statusLabel = (s) => trOr($t, `lab.run.status.${s}`, s);
  const childTitle = (runId) => feed.children[runId]?.title || $t('lab.agent.feed.subagent');
  const sectionLabel = (s) => trOr($t, `lab.agent.section.${s}`, s);

  // Stay at the live end unless the user scrolled up to read.
  function onscroll() {
    if (box) follow = box.scrollHeight - box.scrollTop - box.clientHeight < 48;
  }
  $effect(() => {
    void [feed.items.length, feed.live?.text, pending.length];
    if (box && follow) box.scrollTop = box.scrollHeight;
  });
</script>

<div class="lab-feed" bind:this={box} {onscroll}>
  {#if goal}
    <div class="lab-user"><span class="who">{$t('lab.agent.feed.goal')}</span><MessageView role="user" text={goal} /></div>
  {/if}

  {#each feed.items as it (it.key)}
    {#if it.type === 'turn' || it.type === 'tools'}
      <MessageView role="assistant" text={it.text ?? ''} thinking={it.thinking ?? ''} tools={it.tools} />
    {:else if it.type === 'user'}
      <div class="lab-user" class:pending={it.pending}><span class="who">{$t('lab.agent.feed.you')}</span><MessageView role="user" text={it.text} /></div>
    {:else if it.type === 'status'}
      <MessageView role="system" text={it.reason ? `${statusLabel(it.status)}: ${it.reason}` : statusLabel(it.status)} />
    {:else if it.type === 'compaction'}
      <MessageView role="system" text={it.covered_messages === 1 ? $t('lab.agent.feed.compactionOne') : $t('lab.agent.feed.compaction', { n: fmtNum(it.covered_messages ?? 0, 0) })} />
    {:else}
      <div class="ev" class:warn={it.type === 'untracked'} class:err={it.type === 'error'}>
        {#if it.child}<span class="lab-chip">{childTitle(it.run_id)}</span>{/if}
        {#if it.type === 'action_run'}
          <button type="button" class="row" onclick={() => onrun(it.action_run_id)}>
            <Icon name="play" size={13} />
            <span class="what">{actionLabel($t, actions.find((a) => a.id === it.action_id)) || it.action_id}</span>
            {#if it.status}<Badge tone={STATUS_TONE[it.status] ?? 'neutral'}>{statusLabel(it.status)}</Badge>{/if}
            <Icon name="chevron-right" size={13} />
          </button>
        {:else if it.type === 'table'}
          <button type="button" class="row" onclick={() => ongo('tables')}>
            <Icon name="database" size={13} />
            <span class="what">{it.title || $t('lab.agent.feed.table')}</span>
            {#if it.rows_added}<span class="lab-muted lab-num">{it.rows_added === 1 ? $t('lab.agent.feed.rowsOne') : $t('lab.agent.feed.rows', { n: fmtNum(it.rows_added, 0) })}</span>{/if}
            <Icon name="chevron-right" size={13} />
          </button>
        {:else if it.type === 'piece'}
          <button type="button" class="row" onclick={() => onpiece(it.piece)}>
            <Icon name="file-text" size={13} />
            <span class="what">{it.piece.name}</span>
            <span class="lab-chip">{it.piece.mime}</span>
            {#if it.piece.size !== null}<span class="lab-muted lab-num">{fmtBytes(it.piece.size)}</span>{/if}
            <Icon name="chevron-right" size={13} />
          </button>
        {:else if it.type === 'link'}
          <button type="button" class="row" onclick={() => ongo('pieces')}>
            <Icon name="link" size={13} />
            <span class="what">{it.label || it.object_id}</span>
            <span class="lab-muted">{linkKindLabel($t, it.module, it.kind)}</span>
            {#if it.temporary}<span class="lab-chip warn">{$t('lab.agent.feed.temporary')}</span>{/if}
            <Icon name="chevron-right" size={13} />
          </button>
        {:else if it.type === 'untracked'}
          <p class="line"><Icon name="alert-triangle" size={13} />{$t('lab.agent.feed.untracked', { call: `${it.method} ${it.path}` })}</p>
        {:else if it.type === 'notes'}
          <p class="line"><Icon name="file-text" size={13} />{$t('lab.agent.feed.notes', { section: sectionLabel(it.section) })}</p>
        {:else if it.type === 'subagent'}
          {@const lane = laneOf(feed, children, it.run_id)}
          <div class="lane" class:on={open[it.run_id]}>
            <div class="lanerow">
            <button type="button" class="lanehead" aria-expanded={!!open[it.run_id]} onclick={() => (open = { ...open, [it.run_id]: !open[it.run_id] })}>
              <Icon name={open[it.run_id] ? 'chevron-down' : 'chevron-right'} size={13} />
              <Icon name="bot" size={13} />
              <span class="what">{lane.title || $t('lab.agent.feed.subagent')}</span>
              {#if lane.status}<Badge tone={STATUS_TONE[lane.status] ?? 'neutral'}>{statusLabel(lane.status)}</Badge>{/if}
              <span class="lab-muted">{lane.tools === 1 ? $t('lab.agent.feed.toolsOne') : $t('lab.agent.feed.tools', { n: fmtNum(lane.tools ?? 0, 0) })}</span>
              {#if lane.usage}
                <span class="lab-muted">{$t('lab.agent.usage.in')} <span class="lab-num">{fmtTokens(lane.usage.input_tokens ?? 0)}</span> · {$t('lab.agent.usage.out')} <span class="lab-num">{fmtTokens(lane.usage.output_tokens ?? 0)}</span></span>
              {/if}
            </button>
            {#if onsub}
              <button type="button" class="lab-ico" title={$t('lab.agent.sub.open')} aria-label={$t('lab.agent.sub.open')} onclick={() => onsub(it.run_id)}><Icon name="external-link" size={13} /></button>
            {/if}
            </div>
            {#if lane.summary}<p class="summary">{lane.summary}</p>{/if}
            {#if open[it.run_id]}
              <div class="lanebody">
                {#if lane.calls?.length}
                  <div class="calls">
                    {#each lane.calls as c (c.id)}
                      <ToolChip name={c.name} input={c.input} result={c.result} is_error={c.is_error} />
                    {/each}
                  </div>
                {:else}
                  <p class="lab-muted">{$t('lab.agent.feed.noCalls')}</p>
                {/if}
                {#if lane.usage}
                  <p class="lab-muted">
                    {$t('lab.agent.usage.cacheRead')} <span class="lab-num">{fmtTokens(lane.usage.cache_read_tokens ?? 0)}</span> · {$t('lab.agent.usage.cacheWrite')} <span class="lab-num">{fmtTokens(lane.usage.cache_write_tokens ?? 0)}</span>
                  </p>
                {/if}
              </div>
            {/if}
          </div>
        {:else if it.type === 'error'}
          <p class="line"><Icon name="alert-triangle" size={13} />{it.message}</p>
        {/if}
      </div>
    {/if}
  {/each}

  {#if feed.live}
    <MessageView role="assistant" text={feed.live.text} thinking={feed.live.thinking} streaming />
  {/if}

  {#each pending as p (p.id)}
    {#if p.child}<span class="lab-chip">{childTitle(p.run_id)}</span>{/if}
    <ConfirmCard intent={p} deciding={deciding === p.id} ondecide={(approve) => ondecide(p, approve)} />
  {/each}

  {#if pending.length}
    <p class="waiting" role="status"><Icon name="clock" size={13} />{$t('lab.agent.waiting')}</p>
  {:else if working}
    <p class="working" role="status" aria-live="polite">
      <span class="dots"><i></i><i></i><i></i></span>{$t('lab.agent.working')}
    </p>
  {/if}
</div>

<style>
  .lab-feed {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 12rem;
    max-height: 70vh;
    overflow-y: auto;
    padding-right: var(--space-1);
  }
  .ev {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    min-width: 0;
  }
  .row {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .row:hover {
    background: var(--bg-selected);
  }
  .row:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .what {
    min-width: 0;
    margin-right: auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .line {
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  .ev.warn .line {
    color: var(--warn);
  }
  .ev.err .line {
    color: var(--down);
  }
  .lane {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-1);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  .lanerow {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .lanehead {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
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
  .lanehead:hover {
    background: var(--bg-selected);
  }
  .lanehead:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .lanebody {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2) var(--space-2) var(--space-5);
  }
  .lanebody p {
    margin: 0;
  }
  .calls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .summary {
    flex-basis: 100%;
    margin: 0;
    padding-left: var(--space-5);
    color: var(--text-muted);
    font-size: var(--text-12);
    white-space: pre-wrap;
  }
  .waiting,
  .working {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .waiting {
    color: var(--warn);
    font-weight: var(--weight-medium);
  }
  .dots {
    display: inline-flex;
    gap: var(--space-1);
  }
  .dots i {
    width: 4px;
    height: 4px;
    border-radius: var(--radius-pill);
    background: currentColor;
    animation: dot 1.2s ease-in-out infinite;
  }
  .dots i:nth-child(2) {
    animation-delay: 0.2s;
  }
  .dots i:nth-child(3) {
    animation-delay: 0.4s;
  }
  @keyframes dot {
    0%,
    80%,
    100% {
      opacity: 0.3;
    }
    40% {
      opacity: 1;
    }
  }
</style>
