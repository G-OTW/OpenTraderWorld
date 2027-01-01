<script>
  // Chart AI shortcuts editor: the list, or one shortcut being written in its place. A
  // shortcut is a prompt, a strict output format, the style its drawings wear and the model
  // that answers. Global: every workspace and pane offers the same list.
  import { onMount } from 'svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import SegPick from './SegPick.svelte';
  import { t } from '$lib/i18n';
  import { chartColors } from '$lib/theme/chart.svelte.js';
  import { agentApi } from '$lib/modules/agent/api.js';
  import { histvizApi } from './api.js';
  import { AI_DRAW_TOOLS, blankShortcut, shortcutBody } from './ai.js';
  import { drawTool } from './drawings.js';

  let {
    open = $bindable(false),
    shortcuts = [],
    /** (list): the whole list after a save or a delete. */
    onchange
  } = $props();

  let draft = $state(null);
  let saving = $state(false);
  let error = $state('');
  let providers = $state([]);
  let skills = $state([]);
  let models = $state([]);
  let modelsErr = $state('');

  const CUSTOM = '__custom';
  const modelListId = `ai-models-${Math.random().toString(36).slice(2, 8)}`;

  const kindOptions = $derived([
    { value: 'levels', label: $t('histviz.ai.kind.levels') },
    { value: 'points', label: $t('histviz.ai.kind.points') },
    { value: 'ohlc', label: $t('histviz.ai.kind.ohlc') },
    { value: 'drawings', label: $t('histviz.ai.kind.drawings') }
  ]);
  const levelToolOptions = $derived([
    { value: 'hline', label: $t('histviz.draw.hline') },
    { value: 'hray', label: $t('histviz.draw.hray') }
  ]);
  const widthOptions = [1, 2, 3].map((w) => ({ value: w, label: String(w) }));
  // The drawing style bar's presets: '' follows the chart (its accent, or the candle colours
  // for a forecast).
  const swatches = $derived.by(() => {
    const c = chartColors();
    return [...new Set([c.accent, c.green, c.red, c.amber, c.text].filter(Boolean))];
  });
  const enabledProviders = $derived(providers.filter((p) => p.enabled !== false));

  onMount(async () => {
    const [p, s] = await Promise.allSettled([agentApi.listProviders(), agentApi.listSkills()]);
    if (p.status === 'fulfilled') providers = p.value ?? [];
    if (s.status === 'fulfilled') skills = (s.value?.skills ?? []).map((r) => r.skill).filter((x) => x?.enabled !== false);
  });

  async function loadModels(id) {
    models = [];
    modelsErr = '';
    if (!id) return;
    try {
      models = (await agentApi.listProviderModels(id)) ?? [];
    } catch (e) {
      modelsErr = e.message;
    }
  }

  function edit(sc) {
    const b = blankShortcut();
    const src = sc ? JSON.parse(JSON.stringify(sc)) : b;
    draft = {
      ...b,
      ...src,
      style: { ...b.style, ...(src.style ?? {}) },
      params: { ...(src.params ?? {}) },
      skillPick: src.skill_id ? src.skill_id : src.skill_text ? CUSTOM : '',
      maxTokens: src.params?.max_tokens ?? '',
      reasoning: src.params?.reasoning_level ?? ''
    };
    if (!Array.isArray(draft.style.tools)) draft.style.tools = [...b.style.tools];
    error = '';
    loadModels(draft.provider_id);
  }

  function pickProvider(id) {
    draft.provider_id = id || null;
    draft.model = providers.find((p) => p.id === id)?.default_model ?? '';
    loadModels(id);
  }

  function toggleTool(id) {
    const on = draft.style.tools.includes(id);
    draft.style.tools = on ? draft.style.tools.filter((x) => x !== id) : [...draft.style.tools, id];
  }

  const draftOk = $derived(
    !!draft &&
      String(draft.name).trim() !== '' &&
      String(draft.prompt).trim() !== '' &&
      Number(draft.bars) >= 10 &&
      Number(draft.bars) <= 5000 &&
      (draft.output_kind !== 'drawings' || draft.style.tools.length > 0)
  );

  async function save() {
    if (!draftOk || saving) return;
    const d = draft;
    const body = shortcutBody({
      ...d,
      skill_id: d.skillPick && d.skillPick !== CUSTOM ? d.skillPick : null,
      skill_text: d.skillPick === CUSTOM ? d.skill_text : '',
      params: { ...d.params, max_tokens: d.maxTokens, reasoning_level: d.reasoning || null }
    });
    saving = true;
    error = '';
    try {
      const saved = d.id ? await histvizApi.updateAiShortcut(d.id, body) : await histvizApi.createAiShortcut(body);
      const list = d.id ? shortcuts.map((x) => (x.id === saved.id ? saved : x)) : [...shortcuts, saved];
      onchange?.(list);
      draft = null;
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }

  async function remove(id) {
    if (saving) return;
    saving = true;
    error = '';
    try {
      await histvizApi.deleteAiShortcut(id);
      onchange?.(shortcuts.filter((x) => x.id !== id));
      if (draft?.id === id) draft = null;
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }
</script>

<Modal bind:open title={$t('histviz.ai.title')} size="md">
  <div class="am">
    {#if draft}
      <div class="ehead">
        <button type="button" class="back" onclick={() => (draft = null)}><Icon name="chevron-left" size={14} />{$t('histviz.ai.list')}</button>
        <span class="etitle">{draft.id ? draft.name || $t('histviz.ai.edit') : $t('histviz.ai.new')}</span>
      </div>

      <div class="form">
        <label class="row">
          <span class="lab">{$t('histviz.ai.name')}</span>
          <span class="ctl"><input type="text" bind:value={draft.name} maxlength="60" /></span>
        </label>
        <label class="row top">
          <span class="lab">{$t('histviz.ai.prompt')}</span>
          <span class="ctl wide"><textarea rows="5" bind:value={draft.prompt} placeholder={$t('histviz.ai.promptPlaceholder')}></textarea></span>
        </label>
        <div class="row">
          <span class="lab">{$t('histviz.ai.format')}</span>
          <div class="ctl wide"><SegPick bind:value={draft.output_kind} options={kindOptions} ariaLabel={$t('histviz.ai.format')} /></div>
        </div>

        <div class="row">
          <span class="lab">{$t('histviz.ai.color')}</span>
          <div class="ctl inline">
            <button
              type="button"
              class="swatch auto"
              class:on={!draft.style.color}
              title={$t('histviz.ai.colorAuto')}
              aria-label={$t('histviz.ai.colorAuto')}
              onclick={() => (draft.style.color = '')}
            ></button>
            {#each swatches as c (c)}
              <button
                type="button"
                class="swatch"
                class:on={draft.style.color === c}
                style:background={c}
                aria-label={$t('histviz.draw.color')}
                onclick={() => (draft.style.color = c)}
              ></button>
            {/each}
            <label class="pick" title={$t('histviz.draw.color')}>
              <Icon name="droplet" size={12} />
              <input type="color" value={draft.style.color || swatches[0]} oninput={(e) => (draft.style.color = e.currentTarget.value)} />
            </label>
          </div>
        </div>
        {#if draft.output_kind === 'levels' || draft.output_kind === 'drawings'}
          <div class="row">
            <span class="lab">{$t('histviz.draw.width')}</span>
            <div class="ctl"><SegPick bind:value={draft.style.width} options={widthOptions} ariaLabel={$t('histviz.draw.width')} /></div>
          </div>
        {/if}
        {#if draft.output_kind === 'points'}
          <label class="row">
            <span class="lab">{$t('histviz.ai.size')}</span>
            <span class="ctl"><input class="num" type="number" min="2" max="24" step="1" bind:value={draft.style.size} /></span>
          </label>
        {/if}
        {#if draft.output_kind === 'levels'}
          <div class="row">
            <span class="lab">{$t('histviz.ai.levelTool')}</span>
            <div class="ctl"><SegPick bind:value={draft.style.tool} options={levelToolOptions} ariaLabel={$t('histviz.ai.levelTool')} /></div>
          </div>
        {/if}
        {#if draft.output_kind === 'drawings'}
          <div class="row top">
            <span class="lab">{$t('histviz.ai.tools')}</span>
            <div class="ctl inline tools">
              {#each AI_DRAW_TOOLS as id (id)}
                <label class="chk">
                  <input type="checkbox" checked={draft.style.tools.includes(id)} onchange={() => toggleTool(id)} />
                  <span>{$t(drawTool(id).labelKey)}</span>
                </label>
              {/each}
            </div>
          </div>
        {/if}

        <div class="row">
          <span class="lab">{$t('histviz.ai.bars')}</span>
          <div class="ctl inline">
            <input class="num" type="number" min="10" max="5000" step="1" bind:value={draft.bars} aria-label={$t('histviz.ai.bars')} />
            <span class="warn" title={$t('histviz.ai.barsHint')} aria-label={$t('histviz.ai.barsHint')} role="img">
              <Icon name="alert-triangle" size={14} />
            </span>
          </div>
        </div>
        <div class="row">
          <span class="lab">{$t('histviz.ai.indicators')}</span>
          <div class="ctl inline">
            <button
              type="button"
              class="sw"
              role="switch"
              aria-checked={draft.include_indicators}
              aria-label={$t('histviz.ai.indicators')}
              onclick={() => (draft.include_indicators = !draft.include_indicators)}
            ></button>
          </div>
        </div>

        <label class="row">
          <span class="lab">{$t('histviz.ai.provider')}</span>
          <span class="ctl">
            <select value={draft.provider_id ?? ''} onchange={(e) => pickProvider(e.currentTarget.value)}>
              <option value="">{$t('histviz.ai.providerDefault')}</option>
              {#each enabledProviders as p (p.id)}
                <option value={p.id}>{p.label || p.kind}</option>
              {/each}
            </select>
          </span>
        </label>
        {#if draft.provider_id}
          <label class="row">
            <span class="lab">{$t('histviz.ai.model')}</span>
            <span class="ctl">
              <input type="text" list={modelListId} bind:value={draft.model} placeholder={$t('histviz.ai.modelPlaceholder')} />
              <datalist id={modelListId}>
                {#each models as m (m)}<option value={m}></option>{/each}
              </datalist>
              {#if modelsErr}<span class="note err">{modelsErr}</span>{/if}
            </span>
          </label>
        {/if}

        <label class="row">
          <span class="lab">{$t('histviz.ai.skill')}</span>
          <span class="ctl">
            <select bind:value={draft.skillPick}>
              <option value="">{$t('histviz.ai.skillNone')}</option>
              {#each skills as s (s.id)}
                <option value={s.id}>{s.name}</option>
              {/each}
              <option value={CUSTOM}>{$t('histviz.ai.skillCustom')}</option>
            </select>
          </span>
        </label>
        {#if draft.skillPick === CUSTOM}
          <label class="row top">
            <span class="lab"></span>
            <span class="ctl wide"><textarea rows="4" bind:value={draft.skill_text} aria-label={$t('histviz.ai.skillCustom')}></textarea></span>
          </label>
        {/if}

        <label class="row">
          <span class="lab">{$t('histviz.ai.reasoning')}</span>
          <span class="ctl">
            <select bind:value={draft.reasoning}>
              <option value="">{$t('histviz.ai.reasoningDefault')}</option>
              <option value="none">{$t('histviz.ai.reasoningNone')}</option>
              <option value="low">{$t('histviz.ai.reasoningLow')}</option>
              <option value="medium">{$t('histviz.ai.reasoningMedium')}</option>
              <option value="high">{$t('histviz.ai.reasoningHigh')}</option>
            </select>
          </span>
        </label>

        <label class="row">
          <span class="lab">{$t('histviz.ai.maxTokens')}</span>
          <span class="ctl"><input class="num" type="number" min="1" step="1" bind:value={draft.maxTokens} placeholder={$t('histviz.ai.auto')} /></span>
        </label>

        {#if error}<p class="err" role="alert">{error}</p>{/if}
      </div>

      <div class="foot modal-actions">
        {#if draft.id}
          <span class="foot-start"><Button variant="ghost" icon="trash" disabled={saving} onclick={() => remove(draft.id)}>{$t('common.delete')}</Button></span>
        {/if}
        <Button variant="ghost" onclick={() => (draft = null)}>{$t('common.cancel')}</Button>
        <Button variant="primary" onclick={save} disabled={!draftOk} loading={saving}>{$t('common.save')}</Button>
      </div>
    {:else}
      <div class="bar">
        <p class="hint">{$t('histviz.ai.intro')}</p>
        <Button variant="primary" size="sm" icon="plus" onclick={() => edit(null)}>{$t('histviz.ai.new')}</Button>
      </div>
      {#if error}<p class="err" role="alert">{error}</p>{/if}
      {#if shortcuts.length}
        <ul class="list">
          {#each shortcuts as sc (sc.id)}
            <li>
              <button type="button" class="main" onclick={() => edit(sc)}>
                <span class="name" title={sc.name}>{sc.name}</span>
                <span class="chips">
                  <span class="chip">{$t(`histviz.ai.kind.${sc.output_kind}`)}</span>
                  <span class="chip">{$t('histviz.ai.barsN', { n: sc.bars })}</span>
                  {#if sc.model}<span class="chip">{sc.model}</span>{/if}
                </span>
              </button>
              <span class="acts">
                <button type="button" class="ibtn" aria-label={$t('common.edit')} title={$t('common.edit')} onclick={() => edit(sc)}><Icon name="pencil" size={13} /></button>
                <button type="button" class="ibtn danger" aria-label={$t('common.delete')} title={$t('common.delete')} disabled={saving} onclick={() => remove(sc.id)}><Icon name="trash" size={13} /></button>
              </span>
            </li>
          {/each}
        </ul>
      {:else}
        <div class="empty">
          <Icon name="sparkles" size={22} />
          <span>{$t('histviz.ai.none')}</span>
        </div>
      {/if}
    {/if}
  </div>
</Modal>

<style>
  .am {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .hint {
    margin: 0;
    line-height: 1.45;
  }
  .bar {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
  }
  .bar > :global(.btn) {
    flex: none;
  }
  .list {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow: hidden;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 56px;
    padding: var(--space-2) var(--space-3);
  }
  .main {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    flex: 1;
    min-width: 0;
    padding: 0;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .chip {
    white-space: nowrap;
  }
  .acts {
    display: inline-flex;
    gap: 2px;
  }
  .ibtn {
    display: inline-grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: var(--radius);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }
  .ibtn.danger:hover {
    color: var(--red);
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-8) var(--space-4);
  }
  .ehead {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-bottom: var(--space-3);
  }
  .back {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0;
    border: 0;
    background: transparent;
    cursor: pointer;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .row {
    display: grid;
    grid-template-columns: 150px minmax(0, 1fr);
    align-items: center;
    gap: var(--space-3);
  }
  .row.top {
    align-items: start;
  }
  .ctl {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
    max-width: 320px;
  }
  .ctl.wide {
    max-width: none;
  }
  .ctl.inline {
    flex-direction: row;
    align-items: center;
    flex-wrap: wrap;
    max-width: none;
  }
  textarea {
    width: 100%;
    resize: vertical;
  }
  .num {
    width: 96px;
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  .warn {
    display: inline-flex;
    color: var(--amber);
    cursor: help;
  }
  .tools {
    gap: var(--space-2) var(--space-4);
  }
  .chk {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    cursor: pointer;
  }
  .swatch {
    width: 20px;
    height: 20px;
    padding: 0;
    border: none;
    border-radius: 50%;
    cursor: pointer;
    transition: transform 0.1s ease;
  }
  .swatch.auto {
    background: linear-gradient(135deg, var(--green) 50%, var(--red) 50%);
  }
  .swatch.on {
    box-shadow: 0 0 0 2px var(--surface), 0 0 0 3px var(--text);
  }
  .swatch:hover,
  .swatch:focus-visible {
    outline: none;
    transform: scale(1.03);
  }
  .pick {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-sm);
    color: var(--muted);
    cursor: pointer;
  }
  .pick input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
    cursor: pointer;
  }
  .sw {
    position: relative;
    width: 30px;
    height: 17px;
    flex: none;
    padding: 0;
    border: none;
    border-radius: var(--radius-pill);
    background: var(--surface-2);
    cursor: pointer;
  }
  .sw::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--muted);
    transition: transform 0.15s;
  }
  .sw[aria-checked='true'] {
    background: var(--accent);
  }
  .sw[aria-checked='true']::after {
    transform: translateX(13px);
    background: var(--surface);
  }
  .note {
    font-size: var(--text-11);
  }
  .err {
    margin: 0;
    color: var(--red);
    font-size: var(--text-12);
    line-height: 1.4;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    padding-top: var(--space-3);
  }
  .foot-start {
    margin-right: auto;
  }
  @media (prefers-reduced-motion: reduce) {
    .swatch {
      transition: none;
    }
    .swatch:hover,
    .swatch:focus-visible {
      transform: none;
    }
  }

  /* ───────── Design V2: no inner frames, hairline sections ───────── */
  :global(:root) .hint,
  :global(:root) .note:not(.err) {
    color: var(--text-muted);
  }
  :global(:root) .hint {
    font-size: var(--text-13);
  }
  :global(:root) .name {
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .list {
    border-radius: var(--radius-lg);
    box-shadow: inset 0 0 0 1px var(--border-subtle);
  }
  :global(:root) .list li + li {
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  :global(:root) .list li:hover {
    background: var(--bg-subtle);
  }
  :global(:root) .chip {
    padding: 0 6px;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    line-height: 20px;
  }
  :global(:root) .ibtn:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .empty {
    border-radius: var(--radius-lg);
    background: var(--bg-sunken);
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  :global(:root) .ehead {
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .back {
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  :global(:root) .etitle {
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  :global(:root) .row {
    min-height: 40px;
  }
  :global(:root) .lab {
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .chk {
    color: var(--text-secondary);
    font-size: var(--text-13);
  }
  :global(:root) .warn {
    color: var(--warn);
  }
  :global(:root) .sw {
    background: var(--bg-sunken);
  }
  :global(:root) .sw[aria-checked='true'] {
    background: var(--primary);
  }
  :global(:root) .pick:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .foot {
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }

  @media (max-width: 640px) {
    .row {
      grid-template-columns: 1fr;
      gap: var(--space-1);
    }
    .bar {
      flex-direction: column;
    }
  }
</style>
