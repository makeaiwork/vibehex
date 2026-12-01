---
feature: hold-through-keys
key: labs.hold_through_keys
title: Hold through other keys
for: []
ask: Keep a held dictation going when you press another key?
group: Shortcuts
os: [macOS, Windows]
vibehex: false
---

# Hold through other keys

**What it does.** With a modifier-only shortcut (such as Option), another key pressed while you hold it throws the dictation away. With this on, a key pressed a second or more into the hold goes to the app in front and recording goes on.

**Turn it on when.** You press arrow keys while talking.

**Leave it off when.** Your shortcut has a letter or number key; nothing changes for it.

**Needs.** macOS or Windows, and a modifier-only shortcut you hold.

**Where.** Labs › Hold through other keys (`labs.hold_through_keys`).

**Asked as.** "My dictation is cancelled when I press another key"; «Диктовка сбрасывается от другой клавиши».

<!-- sources: src/labs/card.rs:107,370-375; src/labs/description.rs:234-239; src/labs/feature.rs:223; src/control/settings/registry.rs:565-570; src/labs/gates.rs:290-299; docs/features/dictation.md:363-364,1380-1386,1412-1426 -->
