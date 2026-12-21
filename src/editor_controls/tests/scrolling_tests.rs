use super::support::EditorTest;
use crate::contracts::{
    EditorSnapshot, ScrollBarSnapshot, ScrollOrientation, UiCommand, UiEvent, UiNodeId,
};
use crate::tui::{
    c_ui_interaction_state::UiInteractionState,
    scrollbars::{ScrollBarInput, scrollbar_snapshots},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, layout::Rect};
use std::collections::HashMap;

const SOURCE: &str = r#"
editor.row({region='center',height='fill'},function()
    local field=editor.create_editor({})
    editor.create_scrollbar({target=field,orientation='vertical',auto_hide=true,
        style={foreground={r=80,g=100,b=120},background={r=20,g=30,b=40}}})
end)
"#;

fn setup(text: &str) -> EditorTest {
    let mut app = EditorTest::with_source(SOURCE).unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 20, 5));
    app.handle_editor_paste(text, &rectangles);
    let length = text.chars().count();
    app.controls
        .editors
        .get_mut(&UiNodeId(2))
        .unwrap()
        .view
        .set_cursor(0, length)
        .unwrap();
    app
}

fn frame(
    app: &mut EditorTest,
    width: u16,
    height: u16,
) -> (
    HashMap<UiNodeId, Rect>,
    HashMap<UiNodeId, EditorSnapshot>,
    HashMap<UiNodeId, ScrollBarSnapshot>,
) {
    let extents = app.controls.content_extents(&app.workspace);
    let rectangles = app.layout_engine.compute_with_scrollbars(
        &app.ui_tree,
        Rect::new(0, 0, width, height),
        &extents,
    );
    let editors = app.editor_snapshots(&rectangles, true);
    let viewports = app.controls.scroll_viewports(&rectangles, &extents);
    let bars = scrollbar_snapshots(&app.ui_tree, &rectangles, &viewports);
    (rectangles, editors, bars)
}

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }
}

fn lines(count: usize) -> String {
    (0..count)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn auto_hide_reclaims_exactly_one_column_after_resize_and_deletion() {
    let mut app = setup(&lines(8));
    let (rects, _, bars) = frame(&mut app, 20, 5);
    assert_eq!(rects[&UiNodeId(2)], Rect::new(0, 0, 19, 5));
    assert_eq!(rects[&UiNodeId(3)], Rect::new(19, 0, 1, 5));
    assert_eq!(bars[&UiNodeId(3)].metrics.content_length, 8);
    let (rects, _, bars) = frame(&mut app, 20, 8);
    assert_eq!(rects[&UiNodeId(2)].width, 20);
    assert!(bars.is_empty());
    assert!(!rects.contains_key(&UiNodeId(3)));
    let (rects, _, _) = frame(&mut app, 20, 5);
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
        &rects,
    );
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
        &rects,
    );
    let (rects, _, bars) = frame(&mut app, 20, 5);
    assert_eq!(rects[&UiNodeId(2)].width, 20);
    assert!(bars.is_empty());
    assert!(app.ui_tree.node(UiNodeId(3)).unwrap().visible);
}

#[test]
fn dragging_scrollbar_preserves_selection_and_manual_view_until_cursor_input() {
    let mut app = setup(&lines(40));
    let length = app
        .workspace
        .document(app.controls.editors[&UiNodeId(2)].view.document_id())
        .unwrap()
        .char_count();
    app.controls
        .editors
        .get_mut(&UiNodeId(2))
        .unwrap()
        .view
        .extend_selection(2, length)
        .unwrap();
    let selection = app.controls.editors[&UiNodeId(2)].view.selection();
    let (rects, _, bars) = frame(&mut app, 20, 5);
    let mut input = ScrollBarInput::default();
    assert!(
        input
            .handle_mouse(
                mouse(MouseEventKind::Down(MouseButton::Left), 19, 0),
                &app.ui_tree,
                &rects,
                &bars
            )
            .is_some()
    );
    let UiEvent::ScrollRequested {
        target,
        orientation,
        offset,
    } = input
        .handle_mouse(
            mouse(MouseEventKind::Drag(MouseButton::Left), 4, 30),
            &app.ui_tree,
            &rects,
            &bars,
        )
        .unwrap()
    else {
        panic!("scroll request expected")
    };
    assert_eq!(offset, 35);
    assert!(
        app.controls
            .scroll_to(target, orientation, offset, &app.workspace, &rects)
    );
    let (rects, editors, bars) = frame(&mut app, 20, 5);
    assert_eq!(editors[&UiNodeId(2)].lines[0], "line 35");
    assert_eq!(editors[&UiNodeId(2)].cursor, None);
    assert_eq!(app.controls.focused_editor, Some(UiNodeId(2)));
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection(),
        selection
    );
    assert_eq!(bars[&UiNodeId(3)].metrics.offset, 35);
    assert!(
        input
            .handle_mouse(
                mouse(MouseEventKind::Up(MouseButton::Left), 4, 30),
                &app.ui_tree,
                &rects,
                &bars
            )
            .is_some()
    );
    assert!(
        input
            .handle_mouse(
                mouse(MouseEventKind::Drag(MouseButton::Left), 19, 0),
                &app.ui_tree,
                &rects,
                &bars
            )
            .is_none()
    );
    assert_eq!(frame(&mut app, 20, 5).1[&UiNodeId(2)].lines[0], "line 35");
    app.handle_editor_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), &rects);
    assert_eq!(frame(&mut app, 20, 5).1[&UiNodeId(2)].lines[0], "line 0");
}

