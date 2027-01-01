<script>
  // The result of a code run: exit code, duration, the captured output (cut in the result,
  // whole in the run's pieces), and the pieces and tables the script produced.
  import Badge from '$lib/ui/Badge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { labApi } from './api.js';
  import { fmtMs } from './format.js';
  import { fmtBytes, fmtNum } from '$lib/format.js';
  import { t } from '$lib/i18n';

  // props: studyId, result (the run's `result`), onpiece(piece), ontable(tableId)
  let { studyId, result = null, onpiece = () => {}, ontable = () => {} } = $props();

  let pieces = $state([]);
  let tables = $state([]);

  const ok = $derived(result?.exit_code === 0);
  // Blank lines before the first line of output are dropped (its own indentation stays).
  const trimLead = (s) => String(s ?? '').replace(/^(?:[ \t]*\r?\n)+/, '');

  $effect(() => {
    const pids = result?.piece_ids ?? [];
    const tids = result?.table_ids ?? [];
    pieces = [];
    tables = [];
    if (pids.length) {
      labApi
        .pieces(studyId)
        .then((all) => (pieces = all.filter((p) => pids.includes(p.id))))
        .catch(() => {});
    }
    if (tids.length) {
      labApi
        .tables(studyId)
        .then((all) => (tables = all.filter((tb) => tids.includes(tb.id))))
        .catch(() => {});
    }
  });
</script>

{#if result}
  <div class="res">
    <div class="meta">
      <Badge tone={ok ? 'success' : 'danger'} icon={ok ? 'check' : 'x'}>{$t('lab.code.exit', { code: result.exit_code ?? '?' })}</Badge>
      <span class="lab-muted lab-num">{fmtMs(result.duration_ms, $t)}</span>
      {#if result.timed_out}<span class="lab-chip warn">{$t('lab.code.timedOut')}</span>{/if}
      {#if result.truncated}<span class="lab-chip warn">{$t('lab.code.truncated')}</span>{/if}
    </div>

    {#if result.stdout}
      <h4>{$t('lab.code.stdout')}</h4>
      <pre class="out">{trimLead(result.stdout)}</pre>
    {/if}
    {#if result.stderr}
      <h4>{$t('lab.code.stderr')}</h4>
      <pre class="out err">{trimLead(result.stderr)}</pre>
    {/if}

    {#if pieces.length}
      <h4>{$t('lab.code.pieces')}</h4>
      <ul class="objs">
        {#each pieces as p (p.id)}
          <li>
            <button type="button" class="row" onclick={() => onpiece(p)}>
              <Icon name="file-text" size={13} />
              <span class="name">{p.name}</span>
              <span class="lab-chip">{p.mime}</span>
              {#if p.size !== null && p.size !== undefined}<span class="lab-muted lab-num">{fmtBytes(p.size)}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if tables.length}
      <h4>{$t('lab.code.tables')}</h4>
      <ul class="objs">
        {#each tables as tb (tb.id)}
          <li>
            <button type="button" class="row" onclick={() => ontable(tb.id)}>
              <Icon name="database" size={13} />
              <span class="name">{tb.title}</span>
            </button>
          </li>
        {/each}
      </ul>
    {:else if (result.table_ids?.length ?? 0) > 0}
      <p class="lab-muted">{result.table_ids.length === 1 ? $t('lab.code.tablesOne') : $t('lab.code.tablesN', { n: fmtNum(result.table_ids.length, 0) })}</p>
    {/if}
  </div>
{/if}

<style>
  .res {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
  .meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  h4 {
    margin: var(--space-2) 0 0;
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  p {
    margin: 0;
  }
  .out {
    max-height: 260px;
    margin: 0;
    padding: var(--space-2) var(--space-3);
    overflow: auto;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    white-space: pre-wrap;
    word-break: break-word;
  }
  .out.err {
    color: var(--down);
  }
  .objs {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: var(--bg-subtle);
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  .row:hover {
    background: var(--bg-selected);
  }
  .row:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
