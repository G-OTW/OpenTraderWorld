<script>
  // Edit several trades at once: only what several trades can share (category, strategy,
  // tags). A field left on "Unchanged" keeps each trade's own value.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import { t } from '$lib/i18n';

  let {
    open = $bindable(false),
    count = 0,
    categories = [],
    strategies = [],
    tags = [],
    // Receives { category_id?, strategy_id?, addTags }: an absent key is left unchanged.
    onapply = () => {}
  } = $props();

  const KEEP = '__keep';
  let category = $state(KEEP);
  let strategy = $state(KEEP);
  let addTags = $state([]);

  $effect(() => {
    if (!open) return;
    category = KEEP;
    strategy = KEEP;
    addTags = [];
  });

  const changed = $derived(category !== KEEP || strategy !== KEEP || addTags.length > 0);
  const keep = $derived({ value: KEEP, label: $t('journal.trades.unchanged') });

  function toggleTag(id) {
    addTags = addTags.includes(id) ? addTags.filter((x) => x !== id) : [...addTags, id];
  }

  function apply() {
    const patch = { addTags: [...addTags] };
    if (category !== KEEP) patch.category_id = category;
    if (strategy !== KEEP) patch.strategy_id = strategy;
    open = false;
    onapply(patch);
  }
</script>

<Modal bind:open title={$t('journal.trades.bulkEditTitle', { count })}>
  <div class="form">
    <div class="field">
      <span>{$t('journal.tradeForm.category')}</span>
      <Dropdown
        float
        bind:value={category}
        ariaLabel={$t('journal.tradeForm.category')}
        options={[keep, ...categories.map((c) => ({ value: c.id, label: c.name }))]}
      />
    </div>
    <div class="field">
      <span>{$t('journal.tradeForm.strategy')}</span>
      <Dropdown
        float
        bind:value={strategy}
        ariaLabel={$t('journal.tradeForm.strategy')}
        options={[keep, { value: null, label: '—' }, ...strategies.map((s) => ({ value: s.id, label: s.name }))]}
      />
    </div>
    {#if tags.length}
      <div class="field">
        <span>{$t('journal.trades.addTags')}</span>
        <div class="chips">
          {#each tags as tag (tag.id)}
            <button
              type="button"
              class="chip"
              class:active={addTags.includes(tag.id)}
              aria-pressed={addTags.includes(tag.id)}
              title={tag.description ?? ''}
              onclick={() => toggleTag(tag.id)}
            >
              {tag.name}
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </div>
  {#snippet footer()}
    <Button onclick={() => (open = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" disabled={!changed} onclick={apply}>{$t('common.save')}</Button>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
