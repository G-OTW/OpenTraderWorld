<script>
  // Pieces and links: the study's files, the objects of other modules it relies on, and the
  // temporary objects made for it. The links registry is the truth about what belongs to the
  // study; names, missing objects and the page that opens each one are resolved by the server
  // on every read. Nothing in another module is deleted unless asked here, one by one or all
  // the temporary ones at once.
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import PiecesBlock from './PiecesBlock.svelte';
  import LinkPickerModal from './LinkPickerModal.svelte';
  import { labApi } from './api.js';
  import { groupLinks, tempName } from './logic.js';
  import { linkKindLabel, tc } from './format.js';
  import { moduleName, moduleById } from '$lib/modules/registry.js';
  import { t } from '$lib/i18n';

  // props: study, readonly
  let { study, readonly = false } = $props();

  let kinds = $state([]);
  let linked = $state([]);
  let temporary = $state([]);
  let loading = $state(true);
  let error = $state('');
  let notice = $state('');
  let picking = $state(false);
  let deleting = $state(null); // one temporary link whose object goes
  let cleaning = $state(false);
  let busy = $state(false);

  const groups = $derived(groupLinks(linked));
  const linkedIds = $derived(new Set([...linked, ...temporary].map((l) => l.object_id)));
  const kindOf = (l) => kinds.find((k) => k.module === l.module && k.kind === l.kind) ?? null;
  const modName = (m) => moduleName($t, moduleById(m)) || m;
  const kindName = (l) => linkKindLabel($t, l.module, l.kind, kindOf(l)?.label_key);

  async function reload() {
    try {
      const [k, a, b] = await Promise.all([labApi.linkKinds(), labApi.links(study.id, false), labApi.links(study.id, true)]);
      kinds = k;
      linked = a;
      temporary = b;
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void study.id;
    reload();
  });

  async function act(fn) {
    busy = true;
    notice = '';
    try {
      await fn();
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
      await reload();
    }
  }

  const unlink = (l) => act(() => labApi.unlink(l.id, false));
  const promote = (l) => act(() => labApi.promote(l.id));
  function removeObject() {
    const l = deleting;
    deleting = null;
    act(() => labApi.unlink(l.id, true));
  }
  function cleanup() {
    cleaning = false;
    act(async () => {
      const r = await labApi.cleanup(study.id);
      notice = tc($t, 'lab.temp.cleaned', { n: r.deleted });
      if (r.failed?.length) {
        throw new Error(tc($t, 'lab.temp.failed', { n: r.failed.length, errors: r.failed.map((f) => f.error).join('; ') }));
      }
    });
  }
</script>

