use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// Word boundaries in Unicode character offsets. Select whitespace and punctuation separately.
pub(crate) fn word_range(text: &str, position: usize) -> Range<usize> {
    let length = text.chars().count();
    if length == 0 {
        return 0..0;
    }
    let position = position.min(length - 1);
    let mut start = 0;
    let mut group_start = 0;
    let mut previous = (false, false);
    for grapheme in text.graphemes(true) {
        let kind = grapheme
            .chars()
            .next()
            .map(|c| {
                (
                    c.is_alphanumeric() || c == '_',
                    c.is_whitespace() && c != '\n',
                )
            })
            .unwrap_or_default();
        if start > 0 && (kind != previous || kind == (false, false)) {
            if position < start {
                return group_start..start;
            }
            group_start = start;
        }
        start += grapheme.chars().count();
        previous = kind;
    }
    group_start..length
}
