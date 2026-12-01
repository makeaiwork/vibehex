---
feature: annotate-agent-install
key: labs.annotate_agent_install
title: Install agent skill from Annotate
for: []
ask: Install the Annotate skill into your coding agents from VibeHex?
group: Annotate
os: every OS
vibehex: false
---

# Install agent skill from Annotate

**What it does.** Adds an Agents section to the Annotate pane: for Claude Code, Codex, OpenCode and Pi, Install writes the hex-annotate skill that lets them understand captures.

**Turn it on when.** You send captures to one of those agents.

**Leave it off when.** You don't use coding agents. Off, VibeHex never looks in their folders.

**Needs.** One of those agents. The skill's commands need Labs › Agent tools for captures.

**Good to know.** Install touches no other file.

**Where.** Labs › Install agent skill from Annotate (`labs.annotate_agent_install`). Related: Annotate › Agents.

**Asked as.** "Install the hex-annotate skill"; «Установить навык Annotate в Codex».

<!-- sources: src/labs/card.rs:114,394-396; src/labs/description.rs:252-254; src/labs/feature.rs:230; src/control/settings/registry.rs:712-716; src/rune_ui/scrawl.rs:743-781,839-843,936; docs/features/capture.md:426-475 -->
