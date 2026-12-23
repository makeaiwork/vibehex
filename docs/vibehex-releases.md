# VibeHex releases

VibeHex is this fork's macOS app: `VibeHex.app`, bundle ID
`ai.makeaiwork.vibehex`, signed with Denis Kazantsev's Developer ID (team
`3M7AWY4D32`) and notarized. It is a separate app from Hex (`anomaly.hex`):
macOS asks for Microphone and Accessibility again, Launch at login is set
again, and a Clean up on your own server key in the Keychain asks once to be
read by the new app. Settings, History, vocabulary, and models are shared,
because both use the `hex` data folder. Only one of them runs at a time
(`scripts/install-app.sh` stops a running Hex first).

## How updates reach an installed VibeHex

```ts
VibeHex (stable build, not HEX_LOCAL_BUILD)       // src/updater.rs
├── 10 s after launch, then hourly, and Check for updates in About
├── GET https://github.com/makeaiwork/vibehex/releases/download/updates/stable.json
│     the release protocol's manifest (schema 1, app hex, artifact desktop)
├── version differs from the running one -> download macos-arm64 (the ZIP)
│     size and SHA-256 must match the manifest
├── unpack VibeHex.app beside the installed one, check its signature against
│     app/update-requirement.txt (identifier, team 3M7AWY4D32, notarized)
│     └── the folder is .VibeHex-update-<version> (src/updater/staging.rs), not
│         Hex's .Hex-update-*, so Hex and VibeHex side by side never delete each
│         other's waiting update; an older .Hex-update-* folder is removed only
│         when it holds VibeHex.app
├── GET …/updates/stable-notes.json: every release's changes, newest first
│     (src/updater/notes.rs), a line's Russian (`title_ru`) in a Russian window;
│     the update sheet lists the staged release and
│     every one skipped since the running build, and opens by itself once
│     per staged version, bringing the window up without focus if closed
└── Restart to update swaps the bundles; a refusal leaves the old app as it was
```

It is Hex's own updater (`src/updater/macos.rs`), not Sparkle. Versions are
never compared: whatever `stable.json` names, if it isn't the running build,
is the update. A local build (`HEX_LOCAL_BUILD=1`) never checks.

The repository was `makeaiwork/hex` until November 10, 2026. Builds from
before then still poll `github.com/makeaiwork/hex/...`, and GitHub redirects
that (and its release downloads) to `makeaiwork/vibehex`; the updater follows
redirects and only requires the download to stay on `github.com`. Never
create a repository named `hex` under `makeaiwork`: it would take the old
address and those installs would stop seeing updates.

On November 16, 2026 the repository name was lowercased from `VibeHex` to
`vibehex` (the app is still called VibeHex). GitHub ignores case in owner and
repository names, so builds that poll `github.com/makeaiwork/VibeHex/...`
keep working.

## Publishing a version

First the notes. `docs/releases/next.md` collects, in plain words, what the
work since the last release changed for a person who uses the app; write a
line there with each change people notice (see Release notes below). Then:

```sh
scripts/publish-vibehex.sh notes 3.3.0-vibe.7   # next.md becomes 3.3.0-vibe.7.md, dated today
git commit -m "Release notes for 3.3.0-vibe.7" && git push
. /Volumes/DropboxSSD/dev/hex-env.sh
HEX_NOTARY_PROFILE=DINGDONE_NOTARY scripts/publish-vibehex.sh prepare 3.3.0-vibe.7
scripts/publish-vibehex.sh upload 3.3.0-vibe.7
```

`notes` renames `next.md` to `<version>.md`, sets its version, date, and
title, and starts an empty `next.md`; it stages both and commits nothing.
`prepare` refuses a commit without `docs/releases/<version>.md`, builds and
validates `VibeHex.app`, notarizes and staples the app and the DMG
(`scripts/release-app.sh`), checks the update ZIP against the update
requirement, and leaves in `dist/` the DMG, the ZIP, the manifest, the
release notes (the notes file's lines), the cumulative notes
(`stable-notes.json`: this release's lines on top of the published file's
entries, or, the first time, entries rebuilt from the earlier releases'
notes), and the commit.
`upload` refuses files that no longer match that manifest, creates the GitHub
release `v<version>` with the DMG and ZIP, then replaces `stable-notes.json`
and `stable.json` on the `updates` release, notes first. Without a step name the script runs both. Each version is
`X.Y.Z-vibe.N` of the checked-out crate version; never publish one twice.
`X.Y.Z` follows Hex's version in `Cargo.toml`, and `N` keeps counting
across Hex's versions: after 3.3.0-vibe.7 comes 3.4.0-vibe.8.

When the window's look changed, `scripts/readme-media.sh` redraws the
README's pictures and clips from the fixture scenes (it needs ffmpeg); look
at each before committing it.

`scripts/build-app.sh` copies the binaries from `target/release`; with
`hex-env.sh`'s `CARGO_TARGET_DIR` elsewhere, link `target/release` to
`$CARGO_TARGET_DIR/release` for the build, as for `scripts/install-app.sh`.

## Release notes

`docs/releases/<X.Y.Z-vibe.N>.md` (and `next.md`) are VibeHex's own notes;
the others in that folder are Hex's. The app carries them: Assistant answers
"what's new" from the releases since the version an install ran before
(`assistant::releases`), and offers what fits the person's settings; the
What's new page in the sidebar shows each release's highlights and the Labs
features it brought ([about.md](features/about.md#whats-new)). Each file has
front matter and short lines:

```markdown
---
version: 3.3.0-vibe.7          # next for next.md
date: 2026-11-12               # unreleased for next.md
labs: [files, stop-shortcut]   # `hex labs` names it added or changed
keys: [meetings.notes.writer]  # other `hex settings` keys it added or changed
highlights:                    # 3 to 6 lines for What's new, English and Russian
  - en: Stop shortcut finishes a dictation with another key, Return by default
    ru: Сочетание для остановки завершает диктовку другой клавишей, по умолчанию Return
    open: labs.stop_shortcut   # optional: a `hex settings` key, or a place
  - en: An About pane, and feedback to the developer by email
    ru: Раздел «О программе» и отзыв разработчику по почте
    open: About                # as answers name it: About, Meetings › Settings
---

# VibeHex 3.3.0-vibe.7

- New in Labs: Stop shortcut (macOS). Finish a dictation with another key.
- Changed: …
- Fixed: …
```

The lines also come in Russian: `docs/releases/ru/<version>.md` (and
`ru/next.md`) holds the same lines in the same order, without front matter.
`prepare` publishes each beside its English one, and the update sheet of a
Russian window shows it; builds before 3.9.1-vibe.10 show the English. The
GitHub release stays in English. A release without that file shows English
lines, and a test holds the two files to the same number of lines.

Write for someone who uses the app: no commit hashes, PR numbers, or code
names; each line two lines at most; the file under 1.5k tokens; nothing a
person can't notice. Highlights are what is useful to a person, in plain
words, one short line each without a final period, a colon or a middle
dot; other interface languages show the English one. Name no feature a
stable build hides. Tests (`scripts/check assistant::releases`) hold the
front matter to real Labs features and keys, 3 to 6 highlights in both
languages with a place that is a key or a pane (the window's tests open
each one), and fail when a `v*-vibe.*` tag has no notes file. The empty
`next.md` that `notes` starts needs no highlights; write them with the
first change that goes in.

Not observed yet: a published update installed by a running VibeHex, and the
update sheet opening for one (its logic has tests; the `mac-update-sheet`
scene renders it).
