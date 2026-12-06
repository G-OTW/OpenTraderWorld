<script>
  // App logs viewer. Logs are persisted by a tracing layer into app_logs. Filter by
  // minimum criticity and a text search; change the captured log level at runtime; clear.
  import { onMount } from 'svelte';
  import { settingsApi } from '$lib/settings/api.js';
  import Icon from '$lib/ui/Icon.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';

  const LEVELS = ['error', 'warn', 'info', 'debug', 'trace'];

  let logs = $state([]);
  let loading = $state(true);
  let error = $state('');

  let filterLevel = $state(''); // '' = all
  let search = $state('');

  // Whether the empty result is the filter's doing or the store's.
  const filtered = $derived(!!filterLevel || !!search.trim());
  function clearFilters() {
    filterLevel = '';
    search = '';
    reload();
  }

  let captureLevel = $state('info');

  onMount(async () => {
    try {
      const lvl = await settingsApi.getLogLevel();
      captureLevel = lvl.level;
    } catch {
      /* ignore */
    }
    await reload();
  });

  async function reload() {
    loading = true;
    error = '';
    try {
      logs = await settingsApi.logs({
        level: filterLevel || undefined,
        search: search.trim() || undefined,
        limit: 500
      });
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  async function changeCapture(level) {
    captureLevel = level;
    try {
      await settingsApi.setLogLevel(level);
    } catch (e) {
      error = e.message;
    }
  }

  // Clearing the log store is not undoable — ConfirmModal, not the browser's confirm().
  let confirmOpen = $state(false);

  function clear() {
    confirmOpen = true;
  }

  async function confirmClear() {
    await settingsApi.clearLogs();
    await reload();
  }

  // Deliberately the raw toLocaleString(), not fmtDateTime: a log timestamp needs its
  // seconds, and fmtDateTime drops them.
  const fmtTime = (iso) => {
    try {
      return new Date(iso).toLocaleString();
    } catch {
      return iso;
    }
  };
</script>

<div class="section lg-section">
  <div class="head">
    <h2>{$t('settings.logs.title')}</h2>
    <div class="capture">
      <span>{$t('settings.logs.captureLevel')}</span>
      <Dropdown
        value={captureLevel}
        onpick={changeCapture}
        ariaLabel={$t('settings.logs.captureLevel')}
        options={LEVELS.map((l) => ({ value: l, label: l }))}
      />
    </div>
  </div>
  <p class="muted small">{$t('settings.logs.subtitle')}</p>

  <div class="toolbar">
    <div class="lvl">
      <Dropdown
        bind:value={filterLevel}
        onpick={reload}
        ariaLabel={$t('settings.logs.allLevels')}
        options={[
          { value: '', label: $t('settings.logs.allLevels') },
          ...LEVELS.map((l) => ({ value: l, label: $t('settings.logs.andWorse', { level: l }) }))
        ]}
      />
    </div>
    <input
      class="search"
      type="search"
      placeholder={$t('settings.logs.searchPlaceholder')}
      bind:value={search}
      onkeydown={(e) => e.key === 'Enter' && reload()}
    />
    <button class="ghost" onclick={reload}><Icon name="refresh-cw" size={13} /> {$t('common.refresh')}</button>
    <div class="spacer"></div>
    <button class="ghost danger" onclick={clear}><Icon name="trash" size={13} /> {$t('common.clear')}</button>
  </div>

  <ErrorText error={error} />

  {#if loading}
    <!-- The log table has no <thead>, so the skeleton fills the body: a timestamp, a level
         badge, a target, and a message, at the widths the real rows use. -->
    <div class="logwrap" aria-busy="true">
      <table class="logs">
        <tbody>
          {#each Array.from({ length: 8 }, (_, i) => i) as i (i)}
            <tr>
              <td class="time"><Skeleton height="0.8rem" width="130px" /></td>
              <td class="lvl"><Skeleton height="0.8rem" width="44px" /></td>
              <td class="target"><Skeleton height="0.8rem" width="90px" /></td>
              <td class="msg"><Skeleton height="0.8rem" width="80%" /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if !logs.length}
    <!-- "No logs match." was shown for both an empty store and an over-narrow filter. On a
         fresh instance nothing was filtered, so the sentence was false. Two states, two
         answers: widen the filter, or wait for the app to log something. -->
    {#if filtered}
      <EmptyState icon="search" compact title={$t('settings.logs.noMatch')}>
        {#snippet action()}
          <button class="ghost" onclick={clearFilters}>{$t('common.clear')}</button>
        {/snippet}
      </EmptyState>
    {:else}
      <EmptyState
        icon="file-text"
        compact
        title={$t('settings.logs.empty')}
        description={$t('settings.logs.emptyHint')}
      />
    {/if}
  {:else}
    <div class="logwrap">
      <table class="logs">
        <tbody>
          {#each logs as l (l.id)}
            <tr>
              <td class="time">{fmtTime(l.at)}</td>
              <td class="lvl"><span class="badge {l.level}">{l.level}</span></td>
              <td class="target">{l.target}</td>
              <td class="msg">{l.message}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="muted small">{$t('settings.logs.showing', { count: logs.length })}</p>
  {/if}
</div>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('settings.logs.title')}
  message={$t('settings.logs.clearConfirm')}
  confirmLabel={$t('common.clear')}
  cancelLabel={$t('common.cancel')}
  danger
  onconfirm={confirmClear}
/>

<style>
  .section {
    max-width: 900px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: 13.5px;
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
    color: var(--text);
  }
  .capture {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .capture :global(.dd) {
    min-width: 120px;
  }
  .lvl {
    min-width: 180px;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: var(--space-3) 0;
    flex-wrap: wrap;
  }
  .toolbar .spacer {
    flex: 1;
  }
  .search {
    min-width: 220px;
  }
  .badge {
    text-transform: uppercase;
    letter-spacing: 0.03em;
    font-size: var(--text-xs);
  }
  .logwrap {
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius);
    overflow: auto;
    max-height: 60vh;
  }
  .logs {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  .logs td {
    padding: 5px var(--space-2);
    border-bottom: var(--hairline) solid var(--border);
    vertical-align: top;
  }
  .time {
    color: var(--muted);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .target {
    color: var(--muted);
    white-space: nowrap;
    font-family: var(--mono);
    font-size: var(--text-xs);
  }
  .msg {
    color: var(--text);
    font-family: var(--mono);
    font-size: var(--text-xs);
    word-break: break-word;
  }
  /* Level badges follow the shared `.badge` recipe: a 10% tint of the hue plus its --*-ink.
     The old 18–22% tint was dark enough that no ink could clear 4.5:1 on it (measured 4.0:1
     even with the ink), and the raw hue as text was 2.5–3.5:1 in the light theme. */
  .badge.error {
    background: color-mix(in srgb, var(--red) 10%, transparent);
    color: var(--red-ink);
  }
  .badge.warn {
    background: color-mix(in srgb, var(--amber) 10%, transparent);
    color: var(--amber-ink);
  }
  .badge.info {
    background: color-mix(in srgb, var(--green) 10%, transparent);
    color: var(--green-ink);
  }
  .muted {
    color: var(--dim);
  }
  .small {
    font-size: 11.5px;
  }
  /* Narrow screens: a log line becomes a small card (time and level, then target, then
     the full message) so nothing needs a sideways scroll to be read. */
  @media (max-width: 900px) {
    .logs,
    .logs tbody {
      display: block;
    }
    .logs tr {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      column-gap: var(--space-2);
      padding: var(--space-1) 0;
      border-bottom: var(--hairline) solid var(--border);
    }
    .logs td {
      border-bottom: 0;
      padding: 2px var(--space-2);
      min-width: 0;
    }
    .logs .target,
    .logs .msg {
      grid-column: 1 / -1;
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }
</style>
