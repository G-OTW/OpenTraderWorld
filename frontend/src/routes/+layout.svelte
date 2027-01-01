<script>
  import '$lib/theme/default.css';
  import '$lib/theme/otw-tokens.css';
  import '$lib/theme/otw-bridge.css';
  import '$lib/theme/components.css';
  import '$lib/theme/widgets.css';
  import Icon from '$lib/ui/Icon.svelte';
  import { t, initLocale } from '$lib/i18n';
  import { api } from '$lib/api';
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import { onMount, tick } from 'svelte';
  import ModuleSwitcher from '$lib/modules/ModuleSwitcher.svelte';
  import GlobalSearch from '$lib/ui/GlobalSearch.svelte';
  import NotifBell from '$lib/modules/remindme/NotifBell.svelte';
  import TimerPin from '$lib/modules/time/TimerPin.svelte';
  import ServiceStatus from '$lib/ui/ServiceStatus.svelte';
  import ExchangeBadge from '$lib/exchanges/ExchangeBadge.svelte';
  import MarketClock from '$lib/exchanges/MarketClock.svelte';
  import AccountMenu from '$lib/ui/AccountMenu.svelte';
  import { homeExchange } from '$lib/exchanges/home.svelte.js';
  import ToastBandeau from '$lib/modules/remindme/ToastBandeau.svelte';
  import ToastHost from '$lib/ui/ToastHost.svelte';
  import TipHost from '$lib/ui/TipHost.svelte';
  import { toast } from '$lib/ui/toast.svelte.js';
  import { notifStore } from '$lib/modules/remindme/store.svelte.js';
  import { watchRunning } from '$lib/tasks/longrun.svelte.js';
  import { ensureInstalled, installedIds } from '$lib/modules/installed.js';
  import { moduleForPath, moduleName, visibleModules } from '$lib/modules/registry';
  import ThemeToggle from '$lib/ui/ThemeToggle.svelte';
  import AssistantWidget from '$lib/modules/agent/AssistantWidget.svelte';
  import ScrollTop from '$lib/ui/ScrollTop.svelte';
  import ReauthModal from '$lib/ui/ReauthModal.svelte';
  import { theme } from '$lib/theme/store.svelte.js';
  import { chrome } from '$lib/ui/chrome.svelte.js';
  import { privacy, togglePrivacy } from '$lib/theme/privacy.svelte.js';
  import { tz } from '$lib/tz.svelte.js';
  import { pref, prefs } from '$lib/prefs.svelte.js';
  import { settingsApi } from '$lib/settings/api.js';
  import { dashboardApi } from '$lib/modules/dashboard/api.js';
  import { DASHBOARD_PRESETS, isDashboardPreset, pageLabel } from '$lib/modules/dashboard/layout.js';
  import RailEditor from '$lib/ui/RailEditor.svelte';
  import ToolRailEditor from '$lib/ui/ToolRailEditor.svelte';
  import { byName, groupTools } from '$lib/ui/railTools.js';
  import MobileFeatureShortcut from '$lib/ui/MobileFeatureShortcut.svelte';
  import VoiceButton from '$lib/voice/VoiceButton.svelte';
  import VoicePanel from '$lib/voice/VoicePanel.svelte';
  import { voice } from '$lib/voice/voice.svelte.js';
  import { agentQuickButton, hydrateAgentQuickButton } from '$lib/settings/agentQuickButton.svelte.js';

  // Routes that render without any chrome (full-screen forms). The design-system
  // gallery (/dev/ui) also renders chrome-less as a review surface, and so does the
  // mailbox OAuth callback — a throwaway tab the user closes straight away.
  const bare = $derived(
    ['/setup', '/login', '/change-password', '/request-reset', '/dev/ui', '/mailbox/oauth', '/oauth/authorize', '/auth/social'].includes(
      page.url.pathname
    )
  );

  // The privacy eye masks dashboard widgets only, so it shows on the dashboards alone.
  const onDashboard = $derived(page.url.pathname === '/');

  // Browser tab title: "OTW - <page name>".
  const pageName = $derived.by(() => {
    const path = page.url.pathname;
    if (path === '/setup') return $t('nav.setup');
    if (path === '/login' || path === '/auth/social') return $t('nav.login');
    if (path === '/change-password') return $t('changePassword.title');
    if (path === '/request-reset') return $t('resetHelp.title');
    if (path === '/oauth/authorize') return $t('oauth.title');
    if (path.startsWith('/settings')) return $t('nav.settings');
    return moduleName($t, moduleForPath(path));
  });

  // ── Navigation rail ───────────────────────────────────────────────────────
  // Two arrangeable sections: Workspace (the user's dashboards) and Tools (modules).
  // Both are uncapped and scroll together as one block. Workspace lists
  // every dashboard the user did not hide, so a page created later shows up on its own.
  // Tools reads from A to Z and can be split into categories, one level deep. Both are
  // arranged from the pencil in the section header.
  //
  // The arrangement rides in the dashboard document (`rail`): the Workspace entries are
  // the dashboards, so one saved document owns the list and its order.
  const PRESET_ICONS = {
    __preset_investor__: 'coins',
    __preset_trader__: 'trending-up',
    __preset_quant__: 'ruler',
    __preset_portfolio__: 'briefcase',
    __preset_utilities__: 'zap',
    __preset_scanner__: 'radio'
  };

  let railDoc = $state(null); // last loaded dashboard document (null until it answers)
  let railBusy = $state(false);

  // Sidebar open/closed. Collapsed means gone, not narrowed: the toggle in the top bar is
  // the only thing left of it, so the shell reads as one full-width workbar.
  const RAIL_OPEN_KEY = 'otw.rail.open';
  const railOpenPref = pref(RAIL_OPEN_KEY, true);
  const railOpen = $derived(railOpenPref.value !== false);
  let mobileNavOpen = $state(false);
  let mobileActionsOpen = $state(false);
  let mobileNavTrigger = $state(null);
  let mobileNavBox = $state(null);
  let mobileActionsBox = $state(null);
  let mobileActionsTrigger = $state(null);

  const shortcutEntries = $derived([
    ...workspaceEntries.map((entry) => ({ id: entry.id, label: entry.name, icon: entry.icon, href: dashboardHref(entry.id), group: 'shell.workspace' })),
    ...toolEntries.map((entry) => ({ id: entry.id, label: entry.name, icon: entry.icon, href: entry.base, group: 'shell.tools' })),
    { id: 'settings', label: $t('nav.settings'), icon: 'settings', href: '/settings', group: 'shell.tools' }
  ]);
  const shortcutCurrent = $derived(page.url.pathname === '/' ? selectedDashboard : page.url.pathname.startsWith('/settings') ? 'settings' : moduleForPath(page.url.pathname).id);

  async function openMobileNav() {
    mobileActionsOpen = false;
    mobileNavOpen = true;
    await tick();
    mobileNavBox?.querySelector('button')?.focus();
  }

  async function closeMobileNav(returnFocus = true) {
    mobileNavOpen = false;
    if (returnFocus) {
      await tick();
      mobileNavTrigger?.focus();
    }
  }

  function mobileNavKeydown(e) {
    if (e.key === 'Escape') {
      e.stopPropagation();
      closeMobileNav();
    } else if (e.key === 'Tab' && mobileNavBox) {
      const focusable = [...mobileNavBox.querySelectorAll('a[href], button:not([disabled])')];
      if (!focusable.length) return;
      const edge = e.shiftKey ? focusable[0] : focusable.at(-1);
      if (document.activeElement === edge) {
        e.preventDefault();
        (e.shiftKey ? focusable.at(-1) : focusable[0]).focus();
      }
    }
  }

  function onMobileActionsOutside(e) {
    if (mobileActionsOpen && mobileActionsBox && !mobileActionsBox.contains(e.target)) mobileActionsOpen = false;
  }

  async function onMobileActionsKey(e) {
    if (mobileActionsOpen && e.key === 'Escape') {
      e.stopPropagation();
      mobileActionsOpen = false;
      await tick();
      mobileActionsTrigger?.focus();
    }
  }

  $effect(() => {
    page.url.pathname;
    page.url.search;
    mobileNavOpen = false;
    mobileActionsOpen = false;
  });

  $effect(() => {
    if (!mobileNavOpen || typeof document === 'undefined') return;
    const before = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    return () => { document.body.style.overflow = before; };
  });

  function toggleRail() {
    railOpenPref.value = !railOpen;
  }
  // Workspace, Tools and each tool category fold on a click on their label, remembered
  // as a user preference.
  const RAIL_FOLD_KEY = 'otw.rail.folded';
  const railFoldPref = pref(RAIL_FOLD_KEY, {});
  const railFolded = $derived.by(() => {
    const folded = railFoldPref.value;
    return { workspace: folded?.workspace === true, tools: folded?.tools === true, categories: folded?.categories ?? {} };
  });

  function toggleFold(section) {
    railFoldPref.value = { ...railFolded, [section]: !railFolded[section] };
  }

  function toggleCategoryFold(id) {
    railFoldPref.value = { ...railFolded, categories: { ...railFolded.categories, [id]: !railFolded.categories[id] } };
  }
  // ── Shell (DESIGN.md §3) ─────────────────────────────────────────────────────
  // Dark header, floating rail (Home, the module list as above, the last modules
  // opened).

  // Recent modules: the last three opened, most recent first, kept as a preference.
  const RAIL_RECENT_KEY = 'otw.rail.recent';
  const RECENT_MAX = 3;
  const railRecentPref = pref(RAIL_RECENT_KEY, []);
  $effect(() => {
    if (bare) return;
    const path = page.url.pathname;
    if (path === '/' || path.startsWith('/settings')) return;
    const mod = moduleForPath(path);
    if (!mod || mod.home) return;
    const prev = Array.isArray(railRecentPref.value) ? railRecentPref.value : [];
    if (prev[0] === mod.id) return;
    railRecentPref.value = [mod.id, ...prev.filter((id) => id !== mod.id)].slice(0, RECENT_MAX);
  });

  // Header clock tick, formatted by the market clock in the user's time zone.
  let clockNow = $state(Date.now());
  onMount(() => {
    const id = setInterval(() => (clockNow = Date.now()), 30_000);
    return () => clearInterval(id);
  });

  let wsEditOpen = $state(false);
  let toolsEditOpen = $state(false);

  function loadRail() {
    dashboardApi
      .getLayout()
      .then((saved) => {
        railDoc = saved ?? null;
      })
      .catch(() => {
        /* the dashboard page surfaces load failures; the rail just shows presets */
      });
  }

  // The dashboard page announces each save, so a page it created, renamed or deleted
  // reaches the rail without a reload.
  onMount(() => {
    window.addEventListener('otw:dashboard-saved', loadRail);
    return () => window.removeEventListener('otw:dashboard-saved', loadRail);
  });

  // Every dashboard that could sit in Workspace: the seeded presets first, then the
  // user's own pages. Before the document answers, the presets alone keep the rail whole.
  const workspaceCandidates = $derived.by(() => {
    const pages = railDoc?.pages ?? [];
    const seen = new Set();
    const out = [];
    for (const preset of DASHBOARD_PRESETS) {
      const saved = pages.find((p) => p.id === preset.id);
      seen.add(preset.id);
      out.push({ id: preset.id, name: pageLabel($t, saved ?? preset), icon: PRESET_ICONS[preset.id] ?? 'grid' });
    }
    for (const p of pages) {
      if (seen.has(p.id) || isDashboardPreset(p.id)) continue;
      out.push({ id: p.id, name: pageLabel($t, p), icon: 'grid' });
    }
    return out;
  });

  // Candidate tools: every installed module that isn't the dashboard itself.
  const toolCandidates = $derived(
    visibleModules($installedIds)
      .filter((module) => !module.home)
      .map((module) => ({ id: module.id, name: moduleName($t, module), icon: module.icon, base: module.base }))
  );

  // A section's entries: the saved arrangement filtered to what still exists, else the
  // section default. `max` is Infinity for an uncapped section.
  function railSection(candidates, saved, fallbackIds, max) {
    const byId = new Map(candidates.map((c) => [c.id, c]));
    const ids = Array.isArray(saved) ? saved : fallbackIds;
    const entries = ids.map((id) => byId.get(id)).filter(Boolean);
    return Number.isFinite(max) ? entries.slice(0, max) : entries;
  }

  // Workspace: the saved order, then every user page it does not know yet (created after
  // the last arrangement), unless the user hid it from the pencil. With no saved
  // arrangement, every dashboard shows.
  const workspaceEntries = $derived.by(() => {
    const saved = railDoc?.rail?.workspace;
    const hidden = new Set(railDoc?.rail?.workspaceHidden ?? []);
    const entries = railSection(
      workspaceCandidates,
      saved,
      workspaceCandidates.map((c) => c.id),
      Infinity
    );
    if (!Array.isArray(saved)) return entries;
    const listed = new Set(entries.map((e) => e.id));
    const added = workspaceCandidates.filter(
      (c) => !listed.has(c.id) && !hidden.has(c.id) && !isDashboardPreset(c.id)
    );
    return [...entries, ...added];
  });
  // No saved arrangement: every installed tool is listed. Always from A to Z.
  const toolEntries = $derived(
    railSection(
      toolCandidates,
      railDoc?.rail?.tools,
      toolCandidates.map((tool) => tool.id),
      Infinity
    ).sort(byName)
  );
  const toolGroups = $derived(groupTools(toolEntries, railDoc?.rail?.toolCategories));
  // The Agent has its own rail item under Home (when installed), so it never repeats in Recent.
  const railAgent = $derived(toolCandidates.find((c) => c.id === 'agent') ?? null);
  const onAgent = $derived(page.url.pathname === '/agent' || page.url.pathname.startsWith('/agent/'));
  // Recent modules still installed, in recency order.
  const recentEntries = $derived.by(() => {
    const ids = Array.isArray(railRecentPref.value) ? railRecentPref.value : [];
    return ids
      .filter((id) => !(railAgent && id === railAgent.id))
      .map((id) => toolCandidates.find((c) => c.id === id))
      .filter(Boolean);
  });

  // Persist part of the arrangement. Re-reads the document first: the dashboard page writes
  // the same one, and the rail must not push back a stale layout over it.
  async function saveRail(changes) {
    railBusy = true;
    try {
      const fresh = (await dashboardApi.getLayout()) ?? {};
      fresh.rail = { ...(fresh.rail ?? {}), ...changes };
      await dashboardApi.saveLayout(fresh);
      railDoc = fresh;
    } catch (e) {
      toast.err(e.message);
    } finally {
      railBusy = false;
    }
  }

  // Which entry is lit: the `?dashboard=` target on the home route, else the page the
  // dashboard opens to (its first favourite).
  const selectedDashboard = $derived.by(() => {
    if (page.url.pathname !== '/') return null;
    const requested = page.url.searchParams.get('dashboard');
    if (requested) {
      const preset = `__preset_${requested}__`;
      return isDashboardPreset(preset) ? preset : requested;
    }
    return railDoc?.favoriteIds?.[0] ?? DASHBOARD_PRESETS[0].id;
  });

  // Presets keep their short slug in the URL; user pages travel by id.
  function dashboardHref(id) {
    const slug = isDashboardPreset(id) ? id.replace(/^__preset_|__$/g, '') : id;
    return `/?dashboard=${encodeURIComponent(slug)}`;
  }

  // Guard: a detached feature module's route is inaccessible. If the current path maps to a
  // module that isn't installed, send the user to the dashboard, saying which module it was
  // and where to attach it again. The home (dashboard) and chrome-less routes
  // (settings/setup/login) are never guarded.
  // Plain variable, not state: it only stops a re-run during the redirect from toasting twice.
  let detachedWarned = '';
  $effect(() => {
    const ids = $installedIds;
    if (!ids || bare) return;
    const path = page.url.pathname;
    const mod = path === '/' || path.startsWith('/settings') ? null : moduleForPath(path);
    if (mod && !mod.home && !ids.has(mod.id)) {
      if (detachedWarned !== path) {
        detachedWarned = path;
        toast.warn($t('shell.moduleDetached', { name: moduleName($t, mod) }), 8000, {
          href: '/settings#modules',
          label: $t('shell.moduleDetached.link')
        });
      }
      goto('/');
    } else {
      detachedWarned = '';
    }
  });

  onMount(async () => {
    // Apply the persisted UI language (localStorage already seeded the store on load).
    initLocale();
    // Re-assert the persisted theme against the DOM (app.html already applied it
    // pre-paint; this keeps the store and <html> in sync for runtime changes).
    theme.init();
    try {
      const status = await api.setupStatus();
      if (!status.configured) {
        if (page.url.pathname !== '/setup') await goto('/setup');
        return;
      }
      // Configured: require a valid session for everything except the login screen and the
      // password-recovery instructions (which a locked-out user reaches from it), and the
      // social sign-in callback, which arrives signed out by definition.
      if (!['/login', '/request-reset', '/auth/social'].includes(page.url.pathname)) {
        const authed = await api.isAuthenticated();
        if (!authed) {
          // An agent's OAuth sign-in lands here signed out: come back to it after login.
          const here = page.url.pathname;
          await goto(
            here === '/oauth/authorize'
              ? `/login?next=${encodeURIComponent(here + page.url.search)}`
              : '/login'
          );
          return;
        }
      }
      // Load which modules are installed (drives the switcher + dashboard visibility).
      ensureInstalled().catch(() => {});
      // The rail's Workspace section is the user's dashboard list.
      loadRail();
      // User preferences (theme, privacy mask, rails): the database copy replaces the
      // localStorage mirror, and a browser's pre-database values are uploaded once.
      prefs.load();
      settingsApi
        .getDefaults()
        .then((d) => {
          tz.hydrate(d.default_timezone);
          hydrateAgentQuickButton(d.show_agent_quick_button);
        })
        .catch(() => hydrateAgentQuickButton(true));
      // Start polling reminder notifications once we're past setup + auth.
      notifStore.start();
      // Voice control: settings and commands, so the mic and its shortcut know what to do.
      voice.load();
      watchRunning();
      homeExchange.refresh();
    } catch {
      // Unreachable core: the ServiceStatus indicator in the account menu surfaces this.
    }
  });

  let { children } = $props();

  // Demo sandbox banner: /api/demo is public and cheap; when the backend runs with
  // OTW_DEMO=1 it returns the next quarter-hour reset so the countdown is truthful.
  let demoOn = $state(false);
  let demoResetAt = $state(null);
  let demoLeft = $state('');

  // Disclaimer, acknowledged once per browser session. The demo runs on a free tier with
  // free LLM models, so visitors must be told up front that it can be slow and wrong.
  // sessionStorage (not local): the sandbox wipes every 15 min, so a returning visitor
  // lands on fresh state and should see the warning again.
  const DEMO_ACK_KEY = 'otw.demo.ack.v1';
  let demoIntro = $state(false);

  function demoAck() {
    demoIntro = false;
    try {
      sessionStorage.setItem(DEMO_ACK_KEY, '1');
    } catch {
      /* storage blocked — the modal just shows again on the next page load */
    }
  }

  async function demoRefresh() {
    try {
      const r = await fetch('/api/demo');
      const d = await r.json();
      demoOn = !!d.demo;
      demoResetAt = d.next_reset_at ? new Date(d.next_reset_at) : null;
      if (demoOn) {
        installDemoInterceptor();
        let acked = false;
        try {
          acked = sessionStorage.getItem(DEMO_ACK_KEY) === '1';
        } catch {
          /* storage blocked — show it */
        }
        if (!acked) demoIntro = true;
      }
    } catch {
      /* not a demo host, or core unreachable — no banner */
    }
  }

  // Demo: every control stays clickable — the backend gate answers 403 `demo_disabled`
  // to anything locked. This global interceptor turns that answer into a friendly hint,
  // so visitors learn WHY instead of seeing a dead button or a raw error.
  let demoToastAt = 0;
  function installDemoInterceptor() {
    if (window.__otwDemoIntercept) return;
    window.__otwDemoIntercept = true;
    const orig = window.fetch.bind(window);
    window.fetch = async (...args) => {
      const res = await orig(...args);
      if (res.status === 403) {
        try {
          const d = await res.clone().json();
          if (d?.error === 'demo_disabled' && Date.now() - demoToastAt > 3000) {
            demoToastAt = Date.now();
            toast.warn(
              'Locked in the public demo — this shared sandbox resets every 15 minutes, so settings, connectors and imports stay read-only. Self-host OTW to unlock everything.'
            );
          }
        } catch {
          /* non-JSON 403 — not ours */
        }
      }
      return res;
    };
  }

  onMount(() => {
    demoRefresh();
    const tick = setInterval(() => {
      if (!demoOn || !demoResetAt) return;
      const ms = demoResetAt - Date.now();
      if (ms <= 0) {
        demoLeft = '0:00';
        demoRefresh();
        return;
      }
      const m = Math.floor(ms / 60000);
      const s = Math.floor((ms % 60000) / 1000);
      demoLeft = `${m}:${String(s).padStart(2, '0')}`;
    }, 1000);
    return () => clearInterval(tick);
  });
