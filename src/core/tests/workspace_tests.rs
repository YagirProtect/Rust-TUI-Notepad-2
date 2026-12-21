use crate::core::c_workspace::Workspace;
use crate::core::document::c_document::Document;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::e_edit_action::EEditAction;
use std::collections::HashSet;
use std::rc::Rc;

fn insert(document: &mut Document, position: usize, text: &str) {
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position,
            text: text.to_owned(),
        }]))
        .unwrap();
}

fn assert_document(document: &Document, text: &str, version: u64) {
    let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    assert_eq!(document.text(), lines.as_slice());
    assert_eq!(document.version(), version);
}

#[test]
fn empty_workspace_returns_none_for_missing_documents() {
    let mut workspace = Workspace::new();
    assert!(workspace.document(0).is_none());
    assert!(workspace.document_mut(0).is_none());
    assert!(workspace.close_document(0).is_none());
}

#[test]
fn created_documents_have_unique_ids_and_remain_accessible() {
    let mut workspace = Workspace::new();
    let ids: Vec<u64> = (0..32).map(|_| workspace.create_document()).collect();
    let unique_ids: HashSet<u64> = ids.iter().copied().collect();
    assert_eq!(unique_ids.len(), ids.len());

    for id in ids {
        let document = workspace.document(id).unwrap();
        assert_eq!(document.id(), id);
        assert_document(document, "", 0);
    }
}

#[test]
fn documents_have_independent_text_versions_and_history() {
    let mut workspace = Workspace::new();
    let first = workspace.create_document();
    let second = workspace.create_document();

    insert(workspace.document_mut(first).unwrap(), 0, "аб\n🦀");
    insert(workspace.document_mut(first).unwrap(), 4, "!");
    insert(workspace.document_mut(second).unwrap(), 0, "second");
    assert_document(workspace.document(first).unwrap(), "аб\n🦀!", 2);
    assert_document(workspace.document(second).unwrap(), "second", 1);

    workspace
        .document_mut(first)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_document(workspace.document(first).unwrap(), "аб\n🦀", 3);
    assert_document(workspace.document(second).unwrap(), "second", 1);
    workspace
        .document_mut(second)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_document(workspace.document(first).unwrap(), "аб\n🦀", 3);
    assert_document(workspace.document(second).unwrap(), "", 2);
}

#[test]
fn closing_removes_only_the_requested_document() {
    let mut workspace = Workspace::new();
    let first = workspace.create_document();
    let second = workspace.create_document();
    insert(workspace.document_mut(first).unwrap(), 0, "first");
    insert(workspace.document_mut(second).unwrap(), 0, "second");

    workspace.close_document(first).unwrap();
    assert!(workspace.document(first).is_none());
    assert!(workspace.document_mut(first).is_none());
    assert!(workspace.close_document(first).is_none());
    assert_document(workspace.document(second).unwrap(), "second", 1);

    workspace
        .document_mut(second)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_document(workspace.document(second).unwrap(), "", 2);
}

#[test]
fn closing_transfers_document_with_its_history_to_the_caller() {
    let mut workspace = Workspace::new();
    let id = workspace.create_document();
    insert(workspace.document_mut(id).unwrap(), 0, "text\n🦀");

    let mut document = workspace.close_document(id).unwrap();
    assert_eq!(document.id(), id);
    assert_document(&document, "text\n🦀", 1);
    assert!(workspace.document(id).is_none());
    document.transaction_undo().unwrap();
    assert_document(&document, "", 2);
}

#[test]
fn creating_after_close_does_not_reuse_the_closed_id() {
    let mut workspace = Workspace::new();
    let closed_id = workspace.create_document();
    workspace.close_document(closed_id).unwrap();
    let new_id = workspace.create_document();

    assert_ne!(new_id, closed_id);
    assert!(workspace.document(closed_id).is_none());
    assert_document(workspace.document(new_id).unwrap(), "", 0);
}

#[test]
fn subscriptions_are_released_when_the_removed_document_is_dropped() {
    let mut workspace = Workspace::new();
    let id = workspace.create_document();
    let captured = Rc::new(());
    let weak = Rc::downgrade(&captured);
    workspace
        .document_mut(id)
        .unwrap()
        .subscribe_document_changed(move |_| {
            let _keep_alive = &captured;
        });

    let document = workspace.close_document(id).unwrap();
    assert!(weak.upgrade().is_some());
    drop(document);
    assert!(weak.upgrade().is_none());
}
