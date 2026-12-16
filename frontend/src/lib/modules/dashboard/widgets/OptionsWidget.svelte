<script>
  // Options widgets, each a `variant`, over the module's own reads: the saved strategies,
  // the pure strategy evaluation, and a chain snapshot. Nothing new server-side.
  //
  // Config: { variant, connectorId, underlying, assetType, strategyId, days, limit }.
  //  - `connectorId` is the broker or data source the spot and the chain are read from
  //    (one granted to Options). Unset: the first ready one, preferring the provider a
  //    strategy was saved with.
  //  - `underlying` narrows the strategies to one asset and is the chain's underlying.
  //  - `strategyId` narrows to one saved strategy; unset is every one that matches.
  // A strategy is evaluated at the spot its connector reads now, so payoff, greeks, margin
  // and assignment warnings are today's, never a stale copy.
  import { optionsApi } from '$lib/modules/options/api.js';
  import { connectorsApi, allows, isReady } from '$lib/connectors/api.js';
  import { fmtMoney, fmtSignedMoney, fmtNum, fmtPct } from '$lib/format.js';
  import { t } from '$lib/i18n';
  import Icon from '$lib/ui/Icon.svelte';
  import WidgetState from './WidgetState.svelte';
  import Stat from './parts/Stat.svelte';
  import Spark from './parts/Spark.svelte';
  import { livePulse, LIVE } from '../live.svelte.js';

  let { item, editing } = $props();
  const variant = $derived(item.config?.variant ?? 'strategies');
  const limit = $derived(Math.max(1, Math.min(50, item.config?.limit ?? 8)));
  const days = $derived(Math.max(1, Math.min(365, item.config?.days ?? 14)));
  const underlying = $derived(item.config?.underlying || '');
  const assetType = $derived(item.config?.assetType || 'equity');
  const strategyId = $derived(item.config?.strategyId || '');
  const connectorId = $derived(item.config?.connectorId || '');

  const CHAIN_PROVIDERS = ['ibkr', 'massive', 'alpaca'];
  const EVALUATED = ['payoff', 'greeks', 'assignment', 'margin'];
  const needsEval = $derived(EVALUATED.includes(variant));

  let strategies = $state.raw(null);
  let connectors = $state.raw(null);
  let evals = $state.raw(null); // [{ s, ev, spot, error }]
  let snap = $state.raw(null);
  let err = $state('');

  const live = livePulse(LIVE.options);

  $effect(() => {
    live.n;
    if (editing) return;
    let alive = true;
    Promise.all([optionsApi.strategies.list(), connectors ?? connectorsApi.list()])
      .then(([s, c]) => {
        if (!alive) return;
        strategies = s;
        if (!connectors) connectors = c.filter((x) => CHAIN_PROVIDERS.includes(x.provider) && isReady(x) && allows(x, 'options'));
      })
      .catch((e) => { if (alive) err = e.message; });
    return () => { alive = false; };
  });

  // The strategies this card speaks for: one asset, one strategy, or all.
  const shown = $derived(
    (strategies ?? [])
      .filter((s) => !underlying || s.underlying === underlying)
      .filter((s) => !strategyId || s.id === strategyId)
  );

  function sourceFor(provider) {
    const list = connectors ?? [];
    if (connectorId) return list.find((c) => c.id === connectorId) ?? null;
    return list.find((c) => c.provider === provider) ?? list[0] ?? null;
  }
  const sourceName = $derived(sourceFor(shown[0]?.provider)?.name ?? '');

  const today = () => new Date().toISOString().slice(0, 10);
  const expired = (s) => s.legs.some((l) => l.kind !== 'stock' && l.expiry && l.expiry < today());

  // Evaluate each strategy at the spot its source reads now, one spot read per underlying.
  const evalKey = $derived(needsEval && strategies && connectors ? `${shown.map((s) => s.id + s.updated_at).join(',')}|${connectorId}|${live.n}` : '');
  $effect(() => {
    if (editing || !evalKey) return;
    const list = variant === 'payoff' ? shown.slice(0, 1) : shown;
    let alive = true;
    const spots = new Map();
    const spotOf = (s) => {
      const src = sourceFor(s.provider);
      if (!src) return Promise.reject(new Error($t('dashboard.widgets.options.noSource')));
      const key = `${src.id}|${s.underlying}|${s.asset_type}`;
      if (!spots.has(key)) {
        spots.set(key, optionsApi.expiries({ connector_id: src.id, underlying: s.underlying, asset_type: s.asset_type }).then((r) => r.spot));
      }
      return spots.get(key);
    };
    Promise.all(
      list.map(async (s) => {
        if (expired(s)) return { s, error: $t('dashboard.widgets.options.expired') };
        try {
          const spot = await spotOf(s);
          if (!(spot > 0)) return { s, error: $t('dashboard.widgets.options.noSpot') };
          const style = s.asset_type === 'index' ? 'european' : 'american';
          const ev = await optionsApi.evaluate({ spot, style, legs: s.legs });
          return { s, ev, spot };
        } catch (e) {
          return { s, error: e.message };
        }
      })
    ).then((r) => { if (alive) evals = r; });
    return () => { alive = false; };
  });

  // Chain snapshot: the nearest expiry at least a day out, strikes within 5 % of spot.
  const snapKey = $derived(variant === 'snapshot' && connectors ? `${underlying}|${assetType}|${connectorId}|${live.n}` : '');
  $effect(() => {
    if (editing || !snapKey) return;
    const src = sourceFor(null);
    if (!underlying) { snap = { empty: 'pick' }; return; }
    if (!src) { snap = { empty: 'source' }; return; }
    let alive = true;
    (async () => {
      const ex = await optionsApi.expiries({ connector_id: src.id, underlying, asset_type: assetType });
      const next = (ex.expiries ?? []).find((e) => e.dte >= 1);
      if (!next || !(ex.spot > 0)) return { spot: ex.spot, none: true };
      const chain = await optionsApi.chain({
        connector_id: src.id, underlying, asset_type: assetType, expiries: [next.date],
        strike_lo: ex.spot * 0.95, strike_hi: ex.spot * 1.05
      });
      return { spot: chain.spot ?? ex.spot, expiry: next.date, dte: next.dte, rows: chain.rows ?? [], notices: chain.notices ?? [] };
    })()
      .then((r) => { if (alive) snap = r; })
      .catch((e) => { if (alive) err = e.message; });
    return () => { alive = false; };
  });

  const snapshot = $derived.by(() => {
    if (!snap?.rows?.length) return null;
    const spot = snap.spot;
    const strikes = [...new Set(snap.rows.map((r) => r.strike))];
    const atm = strikes.reduce((a, k) => (Math.abs(k - spot) < Math.abs(a - spot) ? k : a), strikes[0]);
    const at = snap.rows.filter((r) => r.strike === atm);
    const ivs = at.map((r) => r.iv_mid ?? r.provider_iv).filter(Number.isFinite);
    const mids = at.map((r) => r.mid).filter(Number.isFinite);
    const straddle = mids.length === 2 ? mids[0] + mids[1] : null;
    const tot = (call, key) => snap.rows.filter((r) => r.call === call).reduce((n, r) => n + (Number.isFinite(r[key]) ? r[key] : 0), 0);
    const ratio = (key) => { const c = tot(true, key); return c > 0 ? tot(false, key) / c : null; };
    return {
      spot, atm,
      iv: ivs.length ? ivs.reduce((a, b) => a + b, 0) / ivs.length : null,
      move: straddle, movePct: straddle != null ? (straddle / spot) * 100 : null,
      pcVolume: ratio('volume'), pcOi: ratio('open_interest')
    };
  });

  // ── Pure reads of the saved legs ─────────────────────────────────────────
  const mult = (l) => (l.kind === 'stock' ? 1 : 100);
  const premium = (s) => s.legs.reduce((n, l) => n - (l.qty ?? 0) * (l.price ?? 0) * mult(l), 0);
  const nearest = (s) => s.legs.map((l) => l.expiry).filter(Boolean).sort()[0] ?? null;
  const dte = (iso) => (iso ? Math.round((Date.parse(`${iso}T00:00:00`) - Date.parse(`${today()}T00:00:00`)) / 86400000) : null);
  const legLabel = (l) => `${l.qty > 0 ? '+' : ''}${l.qty} ${l.kind === 'stock' ? '' : `${fmtNum(l.strike, 2)} `}${l.kind}`;

  const expiring = $derived(
    shown
      .flatMap((s) => s.legs.filter((l) => l.expiry).map((l) => ({ s, l, d: dte(l.expiry) })))
      .filter(({ d }) => d != null && d >= 0 && d <= days)
      .sort((a, b) => a.d - b.d)
      .slice(0, limit)
  );

  const usd = (v) => (v == null ? '—' : fmtMoney(v, 'USD'));
  const signedUsd = (v) => (v == null ? '—' : fmtSignedMoney(v, 'USD'));
  const tone = (v) => (v > 0 ? 'pos' : v < 0 ? 'neg' : '');

  const ok = $derived((evals ?? []).filter((e) => e.ev));
  const failed = $derived((evals ?? []).filter((e) => e.error));
  const first = $derived(ok[0] ?? null);
  const greeks = $derived.by(() => {
    const g = { delta: 0, gamma: 0, theta: 0, vega: 0 };
    let any = false;
    for (const { ev } of ok) {
      if (!ev.greeks) continue;
      any = true;
      for (const k of Object.keys(g)) g[k] += ev.greeks[k] ?? 0;
    }
    return any ? g : null;
  });
  const margin = $derived(ok.reduce((n, { ev }) => ({ req: n.req + (ev.margin?.requirement ?? 0), bp: n.bp + (ev.margin?.buying_power ?? 0) }), { req: 0, bp: 0 }));
  const atRisk = $derived(
    ok.flatMap(({ s, ev }) => (ev.warnings ?? []).filter((w) => w.code === 'early_assignment').map((w) => ({ s, w }))).slice(0, limit)
  );

  const scope = $derived(
    strategyId ? (shown[0]?.name ?? '') : underlying || $t('dashboard.widgets.options.allStrategies')
  );

  const loading = $derived(
    strategies === null || (needsEval && shown.length > 0 && evals === null) || (variant === 'snapshot' && snap === null && !err)
  );
