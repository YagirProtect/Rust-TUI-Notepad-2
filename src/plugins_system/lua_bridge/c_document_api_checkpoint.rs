/// Queue lengths captured before running a Lua callback.
pub(super) struct DocumentApiCheckpoint {
    pub reads: usize,
    pub decorations: usize,
    pub searches: usize,
    pub selections: usize,
    pub replacements: usize,
}
