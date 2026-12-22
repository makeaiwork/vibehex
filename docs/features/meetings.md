# VibeHex's Meetings

What VibeHex adds to Hex's Meetings and changes in it. Hex keeps no feature
maps any more, so for the rest of Meetings (call detection, the two-track
recording, rolling and final transcripts, retention) read `src/meeting/`, its
tests, and `docs/guide/`. Speech with no transcript, retention, and the other
standing decisions are in [docs/upstream-sync.md](../upstream-sync.md).

"Labs ›" below names a feature by its lab. Since 2026-12-22 many of them are in
the base, on after install and out of the Labs pane: [vibehex.md](vibehex.md) ›
The owner's lab choice.

## Settings

```ts
Meetings › Settings
├── Notes -> Written by (meetings.notes.writer: Apple Intelligence or OpenCode
│   as before (none), Codex's models, the engines Output › AI cleanup set up,
│   OpenCode; a 260 pt menu in groups Default, Codex, Built in, Other, so a
│   model's name shows whole; Codex's models load as the menu opens, as
│   Questions run on's do, and AI cleanup's own Codex row then folds into
│   them), Reasoning Low / Medium / High on Codex (meetings.notes.effort,
│   Low when unset), Summary prompt: Default or Edited, Edit… -> its page
│   (‹ Settings, the language as a tag with why, the prompt, Default prompt /
│   Edited, Reset to default, Save; meetings.notes.prompts per language;
│   Hex's prompts in app_settings/prompts/meeting.json, 11 languages)
├── Questions (Labs › AI cleanup server) -> Ask about a meeting
│   (meetings.questions.enabled, on: the Requests tab, the chip and the
│   field under a finished recording), Questions run on
│   (meetings.questions.engine and .effort: Same as Files, Codex's
│   models, Built in, Other, and Reasoning for Codex, in one menu whose
│   field reads "GPT-6.1-Sol, Medium"); a session's pills still change it
```

Summaries is hidden while Notes › Written by picks the writer, which passes
Summaries over (`meeting_notes::writer_chosen`). Yandex Telemost (its app, and
its site) has its own mark; like any app or website it shows in the sheet after
its first call, or once Assistant saved an answer for it.

## A meeting's page

```ts
Detail (a raised card beside the list)
├── Tabs as in Files, the transcript first as Files puts the Original first:
│   Transcript, Summary (the notes as Markdown, who wrote them, the
│   chapters; shown once there are notes, chapters, or notes on the way),
│   and Requests (a finished meeting with a transcript, while
│   Labs › AI cleanup server is on); a finished meeting with notes opens on
│   Summary, a recording one on Transcript; the tab chosen last stays
│   (meetings.tab, not saved)
├── Requests: questions about the meeting, in sessions (see Questions about
│   a meeting below)
├── Summary: full notes in Markdown, or one paragraph of at most two
│   sentences; while notes are written or regenerated, a spinner and the
│   writer's line (the engine that writes them, by name) above the notes
│   already shown, and the row's meta line begins "Summarizing…"
```

## Who writes the notes

A writer chosen in Settings › Notes (`generator::Writer::Engine`) writes the
provisional title, the live chapters, and full notes: the summary
prompt for the speech model's language plus "# Title, then the notes", over
the whole meeting (the excerpt budget follows the engine's window: Codex
250K tokens, OpenRouter and OpenCode 128K, a built-in model 32K, Your server
8K), one call of up to 5 minutes. When it fails (Codex's plan limit, not
signed in, too slow) the same call goes to dictation's AI cleanup engine,
then OpenCode while it runs; the notes record `written_by` and `fell_back`,
and the meeting shows "Written by <model>, because the chosen writer
failed: <why>". OpenCode as before (Summarize with OpenCode) also writes full
notes. Apple Intelligence keeps its two sentences. Left to Apple
Intelligence (no writer chosen) on a Mac where it is off or unavailable,
while Labs › AI cleanup server is on, the notes go the engine way from
dictation's AI cleanup engine, `fell_back` saying why ("Apple Intelligence:
Turn on Apple Intelligence…"), and Written by says so under its name; the
meeting's … menu offers Summarize then too. The pane renders
notes as Markdown; capsules show their first paragraph, two sentences at
most.

While notes are written, the line above them names the engine that writes them
("Writing notes with GPT-5.5 Codex…"), else "Writing a title and summary with
OpenCode…" or "…with Apple Intelligence…" (`rune_ui::notes_writer::NotesWriter::now`).
The finished meeting's panel shows the same line, then the summary: at most
three lines, and full notes from a model show their gist (`MeetingNotes::gist`).

## Wording and clocks

