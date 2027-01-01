<script>
  import '$lib/ui/auth-card.css';
  import AuthShell from '$lib/ui/AuthShell.svelte';
  import { t } from '$lib/i18n';
  import { settingsApi } from '$lib/settings/api.js';
  import { goto } from '$app/navigation';
  import { enterApp } from '$lib/signIn.js';
  import { page } from '$app/state';
  import ErrorText from '$lib/ui/ErrorText.svelte';

  // Username carried over from login, shown for context (read-only).
  const username = $derived(page.url.searchParams.get('u') ?? '');

  let currentPassword = $state('');
  let newPassword = $state('');
  let confirmPassword = $state('');
  let error = $state('');
  let busy = $state(false);

  async function submit() {
    error = '';
    // Length and the breach screen are the server's call: one policy, in one place, with a
    // message that says exactly what to fix. Only the confirm-field mismatch is decided here.
    if (newPassword !== confirmPassword) {
      error = $t('changePassword.err.mismatch');
      return;
    }
    busy = true;
    try {
      // Reuses the account-update endpoint: verifies current_password, sets the new hash,
      // clears must_change_password, and revokes sessions. On the forced change the server
      // hands this client a fresh session (`signed_in`), so it goes straight to the app;
      // otherwise we bounce back to login.
      const res = await settingsApi.updateAccount({
        current_password: currentPassword,
        new_password: newPassword
      });
      if (res?.signed_in) await enterApp('/');
      else await goto('/login');
    } catch (e) {
      error = e?.message ?? $t('changePassword.err.failed');
    } finally {
      busy = false;
    }
  }
</script>

<AuthShell>
<form class="auth-card" onsubmit={(e) => { e.preventDefault(); submit(); }}>
  <h1>{$t('changePassword.title')}</h1>
  <p class="muted">{$t('changePassword.intro')}</p>

  {#if username}
    <label for="u">{$t('login.username')}</label>
    <input id="u" value={username} readonly autocomplete="username" />
  {/if}

  <label for="cur">{$t('changePassword.current')}</label>
  <input id="cur" type="password" bind:value={currentPassword} autocomplete="current-password" required />

  <label for="np">{$t('changePassword.new')}</label>
  <input id="np" type="password" bind:value={newPassword} autocomplete="new-password" required />

  <label for="cp">{$t('changePassword.confirm')}</label>
  <input id="cp" type="password" bind:value={confirmPassword} autocomplete="new-password" required />

  <ErrorText error={error} compact />

  <button class="primary" type="submit" disabled={busy}>
    {busy ? $t('login.working') : $t('changePassword.submit')}
  </button>
</form>
</AuthShell>

<style>
  /* Phone: a little more room for the fields inside the card. */
  @media (max-width: 480px) {
    .auth-card {
      padding: var(--space-6) var(--space-4);
    }
  }
</style>
