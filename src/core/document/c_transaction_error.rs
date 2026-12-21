use super::e_edit_action_error::EEditActionError;
use std::error::Error;
use std::fmt;

/// A failed action and its zero-based index in the submitted transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionError {
    pub action_index: usize,
    pub cause: EEditActionError,
}

impl fmt::Display for TransactionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "transaction action {} failed: {}",
            self.action_index, self.cause
        )
    }
}

impl Error for TransactionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}
