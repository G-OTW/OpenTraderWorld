<script>
  import Icon from '$lib/ui/Icon.svelte';
  import DatePicker from '$lib/ui/DatePicker.svelte';
  // Strategy settings: manage strategies (name + signal names) and per-category capital
  // (beginning stack + refills of fresh capital).
  import { journalApi, fmtMoney, fmtSignedMoney, CURRENCIES } from './api.js';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  import StrategyReport from './StrategyReport.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import { t } from '$lib/i18n';
  import Dropdown from '$lib/ui/Dropdown.svelte';

  // Capital events, by what they do to the stack: money in, money out, or the
  // opening balance. Semantic tones — the page never names a color.
  const KIND_TONE = {
    initial: 'accent',
    refill: 'success',
    withdrawal: 'danger'
  };

  // `onopenlab(scenario)` opens a what-if of the report card in the lab.
  let {
    categories = [],
    strategies = [],
    oncategoriesChanged = () => {},
    onstrategiesChanged = () => {},
    onopenlab = null
  } = $props();

  // ── Report card ──
  let reportOpen = $state(false);
  let reportFor = $state(null);
  function openReport(s) {
    reportFor = s;
    reportOpen = true;
  }

  // Modal confirm (replaces native confirm()).
  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let onConfirmYes = $state(() => {});
  function askConfirm(message, onyes) {
    confirmMessage = message;
    onConfirmYes = onyes;
    confirmOpen = true;
  }

  // ── Strategies ──
  let newStratName = $state('');
  let newStratSignals = $state(''); // comma-separated

  async function addStrategy() {
    const name = newStratName.trim();
    if (!name) return;
    const signals = newStratSignals
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    await journalApi.addStrategy({ name, signals });
    newStratName = '';
    newStratSignals = '';
    onstrategiesChanged();
  }

  function delStrategy(s) {
    askConfirm($t('journal.strategies.confirmDelete', { name: s.name }), async () => {
      await journalApi.deleteStrategy(s.id);
      onstrategiesChanged();
    });
  }

  // ── Capital per category ──
  let capCategory = $state('');
  let events = $state([]);
  let capKind = $state('refill');
  let capAmount = $state(null);
  let capCurrency = $state('USD');
  let capNote = $state('');
  // Events are dated: a beginning stack, refill or withdrawal can be logged on any past
  // date (defaults to today). The date drives the equity curve and the FX rate used.
  let capDate = $state(today());

  function today() {
    const d = new Date();
    return new Date(d - d.getTimezoneOffset() * 60000).toISOString().slice(0, 10);
  }

  // 'YYYY-MM-DD' → ISO at noon local, so the event keeps its date in any timezone.
  function dateToIso(v) {
    if (!v) return null;
    const d = new Date(`${v}T12:00`);
    return isNaN(d) ? null : d.toISOString();
  }

  $effect(() => {
    if (!capCategory && categories.length) capCategory = categories[0].id;
  });

  $effect(() => {
    const id = capCategory;
    if (!id) {
      events = [];
      return;
    }
    journalApi.listCapital(id).then((e) => {
      events = e;
    });
  });

  // Invested capital grouped by currency (no FX conversion — values stay as entered).
  const totalsByCurrency = $derived.by(() => {
    const m = new Map();
    for (const e of events) {
      const signed = e.kind === 'withdrawal' ? -e.amount : e.amount;
      m.set(e.currency, (m.get(e.currency) ?? 0) + signed);
    }
    return [...m.entries()];
  });

  async function addCapital() {
    const amount = Number(capAmount);
    if (!amount || !capCategory) return;
    await journalApi.addCapital(capCategory, {
      kind: capKind,
      amount,
      currency: capCurrency,
      note: capNote || null,
      occurred_at: dateToIso(capDate)
    });
    capAmount = null;
    capNote = '';
    capDate = today();
    events = await journalApi.listCapital(capCategory);
  }

  async function delCapital(ev) {
    await journalApi.deleteCapital(ev.id);
    events = await journalApi.listCapital(capCategory);
  }

  // ── Account costs per category (same category picker as capital) ──
  const COST_KINDS = ['interest', 'fx_conversion', 'financing', 'other'];
  let costs = $state([]);
  let costKind = $state('interest');
  let costAmount = $state(null);
  let costCurrency = $state('USD');
  let costNote = $state('');
  let costDate = $state(today());

  $effect(() => {
    const id = capCategory;
    if (!id) {
      costs = [];
      return;
    }
    journalApi.listCosts(id).then((c) => {
      costs = c;
    });
  });

  // Net per currency, as entered (signed: negative = cost).
  const costTotals = $derived.by(() => {
    const m = new Map();
    for (const c of costs) m.set(c.currency, (m.get(c.currency) ?? 0) + c.amount);
    return [...m.entries()];
  });

  async function addCost() {
    const amount = Number(costAmount);
    if (!amount || !capCategory) return;
    await journalApi.addCost(capCategory, {
      kind: costKind,
      amount,
      currency: costCurrency,
      note: costNote || null,
      occurred_at: dateToIso(costDate)
    });
    costAmount = null;
    costNote = '';
    costDate = today();
    costs = await journalApi.listCosts(capCategory);
  }

  async function delCost(c) {
    await journalApi.deleteCost(c.id);
    costs = await journalApi.listCosts(capCategory);
  }
