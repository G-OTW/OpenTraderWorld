<script>
  // Every object drawn on this instrument, in one list: what it is, where it sits, and the
  // three things a drawing needs once there are more than five of them, hide, lock and
  // delete. Reordering is the paint order, which is what decides who is on top.
  //
  // The list is the same array the chart draws, so anything done here is on screen before
  // the modal closes.
  import Icon from '$lib/ui/Icon.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { t } from '$lib/i18n';
  import { tz } from '$lib/tz.svelte.js';
  import { drawTool, isStudy } from './drawings.js';
  import { makeStampFmt } from './timeAxis.js';

  let {
    open = $bindable(false),
    drawings = $bindable([]),
    selected = $bindable(null),
    /** Formats a price the way this pane's axis does. */
    fmt = (v) => String(v)
  } = $props();

  const label = (d) => d.text?.trim() || $t(drawTool(d.tool).labelKey);
  const stamp = $derived(makeStampFmt(tz.value, true));
  const where = (d) => {
    // A computed object sits on bars, not at a price.
    if (isStudy(d.tool) || drawTool(d.tool).times) {
      const at = [d.a, d.b].filter(Boolean).map((p) => p.x).sort((x, y) => x - y);
      return at.map((ms) => stamp(new Date(ms).toISOString())).join(' → ');
    }
    if (d.pts) return [d.pts[0], d.pts.at(-1)].map((p) => fmt(p.y)).join(' → ');
    const parts = [];
    if (d.a?.y != null) parts.push(fmt(d.a.y));
    if (d.b?.y != null && d.b.y !== d.a?.y) parts.push(fmt(d.b.y));
    // A forecast reads from its first open to its last close.
    const end = d.tool === 'forecast' ? d.bars?.at(-1)?.c : null;
    if (end != null) parts.push(fmt(end));
    return parts.join(' → ');
  };

  const patch = (id, fields) =>
    (drawings = drawings.map((d) => (d.id === id ? { ...d, ...fields } : d)));

  function move(id, delta) {
    const i = drawings.findIndex((d) => d.id === id);
    const j = i + delta;
    if (i < 0 || j < 0 || j >= drawings.length) return;
    const next = drawings.slice();
    [next[i], next[j]] = [next[j], next[i]];
    drawings = next;
  }

  function remove(id) {
    drawings = drawings.filter((d) => d.id !== id);
    if (selected === id) selected = null;
  }
</script>

<Modal bind:open title={$t('histviz.objects.title')} size="md">
  <ul class="tree">
    {#each drawings as d, i (d.id)}
      <li class:sel={selected === d.id} class:off={d.hidden}>
        <button class="pick" onclick={() => (selected = d.id)} title={$t('histviz.objects.select')}>
          <span class="swatch" style:background={d.style?.color || 'var(--accent)'}></span>
          {#if d.ai}<span class="ai" title={$t('histviz.ai.made')}><Icon name="sparkles" size={11} /></span>{/if}
          <span class="name">{label(d)}</span>
          <span class="at">{where(d)}</span>
        </button>
        <button
          class="icon"
          title={$t(d.hidden ? 'histviz.panel.show' : 'histviz.panel.hide')}
          onclick={() => patch(d.id, { hidden: !d.hidden })}
        >
          <Icon name={d.hidden ? 'eye-off' : 'eye'} size={12} />
        </button>
        <button
          class="icon"
          class:on={d.locked}
          title={$t(d.locked ? 'histviz.objects.unlock' : 'histviz.objects.lock')}
          onclick={() => patch(d.id, { locked: !d.locked })}
        >
          <Icon name={d.locked ? 'lock' : 'unlock'} size={12} />
        </button>
        <button
          class="icon"
          disabled={i === 0}
          title={$t('histviz.objects.up')}
          onclick={() => move(d.id, -1)}
        >
          <Icon name="chevron-up" size={12} />
        </button>
        <button
          class="icon"
          disabled={i === drawings.length - 1}
          title={$t('histviz.objects.down')}
          onclick={() => move(d.id, 1)}
        >
          <Icon name="chevron-down" size={12} />
        </button>
        <button class="icon danger" title={$t('common.remove')} onclick={() => remove(d.id)}>
          <Icon name="trash-2" size={12} />
        </button>
      </li>
    {:else}
      <li class="empty">{$t('histviz.objects.empty')}</li>
    {/each}
  </ul>
</Modal>

<style>
  .tree {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .tree li {
    display: flex;
    align-items: center;
  }
  .tree li.off {
    opacity: 0.55;
  }
  .tree li.empty {
    border: 0;
  }
  .pick {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    padding: 3px var(--space-1);
    background: none;
    border: 0;
    cursor: pointer;
    text-align: left;
  }
  .swatch {
    width: 10px;
    height: 10px;
    flex: none;
  }
  .at {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .icon {
    display: inline-flex;
    background: none;
    cursor: pointer;
  }
  .icon:hover:not(:disabled) {
    border-color: var(--border);
  }
  .icon:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .icon.danger:hover {
    border-color: var(--red);
  }
  /* ───────── Design V2 (MODALS.md §4): 40px rows under hairlines, the selected one in frost ───────── */
  :global(:root) .tree li {
    gap: 2px;
    min-height: 40px;
    padding: 0 var(--space-1);
    border-bottom: none;
    border-radius: 0;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .tree li:last-child {
    box-shadow: none;
  }
  :global(:root) .tree li.sel {
    background: var(--otw-frost);
  }
  :global(:root[data-theme='dark']) .tree li.sel {
    background: var(--bg-selected);
  }
  :global(:root) .tree li.empty {
    padding: var(--space-4);
    border-radius: 12px;
    background: var(--bg-sunken);
    color: var(--text-muted);
    font-size: var(--text-13);
    box-shadow: none;
  }
  :global(:root) .pick {
    gap: 10px;
    min-height: 40px;
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) .swatch {
    border-radius: 3px;
  }
  :global(:root) .name {
    font-weight: var(--weight-medium);
  }
  :global(:root) .ai {
    display: inline-flex;
    flex: none;
    margin-right: calc(-1 * var(--space-1));
    color: var(--text-link);
  }
  :global(:root) .at {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-variant-numeric: tabular-nums;
  }
  :global(:root) .icon {
    width: 28px;
    height: 28px;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: none;
    border-radius: var(--radius-md);
    color: var(--text-muted);
  }
  :global(:root) .icon:hover:not(:disabled) {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .icon.on {
    color: var(--warn);
  }
  :global(:root) .icon.danger:hover {
    color: var(--down);
  }
</style>
