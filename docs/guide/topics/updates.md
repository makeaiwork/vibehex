---
topic: updates
title: Updates, What's new, About, and feedback
keys: [updates.channel]
os: every OS
---

# Updates, What's new, About, and feedback

VibeHex updates itself, so you do not download new versions by hand. This page
covers how an update arrives, how to see your version, and how to reach the
developer.

## How an update arrives

VibeHex looks for a new version ten seconds after it starts and then every
hour. The news comes from the fork's releases on GitHub
(github.com/makeaiwork/vibehex). To check right now, open About (the last item after
Labs) and press "Check for updates"; beside it VibeHex then says "VibeHex is
up to date" or "Couldn't check for updates". Check for Updates in the menu
bar opens About to say the same.

When there is a newer version, VibeHex downloads it in the background and
checks that the file is intact and properly signed. A window then says "VibeHex
<version> is ready". It lists what changed in that release and in every one
you skipped since yours, and offers **Restart to update** or **Not now**. Not
now closes it; the sidebar keeps a Restart to update button above Assistant
(About has it too), with the release's first few changes and a Release notes link
that opens its page on GitHub. If you do nothing, a
Mac installs the update when you quit.

## When VibeHex cannot update itself

About says why, under the version:

- "Download update" (in the sidebar too): VibeHex sits where it cannot
  replace itself, so the button opens a download page instead. On a Mac that is a folder you cannot write
  to or an app opened straight from a download; on Linux, a plain downloaded
  file; on Windows, a copy the installer did not install, one placed outside your
  user folder, or one whose install record is from another installer. On
  Windows a line under the sidebar's button says which reason applies.
- "Updated by your package manager": your package manager, on Linux, does it,
  and About shows its command once a newer version exists.
- "Managed by your organization": an administrator turned updates off.
- A build made from source or locally does not check: About says it is a
  local build with updates off, or "Updated from your source checkout".

## Update channel

In General › Advanced › Application › Update channel you can choose Stable or
Dev, whenever VibeHex checks for updates. Dev is for newer builds and checks
more often (every ten minutes, and when you open the window). Choosing
another channel asks you to confirm with a "Switch to" button in the sidebar and About,
such as "Switch to Stable" followed by the version. If unsure, stay on Stable.

## Release notes

Each release's notes are on its page at github.com/makeaiwork/vibehex/releases.
Release notes under Restart to update opens the page for the staged release.
About always has a **Release notes** link under the version and Check for
updates: it opens the page of the version you run, with no update needed. A
build made from source, a test build, or a -dev version shows no link.

## What's new

**What's new**, the last item at the bottom of the sidebar, under Assistant,
shows what each VibeHex release brought, newest first: its version and date,
a few highlights in plain words, each with **Open** that takes you to its
place, and under **New in Labs** the Labs features it added, each with a
**Labs** button that opens its card. The highlights are in Russian when the
window is in Russian and in English in the other languages; the Labs rows
follow the window's language. After an update the item carries a dot until
you open the page; the releases you have not seen yet are marked **New**
until VibeHex quits. A first install has no dot: nothing was new to it.
The newest release and the new ones are open; older ones show their heading
only, and clicking a heading opens or folds that release.

At the top, **Ask Assistant what fits me** opens Assistant on the list of new
Labs features that suit how you use VibeHex (the same list as **What's new
for me?**, with no model needed).

You can also ask Assistant "What's new?": it knows every VibeHex release,
tells what changed since the version you had before, and offers what suits
your settings, each as a card you decide on. For two weeks after an update,
a new Assistant conversation starts with "Updated to <version>" to ask it.

## Version and About

About, the last item after Labs, shows "Version" and its number with Check
for updates under it, says VibeHex is a fork of Hex, and has Star on GitHub
for the source code: if VibeHex is useful to you, a star helps others find it.

## Send feedback

Labs has a Send feedback button, and About has "Email the developer". Both open
a new message to the developer with the version in its subject, so your mail
says which build you use. About also has the developer's Telegram, @DenisKey.

**Asked as.** "How do I update VibeHex?"; "Which version do I have?"; "Where
is What's new?"; «Где посмотреть, что нового?»; «Что за точка у „Что нового“?»; «Как
обновить приложение?»; «Что нового в последнем релизе?»; «Куда написать разработчику?»; "Where are the release notes?"; «Что нового в этой версии»; «Как проверить
обновления?».

<!-- sources: src/rune_ui/sidebar_update.rs:80-130 (first three changes, Release notes link); src/rune_ui/about/update.rs:170-215; src/rune_ui/about/update.rs:187-226 (Release notes in About, release builds only); src/updater/notes.rs:116-119; src/labs/cli.rs:225-228 (release-notes-link graduated); src/updater.rs:1-60,62-135,240-300,640-725; src/updater/macos.rs:1-12; src/updater/windows.rs:50-92; src/updater/notes.rs:1-30,106-113; src/rune_ui/about/update.rs:1-215; src/rune_ui/sidebar.rs:540-560; src/rune_ui/sidebar_update.rs:1-160; src/rune_ui/update_sheet.rs:1-30,120-200; src/rune_ui/general.rs:1111-1145; src/rune_ui/about.rs:40-125; docs/vibehex-releases.md:12-30; src/assistant/releases/mod.rs; src/rune_ui/assistant/whats_new.rs; src/rune_ui/whats_new_releases.rs (page, dot, Open, Ask Assistant what fits me); src/rune_ui/sidebar.rs (What's new under Assistant) -->
