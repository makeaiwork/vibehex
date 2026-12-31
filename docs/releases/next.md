---
version: next
date: unreleased
title: Telegram's TinyASR, a small speech model for over 70 languages
labs: []
keys: [transcription.model]
highlights:
  - en: TinyASR, a small speech model from Telegram for over 70 languages
    ru: TinyASR, небольшая модель речи от Telegram для 70 с лишним языков
    open: transcription.model
  - en: TinyASR for Russian is tuned for English terms, in a 33 MB download
    ru: TinyASR для русского дообучена на английских терминах, файл весит 33 МБ
  - en: TinyASR reads your vocabulary while it transcribes
    ru: TinyASR учитывает ваш словарь прямо при распознавании
---

# VibeHex Next (not released yet)

- New: TinyASR, Telegram's small speech model for over 70 languages. A group of languages is
  one download of 30 to 40 MB.
- New: For Russian and Auto, TinyASR uses TinyASR-RU-IT, tuned for English terms inside
  Russian. Auto picks among Russian, English and Ukrainian.
- New: TinyASR reads your vocabulary. In Russian it makes more mistakes than GigaAM v4.
- Changed: Setup and the model list suggest TinyASR for Russian in place of Whisper, which
  stays under all models. Your own choice stays.
