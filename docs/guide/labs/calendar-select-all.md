---
feature: calendar-select-all
key: labs.calendar_bulk_select
title: Select all calendars
for: []
ask: Add a button to include or leave out every calendar at once?
group: Meetings
os: macOS
vibehex: false
---

# Select all calendars

**What it does.** Adds one button beside the Calendars row: Select all includes every calendar, and once all are in, it reads Deselect all.

**Turn it on when.** You have many calendars and switching each one is slow.

**Leave it off when.** You have one or two calendars.

**Needs.** macOS, Meetings on, and a calendar connected in Meetings › Settings › When a call starts.

**Where.** Labs › Select all calendars (`labs.calendar_bulk_select`). Related: `meetings.calendar.connected`.

**Asked as.** "Select all calendars at once"; «Выбрать все календари сразу».

<!-- sources: src/rune_ui/platform_settings.rs:853-862 (calendar rows under When a call starts); src/labs/card.rs:89,346-348; src/labs/description.rs:212-214; src/labs/feature.rs:214; src/control/settings/registry.rs:867-873; src/rune_ui/platform_settings.rs:1040-1102; docs/features/meetings.md:134-135,1136,1173-1180 -->
