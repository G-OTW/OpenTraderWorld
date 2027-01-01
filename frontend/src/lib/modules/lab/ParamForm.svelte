<script>
  // The parameter form of an action, generated from its catalog `params`. Values are bound;
  // checking and typing them for the request is `buildParams` (logic.js). A param with
  // `when: { key, in }` shows only while that other param holds one of those values (and is
  // neither checked nor sent otherwise). Types: number, integer, string, bool, enum, `date`
  // (the app's date picker, sent as YYYY-MM-DD), `list` (chips), `int_list` (whole numbers
  // typed `1, 5, 10`), `ref` (a picker over the owning module's objects, see RefField),
  // `form` (a choice of variants, each with its own fields, drawn by this same form), and
  // `object` (JSON as the owning module takes it). A catalog label already names its unit
  // ("Move (%)"); a param's `help` shows under its own field, in the field's grid cell, so
  // short fields share a row and stack when the form is narrow. A list of weekdays reads its
  // days back; a list of whole numbers shows its default as its placeholder.
  import Select from '$lib/ui/Select.svelte';
  import DatePicker from '$lib/ui/DatePicker.svelte';
  import TagInput from '$lib/ui/TagInput.svelte';
  import Segmented from '$lib/ui/modal/Segmented.svelte';
  import RefField from './RefField.svelte';
  import ParamForm from './ParamForm.svelte';
  import { enumOptions, formDiscriminator, formVariantOf, humanKey, intListPlaceholder, nestedErrors, parseIntList, switchFormVariant, visibleParams, weekdayKeys } from './logic.js';
  import { labelOf, trOr } from './format.js';
  import { t } from '$lib/i18n';

  // props: params, values (bindable), errors (param key -> i18n key or { key, params }), hints
  //        (param key -> a line of help from the page), disabled, datasets (the study's, for a
  //        dataset ref), idPrefix (keeps the ids of a nested form apart).
  //        A param with a `lab.paramHint.<key>` text shows it under the field.
  let { params = [], values = $bindable({}), errors = {}, hints = {}, disabled = false, datasets = [], idPrefix = 'lab-p' } = $props();

  const shown = $derived(visibleParams(params, values));
  const label = (p) => labelOf($t, p.label_key, p.label || humanKey(p.key));
  // A weekday list (1 = Monday) read back as day names under its field.
  const isWeekdays = (p) => p.type === 'int_list' && /(^|[._])weekdays$/.test(p.key);
  const dayNames = (p) => weekdayKeys(parseIntList(values[p.key], p).list).map((k) => $t(k)).join(', ');
  const placeholderOf = (p) =>
    p.type === 'int_list' ? intListPlaceholder(p) ?? $t(isWeekdays(p) ? 'lab.param.weekdaysPh' : 'lab.param.intListPh') : p.format === 'timeframe' ? $t('lab.param.timeframePh') : p.required ? '' : $t('lab.param.default');
  const optsOf = (p) => [
    ...(p.required ? [] : [{ value: '', label: $t('lab.param.default') }]),
    ...enumOptions(p).map((o) => ({ value: o.value, label: trOr($t, o.labelKey ?? `lab.options.${o.value}`, humanKey(o.label)) }))
  ];
  const fid = (p) => `${idPrefix}-${p.key.replace(/[^a-zA-Z0-9_-]/g, '_')}`;
  // A choice whose options are sentences ("Gap from the previous close") takes the row, so no
  // option is cut.
  const longChoice = (p) => p.type === 'enum' && optsOf(p).some((o) => String(o.label).length > 22);
  const wide = (p) => p.type === 'list' || p.type === 'object' || p.type === 'form' || (p.type === 'ref' && p.ref === 'ticker') || longChoice(p);
  const hintOf = (p) => hints[p.key] || trOr($t, p.help_key, p.help || '') || trOr($t, `lab.paramHint.${p.key.replace(/\./g, '_')}`, '');
  const errText = (e) => (!e ? '' : typeof e === 'string' ? $t(e) : $t(e.key, e.params ?? {}));
  const variantLabel = (v) => trOr($t, v.label_key, v.label || humanKey(String(v.id)));
  const variantOpts = (p) => (p.variants ?? []).map((v) => ({ value: String(v.id), label: variantLabel(v) }));
  const pickVariant = (p, id) => (values[p.key] = switchFormVariant(p, values[p.key], id));
</script>

