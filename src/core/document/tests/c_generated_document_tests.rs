use crate::core::document::c_transaction_error::TransactionError;
use crate::core::document::{
    c_document::Document, c_transaction::Transaction, e_edit_action::EEditAction,
    e_edit_action_error::EEditActionError,
};
use std::{cell::RefCell, rc::Rc};

#[test]
fn generated_updates_keep_identity_emit_real_edits_and_do_not_accumulate_undo() {
    let mut document = Document::new_generated();
    let id = document.id();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observer = Rc::clone(&changes);
    document.subscribe_document_changed(move |change| observer.borrow_mut().push(change.clone()));
    assert!(
        document
            .replace_generated_text("界\r\nsecond\rthird")
            .unwrap()
    );
    assert_eq!(document.text(), ["界", "second", "third"]);
    assert_eq!(document.id(), id);
    assert_eq!(document.version(), 1);
    assert!(
        !document
            .replace_generated_text("界\nsecond\nthird")
            .unwrap()
    );
    assert_eq!(changes.borrow().len(), 1);
    assert!(
        matches!(&changes.borrow()[0].edits[0],EEditAction::Insert {position:0,text} if text=="界\nsecond\nthird")
    );
    for frame in 0..100 {
        document
            .replace_generated_text(&format!("Frame {frame}"))
            .unwrap();
    }
    document.transaction_undo().unwrap();
    document.transaction_redo().unwrap();
    assert_eq!(document.text(), ["Frame 99"]);
    let before = document.char_count();
    document.replace_generated_text("").unwrap();
    assert_eq!(document.text(), [""]);
    let changes = changes.borrow();
    let last = changes.last().unwrap();
    assert!(
        matches!(&last.edits[0],EEditAction::Delete {range} if range.start==0 && range.end==before)
    );
    assert_eq!(last.version_after, last.version_before + 1);
}

#[test]
fn generated_buffers_reject_user_edits_and_generated_updates_reject_regular_documents() {
    let mut generated = Document::new_generated();
    let edit = Transaction::new(&[EEditAction::Insert {
        position: 0,
        text: "User edit".into(),
    }]);
    assert_eq!(
        generated.transaction_apply(edit),
        Err(TransactionError {
            action_index: 0,
            cause: EEditActionError::ReadOnlyDocument
        })
    );
    assert_eq!(generated.version(), 0);
    let mut ordinary = Document::from_text("Keep original");
    assert_eq!(
        ordinary.replace_generated_text("Overwrite"),
        Err(EEditActionError::NotGeneratedDocument)
    );
    assert_eq!(ordinary.text(), ["Keep original"]);
    assert_eq!(ordinary.version(), 0);
}
