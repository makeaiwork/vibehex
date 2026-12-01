---
version: next
date: unreleased
title: Hex 3.5 inside: Meetings in the sidebar, Annotate tabs, new models and languages
labs: [stop-phrase, hold-through-keys, middle-mouse-dictation, dictation-menu, confirm-long-cancels, dictation-style, signature, clipboard-phrase, model-switch-shortcut, voice-isolation, learn-from-corrections, faster-live-text, hud-height, indicator-follows-mouse, vocabulary-files, vocabulary-menu, history-stats-strip, speaker-names, meeting-audio-source, meeting-microphone-mute, meeting-indicator-display, stop-any-call-recording, transcript-edits, calendar-select-all, hide-meeting-menu-bar-timer, annotate-agent-tools, annotate-agent-install, annotate-shortcut-pastes, screenshot-auto-close]
keys: [transcription.model, cloud_speech.prompt_on, dictation_processing.server.runs_on]
---

# VibeHex Next (not released yet)

- New: Your text appears sooner: pasting takes about 136 ms less. The microphone is let
  go while the screen is locked.
- New: Meetings is always in the sidebar; while it is off, it shows its setup page. One
  Calls sheet sets what happens when a call starts in each app or website.
- New: A recording with no speech goes to the Trash, notes are written in the transcript's
  language, and `hex meetings delete` removes a meeting from the command line.
- New: The recording pill opens into Stop, Copy transcript and Open in VibeHex.
- New: Annotate has tabs for your captures (Captures moved there) and its settings, and a
  menu bar entry. New annotations are saved as `.hexannotation` packages.
- New: Screen recordings have a toolbar, and come out as smaller movies with sound.
- New: History shows a stats chart, and its search finds dictations and captures together.
- New: Vocabulary takes up to 128 terms and always helps Parakeet models spell them. Its
  columns are labelled "Spell as" and "Misheard as".
- New: Speech models: Fluid Speech Pro, KB-Whisper for Swedish, Qwen3-ASR 1.7B, Mandarin
  mixed with English, and Catalan.
- New: The interface in Hungarian, Turkish and Traditional Chinese. Assistant, Files,
  About and the setup stay in English there for now.
- New: One Sounds row with the volume in its sheet, and the sets Kalimba and Classic keys.
- New: Command-F finds a setting or a lab, and `hex restart` restarts the app.
- New: Times follow your Mac's 12-hour or 24-hour setting everywhere.
- New: OpenAI gpt-transcribe, a cloud speech model ($0.0045 a minute, your OpenAI key), with
  your Vocabulary, the names on screen and an optional recognition prompt. Audio goes to OpenAI.
- New: When OpenAI fails, your latest local model transcribes and says why; with none, the
  dictation waits in History to transcribe again. Meetings and Files go in about 30-second pieces.
- New in Labs: AI cleanup can run on the OpenAI API with the same key.
- Changed: YOLO mode sends every dictation; its length setting is gone.
- New in Labs: Stop phrase finishes a hands-free dictation when you say it. Hold through
  keys (macOS, Windows) keeps a long hold going while you press other keys.
- New in Labs: Middle mouse dictation, Dictate from the menu bar and Confirm long cancels,
  which asks for a second press before a long dictation is thrown away.
- New in Labs: Dictation style (polished, casual, notes, verbatim), a signature line, and
  a clipboard phrase that pastes the clipboard where you say it.
- New in Labs: Voice isolation and Learn from corrections (macOS), a model switch
  shortcut, faster live text, and the HUD's height and place by the mouse.
- New in Labs: Vocabulary files (import and export as CSV), Vocabulary in the menu bar
  (macOS), and a stats strip above History.
- New in Labs for Meetings: speaker names, one app or output device as the meeting's
  sound, a microphone mute, deleting transcript lines, and stopping any call recording.
- New in Labs for Meetings: the recording indicator on any display, select all calendars,
  and hiding the timer in the menu bar.
- New in Labs for Annotate: agent tools and their install, a shortcut that pastes a
  capture, and screenshot cards that close by themselves.
- Fixed: The dictation HUD, the meeting capsules and Annotate's toolbar no longer cover
  each other on the same screen edge.
- Fixed: VibeHex starts again after a restart of the computer left an old local API file
  behind.