{#if shown.length}
  <div class="params">
    {#each shown as p (p.key)}
      {@const err = errText(errors[p.key])}
      {@const hint = hintOf(p)}
      <div class="cell" class:wide={wide(p)}>
      {#if p.type === 'bool'}
        <div class="fld">
          <span class="lbl" aria-hidden="true">&nbsp;</span>
          <label class="chk">
            <input type="checkbox" bind:checked={values[p.key]} {disabled} />
            <span>{label(p)}</span>
          </label>
        </div>
      {:else if p.type === 'enum'}
        <div class="fld">
          <Select label={label(p)} options={optsOf(p)} bind:value={values[p.key]} required={p.required} error={err} {disabled} float />
        </div>
      {:else if p.type === 'form'}
        {@const variant = formVariantOf(p, values[p.key])}
        <fieldset class="fld wide form">
          <legend class="lbl">{label(p)}{#if p.required}<span class="req" aria-hidden="true">*</span>{/if}</legend>
          {#if (p.variants ?? []).length <= 4}
            <Segmented options={variantOpts(p)} value={String(values[p.key]?.[formDiscriminator(p)] ?? '')} label={label(p)} {disabled} onchange={(id) => pickVariant(p, id)} />
          {:else}
            <Select options={variantOpts(p)} value={String(values[p.key]?.[formDiscriminator(p)] ?? '')} label={$t('lab.param.variant')} {disabled} float onpick={(id) => pickVariant(p, id)} />
          {/if}
          {#if err}<span id={fid(p)} class="err" role="alert">{err}</span>{/if}
          {#if variant && values[p.key]}
            {#if variant.help_key || variant.help}<p class="vhint">{trOr($t, variant.help_key, variant.help || '')}</p>{/if}
            <ParamForm params={variant.fields ?? []} bind:values={values[p.key]} errors={nestedErrors(errors, p.key)} {disabled} {datasets} idPrefix={fid(p)} />
          {/if}
        </fieldset>
      {:else if p.type === 'ref'}
        <div class="fld" class:wide={wide(p)}>
          <RefField kind={p.ref} bind:value={values[p.key]} {datasets} label={label(p)} required={p.required} error={err} {disabled} id={fid(p)} />
        </div>
      {:else if p.type === 'list' && p.ref === 'ticker'}
        <div class="fld wide">
          <RefField kind="ticker" multiple bind:value={values[p.key]} label={label(p)} required={p.required} error={err} {disabled} id={fid(p)} />
        </div>
      {:else if p.type === 'list'}
        <div class="fld wide">
          <span class="lbl">{label(p)}{#if p.required}<span class="req" aria-hidden="true">*</span>{/if}</span>
          <TagInput bind:tags={values[p.key]} listId={fid(p)} placeholder={$t('lab.param.listPh')} />
          {#if err}<span id={fid(p)} class="err" role="alert">{err}</span>{/if}
        </div>
      {:else if p.type === 'object'}
        <label class="fld wide">
          <span class="lbl">{label(p)}{#if p.required}<span class="req" aria-hidden="true">*</span>{/if}</span>
          <textarea
            class="lab-field obj"
            rows="4"
            spellcheck="false"
            bind:value={values[p.key]}
            placeholder={p.required ? '{ }' : $t('lab.param.objectPh')}
            aria-invalid={err ? 'true' : undefined}
            aria-describedby={err ? fid(p) : undefined}
            {disabled}
          ></textarea>
          {#if err}<span id={fid(p)} class="err" role="alert">{err}</span>{/if}
        </label>
      {:else if p.type === 'date'}
        <div class="fld">
          <span class="lbl">{label(p)}{#if p.required}<span class="req" aria-hidden="true">*</span>{/if}</span>
          <DatePicker bind:value={values[p.key]} ariaLabel={label(p)} placeholder={p.required ? '' : $t('lab.param.default')} {disabled} float />
          {#if err}<span id={fid(p)} class="err" role="alert">{err}</span>{/if}
        </div>
      {:else}
        <label class="fld">
          <span class="lbl">{label(p)}{#if p.required}<span class="req" aria-hidden="true">*</span>{/if}</span>
          <input
            class="lab-field"
            class:num={p.type === 'number' || p.type === 'integer' || p.type === 'int_list'}
            type={p.type === 'number' || p.type === 'integer' ? 'number' : 'text'}
            inputmode={p.type === 'int_list' ? 'numeric' : undefined}
            step={p.type === 'integer' ? '1' : 'any'}
            bind:value={values[p.key]}
            placeholder={placeholderOf(p)}
            aria-invalid={err ? 'true' : undefined}
            aria-describedby={err ? fid(p) : undefined}
            {disabled}
          />
          {#if err}<span id={fid(p)} class="err" role="alert">{err}</span>{/if}
          {#if isWeekdays(p) && dayNames(p)}<span class="days">{dayNames(p)}</span>{/if}
        </label>
      {/if}
      {#if hint}<p class="phint">{hint}</p>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  /* Fields line up by their tops: an error under one never lifts its label. */
  .params {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: var(--space-3);
    align-items: start;
  }
  .fld {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  /* One field and its line of help: a grid cell; a wide field takes the whole row. */
  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .cell.wide {
    grid-column: 1 / -1;
  }
  /* A choice of variants and its fields: one sunken block, no frame of its own. */
  .form {
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .form legend {
    float: left;
    width: 100%;
    margin-bottom: var(--space-1);
    padding: 0;
  }
  .vhint {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .req {
    margin-left: var(--space-1);
    color: var(--down);
  }
  .err {
    color: var(--down);
    font-size: var(--text-11);
  }
  .days {
    color: var(--text-secondary);
    font-size: var(--text-12);
  }
  /* A param's line of help, under its field in the same cell. */
  .phint {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  /* A JSON object as the owning module takes it (a backtest's settings, a signal's config). */
  :global(:root .lab-module) .obj {
    height: auto;
    min-height: 6rem;
    padding: var(--space-2) var(--space-3);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    line-height: 1.5;
    resize: vertical;
  }
  .chk {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: 34px;
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
</style>
