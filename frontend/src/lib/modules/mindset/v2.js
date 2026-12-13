/** Design V2 helper: a sentence cut into text and figure parts, so the figures render in the
 *  mono face (odd indexes are the figures). Text only, the wording stays the translation's. */
import { get } from 'svelte/store';
import { intlLocale } from '$lib/i18n';
export function figureParts(text) {
  return String(text ?? '').split(/(\d+(?:[.,:/]\d+)*)/);
}

/** Design V2: an ISO day as the locale's short day and month (dd/mm, mm/dd…), for chart axes. */
export function dayMonth(iso) {
  return new Date(`${iso}T00:00:00`).toLocaleDateString(get(intlLocale), { day: '2-digit', month: '2-digit' });
}
