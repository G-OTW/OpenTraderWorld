<script>
  // The custom-indicator library, reachable from the Strategy step. Two states in one modal:
  // the list, and the formula-stack builder for one indicator. Saving refreshes the parent's
  // list (`onchange`) so a brand-new indicator is immediately pickable as an operand.
  //
  // The rows are the shared library ($lib/indicators) — the same definitions the chart draws.
  import Icon from '$lib/ui/Icon.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import IndicatorBuilder from '$lib/indicators/IndicatorBuilder.svelte';
  import { indicatorLib } from '$lib/indicators/api.js';
  import { defaultIndicatorDef } from '$lib/indicators/dag.js';
  import { t } from '$lib/i18n';

  let { open = $bindable(false), indicators = [], onchange } = $props();

  let editing = $state(false); // list ↔ builder
  let id = $state(null);
  let name = $state('');
  let def = $state(defaultIndicatorDef());
  let error = $state('');
  let query = $state('');

  const filtered = $derived(
    indicators.filter((i) => i.name.toLowerCase().includes(query.trim().toLowerCase()))
  );

  // Reopening always lands on the list, never on the last indicator edited.
  $effect(() => {
    if (open) return;
    editing = false;
    error = '';
  });

  function startNew() {
    id = null;
    name = '';
    def = defaultIndicatorDef();
    error = '';
    editing = true;
  }

  async function edit(i) {
    const full = await indicatorLib.get(i.id).catch(() => i);
    id = full.id;
    name = full.name;
    def = full.definition;
    error = '';
    editing = true;
  }

  async function save() {
    const n = name.trim();
    if (!n) {
      error = $t('backtest.indicators.nameRequired');
      return;
    }
    try {
      if (id) await indicatorLib.update(id, n, '', { definition: def });
      else await indicatorLib.create(n, '', { definition: def });
      editing = false;
      await onchange?.();
    } catch (e) {
      error = e.message;
    }
  }

  async function remove(i) {
    await indicatorLib.remove(i.id).catch(() => {});
    await onchange?.();
  }
</script>

<Modal
  bind:open
  size="lg"
  title={editing
    ? id
      ? $t('backtest.indicators.edit')
      : $t('backtest.indicators.new')
    : $t('backtest.indicators.title')}
>
  {#if !editing}
    <div class="bar">
      <input class="search" bind:value={query} placeholder={$t('backtest.indicators.search')} />
      <button class="new" onclick={startNew}><Icon name="plus" size={12} /> {$t('backtest.indicators.new')}</button>
    </div>
    {#if !indicators.length}
      <p class="empty">{$t('backtest.indicators.none')}</p>
    {:else}
      <div class="rows">
        {#each filtered as i (i.id)}
          <div class="row">
            <button class="main" onclick={() => edit(i)}>
              <span class="nm">{i.name}</span>
              <span class="when">{String(i.updated_at ?? '').slice(0, 10)}</span>
            </button>
            <button class="act danger" title={$t('common.remove')} onclick={() => remove(i)}><Icon name="x" size={12} /></button>
          </div>
        {/each}
      </div>
    {/if}
  {:else}
    <label class="field">
      <span>{$t('backtest.indicators.name')}</span>
      <!-- Switching to the builder moves focus to its first field (the New button is gone). -->
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={name} autofocus placeholder={$t('backtest.indicators.namePlaceholder')} />
    </label>
    <IndicatorBuilder bind:def />
    {#if error}<p class="err">{error}</p>{/if}
  {/if}

  {#snippet footer()}
    {#if editing}
      <button class="ghost" onclick={() => (editing = false)}>{$t('common.cancel')}</button>
      <button class="primary" onclick={save}>{$t('common.save')}</button>
    {:else}
      <button class="ghost" onclick={() => (open = false)}>{$t('common.close')}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .bar {
    display: flex;
  }
  .search {
    flex: 1;
    min-width: 0;
  }
  .new,
  .ghost,
  .primary {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    background: var(--surface-2);
    border: var(--hairline) solid var(--border-control);
    border-radius: 0;
    color: var(--text);
    font-size: var(--text-sm);
    padding: var(--space-1) var(--space-3);
    cursor: pointer;
    white-space: nowrap;
  }
  .primary {
    background: color-mix(in srgb, var(--accent) 22%, var(--surface-2));
  }
  .new:hover,
  .ghost:hover,
  .primary:hover {
    background: color-mix(in srgb, var(--accent) 14%, var(--surface-2));
  }
  .empty {
    padding: var(--space-4) 0;
  }
  .rows {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: center;
  }
  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    background: transparent;
    border: none;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .act {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    padding: var(--space-2);
    display: inline-flex;
  }
  .act.danger:hover {
    color: var(--red);
  }
  .field {
    display: flex;
    flex-direction: column;
  }
  .err {
    margin-top: var(--space-2);
  }
  /* Design V2: the search as a 40px sunken field, New as a quiet 40px button beside it, the
     list on hairlines with mono dates, the name label 12/500. */
  :global(:root) .bar {
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  :global(:root) .search {
    height: 40px;
  }
  :global(:root) .new {
    height: 40px;
    padding: 0 var(--space-4);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .new:hover {
    background: var(--bg-kbd);
  }
  :global(:root) .row {
    border-bottom: none;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .row:last-child {
    box-shadow: none;
  }
  :global(:root) .row:hover {
    background: var(--bg-sunken);
  }
  :global(:root) .main {
    min-height: 40px;
    padding: 0 var(--space-2);
    font-size: var(--text-13);
  }
  :global(:root) .when {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-11);
  }
  :global(:root) .act {
    border-radius: var(--radius-md);
  }
  :global(:root) .empty {
    color: var(--text-muted);
    font-size: var(--text-13);
    text-align: center;
  }
  :global(:root) .field {
    gap: 6px;
    margin-bottom: var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) .err {
    color: var(--down);
    font-size: var(--text-12);
  }
</style>