</script>

<div class="settings">
  <section class="card">
    <h3>{$t('journal.strategies.title')}</h3>
    <p class="hint">{$t('journal.strategies.hint')}</p>
    <div class="add-row">
      <input placeholder={$t('journal.strategies.namePlaceholder')} bind:value={newStratName} />
      <input placeholder={$t('journal.strategies.signalsPlaceholder')} bind:value={newStratSignals} />
      <Button variant="primary" icon="plus" onclick={addStrategy}>{$t('journal.strategies.add')}</Button>
    </div>
    {#if strategies.length === 0}
      <EmptyState icon="target" description={$t('journal.strategies.empty')} compact />
    {:else}
      <ul class="card-list scroll">
        {#each strategies as s (s.id)}
          <li>
            <div>
              <span class="strong">{s.name}</span>
              {#if s.signals?.length}
                <span class="signals">{s.signals.join(' · ')}</span>
              {/if}
            </div>
            <span class="row-actions">
              <Button size="sm" icon="file-text" onclick={() => openReport(s)}>{$t('journal.lab.card.button')}</Button>
              <button class="icon danger-hover" onclick={() => delStrategy(s)} aria-label={$t('journal.fees.schedules.delete')} title={$t('journal.fees.schedules.delete')}><Icon name="trash" size={14} /></button>
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="card">
    <h3>{$t('journal.strategies.capital.title')}</h3>
    <p class="hint">{$t('journal.strategies.capital.hint')}</p>
    <div class="cap-head">
      <div class="field">
        <span>{$t('journal.strategies.capital.category')}</span>
        <Dropdown
          bind:value={capCategory}
          ariaLabel={$t('journal.strategies.capital.category')}
          options={categories.map((c) => ({ value: c.id, label: c.name }))}
        />
      </div>
      <div class="total">
        <span class="muted">{$t('journal.strategies.capital.invested')}</span>
        {#if totalsByCurrency.length === 0}
          <strong class="num">—</strong>
        {:else}
          {#each totalsByCurrency as [cur, amt] (cur)}
            <!-- A net total can go negative (withdrawals exceed deposits). It's a
                 balance, not a result, so it keeps its plain formatting — but the
                 figures are tabular so several currencies stack in alignment. -->
            <strong class="num">{fmtMoney(amt, cur)}</strong>
          {/each}
        {/if}
      </div>
    </div>

    <div class="add-row">
      <Dropdown
        bind:value={capKind}
        ariaLabel={$t('journal.strategies.capital.kind.initial')}
        options={[
          { value: 'initial', label: $t('journal.strategies.capital.kind.initial') },
          { value: 'refill', label: $t('journal.strategies.capital.kind.refill') },
          { value: 'withdrawal', label: $t('journal.strategies.capital.kind.withdrawal') }
        ]}
      />
      <input type="number" step="any" placeholder={$t('journal.strategies.capital.amount')} bind:value={capAmount} />
      <Dropdown
        bind:value={capCurrency}
        title={$t('journal.strategies.capital.currency')}
        ariaLabel={$t('journal.strategies.capital.currency')}
        options={CURRENCIES.map((c) => ({ value: c.id, label: c.id }))}
      />
      <div class="date-in" title={$t('journal.strategies.capital.date')}>
        <DatePicker float bind:value={capDate} clearable={false} ariaLabel={$t('journal.strategies.capital.date')} />
      </div>
      <input placeholder={$t('journal.strategies.capital.notePlaceholder')} bind:value={capNote} />
      <Button variant="primary" icon="plus" onclick={addCapital}>{$t('journal.strategies.add')}</Button>
    </div>

    {#if events.length === 0}
      <EmptyState icon="coins" description={$t('journal.strategies.capital.empty')} compact />
    {:else}
      <ul class="card-list scroll">
        {#each events as ev (ev.id)}
          <li>
            <div class="ev">
              <!-- Money in vs money out: a semantic tone, not a decoration. -->
              <Badge tone={KIND_TONE[ev.kind]}>{ev.kind}</Badge>
              <span class="strong num">{fmtMoney(ev.amount, ev.currency)}</span>
              {#if ev.note}<span class="muted">— {ev.note}</span>{/if}
              <span class="muted date">{new Date(ev.occurred_at).toLocaleDateString()}</span>
            </div>
            <button class="icon danger-hover" onclick={() => delCapital(ev)} aria-label={$t('journal.fees.schedules.delete')} title={$t('journal.fees.schedules.delete')}><Icon name="trash" size={14} /></button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="card">
    <h3>{$t('journal.strategies.costs.title')}</h3>
    <p class="hint">{$t('journal.strategies.costs.hint')}</p>
    <div class="cap-head">
      <div class="field">
        <span>{$t('journal.strategies.capital.category')}</span>
        <Dropdown
          bind:value={capCategory}
          ariaLabel={$t('journal.strategies.capital.category')}
          options={categories.map((c) => ({ value: c.id, label: c.name }))}
        />
      </div>
      <div class="total">
        <span class="muted">{$t('journal.strategies.costs.total')}</span>
        {#if costTotals.length === 0}
          <strong class="num">—</strong>
        {:else}
          {#each costTotals as [cur, amt] (cur)}
            <strong class="num" class:pos={amt > 0} class:neg={amt < 0}>{fmtSignedMoney(amt, cur)}</strong>
          {/each}
        {/if}
      </div>
    </div>

    <div class="add-row">
      <Dropdown
        bind:value={costKind}
        ariaLabel={$t('journal.strategies.costs.title')}
        options={COST_KINDS.map((k) => ({ value: k, label: $t(`journal.strategies.costs.kind.${k}`) }))}
      />
      <input type="number" step="any" placeholder={$t('journal.strategies.costs.amount')} bind:value={costAmount} />
      <Dropdown
        bind:value={costCurrency}
        title={$t('journal.strategies.capital.currency')}
        ariaLabel={$t('journal.strategies.capital.currency')}
        options={CURRENCIES.map((c) => ({ value: c.id, label: c.id }))}
      />
      <div class="date-in" title={$t('journal.strategies.capital.date')}>
        <DatePicker float bind:value={costDate} clearable={false} ariaLabel={$t('journal.strategies.capital.date')} />
      </div>
      <input placeholder={$t('journal.strategies.capital.notePlaceholder')} bind:value={costNote} />
      <Button variant="primary" icon="plus" onclick={addCost}>{$t('journal.strategies.add')}</Button>
    </div>

    {#if costs.length === 0}
      <EmptyState icon="coins" description={$t('journal.strategies.costs.empty')} compact />
    {:else}
      <ul class="card-list scroll">
        {#each costs as c (c.id)}
          <li>
            <div class="ev">
              <Badge tone="neutral">{$t(`journal.strategies.costs.kind.${c.kind}`)}</Badge>
              <span class="strong num" class:pos={c.amount > 0} class:neg={c.amount < 0}>{fmtSignedMoney(c.amount, c.currency)}</span>
              {#if c.note}<span class="muted">({c.note})</span>{/if}
              <span class="muted date">{new Date(c.occurred_at).toLocaleDateString()}</span>
            </div>
            <button class="icon danger-hover" onclick={() => delCost(c)} aria-label={$t('journal.fees.schedules.delete')} title={$t('journal.fees.schedules.delete')}><Icon name="trash" size={14} /></button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<StrategyReport
  bind:open={reportOpen}
  strategy={reportFor}
  onopenlab={onopenlab
    ? (sc) => {
        reportOpen = false;
        onopenlab(sc);
      }
    : null}
/>

<ConfirmModal
  bind:open={confirmOpen}
  title={$t('journal.strategies.confirmTitle')}
  message={confirmMessage}
  confirmLabel={$t('journal.fees.deleteModal.confirm')}
  danger
  onconfirm={onConfirmYes}
/>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    max-width: 760px;
  }
  /* .card / .card h3 / .hint / .card-list come from theme/components.css. */
  .row-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .hint {
    margin: var(--space-2) 0 var(--space-4);
  }
  .add-row {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
    margin-bottom: var(--space-4);
  }
  .add-row input,
  .add-row :global(.dd) {
    flex: 1;
    min-width: 120px;
  }
  /* A date is fixed-width — it shouldn't grow with the row. */
  .add-row .date-in {
    flex: 0 0 150px;
    min-width: 0;
  }
  .cap-head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-4);
    margin-bottom: var(--space-4);
  }
  .total {
    text-align: right;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .total strong {
    font-family: var(--mono);
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
    line-height: var(--lh-tight);
  }
  /* Account costs: the sign is in the text, colour is the second channel. */
  .num.pos {
    color: var(--green);
  }
  .num.neg {
    color: var(--red);
  }

  /* One capital event: badge, amount, optional note, date. */
  .ev {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }
  .strong {
    font-weight: var(--fw-medium);
  }
  .signals {
    color: var(--muted);
    font-size: var(--text-xs);
    margin-left: var(--space-2);
  }
  .date {
    margin-left: auto;
    white-space: nowrap;
    font-family: var(--mono);
  }
  .muted {
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>
