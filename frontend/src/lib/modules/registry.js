/**
 * Module registry — the single source of truth for installed/activated modules.
 *
 * The top-left switcher reads this list. Each module owns its full context: its own
 * route subtree, its own sidebar/menu and content. Switching modules navigates to the
 * module's base route, which swaps the whole working area.
 *
 * Phase: first-party modules are declared statically here. Later, community/installed
 * modules will be merged in from the backend module registry (otw-modules).
 */

export const modules = [
  {
    id: 'dashboard',
    name: 'Dashboard',
    icon: 'grid',
    base: '/',
    // The dashboard is the home/overview; it lists activated modules.
    home: true
  },
  {
    id: 'editor',
    name: 'Editor',
    icon: 'pencil',
    base: '/editor',
    descKey: 'module.editor.desc'
  },
  {
    id: 'news',
    name: 'News',
    icon: 'news',
    base: '/news',
    descKey: 'module.news.desc'
  },
  {
    id: 'mailbox',
    name: 'Mailbox',
    icon: 'mail',
    base: '/mailbox',
    descKey: 'module.mailbox.desc'
  },
  {
    id: 'journal',
    name: 'Trading Journal',
    icon: 'book',
    base: '/journal',
    descKey: 'module.journal.desc'
  },
  {
    id: 'subscriptions',
    name: 'Subscriptions',
    icon: 'credit-card',
    base: '/subscriptions',
    descKey: 'module.subscriptions.desc'
  },
  {
    id: 'time',
    name: 'Time Tracker',
    icon: 'timer',
    base: '/time',
    descKey: 'module.time.desc'
  },
  {
    id: 'wealth',
    name: 'MyWealth',
    icon: 'house',
    base: '/wealth',
    descKey: 'module.wealth.desc'
  },
  {
    id: 'goals',
    name: 'Goals',
    icon: 'flag',
    base: '/goals',
    descKey: 'module.goals.desc'
  },
  {
    id: 'todos',
    name: 'ToDo',
    icon: 'check-square',
    base: '/todos',
    descKey: 'module.todos.desc'
  },
  {
    id: 'routines',
    name: 'Trading Routines',
    icon: 'clipboard-list',
    base: '/routines',
    descKey: 'module.routines.desc'
  },
  {
    id: 'mindset',
    name: 'Mindset',
    icon: 'brain',
    base: '/mindset',
    descKey: 'module.mindset.desc'
  },
  {
    id: 'remindme',
    name: 'RemindMe',
    icon: 'alarm-clock',
    base: '/remindme',
    descKey: 'module.remindme.desc'
  },
  {
    id: 'findb',
    name: 'FinanceDatabase',
    icon: 'database',
    base: '/findb',
    descKey: 'module.findb.desc'
  },
  {
    id: 'calendar',
    name: 'Calendar',
    icon: 'calendar',
    base: '/calendar',
    descKey: 'module.calendar.desc'
  },
  {
    id: 'economics',
    name: 'Economic Calendar',
    icon: 'calendar-days',
    base: '/economics',
    descKey: 'module.economics.desc'
  },
  {
    id: 'fundamentals',
    name: 'Fundamentals',
    icon: 'landmark',
    base: '/fundamentals',
    descKey: 'module.fundamentals.desc'
  },
  {
    id: 'histdata',
    name: 'Historical Data',
    icon: 'download',
    base: '/histdata',
    descKey: 'module.histdata.desc'
  },
  {
    id: 'histviz',
    name: 'Charts',
    icon: 'candlestick',
    base: '/histviz',
    descKey: 'module.histviz.desc',
    // Charts the Historical Data catalog; unusable without it.
    requires: ['histdata']
  },
  {
    id: 'backtest',
    name: 'Backtest',
    icon: 'rewind-chart',
    base: '/backtest',
    descKey: 'module.backtest.desc',
    // Reads the Historical Data dataset catalog; unusable without it.
    requires: ['histdata']
  },
  {
    id: 'robots',
    name: 'Trading Bots',
    icon: 'bot',
    base: '/robots',
    descKey: 'module.robots.desc',
    // A robot runs a Backtest strategy forward over Backtest's datasets.
    requires: ['backtest']
  },
  {
    id: 'mportfolios',
    name: "Managers' Portfolios",
    icon: 'user-up',
    base: '/mportfolios',
    descKey: 'module.mportfolios.desc'
  },
  {
    id: 'portfolios',
    name: 'Portfolio Tracker',
    icon: 'briefcase',
    base: '/portfolios',
    descKey: 'module.portfolios.desc'
  },
  {
    id: 'watchlists',
    name: 'Watchlists',
    icon: 'list-star',
    base: '/watchlists',
    descKey: 'module.watchlists.desc'
  },
  {
    id: 'scanner',
    name: 'Scanner',
    icon: 'radio',
    base: '/scanner',
    descKey: 'module.scanner.desc',
    // Scans instruments on the Historical Data connectors and links each hit to the chart.
    requires: ['histdata']
  },
  {
    id: 'taxcalc',
    name: 'Tax Calculator',
    icon: 'receipt',
    base: '/taxcalc',
    descKey: 'module.taxcalc.desc'
  },
  {
    id: 'quant',
    name: 'Quant Tools',
    icon: 'sigma',
    base: '/quant',
    descKey: 'module.quant.desc',
    // Analyses the Historical Data catalog; unusable without it.
    requires: ['histdata']
  },
  {
    id: 'lab',
    name: 'Lab',
    icon: 'flask',
    base: '/lab',
    descKey: 'module.lab.desc',
    // Universes are Hist Data datasets; a study's tables are Editor databases.
    requires: ['histdata', 'editor']
  },
  {
    id: 'options',
    name: 'Options',
    icon: 'payoff',
    base: '/options',
    descKey: 'module.options.desc'
  },
  {
    id: 'resources',
    name: 'Resources',
    icon: 'bookmark',
    base: '/resources',
    descKey: 'module.resources.desc'
  },
  {
    id: 'prompt-store',
    name: 'Prompt Store',
    icon: 'message-square-text',
    base: '/prompt-store',
    descKey: 'module.prompt-store.desc'
  },
  {
    id: 'community-docs',
    name: 'Community Docs',
    icon: 'book-spread',
    base: '/community-docs',
    descKey: 'module.community-docs.desc'
  },
  {
    id: 'webhooks',
    name: 'Webhooks',
    icon: 'webhook',
    base: '/webhooks',
    descKey: 'module.webhooks.desc',
    // v1's only redirect target is RemindMe notifications; pointless without it.
    requires: ['remindme']
  },
  {
    id: 'agent',
    name: 'Agent',
    icon: 'brain',
    base: '/agent',
    descKey: 'module.agent.desc'
  },
  {
    id: 'automator',
    name: 'Automator',
    icon: 'zap',
    base: '/automator',
    descKey: 'module.automator.desc'
  }
];

