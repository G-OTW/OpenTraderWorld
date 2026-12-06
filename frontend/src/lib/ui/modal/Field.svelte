<script>
  // A labelled field of a dialog (MODALS.md §4): label 12/500 above, red asterisk when
  // required, hint 11.5 muted below, the error in its place once shown. The control is the
  // child; it gets the label's id when it has none.
  //   <Field label="Name" required hint="Shown in the list" error={err}><input bind:value /></Field>
  // `wide` spans both columns of a FieldGrid.
  let { label = '', required = false, hint = '', error = '', id, wide = false, children } = $props();

  const uid = $props.id();
  const fieldId = $derived(id ?? `mfield-${uid}`);
  let box;
  $effect(() => {
    if (!box) return;
    const control = box.querySelector('input, select, textarea');
    if (!control) return;
    if (!id && !control.id) control.id = fieldId;
    if (error) control.setAttribute('aria-invalid', 'true');
    else control.removeAttribute('aria-invalid');
    if (error || hint) control.setAttribute('aria-describedby', `${fieldId}-msg`);
  });
</script>

<div class="m-field" class:wide class:has-error={!!error} bind:this={box}>
  {#if label}
    <label class="m-lab" for={fieldId}>{label}{#if required}<em aria-hidden="true">*</em>{/if}</label>
  {/if}
  {@render children?.()}
  {#if error}
    <p class="m-msg err" id="{fieldId}-msg" role="alert">{error}</p>
  {:else if hint}
    <p class="m-msg" id="{fieldId}-msg">{hint}</p>
  {/if}
</div>

<style>
  .m-field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .m-field.wide {
    grid-column: 1 / -1;
  }
  .m-field > :global(:is(input, select, textarea)) {
    width: 100%;
  }
  .m-lab {
    color: var(--text-secondary, var(--muted));
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .m-lab em {
    margin-left: 2px;
    color: var(--down, var(--red));
    font-style: normal;
  }
  .m-msg {
    margin: 0;
    color: var(--text-muted, var(--dim));
    font-size: 11.5px;
    line-height: 1.4;
  }
  .m-msg.err {
    color: var(--down, var(--red));
  }
</style>
