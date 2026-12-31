---
topic: speech-models
title: Speech models
keys: [transcription.model, transcription.language, labs.live_text, vocabulary_boost, labs.parakeet_ultra, labs.app_model_switching, keyboard_model_switching.enabled]
os: every OS
---

# Speech models

A speech model is the program that turns your voice into text. The local ones
run on your computer: after a one-time download, dictation needs no internet.
One model runs in the cloud instead: OpenAI gpt-transcribe (below). Models
differ in languages, speed, size, and accuracy, so you choose.

## Choose or switch a model

1. Open **General › Speech model** (the row shows the current model) and press it.
2. **Compare** shows the best three for your language, with badges: Recommended,
   Fewest wrong words, Fastest, Reads your vocabulary. "N more models" opens the full list.
3. Press **Use**, or **Download** with its size. **Delete** frees the space.

The model you use always comes first: the first column in Compare, and the top
of its group in the full list (above it, "Your model files" when it is one of
yours). The order is fixed while the picker is open.

While a model gets ready, `hex status` names the real step: downloading,
verifying, or loading. **Labs › Switch model with keyboard language** changes
the model by itself. Switch model with app left Labs; on a Mac or Windows,
with its saved switch on (it stays a `hex settings` setting), a dictation mode's
saved speech model still follows the app in front.

The language is the **Language** row below. A model that doesn't speak it says
that choosing it switches the language to one it does speak (English, or its
own, such as Russian for GigaAM v3 and Norwegian for NB-Whisper Medium).
A new install asks first: setup's first page lists the models for your
language, the recommended one selected (Parakeet Unified English for English,
GigaAM v4 for Russian), and downloads nothing until you press Download.

## Models you can pick

| Model | Languages | Download | Live text | Vocabulary |
|---|---|---|---|---|
| Parakeet Unified English | English | 731 MB | yes | biasing |
| Parakeet v2 | English | 729 MB | no | biasing |
| Underdog Bark 3.0 Pro, Clean | English | 739 MB | no | biasing |
| Parakeet v3 | 25 European, incl. Russian | 739 MB | no | biasing |
| Orukeet | the same 25 as Parakeet v3 | 739 MB | no | biasing |
| Nemotron 3.5 ASR | 27 | 751 MB | yes | biasing |
| Whisper large-v3-turbo | almost any, hears which | 886 MB | no | hint |
| Qwen3-ASR 0.6B | 30 | 850 MB | no | hint |
| Cohere Transcribe | 14 | 2.4 GB | no | no |
| GigaAM v3 | Russian | 273 MB | no | no |
| GigaAM v4 | Russian, English | 255 MB | no | no |
| GigaAM Multilingual v2 | 21: Russian, English, Kazakh, Kyrgyz, Uzbek, Belarusian, French, Spanish, Bashkir, Georgian, Armenian, Romanian, Turkmen, Azerbaijani, Tajik, German, Italian, Dutch, Polish, Portuguese, Tatar | 828 MB | no | no |
| TinyASR | over 70, incl. Russian, English, Ukrainian | 30 to 40 MB per language group | no | biasing |
| Granite Speech 5.0 | 7: English, French, German, Spanish, Portuguese, Italian, Japanese | 505 MB | no | no |
| SenseVoice Small | Chinese, Cantonese, English, Japanese, Korean | 252 MB | no | no |
| ivrit.ai Whisper large-v3-turbo | Hebrew | 886 MB | no | hint |
| NB-Whisper Medium | Norwegian | 539 MB | no | hint |
| QwenCleo-ASR 1.7B | Egyptian Arabic | 2.2 GB | no | hint |

Parakeet Ultra (740 MB, 25 languages, biasing) appears after you turn on
**Labs › Parakeet Ultra**. Underdog Bark Clean also drops "um" and "uh".
Orukeet is a Parakeet v3 fine-tune, a bit more accurate in 20 of its 25 languages;
its **Details** button shows the credit and licence (CC BY-SA 4.0).
Granite Speech 5.0 is IBM's, with punctuation. NB-Whisper Medium is a Whisper
tuned for Norwegian by the National Library of Norway.
TinyASR is Telegram's. Each language group is its own download; Russian and Auto use TinyASR-RU-IT,
a fine-tune for Russian with English terms. Delete removes all of them.

- **Live text** yes means it writes while you talk, so text is ready on release.
  It needs a graphics chip (Metal on Mac, Vulkan on Linux and Windows) and
  falls back to waiting for release otherwise. Words on screen need **Labs › Live text**.
- **Vocabulary**: "biasing" writes your terms as it transcribes, the first 128 (TinyASR 1,000),
  unless the vocabulary boost is Off; "hint" always works; "no" leaves it to AI cleanup, which always reads it.
  See the Vocabulary article.
- The list is the same on every OS; no model here is tied to one system.

## Cloud: OpenAI gpt-transcribe (Mac)

