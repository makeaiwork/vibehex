---
feature: annotate-shortcut-pastes
key: labs.annotate_shortcut_pastes
title: Shortcut pastes a capture
for: []
ask: Paste a finished capture by pressing the Annotate shortcut again?
group: Annotate
os: macOS
vibehex: false
---

# Shortcut pastes a capture

**What it does.** When a finished capture's capsule offers Paste, pressing the Annotate shortcut again normally starts a new recording. With this on, that press pastes the capture into the app in front; the next press records.

**Turn it on when.** You mostly paste captures into a chat or document.

**Leave it off when.** You expect the second press to start recording at once.

**Needs.** macOS and Annotate. Nothing else.

**Good to know.** It works only while the capsule shows Paste and no list is open; a suggested session hides Paste.

**Where.** Labs › Shortcut pastes a capture (`labs.annotate_shortcut_pastes`).

**Asked as.** "Paste the capture with the same shortcut"; «Вставить запись экрана без мыши».

<!-- sources: src/labs/card.rs:115,397-399; src/labs/description.rs:255-257; src/labs/feature.rs:231; src/labs/gates.rs:127-133; src/control/settings/registry.rs:737-741; src/rune_ui/capture_capsule/mod.rs:675; src/rune_ui/capture_capsule/flow/keys.rs:10-50; docs/features/capture.md:689-708 -->