No middle dot joins words: facts stand apart with air ("Recording   Zoom") or a
colon and brackets ("Recording: <title> (12:34)"). Times read "14:30" where the
Mac uses a 24-hour clock (`i18n::clock_time` follows System Settings › General ›
Date & Time). The recording pill is Hex's as it is, with VibeHex's words; the
Open button the pill had before Hex 3.4.0 is not added back.

## Rolling transcription with the cloud speech model

With the cloud speech model chosen, pieces are about 30 s long (first pause
after 30 s, never under 20 s, a hard cut at 40 s with a 1 s repeat), so OpenAI
is billed for little audio twice (`ChunkSizes::CLOUD`,
[vibehex.md](vibehex.md) › Cloud speech model).

## Yandex Telemost

```ts
Labs > Meetings > Settings > Detected calls          // meetings.telemost
├── Yandex Telemost -> native app policy; Ask by default
│   └── ru.yandex.desktop.telemost
│       └── QtWebEngineProcess -> actual parent app, never its generic bundle ID alone
├── Yandex Telemost (web), macOS only -> independent website policy; Ask by default
│   ├── http(s)://telemost.yandex.ru/j/<numeric meeting ID> -> Telemost
│   ├── Home, empty /j/, extra path segments, lookalike hosts -> not a known meeting
│   └── No readable page -> ordinary browser-call fallback, no title-only guess
├── Holds microphone for 20 s -> existing Ask / Always record / Never offer flow
│   ├── Short microphone previews / voice messages -> no Telemost offer
│   ├── A sustained preview can still qualify: this is microphone activity, not proof of joining
│   └── Recording metadata -> Yandex Telemost; existing snooze and call-end handling
```

The integration uses the existing Meetings opt-in; it does not enable Meetings
or automatic recording. App and website choices persist independently in
`meetings.providers`; no settings migration. The website matcher is shared by
the browser-tab selection (`names_call`) and the meeting detector. Calendar
link recognition and additional browser adapters are outside this change.

