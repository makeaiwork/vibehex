---
feature: annotate-agent-tools
key: labs.annotate_agent_tools
title: Agent tools for captures
for: []
ask: Let coding agents zoom into and inspect your Annotate captures?
group: Annotate
os: every OS
vibehex: false
---

# Agent tools for captures

**What it does.** Turns on four `hex annotate` commands a coding agent runs in a terminal to look closer at a capture: inspect (summary or marks), zoom (frames around a moment, phrase or mark), frames (stills from a time range) and skill (the guide to them).

**Turn it on when.** You send captures to Claude Code, Codex, OpenCode or Pi.

**Leave it off when.** You don't use coding agents with Annotate.

**Needs.** Annotate captures. VibeHex needn't be running, and nothing is sent anywhere.

**Where.** Labs › Agent tools for captures (`labs.annotate_agent_tools`).

**Asked as.** "Zoom into a capture from the terminal"; «Команды hex annotate для агента».

<!-- sources: src/labs/card.rs:113,391-393; src/labs/description.rs:249-251; src/labs/feature.rs:229; src/labs/gates.rs:699-711; src/control/settings/registry.rs:707-711; src/control/cli/annotate_read.rs:94-99; docs/features/capture.md:1292-1323 -->
