<script>
  // Delete a study, its runs, links and pieces. Its tables (Editor databases in the study's
  // Editor folder) and its temporary objects (in their own modules) stay unless their box is
  // ticked; both start unticked every time.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import { labApi } from './api.js';
  import { t } from '$lib/i18n';

  // props: study (null = closed), ondone(), oncancel()
  let { study = null, ondone = () => {}, oncancel = () => {} } = $props();

  let withTables = $state(false);
  let withTemporary = $state(false);
  let busy = $state(false);
  let error = $state('');

  $effect.pre(() => {
    if (study) {
      withTables = false;
      withTemporary = false;
      error = '';
    }
  });

  async function confirm() {
    busy = true;
    try {
      await labApi.deleteStudy(study.id, withTables, withTemporary);
      ondone();
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<Modal open={!!study} title={$t('lab.study.deleteTitle')} variant="confirm" onclose={oncancel}>
  <p class="msg">{$t('lab.study.deleteBody', { title: study?.title ?? '' })}</p>
  <label class="chk">
    <input type="checkbox" bind:checked={withTables} />
    <span>{$t('lab.study.deleteTables')}</span>
  </label>
  <label class="chk">
    <input type="checkbox" bind:checked={withTemporary} />
    <span>{$t('lab.study.deleteTemporary')}</span>
  </label>
  <ErrorText {error} />
  {#snippet footer()}
    <Button onclick={oncancel}>{$t('common.cancel')}</Button>
    <Button variant="danger" loading={busy} onclick={confirm}>{$t('common.delete')}</Button>
  {/snippet}
</Modal>

<style>
  .msg {
    margin: 0 0 var(--space-3);
    color: var(--text-primary);
  }
  .chk {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .chk + .chk {
    margin-top: var(--space-2);
  }
</style>
