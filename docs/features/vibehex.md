# VibeHex's own features and changes

What VibeHex adds to Hex, and how it changes Hex's features. Hex dropped its
own feature maps in December 2026, so for an inherited feature read the code,
its tests, and `docs/guide/`. Assistant, Files, Meetings, the vocabulary, and
About have their own maps: [assistant.md](assistant.md), [files.md](files.md),
[meetings.md](meetings.md), [vocabulary.md](vocabulary.md),
[about.md](about.md). The owner's standing decisions behind these are in
[docs/upstream-sync.md](../upstream-sync.md).

## The owner's lab choice

On 2026-12-22 the owner sorted every lab, Hex's and VibeHex's (the three lists
are in [docs/upstream-sync.md](../upstream-sync.md)):

- **Base:** on after install and out of the Labs pane; those a person may want
  to turn off have a row in ordinary settings. A one-time migration turned the
  base on for everyone who updated, saved choices included; after it nobody's
  choice is touched. `Feature::vibehex_base()` is the list and
  `app_settings::vibehex_base` the migration; Hex's own default for these
  switches stays off. The seven without a row
  (`Feature::vibehex_base_without_row`) get their Labs card back while they are
  off, which Assistant and `hex settings` can do
  (`a_part_without_a_row_is_offered_again_once_it_is_off`).
- **Option:** off, with a card in Labs.
- **Removed:** hidden, and off in memory even where `settings.json` says on; the
  file keeps the value.

A new Hex lab is an option until the owner picks. Below, "Labs ›" names a
feature by its lab, whichever of the three it is.

**Capture** (screenshots, screen recording, Annotate) is off by default. While
it is off its pane is out of the sidebar, and a Labs card turns it on; a saved
choice stays; a `hex://settings/capture` link opens that card meanwhile
(`a_capture_link_opens_its_labs_card_while_capture_is_off`). New installs save to `~/Pictures/VibeHex`; a folder someone chose
or already used stays where it was.

## Labs VibeHex added or reworked

A feature VibeHex added (`labs::Feature::vibehex`: Clean up on your own
server, Cleanup progress, Russian vibe coding, Vocabulary text view, Add to
vocabulary from a selection, Files, Stop shortcut, Collapsible sidebar, Listen
to the recording, Lower every app; Hex itself has none of them) sits in the group
`labs/group.rs` gives it, its copy and runtime switch live in `src/labs/vibehex.rs`
(each its own atomic, never a bit of Hex's state word; check:
`no_two_labs_share_a_switch`); its card carries a star ("Added in VibeHex"), and
the VibeHex chip after the group chips keeps only the starred labs (`hex://labs?category=vibehex`).
A Hex lab VibeHex reworked (`labs::Feature::vibehex_reworked`: Enhanced screen
vocabulary, which reads from the field outward, skips interface labels and can
give its names to AI cleanup; Enhanced cursor context, which runs on every
cleanup engine and cuts keys and tokens out) carries the same star, said
"Reworked in VibeHex" (`rune_ui/labs.rs` `Lab::star`, the owner's request of
2026-11-17), and the chip keeps it too. Nothing else treats it as VibeHex's:
Its card line is Hex's, but its title is the fork's
(`Feature::vibehex_renamed` over `Feature::hex_title`): Enhanced screen
vocabulary for Hex's Words on screen (Screen vocabulary before Hex 3.5), Enhanced cursor context for Hex's
Rewrite reads nearby text (the owner's request of 2026-11-17; check:
`a_reworked_lab_has_the_forks_name`); `hex labs` names and settings keys stay
Hex's. Its guide article says `vibehex: reworked` (check:
`every_labs_article_says_whose_the_lab_is`; `no_lab_is_both_added_and_reworked`).
Russian vibe coding touches no other lab: the ones it used to turn on are in the
base now, so one that is off was turned off by the person. Check:
`it_leaves_every_other_switch_as_the_person_has_it`.
The Turned on tab's count sits in a badge after the tabs.

A stable VibeHex build leaves out the removed labs
(`labs::Feature::vibehex_hides`): not listed, refused by `hex settings`, and off
in memory whatever the file says (`app_settings::vibehex_base::hold_hidden_off`).
A dev build keeps them, as Hex keeps its developer tools. Two keep running where
they were on: K-quant models, because a model imported with it would stop working,
and § key alone while a saved shortcut needs it
(`vibehex_keeps_saved`, `a_hidden_lab_never_takes_away_a_saved_shortcut`). Check:
`vibehex_hides_only_hex_labs_and_only_from_a_stable_build`.

The fork's rows, in the shape of Hex's old Labs table:

```ts
Feature             Pane  Toggle (settings.json, hex settings)   On: what it does
├── Enhanced screen vocabulary no labs.screen_vocabulary         (macOS)   names and terms in the focused window become temporary vocabulary for each dictation; read locally through Accessibility, password fields skipped; VibeHex keeps them with the dictation's History entry
├── Enhanced cursor context no labs.cursor_context (macOS) AI cleanup reads the focused text element's text around the caret as context for names, terms, and where the result lands; password fields skipped
├── Clean up on your own server no labs.ai_cleanup_server + dictation_processing.server
│                                        every mode's rewrite runs on Codex, OpenRouter, an OpenAI-compatible server (LM Studio, Ollama), or a built-in model (macOS) instead of OpenCode; Output shows its AI cleanup section
├── Vocabulary text view no labs.vocabulary_paste_list  the Vocabulary sheet's Text view edits the whole list as text, "Term | sounds like, …" per line; Save replaces the list (vocabulary.md)
├── Add to vocabulary from a selection no labs.vocabulary_quick_add + vocabulary_add_hotkey (macOS)
│                                        ⌥⇧A over a selection in any app opens a card: Heard (the selection) and Should be; Add saves to Vocabulary and replaces the selection where it is editable
├── Cleanup progress no labs.cleanup_progress (macOS) a bar in the HUD's place while a long AI cleanup runs, with Paste now
├── Lower every app no   labs.lower_every_app         (macOS 14.2+) Mute and Lower audio on an output without a volume (a monitor's) play every other app back lower through a system audio tap
├── Files           yes   labs.files + files.*          (macOS) Files joins the sidebar: drop audio or video, transcribe, clean up, rework with requests as tabs (files.md)
├── Listen to the recording yes labs.playback           (macOS) Play beside the requests' chips unfolds into a player inside the card; the word playing lights up (estimated within its line; a Cleanup follows too), a click on a line plays from there; a meeting's microphone plays with the speakers' echo taken out, cleaned right after the meeting is transcribed (files.md, meetings.md)
├── Russian vibe coding no labs.russian_vibe_coding     on: writes the Russian preset into settings (the owner's 91 Vocabulary terms from presets/deniskey.json, docs/vocabulary's Global word fixes and cleanup instructions, Clean up with AI on); off: takes back what still reads as the preset wrote it
├── Stop shortcut   no    labs.stop_shortcut + stop_hotkey (macOS, Return by default)
│                                        another key finishes and pastes a recording a shortcut started, in any mode; General shows its recorder while on
├── Collapsible sidebar no labs.collapsible_sidebar + labs.sidebar_collapsed
│                                        Close sidebar beside the logo folds the sidebar into a 56 pt column of icons (VibeHex's logo on top, turning into Open sidebar under the pointer, each pane, Labs, About, and at the bottom an update to take with a dot, only while there is one, above Assistant, whose face sits as far above the bottom edge as the logo below the top), each named by a tooltip; the choice is kept
```

Annotate's auto-send with Jev, not a lab, is hidden from a stable build too: it
works only through OpenCode.

Settings › Labs › Fits you, a VibeHex group at the top of Discover:

```ts
├── Discover, no chip or search -> Fits you (below), New in Labs: the two newest labs, then every
│   other lab under its group's header; a lab added on the newest date among those shown carries New
├── Fits you (labs/fits.rs; only where Assistant's pane shows) -> heading, a neutral count tag, a
│   chevron, and Choose with Assistant with Assistant's face (opens Assistant's "New for you"
│   picker); one muted line ("Picked from your settings…"); up to four of the labs "New for you"
│   picks (assistant::setup::fresh: they fit the answers a setup would start from now, are off, and
│   work here), two per row, each the page's own card with its switch. They aren't repeated in New
│   in Labs or below; a lab turned on leaves the group; nothing fits -> no group.
│   ├── A card's line from Assistant (key for-you) -> Assistant's face under the lab's tile, then
│   │   what changes for the person (the pick's counted "Now", else its "With it") on ONE line, cut
│   │   with an ellipsis; pressed, it opens to the whole sentence, pressed again it closes (kept
│   │   while the window is open, not saved)
│   ├── × after the switch (key fits-dismiss, "Not for me") -> the lab leaves the group for its own
│   │   place below and is kept as dismissed (`fit:<key>` in <support>/assistant/suggestions.json):
│   │   Fits you, "New for you" and setup's follow-up questions don't offer it on their own again
│   │   (`State::dismissed`, `Gate::ask`); it still turns on from its card, and stays under More to try
│   ├── The heading (key fits-fold) -> folds the group to its heading and button, saved in
│   │   labs.groups as "fits" like the groups below; folded, its labs stand in their own places
│   └── Read when the page opens and again when the settings or the setups change, never per
│       frame; it reads what came since the last setup, never the person's use (so the line is
│       "With it")
│   // checks: the_group_shows_the_picks_and_loses_one_turned_on,
│   // a_card_s_line_opens_and_its_cross_dismisses_the_lab,
│   // the_group_folds_and_its_labs_keep_their_places (labs/fits.rs); scene mac-labs-fits
```

## Enhanced screen vocabulary (Hex's Words on screen, reworked)

