---
feature: backup-microphone
key: labs.backup_microphone
title: Backup microphone
for: []
group: Dictation
os: macOS
vibehex: false
---

# Backup microphone

**What it does.** When your microphone is connected but silent, such as a wireless receiver whose transmitter is off, the backup records that dictation and no words are lost.

**Turn it on when.** You use a wireless microphone and forget to switch it on.

**Leave it off when.** You have one microphone.

**Needs.** macOS and a second microphone.

**Good to know.** The card picks the backup, System default to start with (`labs.backup_microphone_device`). The next dictation tries your own microphone again.

**Where.** Labs › Backup microphone (`labs.backup_microphone`).

**Asked as.** "My wireless mic was off and nothing was recorded"; «Запасной микрофон».

<!-- sources: src/labs/card.rs, src/labs/description.rs, src/labs/feature.rs (BackupMicrophone) -->
