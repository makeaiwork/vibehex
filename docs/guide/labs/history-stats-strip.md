---
feature: history-stats-strip
key: labs.history_stats_strip
title: Stats on History
for: []
ask: Show your dictation totals in a strip at the top of History?
group: History
os: every OS
vibehex: false
---

# Stats on History

**What it does.** Shows Dictation stats' six headline numbers (dictations, words, time saved, words per minute, streak, busiest hour) in one row above History's list.

**Turn it on when.** You like your totals at a glance.

**Leave it off when.** You want History's list to start at the top.

**Needs.** Labs › Dictation stats on, and at least one counted dictation.

**Where.** Labs › Stats on History (`labs.history_stats_strip`). Related: Labs › Dictation stats (`labs.history_stats`).

**Asked as.** "Show my word count at the top of History"; «Статистика диктовок вверху истории».

<!-- sources: src/labs/card.rs:58-59,258-260; src/labs/description.rs:118-120; src/labs/feature.rs:186; src/labs/gates.rs:319-329; src/control/settings/registry.rs:620-624; src/rune_ui/history/stats.rs:35-40,144-260; src/rune_ui/history.rs:261-269; docs/guide/labs/history-stats.md -->
