/**
 * Theme store: light / dark / system.
 *
 * The choice persists as the `otw-theme` user preference (`$lib/prefs.svelte.js`: the
 * database, mirrored to localStorage under the same key and raw value) and is applied
 * by stamping `data-theme` on <html>, always with the resolved value:
 *   - 'light' / 'dark' → explicit, stamps that value.
 *   - 'system'         → stamps what the OS asks for (`prefers-color-scheme`) and follows
 *                        it live. A stamped value lets otw-tokens.css (design V2) switch on
 *                        `data-theme` alone, without a prefers-color-scheme copy.
 *
 * A tiny inline snippet in app.html applies the persisted choice before first
 * paint to avoid a flash; this store keeps it in sync at runtime.
 */

import { getPref, onPref, setPref } from '$lib/prefs.svelte.js';

const STORAGE_KEY = 'otw-theme';
const CHOICES = ['light', 'dark', 'system'];

function read() {
  const v = getPref(STORAGE_KEY, 'system');
  return CHOICES.includes(v) ? v : 'system';
}

const DARK_QUERY = '(prefers-color-scheme: dark)';

function osTheme() {
  if (typeof matchMedia === 'undefined') return 'light';
  return matchMedia(DARK_QUERY).matches ? 'dark' : 'light';
}

function apply(choice) {
  if (typeof document === 'undefined') return;
  document.documentElement.setAttribute('data-theme', choice === 'system' ? osTheme() : choice);
}

class ThemeStore {
  choice = $state(read());
  /** The OS preference, tracked so `resolved` (and 'system') follow it live. */
  os = $state(osTheme());

  constructor() {
    // The server's choice arrives after first paint (another browser may have changed it).
    onPref(STORAGE_KEY, () => {
      this.choice = read();
      apply(this.choice);
    });
    if (typeof matchMedia !== 'undefined') {
      matchMedia(DARK_QUERY).addEventListener?.('change', () => {
        this.os = osTheme();
        if (this.choice === 'system') apply('system');
      });
    }
  }

  /** The concrete theme in effect right now ('light' | 'dark'), resolving 'system'. */
  get resolved() {
    return this.choice === 'system' ? this.os : this.choice;
  }

  set(choice) {
    if (!CHOICES.includes(choice)) return;
    this.choice = choice;
    setPref(STORAGE_KEY, choice);
    apply(choice);
  }

  /** Re-assert the current choice against the DOM (call once on mount). */
  init() {
    apply(this.choice);
  }
}

export const theme = new ThemeStore();
