// The personal calendar on FullCalendar 7 in a real browser. v7 renders hashed class names
// only: the class hooks in fullcalendar.js put the semantic names back, the design rules key
// on them, and the app tokens colour the classic theme. The "+N more" popover mounts in
// <body> and carries its own class so the same rules reach it.
import { afterEach, describe, expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import './calendar-v2.css';
import PersonalCalendar from './PersonalCalendar.svelte';

const events = [
  { id: '1', title: 'Board meeting', start: '2026-03-16T09:00:00Z', end: '2026-03-16T10:00:00Z', allDay: false, extendedProps: { source: 'event' } },
  { id: 'goal:1', title: 'Ship', start: '2026-03-20', allDay: true, color: 'var(--chart-6)', extendedProps: { source: 'goal' } },
  { id: 'todo:1', title: 'Taxes', start: '2026-03-20', allDay: true, className: 'otw-overlay-done', extendedProps: { source: 'todo' } },
  { id: 'todo:2', title: 'Bank', start: '2026-03-20', allDay: true, extendedProps: { source: 'todo' } },
  { id: 'todo:3', title: 'Rent', start: '2026-03-20', allDay: true, extendedProps: { source: 'todo' } }
];

const settle = () => new Promise((r) => setTimeout(r, 300));

function mountTarget() {
  const pageEl = document.createElement('div');
  pageEl.className = 'cal-page';
  pageEl.innerHTML = '<div class="content" style="height:700px;width:1000px;display:flex;flex-direction:column"></div>';
  document.body.append(pageEl);
  return pageEl.querySelector('.content');
}

afterEach(() => document.querySelectorAll('.cal-page, .fc-popover').forEach((el) => el.remove()));

describe('PersonalCalendar on FullCalendar 7', () => {
  test('the month grid carries the semantic classes the design rules style', async () => {
    const target = mountTarget();
    render(PersonalCalendar, { target, props: { events } });
    await settle();
    const host = target.querySelector('.fc-host.fc');
    // The theme reads the app surface, not the stock palette's white.
    const css = getComputedStyle(host);
    expect(css.getPropertyValue('--fc-classic-background').trim()).toBe(css.getPropertyValue('--bg-surface').trim());
    const today = host.querySelector('.fc-daygrid-day.fc-day-today');
    expect(today).toBeTruthy();
    const num = today.querySelector('.fc-daygrid-day-number');
    expect(num.textContent.trim()).toBe('16');
    expect(getComputedStyle(num).fontFamily).toContain('Mono');
    expect(host.querySelectorAll('.fc-col-header-cell')).toHaveLength(7);
    expect(host.querySelector('.fc-event.otw-src-goal')).toBeTruthy();
    expect(host.querySelector('.fc-daygrid-dot-event .fc-event-time')).toBeTruthy();
    expect(host.querySelector('.fc-dayGridMonth-view')).toBeTruthy();
  });

  test('the "+N more" popover gets the calendar class and its styles', async () => {
    const target = mountTarget();
    render(PersonalCalendar, { target, props: { events } });
    await settle();
    target.querySelector('.fc-daygrid-more-link').click();
    await settle();
    const popover = document.querySelector('.fc-popover.otw-cal-popover');
    expect(popover).toBeTruthy();
    expect(popover.closest('.fc-host')).toBeNull(); // mounted outside the calendar
    expect(getComputedStyle(popover).borderTopLeftRadius).not.toBe('0px');
    const done = popover.querySelector('.otw-overlay-done .fc-event-title');
    expect(getComputedStyle(done).textDecorationLine).toBe('line-through');
  });
});
