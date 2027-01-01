# Notes & organization

The everyday modules: documents, tasks, goals, calendar, reminders, plus a few built for a trader's discipline.

## Editor {#editor}

A rich document editor in the Notion style. Documents live in a folder tree; type `/` for the block menu.

- **Blocks**: headings, lists, to-do lists, quotes, code blocks, dividers, links, images (uploaded or by URL), videos (YouTube or Vimeo link), text color, highlight, font size, normal or full width. Saves automatically.
- **Databases**: a document type with typed columns (text, select, URL…), viewable as **table**, **kanban** (grouped by a select column) or **gallery** (with a cover-image column). Drag to reorder rows and columns.
- **Submit for publication**: send a document to the [Community Docs](/modules/news-research#community-docs) review queue, formatting preserved, with language, categories and optional author credit.
- **Versions** (opt-in): switch versioning on in [Settings → Versioning](/config/settings#versioning), then per page or database from its history menu. **Save version** stores a snapshot with its date and an optional note; open one to view it read-only, restore it (the restored state is saved as one new version, noted with the restored version's date) or delete it. The history opens in a window with a search over notes and dates; the version matching the current file is marked. Notes are capped at 500 characters. Images and videos are not copied: a version points to the same uploads. Turning versioning off for a file asks whether to keep or delete its versions. Deleting a file deletes its versions too, after a confirmation. Agents with Editor write access can save, restore and delete versions through [MCP](/config/ai-agents).

## ToDo {#todos}

A task list that stays out of the way: tasks with due date, time, category and notes. Filter by pending/done/overdue or by category, sort by due date; overdue/today/soon flags do the nagging. The **Timeline** counts the dated tasks by year, month or day: click a slot to zoom in and filter the list to it, **Zoom out** to walk back. A dashboard widget shows what's open.

## Goals {#goals}

Goals with **measurable metrics**. Give each goal a deadline, a category, a color, and one or more metrics with a current value, target and points. Increment them as you progress, or toggle a metric reached, and the goal's completion follows the points. Filter open/reached/overdue or by category; drag to order, or sort by deadline. **Statistics** charts your goals by status, by deadline, by time remaining and by metrics reached, with the average progress and the goals due within a week.

## Calendar {#calendar}

A personal calendar (year/month/week/day) for events with category, color, location and notes. Its trick is **overlays**: it can also display your **Reminders**, **ToDos with a due date** and **Goal deadlines**, each toggleable: one place to see the week. Creating an event can also create a synced reminder at the start time. Saving the event later passes on only what changed on the event, so what you changed on the reminder in RemindMe stays.

## RemindMe {#remindme}

Reminders, one-off or recurring (with start date, end date or max count), that fire as **in-app notifications** with a notification inbox. Reminders, [routines](#routines) and [Automator schedules](/modules/automator#schedules) all set their recurrence with the same picker.

- **Linked reminders**: attach a reminder to a goal or a todo and it deep-links back to it. Most other modules have an *Add reminder* button that creates a reminder without leaving the page (a subscription row pre-fills its next billing date), with no link back. That button and the dashboard's Reminder widget offer the same fields as RemindMe.
- **Channels**: also deliver to **email, Telegram, Slack or Discord**, picked from the shared [notification channels](/config/settings#notifications). A reminder lists the channels RemindMe has been granted; the credentials and the grants live in Settings, once for the whole app.

## Webhooks {#webhooks}

Give any external service a private URL to **POST alerts into OpenTraderWorld**: charting and alerting platforms, broker notifications, uptime monitors, scripts, anything that can fire an HTTP request. The payload is received and routed into a module.

- **Private URL, no headers**: each endpoint carries a **256-bit token in the URL path** (`/api/hooks/<token>`), because many alerting senders can't set an `Authorization` header. Tokens are stored **hashed** and shown **once** at creation; failed lookups are throttled.
- **Liberal payloads**: send plain text or JSON; the parser accepts loose field names, so most senders work without special formatting.
- **Routing**: each endpoint redirects its payload to a target module. Three targets: **[RemindMe](#remindme)**, where an incoming payload becomes an in-app notification pushed on to your enabled channels (email/Telegram/Slack/Discord); the **[Automator](/modules/automator)**, where it starts a run of the workflow the endpoint is bound to (with no workflow yet, name one in the form: it is created empty and selected, and you build it in the Automator afterwards); and **Historical data**, where your own script pushes bars or ticks into a [custom push source](/modules/market-data#custom-push).
- **Delivery log**: the most recent deliveries per endpoint are kept so you can confirm a sender is reaching you and see what it sent.

Manage endpoints at **/webhooks**.

::: warning The sender has to be able to reach you
A webhook is only useful if the sending service can open a connection to your host. In `local` (and plain LAN) network mode nothing outside can, and the page warns you when the current mode isn't reachable from the internet. Either change the mode in [Settings → Network](/config/network), or point a tunnel (e.g. Cloudflare Tunnel) at the host and keep the app otherwise private.
:::

## Trading Routines {#routines}

Recurring **session checklists**: pre-market prep, in-session discipline, post-market review. Each comes due on the schedule you set: every N days, chosen weekdays every N weeks, given days of the month, the nth weekday of the month, or a single date. Tick items off per day and browse past days. **Mark day done** when you acted and followed the routine; the **Consistency** calendar lets you mark any day by hand, green (acted, routine followed) or amber (acted, routine skipped), and the board counts the days done over the week, month or year. Starter checklists are included.

## Time Tracker {#time}

Projects with start/stop **timers** (or manually added ranges), optional **time budgets** with over-budget warnings, planned end dates, and an **hourly rate** to value the time. The **Breakdown** tab charts tracked hours by day/week/month, filterable by project and category. If a timer was left running while the app was closed, it asks whether to keep or revert that time. **Pin to top bar** puts a project's timer in the top bar, to start or pause it from any page.

## Mindset {#mindset}

A daily **check-in** for the trader's psyche. Answer a few prompts before or after the session: scales (focus, discipline), choices (calm / anxious / FOMO), free text. Prompts are **fully customizable**; a starter set is included.

- **Dashboard**: each day gets one mindset score from 0 to 100, compared with the previous period. It shows extreme days, unusual answers, a questions-by-day heatmap and progress per question. Words that repeat in your free answers and day notes form a word cloud. The cloud leaves out trading words and counts the forms of one word (plurals included) as one; **Ignored words** edits that list, and **Restore defaults** puts the shipped one back.
- **Scoring**: in Templates, each scale or choice prompt says whether higher or lower is better. Tags and free text are never scored.
- **Mindset vs trading**: pick a journal to compare your score, tags and words with its daily P&L. A day with only open trades counts as neither a win nor a loss.
- **History**: one row per day, unfold a day to reread its answers.
- **Journal day**, on the day's check-in, opens that day's report in the [Trading Journal](/modules/journal#day-report), which links back here.

## Prompt Store {#prompt-store}

A library for the **AI prompts** you reuse: market recaps, journaling questions, research templates. Prompts show as a grid of vignettes (name, tags, last-saved) with a search over name, tags and body.

- **Tags**: add free-form tags in the editor; filter the grid with the tag bar.
- **Rate & filter**: give a prompt a thumbs up or down and quickly filter to either.
- **Version history**: every save is kept; open a prompt's **History** to preview any earlier revision and **roll back** to it (the restore is saved as a new version, so nothing is lost).
- **Duplicate**: fork a prompt to branch a variant.