Identity evidence: the installed macOS app's `Info.plist` identifies
`ru.yandex.desktop.telemost` and its nested Qt helper identifies
`org.qt-project.Qt.QtWebEngineProcess`. The numeric `/j/` URL format is documented in
[Yandex's meeting-room instructions](https://yandex.ru/support/yandex-360/business/telemost/web/ru/call/join-meeting-room).

Checks: `telemost_matches_only_its_application_identity`,
`telemost_qt_helpers_are_resolved_through_their_actual_parent`,
`telemost_windows_qt_helpers_require_a_known_owner`,
`telemost_urls_name_only_meeting_pages_and_preserve_browser_fallback`,
`telemost_native_and_web_policies_are_independent_and_round_trip`,
`telemost_waits_twenty_seconds_and_snoozes_each_policy`, and
`telemost_settings_show_web_only_where_the_watcher_reads_sites`.
These checks exercise fixtures, not live Telemost calls: native recording,
muted calls, capture-device matching and parent-process attribution during a
real call have not been observed.

## Questions about a meeting

```text
Requests tab (finished meeting, transcript, Labs › AI cleanup server on)
├── Requests N ▾: the chevron lists "Sessions about this meeting", newest
│   first: name, "N questions, Today, 10:55", ✓ on the open one; "+ New
│   session" empties the field for a new one
├── The open session as a chat, as Files has it: each question in a bubble,
│   each answer as Markdown with Copy, Ask again, its model, Stopped when
│   stopped, and its time; "<model> is answering" and the draft while it
│   comes; "The question wasn't answered: <why>" when it failed
├── No session yet: "Ask about decisions, tasks, or who said what. Answers
│   come from the transcript"
├── Clean up transcript, a chip over the field (faded while an answer
│   comes) -> a new session of that name: the turns go to the session's
│   model a few at a time as numbered lines, [3] text, and come back the
│   same way, cleaned with Files' cleanup prompt and vocabulary; each turn
│   keeps who spoke and when (You `00:12`), none runs into the next, and a
│   turn the model leaves out keeps its words. "<model> is cleaning up"
│   under the turns as they come; a stop keeps the turns done. Asking the
│   label again (Ask again, or typed) cleans again. There is no Cleanup tab
├── Action items, the next chip: Files' Action items request (its label and
│   prompt as Files › Settings has them, in Files' request language) in a
│   new session of that name; the bubble shows the label, the model gets the
│   prompt, and no title is asked. No Summary chip: the notes hold it
├── Recent, while there are any: the requests last typed in Files or here
│   (one shared recent.json, newest first, 10); one fills the field, Clear
│   recent empties the list. A typed meeting question joins it on send
├── Transcript and Summary have the same chips and field (while Requests
│   exists): they always start a new session and move to Requests, as
│   Files' field does on a version
└── Field floating at the bottom, as in Files: "Ask about this meeting",
    the model pill (Codex's models, then the AI cleanup engines), the
    reasoning pill on Codex, Send, or Stop while an answer comes
Send -> a new session, named by the model that answers its first question
  (the reply opens with "Title: <two to four words>", which the chat never
  shows; the question's first words when it doesn't), or the next
  question in the open one -> Files' worker (also while Files is off)
  reads "Meeting: <title>", when, and the transcript with You/Them and
  clocks, and answers from it, giving times where they help
  -> Application Support/meetings/<id>/requests.json (trashed with the
     meeting); a first question that fails leaves no empty session
```

The model starts from Settings › Questions run on, else Files › Settings'
request engine and reasoning; a
session keeps the one its pills chose. Sources:
[meeting_tabs/requests.rs](../../src/rune_ui/meeting_tabs/requests.rs),
[meeting/requests.rs](../../src/meeting/requests.rs), and `meeting` in
[files/requests.rs](../../src/files/requests.rs), and the turn-by-turn
cleanup in [files/tidy.rs](../../src/files/tidy.rs). Checks:
`a_record_names_its_meeting_and_ids_stay_in_the_meeting_folder`,
`sessions_read_back_as_written`,
`each_turn_comes_back_to_its_own_place_and_keeps_its_time`,
`a_number_outside_the_piece_is_ignored`, and
`turns_go_in_pieces_and_a_long_turn_stands_alone`. Scenes: `meetings-requests`,
`meetings-requests-sessions`.

## Questions past the meeting

A Requests session is the Assistant tied to one meeting. A question that
reaches past it ("what did we decide at the previous meeting?", «как обычно
мы это решаем?», "compare with the other interviews") also reads the
person's other meetings, Files texts, and dictations through the Assistant's
search (`assistant::recordings`, the meeting itself left out), within the
Assistant's budget for the session's model.

```text
Question in a session (typed, Ask again; a chip never reaches past)
-> assistant::intent::beyond reads it against the meeting (its start, end,
   title, transcript) -> stays: answers from the transcript alone, as before
   | sure it reaches past | may (a name the transcript never has, "compare")
-> not allowed yet (assistant.read_recordings) and sure: the question as a
   bubble, then "This question reaches past this recording. To answer, I need
   to read your other recordings." and the Assistant's consent card (the
   passages' model named): Allow (remembered) | Not now (this meeting
   alone; the answer says so in one line). A "may" never asks: it reads only
   once allowed
-> while it works: the search's steps (Meetings 9 searched, 2 found ...),
   then the draft with its [n]
-> the answer: its steps folded into one grey line over it ("Read 2 other
   meetings and 1 dictation in 6 s ›", opens the steps), [n] marks, and
   "From your other recordings" chips; facts from this meeting keep times
-> a mark or a chip opens its place with the Assistant's jump light;
   Back to Requests (Cmd+[) returns to this session where it was scrolled
```

"Previous", "last", «прошлой» bound the search to before this meeting (the
newest one, or a few for a plural); "next", «следующей» to after it; "other",
"all", «остальных», a kind this meeting isn't, or a habit ("as usual",
«раньше») to everything else. "This meeting", «на этой встрече» stays. A
follow-up that only refers back keeps the reach of the question before it.
The turn keeps the places cited and the steps (`refs`, `steps` in
`requests.json`; a turn without them writes neither). Sources:
[intent/beyond.rs](../../src/assistant/intent/beyond.rs),
[files/linked.rs](../../src/files/linked.rs),
[rune_ui/files/linked.rs](../../src/rune_ui/files/linked.rs),
[meeting_tabs/linked.rs](../../src/rune_ui/meeting_tabs/linked.rs). Checks:
`questions_past_this_item_reach_the_other_recordings`,
`questions_about_this_item_stay_with_it`,
`the_previous_meeting_is_the_newest_before_this_one`,
`a_search_from_one_recording_leaves_it_out`,
`a_question_past_its_recording_waits_for_leave_to_read_others`,
`an_answer_keeps_the_other_recordings_it_cites`, and
`back_from_a_place_an_answer_cites_returns_to_its_requests_session`. Scenes:
`meetings-requests-linked`, `meetings-requests-consent`,
`meetings-cited-requests`.

## Listen to the recording

Listen to the recording (`labs.playback`) puts Play before the chips over the field of
a finished meeting, the same player as Files'. Without the field (Labs › AI
cleanup server or Questions off) the player stands open under the meeting
instead, with no ×, on every tab (`playback::standing`; scene
`meetings-player`):

