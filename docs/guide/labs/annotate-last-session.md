---
feature: annotate-last-session
key: labs.annotate_last_session
title: Suggest the last session
for: []
ask: Suggest the session your last capture of the same place went to?
group: Annotate
os: every OS
vibehex: false
---

# Suggest the last session

**What it does.** When you pick an OpenCode session for a capture by hand, VibeHex remembers it for that website, terminal folder or app, and puts it first in suggestions for the next capture of the same one within a day, if it is still open.

**Turn it on when.** One project's captures go to one session.

**Leave it off when.** Nothing to lose: it only reorders suggestions.

**Needs.** Annotate and a running OpenCode with sessions.

**Good to know.** Nothing is sent on its own; a saved auto-send rule decides first. Picks stay on this computer.

**Where.** Labs › Suggest the last session (`labs.annotate_last_session`).

**Asked as.** "Suggest the same OpenCode session again"; «Предлагать последнюю сессию».

<!-- sources: src/labs/card.rs:116,400-402; src/labs/description.rs:258-260; src/labs/feature.rs:232; src/labs/gates.rs:135-141; src/control/settings/registry.rs:717-721; src/capture_host/routing/last_pick.rs:1-66,119-133; docs/features/capture.md:14,279-281,722-733 -->
