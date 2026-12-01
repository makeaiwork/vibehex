---
topic: cloud-speech
title: Cloud speech model (OpenAI gpt-transcribe)
keys: [transcription.model, cloud_speech.prompt_on, cloud_speech.prompt]
os: macOS
---

# Cloud speech model (OpenAI gpt-transcribe)

The picker's **Cloud** section, under the local models, holds **OpenAI
gpt-transcribe** on a card of its own: OpenAI's speech recognition, $0.0045 a
minute of audio, paid on your OpenAI account. It is a regular choice, not a
Labs feature. The API is billed apart from a ChatGPT plan: it needs credits on
platform.openai.com (Settings › Billing).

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
- **When OpenAI fails** (no internet, a wrong key, no credits, an OpenAI
  error, a timeout), a downloaded local model transcribes that dictation
  instead and a notice beside the HUD says why. The stand-in is the local
  model you chose most recently that speaks the dictation language, else the
  picker's first downloaded one. Every dictation still asks OpenAI first. Keep
  one local model downloaded as a stand-in.
- **Not transcribed:** with no local model to stand in (or if it fails too),
  the dictation is not lost: History keeps it as **Not transcribed** with the
  reason and its recording (even with Keep recordings off), and the notice
  says so. Select it and press **Transcribe again**: the speech model chosen
  now transcribes it and its text fills in the entry. Nothing is pasted; copy
  it from History. Its recording is kept until then or until you delete the
  entry, then follows Keep recordings. Paste last, the stats and Assistant
  skip it while it has no text.
- **No credits:** OpenAI refuses with HTTP 429, and the notice says the
  account has no credits left and to add some at
  platform.openai.com/settings/organization/billing. The key is fine then;
  only the balance is empty. A refused key says so instead.
- **Which model wrote it:** History's Speech model line says "OpenAI
  gpt-transcribe", or the local model "in place of OpenAI" with the reason.
  `logs/process.log` has a line per request, "sending a clip to OpenAI
  gpt-transcribe", with how many keywords went, the prompt's length and the
  language (never the words or the key), and "OpenAI gpt-transcribe answered"
  with how long it took.
- Long recordings go in pieces of at most ten minutes, under OpenAI's 25 MB
  per request. Meetings and Files go in pieces of about 30 seconds, cut at
  pauses, so little audio is paid for twice; a meeting's live transcript
  then updates about every 30 seconds.
- AI cleanup stays a separate step and works as before with any engine; its
  Runs on choice **OpenAI API** uses the same key.

To keep audio on this computer, choose a local model.

**Asked as.** "Can I use OpenAI for speech recognition?"; "Where does my audio
go with the cloud model?"; «Распознавание через OpenAI»; «Облачная модель
распознавания»; «Куда уходит звук с облачной моделью?»; «Что такое подсказка
для распознавания?»; «Почему текст не появляется, пока я говорю?»; «gpt-transcribe не сработала»;
«Закончились деньги на OpenAI»; «Почему распознала локальная модель, а не
OpenAI?»; «Какая модель подстраховывает облако?»; «Уходят ли словарь и
подсказка в OpenAI?»; «Диктовка не распозналась, где она?»; «Что значит „Не
распознано“ в Истории?»; «Почему текст встречи обновляется раз в полминуты?».

<!-- vibehex: src/transcription/cloud.rs, src/transcription/cloud/request.rs, src/transcription/cloud/transcriber.rs, src/rune_ui/picker/cloud.rs, src/control/settings/cloud_keys.rs, src/history/untranscribed.rs, src/rune_ui/history/untranscribed.rs, src/meeting/transcript/chunker.rs, docs/features/vibehex.md#cloud-speech-model-openai-gpt-transcribe -->
