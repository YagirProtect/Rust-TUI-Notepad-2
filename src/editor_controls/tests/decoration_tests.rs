use super::support::EditorTest;
use crate::{
    contracts::{ScrollOrientation, TextDecoration, UiColor, UiCommand, UiContent, UiNodeId},
    editor_controls::DecorationUpdate,
};
use ratatui::layout::Rect;

fn setup() -> (EditorTest, u64) {
    let app = EditorTest::with_source(
        r#"
        owner = editor.create_text('Owner', {region='bottom'})
        view = editor.create_editor({region='center',width='fill',height='fill',line_numbers=true})
    "#,
    )
    .unwrap();
    let id = app.controls.editors[&UiNodeId(2)].view.document_id();
    (app, id)
}
fn update(
    app: &mut EditorTest,
    id: u64,
    version: u64,
    spans: Vec<TextDecoration>,
) -> std::io::Result<bool> {
    app.controls.set_decorations(
        DecorationUpdate {
            owner: UiNodeId(1),
            document_id: id,
            version,
            spans,
        },
        &app.workspace,
        &app.ui_tree,
    )
}
fn span(start: usize, end: usize) -> TextDecoration {
    TextDecoration {
        range: start..end,
        foreground: UiColor::Rgb(1, 2, 3),
    }
}

#[test]
fn stale_or_invalid_decorations_cannot_replace_a_valid_version() {
    let (mut app, id) = setup();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 30, 6));
    assert!(app.handle_editor_paste("abcdef", &rects));
    let version = app.workspace.document(id).unwrap().version();
    assert!(update(&mut app, id, version, vec![span(1, 3)]).unwrap());
    assert!(!update(&mut app, id, version, vec![span(1, 3)]).unwrap());
    assert!(!update(&mut app, id, version - 1, vec![span(0, 6)]).unwrap());
    for spans in [
        vec![span(0, 7)],
        vec![span(2, 2)],
        vec![span(0, 4), span(3, 5)],
    ] {
        assert!(update(&mut app, id, version, spans).is_err());
    }
    let snapshot = &app.editor_snapshots(&rects, true)[&UiNodeId(2)];
    assert_eq!(snapshot.decorations.len(), 1);
    assert_eq!(
        (
            snapshot.decorations[0].start_column,
            snapshot.decorations[0].end_column
        ),
        (3, 5)
    );
    assert!(app.handle_editor_paste("!", &rects));
    assert!(
        app.editor_snapshots(&rects, true)[&UiNodeId(2)]
            .decorations
            .is_empty()
    );
}

#[test]
fn decorations_split_at_line_breaks_follow_scroll_and_keep_the_gutter_clear() {
    let (mut app, id) = setup();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 12, 5));
    assert!(app.handle_editor_paste("🦀\tlet name = 42\nsecond line\nthird line", &rects));
    let version = app.workspace.document(id).unwrap().version();
    assert!(update(&mut app, id, version, vec![span(2, 5), span(15, 23)]).unwrap());
    let editor = app.controls.editors.get_mut(&UiNodeId(2)).unwrap();
    editor.view.set_cursor(0, 100).unwrap();
    editor.follow_cursor = false;
    let snapshot = &app.editor_snapshots(&rects, true)[&UiNodeId(2)];
    assert_eq!(
        (
            snapshot.decorations[0].start_column,
            snapshot.decorations[0].end_column
        ),
        (6, 9)
    );
    assert!(
        snapshot
            .decorations
            .iter()
            .any(|span| span.row == 1 && span.start_column == 2)
    );
    assert!(app.controls.scroll_to(
        UiNodeId(2),
        ScrollOrientation::Horizontal,
        5,
        &app.workspace,
        &rects
    ));
    let snapshot = &app.editor_snapshots(&rects, true)[&UiNodeId(2)];
    assert_eq!(
        (
            snapshot.decorations[0].start_column,
            snapshot.decorations[0].end_column
        ),
        (2, 4)
    );
    assert!(
        snapshot
            .decorations
            .iter()
            .all(|span| span.start_column >= snapshot.gutter_width)
    );
}

#[test]
fn multiple_views_share_decorations_and_removed_owner_or_document_releases_them() {
    let (mut app, id) = setup();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 30, 6));
    app.handle_editor_paste("let x", &rects);
    let version = app.workspace.document(id).unwrap().version();
    update(&mut app, id, version, vec![span(0, 3)]).unwrap();
    let mut node = app.ui_tree.node(UiNodeId(2)).unwrap().clone();
    node.id = UiNodeId(99);
    node.content = UiContent::Editor {
        document_id: Some(id),
    };
    app.ui_tree
        .apply(UiCommand::Create {
            parent: crate::contracts::UiParent::Region(crate::contracts::UiRegion::Center),
            node,
        })
        .unwrap();
    app.ui_tree
        .apply(UiCommand::SetEditorLineNumbers {
            id: UiNodeId(99),
            enabled: true,
        })
        .unwrap();
    app.sync_editor_controls();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 30, 12));
    let snapshots = app.editor_snapshots(&rects, true);
    assert_eq!(
        snapshots[&UiNodeId(2)].decorations,
        snapshots[&UiNodeId(99)].decorations
    );
    assert!(!snapshots[&UiNodeId(99)].decorations.is_empty());
    let owner = app.ui_tree.node(UiNodeId(1)).unwrap().clone();
    app.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(1) })
        .unwrap();
    app.sync_editor_controls();
    assert!(app.controls.decorations.is_empty());
    assert!(!update(&mut app, id, version, vec![span(0, 3)]).unwrap());
    app.ui_tree
        .apply(UiCommand::Create {
            parent: crate::contracts::UiParent::Region(crate::contracts::UiRegion::Bottom),
            node: owner,
        })
        .unwrap();
    assert!(update(&mut app, id, version, vec![span(0, 3)]).unwrap());
    app.workspace.close_document(id);
    app.sync_editor_controls();
    assert!(app.controls.decorations.is_empty());
}
