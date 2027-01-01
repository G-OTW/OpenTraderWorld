/** Lab: whether the app runs as the public demo. One read of `/api/demo` per page load,
 *  shared by every Lab screen: in the demo every write control is hidden or disabled and
 *  the pages say so, everything stays readable. */
export const labDemo = $state({ on: false });

let asked = false;

/** Ask once; later calls do nothing. A failed read leaves the flag off. */
export function checkDemo() {
  if (asked || typeof fetch === 'undefined') return;
  asked = true;
  fetch('/api/demo')
    .then((r) => (r.ok ? r.json() : null))
    .then((d) => (labDemo.on = !!d?.demo))
    .catch(() => {});
}
