<script>
  // Topbar bell with an unread pastille. Opens a dropdown with the latest notifications;
  // a notification and "See all" open in a new tab, the current page stays. Mounted once
  // in the global layout, next to the core-status indicator.
  import { notifStore } from './store.svelte.js';
  import { remindApi, linkFor, kindLabel, fmtTime } from './api.js';
  import Icon from '$lib/ui/Icon.svelte';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import { t } from '$lib/i18n';

  const LIMIT = 30;

  let open = $state(false);
  let loading = $state(false);
  let items = $state([]);

  async function load() {
    loading = items.length === 0;
    try {
      items = (await remindApi.notifications(LIMIT)).notifications;
    } catch {
      /* offline: keep what is shown */
    } finally {
      loading = false;
    }
  }

  function toggle() {
    open = !open;
    if (open) load();
  }

  // A notification arriving while the dropdown is open joins the top of the list.
  $effect(() =>
    notifStore.onNotification((n) => {
      if (open && !items.some((i) => i.id === n.id)) items = [n, ...items].slice(0, LIMIT);
    })
  );

  function openTab(href) {
    window.open(href, '_blank', 'noopener');
  }

  async function openNotif(n) {
    openTab(linkFor(n));
    if (n.read_at) return;
    try {
      await remindApi.markRead(n.id);
      items = items.map((i) => (i.id === n.id ? { ...i, read_at: new Date().toISOString() } : i));
      notifStore.noteRead();
    } catch {
      /* the next open shows it unread again */
    }
  }

  function seeAll() {
    open = false;
    openTab('/remindme/notifications');
  }

  function onKey(e) {
    if (open && e.key === 'Escape') open = false;
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="wrap" use:clickOutside={() => (open = false)}>
  <button
    class="bell"
    class:on={open}
    onclick={toggle}
    aria-haspopup="true"
    aria-expanded={open}
    title={$t('remindme.notifications')}
    aria-label={$t('remindme.notifications')}
  >
    <span class="icon"><Icon name="bell" size={17} /></span>
    {#if notifStore.unread > 0}
      <span class="pastille">{notifStore.unread > 99 ? '99+' : notifStore.unread}</span>
    {/if}
  </button>

  {#if open}
    <div class="menu" role="menu" aria-label={$t('remindme.notifications')}>
      <div class="head">
        <span class="title">{$t('remindme.notifications')}</span>
        {#if notifStore.unread > 0}
          <span class="count">{$t('remindme.notifs.unread', { count: notifStore.unread })}</span>
        {/if}
      </div>
      <div class="list">
        {#if loading}
          <p class="empty">…</p>
        {:else if items.length === 0}
          <p class="empty">{$t('remindme.notifs.empty')}</p>
        {:else}
          {#each items as n (n.id)}
            <button class="item" class:unread={!n.read_at} role="menuitem" onclick={() => openNotif(n)}>
              <span class="dot" aria-hidden="true"></span>
              <span class="body">
                <span class="row1">
                  <span class="name">{n.name}</span>
                  <span class="time">{fmtTime(n.created_at)}</span>
                </span>
                <span class="meta">{kindLabel(n.kind)}</span>
                {#if n.details}<span class="details">{n.details}</span>{/if}
              </span>
            </button>
          {/each}
        {/if}
      </div>
      <button class="all" role="menuitem" onclick={seeAll}>
        {$t('remindme.notifs.seeAll')}
        <Icon name="external-link" size={12} />
      </button>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
    display: inline-flex;
  }
  .bell {
    position: relative;
    background: transparent;
    border: none;
    cursor: pointer;
    width: 32px;
    height: 32px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--muted);
    line-height: 1;
  }
  .bell:hover,
  .bell.on {
    background: var(--surface-2);
    color: var(--text);
  }
  .icon {
    display: inline-flex;
  }
  .pastille {
    position: absolute;
    top: -2px;
    right: -2px;
    min-width: 16px;
    height: 16px;
    padding: 0 var(--space-1);
    border-radius: var(--radius-pill);
    background: var(--red);
    color: var(--red-contrast);
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    font-family: var(--mono);
    line-height: 16px;
    text-align: center;
  }
  .menu {
    position: absolute;
    top: calc(100% + var(--space-2));
    right: 0;
    z-index: 60;
    width: 360px;
    max-width: calc(100vw - 32px);
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-lg);
    background: var(--surface);
    border: 0.5px solid var(--border);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border-bottom: 0.5px solid var(--border);
  }
  .title {
    font-size: var(--text-sm);
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  .count {
    font-size: var(--text-xs);
    color: var(--muted);
    font-family: var(--mono);
  }
  .list {
    max-height: min(420px, 60vh);
    overflow-y: auto;
    padding: var(--space-1);
  }
  .empty {
    padding: var(--space-4);
    font-size: var(--text-sm);
    color: var(--muted);
    text-align: center;
  }
  .item {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
  }
  .item:hover {
    background: var(--surface-2);
  }
  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    margin-top: 6px;
    border-radius: 50%;
    background: transparent;
  }
  .item.unread .dot {
    background: var(--accent);
  }
  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .row1 {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .name {
    min-width: 0;
    font-size: var(--text-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item.unread .name {
    font-weight: var(--fw-medium);
  }
  .time {
    flex: none;
    font-size: var(--text-xs);
    color: var(--muted);
    font-family: var(--mono);
  }
  .meta {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .details {
    font-size: var(--text-xs);
    color: var(--muted);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
  }
  .all {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    padding: var(--space-3);
    border: none;
    border-top: 0.5px solid var(--border);
    background: transparent;
    color: var(--text-link, var(--accent));
    font-family: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .all:hover {
    background: var(--surface-2);
  }
</style>
