<script>
  // One piece of a study, read in place. The viewer follows the type the server sniffed from
  // the bytes, never the file name: raster images and PDF load from the raw URL, the text kinds
  // are fetched as text. HTML only ever renders inside a sandboxed iframe (no script, no
  // same origin); markdown goes through the app's escaping renderer; nothing else of a
  // piece's content is ever injected as markup.
  import Modal from '$lib/ui/Modal.svelte';
  import Table from '$lib/ui/Table.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import JsonTree from './JsonTree.svelte';
  import { scrollCue } from './scrollCue.js';
  import { fmtFigure } from './format.js';
  import { renderMarkdown } from '$lib/modules/agent/markdown.js';
  import { pieceRawUrl, pieceText } from './api.js';
  import { viewerKind, parseDelimited, sheetColumns, sheetDelimiter } from './logic.js';
  import { fmtBytes, fmtNum } from '$lib/format.js';
  import { redirectIfUnauthorized } from '$lib/auth.js';
  import { t } from '$lib/i18n';

  // props: piece (null = closed), onclose()
  let { piece = null, onclose = () => {} } = $props();

  const MAX_ROWS = 2000;
  // Characters read from a text piece: past that the beginning is shown, the rest downloads.
  const TEXT_CAP = 2_000_000;
  const TEXT_KINDS = new Set(['html', 'markdown', 'csv', 'tsv', 'json', 'text']);

  const kind = $derived(piece ? viewerKind(piece.mime) : null);
  const raw = $derived(piece ? pieceRawUrl(piece.id) : '');
  const sourceUrl = $derived(/^https?:\/\//i.test(piece?.source_url ?? '') ? piece.source_url : null);

  let text = $state(null);
  let partial = $state(false);
  let loading = $state(false);
  let error = $state('');
  let htmlView = $state('rendered');

  $effect(() => {
    const p = piece;
    text = null;
    partial = false;
    error = '';
    htmlView = 'rendered';
    if (!p || !TEXT_KINDS.has(viewerKind(p.mime))) return;
    loading = true;
    pieceText(p.id)
      .then((s) => {
        if (p !== piece) return;
        partial = s.length > TEXT_CAP;
        text = partial ? s.slice(0, TEXT_CAP) : s;
      })
      .catch((e) => {
        if (p === piece) error = e.message;
      })
      .finally(() => {
        if (p === piece) loading = false;
      });
  });

  const sheet = $derived(
    text !== null && (kind === 'csv' || kind === 'tsv') ? parseDelimited(text, sheetDelimiter(text, kind), MAX_ROWS) : null
  );
  const columns = $derived(sheet ? sheetColumns(sheet.header, sheet.rows) : []);
  // A long float written by a script (0.00001650019690354) reads by its significant digits;
  // the file itself is untouched (Download gives it as written).
  const LONG_FLOAT = /^-?\d+\.\d{7,}$/;
  const cellText = (v) => (typeof v === 'string' && LONG_FLOAT.test(v.trim()) ? fmtFigure(Number(v)).text : (v ?? ''));
  // JSON that does not parse (or was cut) reads as text.
  const json = $derived.by(() => {
    if (text === null || kind !== 'json' || partial) return undefined;
    try {
      return JSON.parse(text);
    } catch {
      return undefined;
    }
  });
  // The renderer escapes every character of the source before it adds its own tags.
  const markdown = $derived(text !== null && kind === 'markdown' ? renderMarkdown(text) : '');

  // A PDF is shown from an object URL over its bytes, not from the raw route: that route
  // answers with a sandbox policy, under which the browser's PDF viewer may stay blank.
  // Only for what the server sniffed as `application/pdf`; the URL is revoked when the piece
  // changes or the viewer closes.
  let pdfUrl = $state('');
  $effect(() => {
    const p = piece;
    pdfUrl = '';
    if (!p || String(p.mime ?? '').split(';')[0].trim().toLowerCase() !== 'application/pdf') return;
    let url = '';
    let gone = false;
    loading = true;
    fetch(pieceRawUrl(p.id))
      .then(async (res) => {
        redirectIfUnauthorized(res);
        if (!res.ok) throw new Error($t('lab.err.request', { status: res.status }));
        const blob = new Blob([await res.arrayBuffer()], { type: 'application/pdf' });
        if (gone) return;
        url = URL.createObjectURL(blob);
        pdfUrl = url;
      })
      .catch((e) => {
        if (!gone) error = e.message;
      })
      .finally(() => {
        if (!gone) loading = false;
      });
    return () => {
      gone = true;
      if (url) URL.revokeObjectURL(url);
    };
  });
</script>

<Modal open={!!piece} title={piece?.name ?? ''} size="xl" onclose={onclose}>
  {#if piece}
    <div class="meta">
      <span class="lab-chip">{piece.mime}</span>
      <span class="lab-muted lab-num">{fmtBytes(piece.size)}</span>
      {#if sourceUrl}
        <a class="src" href={sourceUrl} target="_blank" rel="noopener noreferrer">
          <Icon name="globe" size={12} /><span>{sourceUrl}</span>
        </a>
      {/if}
      {#if kind === 'html'}
        <div class="seg">
          <Tabs
            tabs={[
              { id: 'rendered', label: $t('lab.viewer.rendered') },
              { id: 'source', label: $t('lab.viewer.source') }
            ]}
            bind:value={htmlView}
            ariaLabel={piece.name}
            variant="seg"
          />
        </div>
      {/if}
    </div>

    <ErrorText {error} />
    {#if partial}<p class="note">{$t('lab.viewer.partial')}</p>{/if}

    <div class="body">
      {#if kind === 'image'}
        <img class="img" src={raw} alt={piece.name} />
      {:else if kind === 'pdf'}
        <p class="lab-muted caption">{$t('lab.viewer.pdfHint')}</p>
        {#if pdfUrl}
          <iframe class="frame" src={pdfUrl} title={piece.name}></iframe>
        {:else if loading}
          <Skeleton height="12rem" />
        {/if}
      {:else if kind === 'binary'}
        <p class="note">{$t('lab.viewer.binary')}</p>
      {:else if loading || (text === null && !error)}
        <Skeleton height="12rem" />
      {:else if text !== null}
        {#if kind === 'html'}
          {#if htmlView === 'rendered'}
            <!-- No allow-scripts, no allow-same-origin: the page cannot run nor reach the app. -->
            <p class="lab-muted caption">{$t('lab.viewer.htmlNote')}</p>
            <iframe class="frame" sandbox="" srcdoc={text} title={piece.name}></iframe>
          {:else}
            <pre class="pre">{text}</pre>
          {/if}
        {:else if kind === 'markdown'}
          <!-- Escaped by renderMarkdown before any rule runs: only its own tags are emitted. -->
          <div class="lab-md md">{@html markdown}</div>
        {:else if sheet}
          {#if sheet.truncated}
            <p class="note">{$t('lab.viewer.rows', { shown: fmtNum(sheet.rows.length, 0), total: fmtNum(sheet.total, 0) })}</p>
          {/if}
          <div use:scrollCue={'.wrap'}>
            <div class="sheet">
              <Table {columns} rows={sheet.rows} rowKey={(_, i) => i}>
                {#snippet cell(row, col)}{cellText(row[Number(col.key)])}{/snippet}
              </Table>
            </div>
          </div>
        {:else if json !== undefined}
          <div class="tree"><JsonTree value={json} /></div>
        {:else}
          {#if kind === 'json' && !partial}<p class="note">{$t('lab.viewer.badJson')}</p>{/if}
          <pre class="pre">{text}</pre>
        {/if}
      {/if}
    </div>
  {/if}
  {#snippet footer()}
    {#if piece}
      <a class="btn" href={raw} download={piece.name}><Icon name="download" size={14} />{$t('lab.viewer.download')}</a>
    {/if}
  {/snippet}
</Modal>

<style>
  .meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .src {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    max-width: 100%;
    color: var(--text-link);
    font-size: var(--text-12);
    text-decoration: none;
  }
  .src span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .src:hover {
    text-decoration: underline;
  }
  .seg {
    margin-left: auto;
  }
  .note {
    margin: 0 0 var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
  .img {
    display: block;
    max-width: 100%;
    max-height: 70vh;
    margin: 0 auto;
    object-fit: contain;
  }
  .frame {
    width: 100%;
    height: min(70vh, calc(100vh - 260px));
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
  }
  .pre {
    margin: 0;
    max-height: 70vh;
    overflow: auto;
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .sheet {
    max-height: 70vh;
    overflow: auto;
  }
  /* Over the frame, not under it: the modal body fades at its bottom edge. */
  .caption {
    margin: 0;
  }
  .tree {
    max-height: 70vh;
    overflow: auto;
    padding: var(--space-2);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  /* The rest of the markdown look is the shared `.lab-md` (lab-v2.css). */
  .md {
    max-height: 70vh;
    overflow: auto;
  }
  .btn {
    text-decoration: none;
  }
</style>
