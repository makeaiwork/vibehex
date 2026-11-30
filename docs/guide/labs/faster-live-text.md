---
feature: faster-live-text
key: labs.faster_live_text
title: Faster live text
for: []
ask: Make live words appear sooner, for a little more graphics work?
group: Dictation
os: every OS
vibehex: false
---

# Faster live text

**What it does.** The speech model waits to hear what comes next before writing a word. This halves the wait (about 1.1 seconds instead of 2.1 on Parakeet's English model), so live words and the paste come sooner.

**Turn it on when.** The delay of Live text bothers you.

**Leave it off when.** Your computer runs hot or on battery: the model does about 1.6 times the work. The default wait is the most accurate.

**Needs.** A streaming Parakeet model on the graphics chip; other models ignore it.

**Where.** Labs › Faster live text (`labs.faster_live_text`). Related: Labs › Live text (`labs.live_text`).

**Asked as.** "Live text lags behind my voice"; «Живой текст отстаёт от речи».

<!-- sources: src/labs/card.rs:23,156-158; src/labs/description.rs:17-19; src/labs/feature.rs:149; src/labs/gates.rs:12-16; src/control/settings/registry.rs:366-370; src/transcription/stream_tuning.rs:1-30,130-160; docs/features/dictation.md:2134-2150,2262-2282; upstream 68127fde7 -->
