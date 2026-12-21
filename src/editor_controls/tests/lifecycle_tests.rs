use super::support::EditorTest;
use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiRegion};
use crate::core::document::{c_transaction::Transaction, e_edit_action::EEditAction};
use std::sync::mpsc::TryRecvError;

fn edit(test: &mut EditorTest, document_id: u64) {
    test.workspace
        .document_mut(document_id)
        .unwrap()
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: "x".to_owned(),
        }]))
        .unwrap();
}

#[test]
fn last_view_removal_unsubscribes_but_keeps_the_workspace_document() {
    let mut test = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    let document_id = test.controls.editors[&UiNodeId(1)].view.document_id();
    let mut node = test.ui_tree.node(UiNodeId(1)).unwrap().clone();
    node.id = UiNodeId(2);
    test.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Center),
            node,
        })
        .unwrap();
    test.sync_editor_controls();
    assert_eq!(test.controls.subscriptions.len(), 1);
    test.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(1) })
        .unwrap();
    test.sync_editor_controls();
    edit(&mut test, document_id);
    assert!(test.apply_document_notifications());
    assert_eq!(
        test.controls.editors[&UiNodeId(2)].view.selection().head(),
        1
    );
    test.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(2) })
        .unwrap();
    test.sync_editor_controls();
    assert!(test.controls.subscriptions.is_empty());
    assert!(test.workspace.document(document_id).is_some());
    edit(&mut test, document_id);
    assert!(matches!(
        test.controls.document_changes.try_recv(),
        Err(TryRecvError::Empty)
    ));
}

#[test]
fn rebinding_releases_the_old_subscription_and_mouse_capture() {
    let mut test = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    let old = test.controls.editors[&UiNodeId(1)].view.document_id();
    let new = test.workspace.create_document();
    test.controls.dragging_editor = Some(UiNodeId(1));
    test.ui_tree
        .apply(UiCommand::SetContent {
            id: UiNodeId(1),
            content: UiContent::Editor {
                document_id: Some(new),
            },
        })
        .unwrap();
    test.sync_editor_controls();
    assert_eq!(test.controls.dragging_editor, None);
    assert!(!test.controls.subscriptions.contains_key(&old));
    assert!(test.controls.subscriptions.contains_key(&new));
    edit(&mut test, old);
    assert!(matches!(
        test.controls.document_changes.try_recv(),
        Err(TryRecvError::Empty)
    ));
    edit(&mut test, new);
    assert!(test.apply_document_notifications());
    assert_eq!(
        test.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
}

#[test]
fn shutdown_unsubscribes_all_documents_and_is_repeatable() {
    let mut test = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    let document_id = test.controls.editors[&UiNodeId(1)].view.document_id();
    edit(&mut test, document_id);
    test.controls.shutdown(&mut test.workspace);
    assert!(test.controls.editors.is_empty());
    assert!(test.controls.subscriptions.is_empty());
    assert_eq!(test.controls.focused_editor, None);
    edit(&mut test, document_id);
    assert!(matches!(
        test.controls.document_changes.try_recv(),
        Err(TryRecvError::Empty)
    ));
    test.controls.shutdown(&mut test.workspace);
}

#[test]
fn pending_changes_update_existing_views_before_creating_another_view() {
    let mut test = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    let document_id = test.controls.editors[&UiNodeId(1)].view.document_id();
    edit(&mut test, document_id);
    let mut node = test.ui_tree.node(UiNodeId(1)).unwrap().clone();
    node.id = UiNodeId(2);
    test.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Center),
            node,
        })
        .unwrap();
    test.sync_editor_controls();
    assert_eq!(
        test.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
    assert_eq!(
        test.controls.editors[&UiNodeId(2)].view.selection().head(),
        0
    );
    assert!(!test.apply_document_notifications());
}
