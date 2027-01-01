<script>
  import Icon from '../Icon.svelte';

  // Search + rows in a hairline box (MODALS.md §4): rows 40px, name left, code / unit in
  // mono muted right, the selected one in frost with a check. The list scrolls inside the
  // box after ~8 rows.
  //   <PickerList items={rows} bind:query selected={id} key={(r) => r.id} label={(r) => r.name}
  //     code={(r) => r.code} onselect={(r) => (id = r.id)} placeholder="Search…" />
  // `row` (a snippet taking the item) replaces the default name + code; `empty` is the text
  // shown when nothing matches. Filtering is the caller's: `query` is only bound.
  let {
    items = [],
    query = $bindable(''),
    search = true,
    placeholder = '',
    selected = null,
    key = (it) => it.id ?? it.value,
    label = (it) => it.label ?? it.name,
    code = () => '',
    onselect = () => {},
    row,
    empty = '',
    maxRows = 8,
    ariaLabel = ''
  } = $props();

  function isSel(it) {
    const k = key(it);
    return Array.isArray(selected) ? selected.includes(k) : selected === k;
  }
  function onKey(e) {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    const rows = [...e.currentTarget.closest('.m-pick').querySelectorAll('.it')];
    const i = rows.indexOf(document.activeElement);
    const j = e.key === 'ArrowDown' ? Math.min(rows.length - 1, i + 1) : Math.max(0, i - 1);
    if (rows[j]) {
      e.preventDefault();
      rows[j].focus();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="m-pick" onkeydown={onKey}>
  {#if search}
    <label class="m-pick-search">
      <Icon name="search" size={14} />
      <input type="search" bind:value={query} {placeholder} aria-label={placeholder || ariaLabel || undefined} />
    </label>
  {/if}
  <div class="m-pick-list" role="listbox" aria-label={ariaLabel || placeholder || undefined} style:--m-rows={maxRows}>
    {#each items as it (key(it))}
      <button type="button" class="it" class:on={isSel(it)} role="option" aria-selected={isSel(it)} onclick={() => onselect(it)}>
        <span class="ck">{#if isSel(it)}<Icon name="check" size={14} />{/if}</span>
        {#if row}{@render row(it)}{:else}<span class="nm">{label(it)}</span>{#if code(it)}<code>{code(it)}</code>{/if}{/if}
      </button>
    {:else}
      {#if empty}<p class="none">{empty}</p>{/if}
    {/each}
  </div>
</div>

<style>
  .m-pick {
    overflow: hidden;
    border-radius: 12px;
    box-shadow: inset 0 0 0 1px var(--border-subtle, var(--border));
  }
  .m-pick-search {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 40px;
    padding: 0 var(--space-3);
    background: var(--field-bg, var(--surface-2));
    color: var(--text-muted, var(--dim));
    box-shadow: inset 0 -1px 0 var(--border-subtle, var(--border));
    transition: background-color var(--dur-fast) ease;
  }
  .m-pick-search:focus-within {
    background: var(--field-bg-focus, var(--surface-2));
    color: var(--field-accent, var(--accent));
  }
  .m-pick-search input {
    flex: 1;
    min-width: 0;
    height: 38px;
    padding: 0;
    border: none !important;
    background: transparent !important;
    color: var(--text-primary, var(--text));
    font-size: var(--text-13);
    scale: none !important;
  }
  .m-pick-list {
    max-height: calc(var(--m-rows) * 40px);
    overflow-y: auto;
  }
  .it {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 40px;
    padding: 0 var(--space-3);
    border: none;
    background: transparent;
    color: var(--text-primary, var(--text));
    font: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
    box-shadow: inset 0 -1px 0 var(--border-subtle, var(--border));
  }
  .it:last-child {
    box-shadow: none;
  }
  .it:hover {
    background: var(--bg-subtle, var(--surface-2));
  }
  .it.on {
    background: var(--otw-frost, var(--accent-soft));
    font-weight: var(--weight-medium);
  }
  :global(:root:root[data-theme='dark']) .it.on {
    background: var(--bg-selected);
  }
  .ck {
    display: inline-flex;
    flex: none;
    width: 14px;
    color: var(--text-link, var(--accent));
  }
  .nm {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  code {
    margin-left: auto;
    color: var(--text-muted, var(--dim));
    font-family: var(--font-mono, var(--mono));
    font-size: var(--text-11);
    letter-spacing: 0.02em;
  }
  .none {
    margin: 0;
    padding: var(--space-3);
    color: var(--text-muted, var(--dim));
    font-size: var(--text-12);
  }
</style>
