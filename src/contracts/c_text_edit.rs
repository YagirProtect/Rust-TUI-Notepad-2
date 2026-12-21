use std::ops::Range;

pub(crate) struct TextEdit {
    pub range: Range<usize>,
    pub text: String,
}
