<script>
  // Create or edit a study: title, the question it answers, its context, folder and tags.
  // The short code is made by the server from the title and never changes.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Select from '$lib/ui/Select.svelte';
  import TagInput from '$lib/ui/TagInput.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { labApi } from './api.js';
  import { folderOptions } from './logic.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), study (null = create), folders, tags (suggestions),
  //        folderId (default folder on create), onsaved(study)
  let { open = $bindable(false), study = null, folders = [], tags = [], folderId = null, onsaved = () => {} } = $props();

  let form = $state({ title: '', question: '', context: '', folder: '', tags: [] });
  let tagInput = $state(null);
  let busy = $state(false);
  let error = $state('');

  $effect.pre(() => {
    if (!open) return;
    form = {
      title: study?.title ?? '',
      question: study?.question ?? '',
      context: study?.context ?? '',
      folder: String((study ? study.folder_id : folderId) ?? ''),
      tags: [...(study?.tags ?? [])]
    };
    error = '';
  });

  const folderOpts = $derived([
    { value: '', label: $t('lab.folders.none') },
    ...folderOptions(folders).map((f) => ({ value: String(f.id), label: `${'\u00a0\u00a0\u00a0'.repeat(f.depth)}${f.name}` }))
  ]);

  // Folder ids are opaque: send back the id as the server gave it, not its string form.
  const folderIdOf = (v) => (v === '' ? null : (folders.find((f) => String(f.id) === v)?.id ?? null));

  async function save() {
    tagInput?.flush();
    if (!form.title.trim()) return;
    busy = true;
    try {
      const body = {
        title: form.title.trim(),
        question: form.question,
        context: form.context,
        folder_id: folderIdOf(form.folder),
        tags: form.tags
      };
      const saved = study ? await labApi.saveStudy(study.id, body) : await labApi.createStudy(body);
      open = false;
      onsaved(saved);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<Modal bind:open title={study ? $t('lab.study.edit') : $t('lab.study.new')} size="md" onconfirm={save}>
  <div class="lab-form">
    <Input label={$t('lab.study.title')} bind:value={form.title} required />
    <Input label={$t('lab.study.question')} hint={$t('lab.study.questionHint')} bind:value={form.question} multiline rows={2} />
    <Input label={$t('lab.study.context')} hint={$t('lab.study.contextHint')} bind:value={form.context} multiline rows={3} />
    <Select label={$t('lab.study.folder')} options={folderOpts} bind:value={form.folder} float />
    <div class="field">
      <span class="lbl">{$t('lab.study.tags')}</span>
      <TagInput bind:this={tagInput} bind:tags={form.tags} suggestions={tags} listId="lab-study-tags" placeholder={$t('lab.study.tagsPlaceholder')} />
    </div>
    <ErrorText {error} />
  </div>
  {#snippet footer()}
    <Button onclick={() => (open = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" loading={busy} disabled={!form.title.trim()} onclick={save}>{$t('common.save')}</Button>
  {/snippet}
</Modal>

<style>
  .lab-form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
</style>
