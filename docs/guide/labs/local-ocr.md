---
feature: local-ocr
key: labs.local_ocr
title: Read text from screen
for: []
group: Dictation
os: every OS
vibehex: false
---

# Read text from screen

**What it does.** Reads the text in the window you dictate into from a picture of it and gives it to the speech model as context, so words on screen come out right.

**Turn it on when.** You dictate into apps whose text VibeHex can't read otherwise, such as remote desktops.

**Leave it off when.** Use names on screen already works in your apps.

**Needs.** macOS asks for Screen Recording, and a small text-reading model downloads once. It helps only speech models that read a hint, such as Whisper and Qwen3-ASR.

**Good to know.** Everything happens on this computer: the picture and its text are never sent. The text read is kept with the dictation in History.

**Where.** Labs › Read text from screen (`labs.local_ocr`).

**Asked as.** "Use what is on my screen when the app gives no text"; «Читать текст с экрана при диктовке».

<!-- sources: src/labs/card.rs, src/labs/description.rs, src/labs/feature.rs (LocalOcr) -->
