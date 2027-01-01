<script>
  // A saved version of a database, read-only: its columns and rows as a plain table, with
  // the way to restore it. Open while `version` is set.
  // props: version (full document version | null), onclose(), onrestore(version)
  import Modal from '$lib/ui/Modal.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { displayValue } from './db/cells.js';
  import { fmtVersionDate } from '$lib/versioning/state.svelte.js';
  import { t } from '$lib/i18n';

  let { version = null, onclose = () => {}, onrestore = () => {} } = $props();

  let open = $state(false);
  $effect(() => {
    open = !!version;
  });

  const columns = $derived(version?.data?.columns ?? []);
  const rows = $derived(version?.data?.rows ?? []);
</script>

<Modal
  bind:open
  title={version?.title || $t('editor.page.untitledDatabase')}
  subtitle={version ? `${fmtVersionDate(version.created_at)}${version.note ? ` · ${version.note}` : ''}` : ''}
  size="lg"
  {onclose}
>
  {#if version}
    {#if !columns.length}
      <p class="meta">{$t('editor.database.noColumns')}</p>
    {:else}
      <div class="wrap">
        <table>
          <thead>
            <tr>{#each columns as c (c.id)}<th>{c.name}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each rows as r (r.id)}
              <tr>{#each columns as c (c.id)}<td>{displayValue(c, r.cells?.[c.id])}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="meta">{$t('versioning.preview.rows', { n: rows.length })}</p>
    {/if}
  {/if}

  {#snippet footer()}
    <button class="ghost" onclick={() => { open = false; onclose(); }}>{$t('common.close')}</button>
    <button class="primary" onclick={() => onrestore(version)}>
      <Icon name="rotate-ccw" size={12} /> {$t('versioning.restore')}
    </button>
  {/snippet}
</Modal>

<style>
  .meta {
    margin: 0 0 var(--space-3);
  }
  .wrap {
    overflow: auto;
    max-height: 55vh;
    margin-bottom: var(--space-2);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  th,
  td {
    text-align: left;
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--hairline) solid var(--border);
    white-space: nowrap;
  }
  th {
    position: sticky;
    top: 0;
  }
  /* ── Design V2: the date and note are the subtitle; the table sits in a hairline box,
     header 11.5/500 muted on a sunken band, rows 38px with subtle dividers. ── */
  :global(:root) .meta {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .wrap {
    border: none;
    border-radius: 12px;
    box-shadow: inset 0 0 0 1px var(--border);
  }
  :global(:root) th {
    height: 34px;
    padding: 0 var(--space-3);
    border-bottom-color: var(--border);
    background: var(--bg-sunken);
    color: var(--text-muted);
    font-size: 11.5px;
    font-weight: var(--weight-medium);
  }
  :global(:root) td {
    height: var(--row-h);
    padding: 0 var(--space-3);
    border-bottom-color: var(--border-subtle);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) tr:last-child td {
    border-bottom: none;
  }
</style>
