<script>
  // V2 top bar: the account avatar. Its menu holds the theme, preferences, privacy mode, the
  // service status and sign out. Mod+, opens preferences and Shift+Mod+H toggles privacy mode from anywhere.
  // The avatar shows the user's picture when one is set (a small data URL kept as the
  // `otw.avatar` preference, downscaled here before it is saved), the initials otherwise.
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import Icon from '$lib/ui/Icon.svelte';
  import ServiceStatus from '$lib/ui/ServiceStatus.svelte';
  import { clickOutside } from '$lib/ui/clickOutside.js';
  import { t } from '$lib/i18n';
  import { theme } from '$lib/theme/store.svelte.js';
  import { privacy, togglePrivacy } from '$lib/theme/privacy.svelte.js';
  import { settingsApi } from '$lib/settings/api.js';
  import { logoutSeries } from '$lib/modules/histviz/seriesCache.js';
  import { pref } from '$lib/prefs.svelte.js';
  import { toast } from '$lib/ui/toast.svelte.js';

  let open = $state(false);
  let username = $state('');
  const initials = $derived((username || 'me').slice(0, 2).toUpperCase());
  const avatar = pref('otw.avatar', null);
  let fileInput = $state();

  /** Side of the saved square picture, in pixels (2x the 32px avatar, plus margin). */
  const AVATAR_PX = 128;

  /** Center-crops the image to a square and scales it to AVATAR_PX, as a data URL. */
  async function toAvatar(file) {
    const url = URL.createObjectURL(file);
    try {
      const img = new Image();
      img.src = url;
      await img.decode();
      const side = Math.min(img.naturalWidth, img.naturalHeight);
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = AVATAR_PX;
      canvas.getContext('2d').drawImage(
        img,
        (img.naturalWidth - side) / 2,
        (img.naturalHeight - side) / 2,
        side,
        side,
        0,
        0,
        AVATAR_PX,
        AVATAR_PX
      );
      const webp = canvas.toDataURL('image/webp', 0.85);
      return webp.startsWith('data:image/webp') ? webp : canvas.toDataURL('image/jpeg', 0.85);
    } finally {
      URL.revokeObjectURL(url);
    }
  }

  async function onPick(e) {
    const file = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!file) return;
    try {
      avatar.value = await toAvatar(file);
    } catch {
      toast.err($t('shell.pictureError'));
    }
  }

  function changePicture() {
    open = false;
    fileInput?.click();
  }

  function removePicture() {
    open = false;
    avatar.value = null;
  }

  const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
  const mod = mac ? '⌘' : 'Ctrl+';
  const shift = mac ? '⇧' : 'Shift+';

  const themes = [
    { id: 'light', key: 'shell.themeLight' },
    { id: 'dark', key: 'shell.themeDark' },
    { id: 'system', key: 'shell.themeSystem' }
  ];

  onMount(() => {
    settingsApi
      .me()
      .then((me) => (username = me?.username ?? ''))
      .catch(() => {});
  });

  function preferences() {
    open = false;
    goto('/settings');
  }

  // Same rule as Settings → Account: leave for /login only once the session is gone.
  async function signOut() {
    open = false;
    try {
      await settingsApi.logout();
    } catch {
      return;
    }
    logoutSeries();
    await goto('/login');
  }

  function onKey(e) {
    if (open && e.key === 'Escape') {
      open = false;
      return;
    }
    if (!(mac ? e.metaKey : e.ctrlKey) || e.altKey) return;
    if (e.key === ',' && !e.shiftKey) {
      e.preventDefault();
      preferences();
    } else if (e.shiftKey && e.key.toLowerCase() === 'h') {
      e.preventDefault();
      togglePrivacy();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="account" use:clickOutside={() => (open = false)}>
  <button
    class="avatar"
    class:on={open}
    aria-haspopup="true"
    aria-expanded={open}
    title={username || $t('shell.account')}
    aria-label={$t('shell.account')}
    onclick={() => (open = !open)}
  >
    {#if avatar.value}
      <img src={avatar.value} alt="" />
    {:else}
      {initials}
    {/if}
  </button>
  <input
    bind:this={fileInput}
    type="file"
    accept="image/*"
    hidden
    onchange={onPick}
  />

  {#if open}
    <div class="menu" role="menu" aria-label={$t('shell.account')}>
      <div class="theme-label">{$t('mobile.theme')}</div>
      <div class="seg" role="radiogroup" aria-label={$t('mobile.theme')}>
        {#each themes as th (th.id)}
          <button
            role="radio"
            aria-checked={theme.choice === th.id}
            class:on={theme.choice === th.id}
            onclick={() => theme.set(th.id)}
          >
            {$t(th.key)}
          </button>
        {/each}
      </div>
      <button class="item" role="menuitem" onclick={preferences}>
        <Icon name="settings" size={16} />
        <span>{$t('shell.preferences')}</span>
        <kbd>{mod},</kbd>
      </button>
      <button class="item" role="menuitemcheckbox" aria-checked={privacy.hidden} onclick={togglePrivacy}>
        <Icon name={privacy.hidden ? 'eye' : 'eye-off'} size={16} />
        <span>{$t('shell.privacyMode')}</span>
        <kbd>{shift}{mod}H</kbd>
      </button>
      <button class="item" role="menuitem" onclick={changePicture}>
        <Icon name="image" size={16} />
        <span>{$t('shell.changePicture')}</span>
      </button>
      {#if avatar.value}
        <button class="item" role="menuitem" onclick={removePicture}>
          <Icon name="trash" size={16} />
          <span>{$t('shell.removePicture')}</span>
        </button>
      {/if}
      <div class="item static">
        <Icon name="database" size={16} />
        <span>{$t('mobile.service')}</span>
        <ServiceStatus />
      </div>
      <button class="item" role="menuitem" onclick={signOut}>
        <Icon name="log-out" size={16} />
        <span>{$t('shell.signOut')}</span>
      </button>
    </div>
  {/if}
</div>

<style>
  .account {
    position: relative;
  }
  .avatar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border: none;
    border-radius: 50%;
    background: var(--bg-active);
    color: var(--text-on-active);
    font-family: inherit;
    font-size: var(--text-11);
    font-weight: var(--weight-semibold);
    letter-spacing: 0.02em;
    cursor: pointer;
    overflow: hidden;
    padding: 0;
    transition: transform var(--dur-fast) var(--ease-out);
  }
  .avatar img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .avatar:hover,
  .avatar.on {
    transform: scale(var(--focus-scale-btn, 1.04));
  }
  .menu {
    position: absolute;
    top: calc(100% + var(--space-2));
    right: 0;
    z-index: 60;
    width: 260px;
    padding: var(--space-3) var(--space-2) var(--space-2);
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    font-size: var(--text-13);
  }
  .theme-label {
    padding: 0 var(--space-2) var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-12);
  }
  .seg {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-1);
    margin: 0 var(--space-1) var(--space-2);
    padding: var(--space-1);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  .seg button {
    height: 28px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    font-family: inherit;
    font-size: var(--text-13);
    cursor: pointer;
  }
  .seg button:hover {
    color: var(--text-primary);
  }
  .seg button.on {
    background: var(--bg-active);
    color: var(--text-on-active);
  }
  .item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-primary);
    font-family: inherit;
    font-size: var(--text-13);
    text-align: left;
    cursor: pointer;
  }
  .item :global(svg) {
    flex: none;
    color: var(--text-muted);
  }
  .item:hover {
    background: var(--bg-subtle);
  }
  .item.static {
    cursor: default;
    padding-right: var(--space-1);
  }
  .item.static:hover {
    background: transparent;
  }
  .item span {
    flex: 1;
  }
  kbd {
    padding: 1px var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--bg-kbd);
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-11);
  }
</style>
