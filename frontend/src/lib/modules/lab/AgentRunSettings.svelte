<script>
  // The study's agent settings. Every field is optional: left empty, the server applies its
  // default (shown as the placeholder) or what the Agent module is set to. The model of each
  // role is picked with the Agent module's own picker, over the providers configured there;
  // nothing is chosen for the user. A run copies these at its start; a resume reads them again.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Input from '$lib/ui/Input.svelte';
  import Select from '$lib/ui/Select.svelte';
  import MultiSelect from '$lib/ui/MultiSelect.svelte';
  import Segmented from '$lib/ui/modal/Segmented.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import ModelPicker from '$lib/modules/agent/ModelPicker.svelte';
  import { agentApi } from '$lib/modules/agent/api.js';
  import { labApi } from './api.js';
  import {
    AGENT_DEFAULTS,
    ENVELOPES,
    REASONING_LEVELS,
    compactPlaceholder,
    effectiveModel,
    formToSettings,
    settingsToForm
  } from './logic.js';
  import { fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), study, readonly, onsaved(settings)
  let { open = $bindable(false), study, readonly = false, onsaved = () => {} } = $props();

  let loading = $state(false);
  let busy = $state(false);
  let error = $state('');
  let base = $state({});
  let effective = $state(null);
  let form = $state(settingsToForm({}));
  let errors = $state({});
  let providers = $state([]);
  let personas = $state([]);
  let tokens = $state([]);
  let servers = $state([]);
  let picking = $state(null); // 'main' | 'subagent' while the model picker is shown

  const none = (p) => p.catch(() => []);

  async function load() {
    loading = true;
    error = '';
    errors = {};
    picking = null;
    try {
      const [r, prov, pers, tok, srv] = await Promise.all([
        labApi.agentSettings(study.id),
        none(agentApi.listProviders()),
        none(agentApi.listAgents()),
        none(agentApi.listMcpTokens()),
        none(agentApi.listMcpServers())
      ]);
      // Either `{ settings, effective }` or the settings object with `effective` beside its keys.
      const { effective: eff = null, ...rest } = r ?? {};
      base = rest.settings && typeof rest.settings === 'object' ? rest.settings : rest;
      effective = eff;
      form = settingsToForm(base);
      providers = prov ?? [];
      personas = pers ?? [];
      tokens = tok ?? [];
      servers = srv ?? [];
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (open) load();
  });

  // What the saved settings do now with a write outside the study, as the server says.
  const outsideNow = $derived(['ask', 'creations_pass_deletes_ask'].includes(effective?.outside_writes) ? effective.outside_writes : null);
  // Left empty, the persona the server applies is named (the Agent module's default one).
  const effPersona = $derived(effective?.persona_name ?? effective?.persona?.name ?? effective?.persona_label ?? '');
  const personaOpts = $derived([
    { value: '', label: effPersona ? $t('lab.agentSettings.personaDefaultOf', { name: effPersona }) : $t('lab.agentSettings.personaDefault') },
    ...personas.map((p) => ({ value: p.agent.id, label: p.agent.name }))
  ]);
  const tokenOpts = $derived(tokens.map((tk) => ({ value: tk.id, label: tk.name })));
  const envelopeOpts = $derived(ENVELOPES.map((e) => ({ value: e, label: $t(`lab.agentSettings.envelope.${e}`) })));
  const serverOpts = $derived(servers.map((s) => ({ value: s.id, label: s.name })));
  const reasoningOpts = $derived([
    { value: '', label: $t('lab.agentSettings.providerDefault') },
    ...REASONING_LEVELS.map((r) => ({ value: r, label: $t(`lab.agentSettings.reasoning.${r}`) }))
  ]);

  const providerLabel = (id) => providers.find((p) => p.id === id)?.label ?? '';
  function roleText(role) {
    const r = form[role];
    if (r) return [providerLabel(r.provider_id), r.model].filter(Boolean).join(' · ') || $t('lab.agentSettings.inherit');
    const eff = effectiveModel(effective, role);
    return eff ? $t('lab.agentSettings.inheritOf', { model: eff }) : $t('lab.agentSettings.inherit');
  }
  const err = (k) => (errors[k] ? $t(errors[k].key, errors[k].params ?? {}) : '');
  const ph = (n) => fmtNum(n, 0);

  function applyRole(patch) {
    form[picking] = patch.provider_id || patch.model ? { provider_id: patch.provider_id ?? null, model: patch.model ?? '' } : null;
    picking = null;
  }

  async function save() {
    const out = formToSettings(form, base);
    errors = out.errors;
    if (Object.keys(errors).length) return;
    busy = true;
    try {
      const r = await labApi.saveAgentSettings(study.id, out.settings);
      open = false;
      onsaved(r);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

{#snippet actions()}
  <Button onclick={() => (open = false)}>{$t('common.cancel')}</Button>
  <Button variant="primary" loading={busy} disabled={readonly || loading} onclick={save}>{$t('common.save')}</Button>
{/snippet}

<!-- While the model picker shows, it brings its own buttons: the modal has no footer band. -->
<Modal bind:open title={$t('lab.agentSettings.title')} size="md" onconfirm={picking ? null : save} footer={picking ? undefined : actions}>
  {#if loading}
    <Skeleton height="16rem" />
  {:else if picking}
    <ModelPicker
      {providers}
      providerId={form[picking]?.provider_id ?? null}
      model={form[picking]?.model ?? ''}
      effective={effectiveModel(effective, picking)}
      scope={$t(`lab.agentSettings.scope.${picking}`)}
      compact
      onapply={applyRole}
      oncancel={() => (picking = null)}
    />
  {:else}
    <div class="form">
      <section>
        <h3>{$t('lab.agentSettings.models')}</h3>
        {#each ['main', 'subagent'] as role (role)}
          <div class="role">
            <div class="roletext">
              <span class="lbl">{$t(`lab.agentSettings.role.${role}`)}</span>
              <span class="val">{roleText(role)}</span>
            </div>
            {#if form[role]}
              <Button size="sm" variant="ghost" disabled={readonly} onclick={() => (form[role] = null)}>{$t('lab.agentSettings.useInherit')}</Button>
            {/if}
            <Button size="sm" disabled={readonly} onclick={() => (picking = role)}>{$t('lab.agentSettings.choose')}</Button>
          </div>
        {/each}
        <Input
          label={$t('lab.agentSettings.summaryModel')}
          hint={$t('lab.agentSettings.summaryModelHint')}
          placeholder={$t('lab.agentSettings.summaryModelPh')}
          bind:value={form.summary_model}
          disabled={readonly}
        />
        <Select label={$t('lab.agentSettings.reasoningLabel')} options={reasoningOpts} bind:value={form.reasoning} disabled={readonly} float />
      </section>

      <section>
        <h3>{$t('lab.agentSettings.access')}</h3>
        <Select label={$t('lab.agentSettings.persona')} options={personaOpts} bind:value={form.persona_id} disabled={readonly} float />
        <div class="field">
          <span class="lbl">{$t('lab.agentSettings.envelopeLabel')}</span>
          <Segmented options={envelopeOpts} bind:value={form.envelope} label={$t('lab.agentSettings.envelopeLabel')} disabled={readonly} />
          <p class="lab-muted plain">{$t(`lab.agentSettings.envelope.${form.envelope}Hint`)}</p>
        </div>
        {#if form.envelope === 'token'}
          <Select
            label={$t('lab.agentSettings.token')}
            hint={$t('lab.agentSettings.tokenHint')}
            options={tokenOpts}
            bind:value={form.mcp_token_id}
            placeholder={$t('lab.agentSettings.tokenPick')}
            error={err('mcp_token_id')}
            required
            disabled={readonly}
            float
          />
        {/if}
        {#if serverOpts.length}
          <div class="field">
            <span class="lbl">{$t('lab.agentSettings.servers')}</span>
            <MultiSelect bind:value={form.mcp_server_ids} options={serverOpts} allLabel={$t('lab.agentSettings.serversNone')} width="100%" disabled={readonly} />
          </div>
        {/if}
        <label class="chk">
          <input type="checkbox" bind:checked={form.auto_mode} disabled={readonly} />
          <span>
            <span class="chkname">{$t('lab.agentSettings.autoMode')}</span>
            <span class="lab-muted">{$t('lab.agentSettings.autoModeRule')}</span>
            {#if outsideNow}<span class="lab-muted">{$t(`lab.agentSettings.outsideNow.${outsideNow}`)}</span>{/if}
          </span>
        </label>
        <label class="chk">
          <input type="checkbox" bind:checked={form.memory} disabled={readonly} />
          <span class="chkname">{$t('lab.agentSettings.memory')}</span>
        </label>
      </section>

      <section>
        <h3>{$t('lab.agentSettings.context')}</h3>
        <div class="grid">
          <Input type="number" label={$t('lab.agentSettings.contextTokens')} placeholder={ph(AGENT_DEFAULTS.context_tokens)} bind:value={form.context_tokens} error={err('context_tokens')} disabled={readonly} />
          <Input
            type="number"
            label={$t('lab.agentSettings.compactAt')}
            hint={$t('lab.agentSettings.compactAtHint', { pct: AGENT_DEFAULTS.compact_pct })}
            placeholder={ph(compactPlaceholder(form))}
            bind:value={form.compact_at}
            error={err('compact_at')}
            disabled={readonly}
          />
          <Input type="number" label={$t('lab.agentSettings.maxOutput')} placeholder={$t('lab.agentSettings.providerDefault')} bind:value={form.max_output_tokens} error={err('max_output_tokens')} disabled={readonly} />
          <Input type="number" label={$t('lab.agentSettings.toolRounds')} placeholder={ph(AGENT_DEFAULTS.max_tool_rounds)} bind:value={form.max_tool_rounds} error={err('max_tool_rounds')} disabled={readonly} />
          <Input
            type="number"
            label={$t('lab.agentSettings.offload')}
            hint={$t('lab.agentSettings.offloadHint')}
            placeholder={ph(AGENT_DEFAULTS.offload_chars)}
            bind:value={form.offload_chars}
            error={err('offload_chars')}
            disabled={readonly}
          />
        </div>
        <label class="chk">
          <input type="checkbox" bind:checked={form.prompt_cache} disabled={readonly} />
          <span class="chkname">{$t('lab.agentSettings.promptCache')}</span>
        </label>
      </section>

      <details>
        <summary>{$t('lab.agentSettings.advanced')}</summary>
        <div class="grid">
          <Input type="number" label={$t('lab.agentSettings.idleTimeout')} placeholder={ph(AGENT_DEFAULTS.idle_timeout_s)} bind:value={form.idle_timeout_s} error={err('idle_timeout_s')} disabled={readonly} />
          <Input type="number" label={$t('lab.agentSettings.summaryMaxTokens')} placeholder={ph(AGENT_DEFAULTS.summary_max_tokens)} bind:value={form.summary_max_tokens} error={err('summary_max_tokens')} disabled={readonly} />
          <Input type="number" label={$t('lab.agentSettings.parallelSubagents')} placeholder={ph(AGENT_DEFAULTS.max_parallel_subagents)} bind:value={form.max_parallel_subagents} error={err('max_parallel_subagents')} disabled={readonly} />
          <Input type="number" label={$t('lab.agentSettings.subagentRounds')} placeholder={ph(AGENT_DEFAULTS.subagent_max_tool_rounds)} bind:value={form.subagent_max_tool_rounds} error={err('subagent_max_tool_rounds')} disabled={readonly} />
          <Input type="number" label={$t('lab.agentSettings.limitOutput')} placeholder={$t('lab.agentSettings.noLimit')} bind:value={form.limit_output_tokens} error={err('limit_output_tokens')} disabled={readonly} />
          <Input type="number" label={$t('lab.agentSettings.limitCost')} placeholder={$t('lab.agentSettings.noLimit')} bind:value={form.limit_cost_usd} error={err('limit_cost_usd')} disabled={readonly} step="0.01" />
        </div>
        <Input
          label={$t('lab.agentSettings.params')}
          hint={$t('lab.agentSettings.paramsHint')}
          bind:value={form.params}
          error={err('params')}
          multiline
          rows={4}
          disabled={readonly}
        />
      </details>
      <ErrorText {error} />
    </div>
  {/if}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }
  section,
  details {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h3 {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .role {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  .roletext {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    margin-right: auto;
  }
  .val {
    overflow: hidden;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .lbl {
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
  }
  .chk {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .chk > span {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .chkname {
    color: var(--text-primary);
  }
  .plain {
    margin: 0;
    line-height: 1.5;
  }
  summary {
    color: var(--text-link);
    font-size: var(--text-13);
    cursor: pointer;
  }
  details[open] summary {
    margin-bottom: var(--space-1);
  }
  @media (max-width: 600px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
