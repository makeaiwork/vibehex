# VibeHex's vocabulary

What VibeHex adds around the vocabulary: a text view, words added from a
selection, the way cleanup is told about terms, and the guard that checks what
cleanup did with them. The list itself, "sounds like" spellings, `.hexwords`
and CSV files, and the bias each speech model takes are Hex's: read
`src/dictation/vocabulary.rs`, its tests, and `docs/guide/`. The window's names
as temporary vocabulary are in [vibehex.md](vibehex.md) (Enhanced screen
vocabulary).

"Labs ›" below names a feature by its lab. Since 2026-12-22 many of them are in
the base, on after install and out of the Labs pane: [vibehex.md](vibehex.md) ›
The owner's lab choice.

## In the window and on the command line

```ts
General › Vocabulary
├── Labs › Vocabulary text view -> Text view beside Add term: the whole list
│   as text, one term per line, "Term | sounds like, sounds like" (a tab works
│   as |; blank and # lines skipped), in a sheet up to 900 pt wide that fills
│   the window's height (24 pt margin) and scrolls inside the field
│   ├── Save -> the list becomes exactly that text: an edited line fixes its
│   │   term, a deleted line removes it, a pasted one adds it, repeats (any
│   │   case) merge; saves at once and returns to the rows
│   └── Cancel or Escape -> back to the rows, nothing saved; a press outside
│       does nothing; closing the window or sheet from Text view saves nothing
│   The list Labs › Russian vibe coding adds, to paste: docs/vocabulary/vibe-coding-ru.txt
│   (the preset's Vocabulary, written by scripts/export-preset)
│                                                   // vocabulary.text-view
├── Labs › Add to vocabulary from a selection (macOS) -> ⌥⇧A over a misheard
│   word in any app adds it as a spelling of the term typed in its card, and
│   puts the term in place of an editable selection (vibehex.md)
```

`hex vocabulary edit <term> [--rename T] [--sounds-like a,b]` rewrites an entry
where it stands: its spellings become exactly these (left out, they stay). A
term that isn't listed, or a rename onto another entry, is refused. Assistant's
edit card saves the same way.

## What cleanup is told

```ts
├── Prompt gains "Vocabulary: the speaker's names and terms, spelled exactly as
│   they must be written. Where the transcript has a form on the left of "→" and
│   the speaker means the term, write the term on the right instead:" and one
│   line per term ("- a, b → term", or "- term" without spellings) before the
│   foreground application. Replayed over 25 History dictations with 44
│   misheard forms, the arrow took Gemma 4 E2B from 23 terms written to 36
│   (Qwen3 4B 31 -> 37; Gemma 4 E4B 41 -> 40)
└── The lines close with "Write a vocabulary term only where the transcript has
    that term or one of its forms listed above, never in place of other words,
    and keep the words around it." (processor::VOCABULARY_LIMIT; Files' and
    meetings' cleanup prompts carry it too, as they share the lines)
```

The same lines go to every engine, in the system message for OpenRouter and the
person's server. The Russian preset's list and its eval are in
`docs/vocabulary/`.

## The vocabulary guard

