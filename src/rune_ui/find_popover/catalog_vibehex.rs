//! VibeHex: the fork's rows in the search index, under the same condition as
//! each row is drawn: the switches that left Labs for the ordinary settings
//! (`general::vibehex_rows`), the cloud speech model's, AI cleanup's, and the
//! settings of Files and Assistant.

use super::*;
use crate::app_settings::CleanupRunsOn;
use crate::rune_ui::{general, history, picker};

/// The built-in cleanup models' rows: their keys and names.
static LOCAL_MODELS: std::sync::LazyLock<Vec<(String, &str)>> = std::sync::LazyLock::new(|| {
    crate::dictation::cleanup_server::local_models::MODELS
        .iter()
        .map(|model| (format!("local-model-{}", model.id), model.name))
        .collect()
});

/// A base feature's switch, under the name and line its row draws.
#[allow(clippy::too_many_arguments)]
pub(super) fn switch(
    ui: &Ui,
    c: &mut Catalog,
    pane: Pane,
    key: &'static str,
    section: Option<&'static str>,
    feature: Feature,
    keywords: &'static str,
) {
    if general::vibehex_rows::offered(ui, feature) {
        c.add(pane, key, section, tr_both(feature.title()))
            .about(tr(feature.summary()))
            .keywords(keywords);
    }
}

/// General's recorded shortcuts.
pub(super) fn shortcuts(ui: &Ui, c: &mut Catalog) {
    let g = Pane::General;
    if Feature::StopShortcut.on(&ui.settings) {
        c.add(g, "stop-shortcut", None, tr_both("Stop shortcut"))
            .about(tr("Finishes the recording and pastes it"))
            .keywords("finish end hotkey keybind");
    }
    if Feature::VocabularyQuickAdd.on(&ui.settings) {
        c.add(
            g,
            "vocabulary-add",
            None,
            tr_both("Add selection to vocabulary"),
        )
        .about(tr(
            "Select a misheard word anywhere, then press this shortcut",
        ))
        .keywords("quick add word dictionary hotkey keybind");
    }
}

/// General's other rows (`page_v2` puts each in its group by key).
pub(super) fn general(ui: &Ui, c: &mut Catalog) {
    let g = Pane::General;
    if picker::cloud::is_chosen(ui) {
        c.add(g, "cloud-key-row", None, tr_both("OpenAI API key"))
            .keywords("cloud speech transcribe gpt key token");
        c.add(g, "cloud-prompt-on", None, tr_both("Recognition prompt"))
            .about(tr("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio"))
            .keywords("cloud speech hint context openai");
    }
    switch(
        ui,
        c,
        g,
        "lab-cancel-any-mode",
        None,
        Feature::CancelAnyMode,
        "escape cancel shortcut hold",
    );
    switch(
        ui,
        c,
        g,
        "lab-vocabulary-spellings",
        None,
        Feature::VocabularySpellings,
        "dictionary misheard sounds like",
    );
    switch(
        ui,
        c,
        g,
        "lab-vocabulary-quick-add",
        None,
        Feature::VocabularyQuickAdd,
        "add selected word dictionary shortcut",
    );
    if ui.platform.caps.screen_vocabulary && ui.settings.screen_vocabulary {
        c.add(
            g,
            "screen-vocabulary-cleanup",
            None,
            tr_both("Also give them to AI cleanup"),
        )
        .keywords("names words on screen vocabulary ai cleanup");
    }
    switch(
        ui,
        c,
        g,
        "lab-lower-every-app",
        None,
        Feature::LowerEveryApp,
        "duck mute volume monitor hdmi music",
    );
    if general::vibehex_rows::lowers_without_permission(ui) {
        c.add(
            g,
            "lower-every-app-audio",
            None,
            tr_both("Screen & System Audio Recording"),
        )
        .about(tr(
            "Lets VibeHex turn down apps macOS can't, such as on a monitor",
        ))
        .keywords("permission system audio allow privacy");
    }
    switch(
        ui,
        c,
        g,
        "lab-recent-dictations",
        None,
        Feature::RecentDictations,
        "menu bar recent history copy",
    );
    switch(
        ui,
        c,
        g,
        "lab-history-stats",
        None,
        Feature::HistoryStats,
        "history statistics words streak chart",
    );
}

