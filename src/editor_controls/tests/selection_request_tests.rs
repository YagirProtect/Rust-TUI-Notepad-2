use super::support::EditorTest;
use crate::{
    contracts::{UiCommand, UiNodeId},
    editor_controls::SelectionRequest,
};
use ratatui::layout::Rect;

fn setup() -> (EditorTest, SelectionRequest) {
    let mut app = EditorTest::with_source("owner=editor.create_text('Owner',{region='bottom'}); editor.create_editor({region='center'})").unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 20, 4));
    app.handle_editor_paste("é🦀\nsecond\nthird\nfourth\nfifth", &rectangles);
    let document_id = app.controls.editors[&UiNodeId(2)].view.document_id();
    let version = app.workspace.document(document_id).unwrap().version();
    (
        app,
        SelectionRequest {
            owner: UiNodeId(1),
            view: UiNodeId(2),
            document_id,
            version,
            anchor: 23,
            head: 28,
        },
    )
}

#[test]
fn external_selection_is_version_checked_and_follows_the_cursor_without_editing() {
    let (mut app, mut request) = setup();
    let doc = request.document_id;
    let version = request.version;
    let length = app.workspace.document(doc).unwrap().char_count();
    request.anchor = length - 5;
    request.head = length;
    assert!(
        app.controls
            .apply_selection(request, &app.workspace, &app.ui_tree)
    );
    let state = app.controls.active_state(&app.workspace).unwrap();
    assert_eq!((state.anchor, state.position), (length - 5, length));
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 20, 4));
    assert!(app.editor_snapshots(&rectangles, false)[&UiNodeId(2)].first_line > 0);
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    app.workspace
        .document_mut(doc)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
}

#[test]
fn invalid_or_stale_requests_never_partially_move_the_selection() {
    for invalid in [
        "owner", "view", "document", "version", "anchor", "head", "hidden", "closed",
    ] {
        let (mut app, mut request) = setup();
        let before = app.controls.active_state(&app.workspace).unwrap();
        match invalid {
            "owner" => request.owner = UiNodeId(u64::MAX),
            "view" => request.view = UiNodeId(1),
            "document" => {
                request.document_id = app
                    .workspace
                    .create_document_with_text("abcdefghijklmnopqrstuvwxyz012345");
                request.version = app
                    .workspace
                    .document(request.document_id)
                    .unwrap()
                    .version();
            }
            "version" => request.version += 1,
            "anchor" => request.anchor = usize::MAX,
            "head" => {
                request.anchor = 0;
                request.head = usize::MAX;
            }
            "hidden" => app
                .ui_tree
                .apply(UiCommand::SetVisible {
                    id: request.view,
                    visible: false,
                })
                .unwrap(),
            "closed" => {
                app.workspace.close_document(request.document_id);
            }
            _ => unreachable!(),
        }
        assert!(
            !app.controls
                .apply_selection(request, &app.workspace, &app.ui_tree),
            "{invalid}"
        );
        let selection = app.controls.editors[&UiNodeId(2)].view.selection();
        assert_eq!(
            (selection.anchor(), selection.head()),
            (before.anchor, before.position),
            "{invalid}"
        );
    }
}