Enhanced screen vocabulary (`screen-vocabulary`, macOS; Hex calls it Words
on screen): while on, each dictation
reads the focused window's visible text once, on a background thread, as the
capture becomes real: the same point the page refresh is asked for (a hold
past its threshold, a control start, or a released microphone opening). The
read is bounded to 1,500 elements, 40 levels below the window, 32 KB, and a
soft 150 ms deadline checked between elements, with the existing 0.25 s
messaging timeout; each value is capped at 4 KB, and a text value over that
reads only its `AXVisibleCharacterRange` (or is skipped when the app names
none), so a document or a terminal's scrollback never fills the budget.
`AXSecureTextField` elements and their subtrees are skipped, and Hex's own
process is never read (`accessibility::focused_window_text`).
`dictation::screen_vocabulary` extracts at most 24 names or technical terms:
mixed-case and CamelCase words, letters with digits, 2–6 letter acronyms, and
capitalized words away from a sentence's start; plain lowercase words,
sentence-start capitals, common window labels, hexadecimal ids, ordinals,
times, units, and random-looking tokens are dropped, then frequency and first
appearance order them. The terms attach to that capture's context
(`ContextSnapshot::screen_terms`) and join its transcription vocabulary after
the mode's own terms and the shared list, inside the existing 64-term bias cap
and prompt character budgets (`dictation::vocabulary::for_capture`). Parakeet
reads them with a boost other than Off (vocabulary biasing is always on
since Hex 3.5);
Whisper and Qwen3-ASR read them as a prompt; Apple Speech and other models
that take no vocabulary never read them. A capture with terms for a model
that reads them takes its whole clip after release rather than a live stream's
text, because a stream fixes its vocabulary when it starts; that costs a
little latency. Meetings and the local API never see the terms, AI cleanup
only with VibeHex's switch below, and nothing is logged except the term count
and read time at debug level; VibeHex keeps the terms with the dictation's
History entry (README.md › History, What VibeHex read). Off, or for a model that ignores the
terms while they don't go to AI cleanup, no Accessibility read or thread
starts. Checks: `dictation::screen_vocabulary::tests` (the
Qdrant example, sentence-start exclusion, acronyms, long all-caps words,
stoplist and log levels, hashes, ordinals, times, units, random tokens, the
24-term cap, dedup against the saved list),
`a_captures_screen_terms_come_last_and_leave_with_it` and
`parakeet_terms_need_the_biasing_lab_and_a_boost` in
[dictation/vocabulary.rs](../../src/dictation/vocabulary.rs),
`a_cancelled_capture_leaves_no_stale_screen_terms` and
`one_screen_read_runs_at_a_time` in
[dictation/screen_vocabulary.rs](../../src/dictation/screen_vocabulary.rs),
`screen_vocabulary_is_its_own_switch_and_macos_only` in
[labs.rs](../../src/labs.rs), and `a_missing_attribute_is_none` and
`hex_never_reads_its_own_accessibility_tree` in
[accessibility.rs](../../src/accessibility.rs). Not observed: a real Mac
reading a real window, or a dictated word corrected by what was on screen.

VibeHex: Also give them to AI cleanup (`labs.screen_vocabulary_cleanup`, off
by default; a switch row on the card while the lab is on; the key needs the
lab in `control::settings::requires`). `labs::screen_vocabulary_cleanup()` is on only
while the lab is (its own atomic in `labs::vibehex`). With it on, the window is
read as the capture becomes real whatever the speech model
(`ScreenVocabulary::start`), so it also helps with GigaAM, Apple Speech, and
Parakeet without biasing; `parakeet.rs` still gives up a live stream only for
a model that reads the terms, so a model that ignores them adds no latency.
For a heard dictation, `processor::process_cancellable_with` keeps the terms
the merged Vocabulary doesn't already have, in any case
(`dictation::screen_vocabulary::cleanup::ForCleanup`), and hands both prompt
builders (`prompt_parts` for the fork's cleanup engines, `prompt` for an
OpenCode rewrite) a context holding only those; they list them after the
Vocabulary under `SCREEN_TERMS_PROMPT`, one `- Term` per line. The voice
prompt's request never carries them. The vocabulary guard takes them as terms
with no "sounds like", so a screen term cleanup wrote where nothing heard
sounds like it is undone as a Vocabulary term is; `Guard::spell` is unchanged.
With the switch off, for typed text, or with no new term, the prompt and the
guard are exactly the Vocabulary's. A cloud engine receives the terms with the
dictation; only their count is logged, at debug level. History keeps every
term read, with the ones cleanup was given marked (`HistoryRead::cleanup_terms`,
from `Nearby::given`, which reads the context `ForCleanup` built). Assistant may turn the switch on like any other setting; the
card and the guide say that a cloud engine then receives the names. A term
shaped like a key or a token (an AWS key id, a Slack token: the extraction can
keep one) is never given to cleanup (`new_terms`, through
`caret_prompt::secrets`). Checks: `a_secret_shaped_term_never_reaches_cleanup`,
`a_model_that_ignores_terms_reads_only_for_cleanup`
in [dictation/screen_vocabulary.rs](../../src/dictation/screen_vocabulary.rs),
the tests in
[dictation/screen_vocabulary/cleanup.rs](../../src/dictation/screen_vocabulary/cleanup.rs)
(dedup, typed text, the section, the guard with «кудрант» written as Qdrant
kept and a term from nothing undone, spelling untouched),
`screen_terms_follow_the_vocabulary_in_their_own_section` in
[dictation/processor.rs](../../src/dictation/processor.rs),
`screen_terms_reach_cleanup_only_with_the_lab_on` in
[labs/vibehex.rs](../../src/labs/vibehex.rs), and
`screen_vocabulary_cleanup_reads_and_writes` in
[control/settings.rs](../../src/control/settings.rs). Not observed: a real
cleanup engine fixing a misheard name from a real window.

VibeHex: interface labels are not names
([dictation/screen_vocabulary/labels.rs](../../src/dictation/screen_vocabulary/labels.rs)).
In an editor such as VS Code the window's `AXTitle` and `AXDescription` (its
buttons, tabs and panels) filled all 24 places with words like Code, Panel,
Branch and Changes. `accessibility::focused_window_text` now returns a
`WindowText`: the same text, read under the same bounds and byte budget, with
the byte range of each title and description, so the content (text values) is
told from the labels. `labels::rank` keeps the content's terms as upstream's
`extract` ranks them, first; then, up to the cap, the terms found only in
labels (`screen_vocabulary::uncapped`, upstream's list before its cap) that
are not ordinary words: a capital right after a lowercase letter
(`AskUserQuestion`, `GitHub`, `iOS`) or a digit keeps one; otherwise a term
whose every part between `.`, `-` and `_`, lowercased, is a dictionary word
or a plural, `-ed`, `-ing` or `-ies` form of one goes (`Panel`, `Changes`,
`NOT`). Anywhere, a term in `/usr/share/dict/connectives` (150 function words:
`The`, `AND`, `FOR`) and a word of the app's own name (`Code`, `Sublime Text`,
as the context names it) is not a term. The dictionary is macOS's
`/usr/share/dict/words`, only its entries that start lowercase (so `Denis`,
listed capitalized, is no ordinary word), read once on first use in the reader
thread into a sorted list (about 3 MB); a missing or unreadable file filters
nothing, and no list is bundled. The same terms go to the speech model and to
AI cleanup. When the lab read and found nothing (Sublime Text exposes no
element under its window), History's What VibeHex read says "No names could
be read from this window." (`HistoryRead::screen_tried`); with Enhanced cursor
context, "This app gave no text near the cursor." (`nearby_tried`; a part
that is only whitespace is none). Checks: the tests in
[dictation/screen_vocabulary/labels.rs](../../src/dictation/screen_vocabulary/labels.rs)
(the owner's VS Code labels gone and the content's names kept ahead, a
label-only CamelCase name, `Slack` and `Cursor` kept from the content and
dropped as labels, function words and the app's name, inflections, the split,
the missing-dictionary fallback, the system lists loading), and
`a_started_read_is_known_until_taken_or_cancelled` in
[dictation/screen_vocabulary.rs](../../src/dictation/screen_vocabulary.rs).
Observed once on a Mac, counts only (an ignored test,
`the_real_reader_tells_labels_from_content`): in reads of VS Code, labels
were 4 to 17 KB of the text, and in one of them 20 of the 38 label candidates
were ordinary words and were dropped. Not observed: a dictation in a real
window spelled better for it.