#[test]
fn wheel_pages_and_hidden_scrollbar_cancel_mouse_capture() {
    let mut app = setup(&lines(30));
    let (rects, _, bars) = frame(&mut app, 20, 5);
    let mut input = ScrollBarInput::default();
    let UiEvent::ScrollRequested { offset, .. } = input
        .handle_mouse(
            mouse(MouseEventKind::Down(MouseButton::Left), 19, 4),
            &app.ui_tree,
            &rects,
            &bars,
        )
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(offset, 5);
    assert!(app.handle_editor_mouse(mouse(MouseEventKind::ScrollDown, 2, 2), &rects));
    assert_eq!(app.controls.editors[&UiNodeId(2)].scroll_line, 3);
    let (rects, _, bars) = frame(&mut app, 20, 5);
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), 19, 0),
        &app.ui_tree,
        &rects,
        &bars,
    );
    app.ui_tree
        .apply(UiCommand::SetVisible {
            id: UiNodeId(3),
            visible: false,
        })
        .unwrap();
    let (rects, _, bars) = frame(&mut app, 20, 5);
    assert_eq!(rects[&UiNodeId(2)].width, 20);
    input.refresh(&app.ui_tree, &rects, &bars);
    assert!(
        input
            .handle_mouse(
                mouse(MouseEventKind::Up(MouseButton::Left), 19, 4),
                &app.ui_tree,
                &rects,
                &bars
            )
            .is_none()
    );
}

#[test]
fn linked_scrollbar_renders_thumb_and_track_using_plugin_colors() {
    let mut app = setup(&lines(20));
    let (rects, editors, bars) = frame(&mut app, 20, 5);
    let mut terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_controls(
                frame,
                &app.ui_tree,
                &rects,
                UiInteractionState::default(),
                &editors,
                &bars,
            )
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(19, 0)].symbol(), "█");
    assert_eq!(buffer[(19, 0)].fg, ratatui::style::Color::Rgb(80, 100, 120));
    assert_eq!(buffer[(19, 4)].symbol(), " ");
    assert_eq!(buffer[(19, 4)].bg, ratatui::style::Color::Rgb(20, 30, 40));
}

#[test]
fn two_axes_settle_before_render_and_horizontal_scroll_uses_display_cells() {
    let mut app = EditorTest::with_source(
        r#"
        editor.column({region='center',height='fill'},function()
            local field
            editor.row({height='fill'},function()
                field=editor.create_editor({})
                editor.create_scrollbar({target=field,orientation='vertical'})
            end)
            editor.create_scrollbar({target=field,orientation='horizontal'})
        end)
    "#,
    )
    .unwrap();
    let initial = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 10, 5));
    app.handle_editor_paste("\t界123456789\na\nb\nc\nd", &initial);
    let (rects, _, bars) = frame(&mut app, 10, 5);
    assert_eq!(rects[&UiNodeId(3)], Rect::new(0, 0, 9, 4));
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[&UiNodeId(5)].metrics.content_length, 16);
    assert!(app.controls.scroll_to(
        UiNodeId(3),
        ScrollOrientation::Horizontal,
        usize::MAX,
        &app.workspace,
        &rects
    ));
    assert_eq!(app.controls.editors[&UiNodeId(3)].scroll_column, 7);
}

