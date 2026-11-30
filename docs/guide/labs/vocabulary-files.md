---
feature: vocabulary-files
key: labs.vocabulary_files
title: Vocabulary files
for: []
ask: Import vocabulary terms from a CSV file and export your list?
group: Dictation
os: every OS
vibehex: false
---

# Vocabulary files

**What it does.** Adds Import… and Export… to the Vocabulary window. Import reads a CSV or TXT laid out like a Microsoft Teams custom dictionary (a term, then its "sounds like" spellings) and adds or updates terms; Export saves the whole list as CSV.

**Turn it on when.** You keep terms in a spreadsheet or want a backup.

**Leave it off when.** You add terms one at a time.

**Needs.** Nothing else.

**Good to know.** Files up to 1 MB, in UTF-8. Import never removes a term.

**Where.** Labs › Vocabulary files (`labs.vocabulary_files`). The buttons are in General › Vocabulary.

**Asked as.** "Import a list of words into the vocabulary"; «Выгрузить словарь в CSV».

<!-- sources: src/labs/card.rs:111,385-387; src/labs/description.rs:243-245; src/labs/feature.rs:227; src/control/settings/registry.rs:395-398; docs/features/vocabulary.md:48-64,452-461 -->
