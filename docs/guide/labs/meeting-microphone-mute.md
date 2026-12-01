---
feature: meeting-microphone-mute
key: labs.meeting_microphone_mute
title: Mute the microphone while recording
for: [meetings]
ask: Add a button that leaves your voice out of a meeting recording?
now: A meeting recording keeps your microphone in from start to stop, along with the call.
with: A Mute microphone button leaves your voice out of VibeHex's recording, while the call itself still hears you.
group: Meetings
os: macOS
vibehex: false
---

# Mute the microphone while recording

**What it does.** Adds Mute microphone while a meeting records: VibeHex keeps recording the call's audio but records silence from your microphone, so no "You" lines appear, until you choose Unmute microphone.

**Turn it on when.** You record calls and sometimes want your own voice left out.

**Leave it off when.** You always want both sides recorded.

**Needs.** macOS and Meetings turned on.

**Good to know.** It mutes only VibeHex's recording, not you in the call.

**Where.** Labs › Mute the microphone while recording (`labs.meeting_microphone_mute`).

**Asked as.** "Record the call without my voice"; «Выключить микрофон в записи созвона».

<!-- sources: src/labs/card.rs:126,433-435; src/labs/description.rs:291-293; src/labs/feature.rs:242; src/control/settings/registry.rs:778-782,1218; src/labs/gates.rs:44-52; src/rune_ui/labs.rs:762-764; src/rune_ui/meetings.rs:576-581; src/macos_rune/status_item.rs:1045-1052; src/rune_ui/meeting_capsules/panel.rs:34; docs/features/meetings.md:1354-1355,1415-1418,1759-1793 -->
