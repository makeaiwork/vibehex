---
feature: stop-phrase
key: labs.stop_phrase
title: Stop phrase
for: [dictation]
ask: Finish a hands-free dictation by saying a phrase like "stop dictation"?
now: A hands-free dictation records until you finish it from the keyboard.
with: Saying your stop phrase at the end finishes a hands-free dictation, and the phrase is never pasted.
group: Dictation
os: every OS
vibehex: false
---

# Stop phrase

**What it does.** Finishes a hands-free dictation by voice: when what you said ends with the stop phrase ("stop dictation" by default), the recording finishes as a second shortcut press would, and the phrase isn't pasted.

**Turn it on when.** You dictate hands-free with busy hands.

**Leave it off when.** You always hold the shortcut (a held dictation ignores it), or you dictate the phrase itself.

**Needs.** A model that streams live words on the graphics chip; Apple Speech never notices it.

**Good to know.** The card's Phrase field changes it: at least two words and six letters.

**Where.** Labs › Stop phrase (`labs.stop_phrase`); Phrase (`labs.stop_phrase_text`).

**Asked as.** "Stop dictating with a voice command"; «Остановить диктовку голосом».

<!-- sources: src/labs/card.rs:106,364-366; src/labs/description.rs:228-230; src/labs/feature.rs:222; src/control/settings/registry.rs:899-914; src/labs/gates.rs:565-583; src/dictation/stop_phrase.rs:1-80; src/recognition/stop_phrase.rs:1-60; src/dictation/audio.rs:1144-1163; src/dictation/voice_prompt.rs:101-131; src/rune_ui/labs/stop_phrase.rs; src/dictation/modes/output.rs:140-155; docs/features/dictation.md:1855-1859,2134-2157 -->
