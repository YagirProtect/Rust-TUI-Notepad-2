#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum UiSize {
    #[default]
    Auto,
    Cells(u16),
    Fill,
}
