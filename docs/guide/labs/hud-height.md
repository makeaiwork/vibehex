---
feature: hud-height
key: labs.hud_height
title: HUD height
for: []
ask: Choose how high the dictation HUD sits above the Dock?
group: Dictation
os: macOS
vibehex: false
---

# HUD height

**What it does.** Sets the bottom HUD's gap above the Dock or screen edge (normally 24 points) anywhere from 0 to 400 points, with the card's Height slider or its Lower and Raise buttons.

**Turn it on when.** The HUD covers a chat's input box.

**Leave it off when.** The HUD sits at the top, or its usual place suits you.

**Needs.** macOS, with General › Advanced › Output › Dictation HUD set to Bottom.

**Where.** Labs › HUD height (`labs.hud_height`); Height (`labs.hud_bottom_gap`). Related: General › Advanced › Output › Dictation HUD (`indicator_position`).

**Asked as.** "The HUD covers my chat box"; «Поднять индикатор над Dock».

<!-- sources: src/labs/card.rs:121,415-417; src/labs/description.rs:273-275; src/labs/feature.rs:237; src/labs/gates.rs:374-392; src/control/settings/registry.rs:664-677; src/rune_ui/labs/hud_height.rs:1-88; src/rune_hud/macos.rs:415-447; src/rune_ui/general.rs:918-940; docs/features/dictation.md:3462-3477 -->
