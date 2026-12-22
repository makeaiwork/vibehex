//! The picker's lines on the speech models VibeHex adds to Hex's catalog
//! (GigaAM v4 and Multilingual v2), keyed by the English source string: the
//! six columns of [`super::super::TRANSLATIONS`] (Polish, Chinese
//! (Simplified), Japanese, German, Spanish, Ukrainian), then French,
//! Brazilian Portuguese, and Russian.

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Russian and English, with punctuation. A small download", ["Rosyjski i angielski, z interpunkcją. Mały plik", "俄语和英语，带标点。下载较小", "ロシア語と英語、句読点付き。ダウンロードは小さめ", "Russisch und Englisch, mit Satzzeichen. Ein kleiner Download", "Ruso e inglés, con puntuación. Una descarga pequeña", "Російська й англійська, з розділовими знаками. Мале завантаження"]),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", ["Rosyjski, angielski i 19 innych, w tym kazachski i uzbecki", "俄语、英语和另外 19 种语言，包括哈萨克语和乌兹别克语", "ロシア語、英語、ほか 19 言語。カザフ語とウズベク語も", "Russisch, Englisch und 19 weitere, darunter Kasachisch und Usbekisch", "Ruso, inglés y 19 más, entre ellos kazajo y uzbeko", "Російська, англійська та ще 19 мов, серед них казахська й узбецька"]),
];

/// French.
#[rustfmt::skip]
pub(in super::super) const FRENCH: &[(&str, &str)] = &[
    ("Russian and English, with punctuation. A small download", "Russe et anglais, avec ponctuation. Un petit téléchargement"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Russe, anglais et 19 autres langues, dont le kazakh et l'ouzbek"),
];

/// Brazilian Portuguese.
#[rustfmt::skip]
pub(in super::super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Russian and English, with punctuation. A small download", "Russo e inglês, com pontuação. Um download pequeno"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Russo, inglês e mais 19 idiomas, entre eles cazaque e uzbeque"),
];

/// Russian.
#[rustfmt::skip]
pub(in super::super) const RUSSIAN: &[(&str, &str)] = &[
    ("Russian and English, with punctuation. A small download", "Русский и английский, с пунктуацией. Небольшая загрузка"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Русский, английский и ещё 19 языков, среди них казахский и узбекский"),
];
