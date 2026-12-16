<script>
  import Icon from '$lib/ui/Icon.svelte';
  // Icon button that opens a modal to create a reminder inline on any page, without
  // navigating to the RemindMe module. Creates a custom reminder via remindApi.add.
  import { remindApi } from './api.js';
  import ReminderForm from './ReminderForm.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { t } from '$lib/i18n';

  // kind/linkedId pre-link the reminder to a goal/todo; defaultName seeds the name.
  // variant: 'icon' (header bell) | 'inline' (text button inside a form) | 'row' (square
  //   icon sized for a table row's actions, on the shared button.icon style).
  // defaults: any other ReminderForm field to seed — frequency, start_date, details, …
  //   (a caller that knows the schedule, e.g. a subscription's next billing date).
  // resolveLink: optional async () => { linkedId, linkedName, defaultName } resolved on click
  //   (e.g. the create modal saves the item first, then returns its new id).
  let {
    title = '',
    defaultName = '',
    kind = 'custom',
    linkedId = null,
    linkedName = '',
    variant = 'icon',
    defaults = null,
    resolveLink = null
  } = $props();

  let open = $state(false);
  let saving = $state(false);
  let busy = $state(false);
  // Resolved link info; falls back to the static props.
  let link = $state(null);

  const effTitle = $derived(title || $t('remindme.addReminder'));
  const effId = $derived(link?.linkedId ?? linkedId);
  const effName = $derived(link?.linkedName ?? linkedName);
  const effDefault = $derived(link?.defaultName ?? defaultName);
  const prelinked = $derived(kind !== 'custom' && effId != null);

  // Feed the form a one-item list so its linked-item picker shows the pre-linked
  // goal/todo by name.
  const goals = $derived(prelinked && kind === 'goal' ? [{ id: effId, name: effName }] : []);
  const todos = $derived(prelinked && kind === 'todo' ? [{ id: effId, name: effName }] : []);

  // `defaults` wins over the name/link seeds, so a caller can override any field.
  const initial = $derived(
    prelinked || effDefault || defaults
      ? { name: effDefault, kind, linked_id: effId, ...(defaults ?? {}) }
      : null
  );

  async function openModal() {
    if (resolveLink) {
      busy = true;
      try {
        link = await resolveLink();
        if (!link) return; // resolver aborted (e.g. validation failed)
      } finally {
        busy = false;
      }
    }
    open = true;
  }

  async function save(payload) {
    saving = true;
    try {
      await remindApi.add(payload);
      open = false;
    } finally {
      saving = false;
    }
  }
</script>

{#if variant === 'inline'}
  <button type="button" class="rem-inline" disabled={busy} onclick={openModal}><Icon name="bell" size={13} /> {effTitle}</button>
{:else if variant === 'row'}
  <button type="button" class="icon" title={effTitle} aria-label={effTitle} disabled={busy} onclick={openModal}><Icon name="bell" size={14} /></button>
{:else}
  <button class="rem-icon" title={effTitle} aria-label={effTitle} disabled={busy} onclick={openModal}><Icon name="bell" size={15} /></button>
{/if}

<Modal bind:open title={$t('remindme.form.newTitle')} size="md">
  {#key open}
    <ReminderForm {initial} {goals} {todos} onsubmit={save} oncancel={() => (open = false)} />
  {/key}
</Modal>

<style>
  /* Square on the shared control height, so it lines up with the .btn it sits next to
     in every page header. */
  .rem-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--control-h);
    height: var(--control-h);
    border-radius: 0;
    background: transparent;
    border: var(--hairline) solid var(--border-control);
    color: var(--text);
    font-size: var(--text-md);
    cursor: pointer;
  }
  .rem-icon:hover {
    background: var(--surface-2);
  }
  .rem-inline {
    align-self: flex-start;
    background: transparent;
    border: 0.5px solid var(--border-control);
    color: var(--text);
    border-radius: 0;
    padding: 6px var(--space-3);
    cursor: pointer;
    font-size: var(--text-sm);
  }
  .rem-inline:hover {
    background: var(--surface-2);
  }
</style>
