//! Transactional Unicode text buffers, inverse edit history, and change notifications.

pub mod c_document;
pub mod c_document_changed_data;
pub mod c_transaction;
pub mod c_transaction_error;
pub mod e_edit_action;
pub mod e_edit_action_error;
mod search;
#[cfg(test)]
mod tests;
