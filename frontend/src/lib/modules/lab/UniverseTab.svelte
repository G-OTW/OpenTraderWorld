<script>
  // Universe: the library universes this study runs on, and what its runs are narrowed to.
  // Attach, detach, see each instrument's state and download what is missing. Universes are
  // edited in the library; the run scope (window, sessions, exclusions) is the study's.
  import Button from '$lib/ui/Button.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import UniverseItems from './UniverseItems.svelte';
  import RunScope from './RunScope.svelte';
  import { fmtDate } from '$lib/format.js';
  import { labApi } from './api.js';
  import { t } from '$lib/i18n';

  // props: study, universes (the whole library), readonly, onchanged(study), onreload() (read
  //        the library again: a download moved)
  let { study, universes = [], readonly = false, onchanged = () => {}, onreload = () => {} } = $props();

  /** How often the library is read again while a universe downloads. */
  const POLL_MS = 2500;

  let toAttach = $state('');
  let busy = $state(false);
  let error = $state('');

  const attached = $derived(
    (study.universe_ids ?? []).map((id) => universes.find((u) => u.id === id)).filter(Boolean)
  );
  const free = $derived(universes.filter((u) => !(study.universe_ids ?? []).includes(u.id)));
  const freeOpts = $derived(free.map((u) => ({ value: String(u.id), label: `${u.name} (${u.items?.length ?? 0})` })));

  async function setIds(ids) {
    busy = true;
    try {
      onchanged(await labApi.saveStudy(study.id, { universe_ids: ids }));
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }

  async function attach() {
    const u = free.find((x) => String(x.id) === toAttach);
    if (!u) return;
    await setIds([...(study.universe_ids ?? []), u.id]);
    toAttach = '';
  }
  const detach = (u) => setIds((study.universe_ids ?? []).filter((id) => id !== u.id));

  const isDownloading = (u) => !!u.items?.some((it) => it.state === 'downloading');
  const toFetch = (u) => (u.items ?? []).filter((it) => it.state === 'to_download' || it.state === 'error').length;

  // Queue what a universe still needs; an instrument no download could be queued for says why.
  async function prepare(u) {
    busy = true;
    try {
      const r = await labApi.prepareUniverse(u.id);
      error = r.errors?.length ? r.errors.map((e) => `${e.name}: ${e.error}`).join('\n') : '';
      await onreload();
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }

  $effect(() => {
    if (!attached.some(isDownloading)) return;
    const timer = setInterval(() => onreload(), POLL_MS);
    return () => clearInterval(timer);
  });
</script>

<div class="wrap">
  {#if !readonly}
    <div class="lab-card lab-bar">
      <div class="sel">
        <Select options={freeOpts} bind:value={toAttach} placeholder={free.length ? $t('lab.universe.pick') : $t('lab.universe.allAttached')} disabled={!free.length} />
      </div>
      <Button icon="plus" loading={busy} disabled={!toAttach} onclick={attach}>{$t('lab.universe.attach')}</Button>
      <a class="lib" href="/lab/universes"><Icon name="layers" size={14} />{$t('lab.universe.library')}</a>
    </div>
  {/if}
  <ErrorText {error} />

  {#if !attached.length}
    <EmptyState icon="layers" title={$t('lab.universe.emptyTitle')} description={$t('lab.universe.emptyBody')} />
  {:else}
    {#each attached as u (u.id)}
      <section class="lab-card">
        <header>
          <h2>{u.name} <span class="lab-muted lab-num">{u.items?.length ?? 0}</span></h2>
          {#if !readonly && isDownloading(u)}
            <Button size="sm" icon="download" loading disabled>{$t('lab.universe.state.downloading')}</Button>
          {:else if !readonly && toFetch(u)}
            <Button size="sm" variant="primary" icon="download" disabled={busy} onclick={() => prepare(u)}>{$t('lab.universes.download', { n: toFetch(u) })}</Button>
          {/if}
          {#if !readonly}
            <Button size="sm" icon="x" disabled={busy} onclick={() => detach(u)}>{$t('lab.universe.detach')}</Button>
          {/if}
        </header>
        {#if u.description}<p class="desc">{u.description}</p>{/if}
        {#if u.date_from || u.date_until}
          <p class="lab-muted lab-num">{u.date_from ? fmtDate(u.date_from) : '…'} → {u.date_until ? fmtDate(u.date_until) : $t('lab.universe.now')}</p>
        {/if}
        <UniverseItems items={u.items ?? []} />
      </section>
    {/each}
  {/if}

  <RunScope {study} {readonly} {onchanged} />
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .sel {
    flex: 1 1 240px;
    min-width: 0;
  }
  .lib {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-left: auto;
    color: var(--text-link);
    font-size: var(--text-13);
    text-decoration: none;
  }
  .lib:hover {
    text-decoration: underline;
  }
  .desc {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-13);
    white-space: pre-wrap;
  }
</style>
