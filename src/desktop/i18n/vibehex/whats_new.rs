//! What's new's own words (`rune_ui/whats_new_releases.rs`): the six
//! columns of [`super::super::TRANSLATIONS`] (Polish, Chinese (Simplified),
//! Japanese, German, Spanish, Ukrainian), then French, Brazilian
//! Portuguese, Russian, Hungarian, Turkish and Italian. The release highlights
//! carry their own English and Russian in the release notes.

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Not sure where to start?", ["Nie wiesz, od czego zacząć?", "不知道从哪里开始？", "何から始めればいいか迷ったら", "Unsicher, womit du anfangen sollst?", "¿No sabes por dónde empezar?", "Не знаєте, з чого почати?"]),
    ("Assistant picks the new Labs features that suit how you use VibeHex", ["Asystent wybiera nowe funkcje Laboratorium, które pasują do tego, jak używasz VibeHex", "助手会挑出适合你使用 VibeHex 方式的实验室新功能", "アシスタントが、あなたの VibeHex の使い方に合うラボの新機能を選びます", "Der Assistent wählt die neuen Labs-Funktionen, die zu deiner Nutzung von VibeHex passen", "El asistente elige las nuevas funciones de Labs que encajan con cómo usas VibeHex", "Асистент добирає нові функції Лабораторії, що пасують до того, як ви користуєтеся VibeHex"]),
    ("Ask Assistant what fits me", ["Zapytaj Asystenta, co mi pasuje", "问助手什么适合我", "自分に合うものをアシスタントに聞く", "Den Assistenten fragen, was zu mir passt", "Preguntar al asistente qué me conviene", "Запитати асистента, що мені підходить"]),
    ("Not released yet", ["Jeszcze niewydane", "尚未发布", "未リリース", "Noch nicht veröffentlicht", "Aún sin publicar", "Ще не випущено"]),
    ("Turned on for everyone", ["Włączone dla wszystkich", "已为所有人开启", "全員に対してオンになった機能", "Für alle eingeschaltet", "Activado para todos", "Увімкнено для всіх"]),
];

#[rustfmt::skip]
pub(in super::super) const FRENCH: &[(&str, &str)] = &[
    ("Not sure where to start?", "Vous ne savez pas par où commencer ?"),
    ("Assistant picks the new Labs features that suit how you use VibeHex", "L'Assistant choisit les nouvelles fonctions de Labs adaptées à votre usage de VibeHex"),
    ("Ask Assistant what fits me", "Demander à l'Assistant ce qui me convient"),
    ("Not released yet", "Pas encore publiée"),
    ("Turned on for everyone", "Activé pour tout le monde"),
];

#[rustfmt::skip]
pub(in super::super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Not sure where to start?", "Não sabe por onde começar?"),
    ("Assistant picks the new Labs features that suit how you use VibeHex", "O Assistente escolhe os novos recursos do Labs que combinam com o seu jeito de usar o VibeHex"),
    ("Ask Assistant what fits me", "Perguntar ao Assistente o que combina comigo"),
    ("Not released yet", "Ainda não lançada"),
    ("Turned on for everyone", "Ativado para todos"),
];

#[rustfmt::skip]
pub(in super::super) const RUSSIAN: &[(&str, &str)] = &[
    ("Not sure where to start?", "Не знаете, с чего начать?"),
    ("Assistant picks the new Labs features that suit how you use VibeHex", "Ассистент подберёт новые функции Лаборатории под то, как вы пользуетесь VibeHex"),
    ("Ask Assistant what fits me", "Спросить Ассистента, что мне подходит"),
    ("Not released yet", "Ещё не вышла"),
    ("Turned on for everyone", "Включено у всех"),
];

#[rustfmt::skip]
pub(in super::super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Not sure where to start?", "Nem tudja, hol kezdje?"),
    ("Assistant picks the new Labs features that suit how you use VibeHex", "Az Assistant kiválasztja azokat az új Labor-funkciókat, amelyek illenek ahhoz, ahogyan a VibeHexet használja"),
    ("Ask Assistant what fits me", "Megkérdezem az Assistantot, mi illik hozzám"),
    ("Not released yet", "Még nem jelent meg"),
    ("Turned on for everyone", "Mindenkinél bekapcsolva"),
];

#[rustfmt::skip]
pub(in super::super) const TURKISH: &[(&str, &str)] = &[
    ("Not sure where to start?", "Nereden başlayacağınızdan emin değil misiniz?"),
    ("Assistant picks the new Labs features that suit how you use VibeHex", "Assistant, VibeHex'i kullanma biçiminize uyan yeni Labs özelliklerini seçer"),
    ("Ask Assistant what fits me", "Assistant'a bana neyin uyduğunu sor"),
    ("Not released yet", "Henüz yayımlanmadı"),
    ("Turned on for everyone", "Herkes için açıldı"),
];

#[rustfmt::skip]
pub(in super::super) const ITALIAN: &[(&str, &str)] = &[
    ("Not sure where to start?", "Non sai da dove cominciare?"),
    ("Assistant picks the new Labs features that suit how you use VibeHex", "L'Assistente sceglie le nuove funzioni di Labs adatte a come usi VibeHex"),
    ("Ask Assistant what fits me", "Chiedi all'Assistente cosa fa per me"),
    ("Not released yet", "Non ancora pubblicata"),
    ("Turned on for everyone", "Attivato per tutti"),
];