/// Output's AI cleanup section and its text switches.
pub(super) fn output(ui: &Ui, c: &mut Catalog) {
    let o = Pane::Output;
    if ui.settings.labs.ai_cleanup_server {
        let section = Some(tr("AI cleanup"));
        c.add(
            o,
            "ai-cleanup-enabled",
            section,
            tr_both("Clean up with AI"),
        )
        .about(tr(
            "Every dictation is rewritten with your instructions and vocabulary",
        ))
        .keywords("clean up what I say rewrite llm post processing");
        c.add(o, "ai-cleanup-runs-on", section, tr_both("Runs on"))
            .keywords("engine opencode openrouter codex chatgpt openai ollama lm studio built in local server");
        match ui.settings.dictation_processing.server.runs_on {
            CleanupRunsOn::Openrouter | CleanupRunsOn::Openai | CleanupRunsOn::Custom => {
                if ui.settings.dictation_processing.server.runs_on == CleanupRunsOn::Custom {
                    c.add(o, "ai-cleanup-url-row", section, shown("URL"))
                        .keywords("server address endpoint");
                }
                c.add(o, "ai-cleanup-model-row", section, tr_both("Model"))
                    .keywords("ai cleanup model llm");
                c.add(o, "ai-cleanup-key-row", section, tr_both("API key"))
                    .keywords("token secret openai openrouter");
            }
            // Codex's rows show once it is signed in.
            CleanupRunsOn::Codex if ui.output.cleanup.codex.signed_in() == Some(true) => {
                c.add(o, "ai-cleanup-codex-model-row", section, tr_both("Model"))
                    .keywords("ai cleanup codex chatgpt model");
                c.add(o, "ai-cleanup-codex-effort", section, tr_both("Reasoning"))
                    .keywords("ai cleanup codex effort thinking low medium high");
                c.add(
                    o,
                    "ai-cleanup-codex-wait",
                    section,
                    tr_both("Wait for Codex"),
                )
                .keywords("ai cleanup timeout seconds");
                c.add(o, "ai-cleanup-codex-usage", section, tr_both("Plan usage"))
                    .keywords("ai cleanup codex chatgpt limit quota");
            }
            CleanupRunsOn::Local => {
                for (key, name) in LOCAL_MODELS.iter() {
                    c.add(o, key, section, shown(name))
                        .keywords("ai cleanup built in local model download");
                }
            }
            CleanupRunsOn::Codex | CleanupRunsOn::Opencode => {}
        }
        c.add(
            o,
            "ai-cleanup-instructions",
            section,
            tr_both("Custom instructions"),
        )
        .keywords("prompt rules ai cleanup");
        let feature = Feature::CursorContext;
        let keywords = "text before after around cursor context";
        switch(ui, c, o, "lab-cursor-context", section, feature, keywords);
        let feature = Feature::CleanupProgress;
        let keywords = "progress hud overlay cleaning up";
        switch(ui, c, o, "lab-cleanup-progress", section, feature, keywords);
    }
    let text = Some(tr("Text"));
    let feature = Feature::FillerWords;
    switch(
        ui,
        c,
        o,
        "lab-filler-words",
        text,
        feature,
        "ums ers remove",
    );
    let feature = Feature::OutputFixes;
    switch(
        ui,
        c,
        o,
        "lab-output-fixes",
        text,
        feature,
        "fix replace again",
    );
    let feature = Feature::SmartSpacing;
    switch(
        ui,
        c,
        o,
        "lab-smart-spacing",
        text,
        feature,
        "space capital",
    );
}

