<script>
  import { copyLog } from '$lib/ui/copyLog.js';
  import ConfirmModal from '$lib/ui/ConfirmModal.svelte';
  // TaxCalculator — estimate trading/investing tax only (no personal tax).
  // Left: tax profiles (country + person type + rules), reusable across years.
  // Right: a scenario form. Summary mode = "I invested X, my stack is now Y"; itemized mode =
  // per-income-type. Toggle trading|investing context. "Calculate" runs the engine WITHOUT
  // persisting (ephemeral); "Save to history" explicitly stores the scenario for later reopen.
  import { taxcalcApi, fmtMoney, fmtPct, yearSpan } from '$lib/modules/taxcalc/api.js';
  import HeroBand from '$lib/ui/HeroBand.svelte';
  import ProfileEditor from '$lib/modules/taxcalc/ProfileEditor.svelte';
  import ResultBreakdown from '$lib/modules/taxcalc/ResultBreakdown.svelte';
  import LoadJournalModal from '$lib/modules/taxcalc/LoadJournalModal.svelte';
  import BrokerTaxModal from '$lib/modules/taxcalc/BrokerTaxModal.svelte';
  import LossRegistry from '$lib/modules/taxcalc/LossRegistry.svelte';
  import RegimeInfo from '$lib/modules/taxcalc/RegimeInfo.svelte';
  import { installedIds } from '$lib/modules/installed.js';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import '$lib/modules/taxcalc/taxcalc-v2.css';

  // Loading figures from the Trading Journal only works when that module is installed.
  // The rest of the calculator is standalone, so we gate just this one action.
  const journalInstalled = $derived(!$installedIds || $installedIds.has('journal'));

  let templates = $state([]);
  let profiles = $state([]);
  let error = $state('');

  let editorOpen = $state(false);
  // Phone only: the profile rail is folded under a toggle above the form.
  let mobileProfilesOpen = $state(false);
  let editId = $state(null);
  let journalOpen = $state(false);
  let brokerOpen = $state(false);
  let journalNote = $state('');

  // Scenario form state.
  let profileId = $state('');
  let name = $state('My 2026 estimate');
  let taxYear = $state(new Date().getFullYear());
  let mode = $state('summary');
  let context = $state('investing');
  let result = $state(null);
  // V2 result band: the realized share the shown result was computed with (Investing, Summary).
  let resultShare = $state(null);
  const shareOf = (m, c, pct) => (m === 'summary' && c === 'investing' ? Number(pct) : null);
  // A scenario's cached result is shown only when it has the engine's current shape. Anything
  // else (an older engine output, a hand-written row) is dropped on read: the form is still
  // restored and Calculate tax produces a fresh result.
  const cachedResult = (r) =>
    r && Number.isFinite(r.total_tax) && Number.isFinite(r.effective_rate_pct) && Array.isArray(r.lines)
      ? r
      : null;
  // V2 result band: the tax lines that carry tax, for the composition bar and the KPI cells.
  const taxParts = $derived((result?.lines ?? []).filter((l) => Number(l.tax) > 0));
  let computing = $state(false);
  let saving = $state(false);
  let saveNote = $state('');

  // Summary inputs.
  let startValue = $state(0);
  let endValue = $state(0);
  let contributions = $state(0);
  let withdrawals = $state(0);
  let realizedPct = $state(100); // investing: % of the gain treated as realized/taxable now.

  // Itemized inputs.
  let realizedCapitalGains = $state(0);
  let dividends = $state(0);
  let interestIncome = $state(0);
  let derivativeGains = $state(0);
  let cryptoGains = $state(0);
  let priorLossesCarried = $state(0);
  // Once the profile's loss registry holds a row, carried losses come from it and the
  // hand-typed figure is ignored by the server, so the field goes away.
  let registryHasRows = $state(false);

  // Shared advanced inputs (reach engine paths that were previously unreachable from the UI).
  let holdingDays = $state(''); // blank = unspecified (no holding relief tier applied).
  let wealthTaxValue = $state(0); // portfolio snapshot for wealth-tax brackets, if the profile has any.

  // Inputs a regime reads on top of the amounts (its file lists them): income the gains
  // stack on, the taxpayer's marginal rate, the long-term share, sale proceeds.
  let otherIncome = $state('');
  let marginalRate = $state('');
  let longCapital = $state('');
  let longCrypto = $state('');
  let proceedsCrypto = $state('');

  // Saved scenarios (history) — populated only when the user clicks Save.
  let scenarios = $state([]);

  let selectedProfile = $derived(profiles.find((p) => p.id === profileId));
  // With no profile yet the picker has nothing to offer, so its single entry opens the editor.
  const NEW_PROFILE = '__new';
  let profileOptions = $derived(
    profiles.length
      ? profiles.map((p) => ({ value: p.id, label: p.name }))
      : [{ value: NEW_PROFILE, label: $t('taxcalc.page.addProfile') }]
  );
  function pickProfile(v) {
    if (v === NEW_PROFILE) newProfile();
    else profileId = v;
  }
  const regimeInfo = $derived(templates.find((x) => x.regime === selectedProfile?.regime) ?? null);
  const reads = (k) => !!regimeInfo?.inputs?.includes(k);
  const isCustomRegime = $derived(!regimeInfo || !!regimeInfo.custom);
  const span = $derived(yearSpan(regimeInfo, Number(taxYear)));
  const longDays = (b) => regimeInfo?.long_after?.[b];
  let profileHasWealthTax = $derived(
    Array.isArray(selectedProfile?.wealth_tax) && selectedProfile.wealth_tax.length > 0
  );

  function loadProfiles() {
    taxcalcApi
      .profiles()
      .then((ps) => {
        profiles = ps;
        if (!profileId && ps.length) profileId = ps[0].id;
      })
      .catch((e) => (error = e.message));
  }

  function loadScenarios() {
    taxcalcApi
      .scenarios()
      .then((ss) => (scenarios = ss))
      .catch((e) => (error = e.message));
  }

  $effect(() => {
    taxcalcApi.templates().then((ts) => (templates = ts)).catch((e) => (error = e.message));
    loadProfiles();
    loadScenarios();
  });

  // A finished background broker read links here: open the modal that takes it back.
  $effect(() => {
    if (new URLSearchParams(location.search).has('broker')) {
      brokerOpen = true;
      history.replaceState(history.state, '', location.pathname);
    }
  });

  // MyWealth's "Send to Tax Calculator" links here with the wealth-tax base it summed.
  $effect(() => {
    const base = Number(new URLSearchParams(location.search).get('wealth_base'));
    if (Number.isFinite(base) && new URLSearchParams(location.search).has('wealth_base')) {
      wealthTaxValue = base;
      history.replaceState(history.state, '', location.pathname);
    }
  });

  // Portfolio Tracker's loss-harvesting "Send to Tax Calculator" links here with the
  // realized result the harvest would book (a loss, so negative).
  $effect(() => {
    const q = new URLSearchParams(location.search);
    const v = Number(q.get('realized_capital_gains'));
    if (q.has('realized_capital_gains') && Number.isFinite(v)) {
      realizedCapitalGains = v;
      history.replaceState(history.state, '', location.pathname);
    }
  });

  function inputs() {
    const shared = {};
    const hd = String(holdingDays).trim();
    if (hd !== '' && isCustomRegime) shared.holding_days = Number(hd);
    const n = (v) => (String(v).trim() === '' ? null : Number(v));
    if (reads('other_income') && n(otherIncome) != null) shared.other_income = n(otherIncome);
    if (reads('marginal_rate') && n(marginalRate) != null) shared.marginal_rate = n(marginalRate);
    if (reads('long_term') && mode === 'itemized') {
      const lt = {};
      if (n(longCapital) != null && longDays('capital')) lt.capital = n(longCapital);
      if (n(longCrypto) != null && longDays('crypto')) lt.crypto = n(longCrypto);
      if (Object.keys(lt).length) shared.long_term = lt;
    }
    if (reads('proceeds') && n(proceedsCrypto) != null) shared.proceeds = { crypto: n(proceedsCrypto) };
    if (profileHasWealthTax) shared.portfolio_value_for_wealth_tax = Number(wealthTaxValue);

    if (mode === 'summary') {
      return {
        ...shared,
        start_value: Number(startValue),
        end_value: Number(endValue),
        contributions: Number(contributions),
        withdrawals: Number(withdrawals),
        realized_pct: Number(realizedPct)
      };
    }
    return {
      ...shared,
      realized_capital_gains: Number(realizedCapitalGains),
      dividends: Number(dividends),
      interest_income: Number(interestIncome),
      derivative_gains: Number(derivativeGains),
      crypto_gains: Number(cryptoGains),
      prior_losses_carried: Number(priorLossesCarried)
    };
  }

  /** Current form as a scenario payload (shared by compute + save). */
  function scenarioPayload() {
    return {
      profile_id: profileId,
      name,
      tax_year: Number(taxYear),
      mode,
      context,
      currency: selectedProfile?.currency || 'USD',
      inputs: inputs()
    };
  }

  // Ephemeral: runs the engine, persists nothing.
  async function compute() {
    if (!profileId) {
      error = $t('taxcalc.page.pickProfileFirst');
      return;
    }
    computing = true;
    error = '';
    saveNote = '';
    result = null;
    try {
      result = await taxcalcApi.computePreview(scenarioPayload());
      resultShare = shareOf(mode, context, realizedPct);
    } catch (e) {
      error = e.message;
    } finally {
      computing = false;
    }
  }

  // Explicit persist: only what the user chooses to keep goes to history.
  async function saveToHistory() {
    if (!profileId) {
      error = $t('taxcalc.page.pickProfileFirst');
      return;
    }
    saving = true;
    error = '';
    try {
      await taxcalcApi.createScenario(scenarioPayload());
      saveNote = $t('taxcalc.page.savedToHistory', { name });
      loadScenarios();
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }

  // Reopen a saved scenario back into the form (and show its cached result if any).
  async function openScenario(id) {
    error = '';
    saveNote = '';
    try {
      const s = await taxcalcApi.scenario(id);
      profileId = s.profile_id;
      name = s.name;
      taxYear = s.tax_year;
      mode = s.mode;
      context = s.context;
      const i = s.inputs || {};
      startValue = i.start_value ?? 0;
      endValue = i.end_value ?? 0;
      contributions = i.contributions ?? 0;
      withdrawals = i.withdrawals ?? 0;
      realizedPct = i.realized_pct ?? 100;
      realizedCapitalGains = i.realized_capital_gains ?? 0;
      dividends = i.dividends ?? 0;
      interestIncome = i.interest_income ?? 0;
      derivativeGains = i.derivative_gains ?? 0;
      cryptoGains = i.crypto_gains ?? 0;
      priorLossesCarried = i.prior_losses_carried ?? 0;
      holdingDays = i.holding_days ?? '';
      otherIncome = i.other_income ?? '';
      marginalRate = i.marginal_rate ?? '';
      longCapital = i.long_term?.capital ?? '';
      longCrypto = i.long_term?.crypto ?? '';
      proceedsCrypto = i.proceeds?.crypto ?? '';
      wealthTaxValue = i.portfolio_value_for_wealth_tax ?? 0;
      result = cachedResult(s.result);
      resultShare = shareOf(s.mode, s.context, realizedPct);
    } catch (e) {
      error = e.message;
    }
  }

  // One dialog, two callers. ConfirmModal exists to replace the browser's confirm(),
  // which can't be themed and blocks the event loop while it's up.
  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let onConfirmYes = $state(() => {});

  function askConfirm(message, onyes) {
    confirmMessage = message;
    onConfirmYes = onyes;
    confirmOpen = true;
  }

  function removeScenario(id) {
    askConfirm($t('taxcalc.page.confirmDeleteScenario'), async () => {
      try {
        await taxcalcApi.deleteScenario(id);
        loadScenarios();
      } catch (e) {
        error = e.message;
      }
    });
  }

  function newProfile() {
    editId = null;
    editorOpen = true;
  }
  function editProfile(id) {
    editId = id;
    editorOpen = true;
  }
  function removeProfile(id) {
    askConfirm($t('taxcalc.page.confirmDeleteProfile'), async () => {
      await taxcalcApi.deleteProfile(id);
      if (profileId === id) profileId = '';
      loadProfiles();
    });
  }

  // Fill the itemized inputs from a journal breakdown (realized PnL split by asset class).
  // V2: the "+" of the New label becomes an icon.
  const newLabel = $derived($t('taxcalc.page.newProfile').replace(/^\+\s*/, ''));

  function applyJournal(v) {
    mode = 'itemized';
    context = 'trading';
    realizedCapitalGains = v.realized_capital_gains;
    derivativeGains = v.derivative_gains;
    cryptoGains = v.crypto_gains;
    if (v.long_term !== undefined) {
      longCapital = v.long_term?.capital ?? '';
      longCrypto = v.long_term?.crypto ?? '';
    }
    if (v.proceeds?.crypto != null) proceedsCrypto = v.proceeds.crypto;
    const profCcy = selectedProfile?.currency;
    journalNote =
      profCcy && v.currency && profCcy !== v.currency
        ? $t('taxcalc.page.journalNoteMismatch', { currency: v.currency, profileCurrency: profCcy })
        : $t('taxcalc.page.journalNoteLoaded', { currency: v.currency });
  }
</script>

<div class="page taxcalc v2">
  <header>
    <h1>{$t('taxcalc.page.title')}</h1>
    <span class="muted">{$t('taxcalc.page.subtitle')}</span>
    <p class="disclaimer"><Icon name="info" size={14} /><span>{$t('taxcalc.page.disclaimer')}</span></p>
  </header>

  <ErrorText error={error} copyable />

  <div class="mobile-profile-bar">
    <button class="mobile-new-profile primary sm" onclick={newProfile}>{$t('taxcalc.page.newProfile')}</button>
    <button class="mobile-profiles-toggle" aria-expanded={mobileProfilesOpen} aria-controls="taxcalc-profiles"
      onclick={() => (mobileProfilesOpen = !mobileProfilesOpen)}>
      {$t('taxcalc.page.profiles')} <span class="muted">{profiles.length}</span>
      <Icon name={mobileProfilesOpen ? 'chevron-up' : 'chevron-down'} size={16} />
    </button>
  </div>

  <div class="cols">
    <div class="leftcol">
      {@render profilesAside()}
      {@render historyBlock()}
    </div>

    <section class="calc">
      <div class="tx-card">
        <div class="tx-sec">{@render scenarioRows()}</div>
        <div class="tx-sec">
          <div class="tx-sec-head">
            <h3>{mode === 'summary' ? $t('taxcalc.page.summary') : $t('taxcalc.page.itemized')}</h3>
            <span class="tx-ccy">{selectedProfile?.currency || 'USD'}</span>
            <span class="tx-fill">{@render sourceButtons()}</span>
          </div>
          <div class="tx-figs">{@render figuresBlock()}</div>
        </div>
        <div class="tx-foot">{@render actionsRow()}</div>
      </div>

      {#if result}
        {@render resultBand()}
        <ResultBreakdown {result} />
      {/if}

      <LossRegistry
        {profileId}
        {taxYear}
        currency={selectedProfile?.currency || 'USD'}
        {result}
        bind:hasRows={registryHasRows}
      />
    </section>
  </div>
</div>

{#snippet resultBand()}
<!-- The final brief: the estimated tax, its rate and rules, the composition of the tax and one
     cell per taxed line. Same numbers as the breakdown below. -->
<HeroBand label={$t('taxcalc.page.estimatedTax')}>
  <div class="tx-band-main">
    <div class="band-label">{$t('taxcalc.page.estimatedTax')} · <span class="tx-mono">{result.regime?.year ?? taxYear}</span></div>
    <div class="tx-band-amt">{fmtMoney(result.total_tax, result.currency)}</div>
    <div class="tx-band-meta">
      <span class="tx-band-chip">{fmtPct(result.effective_rate_pct)}</span>
      <span>{[$t('dashboard.widgets.taxcalc.effectiveRate'), result.regime?.id !== 'custom_flat' ? result.regime?.label : ''].filter(Boolean).join(' · ')}</span>
      {#if result.regime && result.regime.id !== 'custom_flat'}<RegimeInfo info={result.regime} size={12} />{/if}
    </div>
    {#if taxParts.length}
      <div class="tx-bar" aria-hidden="true">
        {#each taxParts as l, i (i)}<i class="tx-c{i % 6}" style:flex-grow={l.tax}></i>{/each}
      </div>
    {/if}
  </div>
  <div class="tx-band-kpis">
    <div class="tx-kpi">
      <div class="tx-kpi-l">{$t('taxcalc.breakdown.base')}</div>
      <div class="tx-kpi-v">{fmtMoney(result.total_base, result.currency)}</div>
      {#if resultShare != null}<div class="tx-kpi-s">{$t('taxcalc.page.realizedShare')} <span class="tx-mono">{resultShare}</span></div>{/if}
    </div>
    {#each taxParts as l, i (i)}
      <div class="tx-kpi">
        <div class="tx-kpi-l"><i class="tx-sq tx-c{i % 6}"></i>{l.label}</div>
        <div class="tx-kpi-v">{fmtMoney(l.tax, result.currency)}</div>
        {#if l.rate_pct != null}<div class="tx-kpi-s">{$t('taxcalc.breakdown.rate')} <span class="tx-mono">{fmtPct(l.rate_pct)}</span></div>{/if}
      </div>
    {/each}
  </div>
</HeroBand>
{/snippet}

{#snippet scenarioRows()}
<div class="row">
  <div class="fld grow">
    <span class="fld-label">
      {$t('taxcalc.page.profile')}
      {#if selectedProfile}<RegimeInfo info={regimeInfo} />{/if}
    </span>
    <Dropdown
      value={profileId}
      options={profileOptions}
      placeholder={$t('taxcalc.page.selectProfile')}
      ariaLabel={$t('taxcalc.page.profile')}
      onpick={pickProfile}
    />
  </div>
  <label class="tx-year">
    {$t('taxcalc.loadJournal.taxYear')}
    <input type="number" bind:value={taxYear} />
    {#if span}<span class="muted small">{$t('taxcalc.regime.yearSpan', { ...span, year: taxYear })}</span>{/if}
  </label>
</div>

<div class="row">
  <label class="grow">
    {$t('taxcalc.page.scenarioName')}
    <input bind:value={name} />
  </label>
  <div class="toggles">
    <div class="toggle">
      <button class:on={context === 'investing'} onclick={() => (context = 'investing')}>{$t('taxcalc.page.investing')}</button>
      <button class:on={context === 'trading'} onclick={() => (context = 'trading')}>{$t('taxcalc.page.trading')}</button>
    </div>
    <div class="toggle">
      <button class:on={mode === 'summary'} onclick={() => (mode = 'summary')}>{$t('taxcalc.page.summary')}</button>
      <button class:on={mode === 'itemized'} onclick={() => (mode = 'itemized')}>{$t('taxcalc.page.itemized')}</button>
    </div>
  </div>
</div>
{/snippet}

{#snippet sourceButtons()}
<button
  class="source-action"
  disabled={!journalInstalled}
  title={journalInstalled ? undefined : $t('taxcalc.page.journalRequired')}
  onclick={() => (journalOpen = true)}
>
  <span class="source-action-icon"><Icon name="book-open" size={15} strokeWidth={1.8} /></span>
  {$t('taxcalc.page.loadTradingJournal')}
</button>
<!-- Same three numbers, read from the account instead of the book. -->
<button class="source-action" onclick={() => (brokerOpen = true)}>
  <span class="source-action-icon"><Icon name="briefcase" size={15} strokeWidth={1.8} /></span>
  {$t('taxcalc.page.loadFromBroker')}
</button>
{/snippet}

{#snippet figuresBlock()}
{#if mode === 'summary'}
  <div class="grid">
    <label>
      {$t('taxcalc.page.investedAtStart')}
      <input type="number" step="0.01" bind:value={startValue} />
    </label>
    <label>
      {$t('taxcalc.page.stackNow')}
      <input type="number" step="0.01" bind:value={endValue} />
    </label>
    <label>
      {$t('taxcalc.page.contributions')}
      <input type="number" step="0.01" bind:value={contributions} />
    </label>
    <label>
      {$t('taxcalc.page.withdrawals')}
      <input type="number" step="0.01" bind:value={withdrawals} />
    </label>
    {#if context === 'investing'}
      <label>
        {$t('taxcalc.page.realizedShare')}
        <input type="number" step="1" min="0" max="100" bind:value={realizedPct} />
      </label>
    {/if}
  </div>
  <p class="muted small tx-formula"><Icon name="info" size={13} />{$t('taxcalc.page.gainFormula')}</p>
{:else}
  {#if journalNote}<p class="note small" use:copyLog={journalNote}>{journalNote}</p>{/if}
  <div class="grid">
    <label>
      {$t('taxcalc.loadJournal.capitalGains')}
      <input type="number" step="0.01" bind:value={realizedCapitalGains} />
    </label>
    <label>
      {$t('taxcalc.page.dividends')}
      <input type="number" step="0.01" bind:value={dividends} />
    </label>
    <label>
      {$t('taxcalc.page.interestIncome')}
      <input type="number" step="0.01" bind:value={interestIncome} />
    </label>
    <label>
      {$t('taxcalc.page.derivativeGainsLabel')}
      <input type="number" step="0.01" bind:value={derivativeGains} />
    </label>
    <label>
      {$t('taxcalc.loadJournal.cryptoGains')}
      <input type="number" step="0.01" bind:value={cryptoGains} />
    </label>
    {#if !registryHasRows}
      <label>
        {$t('taxcalc.page.priorLossesCarried')}
        <input type="number" step="0.01" bind:value={priorLossesCarried} />
      </label>
    {/if}
  </div>
{/if}

{#if reads('other_income') || reads('marginal_rate') || (reads('long_term') && mode === 'itemized' && (longDays('capital') || longDays('crypto'))) || reads('proceeds')}
  <div class="grid">
    {#if reads('other_income')}
      <label>
        {$t('taxcalc.page.otherIncome')}
        <input type="number" step="0.01" min="0" bind:value={otherIncome} placeholder="0" />
      </label>
    {/if}
    {#if reads('marginal_rate')}
      <label>
        {$t('taxcalc.page.marginalRate')}
        <input
          type="number"
          step="0.1"
          min="0"
          max="100"
          bind:value={marginalRate}
          placeholder={selectedProfile?.marginal_income_rate ?? ''}
        />
      </label>
    {/if}
    {#if reads('long_term') && mode === 'itemized' && longDays('capital')}
      <label>
        {$t('taxcalc.page.longTermCapital', { days: longDays('capital') })}
        <input type="number" step="0.01" bind:value={longCapital} placeholder="0" />
      </label>
    {/if}
    {#if reads('long_term') && mode === 'itemized' && longDays('crypto')}
      <label>
        {$t('taxcalc.page.longTermCrypto', { days: longDays('crypto') })}
        <input type="number" step="0.01" bind:value={longCrypto} placeholder="0" />
      </label>
    {/if}
    {#if reads('proceeds')}
      <label>
        {$t('taxcalc.page.cryptoProceeds')}
        <input type="number" step="0.01" min="0" bind:value={proceedsCrypto} placeholder="" />
      </label>
    {/if}
  </div>
  {#if reads('other_income')}<p class="muted small">{$t('taxcalc.page.otherIncomeHint')}</p>{/if}
{/if}

{#if (context === 'investing' && isCustomRegime) || profileHasWealthTax}
  <div class="grid">
    {#if context === 'investing' && isCustomRegime}
      <label>
        {$t('taxcalc.page.holdingPeriodDays')}
        <input type="number" step="1" min="0" placeholder={$t('taxcalc.page.unspecified')} bind:value={holdingDays} />
      </label>
    {/if}
    {#if profileHasWealthTax}
      <label>
        {$t('taxcalc.page.portfolioValueWealthTax')}
        <input type="number" step="0.01" bind:value={wealthTaxValue} />
      </label>
    {/if}
  </div>
  {#if context === 'investing' && isCustomRegime}
    <p class="muted small">{$t('taxcalc.page.holdingDaysHint')}</p>
  {/if}
{/if}
{/snippet}

{#snippet actionsRow()}
<div class="actions-row">
  {#if saveNote}<span class="note small">{saveNote}</span>{/if}
  <button class="ghost" onclick={saveToHistory} disabled={saving}>
    <Icon name="save" size={14} />{saving ? $t('common.saving') : $t('taxcalc.page.saveToHistory')}
  </button>
  <button class="primary" onclick={compute} disabled={computing}>
    <Icon name="receipt" size={14} />{computing ? $t('taxcalc.page.computing') : $t('taxcalc.page.calculateTax')}
  </button>
</div>
{/snippet}

{#snippet profilesAside()}
<aside id="taxcalc-profiles" class="profiles" class:mobile-open={mobileProfilesOpen}>
  <div class="aside-head">
    <h2>{$t('taxcalc.page.profiles')}</h2>
    <button class="primary sm" onclick={newProfile}>
      <Icon name="plus" size={14} />{newLabel}
    </button>
  </div>
  <div class="profile-list">
    {#each profiles as p (p.id)}
      <div class="profile {p.id === profileId ? 'active' : ''}">
        <div class="pick-row">
          <button class="pick" onclick={() => (profileId = p.id)}>
            <strong>{p.name}</strong>
            <span class="muted">{p.country} · {p.person_type} · {p.currency}</span>
          </button>
          <RegimeInfo info={templates.find((x) => x.regime === p.regime)} />
        </div>
        <div class="actions">
          <button class="link icon" aria-label={$t('taxcalc.page.edit')} title={$t('taxcalc.page.edit')} onclick={() => editProfile(p.id)}>
            <Icon name="pencil" size={14} />
          </button>
          <button class="link red icon" aria-label={$t('common.delete')} title={$t('common.delete')} onclick={() => removeProfile(p.id)}>
            <Icon name="trash" size={14} />
          </button>
        </div>
      </div>
    {/each}
    {#if profiles.length === 0}
      <p class="muted small">{$t('taxcalc.page.noProfiles')}</p>
    {/if}
  </div>
</aside>
{/snippet}

{#snippet historyBlock()}
{#if scenarios.length}
  <div class="history">
    <h2>{$t('taxcalc.page.history')}<span class="hist-count">{scenarios.length}</span></h2>
    <div class="hist-list">
    {#each scenarios as s (s.id)}
      <div class="hist-row">
        <span class="hist-ico" aria-hidden="true"><Icon name="history" size={14} /></span>
        <button class="hist-open" onclick={() => openScenario(s.id)}>
          <strong>{s.name}</strong>
          <span class="muted small">
            {s.tax_year} · {s.context} · {s.mode}{s.result
              ? ` · ${fmtMoney(s.result.total_tax, s.result.currency)}`
              : ''}
          </span>
        </button>
        <button class="link red icon" aria-label={$t('common.delete')} title={$t('common.delete')} onclick={() => removeScenario(s.id)}>
          <Icon name="trash" size={14} />
        </button>
      </div>
    {/each}
    </div>
  </div>
{/if}
{/snippet}

<!-- No title: the message is a full question, and taxcalc has no "Delete" string of its
     own — inventing one would mean inventing seven translations. -->
<!-- The dialogs render beside the page frame: this hook scopes their V2 field look. -->
<div class="taxcalc-dlg">
  <ConfirmModal
    bind:open={confirmOpen}
    message={confirmMessage}
    confirmLabel={$t('common.ok')}
    cancelLabel={$t('common.cancel')}
    danger
    onconfirm={onConfirmYes}
  />

  <ProfileEditor bind:open={editorOpen} {editId} {templates} onsaved={loadProfiles} />
  <LoadJournalModal
    bind:open={journalOpen}
    profileCurrency={selectedProfile?.currency || ''}
    onapply={applyJournal}
  />
  <BrokerTaxModal
    bind:open={brokerOpen}
    {profileId}
    profileCurrency={selectedProfile?.currency || ''}
    onapply={applyJournal}
  />
</div>

<style>
  /* Only a scope hook for the dialogs: no box of its own. */
  .taxcalc-dlg {
    display: contents;
  }
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: var(--space-6);
    gap: var(--space-4);
    overflow-y: auto;
  }
  header {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
  }
  /* Full-width row under the title, so it reads as a footnote to the page, not to the subtitle. */
  .disclaimer {
    flex-basis: 100%;
    max-width: 78ch;
    font-size: var(--text-xs);
    color: var(--faint, var(--muted));
    line-height: 1.5;
  }
  h1 {
    font-size: var(--text-lg);
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
  }
  h2 {
    font-size: 0.95rem;
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
  }
  .cols {
    display: grid;
    grid-template-columns: 280px 1fr;
    gap: var(--space-6);
    align-items: start;
  }
  /* Sticky sidebar: header stays pinned, the profile list scrolls on its own
     when it outgrows the viewport (no visible scrollbar). */
  .profiles {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    position: sticky;
    top: var(--space-4);
    max-height: calc(100vh - var(--space-8));
  }
  .aside-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex: none;
  }
  .profile-list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    overflow-y: auto;
    min-height: 0;
    scrollbar-width: none; /* Firefox */
    -ms-overflow-style: none; /* IE/Edge */
  }
  .profile-list::-webkit-scrollbar {
    display: none; /* Chrome/Safari */
  }
  .profile {
    display: flex;
    align-items: center;
    border: 0.5px solid var(--border);
    border-left: 1.5px solid transparent;
    border-radius: 0;
    overflow: hidden;
  }
  .profile.active {
    border-left-color: var(--accent);
    background: var(--surface-2);
  }
  .pick {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: left;
    background: transparent;
    border: none;
    padding: var(--space-2) var(--space-3);
    color: var(--text);
    cursor: pointer;
  }
  .actions {
    display: flex;
    gap: var(--space-1);
    padding-right: var(--space-2);
  }
  .calc {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: flex-end;
  }
  .grow {
    flex: 1;
  }
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }
  label,
  .fld {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-sm);
    color: var(--muted);
  }
  /* The Dropdown is a button, not a labelable control — the caption is a plain span. */
  .fld-label {
    line-height: 1.4;
  }
  .toggles {
    display: flex;
    gap: var(--space-3);
  }
  .toggle {
    display: flex;
    border: 0.5px solid var(--border-control);
    border-radius: 0;
    overflow: hidden;
  }
  .toggle button {
    background: transparent;
    border: none;
    color: var(--muted);
    padding: var(--space-2) var(--space-3);
    cursor: pointer;
    font-size: var(--text-base);
    transition: background-color var(--dur-fast) var(--ease);
  }
  .toggle button + button {
    border-left: 0.5px solid var(--border-control);
  }
  .toggle button.on {
    background: var(--surface-2);
    color: var(--text);
    font-weight: var(--fw-medium);
  }
  .source-action {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    height: var(--control-h);
    padding: 0 var(--space-3) 0 var(--space-2);
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--surface) 88%, var(--surface-2));
    box-shadow: var(--shadow-1);
    color: var(--text);
    font-size: var(--fs-body);
    font-weight: var(--fw-medium);
    letter-spacing: 0.01em;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease),
      color var(--dur-fast) var(--ease);
  }
  .source-action-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    color: var(--text-link);
  }
  .source-action:hover:not(:disabled) {
    background: var(--surface-2);
    border-color: color-mix(in srgb, var(--accent) 38%, var(--border-control));
  }
  .source-action:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .primary.sm {
    padding: var(--space-1) var(--space-3);
    font-size: var(--text-sm);
  }
  .note {
    color: var(--dim);
  }
  .actions-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .actions-row .primary {
    align-self: auto;
  }
  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .history {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: var(--space-4);
    padding-top: var(--space-4);
    border-top: 0.5px solid var(--border);
  }
  /* Saved scenarios scroll on their own once the list gets long (no visible bar). */
  .hist-list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-height: 340px;
    overflow-y: auto;
    scrollbar-width: none; /* Firefox */
    -ms-overflow-style: none; /* IE/Edge */
  }
  .hist-list::-webkit-scrollbar {
    display: none; /* Chrome/Safari */
  }
  .hist-row {
    display: flex;
    align-items: center;
    border: 0.5px solid var(--border);
    border-radius: 0;
    overflow: hidden;
  }
  .hist-open {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: left;
    background: transparent;
    border: none;
    padding: var(--space-2) var(--space-3);
    color: var(--text);
    cursor: pointer;
  }
  .hist-open:hover {
    background: var(--surface-2);
  }
  .hist-row .link {
    padding-right: var(--space-3);
  }
  .link {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--text-xs);
  }
  .link:hover {
    color: var(--text);
  }
  .link.red:hover {
    color: var(--red);
  }
  /* Icon-only delete: the label is the aria-label, so the button is just the glyph. */
  .link.icon {
    display: inline-flex;
    align-items: center;
    padding: var(--space-1);
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--text-xs);
  }
  .pick-row {
    flex: 1;
    display: flex;
    align-items: flex-start;
    gap: var(--space-1);
    min-width: 0;
  }
  .pick-row :global(.rinfo) {
    margin-top: var(--space-2);
  }
  .mobile-new-profile { display: none; }
  .mobile-profile-bar { display: none; }
  /* Below the desktop baseline the form column may not be wider than what is left of the
     page: its rows and toggles wrap instead. */
  @media (max-width: 1099px) {
    .cols { grid-template-columns: 280px minmax(0, 1fr); }
    .row, .toggles, .actions-row { flex-wrap: wrap; }
    .row > *, .toggles > * { min-width: 0; }
  }
  @media (max-width: 767px) {
    .page { padding: var(--space-3) var(--space-3) 80px; }
    .page > * { flex-shrink: 0; }
    .cols { grid-template-columns: minmax(0, 1fr); }
    .profiles { display: none; position: static; max-height: none; }
    .profiles.mobile-open { display: flex; }
    .profiles .aside-head { display: none; }
    .profile .actions .link { min-width: 44px; min-height: 44px; display: inline-flex; align-items: center; justify-content: center; }
    .pick { min-height: 44px; min-width: 0; overflow-wrap: anywhere; }
    .mobile-profile-bar { display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: center; }
    .mobile-profiles-toggle {
      display: inline-flex; align-items: center; gap: var(--space-2); min-height: 44px;
      padding: 0 var(--space-3); background: transparent; color: var(--text);
      border: var(--hairline) solid var(--border-control); border-radius: 0; cursor: pointer;
    }
    .mobile-new-profile { display: inline-flex; align-self: flex-start; min-height: 44px; align-items: center; }
    .actions-row button { min-height: 44px; }
    .hist-open { min-height: 44px; min-width: 0; overflow-wrap: anywhere; }
    .hist-row .link { min-width: 44px; min-height: 44px; justify-content: center; }
    .source-action { white-space: normal; height: auto; }
    .row, .toggles { flex-wrap: wrap; }
    .row > *, .toggles > * { min-width: 0; }
    .row > label, .row > .fld { flex: 1 1 100%; }
    .grid { grid-template-columns: minmax(0, 1fr); }
    .toggle button, .source-action { min-height: 44px; }
  }
</style>
