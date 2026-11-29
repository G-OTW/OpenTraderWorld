<script>
  import '$lib/ui/auth-card.css';
  import { t } from '$lib/i18n';
  import { api } from '$lib/api';
  import { enterApp } from '$lib/signIn.js';
  import { onMount } from 'svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import AuthShell from '$lib/ui/AuthShell.svelte';
  import Icon from '$lib/ui/Icon.svelte';

  let username = $state('');
  let password = $state('');
  let remember = $state(false);
  // Second factor. Hidden until the server says this account has one: asking every user
  // for a code they do not have is how a login form teaches people to ignore it.
  let code = $state('');
  let needCode = $state(false);
  let error = $state('');
  let busy = $state(false);
  // Which ways in this instance offers. Password stays the default until the server says
  // otherwise, so a failed lookup never hides the form.
  let methods = $state({ password: true, social: null, recovery: false });
  // 'password' (the usual form) or 'recovery' (a recovery code, when social is unusable).
  let mode = $state('password');
  let recoveryCode = $state('');
  // Show / hide the password. Purely local: the value never leaves the input.
  let showPassword = $state(false);
  // The wrong-credentials state marks the fields it is about (framed in the down colour).
  const badPassword = $derived(!!error && !needCode && mode === 'password');

  const PROVIDERS = { google: 'Google', microsoft: 'Microsoft', github: 'GitHub' };
  const providerName = $derived(
    methods.social ? (PROVIDERS[methods.social.provider] ?? $t('login.social.generic')) : ''
  );
  const next = () => new URLSearchParams(window.location.search).get('next') ?? '';

  onMount(async () => {
    const m = await api.authMethods().catch(() => null);
    if (m) methods = m;
  });

  async function social() {
    error = '';
    busy = true;
    try {
      const { authorize_url } = await api.socialStart(next(), remember);
      window.location.href = authorize_url;
    } catch (e) {
      error = e.message;
      busy = false;
    }
  }

  function askForCode() {
    needCode = true;
    error = '';
    queueMicrotask(() => document.getElementById('totp')?.focus());
  }

  async function submit() {
    error = '';
    busy = true;
    try {
      const res = await api.login(username, password, code, remember);
      // Bootstrap admin (auto-generated password from the installer): force a change before
      // entering the app.
      await enterApp(next(), { mustChange: res?.must_change_password, username });
    } catch (e) {
      if (e?.code === 'totp_required') {
        // The password was right. Ask for the code and keep everything else typed.
        askForCode();
        return;
      }
      // A wrong code is reported like a wrong password: the form does not say which half
      // failed, and at this point the attacker would already hold the password anyway.
      error = e?.code === 'password_login_disabled'
        ? e.message
        : needCode ? $t('login.error.code') : $t('login.error');
      code = '';
    } finally {
      busy = false;
    }
  }

  async function submitRecovery() {
    error = '';
    busy = true;
    try {
      await api.recoveryLogin(recoveryCode, code, remember);
      // Straight to Security: the social account is presumably unusable, so relinking it
      // (or another one) is the next thing to do.
      await enterApp('/settings#security');
    } catch (e) {
      if (e?.code === 'totp_required') {
        askForCode();
        return;
      }
      error = e.message;
      code = '';
    } finally {
      busy = false;
    }
  }

  function switchMode(m) {
    mode = m;
    error = '';
    code = '';
    needCode = false;
  }
</script>