#[test]
fn horizontal_viewport_supports_offsets_beyond_u16() {
    let text = "a".repeat(70_000);
    let mut app = setup(&text);
    app.controls
        .editors
        .get_mut(&UiNodeId(2))
        .unwrap()
        .view
        .set_cursor(70_000, 70_000)
        .unwrap();
    let (rects, editors, bars) = frame(&mut app, 20, 5);
    assert_eq!(editors[&UiNodeId(2)].scroll_column, 69_981);
    assert_eq!(editors[&UiNodeId(2)].cursor, Some((19, 0)));
    let mut terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_controls(
                frame,
                &app.ui_tree,
                &rects,
                UiInteractionState::default(),
                &editors,
                &bars,
            )
        })
        .unwrap();
    assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "a");
    assert_eq!(terminal.backend().buffer()[(19, 0)].symbol(), " ");
}

#[test]
fn scrolling_into_a_wide_grapheme_preserves_remaining_cell_positions() {
    let mut app = setup("界ab");
    let (rects, _, _) = frame(&mut app, 3, 2);
    app.controls.scroll_to(
        UiNodeId(2),
        ScrollOrientation::Horizontal,
        1,
        &app.workspace,
        &rects,
    );
    let (rects, editors, bars) = frame(&mut app, 3, 2);
    let mut terminal = Terminal::new(TestBackend::new(3, 2)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_controls(
                frame,
                &app.ui_tree,
                &rects,
                UiInteractionState::default(),
                &editors,
                &bars,
            )
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), " ");
    assert_eq!(buffer[(1, 0)].symbol(), "a");
    assert_eq!(buffer[(2, 0)].symbol(), "b");
}

#[test]
fn default_plugin_shows_and_drags_horizontal_bar_then_reclaims_its_row() {
    use crate::contracts::UiContent;
    let mut app =
        EditorTest::with_script(std::path::Path::new("plugins/default/plugin.lua")).unwrap();
    let field = app
        .ui_tree
        .nodes()
        .find(|node| matches!(node.content, UiContent::Editor { .. }))
        .unwrap()
        .id;
    let horizontal = app
        .ui_tree
        .nodes()
        .find(|node| {
            matches!(
                node.content,
                UiContent::ScrollBar {
                    orientation: ScrollOrientation::Horizontal,
                    ..
                }
            )
        })
        .unwrap()
        .id;
    let (rects, _, bars) = frame(&mut app, 20, 6);
    assert!(bars.is_empty());
    assert_eq!(rects[&field], Rect::new(0, 2, 20, 3));

    app.handle_editor_paste(&format!("{}\na\nb\nc\nd", "x".repeat(80)), &rects);
    let doc_id = app.controls.editors[&field].view.document_id();
    let length = app.workspace.document(doc_id).unwrap().char_count();
    app.controls
        .editors
        .get_mut(&field)
        .unwrap()
        .view
        .set_cursor(0, length)
        .unwrap();
    let (rects, _, bars) = frame(&mut app, 20, 6);
    assert_eq!(bars.len(), 2);
    assert_eq!(rects[&field], Rect::new(0, 2, 19, 2));
    assert_eq!(rects[&horizontal], Rect::new(0, 4, 20, 1));
    let mut input = ScrollBarInput::default();
    assert!(
        input
            .handle_mouse(
                mouse(MouseEventKind::Down(MouseButton::Left), 0, 4),
                &app.ui_tree,
                &rects,
                &bars
            )
            .is_some()
    );
    let UiEvent::ScrollRequested {
        target,
        orientation,
        offset,
    } = input
        .handle_mouse(
            mouse(MouseEventKind::Drag(MouseButton::Left), 100, 4),
            &app.ui_tree,
            &rects,
            &bars,
        )
        .unwrap()
    else {
        panic!("scroll request expected")
    };
    assert_eq!(target, field);
    assert_eq!(orientation, ScrollOrientation::Horizontal);
    assert_eq!(offset, 62);
    assert!(
        app.controls
            .scroll_to(target, orientation, offset, &app.workspace, &rects)
    );
    assert_eq!(frame(&mut app, 20, 6).2[&horizontal].metrics.offset, 62);

    let (rects, _, bars) = frame(&mut app, 100, 10);
    assert!(bars.is_empty());
    assert_eq!(rects[&field], Rect::new(0, 2, 100, 7));
    assert_eq!(app.controls.editors[&field].scroll_column, 0);
}
