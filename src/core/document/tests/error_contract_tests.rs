use crate::core::document::c_document::Document;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::c_transaction_error::TransactionError;
use crate::core::document::e_edit_action::EEditAction;
use crate::core::document::e_edit_action_error::EEditActionError;
use std::error::Error;
use std::io;

#[test]
fn failed_transaction_keeps_its_action_and_typed_cause_when_wrapped_as_io_error() {
    let mut document = Document::from_text("abc");
    let error = document
        .transaction_apply(Transaction::from(vec![
            EEditAction::Insert {
                position: 3,
                text: "d".into(),
            },
            EEditAction::Delete {
                range: (0..10).into(),
            },
        ]))
        .unwrap_err();
    let io_error = io::Error::other(error);
    let transaction = io_error
        .get_ref()
        .unwrap()
        .downcast_ref::<TransactionError>()
        .unwrap();
    assert_eq!(transaction.action_index, 1);
    let cause = transaction
        .source()
        .unwrap()
        .downcast_ref::<EEditActionError>()
        .unwrap();
    assert_eq!(
        *cause,
        EEditActionError::PositionOutOfBounds {
            position: 10,
            document_length: 4
        }
    );
    assert!(io_error.to_string().contains("action 1"));
    assert!(io_error.to_string().contains("position 10"));
    assert_eq!(document.text(), ["abc"]);
    assert_eq!(document.version(), 0);
}
