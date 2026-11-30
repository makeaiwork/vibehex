---
feature: annotate-repeat-send
key: labs.annotate_repeat_send
title: Repeat the last send
for: []
ask: Send new captures to the session you just picked by hand?
group: Annotate
os: every OS
vibehex: false
---

# Repeat the last send

**What it does.** After you pick an OpenCode session by hand, the next capture of the same website, terminal folder or app within five minutes is sent there after an Undo countdown. Each send keeps the run going five more minutes.

**Turn it on when.** You send a series of captures to one session.

**Leave it off when.** You want to check every capture before it goes.

**Needs.** Annotate and a running OpenCode with sessions.

**Good to know.** Undo takes the capture back and ends the run. A saved auto-send rule decides first.

**Where.** Labs › Repeat the last send (`labs.annotate_repeat_send`).

**Asked as.** "Keep sending captures to the same session"; «Отправлять записи в ту же сессию».

<!-- sources: src/labs/card.rs:117,406-408; src/labs/description.rs:261-263; src/labs/feature.rs:233; src/labs/gates.rs:143-149; src/control/settings/registry.rs:722-726; src/capture_host/routing/last_pick.rs:1-30,62-118; src/capture_host/routing/rule_match.rs:21-29; docs/features/capture.md:734-746 -->
