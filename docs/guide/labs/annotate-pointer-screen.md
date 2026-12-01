---
feature: annotate-pointer-screen
key: labs.annotate_pointer_screen
title: Record the screen under the pointer
for: []
ask: Record the monitor your pointer is on when capturing on Wayland?
group: Annotate
os: Linux
vibehex: false
---

# Record the screen under the pointer

**What it does.** On Wayland, Annotate keeps recording the first monitor you chose. With this on, a screen capture records the monitor under your pointer; the dialog shows once per monitor.

**Turn it on when.** You use Annotate on Linux with two or more monitors.

**Leave it off when.** You have one monitor, or always record the same one.

**Needs.** Linux on Wayland, with a desktop that reports the pointer's monitor (on wlroots, a hardware cursor too); otherwise it records the remembered monitor.

**Where.** Labs › Record the screen under the pointer (`labs.annotate_pointer_screen`).

**Asked as.** "Annotate records the wrong monitor"; «Записывать экран, где курсор».

<!-- sources: src/labs/card.rs:76,307-309; src/labs/description.rs:164-166; src/labs/feature.rs:203; src/labs/gates.rs:442-447; src/control/settings/registry.rs:762-766; src/capture_host.rs:508-540; docs/features/capture.md:115-162 -->
