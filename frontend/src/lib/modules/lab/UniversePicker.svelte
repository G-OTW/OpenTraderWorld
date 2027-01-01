<script>
  // Add instruments to a universe: the charts' instrument picker (every connector Hist Data
  // may download through, recents, favorites, what is stored) on the left, the basket on the
  // right. A picked instrument takes one line per timeframe ticked. Nothing is downloaded
  // here: the universe is prepared when a study runs on it.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import InstrumentPicker from '$lib/modules/histviz/InstrumentPicker.svelte';
  import { histvizApi } from '$lib/modules/histviz/api.js';
  import { instrumentKeyOf, loadRecents } from '$lib/modules/histviz/pane.js';
  import { basketItems } from './logic.js';
  import { t } from '$lib/i18n';

  // props: open (bindable), have (the universe's items), busy, onadd(items)
  let { open = $bindable(false), have = [], busy = false, onadd = () => {} } = $props();

  let datasets = $state([]);
  let recents = $state([]);
  let basket = $state([]); // [{ key, coords, options, tfs }]
  let last = $state([]); // the timeframes ticked last, offered to the next pick
  let wrap = $state(null);

  $effect(() => {
    if (!open) return;
    basket = [];
    recents = loadRecents();
    histvizApi
      .datasets()
      .then((d) => (datasets = d))
      .catch(() => (datasets = []));
    requestAnimationFrame(() => wrap?.querySelector('input')?.focus());
  });

  /** The timeframes an instrument can take: its connector's, else the one it is stored at. */
  const optionsOf = (c) => (c.timeframes?.length ? c.timeframes : c.timeframe ? [c.timeframe] : []);

  function pick(coords) {
    const key = `${coords.connector_id ?? ''}|${instrumentKeyOf(coords)}`;
    if (basket.some((b) => b.key === key)) return;
    const options = optionsOf(coords);
    const kept = last.filter((tf) => options.includes(tf));
    const tfs = kept.length ? kept : options.includes(coords.timeframe) ? [coords.timeframe] : options.includes('1d') ? ['1d'] : options.slice(0, 1);
    basket = [...basket, { key, coords, options, tfs }];
  }

  function toggle(b, tf) {
    b.tfs = b.tfs.includes(tf) ? b.tfs.filter((x) => x !== tf) : b.options.filter((x) => x === tf || b.tfs.includes(x));
    last = b.tfs;
  }
  const drop = (b) => (basket = basket.filter((x) => x.key !== b.key));

  const items = $derived(basketItems(basket, have));

  function add() {
    onadd(items);
  }
</script>

<Modal bind:open size="xl" title={$t('lab.picker.title')} subtitle={$t('lab.picker.subtitle')}>
  <div class="up">
    <div class="pick" bind:this={wrap}>
      <InstrumentPicker {datasets} {recents} module="histdata" onselect={pick} />
    </div>
    <aside class="basket">
      <h3>{$t('lab.picker.basket')} <span class="lab-muted lab-num">{basket.length}</span></h3>
      {#if !basket.length}
        <p class="lab-muted">{$t('lab.picker.empty')}</p>
      {:else}
        <ul>
          {#each basket as b (b.key)}
            <li>
              <div class="head">
                <span class="tk lab-num">{b.coords.ticker}</span>
                <span class="lab-muted">{b.coords.provider}</span>
                <button type="button" class="lab-ico del" title={$t('common.remove')} aria-label={$t('common.remove')} onclick={() => drop(b)}><Icon name="x" size={13} /></button>
              </div>
              {#if b.options.length}
                <div class="tfs" role="group" aria-label={$t('lab.picker.timeframes')}>
                  {#each b.options as tf (tf)}
                    <button type="button" class="tf lab-num" class:on={b.tfs.includes(tf)} aria-pressed={b.tfs.includes(tf)} onclick={() => toggle(b, tf)}>{tf}</button>
                  {/each}
                </div>
              {:else}
                <p class="lab-muted">{$t('lab.picker.noTimeframe')}</p>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </aside>
  </div>
  {#snippet footer()}
    <Button onclick={() => (open = false)}>{$t('common.cancel')}</Button>
    <Button variant="primary" loading={busy} disabled={!items.length} onclick={add}>{$t('lab.universes.addN', { n: items.length })}</Button>
  {/snippet}
</Modal>

<style>
  :root .up {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    gap: var(--space-4);
    height: 100%;
    min-height: 420px;
  }
  :root .pick {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
  }
  :root .basket {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    padding-left: var(--space-4);
    box-shadow: inset 1px 0 0 var(--border-subtle);
    overflow-y: auto;
  }
  :root .basket h3 {
    margin: 0;
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    color: var(--text-primary);
  }
  :root .basket ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  :root .head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  :root .head .del {
    margin-left: auto;
  }
  :root .tk {
    font-size: var(--text-13);
    font-weight: var(--weight-semibold);
    color: var(--text-primary);
    overflow-wrap: anywhere;
  }
  :root .tfs {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-top: var(--space-1);
  }
  :root .tf {
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-sm);
    background: var(--bg-subtle);
    color: var(--text-secondary);
    font-size: var(--text-12);
    cursor: pointer;
    transition: background-color var(--dur-fast) ease, scale var(--dur-fast) ease;
  }
  :root .tf.on {
    background: var(--bg-selected);
    color: var(--text-primary);
    box-shadow: inset 0 -2px 0 var(--otw-teal);
  }
  :root .tf:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale);
  }
  @media (max-width: 900px) {
    :root .up {
      grid-template-columns: minmax(0, 1fr);
    }
    :root .basket {
      padding-left: 0;
      box-shadow: none;
    }
  }
</style>
