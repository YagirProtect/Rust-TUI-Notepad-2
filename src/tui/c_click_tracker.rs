use crate::contracts::UiNodeId;
use ratatui::layout::Position;
use std::time::{Duration, Instant};

/// Terminals report individual presses, so detect double clicks here.
#[derive(Default)]
pub(crate) struct ClickTracker {
    last: Option<(UiNodeId, Position, Instant)>,
    released: bool,
}

impl ClickTracker {
    pub(crate) fn press(&mut self, id: UiNodeId, position: Position, now: Instant) -> bool {
        let double = self.released
            && self.last.is_some_and(|(previous, at, time)| {
                previous == id
                    && at == position
                    && now.saturating_duration_since(time) <= Duration::from_millis(500)
            });
        self.last = (!double).then_some((id, position, now));
        self.released = false;
        double
    }

    pub(crate) fn release(&mut self) {
        self.released = true;
    }
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }
}
