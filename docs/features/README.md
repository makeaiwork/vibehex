# VibeHex Feature Maps

What VibeHex adds to Hex or changes in it: what a person can do, how they reach
it, and what proves it works. Hex keeps no feature maps any more (they went in
December 2026), so an inherited feature is described by its code and tests, by
the articles in `docs/guide/` that Assistant answers from, and by the reference
documents in [docs/README.md](../README.md). [AGENTS.md](../../AGENTS.md) owns
workflow and implementation invariants; [docs/upstream-sync.md](../upstream-sync.md)
holds the owner's standing decisions.

VibeHex runs on macOS only: Apple silicon, macOS 15 or later.

| Map | Scope |
|---|---|
| [vibehex.md](vibehex.md) | The owner's lab choice, VibeHex's labs and the Hex labs it reworked or hides, the cloud speech model, the first run's model step, What VibeHex read in History, the Edit menu, updates, other changes to Hex |
| [assistant.md](assistant.md) | Assistant: guide answers, setting cards, guided setup, what's new, recordings, agent mode, privacy, quality loop |
| [files.md](files.md) | Files: dropped audio and video transcribed, cleaned up, and reworked with requests |
| [meetings.md](meetings.md) | VibeHex's part of Meetings: who writes the notes, the tabs, questions about a meeting, listening to the recording, Yandex Telemost |
| [vocabulary.md](vocabulary.md) | VibeHex's part of the vocabulary: the text view, what cleanup is told, the guard that checks its answer |
| [about.md](about.md) | About (version, update check, release notes), What's new, and where the app says VibeHex or keeps Hex |

## Getting VibeHex

- **Install:** the fork's own signed and notarized DMG from its GitHub releases
  ([docs/vibehex-releases.md](../vibehex-releases.md)). Hex's cask and its
  installers for other systems are Hex's.
- **First run:** the first page of a run with no model is the model step, and
  nothing downloads until Download is pressed
  ([vibehex.md](vibehex.md#the-first-runs-model-choice)).
- **Updates:** the fork's own channel manifests and notes, its own update
  folder, and the version, check and release notes in About
  ([vibehex.md](vibehex.md#updates), [about.md](about.md)). Uninstalling leaves
  settings, models, and kept data.

## Maintenance rules

- Update a map in the same change when behaviour, defaults, prerequisites, or
  recovery change.
- Do not narrate internal refactors, duplicate registry tables that live in
  code, or paste dated test logs here.
- Distinguish implemented behaviour, automated checks (test names and modules),
  and what a real device has shown.
