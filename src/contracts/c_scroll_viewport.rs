use super::{ScrollMetrics, ScrollOrientation};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ScrollViewport {
    pub horizontal: ScrollMetrics,
    pub vertical: ScrollMetrics,
}

impl ScrollViewport {
    #[must_use]
    pub fn metrics(self, orientation: ScrollOrientation) -> ScrollMetrics {
        match orientation {
            ScrollOrientation::Vertical => self.vertical,
            ScrollOrientation::Horizontal => self.horizontal,
        }
    }
}
