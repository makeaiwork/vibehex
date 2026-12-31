---
topic: vocabulary
title: Vocabulary
keys: [vocabulary_boost, labs.vocabulary_paste_list, labs.vocabulary_quick_add, labs.vocabulary_spellings, labs.russian_vibe_coding, screen_vocabulary]
os: every OS
---

# Vocabulary

Vocabulary is one shared list of names, products, and jargon VibeHex should
spell your way (Kubernetes, Claude Code, a colleague's surname). It is empty
by default and then changes nothing.

## Add a term

Open **General › Vocabulary** (it shows "None", "1 term", or "N terms").
Press **Add term**, type the term, and optionally what it sounds like when the
model gets it wrong, separated by commas ("Kubernetes" with "кубернетис,
cooper netties"). **×** removes a row; **Done** saves and closes.

From a terminal, `hex vocabulary list`, `add` (with `--sounds-like`), and `remove`
edit the same list through the running VibeHex, on macOS, Windows, and Linux.

## Who uses it

- **AI cleanup and search** always use it, with every model.
- **Whisper, ivrit.ai Whisper, NB-Whisper, Qwen3-ASR, and QwenCleo** read the
  first terms as a hint while transcribing (always on). Their "sounds like"
  spellings are not sent.
- **Parakeet, Orukeet, Parakeet Ultra, Underdog Bark, Nemotron 3.5, and TinyASR** write
  your terms while they transcribe (biasing), with no switch, unless the boost
  is Off (below).
- **GigaAM, Granite Speech 5.0, SenseVoice, Cohere, and Apple Speech** take no
  word list. **General › Spelling › Misheard as for every model**
  (`labs.vocabulary_spellings`, on from the start) writes your term wherever one
  of its "sounds like" spellings was heard; a term without one is left to AI cleanup.
- **Meeting titles and summaries** read its first 30 terms.

On a Mac, **General › Spelling › Use names on screen** adds names seen in the window you
dictate into, for that dictation only. Its **Also give them to AI cleanup**
switch hands those names to AI cleanup too (a cloud engine then receives them).

## What "sounds like" does

Unless the boost is Off, a heard word that matches one of your "sounds like"
spellings exactly is replaced by the term, with no guessing: Parakeet-based
models do it as they transcribe, Whisper, Qwen3-ASR, and TinyASR after a whole recording. Spellings under two characters are ignored. A
spelling that is also an ordinary word is replaced every time it is heard, so
keep spellings distinctive. AI cleanup also sees each spelling next to its term.

With Clean up with AI on, the same exact match is made in code before cleanup,
for the whole list and with any speech model: a "sounds like" spelling that was
heard is written as its term. And a term cleanup writes is kept only when what
was heard sounds like the term or one of its spellings; otherwise what was
heard is put back.

## Limits

- What the speech model reads while it transcribes: Parakeet-based models
  take the first 128 terms, TinyASR the first 1,000 with their "sounds like" spellings counted. Whisper-based models take as many terms as fit in
  about 500 characters, and Qwen3-ASR and QwenCleo up to 24 terms in about
  1,000, counting from
  the top of the list. When the model reads fewer terms than the list holds,
  the sheet says "This model reads the first N of M terms".
- That limit is only the speech model's. Clean up with AI, when it is on,
  reads the whole list, every term with its "sounds like" spellings, so terms
  past the limit are still corrected after transcription. With cleanup off,
  terms past the limit aren't used in dictation: move the ones you say most
  to the top, or turn Clean up with AI on.
- The list holds up to 500 terms, with 64 characters per term or spelling and
  16 spellings per term.
- A term with spaces ("Dax Rad") matches only when said in full. If you also
  say "Dax" alone, give it its own row.
- Short terms, under five letters, work better with a "sounds like" spelling.

## How strongly it prefers your terms

The boost decides how readily a Parakeet-based model or TinyASR swaps what it heard for
a term that sounds like it: Off, Light, Normal (the default) or Strong. It has
no row in the window; change it from the terminal with `hex settings`. Off
leaves transcripts as the model heard them; AI cleanup still reads the list.

## Add many terms, or one in passing

- **Text view** in the sheet: the list as
  text, one "Term | sounds like, sounds like" per line, to paste or edit. **Save**
  makes the list exactly that text.
- **Add to vocabulary from a selection** (macOS): press ⌥⇧A over a
  misheard word in any app, type the right spelling, and it is added and, where the text can be edited, replaces the selection.

## Terms Assistant offers

**Set VibeHex up for me**, with your leave to read recordings, offers terms
you say that Vocabulary lacks. Each comes with how it is heard: from the
fixes cleanup made, else from how your dictations wrote it before cleanup
(seen twice or more, never an ordinary word it merely resembles). On Codex,
OpenCode, OpenRouter, or your own server, the plan's model may spell a term
still without one in Russian letters. Such a term starts unticked; **Edit**
shows and changes its spellings before you add it.

## Russian vibe coding

**Labs › Russian vibe coding** adds a starter list of 91 terms (Claude Code, GitHub,
MCP, Docker, and so on, with how Russian speech models hear them), plus Russian word fixes and
cleanup instructions, and turns on Clean up with AI. Meeting titles and summaries use your Vocabulary
anyway. Turning it off removes what it added and you
didn't change.

**Where.** General › Vocabulary. The boost: `hex settings set vocabulary_boost` with `off`, `light`, `normal` or `strong` (`vocabulary_boost`).

**Asked as.** "Why does it write the wrong spelling of my product name?"; "How do I add a word?"; «Как добавить слово в словарь»; «Почему пишет Кубер вместо Kubernetes»; «Словарь не работает, слова всё равно пишутся неправильно»; «Некоторые слова распознаются неправильно»; "Vocabulary doesn't work with Parakeet"; «Как заставить модель писать мои термины».

<!-- sources: src/dictation/vocabulary.rs:31 (MAX_BIASED_TERMS 128), 85-120 (VocabularyBoost), 470-490 (MAX_QWEN_TERMS 24), 258-300, 350-368, 440-450; src/transcription/gguf_session.rs:172-183; src/rune_ui/vocabulary.rs:1-5 (no boost control); src/control/settings/registry.rs:337-340; src/labs/cli.rs:213-216 (vocabulary-biasing graduated); docs/features/vocabulary.md:73-90; upstream docs/features/meetings.md:1672-1675 (notes vocabulary graduated); docs/features/vocabulary.md:65-80,84-96,177-183; src/rune_ui/vocabulary.rs:143-172,451-480; src/dictation/vocabulary.rs:19-26,230-258,263-296; src/dictation/processor.rs:984-1000; src/transcription/models.rs:348-375; src/transcription/gguf_session.rs:131-157; src/control/cli.rs:155-158,378-402; src/control/host.rs:236-247; src/control.rs:920-955; src/dictation/presets.rs:1-14,59-70; src/rune_ui/labs.rs:456-461,788-799; docs/vocabulary/vibe-coding-ru.txt; src/assistant/recordings/sounds.rs; src/assistant/setup/spellings.rs -->
