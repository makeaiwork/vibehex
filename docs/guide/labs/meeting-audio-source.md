---
feature: meeting-audio-source
key: labs.meeting_audio_source
title: Choose meeting audio
for: []
ask: Record only one app or output device in meetings?
group: Meetings
os: every OS
vibehex: false
---

# Choose meeting audio

**What it does.** A meeting recording takes all computer audio as the other side, so videos and notifications land in the transcript. This adds Computer audio to Meetings › Settings: all audio, one output device, or one app (say, Zoom).

**Turn it on when.** Other sounds play during calls.

**Leave it off when.** The call is the only thing playing.

**Needs.** Meetings turned on. One app on Windows needs Windows 10 version 2004 or later.

**Good to know.** A chosen app that isn't playing, or an unplugged device, records silence; VibeHex never falls back to all audio.

**Where.** Labs › Choose meeting audio (`labs.meeting_audio_source`); Meetings › Settings › Computer audio (`labs.meeting_audio_source_choice`).

**Asked as.** "Record only Zoom, not my music"; «Записывать звук одного приложения».

<!-- sources: src/labs/card.rs:129,439-441; src/labs/description.rs:297-299; src/labs/feature.rs:244; src/control/settings/registry.rs:953-962; src/labs/gates.rs:621-631; src/rune_ui/labs.rs:757-759; src/rune_ui/platform_settings.rs:695-728; src/rune_ui/meetings/audio_source.rs:1-80; docs/features/meetings.md:431-490 -->
