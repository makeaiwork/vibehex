---
feature: annotate-arrow-suggestions
key: labs.annotate_arrow_suggestions
title: Arrow keys pick a session
for: []
ask: Pick a session for a capture with the arrow keys?
group: Annotate
os: macOS
vibehex: false
---

# Arrow keys pick a session

**What it does.** When a capture finishes and there are OpenCode sessions to offer, the capsule opens a list of up to five, likeliest first. Up and Down move, Return sends, Shift-Return also saves an auto-send rule, and Escape folds the list.

**Turn it on when.** You send captures to sessions often and prefer the keyboard.

**Leave it off when.** A list opening after each capture would get in your way.

**Needs.** macOS, Annotate, and a running OpenCode with sessions.

**Good to know.** Other keys still reach the app in front.

**Where.** Labs › Arrow keys pick a session (`labs.annotate_arrow_suggestions`).

**Asked as.** "Send a capture without the mouse"; «Выбирать сессию стрелками».

<!-- sources: src/labs/card.rs:118,403-405; src/labs/description.rs:264-266; src/labs/feature.rs:234; src/labs/gates.rs:151-157; src/control/settings/registry.rs:727-731; src/rune_ui/capture_capsule/mod.rs:677; src/rune_ui/capture_capsule/flow/keys.rs:24-40; docs/features/capture.md:710-721 -->
