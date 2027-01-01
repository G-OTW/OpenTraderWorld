// FullCalendar 7 setup shared by the personal calendar and the automator agenda.
//
// v7 ships no CSS of its own and renders hashed class names only. The skeleton and the
// classic theme give the layout; the class hooks below put the semantic v6 class names back
// on the elements the design rules style (`fc-daygrid-day`, `fc-event`, ...), so those rules
// keep one stable selector per element. Colours come from the `--fc-classic-*` variables:
// the stock palette gives the defaults and each host maps them to the app tokens.
import 'fullcalendar/skeleton.css';
import 'fullcalendar/themes/classic/theme.css';
import 'fullcalendar/themes/classic/palette.css';
import classicTheme from 'fullcalendar/themes/classic';

export { Calendar } from 'fullcalendar';
export { default as dayGridPlugin } from 'fullcalendar/daygrid';
export { default as timeGridPlugin } from 'fullcalendar/timegrid';
export { default as multiMonthPlugin } from 'fullcalendar/multimonth';
export { default as interactionPlugin } from 'fullcalendar/interaction';
export { classicTheme };

const join = (...parts) => parts.flat().filter(Boolean).join(' ');

// The day flags v6 carried as classes.
const dayFlags = (info) => [
  info.isToday && 'fc-day-today',
  info.isOther && 'fc-day-other',
  info.isDisabled && 'fc-day-disabled',
  info.isPast && 'fc-day-past',
  info.isFuture && 'fc-day-future',
  info.dow === 0 && 'fc-day-sun',
  info.dow === 6 && 'fc-day-sat'
];

export const fcClassHooks = {
  // Day headers; the "+N more" popover header is a day header in v7.
  dayHeaderClass: (info) => join(info.inPopover ? 'fc-popover-header' : 'fc-col-header-cell', dayFlags(info)),
  dayHeaderInnerClass: (info) => (info.inPopover ? 'fc-popover-title' : 'fc-col-header-cell-cushion'),
  // Day cells; the popover body is a day cell in v7.
  dayCellClass: (info) => join(info.inPopover ? 'fc-popover-body' : 'fc-daygrid-day', dayFlags(info)),
  dayCellInnerClass: 'fc-daygrid-day-frame',
  dayCellTopClass: 'fc-daygrid-day-top',
  dayCellTopInnerClass: 'fc-daygrid-day-number',
  // Time grid.
  dayLaneClass: (info) => join('fc-timegrid-col', dayFlags(info)),
  slotLaneClass: (info) => join('fc-timegrid-slot', info.isMinor && 'fc-timegrid-slot-minor'),
  slotHeaderClass: 'fc-timegrid-slot-label',
  slotHeaderInnerClass: 'fc-timegrid-slot-label-cushion',
  allDayHeaderInnerClass: 'fc-timegrid-axis-cushion',
  allDayDividerClass: 'fc-timegrid-divider',
  nowIndicatorLineClass: 'fc-timegrid-now-indicator-line',
  nowIndicatorHeaderClass: 'fc-timegrid-now-indicator-arrow',
  // Events.
  eventClass: 'fc-event',
  eventInnerClass: 'fc-event-main',
  eventTimeClass: 'fc-event-time',
  eventTitleClass: 'fc-event-title',
  rowEventClass: 'fc-daygrid-event fc-daygrid-block-event fc-h-event',
  listItemEventClass: 'fc-daygrid-event fc-daygrid-dot-event',
  listItemEventBeforeClass: 'fc-daygrid-event-dot',
  columnEventClass: 'fc-timegrid-event fc-v-event',
  moreLinkClass: 'fc-more-link',
  rowMoreLinkClass: 'fc-daygrid-more-link',
  popoverClass: 'fc-popover',
  highlightClass: 'fc-highlight',
  // Year view.
  singleMonthClass: 'fc-multimonth-month',
  singleMonthHeaderClass: 'fc-multimonth-title',
  singleMonthHeaderInnerClass: 'fc-multimonth-title-text',
  // The frame around each table (a year-view month).
  tableClass: 'fc-scrollgrid',
  viewClass: (info) => `fc-${info.view.type}-view`
};
