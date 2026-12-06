<script>
  // The five states every widget owes its reader, in one place: edit-mode preview,
  // error, loading, empty, populated. Before this each widget re-declared the same
  // {#if editing}…{:else if err}…{:else if x === null}… ladder plus its own `.hint`
  // rule, and they drifted — different skeleton shapes, different empty colours,
  // one of them still rendering its empty text in red.
  //
  //   <WidgetState {editing} {error} loading={rows === null} empty={rows?.length === 0}
  //     preview={$t('…preview')} emptyText={$t('…empty')}>
  //     …populated markup…
  //   </WidgetState>
  //
  // `rows` shapes the skeleton to the content that is coming (a list gets list-shaped
  // bones), so the layout does not jump when the data lands.
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import { t } from '$lib/i18n';
  import { widgetFrame } from './frame.js';

  let {
    editing = false,
    preview = '',
    error = '',
    loading = false,
    empty = false,
    emptyText = '',
    emptyAction = '',
    emptyHref = '',
    onemptyaction = null,
    // The error state offers a retry (DESIGN.md §4) when the widget can reload.
    onretry = null,
    rows = 3,
    children
  } = $props();

  // Defaults from the frame: every error offers a retry (the frame remounts the widget)
  // and every empty widget invites to its module, unless the widget names its own action.
  const frame = widgetFrame();
  const retryFn = $derived(onretry ?? frame?.retry ?? null);
  const ownAction = $derived(!!(emptyAction && (emptyHref || onemptyaction)));
  const inviteHref = $derived(
    !ownAction && frame?.moduleHref ? frame.moduleHref : ''
  );
</script>

{#if editing}
  <p class="w-state">{preview}</p>
{:else if error}
  <ErrorText {error} compact />
  {#if retryFn}
    <button class="w-empty-action" type="button" onclick={retryFn}>{$t('common.retry')}</button>
  {/if}
{:else if loading}
  <div class="w-skeleton" aria-busy="true">
    <Skeleton {rows} height="1rem" gap="10px" />
  </div>
{:else if empty}
  <p class="w-state">{emptyText}</p>
  {#if emptyAction && emptyHref}
    <a class="w-empty-action" href={emptyHref}>{emptyAction}</a>
  {:else if emptyAction && onemptyaction}
    <button class="w-empty-action" type="button" onclick={onemptyaction}>{emptyAction}</button>
  {:else if inviteHref}
    <a class="w-empty-action" href={inviteHref}>{$t('dashboard.widgets.shell.open', { name: frame.moduleName })}</a>
  {/if}
{:else}
  {@render children?.()}
{/if}

<style>
  .w-empty-action { display: inline-block; color: var(--text-link); background: transparent; border: 0; padding: var(--space-1) 0; font-size: var(--text-sm); cursor: pointer; text-decoration: underline; }
</style>
