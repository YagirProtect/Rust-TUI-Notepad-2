#[derive(Clone, PartialEq, Eq)]
pub(crate) enum DocumentOutcome {
    ExitReady,
    Ready,
    Closed,
    NeedsPath,
    NeedsOpenPath,
    Cancelled,
}
