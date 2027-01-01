<script>
  // Frame for a single dashboard widget: a titled card that lazy-loads the widget's own
  // component from the registry. Every widget gets the same two corner affordances — the
  // overflow control that opens its configuration, and a link to the module it previews —
  // plus an icon and a title. The pair is always present but drawn a rank below the data,
  // brightening on approach, so a grid of widgets still reads as figures rather than as a
  // field of buttons. The body scrolls internally so a widget never breaks the grid.
  import Icon from '$lib/ui/Icon.svelte';
  import { moduleById } from '$lib/modules/registry';
  import { widgetByType, widgetVariant, widgetText } from './registry.js';
  import { t } from '$lib/i18n';
  import { privacy } from '$lib/theme/privacy.svelte.js';
  import { setContext } from 'svelte';
  import { FRAME_KEY } from './frame.js';
  import {
    HEIGHT_ROWS,
    ROWS_HEIGHT,
    SIZE_ORDER,
    SIZE_PRESETS,
    V2_GRID_GAP,
    V2_ROW_UNIT,
    sizeTier
  } from '../layout.js';

  let {
    item,          // { id, type, span, config } — config is bindable via item
    editing = false,
    onconfig = null, // () => void, open config editor (edit mode)
    onremove = null, // () => void, remove this widget (edit mode)
    onresize = null  // ({ span, height }) => void, V2 edit chrome: size badge and handle
  } = $props();

  // ── Design V2 widget contract (DESIGN.md §4) ────────────────────────────────────
  // Header (title, context meta, market-closed chip, actions), body, optional footer
  // for stale data; sizes S/M/L/XL from the row count; the display model; edit chrome
  // (grip, size badge, resize handle).
  const heightKey = $derived(item.config?.height ?? 'standard');
  const tier = $derived(sizeTier(heightKey));
  const rows = $derived(HEIGHT_ROWS[heightKey] ?? 3);
  // What a widget may tell its frame. A widget writes every key it owns on each run, so
  // nothing from a previous variant lingers.
  //   meta:   context next to the title ("8 assets", "$66,031")
  //   closed: the home exchange is closed and the figures are the last close
  //   stale:  { text, warn } the data's as-of line; warn when it is too old
  const chrome = $state({ meta: '', closed: false, stale: null });

  // Retry from any widget's error state: remount the widget, which re-runs every load it
  // owns.
  let reloadKey = $state(0);
  function retry() {
    chrome.meta = '';
    chrome.closed = false;
    chrome.stale = null;
    reloadKey += 1;
  }

  const def = $derived(widgetByType(item.type));
  const mod = $derived(def?.moduleId ? moduleById(def.moduleId) : null);
  const referenceTypes = new Set([
    'wealth', 'subscriptions', 'watchlists', 'goals', 'todos',
    'time', 'routines', 'mindset', 'remindme-stats', 'mailbox',
    'resources', 'agent', 'agent-stats', 'backtest', 'automator', 'editor',
    'calendar', 'findb', 'histdata', 'quant', 'fundamentals', 'webhooks',
    'news', 'economics', 'prompts', 'community-docs', 'histviz', 'mportfolios'
  ]);
  const isReferenceWidget = $derived(referenceTypes.has(item.type));
  const activeVariant = $derived(widgetVariant(def, item.config));
  // Display model: one of the variant's declared `models`, else none.
  const models = $derived(activeVariant?.models ?? []);
  const model = $derived(
    models.find((m) => m.id === item.config?.model)?.id ?? models[0]?.id ?? null
  );

  // Size badge: cycles the S/M/L/XL presets. Free sizes come from the handle.
  function nextSize() {
    const at = SIZE_ORDER.indexOf(tier);
    onresize?.(SIZE_PRESETS[SIZE_ORDER[(at + 1) % SIZE_ORDER.length]]);
  }

  // Resize handle: columns from the card's own width and span, rows from the V2 row unit.
  // Applied on release; the badge previews the size meanwhile.
  let root = $state(null);
  let preview = $state(null); // { span, rows } while dragging
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  function startResize(e) {
    if (!onresize || !root) return;
    e.preventDefault();
    e.stopPropagation();
    const box = root.getBoundingClientRect();
    const span = item.span || 4;
    const col = (box.width - (span - 1) * V2_GRID_GAP) / span;
    const x0 = e.clientX;
    const y0 = e.clientY;
    const move = (ev) => {
      preview = {
        span: clamp(Math.round((box.width + ev.clientX - x0 + V2_GRID_GAP) / (col + V2_GRID_GAP)), 1, 12),
        rows: clamp(Math.round((box.height + ev.clientY - y0 + V2_GRID_GAP) / (V2_ROW_UNIT + V2_GRID_GAP)), 2, 5)
      };
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      if (preview) onresize({ span: preview.span, height: ROWS_HEIGHT[preview.rows] });
      preview = null;
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }
  const shownSpan = $derived(preview?.span ?? item.span);
  const shownRows = $derived(preview?.rows ?? rows);
  const shownTier = $derived(preview ? sizeTier(ROWS_HEIGHT[preview.rows]) : tier);
  // Every widget names the data presentation it's showing (e.g. "Cash vs invested"),
  // not just its owning module. Only the reference cards additionally get the
  // card-specific subtitle/tone below.
  const title = $derived(
    item.config?.title?.trim() ||
      widgetText($t, def, activeVariant, 'label') ||
      widgetText($t, def, null, 'label') ||
      $t('dashboard.widgets.shell.widget')
  );
  const subtitle = $derived(isReferenceWidget ? widgetText($t, def, activeVariant, 'subtitle') : '');

  // What the frame shares with WidgetState and the chart parts below it: the size tier
  // (parts draw less at S), the retry, and the module an empty widget invites to.
  setContext(FRAME_KEY, {
    get size() { return tier; },
    get moduleHref() { return mod?.base ?? null; },
    get moduleName() { return mod?.name ?? ''; },
    // The card element and its forced theme: a canvas palette reads its tokens off `el`.
    get el() { return root; },
    get theme() { return scope; },
    retry
  });
  const tone = $derived(isReferenceWidget ? activeVariant?.tone ?? 'blue' : '');
  // The global privacy eye blurs the figures, never the chrome: the widget keeps its
  // title and tools so the dashboard stays navigable with the data screened off.
  // A section heading carries no data, so it is left alone.
  const masked = $derived(privacy.hidden && item.type !== 'text');
  // Per-widget theme: 'light' / 'dark' put the card in that token scope whatever the app
  // theme; absent follows the app.
  const scope = $derived(
    item.config?.theme === 'light' || item.config?.theme === 'dark' ? item.config.theme : null
  );


  // Lazily resolve the widget component.
  let Comp = $state(null);
  let loadErr = $state('');
  $effect(() => {
    if (!def) {
      loadErr = $t('dashboard.widgets.shell.unknown', { type: item.type });
      return;
    }
    let alive = true;
    def
      .loader()
      .then((m) => {
        if (alive) Comp = m.default;
      })
      .catch((e) => {
        if (alive) loadErr = e.message;
      });
    return () => (alive = false);
  });
</script>

<div
  bind:this={root}
  class="widget otw-widget v2"
  class:otw-scope-light={scope === 'light'}
  class:otw-scope-dark={scope === 'dark'}
  class:editing
  class:reference-widget={isReferenceWidget}
  class:section-heading={item.type === 'text' && item.config?.height === 'title'}
  data-widget-type={isReferenceWidget ? item.type : undefined}
  data-widget-tone={tone || undefined}
>
  <header class="whead">
    {#if editing}
      <span class="wgrip" aria-hidden="true"><Icon name="grip-vertical" size={14} /></span>
    {/if}
    <span class="wtitle">
      <span class="wicon"><Icon name={def?.icon ?? 'grid'} size={isReferenceWidget ? 17 : 15} /></span>
      <span class="wtitle-copy">
        <span class="wtxt">{title}</span>
        {#if chrome.meta}
          <span class="wsubtitle">{chrome.meta}</span>
        {:else if subtitle}
          <span class="wsubtitle">{subtitle}</span>
        {/if}
      </span>
      {#if chrome.closed && !editing}
        <span class="wclosed">{$t('dashboard.widgets.shell.marketClosed')}</span>
      {/if}
    </span>
    {#if editing && onresize}
      <button
        class="wsize"
        type="button"
        title={$t('dashboard.widgets.shell.sizeHint')}
        aria-label={$t('dashboard.widgets.shell.sizeLabel', { size: shownTier, cols: shownSpan, rows: shownRows })}
        onclick={nextSize}
      >{shownTier} · {shownSpan}×{shownRows}</button>
    {/if}
    <span class="wtools">
      {#if editing}
        {#if onconfig}
          <button class="wbtn configure" title={$t('dashboard.widgets.shell.configure')} aria-label={$t('dashboard.widgets.shell.configure')} aria-haspopup="dialog" onclick={onconfig}><Icon name="more-horizontal" size={16} /></button>
        {/if}
        {#if onremove}
          <button class="wbtn danger" title={$t('dashboard.widgets.shell.remove')} onclick={onremove}><Icon name="x" size={14} /></button>
        {/if}
      {:else}
        {#if onconfig}
          <button class="wbtn configure" title={$t('dashboard.widgets.shell.configure')} aria-label={$t('dashboard.widgets.shell.configure')} aria-haspopup="dialog" onclick={onconfig}><Icon name="more-horizontal" size={16} /></button>
        {/if}
        {#if mod}
          <a class="wbtn" href={mod.base} title={$t('dashboard.widgets.shell.open', { name: mod.name })}><Icon name="external-link" size={14} /></a>
        {/if}
      {/if}
    </span>
  </header>

  <div class="wbody" class:noscroll={editing} class:masked aria-hidden={masked || undefined}>
    {#if loadErr}
      <p class="werr">{loadErr}</p>
    {:else if Comp}
      {#key reloadKey}
        <Comp {item} {editing} onconfigure={onconfig} size={tier} {model} {chrome} />
      {/key}
    {:else}
      <p class="wmuted">…</p>
    {/if}
  </div>

  {#if chrome.stale && !editing}
    <footer class="wfoot" class:warn={chrome.stale.warn}>
      {#if chrome.stale.warn}<Icon name="alert-triangle" size={13} />{/if}
      <span>{chrome.stale.text}</span>
    </footer>
  {/if}

  {#if editing && onresize}
    <!-- Pointer-only: the size badge is the keyboard path. Stops the dnd zone from
         reading the press as the start of a move. -->
    <span
      class="wresize"
      aria-hidden="true"
      onpointerdown={startResize}
      onmousedown={(e) => e.stopPropagation()}
      ontouchstart={(e) => e.stopPropagation()}
    ></span>
  {/if}
</div>

<style>
  .widget {
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border: var(--hairline) solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: none;
    height: 100%;
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
    transition: border-color var(--dur-fast) var(--ease);
  }
  .widget.editing {
    cursor: grab;
  }
  /* Privacy screen: the body stays laid out (nothing reloads when it comes back) but is
     blurred out and inert, so no figure is legible and nothing inside can be clicked. */
  .wbody.masked {
    filter: blur(9px);
    opacity: 0.5;
    pointer-events: none;
    user-select: none;
  }
  .widget:hover {
    border-color: var(--border-strong);
  }
  /* Dashboard layout uses title-height text widgets as section dividers. They retain the
     same lazy widget contract, but should read as hierarchy rather than as an empty card. */
  .widget.section-heading {
    min-height: 34px;
    background: transparent;
    border-color: transparent;
    border-radius: 0;
    box-shadow: none;
    overflow: visible;
  }
  .whead {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: 13px var(--space-4) 0;
    border-bottom: 0;
    flex-shrink: 0;
    min-width: 0;
  }
  .section-heading .whead {
    min-height: 34px;
    padding: 0 2px;
    border-bottom: 0;
  }
  /* A section heading is a label for the row beneath it, not a widget with a name. */
  .section-heading .wtitle {
    color: var(--dim);
    font-size: 10px;
    font-weight: var(--fw-medium);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .section-heading .wtitle :global(svg) {
    color: var(--faint);
  }
  .section-heading .wbody {
    display: none;
  }
  .wtitle {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    color: var(--text);
    font-weight: var(--fw-medium);
    font-size: var(--fs-item-title);
    letter-spacing: 0.01em;
    line-height: var(--lh-tight);
  }
  .wicon {
    display: inline-flex;
    flex-shrink: 0;
  }
  .wtitle-copy {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  /* The icon identifies the owning module; it is orientation, not decoration, so it
     stays a rank below the title it labels. */
  .wtitle :global(svg) {
    color: var(--faint);
    flex-shrink: 0;
  }
  /* Widgets 01–27 use the supplied reference language: a small coloured orientation
     tile, precise title, and a quiet explanatory second line. Other modules deliberately
     keep the neutral shell until their own reference pass. */
  .reference-widget .whead {
    padding: var(--space-4) var(--space-4) 0;
  }
  /* The supplied compact cards are deliberately taller than OTW's old 150px utility
     tile: the second header line and a meaningful chart/donut need room to breathe.
     This is scoped to the reference ports, leaving the remaining legacy widgets
     at their current density until they receive their own visual pass. */
  .reference-widget {
    min-height: 184px;
  }
  .reference-widget .wtitle {
    gap: 11px;
    font-size: var(--text-14);
    font-weight: 650;
    letter-spacing: -0.02em;
  }
  .reference-widget .wtxt {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    white-space: normal;
  }
  .reference-widget .wicon {
    width: 36px;
    height: 36px;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-md);
    color: var(--text-link);
    background: var(--accent-soft);
  }
  .reference-widget[data-widget-tone='green'] .wicon {
    color: var(--green);
    background: var(--positive-soft);
  }
  .reference-widget[data-widget-tone='amber'] .wicon {
    color: var(--amber-text, var(--amber));
    background: var(--warning-soft);
  }
  .reference-widget[data-widget-tone='red'] .wicon {
    color: var(--red);
    background: var(--negative-soft);
  }
  .reference-widget .wtitle :global(svg),
  .reference-widget:hover .wtitle :global(svg) {
    color: currentColor;
  }
  .wsubtitle {
    overflow: hidden;
    color: var(--dim);
    font-size: 10px;
    font-weight: var(--fw-normal);
    letter-spacing: 0;
    line-height: 1.15;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .widget:hover .wtitle :global(svg) {
    color: var(--dim);
  }
  .wtxt {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .wtools {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
    /* Present at rest, quiet enough not to compete with the figures beside them. */
    opacity: 0.5;
    transition: opacity var(--dur-fast) var(--ease);
  }
  .widget:hover .wtools,
  .widget.editing .wtools,
  .wtools:focus-within {
    opacity: 1;
  }
  @media (hover: none) {
    .wtools {
      opacity: 1;
    }
  }
  .wbtn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: var(--radius-sm);
    border: 0;
    background: transparent;
    color: var(--dim);
    cursor: pointer;
    text-decoration: none;
    transition: color var(--dur-fast) var(--ease), background-color var(--dur-fast) var(--ease);
  }
  .wbtn:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  /* The config affordance reads as accent only once you reach for it: a permanent blue
     chip on every widget turns the grid into a field of buttons. */
  .wbtn.configure:hover {
    color: var(--text-link);
    background: var(--accent-soft);
  }
  .wbtn:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .wbtn.danger:hover {
    color: var(--red-ink);
    background: var(--negative-soft);
  }
  .wbody {
    flex: 1;
    min-height: 0;
    /* Widget content adapts to the card it was given, not to the viewport: a body that
       stacks two halves at a third of the page puts them side by side at full width.
       Named so a widget's own rule can query `widget` without matching some other
       container that happens to sit between them. */
    container-type: inline-size;
    container-name: widget;
    overflow-y: auto;
    overflow-x: hidden;
    /* Scroll the widget first, then chain to the page once it hits its end. */
    overscroll-behavior: auto;
    scrollbar-gutter: stable;
    padding: var(--w-pad-top) var(--space-4) var(--space-4);
    /* Widget primitives bleed their hairlines and hover bands to this padding edge. */
    --w-bleed: var(--space-4);
    --w-pad-top: 12px;
  }
  .reference-widget .wbody {
    --w-pad-top: 14px;
  }
  .wbody.noscroll {
    overflow: hidden;
    pointer-events: none;
  }
  .werr {
    color: var(--red-ink);
    font-size: var(--text-sm);
  }
  .wmuted {
    color: var(--faint);
    font-size: var(--text-sm);
  }
  @media (max-width: 767px) {
    .widget { height: auto; overflow: visible; }
    .whead { align-items: flex-start; }
    .wtxt, .wsubtitle, .reference-widget .wtxt {
      display: block;
      overflow: visible;
      white-space: normal;
      overflow-wrap: anywhere;
      text-overflow: clip;
      -webkit-line-clamp: unset;
      line-clamp: unset;
    }
    .wtitle { overflow: visible; white-space: normal; overflow-wrap: anywhere; }
    .wbody {
      flex: none;
      min-height: auto;
      max-width: 100%;
      overflow-x: auto;
      overflow-y: visible;
      scrollbar-gutter: auto;
    }
  }
  /* ── Design V2 frame (DESIGN.md §4) ──────────────────────────────────────────
     Surface with the hairline ring, 44px header (title 14/600 and its context meta,
     no module icon), body, optional footer. Edit chrome: grip, size badge, handle. */
  .widget.v2 {
    position: relative;
    border: none;
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
  }
  .widget.v2.section-heading {
    background: transparent;
    box-shadow: none;
  }
  .widget.v2.reference-widget {
    min-height: 0;
  }
  .widget.v2 .whead,
  .widget.v2.reference-widget .whead {
    min-height: var(--widget-header-h);
    padding: 0 calc(var(--space-3) + 2px);
  }
  .widget.v2 .whead {
    justify-content: flex-start;
  }
  .widget.v2 .wtitle {
    flex: 1;
  }
  .widget.v2 .wicon {
    display: none;
  }
  .widget.v2 .wtitle,
  .widget.v2.reference-widget .wtitle {
    gap: var(--space-2);
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
  }
  .widget.v2 .wtitle-copy {
    flex-direction: row;
    align-items: baseline;
    gap: var(--space-2);
    overflow: hidden;
  }
  /* One line in the 44px header: the meta gives way first, then the title truncates. */
  .widget.v2 .wtxt,
  .widget.v2.reference-widget .wtxt {
    display: block;
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    -webkit-line-clamp: unset;
    line-clamp: unset;
  }
  .widget.v2 .wsubtitle {
    flex: 0 1000 auto;
    min-width: 0;
    color: var(--text-muted);
    font-size: var(--text-12);
    font-weight: var(--weight-regular);
    line-height: inherit;
  }
  .widget.v2 .wbody,
  .widget.v2.reference-widget .wbody {
    padding: 0 calc(var(--space-3) + 2px) calc(var(--space-3) + 2px);
    --w-bleed: calc(var(--space-3) + 2px);
    --w-pad-top: 0px;
  }
  .wclosed {
    flex-shrink: 0;
    padding: 0 6px;
    border-radius: var(--radius-sm);
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
  }
  .wfoot {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
    min-height: 32px;
    padding: 0 calc(var(--space-3) + 2px);
    box-shadow: inset 0 1px 0 var(--border-subtle);
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .wfoot.warn {
    background: var(--warn-bg);
    color: var(--warn);
  }
  .wgrip {
    display: inline-flex;
    flex-shrink: 0;
    color: var(--text-muted);
    cursor: grab;
  }
  .wsize {
    flex-shrink: 0;
    height: 20px;
    padding: 0 6px;
    border: none;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    cursor: pointer;
  }
  .wsize:hover {
    background: var(--bg-selected);
    color: var(--text-primary);
  }
  .wresize {
    position: absolute;
    right: 5px;
    bottom: 5px;
    width: 10px;
    height: 10px;
    border-radius: 3px;
    background: var(--otw-teal);
    cursor: nwse-resize;
    touch-action: none;
  }
</style>
