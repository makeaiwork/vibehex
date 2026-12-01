---
feature: confirm-long-cancels
key: labs.confirm_long_cancels
title: Confirm long cancels
for: [dictation]
ask: Ask for a second press before cancelling a long dictation?
now: One press of the cancel shortcut throws a dictation away, however long you have been talking.
with: After 10 seconds of recording, cancelling takes a second press within 3 seconds, so one slip keeps your words.
group: Dictation
os: every OS
vibehex: false
---

# Confirm long cancels

**What it does.** Once a dictation has recorded for 10 seconds, the first cancel press (Escape by default) keeps recording and shows "Press again to discard this dictation". A second press within 3 seconds discards it.

**Turn it on when.** You dictate long passages or press Escape out of habit.

**Leave it off when.** You cancel long dictations on purpose and want one press.

**Needs.** Nothing else. Every OS.

**Where.** Labs › Confirm long cancels (`labs.confirm_long_cancels`).

**Asked as.** "I hit Escape and lost a long dictation"; «Случайно отменил длинную диктовку».

<!-- sources: src/labs/card.rs:127,367-369; src/labs/description.rs:231-233; src/labs/feature.rs:245; src/control/settings/registry.rs:904-908; src/labs/gates.rs:559-564; src/dictation/cancel_confirm.rs:16-22,70; src/suppression/hotkey.rs:147-150,775; src/linux/input.rs:645,780; src/windows/input.rs:996; docs/features/dictation.md:1-13 -->
