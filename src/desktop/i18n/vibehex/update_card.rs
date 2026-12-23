//! The sidebar's update card (`rune_ui/sidebar_update.rs`): the six columns
//! of [`super::super::TRANSLATIONS`] (Polish, Chinese (Simplified), Japanese,
//! German, Spanish, Ukrainian), then French, Brazilian Portuguese, Russian,
//! Hungarian, Turkish and Italian.

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Update is ready", ["Aktualizacja gotowa", "更新已就绪", "アップデートの準備完了", "Update ist bereit", "Actualización lista", "Оновлення готове"]),
    ("What's new in {version}", ["Co nowego w {version}", "{version} 新功能", "{version} の新機能", "Neu in {version}", "Novedades de {version}", "Що нового в {version}"]),
    ("Restart", ["Uruchom ponownie", "重启", "再起動", "Neu starten", "Reiniciar", "Перезапустити"]),
    ("Switch", ["Przełącz", "切换", "切り替える", "Wechseln", "Cambiar", "Перейти"]),
];

#[rustfmt::skip]
pub(in super::super) const FRENCH: &[(&str, &str)] = &[
    ("Update is ready", "Mise à jour prête"),
    ("What's new in {version}", "Nouveautés de {version}"),
    ("Restart", "Redémarrer"),
    ("Switch", "Changer"),
];

#[rustfmt::skip]
pub(in super::super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Update is ready", "Atualização pronta"),
    ("What's new in {version}", "Novidades da {version}"),
    ("Restart", "Reiniciar"),
    ("Switch", "Mudar"),
];

#[rustfmt::skip]
pub(in super::super) const RUSSIAN: &[(&str, &str)] = &[
    ("Update is ready", "Обновление готово"),
    ("What's new in {version}", "Что нового в {version}"),
    ("Restart", "Перезапустить"),
    ("Switch", "Перейти"),
];

#[rustfmt::skip]
pub(in super::super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Update is ready", "A frissítés kész"),
    ("What's new in {version}", "Újdonságok: {version}"),
    ("Restart", "Újraindítás"),
    ("Switch", "Váltás"),
];

#[rustfmt::skip]
pub(in super::super) const TURKISH: &[(&str, &str)] = &[
    ("Update is ready", "Güncelleme hazır"),
    ("What's new in {version}", "{version} yenilikleri"),
    ("Restart", "Yeniden başlat"),
    ("Switch", "Geç"),
];

#[rustfmt::skip]
pub(in super::super) const ITALIAN: &[(&str, &str)] = &[
    ("Update is ready", "Aggiornamento pronto"),
    ("What's new in {version}", "Novità di {version}"),
    ("Restart", "Riavvia"),
    ("Switch", "Passa"),
];
