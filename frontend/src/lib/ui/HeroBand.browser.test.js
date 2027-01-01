// The hero band in a real browser: the band ground and radius come from
// the tokens, columns after the first carry the band hairline, and the legacy text
// tokens resolve to the on-band values inside it, over the dark token scope.
import { describe, expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { createRawSnippet } from 'svelte';
import HeroBand from './HeroBand.svelte';

const cols = createRawSnippet(() => ({
  render: () => '<div><div class="band-col">A</div><div class="band-col">B</div></div>'
}));

describe('HeroBand', () => {
  test('draws the band with its columns and on-band text', async () => {
    const { container } = await render(HeroBand, { props: { label: 'Today', children: cols } });
    const band = container.querySelector('section.hero-band');
    expect(band.getAttribute('aria-label')).toBe('Today');
    const css = getComputedStyle(band);
    expect(css.backgroundColor).toBe('rgb(13, 34, 38)'); // --bg-band, light theme
    expect(css.borderTopLeftRadius).toBe('18px'); // --radius-xl
    const scope = band.querySelector('.band-scope');
    const sc = getComputedStyle(scope);
    expect(sc.display).toBe('contents');
    expect(sc.getPropertyValue('--text').trim()).toBe('#EEF2F0'); // --text-on-band
    expect(sc.getPropertyValue('--up').trim()).toBe('#5FD3A0'); // dark scope on a light page
    const [first, second] = band.querySelectorAll('.band-col');
    expect(getComputedStyle(first).boxShadow).toBe('none');
    expect(getComputedStyle(second).boxShadow).toContain('inset');
  });
});
