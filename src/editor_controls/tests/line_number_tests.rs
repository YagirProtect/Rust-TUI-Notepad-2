use super::support::EditorTest;
use crate::contracts::{ScrollOrientation, UiCommand, UiNodeId};
use crate::tui::c_ui_interaction_state::UiInteractionState;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, layout::Rect};

fn setup(text: &str) -> EditorTest {
    let mut app =
        EditorTest::with_source("editor.create_editor({region='center',line_numbers=true})")
            .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 20, 5));
    app.handle_editor_paste(text, &rects);
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(0, text.chars().count())
        .unwrap();
    app
}

#[test]
fn numbers_stay_fixed_while_text_scrolls_and_cursor_selection_use_the_text_area() {
    let mut app =
        setup("abcdefghi\nsecond\nthird\nfourth\nfifth\nsixth\nseventh\neighth\nninth\ntenth");
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 8, 3));
    let doc = app.controls.editors[&UiNodeId(1)].view.document_id();
    let length = app.workspace.document(doc).unwrap().char_count();
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .extend_selection(3, length)
        .unwrap();
    let snapshots = app.editor_snapshots(&rects, true);
    assert_eq!(snapshots[&UiNodeId(1)].gutter_width, 3);
    assert_eq!(snapshots[&UiNodeId(1)].cursor, Some((6, 0)));
    assert_eq!(snapshots[&UiNodeId(1)].selection[0].start_column, 3);
    assert_eq!(snapshots[&UiNodeId(1)].selection[0].end_column, 6);
    assert!(app.controls.scroll_to(
        UiNodeId(1),
        ScrollOrientation::Horizontal,
        2,
        &app.workspace,
        &rects
    ));
    let snapshots = app.editor_snapshots(&rects, true);
    assert_eq!(snapshots[&UiNodeId(1)].scroll_column, 2);
    let mut terminal = Terminal::new(TestBackend::new(8, 3)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_editors(
                frame,
                &app.ui_tree,
                &rects,
                UiInteractionState::default(),
                &snapshots,
            )
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(1, 0)].symbol(), "1");
    assert_eq!(buffer[(1, 1)].symbol(), "2");
    assert_eq!(buffer[(3, 0)].symbol(), "c");
    app.handle_editor_mouse(
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 4,
            row: 0,
            modifiers: KeyModifiers::NONE,
        },
        &rects,
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        3
    );
    assert!(app.controls.scroll_to(
        UiNodeId(1),
        ScrollOrientation::Vertical,
        7,
        &app.workspace,
        &rects
    ));
    assert_eq!(
        app.editor_snapshots(&rects, true)[&UiNodeId(1)].first_line,
        8
    );
}

#[test]
fn toggling_numbers_preserves_document_view_and_history_and_small_fields_remain_usable() {
    let mut app = setup("abcdefghi");
    let id = UiNodeId(1);
    let doc = app.controls.editors[&id].view.document_id();
    let version = app.workspace.document(doc).unwrap().version();
    let selection = app.controls.editors[&id].view.selection();
    app.ui_tree
        .apply(UiCommand::SetEditorLineNumbers { id, enabled: false })
        .unwrap();
    app.sync_editor_controls();
    assert_eq!(app.controls.editors[&id].view.document_id(), doc);
    assert_eq!(app.controls.editors[&id].view.selection(), selection);
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    app.ui_tree
        .apply(UiCommand::SetEditorLineNumbers { id, enabled: true })
        .unwrap();
    app.sync_editor_controls();
    for width in [1, 2, 3, 0] {
        let rects = app
            .layout_engine
            .compute(&app.ui_tree, Rect::new(0, 0, width, 2));
        let snapshots = app.editor_snapshots(&rects, true);
        if width > 0 {
            let snapshot = &snapshots[&id];
            assert!(snapshot.gutter_width < width);
            assert!(snapshot.cursor.is_some());
        }
    }
    app.workspace
        .document_mut(doc)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
}

#[test]
fn auto_scrollbars_and_viewport_metrics_account_for_the_gutter() {
    let mut app = EditorTest::with_source(
        r#"
        editor.column({region='center',height='fill'},function()
            editor.row({height='fill'},function()
                local field=editor.create_editor({line_numbers=true})
                editor.create_scrollbar({target=field,orientation='vertical'})
            end)
            editor.create_scrollbar({target=3,orientation='horizontal'})
        end)
    "#,
    )
    .unwrap();
    let area = Rect::new(0, 0, 8, 3);
    let rects = app.layout_engine.compute(&app.ui_tree, area);
    app.handle_editor_paste("123456\na\nb", &rects);
    let extents = app.controls.content_extents(&app.workspace);
    let rects = app
        .layout_engine
        .compute_with_scrollbars(&app.ui_tree, area, &extents);
    // Seven text cells and the caret would fit without a gutter; with it both scrollbars are needed.
    assert!(rects.contains_key(&UiNodeId(4)));
    assert!(rects.contains_key(&UiNodeId(5)));
    assert_eq!(rects[&UiNodeId(3)].width, 7);
    let viewports = app.controls.scroll_viewports(&rects, &extents);
    assert_eq!(viewports[&UiNodeId(3)].horizontal.viewport_length, 5);
    assert_eq!(viewports[&UiNodeId(3)].vertical.viewport_length, 2);
}
