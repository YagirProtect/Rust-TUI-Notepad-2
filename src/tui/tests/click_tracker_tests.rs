use crate::{contracts::UiNodeId, tui::c_click_tracker::ClickTracker};
use ratatui::layout::Position;
use std::time::{Duration, Instant};

#[test]
fn double_click_requires_release_same_control_position_and_short_interval() {
    let mut clicks = ClickTracker::default();
    let now = Instant::now();
    let at = Position::new(3, 4);
    assert!(!clicks.press(UiNodeId(1), at, now));
    assert!(!clicks.press(UiNodeId(1), at, now));
    clicks.release();
    assert!(clicks.press(UiNodeId(1), at, now + Duration::from_millis(200)));
    clicks.release();
    assert!(!clicks.press(UiNodeId(1), at, now + Duration::from_millis(250)));
    clicks.release();
    assert!(!clicks.press(UiNodeId(2), at, now + Duration::from_millis(300)));
    clicks.release();
    assert!(!clicks.press(
        UiNodeId(2),
        Position::new(4, 4),
        now + Duration::from_millis(350)
    ));
    clicks.release();
    assert!(!clicks.press(
        UiNodeId(2),
        Position::new(4, 4),
        now + Duration::from_millis(1000)
    ));
    clicks.reset();
    clicks.release();
    assert!(!clicks.press(
        UiNodeId(2),
        Position::new(4, 4),
        now + Duration::from_millis(1100)
    ));
}