/**
 * A module's name in the active language: `module.<id>.name`, else the English `name` above.
 * Pass the `$t` function, so a `$derived` that calls this follows a language switch.
 */
export function moduleName(t, module) {
  if (!module) return '';
  const key = `module.${module.id}.name`;
  const s = t(key);
  return s === key ? module.name : s;
}

/** Find the module that owns a given pathname (longest matching base wins). */
export function moduleForPath(pathname) {
  let best = modules.find((m) => m.home) ?? modules[0];
  let bestLen = -1;
  for (const m of modules) {
    if (m.base === '/') {
      if (pathname === '/' && bestLen < 0) best = m;
      continue;
    }
    if ((pathname === m.base || pathname.startsWith(m.base + '/')) && m.base.length > bestLen) {
      best = m;
      bestLen = m.base.length;
    }
  }
  return best;
}

export function moduleById(id) {
  return modules.find((m) => m.id === id);
}

/** Feature modules (everything except the always-on home/dashboard). */
export const featureModules = modules.filter((m) => !m.home);

/**
 * Modules visible given an installed-id set. The home/dashboard is always shown; feature
 * modules appear only when installed. A `null` set (not yet loaded) shows everything to
 * avoid a flash of an empty switcher.
 */
export function visibleModules(installed) {
  if (!installed) return modules;
  return modules.filter((m) => m.home || installed.has(m.id));
}

/**
 * Modules a given module depends on that are not in the installed set. Returns the
 * missing module descriptors (so callers can render names/icons), or `[]` when all
 * requirements are met. A `null` set (not yet loaded) is treated as "all present" to
 * avoid a flash of a false alert before the installed set arrives.
 */
export function missingRequirements(id, installed) {
  if (!installed) return [];
  const m = moduleById(id);
  if (!m?.requires?.length) return [];
  return m.requires.filter((r) => !installed.has(r)).map((r) => moduleById(r)).filter(Boolean);
}