/// Meetings › Settings' Notes and Questions sections.
pub(super) fn notes(ui: &Ui, c: &mut Catalog, on: bool) {
    let m = Pane::Meetings;
    let meetings = &ui.settings.meetings;
    if !on {
        return;
    }
    let section = Some(tr("Notes"));
    c.add(m, "meeting-notes-writer", section, tr_both("Written by"))
        .keywords("notes summary title writer engine model ai codex opencode apple intelligence");
    if (meetings.notes.writer.as_deref()).is_some_and(|writer| writer.starts_with("codex")) {
        c.add(m, "meeting-notes-effort", section, tr_both("Reasoning"))
            .keywords("notes codex effort thinking low medium high");
    }
    // As its row (`meeting_notes`): with no writer there is nothing to prompt.
    if meetings.notes.writer.is_some() {
        c.add(
            m,
            "meeting-notes-prompt",
            section,
            tr_both("Summary prompt"),
        )
        .keywords("notes instructions prompt template");
    }
    if ui.settings.labs.ai_cleanup_server {
        let section = Some(tr("Questions"));
        c.add(
            m,
            "meeting-questions",
            section,
            tr_both("Ask about a meeting"),
        )
        .about(tr("Adds a chat under each finished recording"))
        .keywords("questions chat ask recording");
        if meetings.questions.enabled {
            c.add(
                m,
                "meeting-questions-engine",
                section,
                tr_both("Questions run on"),
            )
            .keywords("questions chat engine model reasoning");
        }
    }
}

/// Files › Settings and Assistant › Settings, which [`reveal`] opens.
pub(super) fn panes(ui: &Ui, c: &mut Catalog) {
    if Pane::Files.shown(ui) {
        files(ui, c);
    }
    if Pane::Assistant.shown(ui) {
        assistant(c);
    }
}

fn files(ui: &Ui, c: &mut Catalog) {
    let f = Pane::Files;
    let files = &ui.settings.files;
    let transcription = Some(tr("Transcription"));
    c.add(f, "files-model", transcription, tr_both("Model"))
        .keywords("files speech model transcribe audio video");
    let selection = files
        .transcription
        .as_ref()
        .unwrap_or(&ui.settings.transcription);
    if history::language_choices(selection.model).is_some() {
        c.add(f, "files-language", transcription, tr_both("Language"))
            .keywords("files spoken language");
    }
    c.add(
        f,
        "files-vocabulary",
        transcription,
        tr_both("Use vocabulary"),
    )
    .keywords("files names terms dictionary");
    c.add(
        f,
        "files-timestamps",
        transcription,
        tr_both("Show timestamps"),
    )
    .keywords("files time codes");
    let cleanup = Some(tr("Cleanup"));
    c.add(
        f,
        "files-cleanup-after",
        cleanup,
        tr_both("Clean up after transcription"),
    )
    .keywords("files ai cleanup automatic");
    c.add(f, "files-engine", cleanup, tr_both("Runs on"))
        .keywords("files ai cleanup engine model");
    let config = crate::files::worker::Config::from_settings(&ui.settings);
    if config.cleanup_engine(None).effort().is_some() {
        c.add(f, "files-cleanup-effort", cleanup, tr_both("Reasoning"))
            .keywords("files cleanup codex effort thinking low medium high");
    }
    c.add(
        f,
        "files-default-prompt",
        cleanup,
        tr_both("Use the Default mode's prompt"),
    )
    .keywords("files cleanup instructions");
    let requests = Some(tr("Requests"));
    c.add(f, "files-request-engine", requests, tr_both("Runs on"))
        .keywords("files summary action items engine model");
    if config.request_engine(None, None).effort().is_some() {
        c.add(f, "files-request-effort", requests, tr_both("Reasoning"))
            .keywords("files requests codex effort thinking low medium high");
    }
    c.add(f, "files-quick", requests, tr_both("Quick requests"))
        .keywords("files prompts summary action items buttons");
}

fn assistant(c: &mut Catalog) {
    let a = Pane::Assistant;
    c.add(a, "assistant-engine", Some(tr("Model")), tr_both("Runs on"))
        .keywords("assistant engine model codex");
    let conversations = Some(tr("Conversations"));
    c.add(
        a,
        "assistant-keep",
        conversations,
        tr_both("Keep on this computer"),
    )
    .keywords("assistant chats history save");
    c.add(
        a,
        "assistant-clear",
        conversations,
        tr_both("Clear conversations"),
    )
    .keywords("assistant chats delete history");
    let reads = Some(tr("What it reads"));
    c.add(
        a,
        "assistant-send-settings",
        reads,
        tr_both("Your current settings"),
    )
    .keywords("assistant privacy");
    c.add(
        a,
        "assistant-recordings",
        reads,
        tr_both("Your meetings, files, and dictations"),
    )
    .keywords("assistant privacy history recall search");
    c.add(a, "assistant-web", reads, tr_both("The web"))
        .keywords("assistant internet search");
}
