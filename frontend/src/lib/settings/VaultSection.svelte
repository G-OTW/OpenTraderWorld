<script>
  // Settings → Vault: centralized API keys & secrets. One vault per external service
  // (e.g. "Binance") holding named items (apikey, secretkey, …). Values are write-only;
  // modules plug items by reference. Requests/rate limits are tracked per vault.
  import { onMount } from 'svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import VaultModal from '$lib/vault/VaultModal.svelte';
  import { vaultApi } from '$lib/vault/api.js';
  import { t } from '$lib/i18n';

  let vaults = $state([]);
  let loading = $state(true);
  let error = $state('');

  let modalOpen = $state(false);
  let editing = $state(null);

  // Two-step delete (first click arms, second deletes).
  let confirmDelete = $state('');

  let search = $state('');
  let sortDir = $state(1); // clicking the Vault header flips A-Z / Z-A

  // Matches the vault name and its item names, so searching "apikey" finds its owner.
  const shown = $derived.by(() => {
    const q = search.trim().toLowerCase();
    const out = q
      ? vaults.filter(
          (v) =>
            v.name.toLowerCase().includes(q) ||
            (v.items ?? []).some((i) => `${v.name}.${i.name}`.toLowerCase().includes(q))
        )
      : [...vaults];
    return out.sort((a, b) => a.name.localeCompare(b.name) * sortDir);
  });

  onMount(reload);

  async function reload() {
    loading = true;
    error = '';
    try {
      vaults = await vaultApi.list();
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  function openCreate() {
    editing = null;
    modalOpen = true;
  }

  function openEdit(v) {
    editing = v;
    modalOpen = true;
  }

  async function remove(v) {
    if (confirmDelete !== v.id) {
      confirmDelete = v.id;
      return;
    }
    confirmDelete = '';
    try {
      await vaultApi.remove(v.id);
      await reload();
    } catch (e) {
      error = e.message;
    }
  }

  const inUse = (v) => (v.items ?? []).reduce((n, i) => n + (i.in_use ?? 0), 0);

  // Design V2 description: the key examples in the sentence ("Binance.apikey") become key chips.
  const keyRuns = (text) => `${text}`.split(/(\b[A-Za-z]+\.[a-z]+key\b)/).map((t, i) => ({ t, kc: i % 2 === 1 }));
  const usedPct = (q) => (q?.max_requests ? Math.min(100, Math.round((100 * (q.used ?? 0)) / q.max_requests)) : 0);

  function usage(v) {
    if (!v.quota) return $t('vault.noLimit');
    const max = v.quota.max_requests;
    return `${v.quota.used} / ${max ?? '∞'} · ${$t(`common.period.${v.quota.period}`)}`;
  }
</script>

<div class="section vt">
  <div class="head sx-head">
    <h2>{$t('vault.title')}</h2>
    <button class="primary" onclick={openCreate}>
      <Icon name="plus" size={13} /> {$t('vault.newVault')}
    </button>
  </div>
  <p class="muted small vt-desc">{#each keyRuns($t('vault.subtitle')) as r, i (i)}{#if r.kc}<span class="vt-kc">{r.t}</span>{:else}{r.t}{/if}{/each}</p>
  <p class="muted small">{$t('vault.trackingNote')}</p>

  <ErrorText {error} />

  <input
    class="search"
    type="search"
    placeholder={$t('vault.searchPlaceholder')}
    aria-label={$t('vault.searchPlaceholder')}
    bind:value={search}
  />

  {#if loading}
    <div class="tablewrap" aria-busy="true">
      <table>
        <thead>
          <tr>
            <th>{$t('vault.colName')}</th>
            <th>{$t('vault.colItems')}</th>
            <th>{$t('vault.colUsage')}</th>
            <th>{$t('vault.colInUse')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each Array.from({ length: 3 }, (_, i) => i) as i (i)}
            <tr>
              <td><Skeleton height="0.85rem" width="60%" /></td>
              <td><Skeleton height="0.85rem" width="85%" /></td>
              <td><Skeleton height="0.85rem" width="55%" /></td>
              <td><Skeleton height="0.85rem" width="40%" /></td>
              <td><Skeleton height="0.85rem" width="45%" /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if !vaults.length}
    <EmptyState icon="lock" compact title={$t('vault.empty')} description={$t('vault.emptyHint')} />
  {:else if !shown.length}
    <EmptyState icon="search" compact title={$t('vault.noMatch')} />
  {:else}
    <div class="tablewrap">
      <table class="sx-tbl">
        <thead>
          <tr>
            <th>
              <button class="sort" onclick={() => (sortDir = -sortDir)}>
                {$t('vault.colName')}
                <Icon name={sortDir === 1 ? 'chevron-up' : 'chevron-down'} size={11} />
              </button>
            </th>
            <th>{$t('vault.colItems')}</th>
            <th>{$t('vault.colUsage')}</th>
            <th>{$t('vault.colInUse')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each shown as v (v.id)}
            <tr>
              <td class="strong">{v.name}</td>
              <td data-label={$t('vault.colItems')}>
                {#if (v.items ?? []).length}
                  <span class="chips">
                    {#each v.items as it (it.id)}
                      <span class="chip mono sx-kc" title={it.in_use > 0 ? $t('vault.chipInUse', { n: it.in_use }) : ''}>
                        {v.name}.{it.name}{#if it.in_use > 0}&nbsp;·&nbsp;{it.in_use}{/if}
                      </span>
                    {/each}
                  </span>
                {:else}
                  <span class="muted">{$t('vault.noItems')}</span>
                {/if}
              </td>
              <td class="mono vt-usage" class:none={!v.quota} data-label={$t('vault.colUsage')}>
                {#if v.quota?.max_requests}<span class="vt-bar sx-v2" aria-hidden="true"><i style:width="{usedPct(v.quota)}%"></i></span>{/if}{usage(v)}
              </td>
              <td class="vt-inuse" data-label={$t('vault.colInUse')}>
                {#if inUse(v) > 0}{inUse(v)}{:else}<span class="vt-zero sx-v1">{inUse(v)}</span><span class="sx-v2 sx-chip cn">{$t('vault.unused')}</span>{/if}
              </td>
              <td class="actions">
                <button class="ghost vt-act" onclick={() => openEdit(v)} aria-label={$t('vault.edit')} title={$t('vault.edit')}>
                  <Icon name="pencil" size={12} /> <span class="vt-lbl">{$t('vault.edit')}</span>
                </button>
                <button
                  class="ghost danger vt-act"
                  class:armed={confirmDelete === v.id}
                  disabled={inUse(v) > 0}
                  aria-label={confirmDelete === v.id ? $t('vault.deleteConfirm') : $t('vault.delete')}
                  title={inUse(v) > 0 ? $t('vault.inUseNoDelete') : confirmDelete === v.id ? $t('vault.deleteConfirm') : $t('vault.delete')}
                  onclick={() => remove(v)}
                >
                  <Icon name="trash" size={12} />
                  <span class="vt-lbl">{confirmDelete === v.id ? $t('vault.deleteConfirm') : $t('vault.delete')}</span>
                </button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}

  <ul class="notes muted small sx-note">
    <li>{$t('vault.note1')}</li>
    <li>{$t('vault.note2')}</li>
    <li>{$t('vault.note3')}</li>
  </ul>
</div>

<VaultModal bind:open={modalOpen} vault={editing} onsaved={reload} />

<style>
  .section h2 {
    margin: 0;
    font-size: 13.5px;
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-2);
  }
  .muted {
    color: var(--dim);
  }
  .small {
    font-size: 11.5px;
  }
  .search {
    width: 100%;
    max-width: 280px;
    margin-top: var(--space-3);
  }
  .sort {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    background: none;
    border: none;
    padding: 0;
    color: inherit;
    font: inherit;
    text-transform: inherit;
    letter-spacing: inherit;
    cursor: pointer;
  }
  .sort:hover {
    color: var(--text);
  }
  .tablewrap {
    overflow-x: auto;
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius);
    margin: var(--space-3) 0;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  th,
  td {
    text-align: left;
    padding: var(--space-2) 10px;
    border-bottom: var(--hairline) solid var(--border);
    white-space: nowrap;
  }
  tbody tr:last-child td {
    border-bottom: none;
  }
  th {
    color: var(--dim);
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-weight: var(--fw-medium);
    background: var(--surface-2);
  }
  .strong {
    font-weight: var(--fw-medium);
  }
  .mono {
    font-family: var(--mono);
  }
  .chips {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .chip {
    border: var(--hairline) solid var(--border);
    background: var(--surface-2);
    border-radius: var(--radius);
    padding: 1px 7px;
    font-size: var(--text-sm);
    color: var(--muted);
  }
  .actions {
    text-align: right;
  }
  button.ghost {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    background: transparent;
    border: var(--hairline) solid var(--border);
    color: var(--muted);
    border-radius: var(--radius);
    padding: var(--space-1) 10px;
    font-size: var(--text-sm);
    cursor: pointer;
  }
  button.ghost:hover:not(:disabled) {
    color: var(--text);
  }
  button.ghost:disabled {
    opacity: 0.5;
    cursor: default;
  }
  button.ghost.danger:hover:not(:disabled),
  button.ghost.armed {
    color: var(--red-ink);
    border-color: var(--red);
  }
  button.primary {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    color: var(--text);
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius);
    padding: 7px 14px;
    font-size: var(--text-sm);
    font-weight: var(--fw-medium);
    letter-spacing: 0.04em;
    cursor: pointer;
  }
  button.primary:hover:not(:disabled) {
    background: var(--surface-2);
  }
  .notes {
    margin: var(--space-2) 0 0;
    padding-left: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  /* Phone: each vault is a card with its labels inline; key names wrap, Edit and Delete
     stay on screen. */
  @media (max-width: 600px) {
    .head {
      flex-wrap: wrap;
    }
    .search {
      max-width: none;
    }
    .tablewrap:not([aria-busy]) {
      overflow-x: visible;
    }
    .tablewrap:not([aria-busy]) :is(table, tbody, tr, td) {
      display: block;
      width: 100%;
    }
    .tablewrap:not([aria-busy]) thead {
      display: none;
    }
    .tablewrap:not([aria-busy]) tr {
      padding: var(--space-2) 0;
      border-bottom: var(--hairline) solid var(--border);
    }
    .tablewrap:not([aria-busy]) tr:last-child {
      border-bottom: 0;
    }
    .tablewrap:not([aria-busy]) td {
      position: relative;
      border: 0;
      padding: var(--space-1) var(--space-3);
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .tablewrap:not([aria-busy]) td[data-label] {
      padding-left: calc(30% + var(--space-3));
    }
    .tablewrap:not([aria-busy]) td[data-label]::before {
      content: attr(data-label);
      position: absolute;
      left: var(--space-3);
      width: calc(30% - var(--space-3));
      color: var(--dim);
      font-family: var(--font);
      font-size: var(--text-xs);
    }
    .tablewrap:not([aria-busy]) .chip {
      max-width: 100%;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .tablewrap:not([aria-busy]) td.actions {
      display: flex;
      flex-wrap: wrap;
      justify-content: flex-end;
      gap: var(--space-2);
    }
    .actions button {
      min-height: 44px;
    }
  }
</style>
