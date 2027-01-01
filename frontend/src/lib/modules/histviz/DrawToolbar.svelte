<script>
  // The drawing rail, pinned to the left of the chart the way every charting tool puts it.
  // The active tool and the current selection live with the chart. One button per group arms
  // the tool last used in it, the arrow beside it opens the others; starred tools get a
  // button of their own on top. Both lists are kept with the chart settings.
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import { DRAW_GROUPS, DRAW_TOOLS, drawTool } from './drawings.js';

  let {
    tool = $bindable('cursor'),
    magnet = $bindable(false),
    hidden = $bindable(false),
    count = 0,
    hasSelection = false,
    /** Starred tool ids, and the tool last used in each group ({ group: id }). */
    favorites = [],
    last = {},
    /** Save either list: ({ drawFavorites } | { drawLast }). */
    onprefs,
    ondelete,
    onclear,
    onundo
  } = $props();

  const toolsOf = (group) => DRAW_TOOLS.filter((d) => d.group === group);
  const starred = $derived(DRAW_TOOLS.filter((d) => d.group && favorites.includes(d.id)));
  /** The tool a group's button arms. */
  const faceOf = (group) => toolsOf(group).find((d) => d.id === last[group]) ?? toolsOf(group)[0];

  let menu = $state(null); // { group, left, top }: the open flyout, in viewport pixels
  let menuEl = $state(null);
  let opener = null;

  function pick(d) {
    tool = d.id;
    menu = null;
    if (last[d.group] !== d.id) onprefs?.({ drawLast: { ...last, [d.group]: d.id } });
  }

  function star(id) {
    onprefs?.({
      drawFavorites: favorites.includes(id) ? favorites.filter((x) => x !== id) : [...favorites, id]
    });
  }

  const ROW_PX = 32;
  function toggleMenu(e, group) {
    if (menu?.group === group) {
      menu = null;
      return;
    }
    opener = e.currentTarget;
    const box = opener.closest('.group').getBoundingClientRect();
    // Fixed, as the rail's dock clips what overflows it. Kept inside the window.
    const height = toolsOf(group).length * ROW_PX + 12;
    menu = {
      group,
      left: box.right + 6,
      top: Math.max(8, Math.min(box.top, window.innerHeight - height - 8))
    };
    requestAnimationFrame(() => menuEl?.querySelector('.row-pick')?.focus());
  }

  function onMenuKey(e) {
    if (e.key === 'Escape') {
      menu = null;
      opener?.focus();
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      const rows = [...menuEl.querySelectorAll('.row-pick')];
      const at = rows.indexOf(document.activeElement);
      rows[(at + (e.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length]?.focus();
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

{#snippet toolButton(d)}
  <button
    type="button"
    class="tool"
    class:on={tool === d.id}
    title={$t(d.labelKey)}
    aria-label={$t(d.labelKey)}
    aria-pressed={tool === d.id}
    onclick={() => pick(d)}
  >
    <Icon name={d.icon} size={15} />
  </button>
{/snippet}

<div class="rail" role="toolbar" aria-label={$t('histviz.draw.title')}>
  <button
    type="button"
    class="tool"
    class:on={tool === 'cursor'}
    title={$t('histviz.draw.cursor')}
    aria-label={$t('histviz.draw.cursor')}
    aria-pressed={tool === 'cursor'}
    onclick={() => (tool = 'cursor')}
  >
    <Icon name="cursor" size={15} />
  </button>

  {#if starred.length}
    <span class="sep" aria-hidden="true"></span>
    {#each starred as d (d.id)}
      {@render toolButton(d)}
    {/each}
    <span class="sep" aria-hidden="true"></span>
  {/if}

  {#each DRAW_GROUPS as g (g.id)}
    <div class="group" use:clickOutside={() => menu?.group === g.id && (menu = null)}>
      {@render toolButton(faceOf(g.id))}
      <button
        type="button"
        class="more"
        class:on={menu?.group === g.id}
        title={$t(g.labelKey)}
        aria-label={$t(g.labelKey)}
        aria-haspopup="true"
        aria-expanded={menu?.group === g.id}
        onclick={(e) => toggleMenu(e, g.id)}
      >
        <Icon name="chevron-right" size={10} />
      </button>
      {#if menu?.group === g.id}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="flyout"
          bind:this={menuEl}
          style:left="{menu.left}px"
          style:top="{menu.top}px"
          onkeydown={onMenuKey}
        >
          {#each toolsOf(g.id) as d (d.id)}
            {@const fav = favorites.includes(d.id)}
            <div class="row" class:on={tool === d.id}>
              <button type="button" class="row-pick" onclick={() => pick(d)}>
                <Icon name={d.icon} size={15} />
                <span>{$t(d.labelKey)}</span>
              </button>
              <button
                type="button"
                class="row-star"
                class:on={fav}
                aria-pressed={fav}
                title={$t(fav ? 'histviz.draw.unpin' : 'histviz.draw.pin')}
                aria-label={`${$t(fav ? 'histviz.draw.unpin' : 'histviz.draw.pin')}: ${$t(d.labelKey)}`}
                onclick={() => star(d.id)}
              >
                <Icon name="star" size={12} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/each}

  <span class="sep" aria-hidden="true"></span>

  <!-- Magnet: anchors land on the nearest O/H/L/C instead of wherever the cursor was. -->
  <button
    type="button"
    class="tool"
    class:on={magnet}
    aria-pressed={magnet}
    title={$t('histviz.draw.magnet')}
    aria-label={$t('histviz.draw.magnet')}
    onclick={() => (magnet = !magnet)}
  >
    <Icon name="magnet" size={15} />
  </button>
  <button
    type="button"
    class="tool"
    class:on={hidden}
    aria-pressed={hidden}
    title={hidden ? $t('histviz.draw.show') : $t('histviz.draw.hide')}
    aria-label={hidden ? $t('histviz.draw.show') : $t('histviz.draw.hide')}
    onclick={() => (hidden = !hidden)}
  >
    <Icon name={hidden ? 'eye-off' : 'eye'} size={15} />
  </button>

  <span class="sep" aria-hidden="true"></span>

  <!-- Undo: drops the shape drawn last, the same thing Ctrl/Cmd+Z does on the chart. -->
  <button
    type="button"
    class="tool"
    disabled={!count}
    title={$t('histviz.draw.undo')}
    aria-label={$t('histviz.draw.undo')}
    onclick={() => onundo?.()}
  >
    <Icon name="undo" size={15} />
  </button>
  <button
    type="button"
    class="tool danger"
    disabled={!hasSelection}
    title={$t('histviz.draw.remove')}
    aria-label={$t('histviz.draw.remove')}
    onclick={() => ondelete?.()}
  >
    <Icon name="trash" size={14} />
  </button>
  <button
    type="button"
    class="tool danger"
    disabled={!count}
    title={$t('histviz.draw.clear')}
    aria-label={$t('histviz.draw.clear')}
    onclick={() => onclear?.()}
  >
    <Icon name="x" size={15} />
    {#if count}<span class="badge">{count}</span>{/if}
  </button>
</div>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: var(--space-2) 3px;
    border-right: 1px solid var(--border);
    background: var(--surface);
    flex: none;
    /* A short window or a long list of pinned tools scrolls instead of squeezing the buttons. */
    max-height: 100%;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .tool {
    flex: none;
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    transition: color 0.12s ease, background-color 0.12s ease, border-color 0.12s ease;
  }
  .group {
    position: relative;
    display: flex;
    align-items: center;
    flex: none;
    /* The arrow hangs on the right: the same room on the left keeps the icons in one column. */
    padding-left: 12px;
  }
  .more {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 12px;
    height: 28px;
    padding: 0;
    background: transparent;
    border: none;
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
  }
  .more:hover,
  .more.on {
    background: var(--surface-2);
    color: var(--text);
  }
  .flyout {
    position: fixed;
    z-index: var(--z-dropdown);
    display: flex;
    flex-direction: column;
    min-width: 220px;
    padding: 6px;
    background: var(--surface);
    border-radius: var(--radius-lg);
    box-shadow: var(--ring-surface), var(--shadow-pop);
  }
  .row {
    display: flex;
    align-items: center;
    height: 32px;
    border-radius: var(--radius);
  }
  .row:hover,
  .row:focus-within,
  .row.on {
    background: var(--surface-2);
  }
  .row-pick {
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 100%;
    padding: 0 var(--space-2);
    background: none;
    border: none;
    color: var(--text);
    font-size: var(--text-13);
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }
  .row.on .row-pick {
    color: var(--text-link);
  }
  .row-star {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 100%;
    padding: 0;
    background: none;
    border: none;
    color: var(--muted);
    opacity: 0.5;
    cursor: pointer;
  }
  .row-star:hover {
    opacity: 1;
  }
  .row-star.on {
    color: var(--amber);
    opacity: 1;
  }
  .tool:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text);
  }
  @media (max-width: 767px) {
    .rail { max-height: 100%; overflow-y: auto; scrollbar-width: thin; padding: var(--space-1) 2px; }
    .tool { width: 40px; height: 40px; flex: none; }
    .more { width: 20px; height: 40px; }
    .group { padding-left: 0; }
  }
  .tool.on {
    color: var(--text-link);
    border-color: color-mix(in srgb, var(--accent) 45%, var(--border));
    background: var(--surface-2);
  }
  .tool:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  .tool.danger:hover:not(:disabled) {
    color: var(--red);
  }
  .sep {
    flex: none;
    width: 18px;
    height: 1px;
    margin: var(--space-1) 0;
    background: var(--border);
  }
  .badge {
    position: absolute;
    bottom: 0;
    right: 0;
    font-size: 9px;
    line-height: 1;
    color: var(--muted);
  }
</style>
