---
feature: meeting-api-status
key: labs.meeting_api_status
title: Meeting status in the API
for: []
group: Meetings
os: every OS
vibehex: false
---

# Meeting status in the API

**What it does.** Lets apps that use VibeHex's local API read a recording meeting's microphone and system audio levels, and how far its transcript has got.

**Turn it on when.** You build or use a tool that shows a meeting's state.

**Leave it off when.** No other app talks to VibeHex.

**Needs.** Meetings on, and an app that uses the local API.

**Good to know.** No audio and no transcript text is shared this way.

**Where.** Labs › Meeting status in the API (`labs.meeting_api_status`).

**Asked as.** "Show the recording level in my own widget"; «Уровень записи встречи через API».

<!-- sources: src/labs/card.rs, src/labs/description.rs, src/labs/feature.rs (MeetingApiStatus) -->
