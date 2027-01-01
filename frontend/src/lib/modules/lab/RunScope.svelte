<script>
  // What every run of the study is narrowed to: a window inside its universes', and the
  // clock rules of the Backtest filters (weekdays, intraday sessions, only or never these
  // dates). A backtest takes the rules as its filters (they gate entries); every other action
  // reads only the bars they allow. Sessions do not apply to bars of one day or more.
  import Button from '$lib/ui/Button.svelte';
  import Input from '$lib/ui/Input.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import FiltersStep from '$lib/modules/backtest/steps/FiltersStep.svelte';
  import { labApi } from './api.js';
  import { scopeActive, scopeOf } from './logic.js';
  import { t } from '$lib/i18n';

  // props: study, readonly, onchanged(study)
  let { study, readonly = false, onchanged = () => {} } = $props();

  // FiltersStep edits `settings.filters`; `kind: 'dca'` hides what only an engine run has
  // (what an open position does when the window closes: the 'dca' kind has no such choice).
  let draft = $state({ from: '', until: '', settings: { kind: 'dca', filters: scopeOf(null).filters } });
  let busy = $state(false);
  let error = $state('');

  const body = $derived({ from: draft.from ?? '', until: draft.until ?? '', filters: draft.settings.filters });

  // The stored scope, when the study changes under the form.
  $effect(() => {
    const s = scopeOf(study);
    const from = s.from.slice(0, 10);
    const until = s.until.slice(0, 10);
    // Never read `draft` here: the effect would depend on what it writes and loop.
    draft = { from, until, settings: { kind: 'dca', filters: s.filters } };
  });

  async function save(scope) {
    busy = true;
    try {
      onchanged(await labApi.saveStudy(study.id, { run_scope: scope }));
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<section class="lab-card scope">
  <header>
    <h2>{$t('lab.scope.title')}</h2>
    {#if !readonly}
      <Button size="sm" disabled={busy || !scopeActive(scopeOf(study))} onclick={() => save({})}>{$t('lab.scope.clear')}</Button>
      <Button size="sm" variant="primary" loading={busy} onclick={() => save(body)}>{$t('common.save')}</Button>
    {/if}
  </header>
  <p class="lab-muted">{$t('lab.scope.hint')}</p>
  <fieldset disabled={readonly}>
    <div class="dates">
      <Input type="date" label={$t('lab.scope.from')} bind:value={draft.from} />
      <Input type="date" label={$t('lab.scope.until')} bind:value={draft.until} />
    </div>
    <FiltersStep bind:settings={draft.settings} />
  </fieldset>
  <ErrorText {error} />
</section>

<style>
  .scope {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    border: none;
    min-width: 0;
  }
  .dates {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 220px));
    gap: var(--space-3);
  }
</style>
