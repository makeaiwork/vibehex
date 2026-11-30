---
feature: paste-last-picker
key: labs.paste_last_picker
title: Paste Last picker
for: []
ask: Hold Paste Last to pick an older dictation or annotation?
group: History
os: macOS
vibehex: false
---

# Paste Last picker

**What it does.** A tap on Paste last dictation (Option-Shift-V) still pastes the newest item; holding it opens a picker of recent dictations and annotations. Return pastes the selected one, Copy copies it.

**Turn it on when.** You often need an earlier dictation again.

**Leave it off when.** The newest dictation is all you need.

**Needs.** macOS, and a developer build: stable VibeHex builds don't list this lab.

**Where.** Labs › Paste Last picker (`labs.paste_last_picker`). Related: General › Advanced › Output › Paste last dictation (`paste_last_hotkey`).

**Asked as.** "Paste an older dictation"; «Вставить более раннюю диктовку».

<!-- sources: src/labs/card.rs:110,382-384; src/labs/description.rs:194-196; src/labs/feature.rs:226; src/labs/gates.rs:689-696; src/control/settings/registry.rs:837-841; src/paste/recent.rs:119-124; src/paste/browse.rs:182-186; src/paste/gesture.rs:11; docs/features/dictation.md:960-1003; docs/features/labs.md:48-60; docs/guide/topics/history.md:28 -->
