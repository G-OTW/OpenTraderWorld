<script module>
  // Modals stack in the order they open, not in DOM order: a confirm raised from inside
  // another modal has to paint over it wherever it sits in the markup.
  let openLayers = 0;
</script>

<script>
  import Icon from './Icon.svelte';
  import Tabs from './Tabs.svelte';
  import { t } from '$lib/i18n';

  // Reusable modal dialog, the one shell every dialog of the app is built on.
  // Follows ProjectSpecs/design/otw/otw-modals/MODALS.md (sizes, slots, keys).
  //
  // props:
  //   open (bindable), title, subtitle (one muted line under the title),
  //   size: 'sm' (S 440) | 'md' (M 640) | 'lg' (L 880) | 'wide' (XL 1080)
  //     | 'xl' (1400, wide data tables only),
  //   onclose, children, footer (right zone: Back, Cancel, Primary; `.foot-start` on a child
  //     still pushes it to the left), footerStart (left zone: Reset, help link),
  //   tabs + tab (bindable): a segmented control under the header, [{ id, label, badge?,
  //     count?, icon? }]; the body renders the active tab itself,
  //   onconfirm: what ⌘/Ctrl + ↵ does; without it the key clicks the footer's enabled
  //     primary button, if there is one,
  //   confirmHint: show "⌘ ↵ to confirm" in the footer (a string replaces "to confirm"),
  //   dirty: true when the form holds unsaved input. The backdrop then does nothing, and
  //     Esc or the close button ask to discard first. Left unset, typing in a field is
  //     enough to keep a backdrop click from closing (nothing is asked),
  //   variant: 'confirm' (a short question: plain footer, Cancel takes the initial focus
  //     when the primary is destructive),
  //   dismissible (false: neither the backdrop nor Escape closes, so a multi-step picker or
  //     an edit sheet is left only through its own Cancel),
  //   fit (kept for compatibility: every modal fits its content, capped by the viewport),
  //   head (a snippet that replaces the plain title in the header, for a dialog that wants an
  //     icon, a tag or a subtitle there; `title` still names it),
  //   shell (kept for compatibility: every modal gets the same shell).
  let {
    open = $bindable(false),
    title = '',
    subtitle = '',
    size = 'sm',
    dismissible = true,
    fit = false,
    onclose = () => {},
    onconfirm = null,
    confirmHint = false,
    dirty = undefined,
    variant = '',
    tabs = null,
    tab = $bindable(undefined),
    children,
    footer,
    footerStart,
    head,
    shell = false
  } = $props();

  const uid = $props.id();
  const titleId = `modal-title-${uid}`;

  let typed = $state(false);
  let asking = $state(false);
  const isDirty = $derived(dirty ?? typed);

  $effect(() => {
    if (open) return;
    typed = false;
    asking = false;
  });

  $effect(() => {
    if (tabs?.length && (tab === undefined || !tabs.some((x) => x.id === tab))) tab = tabs[0].id;
  });

  function close() {
    asking = false;
    open = false;
    onclose();
  }

  // Esc and the close button: an unsaved form asks first (only when the dialog says it is
  // dirty; typing alone does not ask).
  function requestClose() {
    if (dirty === true && !asking) {
      asking = true;
      queueMicrotask(() => box?.querySelector('.discard .keep')?.focus());
      return;
    }
    close();
  }

  let layer = $state(0);
  $effect(() => {
    if (!open) return;
    layer = ++openLayers;
    return () => (openLayers = Math.max(0, openLayers - 1));
  });

  // The backdrop closes only on a gesture that both starts and ends on the backdrop itself.
  // A click bubbling from a child, or a text selection dragged out of an input and released
  // over the backdrop, is not a request to close. Once something was typed it does nothing.
  let pressedBackdrop = false;

  function onBackdropDown(e) {
    pressedBackdrop = dismissible && e.target === e.currentTarget;
  }

  function onBackdropClick(e) {
    if (!pressedBackdrop || e.target !== e.currentTarget) return;
    pressedBackdrop = false;
    if (isDirty) return;
    close();
  }

  function onInput(e) {
    const el = e.target;
    if (!(el instanceof HTMLElement)) return;
    if (el.matches('input[type="search"], [role="combobox"]') || el.closest('[data-pristine]')) return;
    if (el.matches('input, textarea, select, [contenteditable="true"]')) typed = true;
  }

  function primaryButton() {
    const foot = box?.querySelector(':scope > .modal-foot');
    const inFoot = foot ? [...foot.querySelectorAll('button.primary:not(:disabled), button[type="submit"]:not(:disabled)')] : [];
    if (inFoot.length) return inFoot.at(-1);
    const body = box?.querySelectorAll('.modal-body button.primary:not(:disabled)');
    return body?.length === 1 ? body[0] : null;
  }

  function confirmKey() {
    if (onconfirm) return onconfirm();
    primaryButton()?.click();
  }

  function onKeydown(e) {
    if (e.key === 'Escape') {
      e.stopPropagation();
      if (asking) { asking = false; return; }
      if (dismissible) requestClose();
    } else if (e.key === 'Enter' && (e.metaKey || e.ctrlKey) && !e.defaultPrevented && !e.isComposing) {
      e.preventDefault();
      e.stopPropagation();
      confirmKey();
    } else if (e.key === 'Tab' && box) {
      const focusable = [...box.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')]
        .filter((el) => el.getClientRects().length && !el.closest('[inert]') && el.getAttribute('tabindex') !== '-1');
      if (!focusable.length) { e.preventDefault(); box.focus(); return; }
      const first = focusable[0], last = focusable.at(-1);
      if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
      else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
    }
  }

  let box = $state(null);
  let body = $state(null);

  // Initial focus: a field marked [data-autofocus], else the first field of the body, else
  // the first button (Cancel in a destructive confirm), else the dialog itself.
  function initialFocus() {
    const field = 'input:not([disabled]):not([type="hidden"]), textarea:not([disabled]), select:not([disabled])';
    // First match that is rendered (a hidden file input or a collapsed panel is skipped).
    const first = (root, sel) => [...(root?.querySelectorAll(sel) ?? [])].find((el) => el.getClientRects().length) ?? null;
    const confirmDanger = variant === 'confirm' && box.querySelector('.modal-foot button.danger');
    return (
      first(box, '[data-autofocus], [autofocus]') ??
      (confirmDanger ? first(box, '.modal-foot button:not(.danger):not([disabled])') : null) ??
      first(body, field) ??
      first(box, field) ??
      first(box, 'button:not(.x):not([disabled])') ??
      box
    );
  }

  $effect(() => {
    if (!open || !box) return;
    const opener = document.activeElement;
    const prevOverflow = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    let active = true;
    queueMicrotask(() => {
      if (!active) return;
      initialFocus().focus();
    });
    return () => {
      active = false;
      document.body.style.overflow = prevOverflow;
      queueMicrotask(() => { if (opener?.isConnected) opener.focus(); });
    };
  });

  // Body fades: 28px at the top or the bottom edge while content is hidden there.
  let fadeTop = $state(false);
  let fadeBottom = $state(false);
  function measureFades() {
    if (!body) return;
    const max = body.scrollHeight - body.clientHeight;
    fadeTop = body.scrollTop > 1;
    fadeBottom = max - body.scrollTop > 1;
  }
  $effect(() => {
    const el = body;
    if (!el) return;
    const ro = new ResizeObserver(measureFades);
    ro.observe(el);
    for (const child of el.children) ro.observe(child);
    const mo = new MutationObserver(() => {
      for (const child of el.children) ro.observe(child);
      measureFades();
    });
    mo.observe(el, { childList: true, subtree: true });
    measureFades();
    return () => {
      ro.disconnect();
      mo.disconnect();
    };
  });

  // Close: 120ms fade (none when motion is reduced).
  function fadeOut(node) {
    const reduced = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return { duration: 0 };
    return { duration: 120, css: (k) => `opacity: ${k}` };
  }

  const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="backdrop"
    class:shell
    style="z-index: calc(var(--z-modal) + {layer})"
    onpointerdown={onBackdropDown}
    onclick={onBackdropClick}
    role="presentation"
    out:fadeOut
  >
    <div
      bind:this={box}
      class="modal {size}"
      class:shell
      class:confirm={variant === 'confirm'}
      class:has-tabs={!!tabs?.length}
      role="dialog"
      aria-modal="true"
      aria-labelledby={title && !head ? titleId : undefined}
      aria-label={head ? title || undefined : title ? undefined : $t('common.dialog')}
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={onKeydown}
      oninput={onInput}
    >
      {#if title || head}
        <header class="modal-head" class:custom={!!head}>
          {#if head}
            <div class="head-main">{@render head()}</div>
          {:else}
            <div class="head-text">
              <h3 id={titleId}>{title}</h3>
              {#if subtitle}<p class="sub">{subtitle}</p>{/if}
            </div>
          {/if}
          <button type="button" class="x" onclick={() => (dismissible ? requestClose() : close())} aria-label={$t('common.close')}><Icon name="x" size={15} /></button>
        </header>
      {/if}
      {#if tabs?.length}
        <div class="modal-tabs">
          <Tabs {tabs} bind:value={tab} ariaLabel={title} />
        </div>
      {/if}
      <div class="body-wrap">
        <div class="modal-body" bind:this={body} onscroll={measureFades}>
          {@render children?.()}
        </div>
        <div class="fade top" class:on={fadeTop} aria-hidden="true"></div>
        <div class="fade bottom" class:on={fadeBottom} aria-hidden="true"></div>
      </div>
      {#if asking}
        <div class="discard" role="alertdialog" aria-label={$t('common.discardChanges')}>
          <span>{$t('common.discardChanges')}</span>
          <button type="button" class="ghost keep" onclick={() => (asking = false)}>{$t('common.keepEditing')}</button>
          <button type="button" class="primary danger" onclick={close}>{$t('common.discard')}</button>
        </div>
      {:else if footer || footerStart || confirmHint}
        <footer class="modal-foot">
          {#if footerStart || confirmHint}
            <div class="foot-left">
              {@render footerStart?.()}
              {#if confirmHint}
                <span class="kbd-hint"><kbd class="kb">{mac ? '⌘' : 'Ctrl'}</kbd><kbd class="kb">↵</kbd>{typeof confirmHint === 'string' ? confirmHint : $t('common.toConfirm')}</span>
              {/if}
            </div>
          {/if}
          {@render footer?.()}
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal); /* raised per open modal, see `layer` */
    display: flex;
    align-items: center;
    justify-content: center;
  }
  /* A modal is one restrained level above its workspace surface. */
  .modal {
    width: 100%;
    max-width: 440px;
    overflow-y: auto;
    /* No elastic bounce at the end of a scroll: under the blurred backdrop it repaints the
       blur and the dialog flashes for a frame. `contain` only stops the chaining and keeps the
       bounce, so it is `none` here and on the body that scrolls in a fixed-height dialog. */
    overscroll-behavior: none;
    outline: none;
  }
  .modal.md {
    max-width: 640px;
  }
  .modal.wide {
    max-width: 1080px;
  }
  /* For wide data tables: takes the viewport, minus the backdrop padding. */
  .modal.xl {
    max-width: 1400px;
  }
  /* Descendants keep the default `auto`. Any `overflow: hidden` box (a clipped card, a
     truncated name) is a scroll container that never scrolls, and with `none` on it a wheel
     gesture starting over it stops there instead of chaining to the body: the dialog looks
     frozen under the cursor. Inner lists chain up to the body, whose `none` ends the chain. */
  .modal-head {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-4);
    background: var(--surface-raised);
    border-bottom: var(--hairline) solid var(--border);
  }
  /* A custom head draws its own separation (the tab strip under it, say). */
  .modal-head.custom {
    align-items: flex-start;
    gap: var(--space-3);
    border-bottom: none;
    padding-bottom: var(--space-2);
  }
  .head-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .head-text {
    min-width: 0;
  }
  .modal-head h3 {
    color: var(--text);
    font-size: var(--fs-item-title);
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
    margin: 0;
  }
  .sub {
    margin: 2px 0 0;
    color: var(--muted);
    font-size: var(--text-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .x {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: var(--radius-sm);
  }
  .x:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .modal-tabs {
    padding: var(--space-3) var(--space-4) 0;
  }
  .modal-body {
    padding: var(--space-4);
  }
  .modal-foot {
    position: sticky;
    bottom: 0;
    z-index: 1;
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-4) var(--space-4);
    background: var(--surface-raised);
  }
  .foot-left {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    margin-right: auto;
    min-width: 0;
  }
  .modal-foot > :global(.foot-start) {
    margin-right: auto;
  }
  .kbd-hint {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--dim);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
  .kb {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 20px;
    height: 20px;
    padding: 0 var(--space-1);
    border-radius: 5px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--border-control);
    color: var(--muted);
    font-family: var(--mono);
    font-size: 10.5px;
  }
  .discard {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border-top: var(--hairline) solid var(--border);
    background: var(--surface-2);
  }
  .discard span {
    margin-right: auto;
    font-weight: var(--fw-medium);
  }

  /* ───────────── Design V2 (MODALS.md): every modal, `shell` or not ───────────── */

  /* Scrim: ink at 46% (60% dark) with a 3px blur. */
  :global(:root) .backdrop {
    background: var(--scrim);
    backdrop-filter: blur(3px);
    -webkit-backdrop-filter: blur(3px);
    padding: var(--space-8) var(--space-4);
  }
  /* Surface: radius 20, no frame, height fits the content up to 100vh − 64px; only the body
     scrolls. Width = min(size, 100vw − 32px), from the backdrop padding. */
  :global(:root) .modal {
    display: flex;
    flex-direction: column;
    height: auto;
    max-height: calc(100dvh - 2 * var(--space-8));
    overflow: hidden;
    border: none;
    border-radius: var(--radius-modal);
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--shadow-modal);
    animation: rise 160ms var(--ease-out);
  }
  :global(:root) .modal.lg {
    max-width: 880px;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  /* Header: 20 20 16 24, title 17/600, one muted subtitle line, no divider. */
  :global(:root) .modal .modal-head,
  :global(:root) .modal .modal-head.custom {
    position: static;
    flex: 0 0 auto;
    align-items: flex-start;
    gap: var(--space-3);
    padding: 20px 20px var(--space-4) var(--space-6);
    border-bottom: none;
    background: transparent;
  }
  :global(:root) .modal .modal-head h3 {
    padding-top: var(--space-1);
    color: var(--text-primary);
    font-size: 17px;
    font-weight: var(--weight-semibold);
    letter-spacing: -0.01em;
    line-height: 1.3;
  }
  :global(:root) .modal .sub {
    margin-top: 3px;
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  :global(:root) .modal .x {
    flex: 0 0 32px;
    width: 32px;
    height: 32px;
    margin-left: auto;
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :global(:root) .modal .x:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  :global(:root) .modal .x:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  /* Tabs: a full-width segmented control right under the header. */
  :global(:root) .modal .modal-tabs {
    flex: 0 0 auto;
    padding: 0 var(--space-6) var(--space-1);
  }
  /* Body: 0 24 20, the only scroller, with 28px fades at a hidden edge. */
  :global(:root) .modal .body-wrap {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1 1 auto;
    min-height: 0;
  }
  :global(:root) .modal .modal-body {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: none;
    padding: 0 var(--space-6) 20px;
    --control-h: 40px;
  }
  :global(:root) .modal.has-tabs .modal-body {
    padding-top: var(--space-4);
  }
  .fade {
    position: absolute;
    left: 0;
    right: 0;
    height: 28px;
    pointer-events: none;
    opacity: 0;
    transition: opacity var(--dur-fast) ease;
  }
  .fade.top {
    top: 0;
    background: linear-gradient(var(--bg-surface), transparent);
  }
  .fade.bottom {
    bottom: 0;
    background: linear-gradient(transparent, var(--bg-surface));
  }
  .fade.on {
    opacity: 1;
  }
  /* Footer: sunken, hairline on top, always visible; left zone tools, right zone actions. */
  :global(:root) .modal .modal-foot {
    position: static;
    flex: 0 0 auto;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: 14px 20px 14px var(--space-6);
    border-top: none;
    background: var(--bg-sunken);
    box-shadow: inset 0 1px 0 var(--border);
  }
  /* Actions a form keeps in the body (the form owns its submit): `.modal-actions` on that row
     draws it as the sticky footer, pinned to the bottom edge of the body. */
  :global(:root) .modal .modal-body :global(.modal-actions) {
    position: sticky;
    bottom: -20px;
    z-index: 2;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    margin: 20px calc(-1 * var(--space-6)) -20px;
    padding: 14px 20px 14px var(--space-6);
    border: none;
    background: var(--bg-sunken);
    box-shadow: inset 0 1px 0 var(--border);
  }
  :global(:root) .modal .modal-body :global(.modal-actions > .foot-start) {
    margin-right: auto;
  }
  :global(:root) .modal:has(:global(.modal-actions)) .fade.bottom {
    display: none;
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(:is(button.primary, button.ghost, button.danger, .btn)) {
    height: 36px;
    padding: 0 var(--space-3);
    border-radius: 10px;
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button.ghost) {
    border: none;
    background: transparent;
    color: var(--text-secondary);
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button.ghost:hover:not(:disabled)) {
    background: var(--bg-kbd);
    color: var(--text-primary);
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button.primary:not(.danger)) {
    border: none;
    background: var(--primary);
    color: var(--primary-fg);
  }
  /* Disabled until the form is valid: the fill stays, dimmed. */
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button:disabled) {
    opacity: 0.45;
    cursor: not-allowed;
  }
  /* Destructive primary: filled in the down colour, the label is the verb. */
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button.primary.danger) {
    border: none;
    background: var(--down);
    color: var(--bg-surface);
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button.primary.danger:hover:not(:disabled)) {
    background: color-mix(in srgb, var(--down) 88%, var(--text-primary));
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button[aria-busy='true']) {
    cursor: progress;
  }
  :global(:root) .modal :global(:is(.modal-foot, .modal-actions)) :global(button[aria-busy='true']::before) {
    content: '';
    width: 12px;
    height: 12px;
    margin-right: var(--space-2);
    border: 1.5px solid currentColor;
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  :global(:root) .modal .kbd-hint {
    margin-left: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) .modal .kb {
    background: var(--bg-surface);
    box-shadow: 0 0 0 1px var(--border);
    color: var(--text-secondary);
    font-family: var(--font-mono);
  }
  :global(:root) .modal .discard {
    flex: 0 0 auto;
    padding: 14px 20px 14px var(--space-6);
    border-top: none;
    background: var(--warn-bg);
    color: var(--warn);
    box-shadow: inset 0 1px 0 var(--border);
  }
  :global(:root) .modal .discard :global(button) {
    height: 36px;
    border-radius: 10px;
  }
  :global(:root) .modal .discard :global(button.primary.danger) {
    border: none;
    background: var(--down);
    color: var(--bg-surface);
  }
  /* A confirm: the question and its two buttons, no sunken band. */
  :global(:root) .modal.confirm .modal-foot {
    padding-top: var(--space-1);
    background: transparent;
    box-shadow: none;
  }
  :global(:root) .modal.confirm .modal-body {
    padding-bottom: var(--space-4);
  }
  /* Below 640px: a full-height sheet from the bottom, same slots, 16px padding. */
  @media (max-width: 639px) {
    :global(:root) .backdrop {
      align-items: flex-end;
      padding: max(var(--space-3), env(safe-area-inset-top)) 0 0;
    }
    :global(:root) .modal,
    :global(:root) .modal:is(.sm, .md, .lg, .wide, .xl) {
      max-width: none;
      height: 100%;
      max-height: none;
      border-radius: var(--radius-modal) var(--radius-modal) 0 0;
      animation: sheet 200ms var(--ease-out);
    }
    :global(:root) .modal .modal-head,
    :global(:root) .modal .modal-head.custom {
      padding: var(--space-4) var(--space-3) var(--space-3) var(--space-4);
    }
    :global(:root) .modal .x {
      flex-basis: 44px;
      width: 44px;
      height: 44px;
    }
    :global(:root) .modal .modal-tabs {
      padding: 0 var(--space-4) var(--space-1);
    }
    :global(:root) .modal .modal-body {
      padding: 0 var(--space-4) var(--space-4);
    }
    :global(:root) .modal .modal-body :global(.modal-actions) {
      bottom: calc(-1 * var(--space-4));
      margin: var(--space-4) calc(-1 * var(--space-4)) calc(-1 * var(--space-4));
      padding: var(--space-3) var(--space-4) max(var(--space-3), env(safe-area-inset-bottom));
    }
    :global(:root) .modal .modal-foot,
    :global(:root) .modal .discard {
      padding: var(--space-3) var(--space-4) max(var(--space-3), env(safe-area-inset-bottom));
    }
    .kbd-hint {
      display: none;
    }
  }
  @keyframes sheet {
    from {
      transform: translateY(24px);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .modal {
      animation: none !important;
    }
  }
</style>
