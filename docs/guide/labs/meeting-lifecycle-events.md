---
feature: meeting-lifecycle-events
key: labs.meeting_lifecycle_events
title: Meeting events for other apps
for: []
group: Meetings
os: every OS
vibehex: false
---

# Meeting events for other apps

**What it does.** Tells apps that use VibeHex's local API when a meeting starts, stops, is transcribed, or fails, and which one it is.

**Turn it on when.** You connect meetings to your own scripts.

**Leave it off when.** No other app talks to VibeHex.

**Needs.** Meetings on, and an app that uses the local API.

**Good to know.** Only the meeting's id is sent, never its title, transcript, or audio.

**Where.** Labs › Meeting events for other apps (`labs.meeting_lifecycle_events`).

**Asked as.** "Run a script when a meeting starts"; «Запускать скрипт, когда началась запись встречи».

<!-- sources: src/labs/card.rs, src/labs/description.rs, src/labs/feature.rs (MeetingLifecycleEvents) -->
