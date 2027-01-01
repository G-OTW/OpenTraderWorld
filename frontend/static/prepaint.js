// Pre-paint theme, loaded before SvelteKit so the first frame is already in the user's
// colours (no flash of a light page before a dark one).
//
// This lives in its own file rather than inline in app.html because of the Content-Security
// Policy: `script-src 'self'` admits no inline script, and the alternative (a hash in the
// policy) would have to be recomputed by hand every time this file is touched. SvelteKit
// hashes its own injected inline script at build time; it does not hash ours.
(function () {
  try {
    var root = document.documentElement;
    // Theme: always stamp the resolved value ('system' asks the OS), as theme/store.svelte.js.
    var c = localStorage.getItem('otw-theme');
    if (c !== 'light' && c !== 'dark')
      c = window.matchMedia && matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    root.setAttribute('data-theme', c);
  } catch (e) {}
})();
