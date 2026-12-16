<script>
  import Icon from '$lib/ui/Icon.svelte';
  import { newsApi } from './api.js';
  import Modal from '$lib/ui/Modal.svelte';
  import { t } from '$lib/i18n';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import VaultModal from '$lib/vault/VaultModal.svelte';
  import { copyLog } from '$lib/ui/copyLog.js';

  // props: feed (null = create), dashboardId (target for new sources),
  // onsaved(feed), kind and saving (bindable: the footer and the head read them). The modal
  // draws Cancel / Save in its own footer and calls save() through bind:this.
  let {
    feed = null,
    dashboardId = null,
    onsaved = () => {},
    kind = $bindable(feed?.kind ?? 'rss'),
    saving = $bindable(false)
  } = $props();

  const editing = $derived(!!feed);

  // Core fields
  let name = $state(feed?.name ?? '');
  let intervalSecs = $state(feed?.interval_secs ?? 900);
  let enabled = $state(feed?.enabled ?? true);

  // Identifying colour: same palette as the journal categories / editor chips.
  // '' = none, and the dot falls back to the neutral kind colour.
  const COLOR_SWATCHES = [
    '#7d8a99',
    '#c9776b',
    '#b79a6b',
    '#7fb894',
    '#8494a7',
    '#9a95a3',
    '#b58a94'
  ];
  let color = $state(feed?.color ?? '');

  // RSS config
  let rssUrl = $state(feed?.config?.url ?? '');

  // API config (with GUI-mapped JSON paths)
  let apiUrl = $state(feed?.config?.url ?? '');
  let apiMethod = $state(feed?.config?.method ?? 'GET');
  let itemsPath = $state(feed?.config?.items_path ?? '');
  let titlePath = $state(feed?.config?.title_path ?? 'title');
  let urlPath = $state(feed?.config?.url_path ?? 'url');
  let datePath = $state(feed?.config?.date_path ?? '');
  let summaryPath = $state(feed?.config?.summary_path ?? '');
  let idPath = $state(feed?.config?.id_path ?? '');

  // Headers & query as editable key/value lists.
  let headers = $state(objToPairs(feed?.config?.headers));
  let query = $state(objToPairs(feed?.config?.query));

  // Request quota (API feeds): config.rate_limit = { max: n|null, period } when tracked.
  // Absent = tracking off; max null = unlimited (usage still counted and displayed).
  const rl = feed?.config?.rate_limit;
  let rlTrack = $state(!!rl);
  let rlUnlimited = $state(!!rl && rl.max == null);
  let rlMax = $state(rl?.max ?? '');
  let rlPeriod = $state(rl?.period ?? 'day');

  let error = $state('');
  // The footer sits outside the scrolling body, so a new error is brought into view.
  let formEl = $state(null);
  $effect(() => {
    if (!error || !formEl) return;
    formEl.querySelector('[role=alert]')?.scrollIntoView({ block: 'nearest' });
  });

  // A key not in the vault yet is stored from here, over the half-filled source, and its
  // references are offered to copy into the endpoint, a header or a query value.
  let vaultOpen = $state(false);
  let freshRefs = $state([]);
  function onVaultSaved(fresh) {
    freshRefs = (fresh?.items ?? []).map((it) => `{{${fresh.name}.${it.name}}}`);
  }

  function objToPairs(obj) {
    if (!obj) return [{ k: '', v: '' }];
    const pairs = Object.entries(obj).map(([k, v]) => ({ k, v: String(v) }));
    return pairs.length ? pairs : [{ k: '', v: '' }];
  }
  function pairsToObj(pairs) {
    const o = {};
    for (const { k, v } of pairs) if (k.trim()) o[k.trim()] = v;
    return o;
  }
  function addPair(list) {
    return [...list, { k: '', v: '' }];
  }
  // Removing the last pair leaves one empty row to type into.
  function removePair(list, i) {
    const next = list.filter((_, j) => j !== i);
    return next.length ? next : [{ k: '', v: '' }];
  }

  function buildConfig() {
    if (kind === 'rss') return { url: rssUrl.trim() };
    const config = {
      url: apiUrl.trim(),
      method: apiMethod,
      headers: pairsToObj(headers),
      query: pairsToObj(query),
      items_path: itemsPath.trim(),
      title_path: titlePath.trim(),
      url_path: urlPath.trim(),
      date_path: datePath.trim(),
      summary_path: summaryPath.trim(),
      id_path: idPath.trim()
    };
    if (rlTrack) {
      config.rate_limit = { max: rlUnlimited ? null : Number(rlMax), period: rlPeriod };
    }
    return config;
  }

  // When the backend reports an identical source, we surface this dialog instead
  // of a native confirm() so the user can explicitly reuse it or create a copy.
  let duplicate = $state(null); // { feed_id, feed_name, dashboard_names }

  export async function save() {
    error = '';
    if (kind === 'api' && rlTrack && !rlUnlimited && !(Number(rlMax) >= 1)) {
      error = $t('news.feedForm.rateLimitErr');
      return;
    }
    saving = true;
    try {
      const config = buildConfig();
      const interval_secs = Number(intervalSecs);
      let saved;
      if (editing) {
        await newsApi.updateFeed(feed.id, { name, config, enabled, interval_secs, color });
        saved = { ...feed, name, config, enabled, interval_secs, color };
      } else if (dashboardId) {
        // New source goes into the current dashboard. The backend dedup-checks:
        // if an identical source exists, it returns { duplicate } and we open
        // the reuse/copy dialog rather than blindly creating a duplicate.
        const res = await newsApi.addDashboardSource(dashboardId, { name, kind, config, interval_secs, color });
        if (res.duplicate) {
          duplicate = res.duplicate;
          saving = false;
          return; // resolved by reuseExisting() / createCopy()
        }
        saved = res.feed ?? { id: res.feed_id, name, kind, config, interval_secs, color };
      } else {
        saved = await newsApi.createFeed({ name, kind, config, interval_secs, color });
      }
      onsaved(saved);
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }

  // Link the already-existing source into this dashboard (no duplicate items).
  async function reuseExisting() {
    saving = true;
    try {
      const interval_secs = Number(intervalSecs);
      const res = await newsApi.addDashboardSource(dashboardId, { feed_id: duplicate.feed_id, interval_secs });
      duplicate = null;
      onsaved(res.feed ?? { id: res.feed_id });
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }
  // Create a separate copy of the source anyway.
  async function createCopy() {
    saving = true;
    try {
      const config = buildConfig();
      const interval_secs = Number(intervalSecs);
      const res = await newsApi.addDashboardSource(dashboardId, { name, kind, config, interval_secs, color, force: true });
      duplicate = null;
      onsaved(res.feed ?? { id: res.feed_id, name, kind, config, interval_secs, color });
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }

</script>

<!-- Four settings sections (title and description on the left, fields on the right). -->
<div class="feed-form nw-ff" bind:this={formEl}>
  <section class="ff-sec">
    <div class="ff-head"><h3>{$t('news.feedForm.source')}</h3><p>{$t('news.feedForm.sourceDesc')}</p></div>
    <div class="ff-body">
      <div class="ff-pair">
        <label class="row">
          <span>{$t('news.feedForm.name')}</span>
          <input bind:value={name} placeholder={$t('news.feedForm.namePlaceholder')} />
        </label>

        <div class="row">
          <span>{$t('news.feedForm.type')}</span>
          {#if editing}
            <input value={$t(kind === 'api' ? 'news.feedForm.typeApi' : 'news.feedForm.typeRss')} disabled />
          {:else}
            <Dropdown
              bind:value={kind}
              ariaLabel={$t('news.feedForm.type')}
              options={[
                { value: 'rss', label: $t('news.feedForm.typeRss') },
                { value: 'api', label: $t('news.feedForm.typeApi') }
              ]}
            />
          {/if}
        </div>
      </div>

      <div class="row">
        <span>{$t('news.feedForm.color')}</span>
        <div class="colors" role="radiogroup" aria-label={$t('news.feedForm.color')}>
          <button
            class="swatch none"
            class:selected={!color}
            role="radio"
            aria-checked={!color}
            title={$t('news.feedForm.colorNone')}
            aria-label={$t('news.feedForm.colorNone')}
            onclick={() => (color = '')}
          ><Icon name="x" size={12} /></button>
          {#each COLOR_SWATCHES as hex}
            <button
              class="swatch"
              class:selected={color.toLowerCase() === hex}
              role="radio"
              aria-checked={color.toLowerCase() === hex}
              style:background={hex}
              title={hex}
              aria-label={hex}
              onclick={() => (color = hex)}
            ></button>
          {/each}
          <label
            class="swatch custom"
            class:selected={!!color && !COLOR_SWATCHES.includes(color.toLowerCase())}
            style:background={color && !COLOR_SWATCHES.includes(color.toLowerCase()) ? color : undefined}
            title={$t('news.feedForm.colorCustom')}
          >
            <input type="color" value={color || '#7d8a99'} oninput={(e) => (color = e.target.value)} aria-label={$t('news.feedForm.colorCustom')} />
            <Icon name="pencil" size={12} />
          </label>
        </div>
      </div>

      <label class="row">
        <span>{$t('news.feedForm.pollEvery')}</span>
        <span class="interval solo-field">
          <input type="number" min="30" bind:value={intervalSecs} /> <span class="unit">{$t('news.feedForm.seconds')}</span>
        </span>
      </label>

      {#if editing}
        <label class="row ff-switch">
          <input type="checkbox" role="switch" class="nw-sw" bind:checked={enabled} />
          <span>{$t('news.feedForm.enabled')}</span>
        </label>
      {/if}
    </div>
  </section>

  {#if kind === 'rss'}
    <section class="ff-sec">
      <div class="ff-head"><h3>{$t('news.feedForm.request')}</h3><p>{$t('news.feedForm.requestDescRss')}</p></div>
      <div class="ff-body">
        <label class="row">
          <span>{$t('news.feedForm.feedUrl')}</span>
          <input class="ff-mono" bind:value={rssUrl} placeholder="https://example.com/rss.xml" />
        </label>
      </div>
    </section>
  {:else}
    <section class="ff-sec">
      <div class="ff-head"><h3>{$t('news.feedForm.request')}</h3><p>{$t('news.feedForm.requestDesc')}</p></div>
      <div class="ff-body">
        <p class="vault-tip"><Icon name="lock" size={12} /> {$t('news.feedForm.vaultTip')}</p>
        <div class="vault-new">
          <button type="button" class="add-kv" onclick={() => (vaultOpen = true)}>
            <Icon name="plus" size={12} /> {$t('vault.picker.newVault')}
          </button>
          {#if freshRefs.length}
            <span class="refs-lbl">{$t('news.feedForm.vaultRefs')}</span>
            {#each freshRefs as ref (ref)}
              <code class="ref" use:copyLog={ref}>{ref}</code>
            {/each}
          {/if}
        </div>
        <div class="ff-req">
          <label class="row ff-endpoint">
            <span>{$t('news.feedForm.endpoint')}</span>
            <input class="ff-mono" bind:value={apiUrl} placeholder="https://api.example.com/news?apikey={'{{AlphaVantage.apikey}}'}" />
          </label>
          <div class="row ff-method">
            <span>{$t('news.feedForm.method')}</span>
            <Dropdown
              bind:value={apiMethod}
              ariaLabel={$t('news.feedForm.method')}
              options={[
                { value: 'GET', label: 'GET' },
                { value: 'POST', label: 'POST' }
              ]}
            />
          </div>
        </div>

        <div class="kv-block">
          <div class="kv-head">{$t('news.feedForm.headers')} <small>{$t('news.feedForm.headersHint')}</small></div>
          {#each headers as h, i}
            <div class="kv">
              <input class="ff-mono" placeholder="Authorization" bind:value={h.k} />
              <input class="ff-mono" placeholder="Bearer {'{{MyService.apikey}}'}" bind:value={h.v} />
              <button type="button" class="kv-x" onclick={() => (headers = removePair(headers, i))} title={$t('news.feedForm.removeRow')} aria-label={$t('news.feedForm.removeRow')}><Icon name="x" size={13} /></button>
            </div>
          {/each}
          <button class="add-kv" onclick={() => (headers = addPair(headers))}><Icon name="plus" size={12} />{$t('news.feedForm.addHeader').replace(/^\+\s*/, '')}</button>
        </div>

        <div class="kv-block">
          <div class="kv-head">{$t('news.feedForm.queryParams')}</div>
          {#each query as p, i}
            <div class="kv">
              <input class="ff-mono" placeholder="apiKey" bind:value={p.k} />
              <input class="ff-mono" placeholder="{'{{AlphaVantage.apikey}}'}" bind:value={p.v} />
              <button type="button" class="kv-x" onclick={() => (query = removePair(query, i))} title={$t('news.feedForm.removeRow')} aria-label={$t('news.feedForm.removeRow')}><Icon name="x" size={13} /></button>
            </div>
          {/each}
          <button class="add-kv" onclick={() => (query = addPair(query))}><Icon name="plus" size={12} />{$t('news.feedForm.addParam').replace(/^\+\s*/, '')}</button>
        </div>
      </div>
    </section>

    <section class="ff-sec">
      <div class="ff-head"><h3>{$t('news.feedForm.fieldMapping')}</h3><p>{$t('news.feedForm.mappingDesc')}</p></div>
      <div class="ff-body ff-map">
        <label class="row"><span>{$t('news.feedForm.itemsPath')}</span><input class="ff-mono" bind:value={itemsPath} placeholder={$t('news.feedForm.itemsPathPlaceholder')} /></label>
        <label class="row"><span>{$t('news.feedForm.titlePath')}</span><input class="ff-mono" bind:value={titlePath} placeholder="title" /></label>
        <label class="row"><span>{$t('news.feedForm.urlPath')}</span><input class="ff-mono" bind:value={urlPath} placeholder="url" /></label>
        <label class="row"><span>{$t('news.feedForm.datePath')}</span><input class="ff-mono" bind:value={datePath} placeholder={$t('news.feedForm.datePathPlaceholder')} /></label>
        <label class="row"><span>{$t('news.feedForm.summaryPath')}</span><input class="ff-mono" bind:value={summaryPath} placeholder={$t('news.feedForm.optional')} /></label>
        <label class="row ff-id"><span>{$t('news.feedForm.idPath')}</span><input class="ff-mono" bind:value={idPath} placeholder={$t('news.feedForm.idPathPlaceholder')} /></label>
      </div>
    </section>

    <section class="ff-sec">
      <div class="ff-head"><h3>{$t('news.feedForm.rateLimit')}</h3><p>{$t('news.feedForm.rateLimitDesc')}</p></div>
      <div class="ff-body">
        <div class="rl">
          <label class="chk">
            <input type="checkbox" role="switch" class="nw-sw" bind:checked={rlTrack} />
            {$t('news.feedForm.trackUsage')}
          </label>
          {#if rlTrack}
            <div class="rl-limit">
              <label class="chk">
                <input type="checkbox" bind:checked={rlUnlimited} />
                {$t('news.feedForm.unlimited')}
              </label>
              {#if !rlUnlimited}
                <input class="rl-max" type="number" min="1" bind:value={rlMax} placeholder="25" aria-label={$t('news.feedForm.maxRequests')} />
              {/if}
              <span class="rl-per">{$t('news.feedForm.per')}</span>
              <div class="rl-period">
                <Dropdown
                  bind:value={rlPeriod}
                  ariaLabel={$t('news.feedForm.per')}
                  options={['minute', 'hour', 'day', 'week', 'month'].map((p) => ({
                    value: p,
                    label: $t(`common.period.${p}`)
                  }))}
                />
              </div>
            </div>
          {/if}
        </div>
      </div>
    </section>
  {/if}

  <ErrorText error={error} copyable />
</div>

<VaultModal bind:open={vaultOpen} vault={null} onsaved={onVaultSaved} />

{#if duplicate}
  <Modal open title={$t('news.feedForm.dupTitle')} onclose={() => (duplicate = null)}>
    <p class="dup-msg">
      {#if duplicate.dashboard_names?.length}
        {$t('news.feedForm.dupMsgIn', { names: duplicate.dashboard_names.join(', ') })}
      {:else}
        {$t('news.feedForm.dupMsg')}
      {/if}
    </p>
    <p class="dup-msg">
      {$t('news.feedForm.dupQuestion')}
    </p>
    {#snippet footer()}
      <button class="ghost" onclick={() => (duplicate = null)} disabled={saving}>{$t('common.cancel')}</button>
      <button class="ghost" onclick={createCopy} disabled={saving}>{$t('news.feedForm.createCopy')}</button>
      <button class="primary" onclick={reuseExisting} disabled={saving}>{$t('news.feedForm.reuseExisting')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .feed-form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  /* Section wrappers, laid out by news-v2.css. */
  .ff-sec,
  .ff-body,
  .ff-pair,
  .ff-req {
    display: contents;
  }
  .row {
    display: grid;
    grid-template-columns: 110px 1fr;
    align-items: center;
    gap: 10px;
  }
  .row > span {
    color: var(--muted);
    font-size: var(--text-sm);
  }
  input {
    width: 100%;
  }
  /* Colour picker: fixed palette + a tile hiding a native colour input. */
  .colors {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .swatch {
    width: 22px;
    height: 22px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--border-control);
    border-radius: var(--radius);
    cursor: pointer;
    padding: 0;
    color: var(--muted);
    background: transparent;
  }
  .swatch.selected {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .swatch.custom {
    position: relative;
    overflow: hidden;
  }
  .swatch.custom input[type='color'] {
    position: absolute;
    inset: 0;
    opacity: 0;
    width: 100%;
    height: 100%;
    cursor: pointer;
    padding: 0;
    border: none;
  }
  .interval {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .interval input {
    width: 90px;
  }
  .kv-head small {
    color: var(--muted);
    font-weight: var(--fw-normal);
  }
  .kv-block {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .kv-head {
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .kv {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .add-kv {
    align-self: flex-start;
    background: transparent;
    border: 1px dashed var(--border);
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 3px var(--space-2);
  }
  .add-kv:hover {
    color: var(--text);
  }
  .vault-tip {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    margin: 0;
    padding: 6px var(--space-2);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--muted);
    font-size: var(--text-sm);
    line-height: 1.4;
  }
  .vault-new {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .vault-new .add-kv {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .ref {
    font-family: var(--mono);
    font-size: var(--text-xs);
    color: var(--text);
    padding: 1px 6px;
    background: var(--surface-2);
    border-radius: var(--radius);
  }
  .vault-tip :global(svg) {
    flex-shrink: 0;
    margin-top: 2px;
  }
  .rl {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .rl-limit {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: nowrap;
  }
  .chk {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
  }
  .chk input {
    width: auto;
    margin: 0;
  }
  .rl .rl-max {
    flex: 0 0 72px;
    width: 72px;
  }
  .rl .rl-period {
    flex: 0 0 auto;
    width: auto;
    min-width: 96px;
  }
  .rl-per {
    color: var(--muted);
  }
  .dup-msg {
    color: var(--text);
    font-size: var(--text-base);
    line-height: 1.5;
    margin: 0 0 var(--space-2);
  }
  .dup-msg:last-of-type {
    margin-bottom: 0;
  }
  /* Phone: each label sits above its field, header and parameter pairs stack, and the
     swatches and buttons take a finger. */
  @media (max-width: 767px) {
    .row { grid-template-columns: minmax(0, 1fr); gap: var(--space-1); }
    .kv { flex-wrap: wrap; }
    .kv input { flex: 1 1 100%; min-width: 0; }
    .swatch { width: 44px; height: 44px; }
    .interval { flex-wrap: wrap; }
    .rl-limit { flex-wrap: wrap; }
    .chk, .add-kv { min-height: 44px; }
  }
</style>
