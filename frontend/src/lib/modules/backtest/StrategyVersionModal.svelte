<script>
  // A saved version of a strategy, read-only: what each wizard step said at the time, with
  // the way to restore it. Open while `version` is set.
  // props: version (full strategy version | null), onclose(), onrestore(version)
  import Modal from '$lib/ui/Modal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { migrateSettings } from './api.js';
  import { strategySummary, filtersSummary, sizingSummary, advancedSummary } from './summary.js';
  import { fmtVersionDate } from '$lib/versioning/state.svelte.js';
  import { t } from '$lib/i18n';

  let { version = null, onclose = () => {}, onrestore = () => {} } = $props();

  let open = $state(false);
  $effect(() => {
    open = !!version;
  });

  const steps = $derived.by(() => {
    if (!version) return [];
    const s = migrateSettings(version.settings);
    return [
      ['backtest.step.strategy', strategySummary(s, $t)],
      ['backtest.step.filters', filtersSummary(s, $t)],
      ['backtest.step.sizing', sizingSummary(s, $t)],
      ['backtest.step.advanced', advancedSummary(s, $t)]
    ];
  });
</script>

<Modal bind:open title={version?.name ?? ''} size="md" {onclose}>
  {#if version}
    <p class="meta">
      {fmtVersionDate(version.created_at)}{#if version.note}<span> · {version.note}</span>{/if}
    </p>
    {#if version.tags?.length}
      <p class="tags">{#each version.tags as tag (tag)}<span class="tag">{tag}</span>{/each}</p>
    {/if}
    <dl>
      {#each steps as [key, text] (key)}
        <dt>{$t(key)}</dt>
        <dd>{text}</dd>
      {/each}
    </dl>
  {/if}

  {#snippet footer()}
    <button class="ghost" onclick={() => { open = false; onclose(); }}>{$t('common.close')}</button>
    <button class="primary" onclick={() => onrestore(version)}>
      <Icon name="rotate-ccw" size={12} /> {$t('versioning.restore')}
    </button>
  {/snippet}
</Modal>

<style>
  .meta {
    margin: 0 0 var(--space-3);
  }
  .tags {
    display: flex;
    gap: var(--space-1);
    flex-wrap: wrap;
    margin: 0 0 var(--space-3);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    margin: 0;
  }
  dd {
    margin: 0;
  }
  /* Design V2: tags as neutral mono chips, the steps as label / value rows on hairlines. */
  :global(:root) .meta {
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  :global(:root) .tag {
    padding: 0 6px;
    border: none;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 20px;
  }
  :global(:root) dl {
    gap: 0 var(--space-5);
    font-size: var(--text-13);
  }
  :global(:root) :is(dt, dd) {
    padding: 10px 0;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) :is(dt, dd):nth-last-child(-n + 2) {
    box-shadow: none;
  }
  :global(:root) dt {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) dd {
    color: var(--text-primary);
    line-height: 1.5;
  }
</style>
