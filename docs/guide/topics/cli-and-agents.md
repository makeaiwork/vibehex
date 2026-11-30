---
topic: cli-and-agents
title: The hex command, AI agents and the local API
keys: [labs.ai_cleanup_server, meetings.enabled]
os: every OS
---

# The hex command, AI agents and the local API

VibeHex comes with a terminal command, `hex`, for people comfortable with a terminal and for AI agents such as Claude Code or Codex. On a Mac, if `hex` is not found, use `/Applications/VibeHex.app/Contents/MacOS/hex`.

## Control the running app

Most commands talk to the VibeHex that is running. If it is not, they stop with exit code 3 and never launch it (`hex start` does that). Add `--json` for machine-readable output. Other exit codes: 0 done (or nothing to change), 1 refused or failed, 2 wrong usage, 4 no speech heard (`hex dictation stop --print` and `hex transcribe`).

```sh
hex status
hex settings set sound_effects off
hex labs on ai-cleanup-server
hex vocabulary add Kubernetes --sounds-like kuber,cuber
hex meetings show latest
hex mcp
```

- `hex status`: what the running app is doing: recording, meeting, current model, permissions, version.
- `hex settings list`, `hex settings get <key or prefix>`, `hex settings set <key> <value>`: every saved setting, changed as the window would change it. Booleans take `on` or `off`, and `none` clears an optional one. `hex settings apply <file>` sets several at once from a JSON file (or `-` for standard input), all or none, and also works while VibeHex is closed.
- `hex labs` lists Labs features; `hex labs on <name>` and `hex labs off <name>` switch one, with VibeHex running or not. The names are in each Labs article. A name this system or build does not have is refused. A feature that left Labs, such as `meetings`, only answers where it went: turn Meetings on in its pane or with `hex settings set meetings.enabled on`.
- `hex vocabulary` manages the shared Vocabulary: `hex vocabulary list`, `hex vocabulary add <term> [--sounds-like a,b]` (a term already listed only gains the spellings) and `hex vocabulary remove <term>`. It needs the app running.
- `hex history` reads kept dictations (filters `--since 3d`, `--app`, `--grep`, `--search`), and `hex history clear --yes` deletes them all.
- `hex meetings list`, `show`, `chapters`, `search` read recorded meetings and work even with the app closed. `hex meetings record`, `stop` and `copy-last` need the app running.
- `hex dictation start`, `stop`, `toggle`, `cancel` do what the shortcut does. `stop --print` prints the transcript instead of pasting it. On a Mac, `start --print` lets a script or agent ask you something by voice: it waits until the recording ends, however you end it, and gets the transcript back instead of a paste (History keeps it as Printed). It is refused while anything else records and waits at most 31 minutes.
- `hex transcribe <file>` prints the transcript of an audio or video file (WAV, MP3, M4A, MP4, MOV, FLAC, Ogg, WebM, AIFF, CAF) with your dictation model, or `--model` and `--language`. Long files go in 30-second pieces. With VibeHex closed it starts its own helper; a model not yet downloaded is offered for download. Nothing is pasted, cleaned up or saved to History.
- `hex model list`, `use`, `install` switch and download speech models; `hex logs` shows recent log lines. `hex completions <shell>` (bash, zsh, fish, elvish, PowerShell) prints a Tab-completion script, with VibeHex running or not, for example `hex completions zsh > ~/.zfunc/_hex`; print it again after an update.

## Let an AI agent read your meetings

`hex mcp` is a read-only MCP server over standard input and output. Add it to an agent's MCP settings as a local command `hex` with the argument `mcp`. The agent can then list meetings, search transcripts, read a transcript or part of one, and read stored notes and chapters. It works whether or not Meetings is switched on, changes nothing, makes no network requests, and runs no model. Transcripts leave your computer only through the agent you connect. `--meetings-dir <folder>` reads a copied meetings folder, for example one synced from another computer.

## The local API

While running, VibeHex listens on `127.0.0.1` only (your own computer), protected by a secret token kept in a private file, `local-api.json`, in its data folder. The `hex` command uses it, as can your own scripts. Keep the token private. Web pages in a browser cannot call it: it allows no cross-origin requests.

**Asked as.** "Can I control VibeHex from the terminal?"; "How do I connect Claude Code to my meetings?"; "Is there an API?"; "Transcribe an MP3 from the command line"; «Как управлять VibeHex из терминала»; «Как дать агенту доступ к записям встреч»; «Как расшифровать аудиофайл из терминала»; «Команда hex не найдена»; "Tab completion for hex"; «Получить надиктованный текст в терминале»; "CORS error from the local API".

<!-- sources: src/labs/cli.rs:56-63, 140-144, 205-240 (graduated and removed labs); src/control/cli.rs:212-218; src/control/cli/completions.rs:1-30; src/control.rs:438-451, 540-550; docs/cli.md:35-40, 116-130, 205-222; src/local_api/ (no CORS since ade1ba584); upstream docs/cli.md:37-42, 86, 171-223; upstream docs/features/labs.md:2943-2947 (transcribe graduated); docs/cli.md:1-140,205-230; src/control/cli.rs:13-262,377-402,1005-1110,1338-1360; src/control/transcript_cli.rs:15-165; src/labs/cli.rs:1-130; src/labs.rs:460-470,569,648,895; src/control/settings.rs:679-697; docs/features/control-cli.md:60-90; docs/features/meetings.md:1344-1395,1750-1760; src/meeting/mcp.rs:1-30; src/local_api.rs:230,321; src/app_paths.rs:170; docs/vibehex-releases.md:3 -->
