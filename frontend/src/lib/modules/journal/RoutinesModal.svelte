<script>
  // Put existing routines on this calendar. Nothing is created here: routines are
  // written in the Trading routines module, and this dialog only says which ones this
  // book runs, and over which period. Their own recurrence still decides which days
  // inside that period are actually due.
  import Modal from '$lib/ui/Modal.svelte';
  import DatePicker from '$lib/ui/DatePicker.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import { journalApi } from './api.js';
  import { traderApi, describeSchedule } from '$lib/modules/routines/api.js';
  import { t } from '$lib/i18n';

  let {
    open = $bindable(false),
    categoryId = '',
    categoryName = '',
    onchanged = () => {}
  } = $props();

  let library = $state([]); // every routine of the Trading routines module
  let links = $state([]); // the ones on this calendar
  let loading = $state(false);
  let error = $state('');

  // The picker is a list inside the dialog, not a popup: the modal is its own scroller,
  // so a menu drawn under the field is clipped by it. Inline it also takes several
  // routines in one gesture, and the period below applies to the whole batch.
  let staged = $state([]); // routine ids
  let q = $state('');
  let startDate = $state('');
  let endDate = $state('');
  let busy = $state(false);

  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let onConfirmYes = $state(() => {});

  const todayIso = () => {
    const d = new Date();
    const p = (n) => String(n).padStart(2, '0');
    return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
  };

  $effect(() => {
    if (!open || !categoryId) return;
    staged = [];
    q = '';
    startDate = todayIso();
    endDate = '';
    load();
  });

  async function load() {
    loading = true;
    try {
      const [lib, ls] = await Promise.all([
        traderApi.listRoutines(),
        journalApi.routineLinks(categoryId)
      ]);
      // The module answers [{ routine, items }]; only the routine matters here.
      library = (lib?.routines ?? []).map((r) => r.routine);
      links = ls ?? [];
      error = '';
    } catch (e) {
      error = e?.message ?? 'failed to load routines';
    } finally {
      loading = false;
    }
  }

  // Accent- and case-insensitive contains, so "prefere" finds "Préféré".
  const norm = (v) =>
    (v ?? '')
      .toString()
      .normalize('NFD')
      .replace(/\p{Diacritic}/gu, '')
      .toLowerCase();

  // Already on the calendar: offering it again would only let the user overwrite a
  // period they cannot see from here.
  const available = $derived(library.filter((r) => !links.some((l) => l.routine_id === r.id)));
  const shown = $derived.by(() => {
    const needle = norm(q).trim();
    if (!needle) return available;
    return available.filter(
      (r) => norm(r.name).includes(needle) || norm(describeSchedule(r, $t)).includes(needle)
    );
  });

  const toggle = (id) =>
    (staged = staged.includes(id) ? staged.filter((x) => x !== id) : [...staged, id]);

  async function attach() {
    if (staged.length === 0 || !startDate) return;
    busy = true;
    try {
      links = await journalApi.attachRoutines({
        category_id: categoryId,
        routine_ids: staged,
        start_date: startDate,
        end_date: endDate || null
      });
      staged = [];
      q = '';
      error = '';
      onchanged();
    } catch (e) {
      error = e?.message ?? 'failed to add the routines';
    } finally {
      busy = false;
    }
  }

  /** A period edited in place on an attached row. */
  async function setPeriod(link, field, value) {
    const patch = field === 'start' ? { start_date: value } : { end_date: value || null };
    try {
      await journalApi.updateRoutineLink(link.id, patch);
      links = links.map((l) =>
        l.id === link.id
          ? { ...l, ...(field === 'start' ? { start_date: value } : { end_date: value || null }) }
          : l
      );
      error = '';
      onchanged();
    } catch (e) {
      error = e?.message ?? 'failed to move the period';
      await load();
    }
  }

  function detach(link) {
    confirmMessage = $t('journal.routines.confirmDetach', { name: link.name });
    onConfirmYes = async () => {
      await journalApi.detachRoutine(link.id);
      await load();
      onchanged();
    };
    confirmOpen = true;
  }
