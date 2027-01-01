// Context key of the widget frame (WidgetShell): `{ size, moduleHref, moduleName, el, theme, retry }`.
// WidgetState and the chart parts read it to follow the V2 widget contract (DESIGN.md §4)
// without every widget passing it down. Outside a frame the context is undefined and they
// behave as before.
import { getContext } from 'svelte';

export const FRAME_KEY = Symbol('otw-widget-frame');

/** The enclosing widget frame, or null outside one. */
export function widgetFrame() {
  return getContext(FRAME_KEY) ?? null;
}
