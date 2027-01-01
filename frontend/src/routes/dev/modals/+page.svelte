<script>
  import { page } from '$app/state';
  import Modal from '$lib/ui/Modal.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { Section, Field, FieldGrid, SettingRow, Stepper, Segmented, ChoiceChips, PickerList, LinkRow, Note } from '$lib/ui/modal';

  // Demo of the shared dialog (MODALS.md, mockups/{light,dark}/modal-baseline.html): every
  // slot and content pattern, to compare with the mockup. `?open=confirm` opens the S
  // confirm, `?open=none` neither.
  const which = page.url.searchParams.get('open') ?? 'baseline';
  let open = $state(which === 'baseline');
  let confirmOpen = $state(which === 'confirm');
  let tab = $state('a');
  let label = $state('Focused field');
  let currency = $state('USD');
  let optional = $state('');
  let number = $state('');
  let period = $state(20);
  let choice = $state('first');
  let kind = $state('selected');
  let query = $state('');
  let picked = $state(1);
  let log = $state([]);
  const items = [
    { id: 1, name: 'Selected item', code: 'CODE · UNIT' },
    { id: 2, name: 'List item', code: 'CODE · UNIT' },
    { id: 3, name: 'List item', code: 'CODE · UNIT' }
  ];
  const shown = $derived(items.filter((x) => x.name.toLowerCase().includes(query.toLowerCase())));
  const valid = $derived(label.trim().length > 0);

  function primary() {
    log = [...log, 'confirm'];
    open = false;
  }
</script>

<div class="demo">
  <h1>Dialogs</h1>
  <p>Shared Modal baseline (MODALS.md).</p>
  <div class="btns">
    <button class="primary" onclick={() => (open = true)}>Open baseline</button>
    <button class="btn" onclick={() => (confirmOpen = true)}>Open confirm</button>
  </div>
  <p class="log" data-log>{log.join(',')}</p>
</div>

<Modal
  bind:open
  title="Modal title"
  subtitle="One line that says what this does."
  size="md"
  tabs={[{ id: 'a', label: 'Option A' }, { id: 'b', label: 'Option B' }, { id: 'c', label: 'Option C' }, { id: 'd', label: 'Option D', badge: 'V5 · V6' }]}
  bind:tab
  confirmHint
  onclose={() => (log = [...log, 'close'])}
>
  <Section title="Section title">
    <FieldGrid>
      <Field label="Label" required hint="Focus C: background change + slight scale, no ring" error={valid ? '' : 'Required'}>
        <input type="text" bind:value={label} />
      </Field>
      <Field label="Select">
        <select bind:value={currency}><option>USD</option><option>EUR</option></select>
      </Field>
      <Field label="Optional field"><input type="text" placeholder="Optional" bind:value={optional} /></Field>
      <Field label="Number"><input type="text" class="mono" placeholder="e.g. 3 or −15" bind:value={number} /></Field>
    </FieldGrid>
  </Section>
  <Section>
    <SettingRow title="Setting name" description="One-line description of what it changes">
      <Stepper bind:value={period} min={1} max={500} label="Setting name" />
    </SettingRow>
    <SettingRow title="Choice" description="Short segmented choice">
      <Segmented options={[{ value: 'first', label: 'First' }, { value: 'second', label: 'Second' }]} bind:value={choice} label="Choice" />
    </SettingRow>
    <SettingRow title="Type" description="Single choice as chips">
      <ChoiceChips options={[{ value: 'selected', label: 'Selected' }, { value: 'o1', label: 'Other' }, { value: 'o2', label: 'Other' }]} bind:value={kind} label="Type" />
    </SettingRow>
  </Section>
  <Section>
    <PickerList items={shown} bind:query placeholder="Search by name or code" selected={picked} label={(x) => x.name} code={(x) => x.code} onselect={(x) => (picked = x.id)} empty="No match" />
    <div class="notes">
      <LinkRow icon="link" label="Link a portfolio or a broker account" onclick={() => (log = [...log, 'link'])} />
      <Note>Info note: context the user needs before filling the form. <a href="/dev/modals">Links in teal, underlined.</a></Note>
      <Note tone="warning" title="Warning note.">Security or irreversible consequence, one or two lines.</Note>
    </div>
  </Section>

  {#snippet footerStart()}
    <button class="ghost" type="button" onclick={() => { period = 20; choice = 'first'; }}><Icon name="rotate-ccw" size={14} />Reset</button>
  {/snippet}
  {#snippet footer()}
    <button class="ghost" type="button">Back</button>
    <button class="ghost" type="button" onclick={() => (open = false)}>Cancel</button>
    <button class="primary" type="button" disabled={!valid} onclick={primary}>Primary action</button>
  {/snippet}
</Modal>

<ConfirmModal bind:open={confirmOpen} title="Delete this item?" message="This cannot be undone." confirmLabel="Delete" danger onconfirm={() => (log = [...log, 'deleted'])} />

<style>
  .demo {
    padding: var(--space-6);
  }
  .btns {
    display: flex;
    gap: var(--space-2);
  }
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  .mono {
    font-family: var(--font-mono, var(--mono));
  }
</style>
