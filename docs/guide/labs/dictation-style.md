---
feature: dictation-style
key: labs.dictation_style
title: Dictation style
for: []
ask: Write every dictation as Polished, Casual, Notes or Verbatim?
group: Output
os: every OS
vibehex: false
---

# Dictation style

**What it does.** Formats each dictation in a style you pick, with simple rules and no AI model: Polished (full sentences, fillers trimmed), Casual (texting), Notes (short lines, lists) or Verbatim. It runs after AI cleanup.

**Turn it on when.** You want one shape everywhere.

**Leave it off when.** AI cleanup already writes the text the way you want.

**Needs.** Nothing else. Polished is the starting style.

**Good to know.** Some rules are English only.

**Where.** Labs › Dictation style (`labs.dictation_style`); Style (`labs.dictation_style_choice`).

**Asked as.** "Make dictations look like text messages"; «Как сделать диктовку списком».

<!-- sources: src/labs/card.rs:120,412-414; src/labs/description.rs:270-272; src/labs/feature.rs:236; src/labs/gates.rs:633-641; src/control/settings/registry.rs:942-952; src/app_settings/labs.rs:40-70,668; src/dictation/style.rs:1-60,100-108; src/dictation/processor.rs:586,822-829; src/rune_ui/output.rs:241-245,432-470 -->
