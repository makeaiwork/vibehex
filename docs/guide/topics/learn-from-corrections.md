---
topic: learn-from-corrections
title: Learn from corrections
keys: [learn_from_corrections]
os: macOS
---

# Learn from corrections

**What it does.** When you fix a misheard name right after the paste, VibeHex adds the corrected spelling to Vocabulary, so later dictations get it right.

**Good for.** The model mishears names or terms and you fix them by hand.

**Leave it off when.** You'd rather keep Vocabulary by hand.

**Needs.** macOS and the Accessibility permission VibeHex already has.

**Good to know.** It watches only the pasted field, up to 5 minutes, learns only name-like words, and skips password fields. Nothing leaves the Mac.

**Where.** General › Spelling › Learn from your fixes (`learn_from_corrections`), on from the start.

**Asked as.** "Remember the spelling I fixed"; «Запоминать исправленные слова».

<!-- sources: src/labs/card.rs:28,170-172; src/labs/description.rs:31-33; src/labs/feature.rs:155; src/labs/gates.rs:93-95; src/control/settings/registry.rs:418-422; src/dictation/correction_watch.rs:1-40,110-135; docs/features/vocabulary.md:223-260; upstream 9da865e82 -->
