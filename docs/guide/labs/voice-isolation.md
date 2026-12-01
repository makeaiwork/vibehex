---
feature: voice-isolation
key: labs.voice_isolation
title: Voice isolation
for: []
ask: Cut background noise from dictation with Apple's Voice Isolation?
group: Dictation
os: macOS
vibehex: false
---

# Voice isolation

**What it does.** Opens the dictation microphone through Apple's voice processing, so Control Center's Mic Mode can offer Voice Isolation for VibeHex and cut background noise.

**Turn it on when.** You dictate in noisy places.

**Leave it off when.** Music or video plays while you talk: macOS lowers other sound a little while you speak.

**Needs.** macOS. Nothing to download.

**Good to know.** Only dictation uses it, not meetings or Annotate. If voice processing won't start on your microphone, VibeHex uses normal capture.

**Where.** Labs › Voice isolation (`labs.voice_isolation`).

**Asked as.** "Background noise ends up in my dictation"; «Убрать фоновый шум при диктовке».

<!-- sources: src/labs/card.rs:123,421-423; src/labs/description.rs:279-281; src/labs/feature.rs:239; src/control/settings/registry.rs:688-692; src/labs/gates.rs:403-409; src/rune_ui/labs.rs:1012-1016; src/voice_processing.swift:160-173 (minimum advanced ducking); src/dictation/audio.rs:1338; src/audio/recovering.rs:280; docs/features/dictation.md:1271-1302 -->