{#snippet row(l, temp)}
  {@const shown = tempName(l.label)}
  <li class:broken={l.broken}>
    {#if l.url && !l.broken}
      <a class="row" href={l.url} title={$t('lab.links.open')}>
        <span class="name">{shown.name}</span>
        {#if shown.temporary || temp}<span class="lab-chip warn">{$t('lab.temp.badge')}</span>{/if}
        <span class="lab-muted">{temp ? `${modName(l.module)} · ` : ''}{kindName(l)}</span>
        <Icon name="external-link" size={12} />
      </a>
    {:else}
      <span class="row static">
        <span class="name">{shown.name}</span>
        {#if shown.temporary || temp}<span class="lab-chip warn">{$t('lab.temp.badge')}</span>{/if}
        <span class="lab-muted">{temp ? `${modName(l.module)} · ` : ''}{kindName(l)}</span>
        {#if l.broken}
          <span class="lab-chip bad" title={$t('lab.links.brokenHint')}><Icon name="alert-triangle" size={11} />{$t('lab.links.broken')}</span>
        {/if}
      </span>
    {/if}
    {#if !readonly}
      {#if temp}
        <button type="button" class="lab-ico" disabled={busy || l.broken} title={$t('lab.temp.promoteHint')} aria-label={$t('lab.temp.promote')} onclick={() => promote(l)}>
          <Icon name="pin" size={14} />
        </button>
        {#if kindOf(l)?.can_delete === false}
          <button type="button" class="lab-ico" disabled title={$t('lab.temp.cannotDelete')} aria-label={$t('lab.temp.delete')}><Icon name="trash" size={14} /></button>
        {:else}
          <button type="button" class="lab-ico del" disabled={busy} title={$t('lab.temp.delete')} aria-label={$t('lab.temp.delete')} onclick={() => (deleting = l)}>
            <Icon name="trash" size={14} />
          </button>
        {/if}
      {:else}
        <button type="button" class="lab-ico" disabled={busy} title={$t('lab.links.unlink')} aria-label={$t('lab.links.unlink')} onclick={() => unlink(l)}>
          <Icon name="x" size={14} />
        </button>
      {/if}
    {/if}
  </li>
{/snippet}

<div class="wrap">
  <PiecesBlock {study} {readonly} />

  <ErrorText {error} />

  <section class="lab-card" aria-label={$t('lab.links.title')}>
    <header>
      <h2>{$t('lab.links.title')} <span class="lab-muted lab-num">{linked.length}</span></h2>
      {#if !readonly}
        <Button size="sm" icon="link" disabled={!kinds.length} onclick={() => (picking = true)}>{$t('lab.links.add')}</Button>
      {/if}
    </header>
    <p class="lab-muted hint">{$t('lab.links.hint')}</p>
    {#if loading}
      <Skeleton height="4rem" />
    {:else if !linked.length}
      <EmptyState compact icon="link" title={$t('lab.links.emptyTitle')} description={$t('lab.links.emptyBody')} />
    {:else}
      {#each groups as g (g.module)}
        <div class="group">
          <h3><Icon name={moduleById(g.module)?.icon ?? 'layers'} size={13} />{modName(g.module)} <span class="lab-num">{g.links.length}</span></h3>
          <ul class="list">
            {#each g.links as l (l.id)}{@render row(l, false)}{/each}
          </ul>
        </div>
      {/each}
    {/if}
  </section>

  <section class="lab-card" aria-label={$t('lab.temp.title')}>
    <header>
      <h2>{$t('lab.temp.title')} <span class="lab-muted lab-num">{temporary.length}</span></h2>
      {#if !readonly && temporary.length}
        <Button size="sm" variant="danger" icon="trash" disabled={busy} onclick={() => (cleaning = true)}>{$t('lab.temp.deleteAll')}</Button>
      {/if}
    </header>
    <p class="lab-muted hint">{$t('lab.temp.hint', { code: study.code })}</p>
    <!-- What the last cleanup did, in the block it acted on. -->
    {#if notice}<p class="notice" role="status">{notice}</p>{/if}
    {#if loading}
      <Skeleton height="4rem" />
    {:else if !temporary.length}
      <EmptyState compact icon="clock" title={$t('lab.temp.emptyTitle')} description={$t('lab.temp.emptyBody')} />
    {:else}
      <ul class="list">
        {#each temporary as l (l.id)}{@render row(l, true)}{/each}
      </ul>
    {/if}
  </section>
</div>

<LinkPickerModal bind:open={picking} {study} {kinds} linked={linkedIds} onlinked={reload} />

<ConfirmModal
  open={!!deleting}
  title={$t('lab.temp.deleteTitle')}
  message={$t('lab.temp.deleteBody', { name: tempName(deleting?.label).name, module: deleting ? modName(deleting.module) : '' })}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={removeObject}
  oncancel={() => (deleting = null)}
/>

<ConfirmModal
  open={cleaning}
  title={$t('lab.temp.deleteAllTitle')}
  message={temporary.length === 1 ? $t('lab.temp.deleteAllBodyOne') : $t('lab.temp.deleteAllBody', { n: temporary.length })}
  confirmLabel={$t('common.delete')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={cleanup}
  oncancel={() => (cleaning = false)}
/>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .hint {
    margin: 0;
  }
  .notice {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: 0 var(--space-3);
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-semibold);
  }
  h3 .lab-num {
    color: var(--text-muted);
    font-weight: var(--weight-regular);
  }
  .list {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .row {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-size: var(--text-13);
    text-decoration: none;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  a.row {
    color: var(--text-link);
  }
  a.row:hover {
    background: var(--bg-subtle);
  }
  a.row:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .row .lab-muted {
    white-space: nowrap;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  li.broken .name {
    color: var(--text-muted);
    text-decoration: line-through;
  }
</style>
