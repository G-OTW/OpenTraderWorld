<script>
  // V2 top bar: the home exchange (dot, code, status) and the local time in one pill. A click
  // opens the detail: exchange status, local time with its zone, and a link to the markets.
  import Icon from '$lib/ui/Icon.svelte';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import { t, locale } from '$lib/i18n';
  import { tz } from '$lib/tz.svelte.js';
  import { homeExchange } from './home.svelte.js';

  let { now } = $props();

  let open = $state(false);
  const info = $derived(homeExchange.info);
  const status = $derived(info ? $t(info.open ? 'exchanges.open' : 'exchanges.closed') : '');

  function fmt(zoneName) {
    return new Intl.DateTimeFormat($locale, {
      timeZone: tz.value,
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
      ...(zoneName ? { timeZoneName: 'short' } : {})
    }).format(now);
  }
  const time = $derived(fmt(false));
  const timeWithZone = $derived(fmt(true));

  function onKey(e) {
    if (open && e.key === 'Escape') open = false;
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="mclock" use:clickOutside={() => (open = false)}>
  <button
    class="pill"
    class:on={open}
    aria-haspopup="true"
    aria-expanded={open}
    title={info ? `${info.name}: ${status}` : $t('shell.localTime')}
    onclick={() => (open = !open)}
  >
    {#if info}
      <span class="dot" class:open={info.open}></span>
      <span class="code">{info.code}</span>
      <span class="status">{status}</span>
      <span class="sep" aria-hidden="true"></span>
    {/if}
    <span class="time">{time}</span>
  </button>

  {#if open}
    <div class="pop" role="group" aria-label={$t('shell.localTime')}>
      {#if info}
        <div class="row">
          <span class="dot" class:open={info.open}></span>
          <span class="label strong">{info.code}</span>
          <span class="value muted">{status}</span>
        </div>
      {/if}
      <div class="row">
        <Icon name="clock" size={15} />
        <span class="label">{$t('shell.localTime')}</span>
        <span class="value mono">{timeWithZone}</span>
      </div>
      <a class="manage" href="/settings#exchanges" onclick={() => (open = false)}>{$t('shell.manageMarkets')}</a>
    </div>
  {/if}
</div>

<style>
  .mclock {
    position: relative;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: 32px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    color: var(--text-muted);
    font-family: inherit;
    font-size: var(--text-13);
    cursor: pointer;
    white-space: nowrap;
    transition: background var(--dur-fast) var(--ease-out);
  }
  .pill:hover,
  .pill.on {
    background: var(--bg-subtle);
  }
  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--text-muted);
    opacity: 0.7;
  }
  .dot.open {
    background: var(--up);
    opacity: 1;
  }
  .code {
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
    letter-spacing: 0.02em;
  }
  .sep {
    width: 1px;
    height: 14px;
    background: var(--border);
  }
  .time,
  .mono {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    color: var(--text-primary);
  }
  .pop {
    position: absolute;
    top: calc(100% + var(--space-2));
    right: 0;
    z-index: 60;
    min-width: 240px;
    padding: var(--space-2);
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    font-size: var(--text-13);
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    color: var(--text-muted);
  }
  .label {
    color: var(--text-primary);
  }
  .label.strong {
    font-weight: var(--weight-semibold);
  }
  .value {
    margin-left: auto;
    white-space: nowrap;
  }
  .muted {
    color: var(--text-muted);
  }
  .manage {
    display: block;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    color: var(--text-link);
    text-decoration: none;
  }
  .manage:hover {
    background: var(--bg-subtle);
  }
</style>
