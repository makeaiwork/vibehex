---
name: hex-personal-commands
description: Configure VibeHex personal deterministic transcript transformations in `~/.config/hex/hex.config.ts`. Use when the user wants to add or change custom text transformations for the VibeHex voice app.
license: MIT
---

# VibeHex Personal Transformations

VibeHex runs `~/.config/hex/hex.config.ts` itself, in an embedded JavaScript
engine. There is no package to install and no build step.

1. Check for `~/.config/hex/hex.config.ts` (or `hex.config.js`). If it is
   missing, run `hex commands init`; VibeHex.app holds the command at
   `Contents/MacOS/hex` when it is not on PATH.
2. Read `~/.config/hex/AGENTS.md` for the current API and limits, and
   `hex.d.ts` for exact types. VibeHex owns both and rewrites them; do not edit
   them.
3. Edit only the config and files it imports. Scripts are plain TypeScript or
   JavaScript: they can import `@hex/commands` and files in the folder, not
   npm packages, Effect, or Node APIs, and they have no filesystem, network,
   or timer access. Enums, namespaces, and constructor parameter properties are
   rejected.
4. Use `defineHexConfig` from `@hex/commands` and declare pure `transformations`
   entries (`{ id, name, description?, transform(text, context) }`).
5. A transformation runs only when a mode's `transformations` list names its id.
   They run after mode corrections and optional AI rewriting, not for meetings.
6. Run `hex commands check` (macOS) after editing. It loads the config as VibeHex
   does and prints what it registers or the error with file, line, and column.
   Optionally type-check with `npx -y -p typescript tsc` in `~/.config/hex`. A
   running VibeHex reloads the config on save.

Completion criterion: the requested behavior is represented in the config,
`hex commands check` succeeds (or, without the CLI, the reload succeeded in
VibeHex), and any verification gap is reported.
