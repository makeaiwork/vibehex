---
feature: learn-from-corrections
key: labs.learn_from_corrections
title: Learn from corrections
for: [dictation]
ask: Add names you fix after pasting to Vocabulary automatically?
now: A name you fix by hand after pasting is not remembered, so it can be misheard again.
with: Names you correct in a just-pasted field join Vocabulary; VibeHex watches only that field, for up to 5 minutes, and sends nothing.
group: Dictation
os: macOS
vibehex: false
---

# Learn from corrections

**What it does.** When you fix a misheard name right after the paste, VibeHex adds the corrected spelling to Vocabulary, so later dictations get it right.

**Turn it on when.** The model mishears names or terms and you fix them by hand.

**Leave it off when.** You'd rather keep Vocabulary by hand.

**Needs.** macOS and the Accessibility permission VibeHex already has.

**Good to know.** It watches only the pasted field, up to 5 minutes, learns only name-like words, and skips password fields. Nothing leaves the Mac.

**Where.** Labs › Learn from corrections (`labs.learn_from_corrections`).

**Asked as.** "Remember the spelling I fixed"; «Запоминать исправленные слова».

<!-- sources: src/labs/card.rs:28,170-172; src/labs/description.rs:31-33; src/labs/feature.rs:155; src/labs/gates.rs:93-95; src/control/settings/registry.rs:418-422; src/dictation/correction_watch.rs:1-40,110-135; docs/features/vocabulary.md:223-260; upstream 9da865e82 -->