```ts
AI cleanup, in code (every engine)  // vocabulary.guard; dictation::vocabulary_guard
├── Runs whenever a mode's Clean up with AI rewrites a dictation: OpenCode,
│   built in, Codex, OpenRouter, or your server. No setting: a mode without
│   the rewrite, a numbers-only transcript, and an empty list are untouched.
│   Files' cleanup and a meeting transcript's cleanup are not guarded yet
├── Before the model -> every exact "sounds like" spelling in the transcript
│   becomes its term (heard speech only, not Labs › Transform typed text)
│   ├── The whole list, not the first 64, and whatever the speech model
│   ├── The rules of Parakeet's own pass (dictation/vocabulary.rs), so a
│   │   transcript it already spelled is left as it is: whole words, up to 4,
│   │   matched by letters and digits alone ("найт оул" also matches
│   │   "найтоул"); longest match, then earliest; spellings under 2
│   │   characters ignored; a word with ./@:\_ in it never matches; only the
│   │   last word may carry punctuation; one word that differs from its term
│   │   only in case is left alone
│   ├── Differs from that pass in one way: case is ignored in every alphabet
│   │   ("Клод Код" matches "клод код"), not only in ASCII
│   └── Two terms listing one spelling -> the first in the list
├── After each piece's answer -> the transcript the model was given and its
│   answer are lined up word by word (longest common subsequence); each
│   stretch the model changed that has a term in it is judged
│   ├── Supported -> the term stays: the heard words it replaced sound like the
│   │   term or one of its spellings, every word of both ("barn owl" is not
│   │   "Night owl", and "Auto" must be heard for "Auto sync"). Sounds are
│   │   compared across alphabets (Cyrillic by letter, Latin by a few English
│   │   spelling habits), vowels cheap, voiced and voiceless consonants near, a
│   │   Russian case ending on the heard word nearly free ("кодексом",
│   │   "в докере"), punctuation inside ignored ("клод, код")
│   ├── Not supported -> the stretch gets its heard words back and the rest of
│   │   the answer stays: "night shift" stays, not NightOwl
│   │   ├── Only a shorter term inside it was heard -> that term stays
│   │   │   ("синка" written as Auto sync becomes sync)
│   │   ├── Nothing was heard there -> the term is removed
│   │   └── Its heard words were dropped up to 40 words away -> the model
│   │       moved it ("докер образ" as "образ Docker"): it stays
│   ├── A heard word dropped beside a term, three letters or longer, not a
│   │   filler, a repeat, or a piece of the term -> put back ("barn NightOwl",
│   │   not "NightOwl"; "Claude Code" where the model kept only "Claude")
│   └── Left as the model wrote it: a stretch of more than 24 words with no
│       word kept, a stretch where the model added more than 2 words of its
│       own (a mode that translates or rewrites freely), and a term written
│       as half of a hyphenated word ("MCP-сервер")
├── Log -> one line of counts when it changed an answer ("vocabulary guard
│   changed the cleanup": terms undone, words restored, kept, unjudged),
│   never a word of the dictation
└── Cost -> no model call; 0.05 ms for a 47-word dictation on average, under
    1.5 ms for the longest in a 1,100-dictation History (M-series Mac)

Live meeting chapters (experiment live-chapters)  // vocabulary.chapters
└── Chapter passes and the boundary pass start with "Names and terms that may
    appear: a, b, …" (first 30 terms, no spellings), read on each call

Meeting notes (Labs › Vocabulary in meeting notes)  // vocabulary.notes
├── Off (default) -> notes prompts are unchanged
└── On -> the final title and summary prompt (automatic notes and Regenerate
    summary) starts with the same line, read at each generation, ahead of the
    calendar event; it shares the transcript's excerpt budget (#1154)

Search                                   // vocabulary.search
├── hex meetings search, MCP search_transcripts, hex history --search
├── Query word = a one-word term, fuzzy on
│   ├── Its "sounds like" spellings, or the term as two words -> 0.5 (like a prefix)
│   └── A word that sounds like it (≥2 consonant sounds, ≤ half the letters changed,
│       not a stopword or common word) -> 0.3
└── Aliases never count as exact; exact hits always rank first
```

What the guard cannot know: a hearing too garbled to sound like the term
(two ordinary words where a two-letter abbreviation was said) is undone even when the model guessed right from the
sentence, and the heard words come back; add that hearing as a "sounds like"
spelling and it is written in code from then on. A word the model dropped
beside a term comes back even when dropping it was right (a stray garbled
word). The guard judges cleanup, not transcription: what the speech model
itself wrote wrongly stays.

Replayed over one person's History (1,109 dictations, 599 changed by
cleanup; built-in Gemma 4 E4B for most): cleanup had written 304 terms the
transcript lacked. 120 were exact listed spellings, now written in code. Of
the other 184 the guard keeps 123 (3 of them moved), undoes 60, and leaves 1
unjudged; it also puts a dropped word back in 9 stretches. Read one by one,
the 60 undone include about 4 the model had right (three garbled hearings of one
abbreviation, one reordered list); none of the kept ones read as wrong
(`replays_a_history`, ignored: it reads a History and settings named by
`HEX_USAGE_HISTORY` and `HEX_USAGE_SETTINGS`, and nothing it reads is
committed).

The prompt's closing sentence changed nothing that could be measured: 60 of
those dictations, spelled in code and sent again to Gemma 4 E4B (LM Studio,
once each), came back with 40 supported terms and 4 unsupported with the
sentence, and 39 and 3 without it (`vocabulary_terms_on_a_live_server`,
ignored). The guard is what holds, not the wording.

Where to change it:

```ts
Prompt wording                           // dictation/processor.rs: vocabulary_lines, VOCABULARY_LIMIT
How alike a heard run and a term must sound  // dictation/vocabulary_guard/stretch.rs: SUPPORT, WORD_MISS
What a sound costs to change             // dictation/vocabulary_guard/sound.rs
Words cleanup may drop beside a term     // dictation/vocabulary_guard/plain_words.rs
```

Sources: [dictation/vocabulary_guard.rs](../../src/dictation/vocabulary_guard.rs)
(`spell`, `check`, and its `spelling`, `align`, `stretch`, `sound`, and `mend`
parts). Checks: `dictation::vocabulary_guard::tests` (`unsupported_terms_are_undone_and_the_rest_of_cleanup_stays`,
`supported_terms_stay_as_cleanup_wrote_them`,
`a_word_swallowed_beside_a_supported_term_is_put_back`,
`a_freely_rewritten_answer_is_left_alone`,
`the_cleaned_texts_own_layout_survives_a_repair`,
`exact_spellings_become_their_term_before_cleanup`,
`an_ordinary_dictation_is_checked_in_well_under_a_millisecond`) and the
`sound`, `align`, and `plain_words` tests beside them; the guard has not been
observed in a running Hex, and `vocabulary_terms_on_a_live_server` (ignored)
measures a live model with and without the prompt's closing sentence.
