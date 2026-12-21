use super::UiColor;
use std::ops::Range;

/// Document range [start, end) in Unicode characters, including line breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextDecoration {
    pub range: Range<usize>,
    pub foreground: UiColor,
}
