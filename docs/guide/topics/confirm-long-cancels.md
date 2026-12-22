---
topic: confirm-long-cancels
title: Confirm long cancels
keys: [cancel_hotkey]
os: every OS
---

# Confirm long cancels

**What it does.** Once a dictation has recorded for 10 seconds, the first cancel press (Escape by default) keeps recording and shows "Press again to discard this dictation". A second press within 3 seconds discards it.

**Needs.** Nothing else. Every OS.

**Where.** It has no switch: it is how the cancel shortcut works (`cancel_hotkey`).

**Asked as.** "I hit Escape and lost a long dictation"; «Случайно отменил длинную диктовку».

<!-- sources: src/labs/card.rs:127,367-369; src/labs/description.rs:231-233; src/labs/feature.rs:245; src/control/settings/registry.rs:904-908; src/labs/gates.rs:559-564; src/dictation/cancel_confirm.rs:16-22,70; src/suppression/hotkey.rs:147-150,775; src/linux/input.rs:645,780; src/windows/input.rs:996; docs/features/dictation.md:1-13 -->
