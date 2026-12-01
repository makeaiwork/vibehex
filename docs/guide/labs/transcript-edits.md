---
feature: transcript-edits
key: labs.transcript_edits
title: Delete transcript lines
for: [meetings]
ask: Delete chosen lines from a finished meeting's transcript?
now: A finished meeting's transcript keeps every line that was heard, with no way to remove one in VibeHex.
with: Select lines and delete them after a confirmation; summaries and copies use what's left, and the recorded audio stays untouched.
group: Meetings
os: every OS
vibehex: false
---

# Delete transcript lines

**What it does.** Removes lines from a saved meeting's transcript, such as small talk. In a finished meeting, choose Select lines, tick the turns, then Delete lines….

**Turn it on when.** Parts should go before you share a transcript.

**Leave it off when.** You never edit transcripts.

**Needs.** Meetings on, and a finished meeting that isn't transcribing or writing notes.

**Good to know.** The summary, suggested title and chapters go too; Regenerate summary writes a new one. Copies use what's left; the audio is never touched.

**Where.** Labs › Delete transcript lines (`labs.transcript_edits`).

**Asked as.** "Remove part of a meeting transcript"; «Удалить строки из расшифровки».

<!-- sources: src/labs/card.rs:80,319-321; src/labs/description.rs:182-184; src/labs/feature.rs:207; src/labs/gates.rs:479-483; src/control/settings/registry.rs:773-777; src/meeting/edit.rs:115; src/rune_ui/meetings/selection.rs:132-175; docs/features/meetings.md:165-176,1846-1890 -->
