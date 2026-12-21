//! File binding and confirmed document workflows. Completed I/O is not part of a Lua rollback.

mod c_document_files;
mod c_document_info;
mod c_saved_document;
pub(crate) use c_document_info::DocumentInfo;
mod c_document_request;
mod c_document_status;
mod e_document_outcome;
pub(crate) use e_document_outcome::DocumentOutcome;
mod e_document_operation;
mod exit;
pub(crate) use c_document_files::DocumentFiles;
pub(crate) use c_document_request::DocumentRequest;
pub(crate) use c_document_status::DocumentStatus;
pub(crate) use e_document_operation::DocumentOperation;
