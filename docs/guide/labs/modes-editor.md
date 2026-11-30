---
feature: modes-editor
key: labs.modes_editor
title: Modes editor
for: []
ask: Edit each mode's apps, corrections and rewrite in a Modes pane?
group: Output
os: every OS
vibehex: false
---

# Modes editor

**What it does.** Brings back a Modes pane after Output, where you edit each mode's apps and websites, corrections, OpenCode rewrite and transformations. Output stays read-only.

**Turn it on when.** You want different corrections or a different rewrite in some apps.

**Leave it off when.** One setup for every app is enough.

**Needs.** A running OpenCode for the rewrite. It replaces your AI cleanup engine with OpenCode for some dictations, so VibeHex keeps this lab out of stable builds for now.

**Where.** Labs › Modes editor (`labs.modes_editor`). Related: the Output pane.

**Asked as.** "Where is the Modes pane?"; «Где редактировать режимы».

<!-- sources: src/labs/card.rs:108,376-378; src/labs/description.rs:240-242; src/labs/feature.rs:224; src/labs/vibehex.rs:103-127; src/control/settings/registry.rs:572-577; src/rune_ui.rs:404-415; src/rune_ui/modes.rs:1-5; git show 10d103ff8; docs/features/vibehex.md:74-80 -->
