<script>
  // Lab: the universe library, shared between studies. A universe is a named, ordered set of
  // instruments (symbol, provider, timeframe) with the widest window it holds. Instruments
  // are picked with the charts' instrument picker; their bars are downloaded through Hist
  // Data when a study runs, or from here.
  import Shell from '$lib/modules/lab/Shell.svelte';
  import UniverseItems from '$lib/modules/lab/UniverseItems.svelte';
  import UniversePicker from '$lib/modules/lab/UniversePicker.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { labApi } from '$lib/modules/lab/api.js';
  import { itemsBody } from '$lib/modules/lab/logic.js';
  import { connectorsApi } from '$lib/connectors/api.js';
  import { labDemo } from '$lib/modules/lab/demo.svelte.js';
  import { t } from '$lib/i18n';

  /** How often a universe that is downloading is read again. */
  const POLL_MS = 2500;

  let universes = $state([]);
  let connectors = $state([]); // for the timeframes a provider serves
  let selectedId = $state(null);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state('');

  let editOpen = $state(false);
  let form = $state({ id: null, name: '', description: '' });
  let addOpen = $state(false);
  let deleting = $state(null);
  let win = $state({ from: '', until: '' });

  const selected = $derived(universes.find((u) => u.id === selectedId) ?? null);
  const downloading = $derived(!!selected?.items?.some((it) => it.state === 'downloading'));
  const toFetch = $derived((selected?.items ?? []).filter((it) => it.state === 'to_download' || it.state === 'error').length);
  const winDirty = $derived(!!selected && (win.from !== day(selected.date_from) || win.until !== day(selected.date_until)));

  const day = (iso) => (iso ? String(iso).slice(0, 10) : '');

  async function reload() {
    try {
      universes = await labApi.universes();
      if (!universes.some((u) => u.id === selectedId)) selectedId = universes[0]?.id ?? null;
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    reload();
    connectorsApi
      .list()
      .then((c) => (connectors = c))
      .catch(() => (connectors = []));
  });

  // The window fields follow the universe shown.
  $effect(() => {
    const u = universes.find((x) => x.id === selectedId);
    win = { from: day(u?.date_from), until: day(u?.date_until) };
  });

  // A universe that is downloading is read again until it is not.
  $effect(() => {
    if (!downloading) return;
    const id = selectedId;
    const timer = setInterval(async () => {
      try {
        put(await labApi.universe(id));
      } catch {
        /* the next tick reads it again */
      }
    }, POLL_MS);
    return () => clearInterval(timer);
  });

  /** Replace one universe in the list with the server's answer. */
  function put(u) {
    universes = universes.map((x) => (x.id === u.id ? u : x));
  }

  async function act(fn) {
    busy = true;
    try {
      await fn();
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }

  function create() {
    form = { id: null, name: '', description: '' };
    editOpen = true;
  }
  function edit(u) {
    form = { id: u.id, name: u.name, description: u.description ?? '' };
    editOpen = true;
  }
  const saveForm = () =>
    act(async () => {
      const body = { name: form.name.trim(), description: form.description };
      if (form.id) put(await labApi.saveUniverse(form.id, body));
      else {
        const u = await labApi.createUniverse(body);
        universes = [...universes, u];
        selectedId = u.id;
      }
      editOpen = false;
    });

  const setItems = (u, list) => act(async () => put(await labApi.saveUniverse(u.id, { items: list })));

  function reorder(from, to) {
    const list = itemsBody(selected.items);
    const [moved] = list.splice(from, 1);
    list.splice(to, 0, moved);
    setItems(selected, list);
  }
  const removeAt = (i) => setItems(selected, itemsBody(selected.items).filter((_, j) => j !== i));
  function setTimeframe(i, timeframe) {
    const list = itemsBody(selected.items);
    list[i] = { ...list[i], timeframe };
    setItems(selected, list);
  }
  /** The timeframes an instrument's provider serves, from its connector. */
  function timeframesOf(it) {
    const c = connectors.find((x) => x.id === it.connector_id) ?? connectors.find((x) => x.provider === it.provider);
    return c?.timeframes ?? [];
  }

  const addItems = (items) =>
    act(async () => {
      put(await labApi.saveUniverse(selected.id, { items: [...itemsBody(selected.items), ...items] }));
      addOpen = false;
    });

  const saveWindow = () => act(async () => put(await labApi.saveUniverse(selected.id, { date_from: win.from ?? '', date_until: win.until ?? '' })));

  const duplicate = () =>
    act(async () => {
      const u = await labApi.duplicateUniverse(selected.id);
      universes = [...universes, u];
      selectedId = u.id;
    });

  // Queue what the universe still needs; an instrument no download could be queued for says why.
  const prepare = () =>
    act(async () => {
      const u = await labApi.prepareUniverse(selected.id);
      put(u);
      if (u.errors?.length) throw new Error(u.errors.map((e) => `${e.name}: ${e.error}`).join('\n'));
    });

  const remove = () =>
    act(async () => {
      const u = deleting;
      deleting = null;
      await labApi.deleteUniverse(u.id);
      await reload();
    });
</script>

<Shell title={$t('lab.universes.title')} subtitle={$t('lab.universes.subtitle')}>
  {#snippet actions()}
    {#if !labDemo.on}
      <Button variant="primary" icon="plus" onclick={create}>{$t('lab.universes.new')}</Button>
    {/if}
  {/snippet}

  <ErrorText {error} />

  {#if loading}
    <Skeleton height="10rem" />
  {:else if !universes.length}
    <EmptyState icon="layers" title={$t('lab.universes.emptyTitle')} description={$t('lab.universes.emptyBody')}>
      {#snippet action()}
        {#if !labDemo.on}
          <Button variant="primary" icon="plus" onclick={create}>{$t('lab.universes.new')}</Button>
        {/if}
      {/snippet}
    </EmptyState>
  {:else}
    <div class="layout">
      <ul class="lab-card lab-list list" aria-label={$t('lab.universes.title')}>
        {#each universes as u (u.id)}
          <li>
            <button type="button" class="row" class:active={u.id === selectedId} onclick={() => (selectedId = u.id)}>
              <span class="name">{u.name}</span>
              <span class="lab-num lab-muted">{u.items?.length ?? 0}</span>
              {#if !u.ready}<span class="miss" role="img" title={$t('lab.universe.notReady')} aria-label={$t('lab.universe.notReady')}><Icon name="download" size={12} /></span>{/if}
            </button>
          </li>
        {/each}
      </ul>

      {#if selected}
        <section class="lab-card uni">
          <header class="uhead">
            <div class="title">
              <h2>{selected.name} <span class="lab-num count">{selected.items?.length ?? 0}</span></h2>
              {#if selected.description}<p class="desc">{selected.description}</p>{/if}
            </div>
            {#if !labDemo.on}
              <div class="acts">
                {#if downloading}
                  <Button size="sm" icon="download" loading disabled>{$t('lab.universe.state.downloading')}</Button>
                {:else if toFetch}
                  <Button size="sm" variant="primary" icon="download" disabled={busy} onclick={prepare}>{$t('lab.universes.download', { n: toFetch })}</Button>
                {/if}
                <Button size="sm" icon="plus" disabled={busy} onclick={() => (addOpen = true)}>{$t('lab.universes.add')}</Button>
                <span class="sep" aria-hidden="true"></span>
                <button class="lab-ico" disabled={busy} title={$t('lab.universes.duplicate')} aria-label={$t('lab.universes.duplicate')} onclick={duplicate}><Icon name="copy" size={14} /></button>
                <button class="lab-ico" disabled={busy} title={$t('common.edit')} aria-label={$t('common.edit')} onclick={() => edit(selected)}><Icon name="pencil" size={14} /></button>
                <button class="lab-ico del" disabled={busy} title={$t('common.delete')} aria-label={$t('common.delete')} onclick={() => (deleting = selected)}><Icon name="trash" size={14} /></button>
              </div>
            {/if}
          </header>
          <div class="window">
            <fieldset class="dates" disabled={labDemo.on || busy}>
              <div class="dt"><Input type="date" label={$t('lab.universes.dateFrom')} bind:value={win.from} /></div>
              <Icon name="arrow-right" size={14} />
              <div class="dt"><Input type="date" label={$t('lab.universes.dateUntil')} bind:value={win.until} /></div>
              {#if winDirty}<Button size="sm" variant="primary" loading={busy} onclick={saveWindow}>{$t('common.save')}</Button>{/if}
            </fieldset>
            <p class="hint">{$t('lab.universes.windowHint')} {$t('lab.universes.untilHint')}</p>
          </div>
          <UniverseItems
            items={selected.items ?? []}
            {busy}
            {timeframesOf}
            onreorder={labDemo.on ? null : reorder}
            onremove={labDemo.on ? null : removeAt}
            ontimeframe={labDemo.on ? null : setTimeframe}
          />
        </section>
      {/if}
    </div>
  {/if}

  <Modal bind:open={editOpen} title={form.id ? $t('lab.universes.edit') : $t('lab.universes.new')} onconfirm={saveForm}>
    <div class="form">
      <Input label={$t('lab.universes.name')} bind:value={form.name} required />
      <Input label={$t('lab.universes.description')} bind:value={form.description} multiline rows={3} />
    </div>
    {#snippet footer()}
      <Button onclick={() => (editOpen = false)}>{$t('common.cancel')}</Button>
      <Button variant="primary" loading={busy} disabled={!form.name.trim()} onclick={saveForm}>{$t('common.save')}</Button>
    {/snippet}
  </Modal>

  <UniversePicker bind:open={addOpen} have={selected?.items ?? []} {busy} onadd={addItems} />

  <ConfirmModal
    open={!!deleting}
    title={$t('lab.universes.deleteTitle')}
    message={$t('lab.universes.deleteBody', { name: deleting?.name ?? '' })}
    confirmLabel={$t('common.delete')}
    cancelLabel={$t('common.cancel')}
    danger
    onconfirm={remove}
    oncancel={() => (deleting = null)}
  />
</Shell>

<style>
  .layout {
    display: grid;
    grid-template-columns: 260px minmax(0, 1fr);
    gap: var(--space-3);
    align-items: start;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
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
  .row:hover {
    background: var(--bg-subtle);
  }
  .row.active {
    background: var(--bg-selected);
    box-shadow: inset 3px 0 0 var(--otw-teal);
  }
  .row:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .miss {
    display: inline-flex;
    color: var(--warn);
  }
  /* Leading :root: the Lab card header rule (lab-v2.css) centres its items. */
  :global(:root .lab-module) .lab-card > header.uhead {
    align-items: flex-start;
  }
  .title {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .count {
    margin-left: var(--space-1);
    padding: 0 var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    vertical-align: 2px;
  }
  .desc {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
    white-space: pre-wrap;
  }
  .acts {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .sep {
    width: 1px;
    height: 18px;
    margin: 0 var(--space-1);
    background: var(--border-subtle);
  }
  /* The date window: one band, the two dates on one baseline, the hint beside them. */
  .window {
    display: flex;
    align-items: flex-end;
    flex-wrap: wrap;
    gap: var(--space-3) var(--space-5);
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .dates {
    display: flex;
    align-items: flex-end;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: none;
    min-width: 0;
  }
  /* Save stands on the dates' baseline at their height. */
  .dates > :global(.btn) {
    height: var(--control-h);
  }
  .dates > :global(svg) {
    flex: none;
    margin-bottom: calc((var(--control-h) - 14px) / 2);
    color: var(--text-muted);
  }
  .dt {
    width: 168px;
  }
  .hint {
    flex: 1 1 260px;
    max-width: 56ch;
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-12);
    line-height: 1.5;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  @media (max-width: 900px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