</script>

<WidgetState {editing} error={err} {loading} preview={$t('dashboard.widgets.options.preview')} rows={4}>
  {#if variant !== 'snapshot' && shown.length === 0}
    <p class="w-state">{$t('dashboard.widgets.options.noStrategies')}</p>
  {:else if variant === 'strategies'}
    <ul class="w-list">
      {#each shown.slice(0, limit) as s (s.id)}
        {@const p = premium(s)}
        {@const n = nearest(s)}
        <li class="w-row">
          <span class="stackcol grow">
            <span class="w-name">{s.name}</span>
            <span class="w-sub w-name">{s.underlying} · {$t('dashboard.widgets.options.legs', { n: s.legs.length })}{n ? ` · ${dte(n)} d` : ''}</span>
          </span>
          <span class="w-num" class:w-pos={p > 0} class:w-neg={p < 0}>{signedUsd(p)}</span>
        </li>
      {/each}
    </ul>
  {:else if variant === 'expiring'}
    {#if expiring.length === 0}
      <p class="w-state">{$t('dashboard.widgets.options.noExpiring', { n: days })}</p>
    {:else}
      <ul class="w-list">
        {#each expiring as { s, l, d }, i (s.id + i)}
          <li class="w-row">
            <span class="w-dot" style:background={d <= 3 ? 'var(--red)' : d <= 7 ? 'var(--amber)' : 'var(--accent)'}></span>
            <span class="stackcol grow">
              <span class="w-name">{s.underlying} {legLabel(l)}</span>
              <span class="w-sub w-name">{s.name}</span>
            </span>
            <span class="w-num">{d} d</span>
          </li>
        {/each}
      </ul>
    {/if}
  {:else if failed.length && !ok.length}
    <p class="w-state">{failed[0].s.name}: {failed[0].error}</p>
  {:else if variant === 'payoff' && first}
    {@const ev = first.ev}
    <div class="w-body">
      <span class="w-sub">{first.s.name} · {$t('dashboard.widgets.options.spot')} {fmtNum(first.spot, 2)}</span>
      <Spark
        values={ev.payoff.map((p) => p.at_expiry)}
        labels={ev.payoff.map((p) => fmtNum(p.spot, 2))}
        label={$t('dashboard.widgets.options.atExpiry')}
        valueFormat={signedUsd}
        height={64}
      />
      <div class="split">
        <span class="w-sub">{$t('dashboard.widgets.options.maxProfit')} <b class="w-num w-pos">{ev.max_profit == null ? '∞' : signedUsd(ev.max_profit)}</b></span>
        <span class="w-sub">{$t('dashboard.widgets.options.maxLoss')} <b class="w-num w-neg">{ev.max_loss == null ? '−∞' : signedUsd(ev.max_loss)}</b></span>
        <span class="w-sub">{$t('dashboard.widgets.options.breakevens')} <b class="w-num">{ev.breakevens.map((b) => fmtNum(b, 2)).join(' / ') || '—'}</b></span>
        {#if ev.pop != null}<span class="w-sub">{$t('dashboard.widgets.options.pop')} <b class="w-num">{fmtPct(ev.pop * 100, 0)}</b></span>{/if}
      </div>
    </div>
  {:else if variant === 'greeks'}
    {#if !greeks}
      <p class="w-state">{$t('dashboard.widgets.options.noGreeks')}</p>
    {:else}
      <div class="w-body">
        <span class="w-sub">{scope}</span>
        <div class="grid">
          {#each [['delta', 2], ['gamma', 4], ['theta', 2], ['vega', 2]] as [k, d] (k)}
            <span class="cell">
              <span class="w-eyebrow">{$t(`dashboard.widgets.options.greek.${k}`)}</span>
              <b class="w-num" class:w-pos={greeks[k] > 0} class:w-neg={greeks[k] < 0}>{greeks[k] > 0 ? '+' : greeks[k] < 0 ? '−' : ''}{fmtNum(Math.abs(greeks[k]), d)}</b>
            </span>
          {/each}
        </div>
      </div>
    {/if}
  {:else if variant === 'assignment'}
    {#if atRisk.length === 0}
      <p class="w-state">{$t('dashboard.widgets.options.noRisk')}</p>
    {:else}
      <ul class="w-list">
        {#each atRisk as { s, w }, i (s.id + i)}
          <li class="w-row stack">
            <span class="line">
              <span class="alert"><Icon name="alert-triangle" size={14} /></span>
              <span class="w-name grow">{s.name}</span>
              <span class="w-sub when">{s.underlying}</span>
            </span>
            <span class="w-name w-sub reason">{w.message}</span>
          </li>
        {/each}
      </ul>
    {/if}
  {:else if variant === 'margin'}
    <div class="w-body">
      <Stat value={usd(margin.bp)} note={$t('dashboard.widgets.options.buyingPower', { scope })} />
      <span class="w-sub">{$t('dashboard.widgets.options.requirement')} <b class="w-num">{usd(margin.req)}</b></span>
    </div>
  {:else if variant === 'snapshot'}
    {#if snap?.empty === 'pick'}
      <p class="w-state">{$t('dashboard.widgets.options.pickUnderlying')}</p>
    {:else if snap?.empty === 'source'}
      <p class="w-state">{$t('dashboard.widgets.options.noSource')}</p>
    {:else if !snapshot}
      <p class="w-state">{$t('dashboard.widgets.options.noChain')}</p>
    {:else}
      <div class="w-body">
        <span class="w-sub">{underlying} · {sourceName} · {snap.expiry} ({snap.dte} d)</span>
        <div class="grid">
          <span class="cell"><span class="w-eyebrow">{$t('dashboard.widgets.options.spot')}</span><b class="w-num">{fmtNum(snapshot.spot, 2)}</b></span>
          <span class="cell"><span class="w-eyebrow">{$t('dashboard.widgets.options.atmIv')}</span><b class="w-num">{snapshot.iv == null ? '—' : fmtPct(snapshot.iv * 100, 1)}</b></span>
          <span class="cell"><span class="w-eyebrow">{$t('dashboard.widgets.options.expectedMove')}</span><b class="w-num">{snapshot.move == null ? '—' : `±${fmtNum(snapshot.move, 2)} (±${fmtPct(snapshot.movePct, 1)})`}</b></span>
          <span class="cell"><span class="w-eyebrow">{$t('dashboard.widgets.options.pcVolume')}</span><b class="w-num">{snapshot.pcVolume == null ? '—' : fmtNum(snapshot.pcVolume, 2)}</b></span>
          <span class="cell"><span class="w-eyebrow">{$t('dashboard.widgets.options.pcOi')}</span><b class="w-num">{snapshot.pcOi == null ? '—' : fmtNum(snapshot.pcOi, 2)}</b></span>
        </div>
        {#each snap.notices as n (n.code)}<span class="w-sub reason">{n.message}</span>{/each}
      </div>
    {/if}
  {/if}
</WidgetState>

<style>
  .grow {
    flex: 1;
    min-width: 0;
  }
  .when {
    flex-shrink: 0;
  }
  .stackcol {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .split {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    gap: var(--space-3);
  }
  .cell {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
  }
  .cell .w-num {
    margin-left: 0;
    text-align: left;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }
  .alert {
    display: inline-flex;
    flex-shrink: 0;
    color: var(--amber);
  }
  .reason {
    color: var(--dim);
    font-size: var(--text-xs);
  }
</style>
