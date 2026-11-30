---
feature: hide-meeting-menu-bar-timer
key: labs.hide_meeting_menu_bar_timer
title: Hide meeting timer in menu bar
for: []
ask: Hide the running meeting timer next to the menu bar icon?
group: Meetings
os: macOS
vibehex: false
---

# Hide meeting timer in menu bar

**What it does.** While a meeting records, only the recording icon shows in the menu bar, without the elapsed time beside it.

**Turn it on when.** Your menu bar is crowded, or the ticking time distracts you.

**Leave it off when.** You like seeing how long you've been recording.

**Needs.** macOS and Meetings turned on.

**Good to know.** The menu still shows the elapsed time.

**Where.** Labs › Hide meeting timer in menu bar (`labs.hide_meeting_menu_bar_timer`).

**Asked as.** "Remove the recording timer from the menu bar"; «Убрать таймер записи из строки меню».

<!-- sources: src/labs/card.rs:133,451-453; src/labs/description.rs:309-311; src/labs/feature.rs:249; src/control/settings/registry.rs:788-792,1220; src/labs/gates.rs:64-70; src/rune_ui/labs.rs:767-768; src/macos_rune/status_item.rs:960-1005 -->
