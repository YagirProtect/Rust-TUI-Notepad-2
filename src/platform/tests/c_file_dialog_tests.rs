use crate::platform::c_system_file_dialog::has_display;
use std::ffi::OsStr;

#[test]
fn headless_empty_x11_and_wayland_environments_are_distinguished() {
    assert!(!has_display(None, None));
    assert!(!has_display(Some(OsStr::new("")), Some(OsStr::new(""))));
    assert!(has_display(Some(OsStr::new(":0")), None));
    assert!(has_display(None, Some(OsStr::new("wayland-0"))));
    assert!(has_display(Some(OsStr::new("localhost:10.0")), None));
}
