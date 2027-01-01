<script>
  // Link an existing object to the study: pick a type, then one of its objects from the owning
  // module's own list. A type the Lab has no list for takes a pasted id. Linking never renames
  // the object; the server refuses an id that does not exist.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { labApi } from './api.js';
  import { linkSource } from './linkSources.js';
  import { linkKindLabel } from './format.js';
  import { moduleName, moduleById } from '$lib/modules/registry.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), study, kinds (from link-kinds), linked (object ids already linked),
  // onlinked(link)
  let { open = $bindable(false), study, kinds = [], linked = new Set(), onlinked = () => {} } = $props();

  let kindKey = $state('');
  let objectId = $state('');
  let objects = $state(null); // null while loading, [] when the module lists none
  let busy = $state(false);
  let error = $state('');

  const kindOptions = $derived(
    kinds.map((k) => ({
      value: `${k.module}/${k.kind}`,
      label: `${moduleName($t, moduleById(k.module)) || k.module} · ${linkKindLabel($t, k.module, k.kind, k.label_key)}`
    }))
  );
  const picked = $derived(kinds.find((k) => `${k.module}/${k.kind}` === kindKey) ?? null);
  const source = $derived(picked ? linkSource(picked.module, picked.kind) : null);
  const objectOptions = $derived((objects ?? []).filter((o) => !linked.has(o.id)).map((o) => ({ value: o.id, label: o.label })));

  $effect.pre(() => {
    if (open) {
      kindKey = '';
      objectId = '';
      objects = null;
      error = '';
    }
  });

  $effect(() => {
    const k = kindKey;
    const load = source;
    objectId = '';
    objects = null;
    if (!k || !load) return;
    load()
      .then((rows) => {
        if (k === kindKey) objects = rows;
      })
      .catch((e) => {
        if (k === kindKey) {
          objects = [];
          error = e.message;
        }
      });
  });

  async function confirm() {
    const id = String(objectId ?? '').trim();
    if (!picked || !id) return;
    busy = true;
    try {
      const link = await labApi.link(study.id, picked.module, picked.kind, id);
      open = false;
      onlinked(link);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<Modal bind:open title={$t('lab.links.add')} size="md">
  <div class="form">
    <Select label={$t('lab.links.kind')} placeholder={$t('lab.links.pickKind')} options={kindOptions} bind:value={kindKey} float />
    {#if picked}
      {#if !source}
        <Input label={$t('lab.links.objectId')} hint={$t('lab.links.pasteHint')} bind:value={objectId} />
      {:else if objects === null}
        <Skeleton height="2.5rem" />
      {:else if !objectOptions.length}
        <p class="lab-muted">{$t('lab.links.noObjects')}</p>
      {:else}
        <Select
          label={$t('lab.links.object')}
          placeholder={$t('lab.links.pickObject')}
          options={objectOptions}
          bind:value={objectId}
          searchable
          float
        />
      {/if}
    {/if}
    <ErrorText {error} />
  </div>
  {#snippet footer()}
    <Button onclick={() => (open = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" icon="link" loading={busy} disabled={!picked || !String(objectId ?? '').trim()} onclick={confirm}>
      {$t('lab.links.link')}
    </Button>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  p.lab-muted {
    margin: 0;
  }
</style>
