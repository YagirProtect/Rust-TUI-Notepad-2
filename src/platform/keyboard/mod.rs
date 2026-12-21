#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::shortcut_char;

#[cfg(any(not(windows), test))]
mod standard_layouts;

#[cfg(not(windows))]
pub(crate) use standard_layouts::shortcut_char;

#[cfg(all(test, windows))]
mod tests;

#[cfg(test)]
#[path = "tests/standard_layout_tests.rs"]
mod standard_layout_tests;
