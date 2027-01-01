<script>
  // Account: change username/password (current password required), and logout. A password
  // change revokes all sessions server-side, so we redirect to /login afterward.
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { settingsApi } from '$lib/settings/api.js';
  import { logoutSeries } from '$lib/modules/histviz/seriesCache.js';
  import { t } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import SxSection from '$lib/settings/ui/SxSection.svelte';
  import SecretInput from '$lib/settings/ui/SecretInput.svelte';

  let username = $state('');
  let newUsername = $state('');
  let newPassword = $state('');
  let confirmPassword = $state('');
  let currentPassword = $state('');

  let loading = $state(true);
  let saving = $state(false);
  let error = $state('');
  let ok = $state('');

  onMount(async () => {
    try {
      const me = await settingsApi.me();
      username = me.username;
      newUsername = me.username;
    } finally {
      loading = false;
    }
  });

  async function save() {
    error = '';
    ok = '';
    if (newPassword && newPassword !== confirmPassword) {
      error = $t('settings.account.err.mismatch');
      return;
    }
    if (!currentPassword) {
      error = $t('settings.account.err.currentRequired');
      return;
    }
    saving = true;
    try {
      const input = { current_password: currentPassword };
      if (newUsername && newUsername !== username) input.username = newUsername.trim();
      if (newPassword) input.new_password = newPassword;
      const res = await settingsApi.updateAccount(input);
      if (res.password_changed) {
        // Sessions were revoked — send to login.
        await goto('/login');
        return;
      }
      username = input.username ?? username;
      ok = $t('settings.account.updated');
      currentPassword = '';
    } catch (e) {
      error = e.message;
    } finally {
      saving = false;
    }
  }

  // Discard: back to the loaded username and empty password fields. Nothing is sent.
  function discard() {
    newUsername = username;
    newPassword = '';
    confirmPassword = '';
    currentPassword = '';
    error = '';
    ok = '';
  }

  // Only leave for /login once the session is actually gone. Redirecting unconditionally
  // would strand a demo visitor on a sign-in form: there the call is denied (403
  // `demo_disabled`, toasted globally) and auto-login keeps the session alive anyway.
  async function logout() {
    try {
      await settingsApi.logout();
    } catch {
      return;
    }
    logoutSeries();
    await goto('/login');
  }
</script>

<div class="section">
  <div class="sx-head"><div class="sx-titles"><h2>{$t('settings.account.title')}</h2></div></div>
  {#if loading}
    <!-- Four label+input pairs, the shape of the form below, so the panel does not
         collapse to one line and snap back open when the account arrives. -->
    <div class="form" aria-busy="true">
      {#each Array.from({ length: 4 }, (_, i) => i) as i (i)}
        <div class="field">
          <Skeleton height="0.85rem" width="30%" />
          <Skeleton height="2.25rem" />
        </div>
      {/each}
    </div>
  {:else}
    <!-- One card (Username, Password, Current password, then the sunken footer with Discard
         and Save changes) and a second card holding Log out. -->
    <form
      class="form"
      onsubmit={(e) => {
        e.preventDefault();
        save();
      }}
    >
      <div class="sx-card">
        <SxSection title={$t('settings.account.username')}>
          <label class="field sx-fl acc-w1">
            <span class="sx-lab">{$t('settings.account.username')}</span>
            <input bind:value={newUsername} autocomplete="username" />
          </label>
        </SxSection>

        <SxSection title={$t('settings.account.password')} desc={$t('settings.account.revokeNote')}>
          <div class="grid2 acc-w2">
            <label class="field sx-fl">
              <span class="sx-lab">{$t('settings.account.newPassword')}</span>
              <SecretInput
                bind:value={newPassword}
                autocomplete="new-password"
                placeholder={$t('settings.account.newPasswordPlaceholder')}
              />
            </label>
            <label class="field sx-fl">
              <span class="sx-lab">{$t('settings.account.confirmPassword')}</span>
              <SecretInput bind:value={confirmPassword} autocomplete="new-password" />
            </label>
          </div>
        </SxSection>

        <SxSection title={$t('settings.account.currentPassword')}>
          <label class="field sx-fl acc-w1">
            <span class="sx-lab">{$t('settings.account.currentPassword')}</span>
            <SecretInput
              bind:value={currentPassword}
              autocomplete="current-password"
              placeholder={$t('settings.account.currentPasswordPlaceholder')}
            />
          </label>
        </SxSection>

        {#if error || ok}
          <div class="acc-msg">
            <ErrorText error={error} />
            {#if ok}<p class="ok">{ok}</p>{/if}
          </div>
        {/if}

        <div class="actions sx-foot">
          <button type="button" class="ghost danger sx-v1" onclick={logout}>{$t('settings.account.logout')}</button>
          <button type="button" class="btn sx-v2 acc-discard" onclick={discard}>{$t('settings.ui.discard')}</button>
          <button type="submit" class="primary" disabled={saving}>
            {saving ? $t('common.saving') : $t('settings.account.saveChanges')}
          </button>
        </div>
      </div>
      <p class="muted small sx-v1">{$t('settings.account.revokeNote')}</p>
    </form>

    <div class="sx-v2 acc-session">
      <div class="sx-card">
        <SxSection title={$t('settings.account.logout')}>
          <div>
            <button type="button" class="btn sx-dng" onclick={logout}>
              <Icon name="log-out" size={14} />{$t('settings.account.logout')}
            </button>
          </div>
        </SxSection>
      </div>
    </div>
  {/if}
</div>

<style>
  .section {
    max-width: 560px;
  }
  h2 {
    margin: 0 0 var(--space-4);
    font-size: 13.5px;
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
    color: var(--text);
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }
  .actions {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  .muted {
    color: var(--dim);
  }
  .small {
    font-size: 11.5px;
  }
  .ok {
    color: var(--green-ink);
    font-size: var(--text-base);
    margin: 0;
  }
  .field span {
    font-size: var(--text-sm);
    color: var(--muted);
  }
  /* Phone: one column. */
  @media (max-width: 600px) {
    .grid2 {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
