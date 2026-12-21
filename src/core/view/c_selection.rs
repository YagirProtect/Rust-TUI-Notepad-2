use std::ops::Range;

#[derive(Default, Clone, Copy, Eq, PartialEq, Debug, Hash, Ord, PartialOrd)]
/// Anchor/head preserve selection direction; range() returns their sorted half-open span.
pub struct Selection {
    anchor: usize,
    head: usize,
}

impl Selection {
    #[must_use]
    pub fn new(anchor: usize, head: usize) -> Selection {
        Selection { anchor, head }
    }

    #[must_use]
    pub fn anchor(&self) -> usize {
        self.anchor
    }
    #[must_use]
    pub fn head(&self) -> usize {
        self.head
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.head == self.anchor
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.head.abs_diff(self.anchor)
    }

    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn collapse_to(&mut self, position: usize) {
        self.anchor = position;
        self.head = position;
    }

    pub fn extend_to(&mut self, position: usize) {
        self.head = position;
    }
}
