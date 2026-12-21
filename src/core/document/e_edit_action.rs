use std::range::Range;

#[derive(Clone, Eq, Hash, PartialEq)]
pub enum EEditAction {
    Insert { position: usize, text: String },
    Delete { range: Range<usize> },
}
