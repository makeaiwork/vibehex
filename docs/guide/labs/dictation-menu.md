---
feature: dictation-menu
key: labs.dictation_menu
title: Dictate from menu bar
for: []
ask: Add Start Dictation to VibeHex's menu bar menu?
group: Shortcuts
os: macOS
vibehex: false
---

# Dictate from menu bar

**What it does.** Adds Start Dictation to the menu bar menu for when the shortcut doesn't reach VibeHex, such as in a remote desktop. It records into the app in front, just as the shortcut does, and reads Stop Dictation while recording.

**Turn it on when.** Your shortcut fails in some apps, or you'd rather click.

**Leave it off when.** The shortcut always works for you.

**Needs.** macOS. Nothing else.

**Good to know.** Opening the menu doesn't bring VibeHex forward, so the text lands where you were.

**Where.** Labs › Dictate from menu bar (`labs.dictation_menu`).

**Asked as.** "The shortcut doesn't work in my remote desktop"; «Начать диктовку из строки меню».

<!-- sources: src/labs/card.rs:134,454-456; src/labs/description.rs:312-314; src/labs/feature.rs:250; src/control/settings/registry.rs:880-884; src/labs/gates.rs:503-508; src/rune_ui/labs.rs:853-856; src/macos_rune/status_item/dictate.rs:23; src/macos_rune/status_item.rs:1565-1569,1721-1722; src/macos_rune.rs:1016; docs/features/dictation.md:1185-1207 -->
