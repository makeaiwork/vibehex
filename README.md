# VibeHex

**Local voice dictation for macOS, with an assistant that knows the app and your recordings.**

<p>
  <a href="#what-vibehex-adds-to-hex">What it adds</a>&emsp;
  <a href="#assistant">Assistant</a>&emsp;
  <a href="#meetings-and-files">Meetings</a>&emsp;
  <a href="#ai-cleanup-and-vocabulary">Cleanup</a>&emsp;
  <a href="#download">Download</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/assistant-setup-dark.gif">
  <img alt="Set VibeHex up for me: questions with choices, a follow-up round, then a list of changes with one unticked and Apply" src="docs/images/readme/assistant-setup-light.gif">
</picture>

**Set VibeHex up for me.** A few questions about how you work, then one list
of changes: each says why it fits, untick what you don't need, apply them
together, and undo if you change your mind.

VibeHex is built for people who dictate to code and to AI assistants. Hold a
key, speak, and it pastes. It is a fork of [Hex](https://github.com/anomalyco/hex)
by Anomaly and keeps up with Hex's changes. It has what Hex has on the Mac,
apart from a few of Hex's Labs features it leaves out: Clean up with Apple
Intelligence and Voice prompt come once they also run on VibeHex's own
cleanup engines. VibeHex is its own app, built and signed
separately, so it is not an official Hex release.

## What VibeHex adds to Hex

- **An assistant inside the app.** Ask in your own words how to do
  something. It answers from the app's guide with links to the exact
  setting, and offers changes as cards you apply with one click and can undo.
- **Setup in a few questions.** Tell it how you work, and it turns your
  answers into one list of changes, each with the reason it fits.
- **Answers from your recordings.** Ask about your meetings, files and
  dictations; each point links to the line it came from.
- **Cloud speech recognition, if you want it.** OpenAI gpt-transcribe sits
  beside the local models. It hears your Vocabulary, the names on screen and
  a short recognition prompt of your own, so product names and terms come out
  right. You pay OpenAI by the minute ($0.0045) on your own API key, kept in
  the keychain; if OpenAI doesn't answer, a downloaded local model
  transcribes instead.
- **AI cleanup with no server.** A cleanup model runs inside VibeHex,
  offline, and you see its speed, quality and memory before you download it.
  Or clean up on Codex with your ChatGPT plan, OpenRouter, the OpenAI API,
  or your own server.
- **Fix a word from any app.** Select a misheard word, press a shortcut and
  type the right spelling: it goes into Vocabulary and is replaced in place.
- **Files.** Drop audio or video to transcribe it, clean it up, and rework
  the text with your own requests.
- **Meetings you can ask and listen to.** Questions in a Requests tab, notes
  written by Codex or your cleanup engine, and playback from the transcript
  with the playing line lit.
- **Quiet while you dictate, even on a monitor.** Music and other apps get
  quieter even when macOS can't set your display's volume.
- **Names spelled as on your screen.** Use names on screen (Hex's Words on
  screen, reworked) reads names from the field you dictate into and can give
  them to AI cleanup. Enhanced cursor context (Hex's Rewrite reads nearby
  text, reworked) works with every cleanup engine and cuts keys and tokens
  out.
- **Good Russian out of the box.** GigaAM v4, a small model for Russian and
  English that runs on your Mac, is the one VibeHex recommends for Russian.
- **IT terms in Russian speech.** TinyASR, a small speech model from
  Telegram, comes in a version tuned on Russian with IT terms, a 33 MB
  download. In our test it wrote 54 of 84 terms, such as Kubernetes, in Latin
  letters, and 76 once they were in Vocabulary; the other local models we
  compared wrote 4 to 11. It covers over 70 languages in all. GigaAM v4 still
  makes fewer mistakes overall.
- **Settings you can find.** Search is always in the sidebar, and the most
  useful features are on from the start instead of waiting in Labs.

## Assistant

Ask in your own words how to do something. Answers come from VibeHex's guide,
with links straight to the setting, and changes come as cards you apply with
one click and can undo. It also helps you pick your shortcuts and tells you
what's new after an update. It runs on Codex with your ChatGPT plan
(recommended), OpenCode, OpenRouter, your own server, or a model built into
the app.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/assistant-answer-dark.gif">
  <img alt="Assistant answering what was promised in a meeting; the numbered link opens the meeting on the cited line, lit, then Back to Assistant" src="docs/images/readme/assistant-answer-light.gif">
</picture>

**Answers that show their source.** With your permission it answers about
your meetings, files and dictations, and each number opens the recording on
the line it came from.

## Meetings and files

Ask questions about a meeting in its Requests tab. Notes can be written by
Codex or any cleanup engine you set up, not only Apple Intelligence or
OpenCode, and the transcript can be cleaned up turn by turn. Yandex Telemost
is detected alongside Zoom, Meet and the rest. Drop audio and video files to
transcribe them, clean them up, and rework the text with your own requests.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/meetings-follow-dark.gif">
  <img alt="A meeting transcript with the player: clicking a line plays from it, and the word playing lights up" src="docs/images/readme/meetings-follow-light.gif">
</picture>

**Listen from the transcript.** The line playing lights up; click any line to
play from there. Works for meetings and files.

## AI cleanup and vocabulary

- **Cleanup with no setup.** Download a cleanup model and VibeHex runs it
  inside the app, with no server or API key. It can also run on OpenRouter,
  the OpenAI API (the same key as the cloud speech model), your own server
  such as LM Studio or Ollama, or Codex with your ChatGPT plan. A long dictation is cleaned in pieces; a bar in place of the HUD
  shows the progress, and Paste now pastes what is ready.
- **Technical words come out right.** Russian vibe coding adds 90 terms such
  as Claude Code, GitHub and MCP, fixes for words that often come out wrong
  in Russian, and cleanup instructions, all in one switch.
- **Fix a word where you see it.** Select a word that came out wrong in any
  app and press a shortcut: it goes into Vocabulary with the right spelling
  and is replaced where you selected it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/quick-add-dark.gif">
  <img alt="In a notes app, the misheard words cloud code are selected and Option+Shift+A opens the Add to vocabulary card; Claude Code is typed and added, the text now reads Claude Code, and the term is in Vocabulary" src="docs/images/readme/quick-add-light.gif">
</picture>

**Add to vocabulary from a selection.** Select the misheard words in any app
and press Option+Shift+A (the default shortcut), type the right spelling,
then Add. It is on from the start; its shortcut is in General › Spelling.

## Small things that add up

- **Quiet while you dictate, even on a monitor.** Mute and Lower audio also
  work when macOS can't set your output's volume, as with a display's
  speakers. They lower Music and Spotify, or, with Lower every app on, every
  app.
- A separate key, such as Return, can finish a dictation.
- Every update shows what changed, including the releases you skipped.
- Everything VibeHex adds is translated into Russian, like the rest of the
  interface.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/sidebar-fold-dark.gif">
  <img alt="The sidebar folds into a column of icons, a pane opens from an icon, and the sidebar unfolds again" src="docs/images/readme/sidebar-fold-light.gif">
</picture>

**The sidebar folds.** A button by the logo folds the sidebar into a column
of icons, and back.

Most of what VibeHex adds is part of the app and on from the start. The rest
waits in Labs, off until you turn it on, with a star on what VibeHex added
or reworked. Screenshots, screen recording and Annotate are there too.

## Screenshots

<table>
<tr>
<td width="50%" valign="top">
<a href="docs/images/readme/settings-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/settings-dark.png">
  <img width="100%" alt="General: settings in flat groups, with search at the top of the sidebar" src="docs/images/readme/settings-light.png">
</picture>
</a>
<br><b>Settings.</b> Flat groups with plain names, and nothing hidden under Advanced.
</td>
<td width="50%" valign="top">
<a href="docs/images/readme/search-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/search-dark.png">
  <img width="100%" alt="Search in the sidebar: typing mic lists the microphone settings and Labs features" src="docs/images/readme/search-light.png">
</picture>
</a>
<br><b>Search.</b> Cmd+K and a word or two: every setting and every Labs feature that matches.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="docs/images/readme/cleanup-built-in-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/cleanup-built-in-dark.png">
  <img width="100%" alt="AI cleanup running on a built-in model, with models to download" src="docs/images/readme/cleanup-built-in-light.png">
</picture>
</a>
<br><b>AI cleanup, built in.</b> Download a model and VibeHex runs it offline. Each one shows its speed and quality.
</td>
<td width="50%" valign="top">
<a href="docs/images/readme/cleanup-codex-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/cleanup-codex-dark.png">
  <img width="100%" alt="AI cleanup running on Codex, with its model and reasoning" src="docs/images/readme/cleanup-codex-light.png">
</picture>
</a>
<br><b>AI cleanup on Codex.</b> Your ChatGPT plan through the Codex CLI, with the model and reasoning you choose.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="docs/images/readme/files-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/files-dark.png">
  <img width="100%" alt="Files: a transcribed interview with the player and a request field" src="docs/images/readme/files-light.png">
</picture>
</a>
<br><b>Files.</b> Drop audio or video to transcribe it, play it from the text, and rework it with your own requests.
</td>
<td width="50%" valign="top">
<a href="docs/images/readme/meetings-requests-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/meetings-requests-dark.png">
  <img width="100%" alt="Meetings: questions about a meeting and their answers in the Requests tab" src="docs/images/readme/meetings-requests-light.png">
</picture>
</a>
<br><b>Requests.</b> Ask about a meeting and keep the answers in its Requests tab.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="docs/images/readme/vocabulary-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/vocabulary-dark.png">
  <img width="100%" alt="Vocabulary in Text view: one term per line with how it sounds when misheard" src="docs/images/readme/vocabulary-light.png">
</picture>
</a>
<br><b>Vocabulary.</b> As text: one term per line, with how it sounds when misheard.
</td>
<td width="50%" valign="top">
<a href="docs/images/readme/labs-dark.png">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/labs-dark.png">
  <img width="100%" alt="Labs: features to turn on, new ones first, in groups" src="docs/images/readme/labs-light.png">
</picture>
</a>
<br><b>Labs.</b> Features to try, off until you turn them on. New ones are listed first.
</td>
</tr>
</table>

## How it works

- hold the shortcut, speak, then let go
- VibeHex transcribes on your Mac and pastes into whatever app you're in
- the first run asks which speech model to download; after that nothing leaves your Mac
  unless you choose the cloud speech model or a cloud engine for cleanup
- experimental features live in Labs, in the sidebar just above About; Assistant
  sits at the bottom, with What's new beside it: each release's highlights and new
  Labs, marked with a dot after an update

## Download

VibeHex runs on macOS 15 or later on Apple silicon. There are no Windows or
Linux builds.

Get the DMG from the [latest release](https://github.com/makeaiwork/vibehex/releases/latest)
and drag VibeHex to Applications. It updates itself after that, and each
update lists what changed.

VibeHex is a separate app from Hex: macOS asks for Microphone and
Accessibility access again. Settings, History, Vocabulary and models are
shared with Hex, since both use the same data folder. Run one of them at a
time.

## Command line

`hex transcribe meeting.m4a` prints a recording's transcript, whether or not
the app is running. It reads WAV, AIFF, CAF, FLAC, MP3, AAC, Ogg, WebM, MKV, and
MP4/M4A/MOV, including a video's soundtrack. The same `hex` controls the
running app (`hex status`, `hex dictation`, `hex settings`); see
[`docs/cli.md`](docs/cli.md).

The CLI is inside the app. Link it somewhere on your `PATH` that you own:

```sh
ln -s /Applications/VibeHex.app/Contents/MacOS/hex ~/.local/bin/hex
```

## MCP server

VibeHex carries Hex's built-in local Model Context Protocol (MCP) server.
`hex mcp` speaks MCP over stdio and serves the meetings VibeHex recorded on
this Mac, read-only. It runs against the local data without launching the
app, needs no API key, and sends no audio or text anywhere. Its tools are:

- `list_meetings`: recorded meetings, newest first
- `search_transcripts`: stemmed, fuzzy, BM25-ranked search over transcripts and notes
- `get_transcript`: a meeting as You/Them turns, optionally one time range or speaker
- `get_meeting_notes`: the stored title and summary, when there is one
- `get_chapters`: the topics a meeting moved through, when it has chapters

Each meeting is also a `hex-meeting://<meeting_id>` resource holding its
metadata, notes, and transcript as Markdown. With the CLI linked as above,
point an MCP client at it:

```json
{
  "mcpServers": {
    "vibehex": { "command": "hex", "args": ["mcp"] }
  }
}
```

The tools share their queries with `hex meetings`; see
[`docs/transcript-cli.md`](docs/transcript-cli.md).

More docs are in [`docs/`](docs/README.md).

## Thanks to Hex

VibeHex stands on [Hex](https://github.com/anomalyco/hex), made by Kit
Langton, Dax Raad and the team at Anomaly. Hex is a great app: fast, local
and carefully built. I use it every day, and I started VibeHex to add the
things I kept wishing for: an assistant, cleanup with no server, and files.

Everything good in the foundation is theirs. VibeHex keeps merging Hex's
changes, and it is not affiliated with or endorsed by Anomaly. If you want
the original, [get Hex](https://github.com/anomalyco/hex).

TinyASR is [Telegram's](https://github.com/dkaraush/tinyasr) model;
its Russian version with IT terms is
[TinyASR-RU-IT](https://huggingface.co/alesha-pro/TinyASR-RU-IT) by alesha-pro.

## Contributing

Bugs and ideas go to [issues](https://github.com/makeaiwork/vibehex/issues),
and small fixes are welcome as pull requests: see
[`CONTRIBUTING.md`](CONTRIBUTING.md). Security reports follow
[`SECURITY.md`](SECURITY.md).

## License

MIT, as Hex is. [`LICENSE`](LICENSE) keeps Hex's copyright notice, with
VibeHex's beside it for what the fork adds.