</script>

<Modal bind:open title={$t('journal.routines.title')} subtitle={categoryName} size="md">
  <div class="routines">
    {#if error}<p class="err">{error}</p>{/if}

    <!-- Add: tick the routines, then one period for the batch. -->
    <section class="add">
      <h3>{$t('journal.routines.addToCalendar')}</h3>
      {#if library.length === 0}
        <p class="muted">{$t('journal.routines.libraryEmptyHint')}</p>
      {:else if available.length === 0}
        <p class="muted">{$t('journal.routines.allAttached')}</p>
      {:else}
        <div class="picker">
          <!-- One search block (solo-field), the icon inside it. -->
          <div class="solo-wrap">
            <div class="search solo-field">
              <Icon name="search" size={14} />
              <input
                type="search"
                bind:value={q}
                placeholder={$t('journal.routines.search')}
                aria-label={$t('journal.routines.search')}
              />
            </div>
          </div>
          <div class="picklist">
            {#each shown as r (r.id)}
              <label class="prow">
                <input
                  type="checkbox"
                  checked={staged.includes(r.id)}
                  onchange={() => toggle(r.id)}
                />
                <span class="pname">{r.name}</span>
                <span class="prec">{describeSchedule(r, $t)}</span>
              </label>
            {:else}
              <p class="muted pempty">{$t('journal.routines.noMatch')}</p>
            {/each}
          </div>
        </div>
        <div class="dates">
          <label class="fld">
            <span>{$t('journal.routines.from')}</span>
            <DatePicker float bind:value={startDate} clearable={false} ariaLabel={$t('journal.routines.from')} />
          </label>
          <label class="fld">
            <span>{$t('journal.routines.to')}</span>
            <DatePicker float bind:value={endDate} ariaLabel={$t('journal.routines.to')} />
          </label>
        </div>
        <p class="hint">{$t('journal.routines.toHint')}</p>
        <div class="add-actions">
          <Button
            variant="primary"
            disabled={busy || staged.length === 0 || !startDate}
            onclick={attach}
          >
            {$t('journal.routines.addBtn', { count: staged.length })}
          </Button>
        </div>
      {/if}
    </section>

    <!-- On this calendar: the period is edited where it is read. -->
    <section class="on">
      <h3>{$t('journal.routines.attached')}</h3>
      {#if loading}
        <p class="muted">{$t('common.loading')}</p>
      {:else if links.length === 0}
        <p class="muted">{$t('journal.routines.noneAttached')}</p>
      {:else}
        <ul class="list">
          {#each links as l (l.id)}
            <li title={l.description ?? ''}>
              <span class="lname">
                {l.name}
                <span class="lrec">{describeSchedule(l, $t)}</span>
              </span>
              <div class="d">
                <DatePicker float
                  value={l.start_date}
                  clearable={false}
                  ariaLabel={$t('journal.routines.from')}
                  onpick={(v) => setPeriod(l, 'start', v)}
                />
              </div>
              <div class="d">
                <DatePicker float
                  value={l.end_date ?? ''}
                  ariaLabel={$t('journal.routines.to')}
                  onpick={(v) => setPeriod(l, 'end', v)}
                />
              </div>
              <button class="icon" onclick={() => detach(l)} title={$t('journal.routines.detach')}>
                <Icon name="trash" size={13} />
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>
</Modal>

<ConfirmModal
  bind:open={confirmOpen}
  message={confirmMessage}
  danger
  onconfirm={() => onConfirmYes()}
/>

<style>
  .routines {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .err {
    color: var(--red);
    font-size: var(--text-sm);
    margin: 0;
  }
  .muted,
  .hint {
    font-size: var(--text-sm);
    color: var(--muted);
    margin: 0;
  }
  .hint {
    font-size: var(--text-xs);
    color: var(--dim);
  }
  h3 {
    text-transform: uppercase;
    letter-spacing: 0.06em;
    margin: 0 0 var(--space-2);
  }
  .add,
  .on {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .search {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    height: 100%;
  }
  .picklist {
    max-height: 220px;
    overflow-y: auto;
  }
  .prow {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2);
    cursor: pointer;
  }
  .pname {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .prec {
    white-space: nowrap;
  }
  .pempty {
    padding: var(--space-2);
  }
  .dates {
    display: flex;
    gap: var(--space-2);
  }
  .fld {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
  }
  .add-actions {
    display: flex;
    justify-content: flex-end;
  }
  /* The attached list scrolls rather than pushing the dialog past its limits. */
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    max-height: 260px;
  }
  /* Same metrics as the picker rows above: one list of routines, read twice. */
  .list li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: var(--space-2);
  }
  .lname {
    display: flex;
    flex-direction: column;
    gap: 1px;
    overflow: hidden;
    font-size: var(--text-sm);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .lrec {
    font-size: var(--text-xs);
    color: var(--dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .d {
    width: 9.5rem;
    font-size: var(--text-sm);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    background: transparent;
    border: 0;
    color: var(--muted);
    cursor: pointer;
  }
  /* Design V2 (MODALS.md §4): one picker box (radius 12, hairline), sunken search on top,
     40px rows; the book's name is the dialog subtitle. */
  :global(:root) .picker {
    overflow: hidden;
    border: none;
    border-radius: 12px;
    box-shadow: inset 0 0 0 1px var(--border-subtle);
  }
  :global(:root) .picker .solo-wrap {
    padding: 0;
    border-bottom: none;
  }
  :global(:root) .picker .search.solo-field.solo-field {
    border-radius: 0;
    scale: none;
  }
  :global(:root) .search {
    height: 40px;
    padding: 0 var(--space-3);
    border-bottom: none;
    background: var(--field-bg);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    color: var(--text-muted);
  }
  :global(:root) .search:focus-within {
    background: var(--field-bg-focus);
  }
  :global(:root) .search input {
    background: transparent;
    scale: none;
  }
  :global(:root) .prow {
    min-height: 40px;
    padding: 0 var(--space-3);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .prow:last-child {
    box-shadow: none;
  }
  :global(:root) .prow:hover {
    background: var(--bg-subtle);
  }
  :global(:root) .pname {
    font-size: var(--text-13);
  }
  :global(:root) .prec {
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  :global(:root) h3 {
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    margin-bottom: 10px;
  }
  :global(:root) .on {
    padding-top: var(--space-4);
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  :global(:root) .fld span {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) .list {
    gap: 0;
    overflow-y: auto;
    border: none;
    border-radius: 12px;
    background: none;
    box-shadow: inset 0 0 0 1px var(--border-subtle);
  }
  :global(:root) .list li {
    min-height: 44px;
    padding: var(--space-1) var(--space-3);
    background: transparent;
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root) .list li:last-child {
    box-shadow: none;
  }
  :global(:root) .icon {
    border-radius: var(--radius-md);
  }
  :global(:root) .icon:hover {
    background: var(--bg-sunken);
    color: var(--down);
  }
  /* Phone: names wrap; an attached routine puts its name and remove on one line, the
     two dates below. */
  @media (max-width: 767px) {
    .search {
      height: 44px;
    }
    .prow {
      grid-template-columns: auto minmax(0, 1fr);
      min-height: 44px;
    }
    .prec {
      grid-column: 2;
      white-space: normal;
    }
    .pname,
    .lname,
    .lrec {
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .dates {
      flex-wrap: wrap;
    }
    .fld {
      flex: 1 1 140px;
      min-width: 0;
    }
    .fld :global(.dp),
    .d {
      width: 100%;
      min-height: 44px;
    }
    .add-actions :global(.btn) {
      min-height: 44px;
    }
    .list li {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 44px;
    }
    .lname {
      grid-column: 1 / 3;
      grid-row: 1;
    }
    .icon {
      grid-column: 3;
      grid-row: 1;
      width: 44px;
      height: 44px;
    }
    .d + .d {
      grid-column: 2 / -1;
    }
  }
</style>
