<script>
  // A `ref` param: an object of another module picked from that module's own list (a backtest
  // strategy, a scanner signal, a Lab universe, a fundamentals series, a study dataset), or a
  // company ticker through the Fundamentals symbol picker. With `multiple` the picks add to a
  // list (a list param of tickers). A list the module cannot give (not installed, refused,
  // empty) leaves a plain field where the id is typed.
  import Select from '$lib/ui/Select.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import SymbolPicker from '$lib/modules/fundamentals/SymbolPicker.svelte';
  import { refOptions, searchTickers, storedTickers } from './api.js';
  import { t } from '$lib/i18n';

  // props: kind ('strategy'|'signal'|'universe'|'series'|'dataset'|'ticker'), value (bindable:
  //        a string, or a list with `multiple`), multiple, datasets (the study's), label,
  //        required, error, disabled, id (for the error text)
  let {
    kind,
    value = $bindable(''),
    multiple = false,
    datasets = [],
    label = '',
    required = false,
    error = '',
    disabled = false,
    id = ''
  } = $props();

  let options = $state(null); // null while loading
  let stored = $state([]);

  $effect(() => {
    const k = kind;
    options = null;
    if (k === 'ticker') {
      storedTickers()
        .then((list) => (stored = list ?? []))
        .catch(() => (stored = []));
      options = [];
      return;
    }
    refOptions(k, datasets)
      .then((list) => {
        if (k === kind) options = list;
      })
      .catch(() => {
        if (k === kind) options = [];
      });
  });

  const opts = $derived([
    // An optional pick says it plainly: none of them.
    ...(required ? [] : [{ value: '', label: $t('lab.param.none') }]),
    ...(options ?? []).map((o) => ({ value: String(o.value), label: o.hint ? `${o.label} (${o.hint})` : o.label }))
  ]);
  const picked = $derived(multiple ? (Array.isArray(value) ? value : []) : value ? [value] : []);

  function pick(ticker) {
    if (multiple) value = picked.includes(ticker) ? picked : [...picked, ticker];
    else value = ticker;
  }
  const drop = (x) => (value = multiple ? picked.filter((v) => v !== x) : '');
</script>

{#if kind === 'ticker'}
  <div class="tk">
    <span class="lbl">{label}{#if required}<span class="req" aria-hidden="true">*</span>{/if}</span>
    {#if picked.length}
      <div class="chips">
        {#each picked as x (x)}
          <span class="qt-pick">{x}{#if !disabled}<button type="button" aria-label="{$t('common.remove')} {x}" onclick={() => drop(x)}><Icon name="x" size={11} /></button>{/if}</span>
        {/each}
      </div>
    {/if}
    {#if !disabled}
      <SymbolPicker items={stored} value={multiple ? '' : value} placeholder={$t('lab.param.tickerPh')} lookup={searchTickers} onpick={pick} />
    {/if}
    {#if error}<span {id} class="err" role="alert">{error}</span>{/if}
  </div>
{:else if options === null}
  <div class="fld">
    <span class="lbl">{label}</span>
    <span class="lab-field wait lab-muted">{$t('lab.param.loading')}</span>
  </div>
{:else if options.length}
  <div class="fld">
    <Select {label} options={opts} bind:value {required} {error} {disabled} float />
  </div>
{:else}
  <label class="fld">
    <span class="lbl">{label}{#if required}<span class="req" aria-hidden="true">*</span>{/if}</span>
    <input
      class="lab-field"
      type="text"
      bind:value
      placeholder={$t('lab.param.refNone')}
      aria-invalid={error ? 'true' : undefined}
      aria-describedby={error ? id : undefined}
      {disabled}
    />
    {#if error}<span {id} class="err" role="alert">{error}</span>{/if}
  </label>
{/if}

<style>
  .fld,
  .tk {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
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
  .wait {
    display: flex;
    align-items: center;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
</style>
