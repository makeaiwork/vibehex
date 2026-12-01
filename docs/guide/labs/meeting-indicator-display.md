---
feature: meeting-indicator-display
key: labs.meeting_indicator_display
title: Indicator on any display
for: []
ask: Keep the meeting recording indicator on whichever display you drag it to?
group: Meetings
os: [macOS, Windows]
vibehex: false
---

# Indicator on any display

**What it does.** Lets you drag the meeting recording indicator onto another display, not just another corner of the main one. It stays there, and VibeHex's call offers and notices show on that display too.

**Turn it on when.** Your calls are on a display that isn't the main one.

**Leave it off when.** You have one display.

**Needs.** macOS or Windows, Meetings turned on, and Show recording indicator on.

**Where.** Labs › Indicator on any display (`labs.meeting_indicator_display`). Saved by dragging (`meetings.recording_indicator_display`).

**Asked as.** "Move the recording indicator to my other monitor"; «Индикатор записи на втором мониторе».

<!-- sources: src/labs/card.rs:128,436-438; src/labs/description.rs:294-296; src/labs/feature.rs:243; src/control/settings/registry.rs:793-797,994,1221; src/labs/gates.rs:72-78; src/rune_ui/labs.rs:775-780; src/rune_ui/platform_settings.rs:539; docs/features/meetings.md:185-195,410-419,1386-1390,1535-1558,1583-1602 -->
