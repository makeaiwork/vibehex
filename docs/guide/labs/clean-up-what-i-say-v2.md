---
feature: clean-up-what-i-say-v2
key: labs.cleanup_tagger_v2
title: Clean up what I say v2
for: []
ask: Test the next cleanup model on English dictations?
group: Output
os: every OS
vibehex: false
---

# Clean up what I say v2

**What it does.** A test version of Clean up what I say that runs in its place and also writes spoken numbers, times, units, emails, links and code as text. It never adds a word.

**Turn it on when.** You are testing the new cleanup model.

**Leave it off when.** You just want to dictate.

**Needs.** A developer build: released builds don't have it. The model must already sit in the cleanup-v2 folder in VibeHex's models folder. English only.

**Where.** Labs › Clean up what I say v2 (`labs.cleanup_tagger_v2`).

**Asked as.** "Try the new cleanup model"; «Писать числа цифрами».

<!-- sources: src/labs/card.rs:46,218-220; src/labs/description.rs:72-74; src/labs/feature.rs:173; src/labs/vibehex.rs:100-126; src/labs/gates.rs:254-260; src/control/settings/registry.rs:504-508; src/dictation/cleanup/mod.rs:26-28; docs/features/dictation.md:722-752; docs/upstream-sync.md:74 -->
