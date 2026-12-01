---
feature: drop-transcribe
key: labs.drop_transcribe
title: Transcribe dropped audio
for: []
ask: Drop an audio or video file on the window to transcribe it?
group: Models
os: every OS
vibehex: false
---

# Transcribe dropped audio

**What it does.** Drop an audio or video file on the VibeHex window and your dictation model transcribes it on this computer into a text file beside it. Nothing is pasted, cleaned up or kept in History.

**Turn it on when.** You want recordings as plain text.

**Leave it off when.** You want the text cleaned up or kept in the app.

**Needs.** A speech model. VibeHex keeps this lab out of stable builds for now, because Labs › Files already takes dropped files.

**Where.** Labs › Transcribe dropped audio (`labs.drop_transcribe`).

**Asked as.** "Turn an MP3 into text"; «Как расшифровать аудиофайл».

<!-- sources: src/labs/card.rs:109,379-381; src/labs/description.rs:191-193; src/labs/feature.rs:225; src/labs/vibehex.rs:103-127; src/labs/gates.rs:713-719; src/control/settings/registry.rs:830-835; src/rune_ui/drop_transcribe.rs:1-9,356,590,627-650; src/transcription/file_transcript.rs:1-15; docs/guide/labs/files.md:1-10 -->
