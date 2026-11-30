---
feature: signature
key: labs.signature
title: Signature
for: []
ask: End every dictation with a signature line you choose?
group: Output
os: every OS
vibehex: false
---

# Signature

**What it does.** Adds one line you choose, such as "Sent from my laptop", on its own line at the end of each dictation.

**Turn it on when.** You dictate emails or messages and want them signed the same way.

**Leave it off when.** You also dictate into documents, code or chats: every normal dictation in every app gets the line.

**Needs.** Nothing else. Type the line in the card's Text field, up to 200 characters.

**Good to know.** It isn't added to Dictate without processing, meetings, Annotate or the local API, and never twice.

**Where.** Labs › Signature (`labs.signature`); Text (`labs.signature_text`).

**Asked as.** "Add a signature to my dictations"; «Подпись под каждым сообщением».

<!-- sources: src/labs/card.rs:119,409-411; src/labs/description.rs:267-269; src/labs/feature.rs:235; src/labs/gates.rs:585-601; src/control/settings/registry.rs:917-927; src/dictation/signature.rs:1-60; src/dictation/modes/output.rs:80-87,178-194; src/rune_ui/labs/signature.rs:1-40; docs/features/dictation.md:3032-3055 -->