```text
Listen to the recording (Labs, off by default; playback::Player, rune_ui::playback)
├── Closed: a round Play button leads the chips over the field; once
│   something played or a line was picked, it shows the time instead
│   ("▶ 00:25", "Play from 00:25")
├── Play -> the button unfolds into the player, an oval pill in the chips'
│   place inside the card, and the chips step aside: × (Close player),
│   Pause/Play with the time, Back 5 seconds, the position rail (drag or
│   click to seek), the length, and the speed (0.75× to 2×, at the voice's
│   own pitch: files/stretch.rs, WSOLA in 40 ms frames); × folds it
│   back and the chips return. "Couldn't play it: <why>" in the rail's
│   place when the audio can't be read
├── The transcript follows word by word: the word playing has the accent's
│   fill and its paragraph's or turn's time the accent; nothing else is
│   tinted. A word plays at the model's own time for it, kept with each
│   line since word times were kept (`words`, one start per word between
│   spaces); older recordings, models without word times, and lines whose
│   word count an edit changed fall back to the line's time shared by its
│   words' length (playback/timing.rs)
├── A click on a line plays from its start while playing; while paused it
│   marks the line (underlined), and Play starts there
└── Space plays or pauses, ← and → skip 5 s, while the player is open and
    no menu is
```

The sound is the meeting's two tracks, `system.wav` and `microphone.wav`,
mixed where each started (`first_arrival_us` in `manifest.json`), the
origin the transcript's clocks count from, so a turn plays from its own
time. The microphone plays with the speakers' sound taken out
([files/speaker_echo.rs](../../src/files/speaker_echo.rs)): on speakers the
microphone hears the call too, and mixing it in as recorded played every
remote word twice. WebRTC's echo canceller (AEC3, the pure-Rust `sonora`
crate) takes the system track as what the speakers played and removes it
from the microphone, in 10 ms frames on the meeting's timeline, after the
call; capture, transcripts, and echo suppression are untouched. With Labs ›
Listen to the recording on, each meeting is cleaned on a background thread
(utility priority) as soon as it is transcribed, after Stop or after a
pending final pass at launch (`playback::prepare` in
[meeting/playback.rs](../../src/meeting/playback.rs)); a meeting finished
before then is cleaned on its first Play, and a Play during the cleaning
waits for it. The result is kept beside the recording as
`microphone.echo-cancelled.wav` (16 kHz, 16-bit, owner-only, written whole
then renamed; a copy of another length is redone); Delete and retention
take it with the folder. A meeting without a system track plays its
microphone as recorded.

Observed 2026-11-11 on the Pro with the opt-in
`a_recorded_meeting_plays_with_the_echo_taken_out` on a copy of an 88-minute
call on external speakers (the microphone heard the remote side about 250 ms
late and only about 4 dB quieter than the system track): cleaning took
18.6 s, and a Play with the cleaned copy loaded in 1.3 s; the copy is 169 MB. Measured
against that call's transcript in 20 ms frames:

```text
                         microphone as recorded -> cleaned
Only the remote side     -17.1 dB -> -33.0 dB   (12.3 min; the echo)
Only the user            -17.9 dB -> -18.1 dB   (51.8 min)
Both at once             -16.6 dB -> -18.5 dB   (3.2 min)
```

Parakeet on a 10-minute stretch of the cleaned microphone (`hex meeting
echo --transcribe`) gave 91 You sentences, none echo, against 161 (50 echo)
as recorded and 92 (1 echo) after echo suppression; in four places where both
spoke it lost the user's words ("Я уже, знаешь, я показываю" became "Я уже,
знаешь,"). So transcripts keep the recorded microphone; the cleaned one is
for listening. The suppressor's tuning for the user's speech (nearend) was
loosened in a probe and changed nothing measurable. Checks:
`the_speakers_echo_goes_and_the_users_voice_stays`,
`a_meeting_is_cleaned_once_and_read_back_after`. Cleaning after the call
has not been seen in the running app yet.

Each transcript entry keeps its words' starts (`words` in
`TranscriptEntry`, from the sentence's timed words, `meeting::sentence_entry`);
a turn joins them while every entry it joins has them, else its words
spread over its start and end. Models that time words: Parakeet (word times) and
GigaAM (token times, joined into words at their `▁` markers by
`transcription::transcript::words_from_tokens`); Whisper and models without
timestamps keep line times only. Checks: `turns_keep_their_word_times_only_while_every_entry_has_them`,
`timed_words_become_sentences_at_punctuation_and_pauses`.
Sources: [files/playback.rs](../../src/files/playback.rs) (`Audio::Meeting`),
[rune_ui/playback/](../../src/rune_ui/playback/). Checks:
`tracks_mix_where_each_started`; scenes `meetings-playback`,
`meetings-playback-folded`.
