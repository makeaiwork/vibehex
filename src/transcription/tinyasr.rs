//! VibeHex: Telegram's TinyASR, one catalog model whose weights come in a
//! file per group of languages (a pack), 30 to 40 MB each. Russian's is
//! someone's fine-tune of Telegram's ([`RU_IT`]).
//!
//! The dictation language picks the pack: [`for_language`] turns the catalog
//! entry into the one that names that language's file, and everything that
//! downloads, checks, sizes, or loads the model asks for it first. A model
//! file's readiness, its receipt, and its folder are the GGUF models' own
//! (`models`). The engine is `crates/tinyasr`; `transcriber` runs it.
//!
//! A run is in one language. On Auto a detector shipped with the app hears
//! which of [`AUTO`], the languages of one file, a clip is in before the run
//! ([`chosen`]). The model takes the vocabulary and times every word.

#[cfg(target_os = "macos")]
pub(crate) mod transcriber;

use std::borrow::Cow;
use std::sync::LazyLock;

use super::definitions::{GgufArtifact, ModelDefinition, ModelRef, ModelRuntime};
use super::models::{AUTO_LANGUAGE, MODELS, TranscriptionModelId};

/// One downloadable file and the dictation languages it is used for.
pub(super) struct Pack {
    pub(super) artifact: GgufArtifact,
    languages: &'static [&'static str],
}

/// TinyASR-RU-IT (<https://huggingface.co/alesha-pro/TinyASR-RU-IT>): the
/// English, Russian, and Ukrainian file fine-tuned for Russian with English
/// terms. On 337 clips of people reading such Russian (CS-FLEURS) it got 17.4%
/// of words wrong against 23.7%, and 75% of the English words right against
/// 55%. Plain read Russian is about the same (6.1% against 5.9%), Ukrainian
/// too (6.3% against 6.8%), English worse (9.0% against 7.6%, 141 clips). So
/// Russian and Auto use it, and English and Ukrainian keep Telegram's file.
const RU_IT: Pack = Pack {
    artifact: GgufArtifact {
        filename: Cow::Borrowed("en-ru-uk.tzf.gz"),
        stored_as: Some("tinyasr-ru-it.tzf.gz"),
        revision: "c3d8df9b27118436ae9df41742723c4b245c2f48",
        repository: "alesha-pro/TinyASR-RU-IT",
        bytes: 33_390_600,
        sha256: Cow::Borrowed("19095dbbc304eb28293facf1270681c0ebb316311901f8fd925fce3454119645"),
        architecture: "tinyasr",
        variant: Cow::Borrowed("ru-it"),
    },
    languages: &["ru"],
};

/// The repository's state on 2026-12-29, which `crates/tinyasr` reads.
const REVISION: &str = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239";

/// `$file` in the repository's `models` folder, stored under a name of its
/// own: the models folder is flat and holds every model.
macro_rules! pack {
    ($file:literal, $bytes:literal, $sha256:literal, $languages:expr) => {
        Pack {
            artifact: GgufArtifact {
                filename: Cow::Borrowed(concat!("models/", $file, ".tzf.gz")),
                stored_as: Some(concat!("tinyasr-", $file, ".tzf.gz")),
                revision: REVISION,
                repository: "TelegramMessenger/TinyASR",
                bytes: $bytes,
                sha256: Cow::Borrowed($sha256),
                architecture: "tinyasr",
                variant: Cow::Borrowed($file),
            },
            languages: $languages,
        }
    };
}

