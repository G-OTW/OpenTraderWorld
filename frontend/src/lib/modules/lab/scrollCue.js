/**
 * Horizontal scroll cue (`use:scrollCue`, or `use:scrollCue={'.wrap'}` to watch a scroller
 * inside the node, such as the shared Table's own wrapper). While content hides past an edge
 * the node carries `lab-more-right` / `lab-more-left`, which `lab-v2.css` draws as a fade on
 * that edge (`.lab-hscroll`), so a wide table says it scrolls. A sticky first column is left
 * out of the left fade (`--cue-left`, its width).
 */
export function scrollCue(node, selector = null) {
  let sel = selector;
  let frame = 0;
  const scroller = () => (sel ? node.querySelector(sel) : null) ?? node;
  const update = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const el = scroller();
      const more = el.scrollWidth - el.clientWidth;
      node.classList.toggle('lab-more-right', more > 1 && el.scrollLeft < more - 1);
      node.classList.toggle('lab-more-left', more > 1 && el.scrollLeft > 1);
      // A first column that stays put (sticky) is not what scrolls: the left fade starts
      // after it, so it never dims the names in it.
      const first = el.querySelector?.('thead th:first-child, tr > :first-child');
      const pinned = first && getComputedStyle(first).position === 'sticky' ? first.offsetWidth : 0;
      node.style.setProperty('--cue-left', `${pinned}px`);
    });
  };
  node.classList.add('lab-hscroll');
  // Capture: the scroll of an inner scroller does not bubble.
  node.addEventListener('scroll', update, true);
  const ro = new ResizeObserver(update);
  ro.observe(node);
  const mo = new MutationObserver(update);
  mo.observe(node, { childList: true, subtree: true });
  update();
  return {
    update(next) {
      sel = next;
      update();
    },
    destroy() {
      cancelAnimationFrame(frame);
      node.removeEventListener('scroll', update, true);
      ro.disconnect();
      mo.disconnect();
    }
  };
}
