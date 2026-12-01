---
feature: neutral-voice
key: labs.neutral_voice
title: Neutral voice
for: []
ask: Rewrite dictations in chosen modes into plain, neutral wording?
group: Output
os: macOS
vibehex: false
---

# Neutral voice

**What it does.** In the modes you choose, Apple Intelligence on this Mac rewrites each dictation into plain wording with the same meaning; numbers, code, links and quotes stay.

**Turn it on when.** Your text shouldn't sound like you.

**Leave it off when.** You want your own voice.

**Needs.** macOS with Apple Intelligence on, and Labs › Modes editor. It replaces the mode's AI cleanup engine, so VibeHex keeps this lab out of stable builds until it runs on VibeHex's cleanup engines.

**Where.** Labs › Neutral voice (`labs.neutral_voice`). Per mode: Modes › Processing › Neutral voice. Related: Labs › Modes editor (`labs.modes_editor`).

**Asked as.** "Make my writing not sound like me"; «Скрыть мой стиль письма».

<!-- sources: src/labs/card.rs:43,209-211; src/labs/description.rs:63-65; src/labs/feature.rs:170; src/labs/vibehex.rs:100-126; src/labs/gates.rs:232-236; src/control/settings/registry.rs:489-493; src/dictation/neutral_voice.rs:1-130; src/dictation/processor.rs:588-603; src/rune_ui/modes/neutral_voice.rs:1-45; src/rune_ui/modes.rs:1278-1326; src/rune_ui/sidebar.rs:166; docs/features/dictation.md:778-790; docs/upstream-sync.md:73 -->
