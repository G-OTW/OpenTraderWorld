<script>
  // The comparison of one batch, recomputed by the server from its stored runs.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ComparisonView from './ComparisonView.svelte';
  import { labApi } from './api.js';
  import { actionLabel } from './format.js';
  import { t } from '$lib/i18n';

  // props: groupId (null = closed), study, actions, readonly, onclose(), onopenrun(runId),
  //        onopentable(tableId)
  let {
    groupId = null,
    study,
    actions = [],
    readonly = false,
    onclose = () => {},
    onopenrun = () => {},
    onopentable = () => {}
  } = $props();

  let comparison = $state(null);
  let error = $state('');

  const action = $derived(actions.find((a) => a.id === comparison?.action_id) ?? null);

  $effect(() => {
    const id = groupId;
    comparison = null;
    error = '';
    if (!id) return;
    labApi
      .runGroup(id)
      .then((c) => {
        if (id === groupId) comparison = c;
      })
      .catch((e) => (error = e.message));
  });
</script>

<Modal open={!!groupId} size="wide" title={action ? $t('lab.batch.titleOf', { action: actionLabel($t, action) }) : $t('lab.batch.title')} {onclose}>
  <ErrorText {error} />
  {#if comparison}
    <ComparisonView {comparison} {study} {groupId} inModal {readonly} title={action ? actionLabel($t, action) : ''} tableId={comparison.table_id ?? null} {onopenrun} {onopentable} />
  {:else if !error}
    <Skeleton height="10rem" />
  {/if}
  {#snippet footer()}
    <Button onclick={onclose}>{$t('common.close')}</Button>
  {/snippet}
</Modal>
