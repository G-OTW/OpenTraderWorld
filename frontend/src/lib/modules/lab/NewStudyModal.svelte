<script>
  // "New study": start from a template (test an idea, discover an asset, find assets alike,
  // fundamental research, scan a set of assets) or from a blank study. A template asks for what
  // it needs (one asset, a universe, a company ticker), then the study opens on its Actions
  // tab with the suggested actions pinned and the agent goal written in the Agent tab, ready
  // to edit; nothing runs by itself.
  import { goto } from '$app/navigation';
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Select from '$lib/ui/Select.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Segmented from '$lib/ui/modal/Segmented.svelte';
  import DatasetChecklist from '$lib/modules/quant/DatasetChecklist.svelte';
  import { quantApi } from '$lib/modules/quant/api.js';
  import RefField from './RefField.svelte';
  import { labApi } from './api.js';
  import { setStudyStart } from './start.js';
  import { labelOf } from './format.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), folderId (the folder the list is in), onblank() (open the blank
  //        study form instead)
  let { open = $bindable(false), folderId = null, onblank = () => {} } = $props();

  const ICONS = { idea: 'lightbulb', profile: 'candlestick', similar: 'git-compare', fundamentals: 'book-open', scan: 'target' };
  const MAX_PICK = 500;

  let templates = $state(null); // null while loading
  let universes = $state([]);
  let catalog = $state(null); // Hist Data datasets, read when a template needs one
  let tpl = $state(null); // the template picked
  let title = $state('');
  let question = $state('');
  let source = $state('dataset'); // 'dataset' | 'universe'
  let picked = $state([]);
  let universeId = $state('');
  let ticker = $state('');
  let busy = $state(false);
  let error = $state('');

  $effect(() => {
    if (!open) return;
    tpl = null;
    error = '';
    labApi
      .templates()
      .then((list) => (templates = Array.isArray(list) ? list : []))
      .catch(() => (templates = []));
  });

  async function choose(x) {
    tpl = x;
    title = labelOf($t, x.title_key, x.id);
    question = labelOf($t, x.question_key, '');
    source = x.needs === 'universe' ? 'universe' : 'dataset';
    picked = [];
    universeId = '';
    ticker = '';
    error = '';
    if (x.needs === 'one' || x.needs === 'universe') {
      try {
        const [u, d] = await Promise.all([labApi.universes(), catalog ?? quantApi.datasets()]);
        universes = u;
        catalog = d;
      } catch (e) {
        error = e.message;
        catalog ??= [];
      }
    }
  }

  const universeOpts = $derived(
    universes.filter((u) => (tpl?.needs === 'one' ? (u.items?.length ?? 0) === 1 : (u.items?.length ?? 0) > 0)).map((u) => ({ value: String(u.id), label: `${u.name} (${u.items?.length ?? 0})` }))
  );
  const ready = $derived.by(() => {
    if (!tpl || !title.trim()) return false;
    if (tpl.needs === 'ticker') return !!ticker;
    if (tpl.needs === 'one' || tpl.needs === 'universe') return source === 'universe' ? !!universeId : picked.length > 0;
    return true;
  });

  /** The universe the study runs on: the one picked, an existing one holding exactly the picked
   *  dataset, or a new one named after the asset (one) or the study (several). */
  async function universeFor() {
    if (tpl.needs !== 'one' && tpl.needs !== 'universe') return null;
    if (source === 'universe') return universes.find((u) => String(u.id) === universeId)?.id ?? null;
    if (picked.length === 1) {
      const same = universes.find((u) => u.items?.length === 1 && u.items[0].dataset_id === picked[0]);
      if (same) return same.id;
    }
    const d = catalog.find((x) => x.id === picked[0]);
    const name = picked.length === 1 && d ? `${d.ticker} ${d.timeframe}` : title.trim();
    return (await labApi.createUniverse({ name, description: '', dataset_ids: picked })).id;
  }

  async function create() {
    if (!ready || busy) return;
    busy = true;
    try {
      const uid = await universeFor();
      const study = await labApi.createStudy({
        title: title.trim(),
        question: question.trim(),
        folder_id: folderId,
        tags: tpl.tags ?? [],
        template_id: tpl.id
      });
      if (uid) await labApi.saveStudy(study.id, { universe_ids: [uid] });
      setStudyStart(study.id, {
        goal: labelOf($t, tpl.agent_goal_key, ''),
        prefill: ticker ? { ticker, tickers: [ticker] } : {}
      });
      open = false;
      goto(`/lab/study/${study.id}?tab=actions`);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<Modal bind:open title={tpl ? labelOf($t, tpl.title_key, tpl.id) : $t('lab.study.new')} size="lg" onconfirm={tpl ? create : null}>
  {#if !tpl}
    <p class="intro">{$t('lab.template.intro')}</p>
    {#if templates === null}
      <Skeleton height="12rem" />
    {:else}
      <div class="cards">
        {#each templates as x (x.id)}
          <button type="button" class="card" onclick={() => choose(x)}>
            <span class="ico"><Icon name={ICONS[x.id] ?? 'flask'} size={16} /></span>
            <span class="txt">
              <span class="name">{labelOf($t, x.title_key, x.id)}</span>
              <span class="desc">{labelOf($t, x.desc_key, '')}</span>
            </span>
          </button>
        {/each}
        <button
          type="button"
          class="card blank"
          onclick={() => {
            open = false;
            onblank();
          }}
        >
          <span class="ico"><Icon name="plus" size={16} /></span>
          <span class="txt">
            <span class="name">{$t('lab.template.blank')}</span>
            <span class="desc">{$t('lab.template.blankDesc')}</span>
          </span>
        </button>
      </div>
    {/if}
  {:else}
    <div class="form">
      <p class="intro">{labelOf($t, tpl.desc_key, '')}</p>
      <Input label={$t('lab.study.title')} bind:value={title} required />
      <Input label={$t('lab.study.question')} bind:value={question} multiline rows={2} />

      {#if tpl.needs === 'one' || tpl.needs === 'universe'}
        <div class="need">
          <span class="lbl">{tpl.needs === 'one' ? $t('lab.template.needOne') : $t('lab.template.needUniverse')}</span>
          <Segmented
            options={[
              { value: 'dataset', label: tpl.needs === 'one' ? $t('lab.template.pickAsset') : $t('lab.template.pickAssets') },
              { value: 'universe', label: $t('lab.template.pickUniverse'), disabled: !universeOpts.length }
            ]}
            bind:value={source}
          />
          {#if source === 'universe'}
            <Select options={universeOpts} bind:value={universeId} placeholder={$t('lab.universe.pick')} float />
          {:else if catalog === null}
            <Skeleton height="8rem" />
          {:else if !catalog.length}
            <p class="lab-muted">{$t('lab.template.noDatasets')}</p>
          {:else}
            <DatasetChecklist datasets={catalog} bind:value={picked} max={tpl.needs === 'one' ? 1 : MAX_PICK} />
          {/if}
        </div>
      {:else if tpl.needs === 'ticker'}
        <div class="need">
          <RefField kind="ticker" bind:value={ticker} label={$t('lab.template.needTicker')} required />
        </div>
      {/if}
      <p class="lab-muted">{$t('lab.template.after')}</p>
    </div>
  {/if}
  <ErrorText {error} />
  {#snippet footer()}
    {#if tpl}
      <Button onclick={() => (tpl = null)}>{$t('lab.template.back')}</Button>
      <Button variant="primary" icon="play" loading={busy} disabled={!ready} onclick={create}>{$t('lab.template.create')}</Button>
    {:else}
      <Button onclick={() => (open = false)}>{$t('common.cancel')}</Button>
    {/if}
  {/snippet}
</Modal>

<style>
  .intro {
    margin: 0 0 var(--space-3);
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: var(--space-2);
  }
  .card {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
    color: var(--text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .card:hover {
    background: var(--bg-selected);
  }
  .card:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .card.blank {
    background: none;
    box-shadow: inset 0 0 0 1px var(--border-subtle);
  }
  .ico {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-sm);
    background: var(--bg-selected);
    color: var(--text-link);
  }
  .txt {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .name {
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  .desc {
    color: var(--text-secondary);
    font-size: var(--text-12);
  }
  .form,
  .need {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .need {
    gap: var(--space-2);
  }
  .form p {
    margin: 0;
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
</style>
