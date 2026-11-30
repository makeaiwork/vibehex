---
feature: indicator-follows-mouse
key: labs.indicator_follows_mouse
title: Indicator follows mouse
for: []
ask: Show the dictation indicator next to your mouse pointer?
group: Dictation
os: macOS
vibehex: false
---

# Indicator follows mouse

**What it does.** While you dictate, the dictation indicator follows your mouse pointer instead of sitting at the top or bottom of the screen.

**Turn it on when.** You work on a large or second display.

**Leave it off when.** An indicator by the pointer would cover what you read.

**Needs.** macOS, with General › Advanced › Output › Dictation HUD set to Top or Bottom.

**Where.** Labs › Indicator follows mouse (`labs.indicator_follows_mouse`). Related: General › Advanced › Output › Dictation HUD (`indicator_position`).

**Asked as.** "Show the recording indicator near my cursor"; «Индикатор диктовки у курсора».

<!-- sources: src/labs/card.rs:122,418-420; src/labs/description.rs:276-278; src/labs/feature.rs:238; src/labs/gates.rs:394-400; src/control/settings/registry.rs:678-682; src/rune_hud/macos.rs:415-450; src/rune_hud/hud_placement.rs:345-400; src/rune_ui/general.rs:918-940; docs/features/dictation.md:3474-3477 -->