The picker's **Cloud** section, below the local models, has OpenAI
gpt-transcribe ($0.0045 a minute, your OpenAI API key): the audio goes to
OpenAI, the text arrives after you let go. See the Cloud speech model article.

## Auto

Set **Language** to Auto and the model detects what you speak. Only models that
can do this list Auto: Whisper large-v3-turbo, Qwen3-ASR 0.6B, Parakeet v3,
Orukeet, Nemotron 3.5 ASR, SenseVoice Small, Granite Speech 5.0, GigaAM v4,
GigaAM Multilingual v2, TinyASR (English, Russian, Ukrainian), and Parakeet Ultra when its lab is on. For Auto, Compare shows Whisper large-v3-turbo
(Recommended), Qwen3-ASR 0.6B (Fastest), and Parakeet v3. Parakeet v3, Orukeet,
Parakeet Ultra, Granite, and GigaAM v4 always hear the language from the audio, whatever the row says.

## Which to pick

- **Russian:** GigaAM v4 (Recommended for Russian), small and with punctuation,
  for plain Russian speech; it knows English too. On a public Russian test it
  got 3.5% of words wrong, GigaAM v3 (Russian only) 4.5%. GigaAM Multilingual
  v2 is a little better still (3.2%), bigger and slower. All three ignore your
  Vocabulary. If names must come out right, use Whisper large-v3-turbo.
- **Smallest download:** TinyASR, 33 MB for Russian, 6.1% of words wrong on that test. It writes
  many English terms inside Russian right, more with them in your Vocabulary.
- **Kazakh, Kyrgyz, Uzbek, Tatar, Bashkir and their neighbours:** GigaAM Multilingual v2.
- **Russian with English tech terms (coding, vibe coding):** Orukeet or
  Parakeet v3 (Orukeet is its fine-tune; in Russian they score about the
  same). Both know Russian and English, hear which from the audio, and take
  your Vocabulary as they transcribe. GigaAM only for
  plain Russian speech.
- **English:** Parakeet Unified English. Cohere Transcribe makes the fewest wrong words but is a big download.
- **Norwegian:** NB-Whisper Medium (Recommended for Norwegian), with Whisper large-v3-turbo as the second choice.
- **Many languages, or mixed:** Whisper large-v3-turbo or Qwen3-ASR 0.6B with Auto; both wait about 2 s
  after you stop.
- **Slow computer:** choose the model badged Fastest for your language and read "Wait when you stop" in Compare.
- **Offline:** every local model, once downloaded.
- **No download, with an OpenAI account:** OpenAI gpt-transcribe (audio goes to OpenAI).

## Add your own model file

In the picker, open the full list ("N more models") and press **Add model file…**, then choose a GGUF file (Whisper,
Parakeet, Qwen3-ASR, Cohere, SenseVoice, or GigaAM type; Q8_0, F16, or F32). VibeHex
checks and copies it. It has no live text and shows as Imported, not benchmarked. Files other apps saved are listed under **Found on this computer**.

**Asked as.** "Which speech model should I use?"; "Can it work offline?"; «Какую модель выбрать для русского?»; «Какая модель лучше для русского с английскими терминами?»; «Как сменить модель распознавания»; «Где скачать другую модель»; "Where is my current speech model in the list?"; «Своя модель распознавания для каждого приложения».

<!-- vibehex: the Cloud section, src/transcription/cloud.rs, src/transcription/cloud/request.rs, src/rune_ui/picker/cloud.rs, docs/features/vibehex.md#cloud-speech-model-openai-gpt-transcribe -->

<!-- sources: src/rune_ui/picker.rs:116 (in_use_first), picker/list.rs:65-80, picker/compare.rs:24-35 (model in use first); src/labs/cli.rs:213-232 (vocabulary-biasing, picker-active-first, app-model-switching); src/control/settings/registry.rs:96-100 (labs.app_model_switching saved opt-in); src/transcription/app_model_switching.rs:1-14; src/dictation/vocabulary.rs:31, 258-300; upstream src/transcription/models.rs:139-143 and preparation.rs (stage), desktop/host.rs:25; upstream src/labs/catalog.rs (app-model-switching, k-quant-models); src/transcription/models.rs:166-178,300-320,335-360,436-657,672-752; src/transcription/model_benchmarks.rs:183-186; src/transcription/model_details.rs:72-120; src/transcription/artifacts.rs:44-60,191-224; src/transcription/custom_models.rs:37-47; src/transcription/gguf_session.rs:237; src/rune_ui/picker/facts.rs:215-238,170-182; src/rune_ui/picker/compare.rs:22-50,89-150; src/rune_ui/picker/list.rs:268-280; src/rune_ui/picker.rs:540; src/rune_ui/general.rs:141-210; src/rune_ui/model_details.rs:1-6; docs/features/README.md:341-352; docs/features/own-models.md -->
