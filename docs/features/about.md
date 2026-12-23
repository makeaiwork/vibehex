# About and the VibeHex name (every OS)

VibeHex is this fork of Hex. The sidebar opens with its logo and name, and an
About item after Labs holds the version and the update check, says what the
fork is, asks for a star on GitHub, and says how to reach its developer. At
the sidebar's bottom, under Assistant, What's new shows what each VibeHex
release brought ([What's new](#whats-new)).

```ts
Sidebar                                         // rune_ui::brand, rune_ui::sidebar
├── Header   Hex's logo (packaging/linux/icons, 128 px, decoded once) and
│            "VibeHex", above the navigation; not a button
├── About    the last item, after Labs (Pane::About, nav-about); Hex's
│            What's new row after it is not listed (sidebar::LISTS_WHATS_NEW)
└── Bottom   an update to take, only while there is one: a card with
             "Update is ready" (Update available, Switch to …), "What's new
             in <version>" and one button (Restart, Download, Switch), or,
             while a meeting is recorded, why the restart waits
             (rune_ui::sidebar_update; folded, a button with its dot);
             then Assistant,
             then What's new (Pane::WhatsNew, nav-whats-new, always; its
             accent dot after an update). No version and no check here.
             What's new's icon sits as far above the bottom edge as the
             logo below the top (41 pt on macOS, `sidebar::LOGO_INSET`),
             folded or not; Linux ends with Quit VibeHex, whose row mirrors
             the brand row
About                                           // rune_ui::about
├── Card     the logo at 56 pt, VibeHex, "Version <version>" (a local or
│            test build adds its commit and a Local / Test badge), then
│            (about/update.rs):
│            ├── Check for updates (a small button) and, after a check the
│            │   person asked for, "Checking for updates…" (the button
│            │   disabled), "VibeHex is up to date" or "Couldn't check for
│            │   updates" beside it; the hourly check alone adds no words
│            ├── An update to take -> the sidebar's button with its dot
│            ├── No check to run -> one quiet line instead: Managed by your
│            │   organization, Downloading update, Local build, updates off,
│            │   Updated from your source checkout, Updated by your package
│            │   manager, or the package manager's command
│            └── Release notes (a release build; Hex's Release notes link
│                left Labs in Hex 3.5, so About always shows it)
├── Fork     "VibeHex is a fork of Hex, the open-source dictation app…",
│            "If VibeHex is useful to you, a star on GitHub helps others
│            find it.", then Source code github.com/makeaiwork/vibehex with
│            Star on GitHub (a star icon; it opens the repository, where
│            starring happens)
└── Footer   "Hi! I'm Denis, and I make VibeHex…", Email the developer (a new
             message to zelenpro@gmail.com, subject "VibeHex feedback
             (version <version>)"), Telegram — @DenisKey (t.me/DenisKey)
```

Each link opens in its app through `opencode_catalog::open_url`; a failure
shows as the window's error. Fixtures and tests open nothing. Check for
Updates in the macOS menu bar or app menu opens the window on About
(`Destination::About`), which then says how the check went (#1120). A staged
update's sheet, its notes and VibeHex's own update folder are in
[vibehex.md](vibehex.md#updates).

The app is called VibeHex wherever the user reads its name. One constant
holds it, `app_paths::PRODUCT_NAME` (`brand::NAME` in the window), for the
places that show the bare name; a sentence carries it in its own text:

```ts
VibeHex                                         // app_paths::PRODUCT_NAME
├── Window        its title, on every OS (rune_ui::spec); the onboarding tour's
│                 mock rows and certificate
├── macOS         app_paths::app_name: the app menu's title, Hide VibeHex and
│                 Quit VibeHex; the status item's name and its menu's Quit
│                 VibeHex. A test build (HEX_TEST_BUILD) stays "Hex Test", as
│                 its bundle is named
├── Windows, Linux tray (desktop/tray_menu.rs): its title, the tooltips
│                 (VibeHex Dictation, …: recording, …), Show VibeHex,
│                 Enable / Disable VibeHex, Quit VibeHex
├── Sidebar       Quit VibeHex (Windows, Linux)
└── Sentences     every translated window string, in every interface language:
                  desktop/i18n/vibehex/naming.rs holds Hex's strings said
                  with VibeHex's name, keyed by the new English text; Hex's
                  own rows stay in its tables, unused, for the next merge.
                  Untranslated text says it too: failures that reach the HUD
                  or the window, settings.json errors, Activity's lines, the
                  floating windows' accessibility names, meeting-import
                  errors (meeting_import.swift), the CPU-too-old dialog, the
                  GNOME custom shortcuts' names, the reasons the OS shows for
                  keeping awake, and macOS's permission prompts
                  (app/Info.plist, and the camera text in scripts/build-app.sh)
```

"Hex" stays where it is another thing's name or Hex itself:

- the `hex` command, its help and replies, `hex settings` and `hex labs`
  descriptions, and the local API's replies;
- Hex Microphone (the audio device and its driver), the "Hex Meetings" folder
  and the MCP server's name, "Hex Screenshot …" and "Hex Recording …" files;
- the Linux launcher and autostart entries (`Name=Hex`, its Quit Hex action),
  the Windows installer, the Start Menu shortcut and the startup registry
  value, the keychain service ("Hex AI cleanup"), bundle ids, settings keys,
  the discovery file, log lines;
- the credit in About ("VibeHex is a fork of Hex…"), the three Windows
  messages that send to Hex's installer at anoma.ly/hex (VibeHex publishes no
  Windows installer to name instead), and the model picker's benchmark source
  ("Hex's run of the transcribe.cpp WER harness": Hex measured it).

A new string from Hex that says "Hex" in the window fails
`no_translated_string_calls_the_app_hex` or
`no_source_writes_out_a_string_that_calls_the_app_hex`
(`desktop/i18n/vibehex/naming.rs`) until it says VibeHex and has its rows;
the kept names and strings are that file's `KEPT_NAMES` and `KEPT_STRINGS`.

## What's new

```ts
What's new                                      // rune_ui::whats_new (Hex's file:
│                                               // lab rows, date headings) and
│                                               // rune_ui/whats_new_releases.rs
├── Ask      "Not sure where to start?" with Ask Assistant what fits me (the
│            one Primary button): Assistant's "New for you" picker
│            (assistant::fresh::from_labs). Gone while Assistant is off
└── Release  one section per VibeHex release note, newest first: "VibeHex
             <version>", New while it is new, its date (Hex's headings:
             Today, Yesterday, N days ago, Nov 17). A release build shows
             the notes up to its own; a development build every one, and
             "VibeHex Next" (Not released yet) while next.md has highlights
             ├── Highlights  the note's `highlights:`, Russian in a Russian
             │               window, English in every other; Open where its
             │               place is in this window (a `hex settings` key's
             │               row or a Labs card via assistant::changes::names,
             │               or a place as answers name it, places::Known),
             │               opened without Back to Assistant
             └── New in Labs the labs its `labs:` names that no earlier note
                             named, each once, as Hex's rows (card icon,
                             title, line, Labs opens the card lit); a lab
                             this build doesn't offer is left out
```

The dot: `whats_new.seen` (a `hex settings` key; cards never change it)
records the release the page was last opened on. At launch a release build
compares itself with it, or, with none recorded, with the version this
install ran before (`releases::history`): newer is an update, and the
sidebar row and the folded rail's icon carry the accent dot (accessible
description "Updated to <version>") until the page opens, which records the
release (never an older one over a newer) and takes the dot away. A first
install ran nothing before, so it has no dot until its first update. The
releases after the one compared with carry New until VibeHex quits. A
development build has no dot and marks nothing. Assistant's row no longer
carries a dot for an update; its "Updated to" suggestion stays.

Release notes' highlights are written by hand, 3 to 6 per release, in English
and Russian ([vibehex-releases.md](../vibehex-releases.md#release-notes)).

Checks: `rune_ui::whats_new::releases::tests` (the dot's rule, recording
the release, the rail's dot, the sidebar order, releases and their first
labs, every highlight's Open resolving and opening, Ask, both scenes laid
out whole in English and Russian), `assistant::releases` tests (the
highlights' format), `whats_new_opens_controls_without_changing_them`;
scenes `whats-new` and `whats-new-dot` with their light and dark goldens.

Checks: `labs::feedback_mailto_names_the_version_in_the_subject` (the mailto link, shared with Labs › Send feedback); scenes `about`
and `about-up-to-date` and their light and dark goldens;
`an_asked_update_check_says_how_it_went`,
`about_shows_release_notes_for_every_published_build`,
`the_sidebar_bottom_mirrors_the_logo`,
`an_update_is_a_secondary_button_with_a_dot_and_its_own_label`; `the_menu_reads_meeting_then_actions_then_the_app`
(the status item's rows, macOS) and `tray_menu_ids_round_trip_and_show_the_state`
(the tray's tooltip, Windows and Linux). Not yet verified by pressing the links in a
running app.