</script>

{#snippet toolLink(mod, mobile)}
                  <a
                    class="sidebar-link"
                    class:active={moduleForPath(page.url.pathname).id === mod.id}
                    href={mod.base}
                    onclick={() => mobile && closeMobileNav(false)}
                    aria-current={moduleForPath(page.url.pathname).id === mod.id ? 'page' : undefined}
                  >
                    <Icon name={mod.icon} size={16} strokeWidth={1.8} />
                    <span>{mod.name}</span>
                  </a>
{/snippet}

{#snippet railLinks(mobile = false)}
        <nav class="sidebar-nav" aria-label={$t('mobile.navigation')}>
          <div class="sidebar-group workspace" class:folded={railFolded.workspace}>
            <div class="sidebar-group-head">
              <button
                class="sidebar-group-label"
                aria-expanded={!railFolded.workspace}
                onclick={() => toggleFold('workspace')}
              >
                <Icon name={railFolded.workspace ? 'chevron-right' : 'chevron-down'} size={12} />
                {$t('shell.workspace')}
              </button>
              <!-- Arranging the section is a rare act: the pencil only appears on hover. -->
              <button
                class="group-edit" class:mobile-visible={mobile}
                title={$t('rail.arrange')}
                aria-label={$t('rail.arrange')}
                disabled={railBusy}
                onclick={() => { wsEditOpen = true; if (mobile) closeMobileNav(false); }}
              >
                <Icon name="pencil" size={12} />
              </button>
            </div>
            {#if !railFolded.workspace}
            <div class="sidebar-scroll">
              {#each workspaceEntries as entry (entry.id)}
                <a
                  class="sidebar-link"
                  class:active={selectedDashboard === entry.id}
                  href={dashboardHref(entry.id)}
                  onclick={() => mobile && closeMobileNav(false)}
                >
                  <Icon name={entry.icon} size={16} strokeWidth={1.8} />
                  <span>{entry.name}</span>
                </a>
              {/each}
            </div>
            <a class="sidebar-link sidebar-custom" href="/?new-dashboard=1" onclick={() => mobile && closeMobileNav(false)}>
              <Icon name="plus" size={16} strokeWidth={1.8} />
              <span>Custom +</span>
            </a>
            {/if}
          </div>
          {#if toolEntries.length}
            <div class="sidebar-group tools" class:folded={railFolded.tools}>
              <div class="sidebar-group-head">
                <button
                  class="sidebar-group-label"
                  aria-expanded={!railFolded.tools}
                  onclick={() => toggleFold('tools')}
                >
                  <Icon name={railFolded.tools ? 'chevron-right' : 'chevron-down'} size={12} />
                  {$t('shell.tools')}
                </button>
                <button
                  class="group-edit" class:mobile-visible={mobile}
                  title={$t('rail.arrange')}
                  aria-label={$t('rail.arrange')}
                  disabled={railBusy}
                  onclick={() => { toolsEditOpen = true; if (mobile) closeMobileNav(false); }}
                >
                  <Icon name="pencil" size={12} />
                </button>
              </div>
              {#if !railFolded.tools}
              <div class="sidebar-scroll">
                {#each toolGroups.categories as category (category.id)}
                  <button
                    class="sidebar-category"
                    aria-expanded={!railFolded.categories[category.id]}
                    onclick={() => toggleCategoryFold(category.id)}
                  >
                    <Icon name={railFolded.categories[category.id] ? 'chevron-right' : 'chevron-down'} size={12} />
                    <span>{category.name}</span>
                  </button>
                  {#if !railFolded.categories[category.id]}
                    <div class="sidebar-category-links">
                      {#each category.tools as mod (mod.id)}
                        {@render toolLink(mod, mobile)}
                      {/each}
                    </div>
                  {/if}
                {/each}
                {#each toolGroups.loose as mod (mod.id)}
                  {@render toolLink(mod, mobile)}
                {/each}
              </div>
              {/if}
            </div>
          {/if}
        </nav>
{/snippet}

<svelte:window onpointerdown={onMobileActionsOutside} onkeydown={onMobileActionsKey} />

<svelte:head>
  <title>OTW - {pageName}</title>
</svelte:head>

<!-- App-wide status toasts (generic UI feedback); renders on every route, chrome or not. -->
<ToastHost />

<!-- Chart hover readout: any chart mark pushes its values here (see `ui/tip.svelte.js`). -->
<TipHost />

<!-- Step-up re-authentication. Mounted once here so any API call refused with
     `reauth_required` can raise the password prompt, wherever in the app it was made. -->
<ReauthModal />

<!-- Rail arrangement: which entries a section shows, and in which order. -->
<RailEditor
  bind:open={wsEditOpen}
  title={$t('rail.arrangeWorkspace')}
  items={workspaceCandidates}
  selected={workspaceEntries.map((entry) => entry.id)}
  onsave={(ids) =>
    saveRail({
      workspace: ids,
      workspaceHidden: workspaceCandidates.map((c) => c.id).filter((id) => !ids.includes(id))
    })}
/>
<ToolRailEditor
  bind:open={toolsEditOpen}
  items={toolCandidates}
  selected={toolEntries.map((entry) => entry.id)}
  categories={railDoc?.rail?.toolCategories}
  onsave={saveRail}
/>

<!-- Demo disclaimer: acknowledgment is mandatory, so this dialog has no backdrop
     dismiss, no Escape and no close button — hence not the shared Modal.svelte. -->
{#if demoIntro}
  <div class="intro-backdrop" role="presentation">
    <div class="intro" role="alertdialog" aria-modal="true" aria-labelledby="demo-intro-title">
      <header class="intro-head">
        <h3 id="demo-intro-title">Welcome to the OpenTraderWorld demo</h3>
      </header>
      <div class="intro-body">
        <p>
          This public demo runs on a <strong>free-tier server</strong> and answers with
          <strong>free AI models</strong>. Speed and accuracy are limited by both.
        </p>
        <ul>
          <li>Pages and AI answers can be <strong>slow</strong>, and the AI budget is shared, so it may be temporarily used up.</li>
          <li>AI output may be <strong>inaccurate or plainly wrong</strong> — it is not financial advice.</li>
          <li>It is a <strong>shared sandbox</strong>: everything you type is visible to other visitors and wiped every 15 minutes. Do not enter anything private.</li>
          <li>Settings, connectors and imports are read-only here.</li>
        </ul>
        <p class="intro-note">
          Self-host OpenTraderWorld to run it at full speed with your own models and data.
        </p>
      </div>
      <footer class="intro-foot">
        <button class="intro-btn" onclick={demoAck}>I understand — explore the demo</button>
      </footer>
    </div>
  </div>
{/if}

{#if demoOn}
  <div class="demo-banner" role="status">
    <strong>Public demo</strong>
    <span class="demo-sep">·</span>
    shared sandbox, all changes are visible to everyone and wiped every 15 minutes
    {#if demoLeft}
      <span class="demo-sep">·</span>
      next reset in <span class="demo-count">{demoLeft}</span>
    {/if}
    <span class="demo-sep">·</span>
    <a class="demo-link" href="https://opentraderworld.com" target="_blank" rel="noopener">
      opentraderworld.com
    </a>
  </div>
{/if}

{#if bare}
  <div class="bare">{@render children?.()}</div>
{:else}
  <div
    class="app v2"
    class:with-demo={demoOn}
    class:rail-closed={!railOpen}
    class:v2-no-topbar={chrome.hideTopbar}
  >
    <!-- First stop of the Tab order: past the header and the rail straight to the page. -->
    <a class="skip-link" href="#otw-main">{$t('shell.skipToContent')}</a>
    <!-- Compact, grouped navigation mirrors the approved shell without inventing routes. -->
    <!-- Floating rail: Home, the module list (when open), then the recent modules.
         Closed, it narrows to the icon column on a dashboard and leaves every other
         page (the `auto` rail column then collapses to nothing). -->
    {#if railOpen || onDashboard}
    <aside class="sidebar" class:compact={!railOpen}>
      <a
        class="sidebar-link rail-home"
        class:active={onDashboard}
        href="/"
        aria-current={onDashboard ? 'page' : undefined}
      >
        <Icon name="grid" size={18} strokeWidth={1.8} />
        <span>{$t('shell.home')}</span>
      </a>
      {#if railAgent}
        <!-- The Agent sits right under Home on every page (the chat is one click away). -->
        <a
          class="sidebar-link rail-agent"
          class:active={onAgent}
          href={railAgent.base}
          aria-current={onAgent ? 'page' : undefined}
        >
          <Icon name="sparkles" size={18} strokeWidth={1.8} />
          <span>{railAgent.name}</span>
        </a>
      {/if}
      {#if railOpen}
        {@render railLinks(false)}
      {/if}
      {#if recentEntries.length}
        <div class="rail-recent">
          {#if railOpen}<span class="rail-section">{$t('shell.recent')}</span>{/if}
          {#each recentEntries as mod (mod.id)}
            {@render toolLink(mod, false)}
          {/each}
        </div>
      {/if}
    </aside>
    {/if}

    {#if mobileNavOpen}
      <button type="button" class="mobile-nav-backdrop" tabindex="-1" aria-label={$t('common.close')}
        onclick={() => closeMobileNav()}></button>
      <div class="mobile-drawer" role="dialog" aria-modal="true" aria-labelledby="mobile-nav-title" tabindex="-1"
        bind:this={mobileNavBox} onkeydown={mobileNavKeydown}>
        <div class="mobile-drawer-head">
          <strong id="mobile-nav-title">{$t('mobile.navigation')}</strong>
          <button aria-label={$t('common.close')} onclick={() => closeMobileNav()}><Icon name="x" size={18} /></button>
        </div>
        {@render railLinks(true)}
      </div>
    {/if}

    <div class="shell-main" class:no-topbar={chrome.hideTopbar} inert={mobileNavOpen}>
      <!-- Global top bar: module switcher, centered command access, then personal controls. -->
      <header class="topbar otw-scope-dark" hidden={chrome.hideTopbar}>
        <button bind:this={mobileNavTrigger} class="cog mobile-nav-trigger" aria-label={$t('mobile.navigation')}
          aria-haspopup="dialog" aria-expanded={mobileNavOpen} onclick={openMobileNav}>
          <Icon name="menu" size={20} />
        </button>
        <span class="mobile-current" title={pageName}>{pageName}</span>
        <div class="switch-slot">
          <button
            class="cog rail-toggle"
            title={railOpen ? $t('shell.collapseNav') : $t('shell.expandNav')}
            aria-label={railOpen ? $t('shell.collapseNav') : $t('shell.expandNav')}
            aria-expanded={railOpen}
            onclick={toggleRail}
          >
            <Icon name="panel-left" size={17} />
          </button>
          <!-- The logo is dark: it sits on a light tile on the dark header. -->
          <a class="hbrand" href="/" aria-label="OpenTraderWorld">
            <span class="hmark"><img src="/logo-dark.svg" alt="" aria-hidden="true" /></span>
            <span class="hword">OTW</span>
          </a>
          <span class="hsep" aria-hidden="true">/</span>
          <ModuleSwitcher />
        </div>
        <div class="search-slot">
          <GlobalSearch />
          <button
            class="cog"
            class:active={page.url.pathname.startsWith('/agent')}
            title={$t('nav.agent')}
            aria-label={$t('nav.agent')}
            onclick={() => goto('/agent')}
          >
            <Icon name="brain" size={17} />
          </button>
          <VoiceButton />
        </div>
        <div class="topbar-actions">
          {#if $installedIds?.has('time')}<TimerPin />{/if}
          <MarketClock now={clockNow} />
          {#if onDashboard}
            <button
              class="cog hpriv"
              class:active={privacy.hidden}
              title={privacy.hidden ? $t('shell.showData') : $t('shell.hideData')}
              aria-label={privacy.hidden ? $t('shell.showData') : $t('shell.hideData')}
              aria-pressed={privacy.hidden}
              onclick={togglePrivacy}
            >
              <Icon name={privacy.hidden ? 'eye-off' : 'eye'} size={17} />
            </button>
          {/if}
          <NotifBell />
          <AccountMenu />
        </div>
        <div class="mobile-actions" bind:this={mobileActionsBox}>
          <button bind:this={mobileActionsTrigger} class="cog mobile-actions-trigger" aria-label={$t('mobile.actions')}
            aria-expanded={mobileActionsOpen} aria-haspopup="true" onclick={() => mobileActionsOpen = !mobileActionsOpen}>
            <Icon name="more-horizontal" size={20} />
          </button>
          {#if mobileActionsOpen}
            <div class="mobile-actions-menu" role="group" aria-label={$t('mobile.actions')}>
              <button onclick={() => { mobileActionsOpen = false; goto('/agent'); }}><Icon name="brain" size={17} />{$t('nav.agent')}</button>
              <div class="mobile-menu-row"><span>{$t('mobile.theme')}</span><ThemeToggle /></div>
              <div class="mobile-menu-row"><span>{$t('mobile.notifications')}</span><NotifBell /></div>
              <div class="mobile-menu-row"><span>{$t('mobile.exchange')}</span><ExchangeBadge /></div>
              <div class="mobile-menu-row"><span>{$t('mobile.service')}</span><ServiceStatus /></div>
              {#if onDashboard}<button aria-pressed={privacy.hidden} onclick={togglePrivacy}><Icon name={privacy.hidden ? 'eye-off' : 'eye'} size={17} />{privacy.hidden ? $t('shell.showData') : $t('shell.hideData')}</button>{/if}
              <a href="/settings" onclick={() => mobileActionsOpen = false}><Icon name="settings" size={17} />{$t('nav.settings')}</a>
            </div>
          {/if}
        </div>
      </header>

      <!-- Module context: each module renders its own sidebar + content here. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex (always -1: the skip link target) -->
      <div class="module-context" class:beside-rail={railOpen && !onDashboard} id="otw-main" tabindex="-1">
        {@render children?.()}
      </div>
    </div>
  </div>

  <div inert={mobileNavOpen}>
    <MobileFeatureShortcut entries={shortcutEntries} currentId={shortcutCurrent} route={page.url.href} />
  </div>

  <div inert={mobileNavOpen}>
    <!-- Slide-in reminder toasts (global, above all modules). -->
    <ToastBandeau />

    <!-- Voice control: what was heard and what it will do (opened by the top-bar mic). -->
    <VoicePanel />

    <!-- Floating assistant, on every page except /agent (the full chat lives there). -->
    {#if agentQuickButton.loaded && agentQuickButton.show && !page.url.pathname.startsWith('/agent')}
      <AssistantWidget />
    {/if}

    <!-- Back to top, stacked over the assistant button when that one is there. -->
    <ScrollTop stacked={!page.url.pathname.startsWith('/agent')} />
  </div>
{/if}

<style>
  :global(*),
  :global(*::before),
  :global(*::after) {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
  }
  :global(html),
  :global(body) {
    height: 100%;
  }
  :global(body) {
    font-family: var(--font);
    /* Flat institutional ground — no glow, no gradient. */
    background: var(--bg);
    color: var(--text);
    -webkit-font-smoothing: antialiased;
  }

  .app {
    display: grid;
    grid-template-columns: var(--rail-width) minmax(0, 1fr);
    height: 100vh;
    height: 100dvh;
    background: var(--bg);
  }
  .app.with-demo {
    height: calc(100vh - 28px);
    height: calc(100dvh - 28px);
  }
  /* Collapsed: the rail column is gone entirely and the top bar runs edge to edge. */
  .app.rail-closed {
    grid-template-columns: minmax(0, 1fr);
  }

  /* Demo disclaimer dialog — mirrors Modal.svelte's institutional styling. */
  .intro-backdrop {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal);
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(2px);
    padding: var(--space-4);
  }
  .intro {
    width: 100%;
    max-width: 520px;
    max-height: calc(100vh - 2 * var(--space-8));
    overflow-y: auto;
    background: var(--surface-raised);
    border: var(--hairline) solid var(--border-control);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-3);
  }
  .intro-head {
    padding: var(--space-4);
    border-bottom: var(--hairline) solid var(--border);
  }
  .intro-head h3 {
    margin: 0;
    color: var(--text);
    font-size: var(--fs-item-title);
    font-weight: var(--fw-medium);
    letter-spacing: 0.02em;
  }
  .intro-body {
    padding: var(--space-4);
    color: var(--text);
    font-size: var(--text-13);
    line-height: 1.55;
  }
  .intro-body p {
    margin: 0 0 var(--space-3);
  }
  .intro-body ul {
    margin: 0 0 var(--space-3);
    padding-left: var(--space-4);
  }
  .intro-body li {
    margin-bottom: var(--space-2);
  }
  .intro-note {
    margin: 0;
    color: var(--muted);
  }
  .intro-foot {
    display: flex;
    justify-content: flex-end;
    padding: 0 var(--space-4) var(--space-4);
  }
  .intro-btn {
    background: var(--accent);
    color: var(--accent-contrast);
    border: none;
    border-radius: var(--radius-sm);
    padding: var(--space-2) var(--space-4);
    font-size: var(--text-13);
    cursor: pointer;
  }
  .intro-btn:hover {
    filter: brightness(1.08);
  }

  .demo-banner {
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    font-size: var(--fs-small, 12px);
    background: var(--amber);
    /* Amber band stays readable in both themes: dark text on the amber fill. */
    color: var(--accent-fg, #1a1a1a);
    border-bottom: 0.5px solid var(--border);
    white-space: nowrap;
    overflow: hidden;
    padding: 0 var(--space-3);
  }
  .demo-sep {
    opacity: 0.6;
  }
  .demo-count {
    font-variant-numeric: tabular-nums;
    font-weight: var(--weight-semibold);
  }
  .demo-link {
    color: inherit;
    font-weight: var(--weight-semibold);
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .demo-link:hover {
    opacity: 0.75;
  }

  .topbar {
    grid-template-columns: minmax(180px, 1fr) minmax(360px, 460px) minmax(180px, 1fr);
    /* Explicit stacking context above the module content: backdrop-filter alone creates
       one, but without a z-index Safari paints the bar's dropdowns behind positioned
       elements in the page (e.g. dashboard cards). */
    position: relative;
    z-index: var(--z-sticky);
  }
  .shell-main {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: var(--topbar-height) minmax(0, 1fr);
    min-width: 0;
    min-height: 0;
  }
  .shell-main.no-topbar {
    grid-template-rows: minmax(0, 1fr);
  }
  .topbar[hidden] {
    display: none;
  }
  .sidebar {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .sidebar-nav {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    min-height: 0;
  }
  .sidebar-group-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding-right: var(--space-1);
  }
  /* Arranging a section is rare: the pencil stays out of the way until the section is
     hovered or the button itself takes focus. */
  .group-edit {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    margin-bottom: var(--space-2);
    padding: 0;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--dim);
    opacity: 0;
    cursor: pointer;
    transition: opacity var(--dur-fast) var(--ease), color var(--dur-fast) var(--ease);
  }
  .sidebar-group:hover .group-edit,
  .group-edit:focus-visible {
    opacity: 1;
  }
  .group-edit:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .group-edit:disabled {
    opacity: 0;
    cursor: not-allowed;
  }
  .group-edit.mobile-visible { opacity: 1; width: 44px; height: 44px; margin-bottom: 0; }
  /* Workspace and Tools are one block: each group takes its full height and the nav is
     the only scroller, so there is never a scroll inside a scroll. Folding a group or a
     category still collapses it. */
  .sidebar-nav {
    overscroll-behavior: contain;
  }
  .sidebar-group {
    display: flex;
    flex: 0 0 auto;
    flex-direction: column;
  }
  .sidebar-group-label {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0 7px var(--space-2);
    padding: 0;
    border: none;
    background: transparent;
    cursor: pointer;
    font-family: inherit;
  }
  .sidebar-group-label:hover {
    color: var(--text);
  }
  .sidebar-link {
    display: flex;
    align-items: center;
    gap: 10px;
    text-decoration: none;
    transition: background-color var(--dur-fast) var(--ease), color var(--dur-fast) var(--ease);
  }
  .sidebar-link :global(svg) {
    flex: 0 0 auto;
  }
  .sidebar-category {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    min-height: 30px;
    padding: 0 9px;
    border: none;
    border-radius: var(--radius);
    background: transparent;
    font-family: inherit;
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    text-align: left;
    cursor: pointer;
  }
  .sidebar-category span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sidebar-category:hover {
    color: var(--text);
  }
  .sidebar-category-links {
    padding-left: var(--space-3);
  }
  .switch-slot {
    display: flex;
    align-items: center;
  }
  /* Sits hard against the bar's left edge: it replaces the rail, it doesn't sit inside it. */
  .rail-toggle {
    flex: 0 0 auto;
  }
  /* Search and Agent share the true center column of the global bar. */
  .search-slot {
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }
  .search-slot :global(.gsearch) {
    flex: 1;
  }
  .topbar-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .cog.mobile-nav-trigger, .mobile-current, .mobile-actions { display: none; }
  .mobile-nav-backdrop, .mobile-drawer { display: none; }

  /* Utility controls use a quiet square treatment; accent only identifies the active
     destination, never a whole header region. */
  .cog {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 32px;
    border: var(--hairline) solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--muted);
    font-family: inherit;
    font-size: var(--fs-body);
    cursor: pointer;
    text-decoration: none;
  }
  .cog {
    width: 32px;
    line-height: 1;
  }
  .cog:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .cog.active {
    color: var(--text-link);
    border-color: color-mix(in srgb, var(--accent) 36%, var(--border-control));
    background: color-mix(in srgb, var(--accent) 10%, var(--surface));
  }
  /* Module context fills the area below the top bar; modules manage their own layout. */
  .module-context {
    min-height: 0;
    overflow: hidden;
  }

  /* Tablet: the bar runs out of room before the page does. Let the switcher
     shrink, then drop the dashboard label (its icon still says "grid"). The
     status indicator goes last — it's ambient, not actionable. */
  @media (max-width: 900px) {
    .app {
      grid-template-columns: minmax(0, 1fr);
    }
    .sidebar {
      display: none;
    }
    .switch-slot {
      width: auto;
      min-width: 0;
    }
    .rail-toggle {
      display: none;
    }
    .cog.mobile-nav-trigger { display: inline-flex; min-width: 44px; min-height: 44px; flex: 0 0 auto; }
    .topbar {
      display: flex;
      gap: var(--space-2);
    }
    .topbar-actions :global(.status) {
      display: none;
    }
  }

  .bare {
    min-height: 100vh;
    min-height: 100dvh;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--space-6);
  }

  @media (max-width: 900px) {
    .mobile-nav-backdrop { display: block; position: fixed; inset: 0; z-index: calc(var(--z-modal) - 1); width: 100%; border: 0; background: rgb(0 0 0 / .5); }
    .mobile-drawer { display: flex; flex-direction: column; position: fixed; top: 0; bottom: 0; left: 0; z-index: var(--z-modal); width: min(320px, 88vw); height: 100vh; height: 100dvh; min-height: 0; background: var(--sidebar-bg); border-right: var(--hairline) solid var(--border); box-shadow: var(--shadow-3); padding-bottom: env(safe-area-inset-bottom); }
    .mobile-drawer-head { display: flex; align-items: center; justify-content: space-between; min-height: 56px; padding: 0 var(--space-3) 0 18px; border-bottom: var(--hairline) solid var(--border); color: var(--text); }
    .mobile-drawer-head button { display: inline-flex; align-items: center; justify-content: center; width: 44px; height: 44px; border: 0; color: var(--text); background: transparent; }
    .mobile-drawer .sidebar-nav { overflow-y: auto; }
    .mobile-drawer .sidebar-link, .mobile-drawer .sidebar-category { min-height: 44px; }
  }

  @media (max-width: 767px) {
    .topbar { display: flex; gap: var(--space-2); padding-inline: var(--space-3); }
    .topbar .switch-slot, .topbar .search-slot, .topbar .topbar-actions { display: none; }
    .mobile-current { display: block; flex: 1; min-width: 0; margin-right: 52px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-size: var(--text-sm); font-weight: var(--fw-medium); color: var(--text); }
    .mobile-actions { display: block; position: relative; flex: 0 0 auto; }
    .mobile-actions-trigger { width: 44px; height: 44px; }
    .mobile-actions-menu { position: absolute; top: calc(100% + 6px); right: 0; z-index: 1; width: min(280px, calc(100vw - 24px)); max-height: min(70dvh, 460px); overflow-y: auto; padding: 6px; border: var(--hairline) solid var(--border-control); border-radius: var(--radius); background: var(--surface-raised); box-shadow: var(--shadow-2); }
    .mobile-actions-menu > button, .mobile-actions-menu > a, .mobile-menu-row { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 44px; padding: 5px 10px; border: 0; border-radius: var(--radius-sm); color: var(--text); background: transparent; text-align: left; text-decoration: none; font-size: var(--text-sm); }
    .mobile-menu-row { justify-content: space-between; }
    .mobile-menu-row :global(button) { min-width: 44px; min-height: 44px; }
    .mobile-actions-menu > button:hover, .mobile-actions-menu > a:hover { background: var(--surface-2); }
    .mobile-actions-menu button:focus-visible, .mobile-actions-menu a:focus-visible { outline: 2px solid var(--accent); }
  }
  /* ── Design V2 shell (DESIGN.md §3) ─────────────────────────────────────────
     Header across the top, floating rail and page below. The shell-main wrapper
     dissolves (display: contents) so the header and the page become grid items. */
  .app.v2,
  .app.v2.rail-closed {
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: var(--header-h) minmax(0, 1fr);
    grid-template-areas: 'head head' 'rail main';
    background: var(--bg-page);
  }
  .app.v2.v2-no-topbar {
    grid-template-rows: 0 minmax(0, 1fr);
  }
  .app.v2 .shell-main {
    display: contents;
  }
  .app.v2 .module-context {
    grid-area: main;
    background: var(--bg-page);
  }
  /* A module page starts a step off the open rail, as the rail sits off the window edge
     (the dashboard carries that step in its own padding). */
  .app.v2 .module-context.beside-rail {
    margin-left: var(--space-3);
  }

  /* Three columns so the search sits on the bar's true center, whatever the side
     clusters hold. A side column never shrinks below its content: when room runs out
     the search drifts off center instead of overlapping a cluster. */
  .app.v2 .topbar {
    grid-area: head;
    display: grid;
    grid-template-columns: minmax(max-content, 1fr) minmax(0, 560px) minmax(max-content, 1fr);
    align-items: center;
    gap: var(--space-3);
    height: var(--header-h);
    padding-inline: var(--space-4);
    border-bottom: none;
    background: var(--bg-header);
    color: var(--text-primary);
    backdrop-filter: none;
  }
  /* Chart fullscreen hides the bar: the V2 display rules above outrank `.topbar[hidden]`. */
  .app.v2 .topbar[hidden] {
    display: none;
  }
  .app.v2 .switch-slot {
    flex: 0 0 auto;
    justify-self: start;
    width: auto;
    gap: var(--space-3);
  }
  .app.v2 .rail-toggle {
    margin-left: 0;
  }
  .app.v2 .search-slot {
    flex: 0 1 560px;
  }
  .app.v2 .search-slot :global(.gsearch) {
    max-width: 500px;
  }
  .app.v2 .topbar-actions {
    flex: 0 0 auto;
    justify-self: end;
  }
  .hbrand {
    display: inline-flex;
    align-items: center;
    gap: var(--space-3);
    color: var(--text-primary);
    text-decoration: none;
  }
  .hmark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    background: var(--text-primary);
  }
  .hmark img {
    display: block;
    width: 24px;
    height: 24px;
  }
  .hword {
    font-size: var(--text-16);
    font-weight: var(--weight-bold);
    letter-spacing: var(--tracking-title);
  }
  .hsep {
    color: var(--border);
  }
  /* The module switcher reads as the breadcrumb after "OTW /". */
  .app.v2 .switch-slot :global(.switcher .current) {
    border: none;
    background: transparent;
    box-shadow: none;
    color: var(--text-muted);
    font-size: var(--text-13);
  }
  .app.v2 .switch-slot :global(.switcher .current:hover) {
    color: var(--text-primary);
  }
  .app.v2 .switch-slot :global(.switcher .current .icon) {
    display: none;
  }
  /* The privacy eye reads as a tile, like the market clock beside it. */
  .app.v2 .cog.hpriv {
    background: var(--bg-surface);
  }
  .app.v2 .cog.hpriv:hover {
    background: var(--bg-subtle);
  }

  /* Floating rail: a surface with the hairline ring, sized to its content. */
  .app.v2 .sidebar {
    grid-area: rail;
    align-self: start;
    width: 224px;
    max-height: calc(100% - 2 * var(--space-3));
    margin: var(--space-3) 0 var(--space-3) var(--space-3);
    padding: var(--space-2);
    border-right: none;
    border-radius: calc(var(--radius-lg) + 2px);
    background: var(--bg-surface);
    box-shadow: var(--ring-surface);
    overflow: hidden;
  }
  .app.v2 .sidebar.compact {
    width: var(--rail-w);
    align-items: center;
  }
  .app.v2 .sidebar-nav {
    padding: var(--space-2) 0;
  }
  .app.v2 .sidebar-group + .sidebar-group {
    margin-top: var(--space-4);
  }
  .app.v2 .sidebar-group-label,
  .rail-section {
    color: var(--text-muted);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .rail-section {
    display: block;
    margin: 0 7px var(--space-2);
  }
  .app.v2 .sidebar-category {
    color: var(--text-muted);
  }
  .app.v2 .sidebar-link {
    min-height: 34px;
    padding: 0 var(--space-2);
    border: none;
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  .app.v2 .sidebar-link:hover {
    background: var(--bg-sunken);
    color: var(--text-primary);
  }
  .app.v2 .sidebar-link.active {
    background: var(--bg-active);
    color: var(--text-on-active);
  }
  .app.v2 .sidebar-link.active :global(svg) {
    color: var(--accent);
  }
  /* One strong highlight per rail: Home or the open module. The dashboard being shown
     is already lit in the page toolbar, so its Workspace entry only gets the soft tint. */
  .app.v2 .workspace .sidebar-link.active {
    background: var(--bg-selected);
    color: var(--text-primary);
  }
  .app.v2 .workspace .sidebar-link.active :global(svg) {
    color: var(--text-link);
  }
  /* The Agent item under Home carries the strong highlight; its Tools entry the soft tint. */
  .app.v2 .sidebar:has(.rail-agent) .sidebar-nav .sidebar-link.active[href='/agent'] {
    background: var(--bg-selected);
    color: var(--text-primary);
  }
  .app.v2 .sidebar:has(.rail-agent) .sidebar-nav .sidebar-link.active[href='/agent'] :global(svg) {
    color: var(--text-link);
  }
  .app.v2 .sidebar-link span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .rail-recent {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-top: var(--space-2);
    padding-top: var(--space-3);
    box-shadow: inset 0 1px 0 var(--border-subtle);
  }
  /* Closed: the icon column of the mockup, label under the icon. */
  .app.v2 .sidebar.compact .sidebar-link {
    flex-direction: column;
    justify-content: center;
    gap: 3px;
    width: 56px;
    min-height: 0;
    padding: var(--space-2) 0;
    font-size: var(--text-11);
    font-weight: var(--weight-regular);
  }
  .app.v2 .sidebar.compact .sidebar-link span {
    max-width: 52px;
  }
  .app.v2 .sidebar.compact .rail-recent {
    width: 100%;
    align-items: center;
  }

  @media (max-width: 900px) {
    .app.v2,
    .app.v2.rail-closed {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas: 'head' 'main';
    }
    .app.v2 .topbar {
      display: flex;
    }
    .app.v2 .search-slot {
      flex: 1;
    }
  }

  /* Hidden until focused; fixed so it never takes a cell of the shell grid. */
  .skip-link {
    position: fixed;
    top: var(--space-2);
    left: var(--space-2);
    z-index: var(--z-modal, 1000);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--focus-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
    text-decoration: none;
    transform: translateY(-200%);
  }
  .skip-link:focus-visible {
    transform: none;
  }
  .module-context:focus {
    outline: none;
  }
</style>
