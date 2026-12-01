//! A release's highlights: the few things it brings worth a line on the
//! What's new page (`rune_ui::whats_new`), written by hand in English and
//! Russian, each naming where it is so the page can offer Open. Front
//! matter carries them as a list under `highlights:`:
//!
//! ```yaml
//! highlights:
//!   - en: AI cleanup on Codex, with your ChatGPT plan
//!     ru: ИИ-очистка через Codex по вашей подписке ChatGPT
//!     open: dictation_processing.server.runs_on
//!   - en: An About pane, with the version and Check for updates
//!     ru: Раздел «О программе» с версией и проверкой обновлений
//!     open: About
//! ```
//!
//! `open` is optional: a `hex settings` key (`ui_language`, a Labs
//! feature's `labs.files`), or a place as Assistant's answers name it, in
//! English (`Meetings › Settings`, `Labs › Files`, `About`).

/// One highlight.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Highlight {
    pub en: String,
    pub ru: String,
    /// Where Open leads, if anywhere.
    pub open: Option<String>,
}

impl Highlight {
    /// Its words in the window's language: Russian in a Russian window,
    /// English in every other.
    pub fn text(&self) -> &str {
        if crate::desktop::i18n::window_code() == "ru" && !self.ru.is_empty() {
            &self.ru
        } else {
            &self.en
        }
    }
}

/// The `highlights:` list of a note's front matter, in order. An item
/// starts at `- en:` (or `- ru:`, `- open:`) and takes the indented
/// `en:`, `ru:` and `open:` lines under it; the list ends at the next line
/// that isn't indented.
pub(super) fn parse(front: &str) -> Vec<Highlight> {
    let mut items: Vec<Highlight> = Vec::new();
    let mut inside = false;
    for line in front.lines() {
        if !inside {
            inside = line.trim_end() == "highlights:";
            continue;
        }
        if !line.starts_with(' ') {
            break;
        }
        let mut field = line.trim_start();
        if let Some(rest) = field.strip_prefix("- ") {
            items.push(Highlight::default());
            field = rest.trim_start();
        }
        let (Some(item), Some((name, value))) = (items.last_mut(), field.split_once(':')) else {
            continue;
        };
        let value = value.trim().to_owned();
        match name.trim() {
            "en" => item.en = value,
            "ru" => item.ru = value,
            "open" if !value.is_empty() => item.open = Some(value),
            _ => {}
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_reads_each_item_with_its_languages_and_place() {
        let front = "version: 3.3.0-vibe.6\nhighlights:\n  - en: Files transcribes audio\n    \
                     ru: Файлы расшифровывают аудио\n    open: labs.files\n  - ru: Раздел «О \
                     программе»: версия\n    en: An About pane: the version\n\nlabs: [files]\n";
        let items = parse(front);
        assert_eq!(
            items,
            [
                Highlight {
                    en: "Files transcribes audio".into(),
                    ru: "Файлы расшифровывают аудио".into(),
                    open: Some("labs.files".into()),
                },
                Highlight {
                    en: "An About pane: the version".into(),
                    ru: "Раздел «О программе»: версия".into(),
                    open: None,
                },
            ]
        );
        assert!(parse("version: next\nlabs: []\n").is_empty());
    }

    #[test]
    fn a_russian_window_reads_russian_and_any_other_english() {
        let item = Highlight {
            en: "Assistant".into(),
            ru: "Ассистент".into(),
            open: None,
        };
        for (code, expected) in [
            ("ru", "Ассистент"),
            ("en", "Assistant"),
            ("hu", "Assistant"),
        ] {
            crate::desktop::i18n::apply(Some(code));
            assert_eq!(item.text(), expected, "{code}");
        }
        crate::desktop::i18n::apply(Some("en"));
    }
}