VibeHex: the window is read from the field being dictated into
([accessibility/near.rs](../../src/accessibility/near.rs)). Upstream's
breadth-first walk spent its 1,500 elements on an editor's menus, tabs and
side bars: VS Code with a Claude Code panel open is about 6,000 elements, the
panel's messages start about 20 levels down, and a dictation into the panel
got names from the chrome and none from the conversation (the owner's report
of 2026-11-17: 7 names, none from the panel). `near::around` starts at the
application's `AXFocusedUIElement` (when there is one and it is not the
window) and works outward: the element, then at each level above it the
siblings before it, last first (a chat's newest message before its oldest),
then the siblings after it, up to the window, never into another window. It
takes at most 1,000 elements, 24 KB and 100 ms of the read's budget;
upstream's walk then spends what is left on the window from its top, skipping
the highest element the first walk went into. Without a focused element
(Sublime Text; a web app whose window is not key) the read is upstream's
alone. Three things follow from reading text as a document rather than as a
list of elements:

- Pieces of running text next to each other (`AXStaticText`), and what is
  inside a link or a style group other than code (`AXStrongStyleGroup`,
  `AXEmphasisStyleGroup`), are written on one line, so a bold name inside a
  sentence is not taken for a sentence's first word and dropped.
- Code (`AXCodeStyleGroup`: a block, a command, a file name in a sentence)
  is marked like a title, so `labels::rank` drops its ordinary words
  (`String`, `Option`) and keeps its own names (`CfObject`) after the
  prose's.
- `WindowText::near` is how much of the text was read around the field, and
  `labels::rank_near` puts that part's names first in the order read
  (`screen_vocabulary::in_order`), not most frequent first: the message
  being answered matters more than a word some output repeats forty times
  further up. The rest of the window follows as before.

Two smaller rules: the first half of a negation (`Couldn't` used to leave
`Couldn` as a name) is not a term, and a capitalized label word with no
Latin letter is ordinary (the dictionary is English, and such a word was the
first word of a message's description: `Смотри`, `Слушай`). Checks: the
tests in [accessibility/near.rs](../../src/accessibility/near.rs) over a
tree written in the test (the field first, then the newest text before it;
a bold name kept in its sentence; code marked apart; a small budget spent
nearest the field and the panel not read twice; a password field and what is
below it never read; the byte budget), `names_near_the_field_come_first_in_the_order_read`
and `a_capitalized_label_word_in_another_alphabet_is_not_a_name` in
[labels.rs](../../src/dictation/screen_vocabulary/labels.rs), and
`the_first_half_of_a_negation_is_not_a_term` in
[screen_vocabulary.rs](../../src/dictation/screen_vocabulary.rs). Observed
once on the owner's Mac against a real VS Code window with a Claude Code
panel, starting from the panel's message field: 406 elements and the 24 KB
read around the field in about 40 ms, the conversation's newest messages
first. Not observed: a dictation in that panel spelled better for it.

## Enhanced cursor context (Hex's Rewrite reads nearby text, reworked)

Enhanced cursor context (`cursor-context`, macOS; Hex calls it Rewrite reads
nearby text): while on,
each dictation reads the focused text element once, on a background thread, at
the same moment as the screen vocabulary read (a hold past its threshold, a
control start, or a released microphone opening), for the dictation's AI
cleanup (in Hex, only the mode's OpenCode rewrite; VibeHex's engines and the
secrets it cuts follow below). It reads `AXFocusedUIElement` through the existing 0.25 s
messaging timeout, never Hex's own process, and returns nothing for an
`AXSecureTextField` (role or subrole), so a password never leaves the app. It
reads `AXSelectedTextRange`, then `AXStringForRange` for up to 1,000 UTF-16
units before the selection, the selection itself (up to 2,000 units; a longer
selection skips the read), and up to 1,000 units after it, bounded with
`AXNumberOfCharacters` (without it, the after part is skipped). An app that
answers a range with more text than asked still sends at most that range's
units: the last units before the selection, the first ones for the selection
and after it. A slice edge that splits a surrogate pair drops that half, so a
real U+FFFD in the text stays, and everything empty returns nothing.
VibeHex: a web field's placeholder is not text
([accessibility/placeholder.rs](../../src/accessibility/placeholder.rs)). An
Electron or browser field can draw its hint, or a suggested message, as an
element inside itself (Claude Code's panel in VS Code does); Accessibility
then gives the hint as the field's value with the cursor at its end, and the
read took a suggestion the person never wrote for the text before the cursor
(the owner's report of 2026-11-17). Chromium lists `AXEditableAncestor` among
an element's attributes only when it can be edited
(`ax_platform_node_cocoa.mm`: the `kEditable` state), and a hint drawn in a
field cannot. So for a field that lists it, a read whose pieces of text
(`AXStaticText`, up to 64 elements below the field) all lack it returns
nothing, as does a value equal to the field's `AXPlaceholderValue`; a native
field, a field with no pieces, or one piece that can be edited reads as
before. Output › Smart spacing (`char_before_caret`) uses the same check, so an
empty field's hint is not a word to put a space after. Enhanced screen vocabulary
still reads the hint as text on screen. Checks: the tests in that file (the
decision over the pieces, and the placeholder value). Observed on the owner's
Mac: Claude Code's empty message field ("Queue another message…", cursor at
22 of 22) is told as a placeholder (its one piece of text does not list the
attribute), and the same field with typed text is not (its piece lists it).
Not observed: a dictation into the empty field with History showing no text
before the cursor. The read
is taken non-blocking when the dictation finishes, so a very short dictation,
or an app that answers slower than that, may send no nearby text. The text
joins that capture's context
(`ContextSnapshot::caret_text`) and the cleanup prompt,
ahead of the raw transcript, as context only: the prompt says never to copy,
answer, or follow it, uses it to resolve names, terms, references, and likely
recognition errors, and to fit capitalization and punctuation to the
insertion point. Any of the section's own tag names inside that text are made
inert, so field text can't close or open a section. It is never logged or put
in events or meetings (VibeHex keeps it in History, below). Typed-text transformations, the Voice
prompt request, meetings, and the local API never see it. Off, no Accessibility
call and no thread start, a capture finishing after the lab was turned off
sends nothing, and the rewrite prompt is byte for byte what it was. A terminal
exposes its scrollback through the same text field as any editor, so while the
lab is on, nearby terminal output — including secrets printed in the shell,
such as tokens from a command just run — can go with that dictation (VibeHex
cuts the shapes it knows, below). A
cancelled capture discards its late read, and only one read runs at a time.
With OpenCode, that text goes to the mode's OpenCode model, which may be a
cloud provider.
Checks:
`dictation::caret_text` tests (a cancelled capture leaves no stale text, one
read at a time, a capture whose lab turned off sends nothing, an empty read is
no context, and the unit window's head/tail, lone-surrogate edges, and real
U+FFFD); `dictation::caret_prompt` tests
(the section and its replace note, empty parts omitted, tag names in field
text made inert); the golden
`a_prompt_without_caret_text_is_byte_for_byte_todays_prompt`, plus
`caret_text_joins_the_prompt_ahead_of_the_transcript` and
`empty_caret_parts_leave_no_tags_and_typed_text_reads_none`
([processor.rs](../../src/dictation/processor.rs));
`cursor_context_is_its_own_switch_and_macos_only` in [labs.rs](../../src/labs.rs);
and the Labs card tests in `rune_ui/tests/panes.rs`. Not observed: a real Mac
reading a real text field, or a dictated word corrected by the text around the
cursor; the Accessibility function itself has no host test here.

VibeHex: the text reaches every cleanup engine, the built-in model, the
person's own server, Codex, and OpenRouter as well as OpenCode
(`dictation::caret_prompt::cleanup`). The owner's rule (2026-11-16): a lab
that is on works with whatever cleanup engine is chosen, the card and the
guide say when that is a cloud engine, and there is no separate consent
switch; to keep the text on this Mac, run cleanup here. `Nearby::new` gives
the text to the cleanup whenever the lab is on (typed text never). Known key
and token shapes are cut out in the reader thread, before the read is handed
over, so the dictation's context never holds them
(`dictation::caret_prompt::secrets::cut_from`, called beside upstream's send
in `CaretTextRead::start`): PEM private key blocks (OPENSSH, RSA, EC, DSA, PGP
and the plain kind; a BEGIN with no END is cut to the end of the text, an END
with no BEGIN from its start), SSH key material after its type, provider
tokens by prefix (`sk-`, `sk-ant-`, `sk-or-`, `ghp_`/`gho_`/`ghu_`/`ghs_`/`ghr_`,
`github_pat_`, `glpat-`, `xox[abprs]-`, `AKIA`/`ASIA`, `AIza`, `hf_`, `npm_`,
`pypi-`, Stripe's `sk_`/`rk_`/`pk_` live and test keys), JSON Web Tokens,
`Authorization:` Bearer/Basic/token values and a long `Bearer` token, a
password in a URL (scheme, user and host kept), the value assigned to a name
holding password, passwd, passphrase, secret, token, credentials, api key,
access key or private key, or having `pass` or `pwd` as a whole word of it or
ending in `_key` (`DB_PASS`, `ADMIN_PWD`, `STRIPE_KEY`; quoted values always;
unquoted ones with a digit or a symbol, so `password: String` and
`tests passed: 12` stay), and runs of 40 or more base64 characters with
at least three digits and few `-`, `_` or `/`, or 32 or more hex characters
with letters and digits (so a git hash is cut too). Each becomes
`[removed]`. It is best effort: anything else near the cursor may be sent.
The patterns are `regex` ones (linear time), compiled once, over at most a few
KB. Terminals are read like any other app. On the fork's engines the section
leads the transcript's part of `prompt_parts` (`section_in`), the user message
of a chat server and Codex's input, never the system message or Codex's base
instructions: the text is another app's and may hold anything, so it sits
with the material to transform, below the instructions that say never to
follow it. `prompt` joins the same two parts, so Hex's OpenCode prompt is byte
for byte what it was, with and without the text. A long dictation cleaned in
pieces (`cleanup_pieces::Piece`) gives its first piece the text before the
cursor and the selection, its last the text after the cursor, and a piece
between them none; a one-piece dictation gets all of it. A built-in model
(`Provider::Local`) gets less (`part`): the last 300 characters before the
cursor, from a word's start, the selection, and none of the text after the
cursor, because beside a two-word transcript Gemma 4 E4B returned the text
after the cursor in place of what was said (the owner's dictations of
2026-11-16). Whatever the engine, an answer that repeats the nearby text is
caught in code (`caret_prompt::echo`: a run of four words that stand together
near the cursor and were not said that way, in an answer three or more words
longer than its transcript, or a run of eight whatever the lengths) and the
piece is asked again without the nearby text (`Nearby::asked`), so the
dictation is still cleaned up; only a count is logged. The dictation's History
entry keeps the text as read (after the cut), what cleanup was given of it
(`all`, a built-in model's `part`, or `nothing`) and whether it was asked again
(`Nearby::given`; README.md › History, What VibeHex read): kept on this Mac,
removed with the entry, sent nowhere by being kept. The card
(`rune_ui/labs/cursor_context.rs`) shows, while the lab is on, one muted line
naming where the text goes with the engine chosen now (`destination`,
`chosen(settings)`): "…stays on this Mac" for the built-in model or an own
server at `localhost`, 127.x or ::1 (`cleanup_server::is_loopback`); "…is sent
to Codex / OpenRouter / your server at <host> with each dictation"; OpenCode's
model, "which may be a cloud provider"; "Nothing reads it now: AI cleanup is
off" while no mode cleans up (`cleanup_server::cleans_up`), or "…your server
has no address". The card's own note says only that password fields are never
read. Assistant may turn the lab on like any other. Checks: the tests in
[dictation/caret_prompt/secrets.rs](../../src/dictation/caret_prompt/secrets.rs)
(each shape, a cut-off key block at either end, every part of the read, and
prose, code, paths and Russian text left alone and borrowed), in
[dictation/caret_prompt/cleanup.rs](../../src/dictation/caret_prompt/cleanup.rs)
(each engine's destination with loopback and other addresses, the lab alone
deciding, the pieces rule, typed text),
`the_first_and_last_pieces_know_they_border_the_whole` in
[dictation/cleanup_pieces.rs](../../src/dictation/cleanup_pieces.rs),
`caret_text_leads_the_transcript_part_on_the_forks_engines` and
`a_long_dictations_pieces_carry_the_text_they_border` in
[dictation/processor.rs](../../src/dictation/processor.rs),
`the_nearby_text_lab_is_not_hidden` in [labs/vibehex.rs](../../src/labs/vibehex.rs),
`the_nearby_texts_removed_cloud_switch_is_no_key` in
[control/settings.rs](../../src/control/settings.rs), the card's lines in
[rune_ui/labs/cursor_context.rs](../../src/rune_ui/labs/cursor_context.rs), and
the window test in `rune_ui/tests/cursor_context.rs` (Linux). Not observed: a
real engine answering with the nearby text, or a real terminal's scrollback
read and cut.

## Stop shortcut

Stop shortcut (`stop-shortcut`, macOS): start with one key, finish with
another, such as Right ⌥ to start and Return to finish so the text appears
where you were typing. While on, General shows a "Stop shortcut" recorder
under Shortcut, Return by default (`stop_hotkey`, also `hex settings set
stop_hotkey return`); unlike the other shortcuts its recorder takes a key
alone, and its Reset, shown while the key is another, puts Return back. It is
refused when it shares a key with another VibeHex shortcut, and the others' checks count it while the
toggle is on. The gate is `AppSettings::active_stop_hotkey`: only on macOS,
with the toggle on and no overlap, does `RuntimeHotkeys::stop` carry it.

```ts
A shortcut's recording runs (Hold, Toggle, double-tap lock, second or raw shortcut)
├── Return                        -> Finish: transcribed and pasted, as a release would be
├── Return, its modifiers held    -> Finish (hold Right ⌥, press Return), never a chord discard
├── Shift-Return, any other key   -> what it did before (a chord in Hold, nothing once locked)
└── the shortcut itself           -> still finishes too
Idle, or a programmatic dictation -> Return is the app's, untouched
```

The stop key comes before Hex's own rules for Return and Escape during a
held capture (`dictate.held-return`), which
apply while the toggle is off. With Labs › YOLO mode on, a dictation the stop
key finishes follows YOLO mode's rule as the shortcut's would: in one of
its chosen apps, if any, it is pasted and sent with Return (since Hex 3.5
every dictation is sent, with no length threshold), and an Escape just after
pastes it without sending. No check drives
the two labs together.

Each shortcut machine (`suppression/hotkey.rs`) finishes on
`RuntimeHotkey::matches_key_press_beside`, which reads the press without the
held shortcut's own modifiers. The session tap keeps the key, down and up,
from the app in front only while the listener arms the recording keys
(`InputMonitor::set_takes_cancel`, the same arming as Toggle's cancel), and
the HID tap never reports it as chord evidence, so it can't discard a hold
before its session event finishes it. The finish keeps audio through the
Return press plus the release tail, as a locked press's does. Off, nothing
is matched, suppressed, or checked for it, and Hex is unchanged. Checks:
`suppression::tests::stop_shortcut` (Toggle with Right ⌥, Hold with Right ⌥
held, a double-tap lock, off and Shift-Return, the tap's arming, chord
evidence) and `the_stop_shortcut_needs_its_lab_and_its_own_keys` in
[app_settings.rs](../../src/app_settings.rs). Not yet observed: a real Mac
pressing Return into a chat app; the recorder row has no golden (macOS
builds only).

```ts
Labs > Stop shortcut (macOS, off)
  -> General shows "Stop shortcut" under Shortcut (Return by default, restorable)
  -> while a shortcut's recording runs, in any mode: Return -> Finish -> pastes
     (also with the held shortcut's own modifiers down: hold Right ⌥, press Return)
  -> VibeHex takes Return from the app only then; idle it is the app's
  -> with Labs > YOLO mode on, the dictation is pasted and sent, whichever key
     finished it
```

## Clean up on your own server and the other VibeHex labs

Clean up on your own server (`ai-cleanup-server`, every OS): dictation cleanup like Pipit's, on OpenRouter or
the person's own OpenAI-compatible server, such as LM Studio or Ollama, so
OpenCode needn't run.

```ts
Output › AI cleanup (only while the toggle is on)   // labs.ai-cleanup-server
├── Clean up with AI -> switch for Global's rewrite (default_mode.post_processing.enabled)
├── Runs on -> OpenCode | OpenRouter | Codex | Your own | Built in (macOS)   (dictation_processing.server.runs_on)
│   ├── OpenCode -> no further rows; rewriting is exactly as without the toggle
│   ├── Codex -> no URL, Model field, or key rows; instead (codex_cleanup, loaded on its own
│   │   thread while Output shows Codex; Check again asks again):
│   │   ├── Codex -> "Looking for Codex…" | "Not found. … install it with brew install codex
│   │   │   (npm install -g @openai/codex off macOS), then sign in once" + Copy command, Check again
│   │   │   | "Not signed in. …" + Sign in with ChatGPT (opens the page Codex's account/login/start
│   │   │   gives; the status is asked again every 3 s for 5 minutes) | "Codex 0.164.0. Signed in
│   │   │   with ChatGPT Pro as …" + Test | "Answered in 6.2 s" | the error
│   │   ├── Model -> select of Codex's model/list (hidden ones left out), the chosen one's
│   │   │   description under it; empty is Codex's default (dictation_processing.server.codex_model)
│   │   ├── Reasoning -> Low | Medium | High (codex_effort; empty reads as Low)
│   │   ├── Wait for Codex -> 30 s | 1 min | 2 min (codex_wait_seconds; 0 reads as 60): a dictation's
│   │   │   cleanup on Codex waits this long instead of the mode's deadline, then pastes as heard
│   │   ├── Plan usage (ChatGPT sign-in only) -> each account/rateLimits/read window: "5 hours 23%",
│   │   │   "This week 41%"; reached -> "The limit is reached. Until it resets, dictations paste as heard"
│   │   └── under the card: "Codex gets only the dictation and your instructions: no tools, no
│   │       files, no commands. Nothing lands in its history."
│   └── Built in -> no URL, Model, or key rows; instead:
│       ├── Built in -> "Download a model below" | "Loads when you dictate" | "Loading the model…" | "Loaded"; Test once one is downloaded
│       │   while loading, Test hides and only the model's own row shows "Loading 45%",
│       │   an estimate (engine::load_progress; llama-server reports none) from its last
│       │   load (`<id>.load-ms` beside the models; else 1 s + its size at 1.5 GB/s),
│       │   linear to 90% then creeping, never past 99% until it answers; Cleanup
│       │   progress's plate says "Loading the model…" meanwhile
│       └── one row per model: its name, then its file's in faint type
│           (gemma-4-E4B-it-GGUF, the repository without its owner); Speed and Quality
│           as five-segment meters (green, blue; the rating's word only to a screen
│           reader); tags for the quantization, its bits, and size (Q4_K_M, 4-bit,
│           5.0 GB), then the publisher, its licence on hover -> Download | progress + Cancel |
│           Use (dictation_processing.server.local_model), which loads the model at
│           once (engine::warm; a choice made while another loads, once it is done):
│           "Loading 45%" in its place while it loads (engine::load_progress), then
│           a green "✓ In use" pill; a trash button asks first (Cancel | "Delete
│           3.1 GB"); a failure replaces the meters and tags. The meters show
│           LocalModel::speed/quality (1–5), no machine-dependent numbers: E2B 5 and 3
│           (≈93 tok/s; 36 of 44 misheard vocabulary forms written as terms), Qwen3
│           4B 4 and 4 (≈61 tok/s; 37), E4B 3 and 5 (≈47 tok/s; 40), measured on an
│           M-series Mac
├── <server name> -> "Not tested   host" | "Testing…" | "Connected (0.8 s)" | the error; Test
│   sends one short request on its own thread (30 s), a changed server forgets the result
├── URL (Your own) -> field + Save; Fill in LM Studio (http://127.0.0.1:1234/v1) | Ollama
│   (http://127.0.0.1:11434/v1); anything but http(s) is refused
├── Model -> field + Save: openrouter_model or custom_model, as the server names it;
│   ⌄ beside it opens the server's models, searchable by id and name; choosing one saves it
│   ├── GET {url}/models on its own thread (15 s) while Output shows, again when the
│   │   server or a saved key changes: LM Studio's downloaded models, Ollama's pulled
│   │   ones, OpenRouter's catalog (no key needed); embedding and non-text models left out
│   ├── Loaded -> "Type one, or choose from N" under Model
│   └── Loading -> a disabled "Loading models…"; failed -> "Try again" with the reason
├── API key -> secure field + Save, Remove once saved; never read back into the field
│   ├── Saved -> "Saved outside settings.json"
│   ├── OpenRouter, none -> "Required"; Your own, none -> "Not needed for LM Studio or Ollama"
│   └── Kept in the login keychain (macOS) or Credential Manager (Windows) as
│       "Hex AI cleanup" / openrouter|custom; Linux, or a store that refuses, uses the
│       owner-only ai-cleanup-keys.json in Hex's data folder
└── Custom instructions -> Global's prompt (default_mode.post_processing.prompt) + Save
Output › Every dictation -> the rewrite step reads "Rewrite with <server name>", the model under it
```

The gate is `labs::ai_cleanup_server()`, read as each dictation's rewrite
starts in `processor::Profiles::process_cancellable` through
`dictation::cleanup_server::active()`: with it on and Runs on set to
OpenRouter or Your own, the rewrite goes to `cleanup_server::generate` instead
of OpenCode. The prompt is the same (`processor::prompt_parts`): protocol,
the mode's instructions, the vocabulary with its "sounds like" spellings, and
the app, as the system message; the transcript as the user message. One
`POST {url}/chat/completions` with temperature 0; loopback URLs go through
`net::loopback_agent`, others through the system proxy. The mode's deadline,
cancellation, and fallback are unchanged: a refusal, timeout, or empty
answer pastes the corrected transcript and History records why.

Every AI cleanup (OpenCode or a server, Labs or not) runs in pieces
(`dictation::cleanup_pieces`): the corrected transcript is cut into pieces
of at most about 400 words (about three minutes of speech), each after a
sentence's end (`.`, `!`, `?`, `…`, closing quotes, or a line break), else
between words, and the pieces join back into it exactly. Each piece is one
request with the full prompt and the mode's deadline, so a dictation of any
length is cleaned and there is no limit on the whole; a short dictation is
one piece, as before. A failed piece keeps its transcribed text and the
others are still cleaned ("1 of 3 pieces kept as transcribed: …" in History);
when every piece fails the reason is the first one's. Each piece's answer
then passes the vocabulary guard, which undoes a Vocabulary term the piece's
heard words don't support ([vocabulary.md](vocabulary.md), `vocabulary.guard`). Measured with Gemma 4
E2B built in, 2,462 words of the owner's own dictations (about 24 minutes)
took 7 pieces of 4–10 s each, 48 s in all, and kept 2,444 words
(`cleans_a_long_dictation_in_pieces_on_a_live_server`, ignored: it needs a
running server). Checks: `pieces_join_back_into_the_text_and_end_at_sentences`,
`each_piece_is_cleaned_and_a_failed_one_keeps_its_text`,
`stopping_keeps_the_cleaned_pieces_and_the_rest_as_transcribed`.

Lower every app (`lower-every-app`, macOS 14.2+): "While dictating" set to
Mute or Lower audio sets the default output's volume, which macOS has none
of for a DisplayPort or HDMI display. With this lab on, Hex turns every
other app down itself on such an output, Podcasts, Yandex Music and the
browser too, with no command sent to the display.

```ts
Mute or Lower audio, the output has no volume   // audio/recording_environment/ducking.rs
├── Every app  labs.lower_every_app on and System Audio Recording granted
│              (turning the lab on asks; a dictation never does) ->
│              every_app.rs: a stereo global tap of every process but Hex's
│              own, muted while tapped, and a private aggregate device
│              (the output as its main sub-device, the tap drift-compensated)
│              that plays the tap back at the ramp's gain; the gain eases
│              every sample (about 10 ms), and tearing down waits up to
│              300 ms for it to reach full, so the apps take over at the same
│              loudness. Hex's own sounds are not in the tap
├── Players    else the playing Music or Spotify, by its own sound volume
│              over AppleScript (players.rs)
└── Nothing    else nothing is lowered, and the log says so
// checks: interleaved_stereo_plays_into_two_mono_buffers_at_the_eased_gain,
// no_input_leaves_the_output_silent (every_app.rs); constructed buffers,
// not a live tap: whether starting and ending the tap clicks, and whether a
// meeting recording during a dictation keeps the other apps' sound, are
// unobserved
```

Cleanup progress (`cleanup-progress`, macOS): while a cleanup will plainly
take a while, a plate in the HUD's colours takes its place and shows how far
it is, with Paste now.

```ts
Cleanup worth showing, labs.cleanup_progress on   // rune_ui::cleanup_plate
├── When    cleanup_pieces::worth_showing: past 1.5 s with at least 2 s still to
│           go at its pace so far, or past 3 s while nothing says its pace (no
│           streamed answer yet, OpenCode); once shown it stays until the end,
│           so a one-minute dictation's 2.4 s cleanup never flashes a plate
├── Plate   on the HUD's own spot (rune_hud::hud_center, its plate's centre) while
│           the HUD gives way (rune_hud::give_way); while the HUD shows again for a
│           new capture (rune_hud::hud_shown), just below it where Live text's
│           would be (rune_hud::live_text_place), back up once it hides; always
│           below in a notch island or with the HUD set to Hidden:
│           "Cleaning up" ⠿⠿⠿⠶⠶⠶ 44% [Paste now], black like the HUD in either
│           appearance, its 40 × 9 dots lit up to the progress (the count of
│           pieces done is gone: it read 1/2 until a two-piece cleanup ended)
├── Progress -> pieces done, plus how much of the current piece's answer has
│   arrived: with the toggle on, server requests ask for a streamed answer
│   (`stream: true`, read event by event in cleanup_server::read_events), the
│   characters so far against the piece's (at most 95% of it); OpenCode's
│   answer isn't streamed, so its bar moves a piece at a time
├── Paste now -> ends the piece in progress and pastes the pieces already
│   cleaned, then the rest as transcribed (cleanup_pieces::paste_now); the
│   job then finishes as usual (transformations, History, Paste Last)
└── The cleanup ends -> the plate hides; the HUD shows again at the next capture
```

The HUD stays click-through; only the plate takes a click, and as a
nonactivating overlay it never takes focus, so the paste lands in the app
dictated into. Off, nothing is streamed or reported and no plate exists on
screen. Checks: `the_plate_fits_its_overlay_with_its_dots_and_paste_now`,
`only_a_cleanup_with_a_while_to_go_shows`,
`a_streamed_answer_reads_whole_and_reports_its_length`. Observed: the first plate in a running Hex (0/2, then 1/2 through a
5.8-minute dictation, the HUD above it); not yet observed: this plate. Reasoning a
server leaves in the answer (`<think>…</think>`, Gemma 4's `…<channel|>`,
gpt-oss's final channel) and a fence around the whole answer are dropped.
A managed `opencode_processing` lock turns this rewrite off too. Keys:
`hex settings set dictation_processing.server.runs_on custom`, `.url`,
`.openrouter_model`, `.custom_model`; `.openrouter_api_key` and
`.custom_api_key` save a key (`none` removes it) and read back only `set` or
`unset`. Not built: per-mode servers.

Codex (`runs_on` `codex`, every OS) answers through the Codex CLI already
installed and signed in on the computer, on the person's ChatGPT plan
([cleanup_server/codex.rs](../../src/dictation/cleanup_server/codex.rs)). Hex
finds `codex` on `PATH`, then in Homebrew's, npm's, Bun's, Volta's, and nvm's
folders, and starts `codex app-server` on first use with the executable's own
folder first on the child's `PATH` (npm's `codex` is a Node script). It speaks
the app-server's JSON-RPC over stdin and stdout and keeps the process warm
for 10 minutes after its last request. Each rewrite is one ephemeral thread
(`approvalPolicy` never, `sandbox` read-only, an empty `codex` folder in Hex's
data folder as its `cwd`) whose base instructions are the system message,
then one turn with the transcript block and the chosen effort; the answer
streams from `item/agentMessage/delta` and ends at `turn/completed`, and the
thread is unsubscribed after. Hex's process overrides the person's
`~/.codex/config.toml` with `-c` (`cleanup_server::isolation`): no `notify`
command, project instructions, or web search, and hooks, memories, apps,
plugins, multi-agent, shell, computer and browser use, image generation and
reading, goals, and the code-mode host off (Assistant's answers with Web on
run on a second app-server with web search and code mode on). Their MCP
servers are turned off by name, since
Codex merges `-c` into their config and `mcp_servers={}` removes nothing: each
start passes `mcp_servers={"<name>"={enabled=false},…}` for the servers it
knows of, then asks the running process `config/read` (every layer merged) and
starts again while one is still on; MCP servers start only with a thread, so
none runs in between, and a Codex without `config/read` doesn't start for Hex.
`the_persons_mcp_servers_never_start` (ignored; no model call) checks it on the
installed Codex. Codex asks no approvals in that setup; any server request it sends
is refused. Cancellation and the mode's deadline send `turn/interrupt` and
paste the corrected transcript, as for any server. A usage limit reads "your
ChatGPT plan's Codex limit is reached". Measured in the owner's Codex 0.164 on
a Pro plan: a warm thread starts in 0.07 s, a short dictation answers in 5 to
19 s on GPT-6-Luna or GPT-6.1-Sol at Low (Fast tier no quicker), so a
dictation on Codex waits `codex_wait_seconds` (60 by default) instead of the
mode's deadline (`cleanup_server::codex_wait`).
`answers_on_the_installed_codex` (ignored; needs Codex signed in) checks the
status, a streamed answer, and an immediate cancel. Keys:
`dictation_processing.server.codex_model`, `.codex_effort`,
`.codex_wait_seconds`.

Built in (macOS app only; `runs_on` `local`) runs a model Hex downloads
itself, with no LM Studio or Ollama. The offered models are pinned in
[cleanup_server/local_models.rs](../../src/dictation/cleanup_server/local_models.rs)
by Hugging Face commit, size, and SHA-256: Qwen3 4B Instruct 2507 (2.5 GB,
recommended), Gemma 4 E4B (5.0 GB), and Gemma 4 E2B (3.1 GB), each Q4_K_M
GGUF by Unsloth, Apache 2.0. A download resumes from `<file>.partial` in
`<support>/cleanup-models/` and only a file whose size and SHA-256 match is
moved into place; Delete stops the engine if it runs that model. The engine
([cleanup_server/engine.rs](../../src/dictation/cleanup_server/engine.rs)) is
llama.cpp's `llama-server` (build b11960, pinned by SHA-256 in
`scripts/build-app.sh`), bundled beside `hex` with its libraries in
`Contents/Frameworks`. Hex starts it on 127.0.0.1, a free port, a random key,
`--offline`, no web UI, `--reasoning off` (Gemma 4 answers without
thinking), every layer on Metal, and an 8,192-token context;
it loads when a dictation's shortcut goes down (or the first rewrite or Test
asks), is ready once `/health` answers (at most 120 s), serves rewrites
through the same `generate` as Your own, unloads after 15 minutes without a
rewrite, and stops when Hex quits; a server left by a crashed Hex is stopped
at the next start through its pid file. A rewrite that comes while the model
still loads waits within the mode's deadline, then falls back as any server
does. `hex settings set dictation_processing.server.local_model
gemma-4-e2b-it` picks a model (only the listed ids). Checks:
`every_model_is_pinned_and_unique`, `only_a_matching_file_is_moved_into_place`,
`the_server_listens_on_loopback_offline_without_its_web_ui`,
`keys_are_random_and_ports_free`; `validate-app.sh` requires `llama-server`,
its rpath, and its libraries; scene `output-ai-cleanup-local` (no golden).
Not yet observed: a download, the engine loading, or a rewrite in a running
Hex; Gemma 4 on this llama.cpp build.

Checks: `dictation::cleanup_server::tests` (chat
messages and key, no key for a local server, refusals, empty answers,
deadline and cancellation, reasoning and fences, the toggle choosing the
server, the model list's GET and refusal),
`a_listing_keeps_chat_models_in_order_and_names_them` in
[cleanup_server/models.rs](../../src/dictation/cleanup_server/models.rs),
`the_key_file_is_owner_only_and_forgets_removed_keys`,
`prompt_parts_split_instructions_from_the_transcript_and_join_back` in
[dictation/processor.rs](../../src/dictation/processor.rs),
`cleanup_server_settings_validate_and_keys_never_show` in
[control/settings.rs](../../src/control/settings.rs); scene
`output-ai-cleanup` (no golden). `rewrites_on_a_live_server` (ignored; run
with `HEX_E2E_CLEANUP_URL` and `HEX_E2E_CLEANUP_MODEL`) passed on macOS on
2026-11-03 against LM Studio with `gemma-4-e4b-it-mlx@4bit` (1.8 s) and
`google/gemma-4-e4b` (8 s, reasoning in the answer). Not yet observed: a
dictation in a running Hex, OpenRouter, Windows' Credential Manager, a key
saved from the window, or a Linux build.

Russian vibe-coding presets, built from a person's real post-processed
dictations, live in [docs/vocabulary/](../vocabulary/): Custom instructions
(`cleanup-instructions-ru.txt`, for `default_mode.post_processing.prompt`),
safe word fixes for the mode's replacements (`replacements-ru.json`: «тот
есть» → «то есть», «у тебе» → «у тебя», …), and the vocabulary list. The
ignored `russian_cleanup_cases` in
[dictation/processor.rs](../../src/dictation/processor.rs) applies all three
to the transcripts in `cleanup-eval-ru.txt` and checks what each answer must
and must not contain (`cargo test --bin hex russian_cleanup_cases -- --ignored
--nocapture`, with the two variables above; nextest's 30 s timeout stops it).
On 2026-11-03 against LM Studio with `gemma-4-e4b-it-mlx@4bit` it passed 62 of
65 checks over 27 transcripts, 3.4 s each. Known miss: «а есть я выделяю…,
тот внизу» stays unfixed (should be «если… то»), and that answer dropped a
word.

Vocabulary text view (`vocabulary-paste-list`, setting
`labs.vocabulary_paste_list`, both kept from its first name, Paste
vocabulary as a list; every OS; its row shows under Clean up on your own
server): the Vocabulary sheet gains Text view, which shows the whole list as
text to paste, fix, or delete many terms at once, and Save makes the list
exactly that text. The behaviour is in [vocabulary.md](vocabulary.md); the
gate is the toggle itself, checked where the button shows and again when it
is pressed. `dictation::vocabulary::to_list` writes the text and
`parse_list` reads it back. The list Russian vibe coding adds, as text to paste, is
[docs/vocabulary/vibe-coding-ru.txt](../vocabulary/vibe-coding-ru.txt),
written by `scripts/export-preset` from the preset.
Checks: `a_pasted_list_reads_terms_and_spellings_per_line`,
`a_list_written_as_text_reads_back_the_same`, and
`the_vibe_coding_starter_list_fits` in
[dictation/vocabulary.rs](../../src/dictation/vocabulary.rs),
`text_view_saves_the_list_it_shows`,
`leaving_text_view_without_save_keeps_the_list`, and
`an_emptied_text_view_saves_no_terms` in
[rune_ui/vocabulary.rs](../../src/rune_ui/vocabulary.rs); scenes
`mac-settings-vocabulary-text` (the Russian starter list, no golden) and
`mac-settings-vocabulary-text-en` (English developer terms, golden). Not yet
observed: Text view in a running Hex.

Add to vocabulary from a selection (`vocabulary-quick-add`, macOS): turn a
misheard word into a Vocabulary entry where it was misheard.

```ts
⌥⇧A (vocabulary_add_hotkey; General › Output while on, rebindable)
├── Modifiers alone (Right Control) -> suppression::ModifierTap: fires when exactly those
│               modifiers, sides included, go down and all come up within 600 ms with no
│               key, click, or other modifier between, so ⌃C and holds keep working
├── Gate        labs::vocabulary_quick_add() where the listener handles the action, and
│               RuntimeHotkeys::vocabulary_add only while on (suppression::paste_action)
├── Selection   accessibility::selection: the focused element's AXSelectedText (Chromium
│               apps asked for their tree first), never the clipboard; else
│               paste::copy_selection: ⌘C, read, the clipboard put back (400 ms)
├── Card        rune_ui::vocabulary_card, a key-taking nonactivating overlay just below
│   │           the selection (AXBoundsForRange of AXSelectedTextRange), above it when
│   │           the screen ends first, at the pointer when the app gives no bounds, kept
│   │           on that screen's visible frame: Heard (the selection) and Should be
│   │           (focused; prefilled when Heard is already a term's spelling); its panel
│   │           is rune_ui/vocabulary/card.rs, shared with the window's scenes
│   ├── Cleaned   a word AI cleanup wrote ("Directus" for a heard "Динкдан"): Heard is
│   │             what transcription wrote there, Should be the selection, and the card
│   │             says "AI cleanup wrote it as …" (dictation::heard_before: the newest 100
│   │             History entries, transcript and cleaned text aligned word by word;
│   │             the entry whose words around the selection match, read through
│   │             AXStringForRange, else the newest whose spelling Vocabulary lacks)
│   ├── Add / Return -> saved as `hex vocabulary add` does (term + Heard as a spelling),
│   │       Runtime ReloadSettings; then, where the selection is editable, pasted over
│   │       (paste::paste_over_selection: ⌘V, the clipboard put back after 500 ms
│   │       unless something newer replaced it; typed into Chromium 155/156)
│   │   ├── Editable  a text role (AXTextField/TextArea/ComboBox/SearchField) or a
│   │   │             settable AXSelectedText/AXValue, else the app's ⌘X menu item
│   │   │             (accessibility::can_cut, found by its shortcut, so any language)
│   │   │             enabled, asked while the app is still in front; a sent message
│   │   │             or a terminal keeps its text and the card says so before Add
│   │   └── Guards    the app back in front (activated if Hex kept the keys, 1 s at
│   │                 most) and, read through Accessibility, the same element with the
│   │                 same text selected; otherwise nothing is pasted
│   └── Cancel, Escape, or a click into another app -> closes, nothing saved
└── Nothing selected -> the card opens with Heard empty and focused
```

Checks: `the_vocabulary_shortcut_needs_its_lab_and_its_own_keys` in
[app_settings.rs](../../src/app_settings.rs), `a_listed_spelling_or_term_finds_its_term` and `the_card_sits_by_its_selection`
in [rune_ui/vocabulary_card.rs](../../src/rune_ui/vocabulary_card.rs), the alignment and the entry's choice in
[dictation/heard_before.rs](../../src/dictation/heard_before.rs), the taps in
[suppression/modifier_tap.rs](../../src/suppression/modifier_tap.rs). Scenes
`vocabulary-card` (Should be empty and focused), `vocabulary-card-filled`, and
`vocabulary-card-cleanup` hold the card's panel in the window on its backdrop
(goldens for the last two), so every OS renders it; Add and Cancel close it
there with nothing saved. Observed: AXSelectedText alone was settable almost nowhere (three tries,
all `replaceable=false`), hence the paste, as AliceMate does. Not yet
observed: the paste replacement in a running Hex across native, Chromium,
and terminal apps. Observed against the real History: "Directus", "Claude
Code", and "Labs" found "Директус", "плод код", and "лэб"; the choice by
surrounding words is not yet observed in a running Hex.

Russian vibe coding (`russian-vibe-coding`, every OS) is a preset, not a
runtime gate: turning it on (the row, `hex labs on`, or
`hex settings set labs.russian_vibe_coding true`) writes
the owner's Vocabulary ([presets/deniskey.json](../../presets/deniskey.json),
the 91 terms "Set me up like Denis" offers, read from the one file so the
two can't differ) and [docs/vocabulary/](../vocabulary/)'s word fixes and
instructions into the person's own settings once, through
`dictation::presets::russian_vibe_coding`:

```ts
on
├── presets/deniskey.json     its Vocabulary merged into the shared vocabulary (new terms and spellings only)
├── replacements-ru.json      added to Global's word fixes, unless a fix for the same phrase exists
├── cleanup-instructions-ru.txt  Global's instructions: replaces Hex's default prompt, else appended once
├── Global's Clean up with AI    on (it runs where Output says: OpenCode, Codex, OpenRouter, your server, or built in)
└── Labs it builds on            every other starred Lab but Stop shortcut on (meeting notes always read the vocabulary)
off
├── vocabulary entries and fixes exactly as the preset wrote them are removed; edited ones stay
│   (also an entry exactly as the earlier 80-term list wrote it, through 3.3.0:
│   src/dictation/presets/starter-through-3.3.0.txt)
├── instructions: only the preset's text is removed; if nothing else was there, Hex's default
│   prompt returns and Clean up with AI turns off
└── the Labs it turned on stay on (a server or key set up there is the person's own)
```

Everything it writes stays editable in Vocabulary and Output. The managed
Labs lock turns only the switch off and leaves what was written. Checks:
`turning_it_on_then_off_leaves_a_fresh_install_as_it_was`,
`it_keeps_what_the_person_wrote_and_changed`,
`the_starter_list_is_the_presets_vocabulary`,
`the_list_it_wrote_before_is_still_taken_back`,
`both_lists_side_by_side_are_taken_back`, and `the_preset_files_load` in
[dictation/presets.rs](../../src/dictation/presets.rs);
`the_russian_vibe_coding_lab_writes_its_preset_once_and_takes_it_back` in
[control/settings.rs](../../src/control/settings.rs). Not yet observed: the
row flipped in a running Hex.

## Cloud speech model (OpenAI gpt-transcribe)

A regular choice beside the local models, not a Labs switch: the owner's
decision of 2026-12-01 overrode the Labs rule for it. macOS only
(`platform::Capabilities::cloud_speech`; Linux and Windows hold one local
GGUF model in their engine). The fork's code is `src/transcription/cloud.rs`
(runs and fallback), `cloud/request.rs` (the request, every OpenAI field
name in one place), `cloud/transcriber.rs` (macOS's transcriber),
`src/rune_ui/picker/cloud.rs` (the picker's section and General's rows),
`src/meeting/transcript/chunker.rs` (`ChunkSizes::CLOUD`, the meeting and
Files pieces), and `src/history/untranscribed.rs` with
`src/rune_ui/history/untranscribed.rs` (a failed dictation kept in History).

```ts
General › Speech model -> picker -> Cloud section (below the local models,  // VibeHex
│   both views; not in the first run's picker, not in Compare's columns)
├── OpenAI gpt-transcribe on a card of its own (layer_01 fill, hair border,
│   radius lg): a cloud tile, the name with Use or In use, the blurb, tags
│   "$0.0045 a minute", "Text arrives after you let go" and "Reads your
│   vocabulary" (accent), and an info icon before "Your audio goes to OpenAI,
│   with your vocabulary, the names read from the window and the recognition
│   prompt"
├── Use -> a key saved? choose it (`ChooseModel`, nothing downloads) : a
│   secure key field in the row -> Save and use -> keychain, then choose
├── Ready = the OpenAI key is saved (`models::is_installed`, ModelRuntime::Cloud)
└── General, while it is chosen: OpenAI API key (Save / Remove, never shown)
    and Recognition prompt (switch + text, off by default, prefilled in
    Russian: software talk keeps English names in Latin letters)

A clip (dictation, a Files file, a meeting chunk, a local API request)
├── process.log: "sending a clip to OpenAI gpt-transcribe" with audio_ms,
│   keywords, prompt_chars and language (counts only, never the words or the
│   key), then "OpenAI gpt-transcribe answered" with answer_ms
├── POST https://api.openai.com/v1/audio/transcriptions, multipart:
│   model=gpt-transcribe, response_format=json, file=audio.wav (16 kHz mono
│   16-bit), prompt (when on, secrets cut, 600 characters at most),
│   keywords[] (the vocabulary terms the run hears, same rule as a local
│   model that reads them as a hint; a dictation's window names with
│   Enhanced screen vocabulary on; nothing shaped like a key, nothing with
│   < > or a line break; 160 terms, 4,000 characters), languages[] (the
│   dictation language unless Auto, two-letter codes only)
├── More than ten minutes -> pieces cut at the quietest point (the GGUF
│   chunker, `gguf_session::chunk_ranges`), silent pieces skipped, texts joined
├── Meetings (rolling and final) and Files: pieces of about 30 s instead of a
│   local model's 3-10 s chunks with 2 s overlaps, which OpenAI would bill
│   twice (the owner's decision of 2026-12-01; `ChunkSizes::for_selection`):
│   the first pause after 30 s ends one, pauses before 20 s are ignored, and
│   with no pause a piece is cut at 40 s, the next repeating its last 1 s.
│   The in-call transcript updates about every 30 s; Files' progress moves
│   in the same steps. Local models keep their chunks exactly
├── No live text, no pause chunks, no timings (a meeting keeps a chunk's text
│   over the chunk)
└── Failure (no key, no network, HTTP error, timeout: 20 s + a quarter of the
    audio, 4 min at most). HTTP 429 that names credits, quota or billing is
    said as "your OpenAI account has no credits left, add some at
    platform.openai.com/settings/organization/billing"; others as OpenAI said
    ├── a downloaded local model stands in (the recent choices newest first,
    │   then the picker's order; one that speaks the language before one that
    │   doesn't), loaded once and kept until a request
    │   works again; the HUD's notice says "OpenAI couldn't transcribe it, so
    │   <model> did: <why>" and History's Speech model line names the model
    │   and why (`HistoryRead::cloud_fallback`)
    └── none downloaded (or it failed too) -> the dictation is kept in
        History with no text (below), and the HUD notice says why and "The
        recording is kept in History." even with Labs › Failure notices off
        (History Off keeps nothing, and the notice says only why)

A dictation kept with no text (`history::untranscribed`; the owner's decision
of 2026-12-01)
├── While the cloud model runs, the dictation holds its audio in memory
│   (`untranscribed::Pending`, not for the local API's service target); the
│   output worker records it only for the cloud failure above (an error
│   that starts with `cloud::FAILURE`), never for any other
├── Entry: the dictation's kind and app, empty text, Speech model "OpenAI
│   gpt-transcribe", the failure in `read.untranscribed`, and its audio in
│   `history-audio/<id>.wav` whatever Labs › Keep recordings says; the
│   recordings' 512 MB cap passes it by, and it leaves with the entry
│   (Delete, Clear all, retention)
├── History's row: "Not transcribed" over its kind and app in danger ink, no
│   Copy. Its card: a danger panel "Not transcribed" with the reason,
│   Transcribe again (Secondary), "Runs <model>, the speech model chosen
│   now. The recording is kept until it is transcribed or deleted.", and
│   Application, Speech model, Recording; Delete… as any entry
├── Transcribe again -> the saved speech model on a worker: the cloud model
│   as a dictation runs it (a downloaded local model stands in and the
│   Speech model line says so), any other through `recordings::retranscribe`
│   -> text fills in the entry (raw and final, no AI cleanup, never pasted,
│   no blank earlier version); with Keep recordings off its audio goes at
│   that save, on it stays. No speech or a failure stays on the card as
│   "Could not transcribe again: <why>"
└── Elsewhere: Paste last and Copy recent skip it (no text); Dictation stats
    and the usage rollup leave it out; `hex history` prints "Not transcribed:
    <why>" and its JSON adds `untranscribed` with the reason and `recording`
    whatever Keep recordings says; `--grep` and `--search` never match the
    reason; Assistant's History reads (search, a cited dictation, usage)
    skip it (`untranscribed::transcribed_snapshot`). The local API and MCP
    serve no History
```

- The key is AI cleanup's OpenAI key (`cleanup_server::keys`, account
  `openai`): never in settings.json, the logs, the local API, or Assistant
  (`assistant::changes::catalog::NEVER`). `hex settings get openai_api_key`
  says set or unset; `hex settings set openai_api_key none` removes it. A
  refusal's message has the key cut out before it is logged or shown.
- Settings: `transcription.model openai_gpt_transcribe`,
  `cloud_speech.prompt_on`, `cloud_speech.prompt`.
- AI cleanup is unchanged and separate; it gained OpenAI as an engine (below).
- Checks: `transcription::cloud::tests` (the request against a loopback
  server, the key never in an error, pieces under 25 MB and in order,
  fallback and no fallback), `cloud::request::tests` (fields, keywords,
  prompt on and off, language), `control::settings::cloud_keys::tests`
  (settings and the key shown only as set), `rune_ui::live_text` (the
  notice), `an_account_with_no_credits_is_told_where_to_add_them`,
  `the_newest_recent_choice_stands_in_first`,
  `meeting::transcript::chunker::tests` (the cloud model's ~30 s pieces, a
  local model's chunks unchanged, the 40 s cut), `history::untranscribed::tests`
  (kept with its audio and Keep recordings off, filled in, its audio going or
  staying, only the cloud failure kept, never with History off, the
  recordings cap), `history_json_marks_a_dictation_kept_with_no_text`.
  Scenes: `picker-cloud`, `picker-cloud-in-use`, `picker-cloud-all`,
  `general-cloud`, `history-untranscribed` (golden in both themes).
- Checked live by the owner on 2026-12-01: an account with no credits fell
  back to the local model with HTTP 429, and after a top-up the dictations
  went to gpt-transcribe (History's Speech model line). The field names
  follow OpenAI's API reference and speech-to-text guide as read that day.

### AI cleanup on OpenAI API

Output › AI cleanup › Runs on › OpenAI API (named apart from
Codex, which also runs OpenAI's models; the server's name in the step and the
section label says the same): Chat Completions at
`https://api.openai.com/v1` with the same key, model
`dictation_processing.server.openai_model` (empty: `gpt-6-luna`), sent with
`reasoning_effort: none` and no temperature, which OpenAI's reasoning models
refuse. The model list shows OpenAI's chat models only. Files may choose it
as its engine (`openai`) once AI cleanup runs on it. With six engines the
Runs on choice sits under its title and description, on the title's rail,
instead of beside them. Scene: `output-ai-cleanup-openai`.

## The first run's model choice

Default behaviour, not a Labs switch (AGENTS.md › VibeHex
rules names the exception): Hex's first run downloaded a guessed model without
asking. VibeHex's model step opens a run that has no model; Hex's story
(the demo, the permissions, the practice) follows it.

```ts
Launch VibeHex, setup incomplete         // setup.tour
├── Choose a speech model -> the first page of a run with no model   // setup.model-choice
│   ├── Nothing downloads until Download is pressed: opening onboarding,
│   │   choosing a language, and selecting a row ask the service for nothing
│   ├── Dictation language -> a field with the app's recognition languages
│   │   (Auto included), preselected from the system's first preferred
│   │   language and changeable here; the pick's language is saved with it
│   ├── The models for that language -> the first three the picker lists for
│   │   it (`models::picker_models`), the recommended one first, selected,
│   │   each with the picker's badge (Recommended, Fewest wrong words,
│   │   Reads your vocabulary, Fastest), the picker's one line on it, and
│   │   the download's size. English -> Parakeet Unified English, Cohere
│   │   Transcribe, Whisper large-v3-turbo; Russian -> GigaAM v4, TinyASR,
│   │   Parakeet v3; Auto -> only models that detect it
│   │   TinyASR's size and line follow the language: only for Russian does
│   │   the line say it is tuned for IT terms, though Auto runs that file too
│   ├── Russian also offers Orukeet, fourth and with no badge (`ALSO_OFFERED`
│   │   in `model_choice.rs`): Russian's recommendation takes no vocabulary,
│   │   and Orukeet is what this fork's owner dictates Russian with English
│   │   terms on. That is his choice, not a measurement: the catalog never
│   │   recommends Orukeet, and Hex has not measured it. Its line here is
│   │   "A Parakeet v3 fine-tune, trained on many languages and accents"
│   │   (what its model card says), not the picker's count of the languages
│   │   its published figures are better in
│   ├── The lines say only what the catalog knows (Russian only, or how many
│   │   languages; reads your vocabulary). Nothing there says how a model
│   │   handles English terms inside other speech: Hex has not measured it
│   ├── Models found on this computer that speak the language follow as rows
│   │   ("On this computer"); five rows at most      // setup.found-choice
│   ├── One main button for the selected row: Download, Use this model (a
│   │   model already here), Continue (already started), Try again (failed)
│   │   └── Pressed -> the service prepares that model for that language, and
│   │       the story goes on at once: the demo, the permissions, with the
│   │       download's pill (model name, percent) on top. Only the practice
│   │       waits for the model (Almost ready, with Skip)
│   ├── All models… -> the full picker for the chosen language, above the
│   │   page. Its buttons say Choose: a model chosen there only becomes the
│   │   step's selected row, shown with its size, and Download on the step
│   │   starts it. Nothing downloads or is saved by choosing. A model that
│   │   does not speak the step's language brings its own, as its card says
│   ├── Back on the demo, permissions, and Almost ready returns to the list
│   │   with the download still running: × on its row cancels it (nothing is
│   │   chosen again), and Download on another row replaces it. A stopped
│   │   download is only ever `<file>.gguf.partial`, which no check counts as
│   │   installed; it is promoted only after its SHA-256 matches
│   ├── Continue without a model (quiet, from the start) // setup.without-model
│   │   ├── Stops whatever was downloading; the permissions are still asked
│   │   │   for; then records completion and closes onboarding
│   │   ├── Keeps the dictation language chosen on the step, so Settings and
│   │   │   the picker open on it: with no model here, the saved preselection
│   │   │   becomes that language's recommended model (English system,
│   │   │   Russian chosen -> GigaAM v4 for Russian, as a new install on a
│   │   │   Russian system starts), because the language alone could name a
│   │   │   model that does not speak it. A model already here stays and takes
│   │   │   the language only where it speaks it; a saved model file is never
│   │   │   rewritten. Only settings.json is written: no download starts, and
│   │   │   nothing is saved when the language was not changed. Check:
│   │   │   `continue_without_a_model_keeps_the_language_chosen_on_the_step`
│   │   ├── Settings › General's Speech model row says no model is installed
│   │   │   (with the download's error, if one failed), + Download + Add
│   │   │   model file…. Check: golden `onboarding-no-model`,
│   │   │   `onboarding_continue_without_model`
│   │   └── Also on Almost ready once the download failed, or stalled 30 s
│   │       without bytes, with every permission ready (#894)
│   ├── Failure -> the row says so and the button tries again; on Almost
│   │   ready, why in one line (a proxy or certificate, #894) + Use a model
│   │   file… + Try again
│   ├── The choice is remembered (`onboarding-model` beside the other
│   │   markers) until its model is installed: a launch that interrupts the
│   │   download (macOS's Quit & Reopen, a quit after onboarding closed)
│   │   goes on with it, and a run without a model stays without one. The
│   │   saved selection changes only when the service has the model ready,
│   │   or for the language kept by Continue without a model
│   ├── A run that opens with a model installed has no model step
│   ├── Default behaviour on every OS, not a Labs switch (AGENTS.md names the
│   │   exception): the old page downloaded a guessed model without asking
│   └── Change or delete the model later in Settings      // setup.delete-model
    ├── Set up with Assistant (Neutral, Assistant's face; only while Assistant
    │   shows, `assistant.enabled`, on every OS) -> everything Start does, then
    │   the window on Assistant, a new conversation, guided setup's round one
    │   showing; it needs no model (docs/features/assistant.md › Guided setup)
    │   Check: `rune_ui::assistant::invite_tests`
    └── Start using VibeHex (the main button) -> records completion once the
        permissions are ready and the model is here or on its way; closes onboarding
```

Files found on this computer, as rows of the model step (scenes
`onboarding-model-found`, `-downloading`, `-recommended`, `-back`):

```ts
Onboarding opens with no model -> the model step, and a scan  // setup.found-choice
├── The step never waits for the scan and downloads nothing by itself
│   (setup.model-choice, above): the language, the picker's
│   first three models for it (four for Russian, with Orukeet), one main
│   button, All models…, Continue without a model
└── Something compatible found -> rows after the offers, for the files that
    speak the chosen language (a catalog model by its languages, another
    file by its header's; Auto keeps every such file)
    ├── An offered model whose exact file (same SHA-256) is in the cache ->
    │   its own row says "On this computer" in place of its size (one row,
    │   never two), and the button says Use this model
    ├── Then each other found file -> its name and "On this computer"; a file
    │   that is no catalog model says "Not tested by VibeHex" under its name; no
    │   hashes, repositories, revisions, or compression. Only what this build
    │   offers (Hex's rule): a Parakeet Ultra file with its Labs switch off is
    │   never a row and never an offer
    ├── Selecting a row starts nothing. Use this model checks the file in
    │   place ("Checking…" on its row) and the story goes on with no download
    │   pill; Download on one of ours shows "Downloading… 42%" on its row and
    │   the pill on top. A later press on another row supersedes one still
    │   preparing
    ├── A pick that fails says so on its row, and the button tries again.
    │   Hex's rule for a pick that can't run (an import that is gone, a model
    │   its Labs switch hides): it never reads as a download; the tour marks
    │   it failed and the pick clears (tour.flow.model_failed,
    │   Flow::pick_failed, Flow::pick_replaced)
    ├── Back on the pages after it returns to the list to change the pick,
    │   even with the model ready
    └── Five rows at most (Russian's four offers leave room for one found
        file; scene `onboarding-choice-russian-found`); the rest are in All
        models… › Found on this computer
```

The step itself is [rune_ui/onboarding_kit/choice.rs](../../src/rune_ui/onboarding_kit/choice.rs)
over `desktop::onboarding::ModelChoice`
([model_choice.rs](../../src/desktop/onboarding/model_choice.rs)), with the
scenes `onboarding`, `mac-onboarding`, `onboarding-choice-russian`,
`-russian-found` (the most rows the step shows), `-in-russian`, `-in-german`,
`-downloading`, and `-failed`, and `picker-first-run` for All models….

Checks: `desktop::onboarding::tests` (`nothing_downloads_before_the_person_presses_download`,
`the_preselection_opens_the_choice_and_a_language_changes_the_models`,
`selecting_a_row_starts_nothing_and_download_starts_that_row`,
`a_download_is_cancelled_and_another_model_picked`,
`the_tour_goes_on_while_the_model_downloads`,
`continuing_without_a_model_waits_for_no_model`,
`a_remembered_choice_goes_on_at_the_next_launch`); Rune tests
(`onboarding_downloads_nothing_until_download_is_pressed`,
`the_model_step_offers_the_chosen_language_and_starts_only_the_row_pressed`,
`a_download_is_cancelled_on_the_list_and_another_model_started`,
`the_story_goes_on_while_the_model_downloads_and_back_returns_to_the_list`,
`all_models_opens_the_picker_for_the_chosen_language_and_its_pick_is_only_selected`,
`continue_without_a_model_keeps_the_language_chosen_on_the_step`,
`a_found_model_is_used_without_a_download_and_back_returns_to_the_list`);
`a_stopped_download_leaves_a_partial_that_never_counts_as_installed`
(`transcription::models::tests`); `rune_ui::assistant::invite_tests` for Set
up with Assistant. The preselected language and model come from
`desktop::i18n::preferred_language` (macOS: `NSLocale.preferredLanguages`)
through `recommended_selection`; a preselection is neither a download nor the
person's choice, and existing settings keep their saved model. The model step
is proven by the tests and scenes only: no real first launch with it has been
observed on any OS.

## What VibeHex read, in History

```ts
History › a dictation's entry
    └── VibeHex: What VibeHex read (macOS dictations, folded until pressed)   // history::read, rune_ui/history/read.rs
        -> a dictation that read anything (Labs > Enhanced screen vocabulary, Enhanced cursor context) keeps it in its entry
        -> Names from the window (count, tags; the ones AI cleanup was given marked) + one legend line
        -> Text near the cursor: Before the cursor / Selected / After the cursor blocks (6 lines, Show all)
        -> what cleanup got: all / the built-in model's part / nothing; warning line when it was asked again
        -> a lab that read and found nothing says so: "No names could be read from this window." /
           "This app gave no text near the cursor." (whitespace-only text is none)
        -> both labs off -> the entry and the pane are exactly as before
```

VibeHex: what a dictation read is kept with its History entry (the owner's
decision of 2026-11-16, so the temporary vocabulary and the nearby text can be
looked at and analysed later). `HistoryEntry::read` (`history::read::HistoryRead`,
serde default, omitted when absent, so older files and entries without it are
byte for byte as before) holds `screen_terms` (what Enhanced screen vocabulary read, in
order), `cleanup_terms` (the ones AI cleanup's prompt listed), `nearby` (before,
selected, after: the context's text after the secrets pass), `nearby_sent`
(`nothing`, `all`, or `part`: a built-in model's end of the text before the
cursor and the selection, unless that was all of it) and `asked_again` (an
answer repeated the nearby text and was asked again without it), and
`screen_tried` / `nearby_tried` (the lab's read started for that capture, from
`ContextSnapshot::read_tried`, which `recognition::context_watch` sets as the
capture finishes; older entries read as not tried). A part of the nearby text
that is only whitespace is kept as none. The macOS
processor worker writes it from the job's context and `Processed::read`
(`Nearby::given`, which knows the terms cleanup listed and what of the text a
piece was asked with); the raw path keeps what was read with nothing given;
Linux and Windows drafts have none (the labs are macOS's). It rides on the
draft, so it is written only when the entry is (History Off, the local API's
dictations: neither), is bounded like the entry's other fields, counts toward
the 16 MB text cap, and leaves with the entry (Delete, retention, the caps,
Clear all). It is never logged and never reaches the live log, events, the
local API, or Assistant (whose History readers pick their own fields);
`hex history --raw --json` prints it as `read`; Copy copies the text only.
Search does not look in it. Checks: `history::read::tests` (the record from a
context and what cleanup was given, nothing for nothing, bounds, the round
trip and an entry without it byte for byte, retention, Delete, Clear all and
History Off, the text cap, a read that found nothing, whitespace as no text,
older records as not tried), `what_cleanup_was_given_is_told_to_history` in
[dictation/caret_prompt/cleanup.rs](../../src/dictation/caret_prompt/cleanup.rs),
`a_dictations_history_entry_keeps_what_it_read` in
[parakeet.rs](../../src/parakeet.rs),
`history_json_prints_what_a_dictation_read_only_with_raw` in
`control/transcript_cli_tests.rs`, and the window tests in
[rune_ui/history/read.rs](../../src/rune_ui/history/read.rs) (no section
without the record, folded until pressed, names, blocks, Show all, each
"what cleanup got" line, the warning line, accessible names, the two
"found nothing" lines). The `history`
scene shows the rewritten entry with the section folded. Not observed: a real
dictation's record on a Mac.

## Window's Edit menu (macOS)

```ts
Window's menu bar (macOS)                // maintain.edit-menu
├── VibeHex, File, Edit, View, Window (macos_rune::install_main_menu)
└── Edit -> Undo, Redo, Cut, Copy, Paste, Select All for the focused field
    └── Any keyboard layout -> AppKit matches ⌘V on a Cyrillic layout (where the key
        reads ⌘м) and Rune's `standard_menus` hands the field ⌘V itself
```

Without an Edit menu, Rune's fields saw ⌘V on a Russian layout as ⌘м and
ignored it, so paste, copy, cut, and select all did nothing until the layout
was switched to English. The Edit items have no target: the window's view
answers them (`rune::App::standard_menus` in `rune_ui::build`). No check
drives AppKit's key-equivalent matching; not yet observed in a running Hex.

## Updates

```ts
Update staged                             // maintain.updates
│   ├── Staged -> notes: <channel>-notes.json beside the manifest (updater/notes.rs),
│   │   every release from the staged one back to the running one, skipped ones too
│   │   ├── Update sheet (rune_ui/update_sheet.rs): VibeHex <version> is ready, each release's
│   │   │   version, date, and changes, Not now / Restart to update
│   │   │   ├── Opens once per staged version, after anything else holding the window
│   │   │   │   (another sheet, the first run, a shortcut recording) closes
│   │   │   └── macOS window closed -> shown without focus, never while dictation
│   │   │       captures or transcribes (macos_rune/update_window.rs)   // fork
│   │   ├── Sidebar card (rune_ui/sidebar_update.rs): What's new in <version> opens the
│   │   │   sheet again, or the release's page when its changes aren't known
│   │   └── Notes missing or unlisted -> the sheet shows only the version
```

VibeHex stages an update in its own folder (`.VibeHex-update-<version>`), so
Hex and VibeHex side by side never delete each other's waiting update; an older
`.Hex-update-*` folder goes only when it holds VibeHex.app. A side-by-side copy
("VibeHex 2", `VIBEHEX_SIDE_BY_SIDE=1 scripts/build-app.sh`) never updates itself
(`updater::side_by_side`): versions aren't compared, so it would replace itself with the
published release, older or not. About marks it Test. Version, Check for
updates and Release notes are in About ([about.md](about.md)).

## Other changes to Hex's behaviour

- Labs › Collapsible sidebar: Close sidebar beside the logo folds the sidebar
  into icons with tooltips; Open sidebar, at the top, brings it back;
  `labs.sidebar_collapsed` keeps it (scenes `sidebar-*`).
- What's new is VibeHex's own: under Assistant at the sidebar's bottom, fed by
  VibeHex's release notes (highlights and the labs each release brought), with
  a dot after an update; the newest and the new releases open, older ones
  fold to their heading, which opens them; Hex's feed of the newest labs and its Sounds note are
  gone, its lab rows and date headings stay ([about.md](about.md#whats-new)).
- AI cleanup's vocabulary guard (`dictation/vocabulary_guard`): around every AI
  cleanup, exact "sounds like" spellings are written as their term before the
  model, then each answer is lined up with its transcript and a term the heard
  words don't support is undone (pure, no model, counts-only logging;
  [vocabulary.md](vocabulary.md)).
- Annotate's Auto-send with Jev: a stable build never shows the card and never
  asks Jev, even with the switch left on by Hex in the shared settings
  (`capture_host::routing::jev_shipped`): Jev works only through OpenCode.
- Labs › Signature adds "Sent from VibeHex" by default (`labs.signature_text`).
- Agents get instructions from the app, not from Hex's website: `hex skill`
  prints `skills/hex/SKILL.md`, and General's agent card says to run it.

**Fixed November 10, 2026 (VibeHex, macOS):** Mute and Lower audio set the
default output's volume, and an output macOS has no volume for (a DisplayPort
or HDMI display, many USB interfaces) left both doing nothing, with nothing
logged; only Pause media worked. On such an output both now set the playing
Music's or Spotify's own volume over AppleScript, ramped and restored like an
output's channels (Mute ramps to zero); other apps and the browser stay as
loud. With Labs › Lower every app on, every other app is turned down through
a system audio tap first (Labs above). Checks: `volumes_parse_as_fractions_and_a_quit_player_fails_the_read`
and `scripts_tell_only_the_named_players_and_never_launch_one` in
[audio/recording_environment/players.rs](../../src/audio/recording_environment/players.rs)
(constructed replies; the script was run against Music, not the ramp on a
display).

**Fixed November 10, 2026 (VibeHex):** with Lower audio on, the stop tone
sounded a second or more late: it waited for the lowered volume to ease back,
and for a tap to close, even when what was lowered was other apps or the
players and never Hex's own sound. The tone now waits only for what keeps Hex
quiet (a muted output, an output's own lowered channels) and plays at once
otherwise. Check: `a_callback_runs_after_unmuting_and_before_resuming_media` in
[audio/recording_environment.rs](../../src/audio/recording_environment.rs)
(an observed environment, not the tap).
