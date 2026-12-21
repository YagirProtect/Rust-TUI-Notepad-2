use crate::{
    app::App,
    command_system::{CommandContext, execute_pending, tests::support::MemoryClipboard},
    contracts::{UiContent, UiParent},
    tui::{c_ui_input::UiInput, popups::PopupInput},
};
use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use std::{path::Path, time::Instant};

fn click(app: &mut App, caption: &str) {
    let text = app
        .ui_tree
        .nodes()
        .find(|node| matches!(&node.content,UiContent::Text {text,..} if text==caption))
        .unwrap()
        .id;
    let Some(UiParent::Node(button)) = app.ui_tree.parent(text) else {
        panic!()
    };
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    let area = rects[&button];
    let mut input = UiInput::new();
    let mut popup = PopupInput::default();
    let is_popup = app.ui_tree.top_popup().is_some();
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        let mouse = MouseEvent {
            kind,
            column: area.x,
            row: area.y,
            modifiers: KeyModifiers::NONE,
        };
        let action = if is_popup {
            popup
                .handle_event(&Event::Mouse(mouse), &mut app.ui_tree, &rects)
                .action
        } else {
            app.editor_controls
                .handle_mouse(mouse, &app.ui_tree, &app.workspace, &rects);
            input.handle_mouse(mouse, &app.ui_tree, &rects)
        };
        if let Some(action) = action {
            app.plugins_system.handle_ui_event(&action);
        }
    }
    app.update_lua_ui(Instant::now());
}

fn item(app: &mut App, caption: &str, clipboard: &mut MemoryClipboard) {
    click(app, "Edit");
    click(app, caption);
    assert!(app.ui_tree.top_popup().is_none());
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    assert!(
        app.editor_controls
            .has_focused_editor(&app.workspace, &rects)
    );
    execute_pending(
        &app.command_system,
        &mut CommandContext {
            editors: &mut app.editor_controls,
            workspace: &mut app.workspace,
            clipboard,
            rectangles: &rects,
        },
    );
}

#[test]
fn edit_menu_uses_existing_commands_and_preserves_selection_when_opened() {
    let mut app = App::with_script(Path::new("plugins/default/plugin.lua")).unwrap();
    let doc = app
        .ui_tree
        .nodes()
        .find_map(|node| match node.content {
            UiContent::Editor { document_id } => document_id,
            _ => None,
        })
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 24));
    app.editor_controls
        .handle_paste("Hello 🦀", &mut app.workspace, &rects);
    let mut clipboard = MemoryClipboard::default();
    item(&mut app, "  Select All", &mut clipboard);
    item(&mut app, "  Copy", &mut clipboard);
    assert_eq!(clipboard.text.as_deref(), Some("Hello 🦀"));
    item(&mut app, "  Cut", &mut clipboard);
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
    item(&mut app, "  Undo", &mut clipboard);
    assert_eq!(
        app.workspace.document(doc).unwrap().text().join("\n"),
        "Hello 🦀"
    );
    item(&mut app, "  Redo", &mut clipboard);
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
    item(&mut app, "  Paste", &mut clipboard);
    assert_eq!(
        app.workspace.document(doc).unwrap().text().join("\n"),
        "Hello 🦀"
    );
}
