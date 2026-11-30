---
feature: prompt-rewrite
key: labs.prompt_rewrite
title: Rewrite as a prompt
for: []
ask: Turn dictations in chosen modes into prompts for coding agents?
group: Output
os: macOS
vibehex: false
---

# Rewrite as a prompt

**What it does.** In the modes you choose, Apple Intelligence on this Mac restructures what you said into a short prompt for a coding agent: the goal, then Constraints, Done when and Open questions.

**Turn it on when.** You talk tasks through for a coding agent.

**Leave it off when.** You want your words as said.

**Needs.** macOS with Apple Intelligence on, and Labs › Modes editor. It replaces the mode's AI cleanup engine, so VibeHex keeps this lab out of stable builds until it runs on VibeHex's cleanup engines.

**Where.** Labs › Rewrite as a prompt (`labs.prompt_rewrite`). Per mode: Modes › Processing › Rewrite as a prompt. Related: Labs › Modes editor (`labs.modes_editor`).

**Asked as.** "Turn my dictation into a prompt"; «Превращать диктовку в промпт».

<!-- sources: src/labs/card.rs:44,212-214; src/labs/description.rs:66-68; src/labs/feature.rs:171; src/labs/vibehex.rs:100-126; src/labs/gates.rs:238-244; src/control/settings/registry.rs:494-498; src/dictation/prompt_rewrite.rs:1-60; src/rune_ui/modes/prompt_rewrite.rs:20-40; src/rune_ui/modes.rs:1278-1326; docs/features/dictation.md:778-811; upstream 43f6c1854 -->
