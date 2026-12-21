use super::{ScrollMetrics, ScrollOrientation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollBarSnapshot {
    pub orientation: ScrollOrientation,
    pub metrics: ScrollMetrics,
}
