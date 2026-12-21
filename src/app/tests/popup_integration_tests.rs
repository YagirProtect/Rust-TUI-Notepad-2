use crate::{
    app::App,
    contracts::{UiContent, UiParent},
    tui::{c_ui_input::UiInput, popups::PopupInput},
};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::time::Instant;

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn file_popup_opens_below_button_and_closes_without_losing_editor_focus() {
    let mut app = App::with_script(std::path::Path::new("plugins/default/plugin.lua")).unwrap();
    let file_caption = app
        .ui_tree
        .nodes()
        .find(|node| matches!(&node.content,UiContent::Text{text,..} if text=="File"))
        .unwrap()
        .id;
    let Some(UiParent::Node(button)) = app.ui_tree.parent(file_caption) else {
        panic!()
    };
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    assert!(
        app.editor_controls
            .has_focused_editor(&app.workspace, &rectangles)
    );
    let mut input = UiInput::new();
    let area = rectangles[&button];
    let down = mouse(MouseEventKind::Down(MouseButton::Left), area.x, area.y);
    assert!(
        !app.editor_controls
            .handle_mouse(down, &app.ui_tree, &app.workspace, &rectangles)
    );
    input.handle_mouse(down, &app.ui_tree, &rectangles);
    let action = input
        .handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), area.x, area.y),
            &app.ui_tree,
            &rectangles,
        )
        .unwrap();
    app.plugins_system.handle_ui_event(&action);
    assert!(app.update_lua_ui(Instant::now()));
    let root = app.ui_tree.top_popup().unwrap();
    let UiContent::Popup { panel } = app.ui_tree.node(root).unwrap().content else {
        panic!()
    };
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    assert_eq!(rectangles[&panel], Rect::new(area.x, area.bottom(), 24, 8));
    assert!(
        app.editor_controls
            .has_focused_editor(&app.workspace, &rectangles)
    );
    let captions: Vec<_> = app
        .ui_tree
        .paint_order()
        .into_iter()
        .filter(|id| app.ui_tree.is_descendant(*id, panel))
        .filter_map(|id| match &app.ui_tree.node(id)?.content {
            UiContent::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        captions,
        [
            "  New",
            "  Open...",
            "  Save",
            "  Save As...",
            "",
            "  Settings",
            "",
            "  Exit"
        ]
    );
    let mut popup = PopupInput::default();
    let result = popup.handle_event(
        &Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        &mut app.ui_tree,
        &rectangles,
    );
    assert!(result.consumed && result.closed);
    app.sync_ui_controls();
    assert!(app.ui_tree.top_popup().is_none());
    assert!(
        app.editor_controls
            .has_focused_editor(&app.workspace, &rectangles)
    );
    assert_eq!(
        app.ui_tree
            .nodes()
            .filter(|node| matches!(node.content, UiContent::Editor { .. }))
            .count(),
        1
    );
    assert!(app.ui_tree.node(root).is_none());
}

#[test]
fn about_dialog_blocks_document_input_and_restores_its_focus_cursor_and_selection() {
    use crate::contracts::UiEvent;
    let mut app = App::with_script(std::path::Path::new("plugins/default/plugin.lua")).unwrap();
    let editor = app
        .ui_tree
        .nodes()
        .find(|node| matches!(node.content, UiContent::Editor { .. }))
        .unwrap()
        .id;
    let about_caption = app
        .ui_tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text == "About"))
        .unwrap()
        .id;
    let Some(UiParent::Node(about)) = app.ui_tree.parent(about_caption) else {
        panic!()
    };
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    assert!(
        app.editor_controls
            .handle_paste("keep this text", &mut app.workspace, &rects)
    );
    app.editor_controls.process_document_changes();
    let select = KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT);
    assert!(
        app.editor_controls
            .handle_key(select, &mut app.workspace, &rects)
    );
    let before = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rects, true)[&editor]
        .clone();
    assert!(!before.selection.is_empty());

    app.plugins_system.handle_ui_event(&UiEvent::ActionInvoked {
        id: about,
        action: "click".into(),
    });
    app.update_lua_ui(Instant::now());
    let root = app.ui_tree.top_popup().unwrap();
    assert!(matches!(
        app.ui_tree.node(root).unwrap().content,
        UiContent::Dialog { .. }
    ));
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    let mut overlay = PopupInput::default();
    overlay.refresh(&mut app.ui_tree, &rects);
    let during =
        app.editor_controls
            .snapshots(&app.ui_tree, &app.workspace, &rects, !overlay.is_open());
    assert!(during[&editor].cursor.is_none());
    for event in [
        Event::Paste("must not be inserted".into()),
        Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
    ] {
        assert!(
            overlay
                .handle_event(&event, &mut app.ui_tree, &rects)
                .consumed
        );
    }
    let closed = overlay.handle_event(
        &Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        &mut app.ui_tree,
        &rects,
    );
    assert!(closed.closed && closed.consumed);
    app.plugins_system.handle_ui_event(&closed.action.unwrap());
    app.sync_ui_controls();
    app.update_lua_ui(Instant::now());
    assert!(app.ui_tree.top_popup().is_none());
    let after = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rects, true);
    assert_eq!(after[&editor], before);
    assert!(
        app.editor_controls
            .has_focused_editor(&app.workspace, &rects)
    );
}
