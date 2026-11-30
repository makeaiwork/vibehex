---
feature: stop-any-call-recording
key: labs.stop_any_call_recording
title: Stop every call recording when the call ends
for: [meetings]
ask: Stop a call recording by itself once the call ends?
now: A call recording you accepted or started yourself keeps going after the call ends, until you press Stop.
with: When the call app leaves the microphone, VibeHex stops the recording 30 seconds later unless you click Keep recording.
group: Meetings
os: every OS
vibehex: false
---

# Stop every call recording when the call ends

**What it does.** Normally only Always record stops when a call ends. With this lab, recordings you accept or start yourself stop too: 3 seconds after the call app leaves the microphone, a notice gives 30 seconds, and Keep recording cancels.

**Turn it on when.** You forget to stop meeting recordings.

**Leave it off when.** Recordings should outlast the call.

**Needs.** Meetings turned on. Every OS.

**Good to know.** Browser calls aren't watched; calendar recordings only for Zoom, Teams or Slack.

**Where.** Labs › Stop every call recording when the call ends (`labs.stop_any_call_recording`). Related: Meetings › Settings › Calls › Stop when the call ends (`meetings.stop_when_call_ends`).

**Asked as.** "My meeting recording kept going after the call"; «Запись не останавливается после звонка».

<!-- sources: src/labs/card.rs:124,424-429; src/labs/description.rs:282-287; src/labs/feature.rs:240; src/control/settings/registry.rs:386-392,1009,1217; src/labs/gates.rs:37-42; src/rune_ui/labs.rs:758-761; src/desktop/i18n/vibehex/naming.rs:184 (notice text); docs/features/meetings.md:1-10,100-114,335-350,1615-1625,1705-1755 -->