/// Every pack VibeHex uses. English and Bangla are in several files; each is
/// listed where upstream's own benchmark measures it. `en-fa` is left out:
/// both of its languages have a better file.
#[rustfmt::skip]
pub(super) const PACKS: &[Pack] = &[
    RU_IT,
    pack!("en-ru-uk", 33_400_935, "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53", &["en", "uk"]),
    pack!("en-es-it-pt", 32_201_841, "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20", &["es", "it", "pt"]),
    pack!("fr-de", 32_274_593, "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226", &["fr", "de"]),
    pack!("pl-cs-sk", 31_813_763, "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd", &["pl", "cs", "sk"]),
    pack!("nl-sv-no-da-is-af", 38_278_216, "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234", &["nl", "sv", "no", "nn", "da", "is", "af"]),
    pack!("hu-fi-et", 37_774_766, "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353", &["hu", "fi", "et"]),
    pack!("lt-lv", 36_807_639, "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991", &["lt", "lv"]),
    pack!("ro-sq", 36_809_390, "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91", &["ro", "sq"]),
    pack!("bg-sr-hr-bs-sl-mk", 36_792_910, "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189", &["bg", "sr", "hr", "bs", "sl", "mk"]),
    pack!("el", 35_845_004, "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361", &["el"]),
    pack!("be", 36_771_925, "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744", &["be"]),
    pack!("tr-az", 31_313_496, "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78", &["tr", "az"]),
    pack!("ka-hy", 36_813_389, "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b", &["ka", "hy"]),
    pack!("kk-ky", 37_766_858, "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12", &["kk", "ky"]),
    pack!("uz", 34_192_838, "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546", &["uz"]),
    pack!("tt-ba", 37_754_681, "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052", &["tt", "ba"]),
    pack!("tg", 36_742_394, "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69", &["tg"]),
    pack!("tk", 36_778_359, "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967", &["tk"]),
    pack!("mn", 36_715_471, "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295", &["mn"]),
    pack!("ku", 36_787_158, "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8", &["ku"]),
    pack!("ar", 31_288_180, "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3", &["ar"]),
    pack!("he", 37_799_563, "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365", &["he"]),
    pack!("fa", 35_815_690, "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f", &["fa"]),
    pack!("am", 36_730_123, "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827", &["am"]),
    pack!("hi-mr-ur", 31_845_582, "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed", &["hi", "mr", "ur"]),
    pack!("bn", 35_834_382, "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791", &["bn"]),
    pack!("gu-bn-pa-si-or-as", 38_290_793, "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d", &["gu", "pa", "si", "or", "as"]),
    pack!("ta-te-kn-ml", 38_749_394, "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853", &["ta", "te", "kn", "ml"]),
    pack!("zh", 37_248_428, "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59", &["zh"]),
    pack!("yue", 39_728_127, "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e", &["yue"]),
    pack!("ja", 38_764_152, "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7", &["ja"]),
    pack!("ko", 37_771_646, "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0", &["ko"]),
    pack!("vi", 36_794_068, "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe", &["vi"]),
    pack!("th-lo", 36_804_870, "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8", &["th", "lo"]),
    pack!("my", 35_838_550, "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce", &["my"]),
    pack!("en-km", 30_127_841, "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590", &["km"]),
    pack!("id-ms", 31_307_736, "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac", &["id", "ms"]),
];

/// Every language of [`PACKS`], in its order.
pub(super) const LANGUAGES: &[&str] = &[
    "ru", "en", "uk", "es", "it", "pt", "fr", "de", "pl", "cs", "sk", "nl", "sv", "no", "nn", "da",
    "is", "af", "hu", "fi", "et", "lt", "lv", "ro", "sq", "bg", "sr", "hr", "bs", "sl", "mk", "el",
    "be", "tr", "az", "ka", "hy", "kk", "ky", "uz", "tt", "ba", "tg", "tk", "mn", "ku", "ar", "he",
    "fa", "am", "hi", "mr", "ur", "bn", "gu", "pa", "si", "or", "as", "ta", "te", "kn", "ml", "zh",
    "yue", "ja", "ko", "vi", "th", "lo", "my", "km", "id", "ms",
];

/// What Auto picks among: the languages [`RU_IT`] speaks. Another file per
/// guess would have to be on disk already.
pub(super) const AUTO: &[&str] = &["en", "ru", "uk"];

