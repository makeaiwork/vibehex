//! The picker's lines on the speech models VibeHex adds to Hex's catalog
//! (GigaAM v4 and Multilingual v2, TinyASR), keyed by the English source string: the
//! six columns of [`super::super::TRANSLATIONS`] (Polish, Chinese
//! (Simplified), Japanese, German, Spanish, Ukrainian), then French,
//! Brazilian Portuguese, and Russian.

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Russian and English, with punctuation. A small download", ["Rosyjski i angielski, z interpunkcją. Mały plik", "俄语和英语，带标点。下载较小", "ロシア語と英語、句読点付き。ダウンロードは小さめ", "Russisch und Englisch, mit Satzzeichen. Ein kleiner Download", "Ruso e inglés, con puntuación. Una descarga pequeña", "Російська й англійська, з розділовими знаками. Мале завантаження"]),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", ["Rosyjski, angielski i 19 innych, w tym kazachski i uzbecki", "俄语、英语和另外 19 种语言，包括哈萨克语和乌兹别克语", "ロシア語、英語、ほか 19 言語。カザフ語とウズベク語も", "Russisch, Englisch und 19 weitere, darunter Kasachisch und Usbekisch", "Ruso, inglés y 19 más, entre ellos kazajo y uzbeko", "Російська, англійська та ще 19 мов, серед них казахська й узбецька"]),
    ("Over 70 languages in small downloads, and it reads your vocabulary", ["Ponad 70 języków w małych plikach, czyta też twój słownik", "70 多种语言，下载较小，并会读取你的词汇表", "70 以上の言語、ダウンロードは小さめ。用語集も読み取ります", "Über 70 Sprachen in kleinen Downloads, und es liest dein Vokabular", "Más de 70 idiomas en descargas pequeñas, y lee tu vocabulario", "Понад 70 мов у малих завантаженнях, і читає ваш словник"]),
    ("Tuned for Russian with IT terms. A small download", ["Dostrojony do rosyjskiego z terminami IT. Mały plik", "针对带 IT 术语的俄语调优。下载较小", "IT 用語まじりのロシア語向けに調整。ダウンロードは小さめ", "Auf Russisch mit IT-Begriffen abgestimmt. Ein kleiner Download", "Ajustado para ruso con términos de TI. Una descarga pequeña", "Донавчена на російській з ІТ-термінами. Мале завантаження"]),
];

/// French.
#[rustfmt::skip]
pub(in super::super) const FRENCH: &[(&str, &str)] = &[
    ("Russian and English, with punctuation. A small download", "Russe et anglais, avec ponctuation. Un petit téléchargement"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Russe, anglais et 19 autres langues, dont le kazakh et l'ouzbek"),
    ("Over 70 languages in small downloads, and it reads your vocabulary", "Plus de 70 langues en petits téléchargements, et il lit votre vocabulaire"),
    ("Tuned for Russian with IT terms. A small download", "Ajusté pour le russe avec des termes informatiques. Un petit téléchargement"),
];

/// Brazilian Portuguese.
#[rustfmt::skip]
pub(in super::super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Russian and English, with punctuation. A small download", "Russo e inglês, com pontuação. Um download pequeno"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Russo, inglês e mais 19 idiomas, entre eles cazaque e uzbeque"),
    ("Over 70 languages in small downloads, and it reads your vocabulary", "Mais de 70 idiomas em downloads pequenos, e lê seu vocabulário"),
    ("Tuned for Russian with IT terms. A small download", "Ajustado para russo com termos de TI. Um download pequeno"),
];

/// Russian.
#[rustfmt::skip]
pub(in super::super) const RUSSIAN: &[(&str, &str)] = &[
    ("Russian and English, with punctuation. A small download", "Русский и английский, с пунктуацией. Небольшая загрузка"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Русский, английский и ещё 19 языков, среди них казахский и узбекский"),
    ("Over 70 languages in small downloads, and it reads your vocabulary", "Больше 70 языков, небольшие загрузки, читает ваш словарь"),
    ("Tuned for Russian with IT terms. A small download", "Дообучена на русской речи с IT-терминами. Небольшая загрузка"),
];
