---
topic: speaker-names
title: Speaker names
keys: [meetings.speaker_names]
os: macOS
---

# Speaker names

**What it does.** A transcript calls everyone else Them. While VibeHex records a huddle in Slack's desktop app, this reads whose tile Slack marks as speaking and puts that name on their lines; unclear speech stays Them.

**Good for.** You record Slack huddles with several people.

**Leave it off when.** Your calls are in other apps or a browser.

**Needs.** macOS, Meetings turned on, and the Accessibility permission. A speaker model of about 27 MB downloads at the first huddle.

**Good to know.** Voiceprints stay in memory for that meeting, never on disk.

**Where.** Meetings › Settings › Speaker names (`meetings.speaker_names`), on from the start.

**Asked as.** "Who said what in my Slack huddle?"; «Имена участников в расшифровке».

<!-- sources: src/labs/card.rs:131,445-447; src/labs/description.rs:303-305; src/labs/feature.rs:247; src/control/settings/registry.rs:783-787,1219; src/labs/gates.rs:54-62; src/rune_ui/labs.rs:765-766; src/meeting/speakers/watch.rs:60-100; src/meeting/speakers/naming.rs:240-260; src/meeting/speakers/model.rs:1-24 (28,281,165 bytes); src/meeting/speakers/voiceprints.rs:1-13; docs/features/meetings.md:3195-3320 -->