/// How sure the detector must be to write Ukrainian where it might be
/// Russian. On FLEURS it took 2.3% of Russian clips for Ukrainian (6.7% of 3 s
/// cuts), 0.1% (0.5%) at this level, and kept 84% of Ukrainian ones; once a
/// clip was Ukrainian the next ones need no proof. It never confused either
/// with English on full clips.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const SURE_UKRAINIAN: f32 = 0.8;

/// The language of an Auto run: the detector's `guess` among `allowed`, or
/// for a clip with too little speech to tell, the `last` one heard, else
/// `preferred`, else the first allowed.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn chosen(
    guess: Option<(&str, f32)>,
    allowed: &[&'static str],
    last: Option<&str>,
    preferred: &str,
) -> &'static str {
    let known = |language: &str| allowed.iter().copied().find(|code| *code == language);
    match guess {
        Some(("uk", sure))
            if sure < SURE_UKRAINIAN && last != Some("uk") && known("ru").is_some() =>
        {
            "ru"
        }
        Some((language, _)) if known(language).is_some() => known(language).unwrap_or("en"),
        _ => last
            .and_then(known)
            .or_else(|| known(preferred))
            .or_else(|| allowed.first().copied())
            .unwrap_or("en"),
    }
}

/// The catalog entry once per pack, in [`PACKS`]' order.
static DEFINITIONS: LazyLock<Vec<ModelDefinition>> = LazyLock::new(|| {
    let catalog = MODELS
        .iter()
        .find(|model| model.id == TranscriptionModelId::TinyAsr)
        .expect("TinyASR is in the catalog");
    PACKS
        .iter()
        .map(|pack| ModelDefinition {
            runtime: ModelRuntime::TinyAsr(&pack.artifact),
            ..catalog.clone()
        })
        .collect()
});

/// `model` as it runs in `language`: TinyASR with that language's file, and
/// every other model unchanged. A language TinyASR lacks keeps the catalog
/// entry's file.
pub(crate) fn for_language(model: ModelRef, language: &str) -> ModelRef {
    if model.id != TranscriptionModelId::TinyAsr {
        return model;
    }
    match pack_index(language) {
        Some(index) => ModelRef::Static(&DEFINITIONS[index]),
        None => model,
    }
}

/// [`for_language`] for a borrowed definition: `None` when it stays as it is.
pub(super) fn pack_definition(
    model: &ModelDefinition,
    language: &str,
) -> Option<&'static ModelDefinition> {
    (model.id == TranscriptionModelId::TinyAsr)
        .then(|| pack_index(language))
        .flatten()
        .map(|index| &DEFINITIONS[index])
}

/// The model once per file, for whatever concerns all of them (Delete).
pub(super) fn every_pack() -> &'static [ModelDefinition] {
    &DEFINITIONS
}

fn pack_index(language: &str) -> Option<usize> {
    let language = match language {
        AUTO_LANGUAGE => "ru",
        _ => language,
    };
    PACKS
        .iter()
        .position(|pack| pack.languages.contains(&language))
}

/// Whether the model loaded for `loaded` can run `language` too. Telegram's
/// file and [`RU_IT`] both speak all of [`AUTO`].
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn speaks(loaded: &str, language: &str) -> bool {
    let shared = |language: &str| language == AUTO_LANGUAGE || AUTO.contains(&language);
    shared(loaded) && shared(language)
        || pack_index(loaded).is_some_and(|index| Some(index) == pack_index(language))
}

/// The name the file gives `language`. The engine takes a plain code for the
/// first of its variants (`zh` for `zh-Hans`, `no` for `no-Bokmål`), which is
/// the one wanted except here.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn engine_language(language: &str) -> &str {
    match language {
        "nn" => "no-Nynorsk",
        _ => language,
    }
}

#[cfg(all(test, target_os = "macos"))]
mod proof;
#[cfg(test)]
mod tests;
