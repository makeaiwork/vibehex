---
topic: cloud-speech
title: Cloud speech model (OpenAI gpt-transcribe)
keys: [transcription.model, cloud_speech.prompt_on, cloud_speech.prompt]
os: macOS
---

# Cloud speech model (OpenAI gpt-transcribe)

The picker's **Cloud** section, under the local models, has **OpenAI
gpt-transcribe**: OpenAI's speech recognition, $0.0045 a minute of audio, paid
on your OpenAI account. It is a regular choice, not a Labs feature.

- **Use** asks for your OpenAI API key the first time (from
  platform.openai.com › API keys); **Save and use** keeps it in the macOS
  keychain and chooses the model. The key is never in settings, a log, or
  anything Assistant sees; `hex settings get openai_api_key` says only set or
  unset. AI cleanup on OpenAI uses the same key.
- **What goes to OpenAI:** the audio of every dictation, meeting, and file
  transcribed while it is chosen; your Vocabulary terms (as keyword hints, when
  Vocabulary is in use); with **Enhanced screen vocabulary** on, the names read
  from the window; the recognition prompt when it is on; and the language
  unless it is Auto. Anything shaped like a key or a token is left out.
- **No live text:** the text arrives after you let go. Live text keeps
  working with local models.
- **Recognition prompt** (General, under the speech model, while the cloud
  model is chosen): a short hint about what you talk about and how names are
  spelled, off until you turn it on. It starts with a Russian line saying
  software talk keeps English product names in Latin letters (Claude Code,
  Codex, GitHub, MCP); change it to your own topic. It is a hint, not
  instructions: OpenAI writes what it hears. Settings:
  `cloud_speech.prompt_on`, `cloud_speech.prompt`.
- **When OpenAI fails** (no internet, a wrong key, an OpenAI error, a
  timeout), a downloaded local model transcribes that dictation instead, a
  notice beside the HUD says why, and History's Speech model line names the
  model that did it and the reason. With no local model downloaded, the
  dictation fails with the reason. Keep one local model downloaded as a
  stand-in.
- Long recordings go in pieces of at most ten minutes, under OpenAI's 25 MB
  per request; meetings and files go in their usual short chunks.
- AI cleanup stays a separate step and works as before with any engine.

To keep audio on this computer, choose a local model.

**Asked as.** "Can I use OpenAI for speech recognition?"; "Where does my audio
go with the cloud model?"; «Распознавание через OpenAI»; «Облачная модель
распознавания»; «Куда уходит звук с облачной моделью?»; «Что такое подсказка
для распознавания?»; «Почему текст не появляется, пока я говорю?».

<!-- vibehex: src/transcription/cloud.rs, src/transcription/cloud/request.rs, src/transcription/cloud/transcriber.rs, src/rune_ui/picker/cloud.rs, src/control/settings/cloud_keys.rs, docs/features/vibehex.md#cloud-speech-model-openai-gpt-transcribe -->
