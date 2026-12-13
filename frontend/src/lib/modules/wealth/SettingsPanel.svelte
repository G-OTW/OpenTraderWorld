<script>
  // MyWealth settings: the weekly notice of aged valuations (through the channel broker) and
  // the CPI series the Real curve is deflated with.
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import ChannelButton from '$lib/notifications/ChannelButton.svelte';
  import { wealthApi } from './api.js';
  import { t } from '$lib/i18n';

  let { settings = $bindable() } = $props();

  let channels = $state([]);
  let series = $state([]);
  let error = $state('');
  let saved = $state(false);
  let form = $state({ stale_notify: 'off', stale_channels: [], cpi_series_id: '' });

  $effect(() => {
    form = {
      stale_notify: settings?.stale_notify ?? 'off',
      stale_channels: [...(settings?.stale_channels ?? [])],
      cpi_series_id: settings?.cpi_series_id ?? ''
    };
  });

  $effect(() => {
    loadChannels();
    wealthApi.real().then((r) => (series = r.series)).catch(() => (series = []));
  });

  async function loadChannels() {
    try {
      channels = await wealthApi.channels();
    } catch (e) {
      error = e.message;
    }
  }

  function toggleChannel(id) {
    const s = new Set(form.stale_channels);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    form.stale_channels = [...s];
  }

  async function save() {
    error = '';
    saved = false;
    try {
      settings = await wealthApi.savePreferences({
        goal_value: settings.goal_value ?? null,
        goal_date: settings.goal_date ?? null,
        monthly_expenses: settings.monthly_expenses ?? null,
        stale_notify: form.stale_notify,
        stale_channels: form.stale_channels,
        cpi_series_id: form.cpi_series_id || null
      });
      saved = true;
    } catch (e) {
      error = e.message;
    }
  }
</script>

{#snippet staleNotice()}
  <Dropdown
    bind:value={form.stale_notify}
    ariaLabel={$t('wealth.settings.staleNotify')}
    options={[
      { value: 'off', label: $t('wealth.settings.off') },
      { value: 'weekly', label: $t('wealth.settings.weekly') }
    ]}
  />
{/snippet}
{#snippet weeklyDetail()}
  {#if form.stale_notify === 'weekly'}
    {#if channels.length === 0}
      <p class="muted">{$t('wealth.settings.noChannels')}</p>
    {:else}
      <div class="chips" role="group" aria-label={$t('wealth.settings.channels')}>
        <span class="muted">{$t('wealth.settings.channels')}</span>
        {#each channels as c (c.id)}
          <button class="chip" class:active={form.stale_channels.includes(c.id)} aria-pressed={form.stale_channels.includes(c.id)} onclick={() => toggleChannel(c.id)}>{c.name}</button>
        {/each}
      </div>
      <p class="muted">{form.stale_channels.length ? $t('wealth.settings.onlyPicked') : $t('wealth.settings.allGranted')}</p>
    {/if}
    {#if settings?.stale_last_at}<p class="muted">{$t('wealth.settings.lastRun', { at: new Date(settings.stale_last_at).toLocaleString() })}</p>{/if}
  {/if}
{/snippet}
{#snippet cpiPicker()}
  <Dropdown
    bind:value={form.cpi_series_id}
    ariaLabel={$t('wealth.real.series')}
    options={[{ value: '', label: $t('wealth.real.default') }, ...series.map((s) => ({ value: s.id, label: `${s.title} (${s.provider} ${s.code})` }))]}
  />
{/snippet}

<section class="mw-surface mw-settings">
  <div class="mw-sec">
    <div class="mw-sec-head">
      <h3>{$t('wealth.settings.staleTitle')}</h3>
      <p class="mw-sec-d">{$t('wealth.settings.staleIntro')}</p>
    </div>
    <div class="mw-sec-body end">
      <div class="mw-row">
        <div class="mw-fl mw-notice">
          <span class="mw-lab">{$t('wealth.settings.staleNotify')}</span>
          {@render staleNotice()}
        </div>
        <ChannelButton module="wealth" onchanged={loadChannels} />
      </div>
      {@render weeklyDetail()}
    </div>
  </div>
  <div class="mw-sec">
    <div class="mw-sec-head">
      <h3>{$t('wealth.real.settingsTitle')}</h3>
    </div>
    <div class="mw-sec-body">
      {#if series.length === 0}
        <p class="muted">{$t('wealth.real.none')}</p>
      {:else}
        <div class="mw-fl">
          <span class="mw-lab">{$t('wealth.real.series')}</span>
          {@render cpiPicker()}
        </div>
      {/if}
    </div>
  </div>
  <div class="mw-foot">
    <ErrorText {error} />
    {#if saved}<span class="mw-saved">{$t('wealth.settings.saved')}</span>{/if}
    <button class="primary" onclick={save}>{$t('common.save')}</button>
  </div>
</section>

<style>
  h3 {
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    margin: 0;
  }
  .muted {
    color: var(--muted);
    font-size: var(--text-12);
    margin: 0;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
  }
  @media (max-width: 767px) {
    .chip {
      min-height: 44px;
    }
  }
</style>
