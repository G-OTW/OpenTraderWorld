<script>
  // The guards: the rules as sentences, what they hold now, and every trigger and restoration
  // newest first. A halt, a pause or a scale is cleared by hand with Resume.
  import Badge from '$lib/ui/Badge.svelte';
  import Button from '$lib/ui/Button.svelte';
  import EmptyState from '$lib/ui/EmptyState.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';

  let { guards = null, busy = false, onresume = () => {} } = $props();

  const when = (v) => (v && Number.isFinite(Date.parse(v)) ? new Date(v).toLocaleString() : '-');
  const tone = (kind) => (kind === 'halt' ? 'danger' : kind === 'pause' || kind === 'scale' ? 'warn' : 'success');
  const held = $derived(!!guards?.holds || (guards?.scale ?? 1) < 1);
  // V2 banner: the calm sentence reads as a title and a line under it ("…: …").
  const calmParts = $derived.by(() => {
    const text = $t('robots.guard.calm');
    const m = text.match(/^(.*?)\s?:\s+(.*)$/);
    if (!m) return [text, ''];
    return [m[1], m[2].charAt(0).toUpperCase() + m[2].slice(1)];
  });
</script>

<div class="guards">
  <div class="g-card">
  <section class="now" class:held>
    <span class="g-icon" aria-hidden="true"><Icon name="shield" size={16} /></span>
    {#if guards?.holds}
      <p class="holds">{guards.holds}</p>
    {:else if (guards?.scale ?? 1) < 1}
      <p class="holds">{$t('robots.guard.scaledNow', { scale: guards.scale })}</p>
    {:else}
      <p class="calm-v2"><b>{calmParts[0]}</b>{#if calmParts[1]}<span>{calmParts[1]}</span>{/if}</p>
      <span class="g-chip up">{$t('robots.guard.fullSize')}</span>
    {/if}
    {#if held}
      <Button size="sm" variant="primary" loading={busy} onclick={onresume}>{$t('robots.guard.resume')}</Button>
    {/if}
  </section>
  <section class="rules-box">
    <h4>{$t('robots.guard.rules')}</h4>
    {#if guards?.described?.length}
      <ol class="rules">{#each guards.described as d, i (i)}<li><span class="g-n">{i + 1}</span><span class="g-rule">{d}</span>{#if guards.rules?.[i]?.then?.kind}<span class="g-chip">{$t(`robots.guard.action.${guards.rules[i].then.kind}`)}</span>{/if}</li>{/each}</ol>
    {:else}
      <p class="calm">{$t('robots.guard.none')}</p>
    {/if}
  </section>
  </div>
  <section class="g-card timeline-box">
    <h4>{$t('robots.guard.timeline')}</h4>
    {#if guards?.timeline?.length}
      <ul class="timeline">
        {#each guards.timeline as e (e.id)}
          <li class="tl-{tone(e.action?.kind)}">
            <span class="tl-dot" aria-hidden="true"></span>
            <Badge tone={tone(e.action?.kind)}>{$t(`robots.guard.action.${e.action?.kind ?? 'restore'}`)}{#if e.action?.scale} x{e.action.scale}{/if}</Badge>
            <span class="what">
              {#if e.action?.until}{$t('robots.guard.until', { at: when(e.action.until) })}{/if}
              {#if e.trigger?.streak}{$t('robots.guard.streak', { n: e.trigger.streak })}{/if}
              {#if e.trigger?.drawdown_pct !== undefined}{$t('robots.guard.drawdown', { pct: e.trigger.drawdown_pct })}{/if}
              {#if e.trigger?.pnl !== undefined}{$t('robots.guard.windowPnl', { pnl: e.trigger.pnl })}{/if}
            </span>
            <time>{when(e.at)}</time>
            {#if e.cleared_at}<small>{$t('robots.guard.cleared', { at: when(e.cleared_at) })}</small>{/if}
          </li>
        {/each}
      </ul>
    {:else}
      <EmptyState icon="shield" title={$t('robots.guard.noEvents')} compact />
    {/if}
  </section>
</div>

<style>
  .guards {
    display: flex;
    flex-direction: column;
  }
  .now {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .holds {
    margin: 0;
  }
  .calm {
    margin: 0;
    color: var(--dim);
    font-size: var(--text-sm);
  }
  .rules {
    margin: 0;
    padding-left: var(--space-4);
    display: flex;
    flex-direction: column;
    font-size: var(--text-sm);
  }
  .rules li::marker {
    font-family: var(--mono);
    color: var(--dim);
  }
  .timeline {
    list-style: none;
    padding: 0;
  }
  .timeline li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
  }
  /* Action tags: mono caps, like the robot's other tags. */
  .timeline :global(.badge) {
    font-family: var(--mono);
  }
  .what {
    flex: 1;
    min-width: 0;
  }
  time {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }

  /* ── Design V2 (BOTS.md §3 Guards): status banner, numbered rules with type chips, timeline. ── */
  :global(:root) .guards { gap: var(--space-3); padding: 0; }
  :global(:root) .g-card { display: block; overflow: hidden; border-radius: var(--radius-lg); background: var(--bg-surface); box-shadow: var(--ring-surface); }
  :global(:root) .now { gap: var(--space-3); padding: 14px var(--space-4); flex-wrap: nowrap; background: color-mix(in srgb, var(--channel-1-bg) 35%, var(--bg-surface)); box-shadow: inset 0 -1px 0 var(--border-subtle); }
  :global(:root) .now.held { background: color-mix(in srgb, var(--warn-bg) 50%, var(--bg-surface)); }
  :global(:root) .g-icon { display: inline-flex; align-items: center; justify-content: center; flex: none; width: 36px; height: 36px; border-radius: 10px; background: var(--channel-1-bg); color: var(--channel-1); }
  :global(:root) .now.held .g-icon { background: var(--warn-bg); color: var(--warn); }
  :global(:root) .calm-v2 { display: flex; flex: 1; flex-direction: column; margin: 0; }
  :global(:root) .calm-v2 b { font-size: var(--text-14); font-weight: var(--weight-semibold); }
  :global(:root) .calm-v2 span { color: var(--text-muted); font-size: var(--text-12); }
  :global(:root) .holds { flex: 1; color: var(--text-primary); font-size: var(--text-13); font-weight: var(--weight-medium); }
  :global(:root) .g-chip { display: inline-flex; flex: none; padding: 0 6px; border-radius: 5px; background: var(--neutral-chip-bg); color: var(--neutral-chip); font-family: var(--font-mono); font-size: var(--text-11); font-weight: var(--weight-medium); line-height: 19px; }
  :global(:root) .g-chip.up { background: var(--up-bg); color: var(--up); }
  :global(:root) .rules-box { padding: 0 var(--space-2) var(--space-2); }
  :global(:root) h4 { display: flex; align-items: center; min-height: 46px; margin: 0; padding: 0 var(--space-2); color: var(--text-primary); font-size: var(--text-14); font-weight: var(--weight-semibold); text-transform: none; letter-spacing: -0.01em; }
  :global(:root) .timeline-box > h4 { padding: 0 var(--space-4); }
  :global(:root) .rules { gap: var(--space-1); padding: 0; list-style: none; }
  :global(:root) .rules li { display: flex; align-items: center; gap: var(--space-3); min-height: 42px; padding: 0 var(--space-2); border-radius: 8px; background: var(--bg-subtle); font-size: var(--text-13); font-weight: var(--weight-medium); }
  :global(:root) .g-rule { flex: 1; min-width: 0; }
  :global(:root) .g-rule::first-letter { text-transform: uppercase; }
  :global(:root) .g-n { display: inline-flex; align-items: center; justify-content: center; flex: none; width: 22px; height: 22px; border-radius: 6px; background: var(--bg-active); color: var(--text-on-active); font-family: var(--font-mono); font-size: var(--text-11); }
  :global(:root) .rules-box .calm { padding: 0 var(--space-2) var(--space-2); }
  :global(:root) .timeline { margin: 0 var(--space-4) var(--space-3); border-top: none; }
  :global(:root) .timeline li { position: relative; gap: var(--space-2) var(--space-3); min-height: 40px; padding: var(--space-1) 0 var(--space-1) 28px; border-bottom: none; box-shadow: inset 0 -1px 0 var(--border-subtle); }
  :global(:root) .timeline li:last-child { box-shadow: none; }
  :global(:root) .tl-dot { display: block; position: absolute; left: 4px; top: 50%; width: 9px; height: 9px; margin-top: -4.5px; border-radius: 50%; background: var(--text-muted); }
  :global(:root) .timeline li + li::before { content: ''; position: absolute; left: 8px; top: -50%; height: 100%; width: 1px; background: var(--border); }
  :global(:root) .tl-success .tl-dot { background: var(--up); }
  :global(:root) .tl-warn .tl-dot { background: var(--channel-2); }
  :global(:root) .tl-danger .tl-dot { background: var(--down); }
  :global(:root) .timeline :global(.badge) { padding: 0 6px; border: none; border-radius: 5px; font-size: var(--text-11); font-weight: var(--weight-medium); letter-spacing: 0; line-height: 19px; text-transform: uppercase; background: var(--neutral-chip-bg); color: var(--neutral-chip); }
  :global(:root) .timeline :global(.badge.green) { background: var(--up-bg); color: var(--up); }
  :global(:root) .timeline :global(.badge.amber) { background: var(--warn-bg); color: var(--warn); }
  :global(:root) .timeline :global(.badge.red) { background: var(--down-bg); color: var(--down); }
  :global(:root) .what { font-size: var(--text-13); }
  :global(:root) time { font-size: var(--text-12); color: var(--text-muted); }
  :global(:root) small { font-size: var(--text-12); color: var(--text-muted); }
</style>