{#snippet codeField()}
  <label for="totp">{$t('login.code')}</label>
  <span class="auth-in">
    <Icon name="shield" strokeWidth={1.8} />
    <input
      id="totp"
      bind:value={code}
      inputmode="numeric"
      autocomplete="one-time-code"
      maxlength="6"
      placeholder="123456"
      aria-invalid={!!error && needCode}
      required
    />
  </span>
  <p class="hint">{$t('login.code.hint')}</p>
{/snippet}

{#snippet submitLabel()}
  {#if busy}
    <svg class="auth-spin" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" /></svg>
    {$t('login.working')}
  {:else}
    {$t('login.submit')}
    <span class="auth-go"><Icon name="arrow-right" strokeWidth={2.2} /></span>
  {/if}
{/snippet}

<AuthShell>

{#if mode === 'recovery'}
  <form class="auth-card" onsubmit={(e) => { e.preventDefault(); submitRecovery(); }}>
    <h1>{$t('login.recovery.title')}</h1>
    <p class="sub">{$t('login.recovery.lead')}</p>

    <label for="rc">{$t('login.recovery.code')}</label>
    <span class="auth-in">
      <Icon name="key" strokeWidth={1.8} />
      <input id="rc" bind:value={recoveryCode} autocomplete="off" spellcheck="false" placeholder="XXXX-XXXX-XXXX-XXXX" required />
    </span>

    <label class="remember"><input type="checkbox" bind:checked={remember} /> {$t('login.remember')}</label>

    {#if needCode}{@render codeField()}{/if}

    <ErrorText error={error} compact copyable />

    <button class="primary" type="submit" disabled={busy}>
      {@render submitLabel()}
    </button>

    <div class="links">
      <a href="/login" onclick={(e) => { e.preventDefault(); switchMode('password'); }}>{$t('login.recovery.back')}</a>
      <a href="/request-reset">{$t('login.recovery.lost')}</a>
    </div>
  </form>
{:else}
  <form class="auth-card" onsubmit={(e) => { e.preventDefault(); submit(); }}>
    <h1>{$t('login.title')}</h1>
    <p class="sub">{$t('login.welcome')}</p>

    {#if methods.social}
      <button class="primary" type="button" onclick={social} disabled={busy}>
        {$t('login.social.continue', { provider: providerName })}
      </button>
      {#if methods.password}<p class="or">{$t('login.social.or')}</p>{/if}
    {/if}

    {#if methods.password}
      <label for="u">{$t('login.username')}</label>
      <span class="auth-in">
        <Icon name="user" strokeWidth={1.8} />
        <input
          id="u"
          bind:value={username}
          autocomplete="username"
          placeholder={$t('login.username.placeholder')}
          aria-invalid={badPassword}
          required
        />
      </span>

      <div class="auth-pw">
        <label for="p">{$t('login.password')}</label>
        <span class="auth-in">
          <Icon name="lock" strokeWidth={1.8} />
          <input
            id="p"
            type={showPassword ? 'text' : 'password'}
            bind:value={password}
            autocomplete="current-password"
            aria-invalid={badPassword}
            required
          />
          <button
            type="button"
            class="auth-eye"
            aria-label={showPassword ? $t('login.hidePassword') : $t('login.showPassword')}
            aria-pressed={showPassword}
            onclick={() => (showPassword = !showPassword)}
          >
            <Icon name={showPassword ? 'eye-off' : 'eye'} strokeWidth={1.8} />
          </button>
        </span>
        <a class="auth-forgot" href="/request-reset">{$t('login.forgot')}</a>
      </div>

      {#if needCode}{@render codeField()}{/if}
    {/if}

    <label class="remember"><input type="checkbox" bind:checked={remember} /> {$t('login.remember')}</label>

    <ErrorText error={error} compact copyable />

    {#if methods.password}
      <button class="primary" type="submit" disabled={busy}>
        {@render submitLabel()}
      </button>
    {/if}

    <div class="links">
      {#if methods.recovery}
        <a href="/login" onclick={(e) => { e.preventDefault(); switchMode('recovery'); }}>{$t('login.recovery.use')}</a>
      {/if}
    </div>

    {#if methods.password}
      <p class="auth-foot">
        <Icon name="code" size={13} strokeWidth={1.8} />
        {$t('login.lockedOut')}
        <a href="/request-reset">{$t('login.lockedOut.how')}</a>
      </p>
    {/if}
  </form>
{/if}
</AuthShell>

<style>
  .or {
    margin: var(--space-4) 0 0;
    text-align: center;
    color: var(--dim);
    font-size: var(--text-xs);
  }
  .remember {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    cursor: pointer;
  }
  .remember input { width: auto; }
  /* Phone: a little more room for the fields inside the card, and touch-sized links. */
  @media (max-width: 480px) {
    .auth-card {
      padding: var(--space-6) var(--space-4);
    }
    .links {
      flex-wrap: wrap;
      gap: 0 var(--space-4);
    }
    .links a {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
    .remember {
      min-height: 44px;
    }
  }
</style>
