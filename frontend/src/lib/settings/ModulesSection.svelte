<script>
  // Modules: browse every available module, install (make it available in the switcher and
  // dashboard) or detach (hide it). Detaching can optionally delete all of the module's
  // data. Installing/detaching only flips a visibility flag — nothing is downloaded.
  import { onMount } from 'svelte';
  import { featureModules } from '$lib/modules/registry';
  import { installedIds, ensureInstalled, installModule, detachModule } from '$lib/modules/installed.js';
  import Icon from '$lib/ui/Icon.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';

  let busy = $state(null); // id currently being installed/detached
  let error = $state('');

  let detaching = $state(null); // module pending detach confirmation
  let wipeData = $state(false);

  onMount(() => {
    ensureInstalled().catch((e) => (error = e.message));
  });

  const installedCount = $derived($installedIds ? $installedIds.size : 0);

  // Registry order is load order; the list reads better alphabetically.
  const sortedModules = $derived(
    [...featureModules].sort((a, b) => a.name.localeCompare(b.name))
  );

  // Search over the name and the description (an empty query shows the whole list).
  let query = $state('');
  const shownModules = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return sortedModules;
    return sortedModules.filter((m) =>
      `${m.name} ${m.descKey ? $t(m.descKey) : ''}`.toLowerCase().includes(q)
    );
  });

  function isInstalled(id) {
    return $installedIds?.has(id) ?? false;
  }

  async function doInstall(m) {
    busy = m.id;
    error = '';
    try {
      await installModule(m.id);
    } catch (e) {
      error = e.message;
    } finally {
      busy = null;
    }
  }

  function askDetach(m) {
    detaching = m;
    wipeData = false;
  }

  async function doDetach() {
    if (!detaching) return;
    const m = detaching;
    busy = m.id;
    error = '';
    try {
      await detachModule(m.id, wipeData);
      detaching = null;
    } catch (e) {
      error = e.message;
    } finally {
      busy = null;
    }
  }
</script>

<div class="section mods">
  <div class="head">
    <h2>{$t('settings.modules.title')}</h2>
    <span class="total">{$t('settings.modules.count', { count: installedCount })}</span>
  </div>
  <p class="muted small">{$t('settings.modules.subtitle')}</p>

  <div class="sx-v2 mods-tools">
    <label class="mods-search">
      <Icon name="search" size={14} />
      <input
        type="search"
        bind:value={query}
        placeholder={$t('settings.modules.search')}
        aria-label={$t('settings.modules.search')}
      />
    </label>
  </div>

  <ErrorText error={error} />

  {#if $installedIds === null}
    <!-- A row is an icon, a two-line label, and an action. Six of them, so the list keeps
         its height while the installed set loads. -->
    <!-- Reusing .ico/.label rather than skeleton-only classes: the bones then inherit the
         row's real geometry, which is the point of a skeleton over a spinner. -->
    <ul class="list" aria-busy="true">
      {#each Array.from({ length: 6 }, (_, i) => i) as i (i)}
        <li>
          <span class="ico"><Skeleton circle size="17px" /></span>
          <span class="label">
            <Skeleton height="0.9rem" width="35%" />
            <Skeleton height="0.75rem" width="70%" />
          </span>
          <Skeleton height="1.9rem" width="76px" />
        </li>
      {/each}
    </ul>
  {:else}
    <ul class="list">
      {#each shownModules as m (m.id)}
        <li class:installed={isInstalled(m.id)}>
          <span class="ico"><Icon name={m.icon} size={17} /></span>
          <span class="label">
            <span class="name">{m.name}</span>
            {#if m.descKey}<span class="desc">{$t(m.descKey)}</span>{/if}
          </span>
          {#if isInstalled(m.id)}
            <span class="badge green sx-chip cu">{$t('settings.modules.installed')}</span>
            <button class="ghost danger" disabled={busy === m.id} onclick={() => askDetach(m)}>
              {$t('settings.modules.detach')}
            </button>
          {:else}
            <span class="badge sx-v2 sx-chip cn">{$t('settings.modules.detached')}</span>
            <button class="primary" disabled={busy === m.id} onclick={() => doInstall(m)}>
              {busy === m.id ? $t('settings.modules.installing') : $t('settings.modules.install')}
            </button>
          {/if}
        </li>
      {:else}
        <li class="none">{$t('common.noMatches')}</li>
      {/each}
    </ul>
  {/if}
</div>

{#if detaching}
  <Modal open={true} title={$t('settings.modules.detachConfirmTitle', { name: detaching.name })} fit onclose={() => (detaching = null)}>
    <div class="dialog">
      <p class="muted small">{$t('settings.modules.detachConfirmBody', { name: detaching.name })}</p>
      <label class="check">
        <input type="checkbox" bind:checked={wipeData} />
        <span>
          {$t('settings.modules.alsoDelete', { name: detaching.name })}
          <span class="muted small block">{$t('settings.modules.deleteWarn')}</span>
        </span>
      </label>
    </div>
    {#snippet footer()}
      <button class="ghost" onclick={() => (detaching = null)}>{$t('common.cancel')}</button>
      <button class="primary danger" disabled={busy === detaching.id} onclick={doDetach}>
        {busy === detaching.id
          ? $t('settings.modules.detaching')
          : wipeData
            ? $t('settings.modules.detachDelete')
            : $t('settings.modules.detach')}
      </button>
    {/snippet}
  </Modal>
{/if}

<style>
  .section {
    max-width: 680px;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: 13.5px;
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
    color: var(--text);
  }
  .total {
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .list {
    list-style: none;
    margin: var(--space-4) 0 0;
    padding: 0;
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 10px var(--space-3);
    border-bottom: var(--hairline) solid var(--border);
  }
  .list li:last-child {
    border-bottom: none;
  }
  .ico {
    width: 1.4rem;
    display: inline-flex;
    justify-content: center;
    color: var(--dim);
  }
  .label {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .name {
    font-size: var(--text-base);
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .desc {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .muted {
    color: var(--dim);
  }
  .small {
    font-size: 11.5px;
  }
  .block {
    display: block;
  }

  .dialog {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .dialog p {
    margin: 0;
  }
  .check {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    font-size: var(--text-base);
    color: var(--text);
    cursor: pointer;
  }
  .check input {
    margin-top: 2px;
  }
</style>
