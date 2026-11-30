---
feature: clipboard-phrase
key: labs.clipboard_phrase
title: Clipboard phrase
for: [dictation, code]
ask: Say "my clipboard" while dictating to insert what you copied?
now: Copied text goes into a dictation only when you paste it in yourself.
with: Saying "my clipboard" puts your copied text there in quotes, added after AI cleanup, so cleanup never sees it.
group: Output
os: every OS
vibehex: false
---

# Clipboard phrase

**What it does.** Say the phrase ("my clipboard" by default) in a dictation, and VibeHex puts the copied text there in double quotes: "This fails with my clipboard" pastes the copied error.

**Turn it on when.** You dictate around a copied error, link or code.

**Leave it off when.** You say "my clipboard" as ordinary words.

**Needs.** Nothing else. The card's Phrase field changes it: at least two words and six letters.

**Good to know.** The copied text goes in after AI cleanup and transformations, so they never see it. With no text copied, the words stay as spoken.

**Where.** Labs › Clipboard phrase (`labs.clipboard_phrase`); Phrase (`labs.clipboard_phrase_text`).

**Asked as.** "Paste the clipboard by voice"; «Вставить буфер обмена голосом».

<!-- sources: src/labs/card.rs:125,430-432; src/labs/description.rs:288-290; src/labs/feature.rs:241; src/labs/gates.rs:603-618; src/control/settings/registry.rs:929-940; src/dictation/clipboard_phrase.rs:1-100; src/dictation/voice_prompt.rs:101-115,152-164; src/dictation/modes/output.rs:80-82,158-176,319-366; src/rune_ui/labs/clipboard_phrase.rs -->
