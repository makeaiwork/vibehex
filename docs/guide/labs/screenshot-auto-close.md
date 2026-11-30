---
feature: screenshot-auto-close
key: labs.screenshot_auto_close
title: Auto-close screenshot cards
for: []
ask: Close screenshot cards in the corner by themselves after five seconds?
group: Annotate
os: macOS
vibehex: false
---

# Auto-close screenshot cards

**What it does.** The cards Labs › Screenshots leaves in the bottom-right corner close by themselves after five seconds without your pointer on them.

**Turn it on when.** Cards pile up in the corner.

**Leave it off when.** You drag, note or edit right after shooting.

**Needs.** macOS and Labs › Screenshots on.

**Good to know.** The file is already saved; Restore Last Capture in the menu bar brings a card back.

**Where.** Labs › Auto-close screenshot cards (`labs.screenshot_auto_close`). Related: Labs › Screenshots (`labs.screenshots`).

**Asked as.** "Screenshot previews stay in the corner"; «Карточки скриншотов не исчезают».

<!-- sources: src/labs/card.rs:132,448-450; src/labs/description.rs:306-308; src/labs/feature.rs:248; src/labs/gates.rs:456-462; src/control/settings/registry.rs:732-736; src/rune_ui/screenshot_thumbnail.rs:16,75,519-525; docs/features/capture.md:1599-1617 -->
