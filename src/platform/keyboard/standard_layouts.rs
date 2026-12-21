// Compatibility with legacy terminals that do not report base-layout-key.
// These are physical positions in standard RU/UA layouts, not text transliteration.
pub(crate) fn shortcut_char(ch: char) -> Option<char> {
    const RUSSIAN: &str = "йцукенгшщзхъфывапролджэячсмитьбюё";
    // The Cyrillic soft sign maps to M; the slash key's dot remains an exact ASCII binding.
    const LATIN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";
    match ch {
        'ґ' => Some('\\'),
        'ї' => Some(']'),
        'і' => Some('s'),
        'є' => Some('\''),
        _ => RUSSIAN
            .chars()
            .zip(LATIN.chars())
            .find_map(|(source, key)| (source == ch).then_some(key)),
    }
}
