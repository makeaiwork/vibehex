---
feature: clean-up-what-i-say
key: labs.cleanup_tagger
title: Clean up what I say
for: []
ask: Remove ums, repeats and spoken corrections from English dictations?
group: Output
os: macOS
vibehex: false
---

# Clean up what I say

**What it does.** A small model on this Mac removes ums, repeats, false starts and spoken corrections from English dictations. It never adds or rewords a word.

**Turn it on when.** You want that without a cloud model.

**Leave it off when.** You dictate in other languages, or AI cleanup already tidies your text.

**Needs.** macOS and English as the dictation language. A 26 MB model downloads once from GitHub. It cleans up beside AI cleanup, so VibeHex keeps this lab out of stable builds.

**Where.** Labs › Clean up what I say (`labs.cleanup_tagger`).

**Asked as.** "Remove ums from my dictation"; «Убирать э-э из диктовки».

<!-- sources: src/labs/card.rs:45,215-217; src/labs/description.rs:69-71; src/labs/feature.rs:172; src/labs/vibehex.rs:100-126; src/labs/gates.rs:246-252; src/control/settings/registry.rs:499-503; src/dictation/cleanup/mod.rs:1-28; src/dictation/cleanup/model.rs:40-60; src/dictation/cleanup/stage.rs:93; src/dictation/cleanup/guard_tests.rs:102-104; docs/features/dictation.md:690-720; docs/downloads.md:61-62; docs/upstream-sync.md:74 -->
