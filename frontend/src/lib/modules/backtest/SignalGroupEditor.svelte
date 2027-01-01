<script>
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  // Edits a signal-condition group: each condition reads as one sentence line
  // (`left op right`), rows joined by a clickable AND/OR pill that toggles the group
  // logic. Bound via $bindable so edits flow to the parent.
  import { OPS, opIsBinary, defaultCondition } from './api.js';
  import OperandEditor from './OperandEditor.svelte';
  import { t } from '$lib/i18n';

  let {
    group = $bindable(),
    title = undefined,
    defaultOp = 'crosses_above',
    emptyHint = '',
    customIndicators = [],
    positions = false,
    // Pin the pickers to the viewport, for a group edited inside a modal (whose body scrolls).
    float = false
  } = $props();

  const titleText = $derived(title ?? $t('backtest.signalGroup.entry'));

  function add() {
    group.conditions.push(defaultCondition(defaultOp));
  }
  function remove(i) {
    group.conditions.splice(i, 1);
  }
  function toggleLogic() {
    group.logic = group.logic === 'any' ? 'all' : 'any';
  }
  // Switching to a binary op needs a right operand (unary-op conditions drop it).
  function setOp(c, op) {
    c.op = op;
    if (opIsBinary(op) && !c.right) c.right = { kind: 'price', field: 'close' };
  }
</script>

<div class="group">
  <div class="head">
    <span class="title">{titleText}</span>
    <button type="button" class="add" onclick={add}><Icon name="plus" size={11} /> {$t('backtest.signalGroup.rule')}</button>
  </div>

  {#if !group.conditions.length && emptyHint}
    <p class="hint">{emptyHint}</p>
  {/if}

  {#each group.conditions as c, i (c)}
    {#if i > 0}
      <button
        type="button"
        class="joiner"
        onclick={toggleLogic}
        title={$t('backtest.signalGroup.toggleLogicTitle')}
        >{group.logic === 'any' ? 'OR' : 'AND'}</button>
    {/if}
    <div class="cond">
      <OperandEditor bind:operand={c.left} {customIndicators} {positions} {float} />
      <div class="op">
        <Dropdown
          value={c.op}
          onpick={(v) => setOp(c, v)}
          ariaLabel={$t('backtest.signalGroup.rule')}
          {float}
          options={OPS.map((o) => ({ value: o.id, label: o.label }))}
        />
      </div>
      {#if opIsBinary(c.op) && c.right}
        <OperandEditor bind:operand={c.right} {customIndicators} {positions} {float} />
      {/if}
      <button type="button" class="rm" title={$t('backtest.signalGroup.removeRule')} onclick={() => remove(i)}>
        <Icon name="x" size={12} />
      </button>
    </div>
  {/each}
</div>

<style>
  .group {
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .add {
    display: inline-flex;
    align-items: center;
    background: transparent;
    cursor: pointer;
  }
  .add:hover {
    border-style: solid;
  }
  .joiner {
    align-self: center;
    border: none;
    font-weight: var(--fw-medium);
    letter-spacing: 0.08em;
    cursor: pointer;
  }
  .joiner:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .cond {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
  }
  .op {
    flex: none;
  }
  .rm {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    padding: var(--space-1);
  }

  /* ── Design V2: sentence-case title, ghost add, the rule as a white row with its filled fields,
     the logic joiner as a mono chip. */
  :global(:root) .group {
    gap: var(--space-2);
  }
  :global(:root) .head {
    margin-bottom: 0;
  }
  :global(:root) .title {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root) .add {
    height: 28px;
    gap: 6px;
    padding: 0 9px;
    border: none;
    border-radius: 8px;
    color: var(--text-secondary);
    font-size: 12.5px;
    font-weight: var(--weight-medium);
    text-transform: capitalize;
  }
  :global(:root) .add:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .hint {
    margin: 0;
    padding: 0 2px;
    color: var(--text-muted);
    font-size: var(--text-12);
    font-style: normal;
  }
  :global(:root) .joiner {
    padding: 0 8px;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    line-height: 19px;
  }
  :global(:root) .cond {
    gap: var(--space-2);
    padding: 6px;
    border: none;
    border-radius: 12px;
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  :global(:root) .op {
    width: 150px;
  }
  :global(:root) .rm {
    width: 28px;
    height: 28px;
    border-radius: 8px;
  }
  :global(:root) .rm:hover {
    background: var(--bg-sunken);
    color: var(--down);
  }
</style>
