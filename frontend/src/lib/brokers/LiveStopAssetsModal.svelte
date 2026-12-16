<script>
  // The assets an account's live stop is limited to, and which result its limit counts. Nothing
  // is saved here: the limits dialog that opens it saves the whole.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import TagInput from '$lib/ui/TagInput.svelte';
  import { brokersApi } from './api.js';
  import { assetOf, covers } from './liveStop.js';
  import { t } from '$lib/i18n';

  let { open = $bindable(false), account = null, symbols = [], onAccount = false, onapply } = $props();

  let tags = $state([]);
  let whole = $state(false);
  let box = $state(null);
  /** What the account holds: `[{ symbol, asset_class }]`, or null while it is not known. */
  let held = $state(null);

  async function load(id) {
    held = null;
    try {
      const rows = await brokersApi.positions(id);
      if (open && account?.id === id) held = rows;
    } catch {
      // Only completions and the spelling hint need it.
    }
  }
  $effect(() => {
    if (!open || !account) return;
    tags = [...symbols];
    whole = onAccount;
    load(account.id);
  });

  const suggestions = $derived([...new Set((held ?? []).map((p) => assetOf(p.symbol, p.asset_class)))].sort());
  /** Listed, but matching nothing held now: right for an asset not traded yet, or a typo. */
  const unheld = $derived(held ? tags.filter((s) => !held.some((p) => covers([s], [p.symbol], p.asset_class))) : []);

  function apply() {
    box?.flush();
    const list = [...new Set(tags.map((s) => s.trim().toUpperCase()).filter(Boolean))];
    onapply?.(list, list.length > 0 && whole);
    open = false;
  }
</script>

<Modal bind:open title={$t('brokers.risk.assets.title')} subtitle={account?.name ?? ''} size="sm" onconfirm={apply}>
  <p class="hint">{$t('brokers.risk.assets.hint')}</p>
  <TagInput bind:this={box} bind:tags {suggestions} listId="live-stop-assets" placeholder={$t('brokers.risk.assets.placeholder')} />
  {#if unheld.length}
    <p class="hint">{$t('brokers.risk.assets.unheld', { assets: unheld.join(', ') })}</p>
  {/if}
  {#if tags.length}
    <label class="check">
      <input type="checkbox" class="sx-sw" role="switch" bind:checked={whole} />
      <span>{$t('brokers.risk.assets.whole')}</span>
    </label>
    <p class="hint">{$t(whole ? 'brokers.risk.assets.wholeOn' : 'brokers.risk.assets.wholeOff')}</p>
  {/if}

  {#snippet footer()}
    <Button variant="ghost" onclick={() => (open = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" onclick={apply}>{$t('common.done')}</Button>
  {/snippet}
</Modal>

<style>
  .hint {
    margin: var(--space-2) 0;
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.45;
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-3);
    font-size: var(--text-12);
  }
</style>
