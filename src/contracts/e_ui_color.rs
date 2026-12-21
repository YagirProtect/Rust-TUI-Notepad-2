#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiColor {
    Default,
    Rgb(u8, u8, u8),
    Indexed(u8),
}
