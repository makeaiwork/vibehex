//! The active document's name as screen terms: its final file name only,
//! never the folders above it, then its stem and a known technical extension.

use super::{MAX_CHARS, MIN_CHARS, Token, is_stopword, looks_like_a_term};

/// Strips schemes, queries, and directory paths from an `AXDocument` or
/// `AXFilename` attribute so only the final file basename remains.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub(crate) fn document_basename(raw: &str) -> Option<String> {
    let without_tail = raw.split(['?', '#']).next().unwrap_or(raw).trim();
    if without_tail.is_empty() {
        return None;
    }
    let path_part = if without_tail
        .get(..7)
        .is_some_and(|pre| pre.eq_ignore_ascii_case("file://"))
    {
        let rest = &without_tail[7..];
        rest.find('/').map_or(rest, |slash| &rest[slash..])
    } else {
        without_tail
    };
    let segment = path_part
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()?
        .trim();
    let decoded = percent_decode(segment)?;
    let cleaned = decoded.trim();
    if cleaned.is_empty()
        || matches!(cleaned, "." | "..")
        || cleaned.chars().count() > 128
        || !cleaned.chars().any(char::is_alphabetic)
    {
        return None;
    }
    Some(cleaned.to_owned())
}

#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn percent_decode(input: &str) -> Option<String> {
    if !input.contains('%') {
        return Some(input.to_owned());
    }
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex_str, 16)
        {
            out.push(val);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub(super) fn document_terms(basename: &str) -> Vec<String> {
    use crate::dictation::short_terms::{is_known_short_tech_term, is_short_english_stopword};
    const DOC_STOPLIST: &[&str] = &["untitled", "document", "index", "readme"];
    let mut found = Vec::new();
    let parts: Vec<&str> = basename
        .split('.')
        .filter(|part| !part.is_empty())
        .collect();
    if let Some(&stem) = parts.first() {
        let char_count = stem.chars().count();
        let blocked_doc = DOC_STOPLIST
            .iter()
            .any(|word| stem.eq_ignore_ascii_case(word));
        let token = Token {
            text: stem,
            sentence_start: false,
            negation: false, // VibeHex
        };
        if (MIN_CHARS..=MAX_CHARS).contains(&char_count)
            && !blocked_doc
            && !is_stopword(stem)
            && !(char_count <= 4 && is_short_english_stopword(stem))
            && (looks_like_a_term(&token) || is_known_short_tech_term(stem))
        {
            found.push(stem.to_owned());
        }
    }
    for &ext in parts.iter().skip(1) {
        if is_known_short_tech_term(ext) && !found.iter().any(|kept| kept.eq_ignore_ascii_case(ext))
        {
            found.push(ext.to_owned());
        }
    }
    found
}
