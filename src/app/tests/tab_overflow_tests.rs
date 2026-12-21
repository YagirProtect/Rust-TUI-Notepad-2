use super::new_document_tests::{edit, pump, temporary, with_tabs};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId, UiParent},
    platform::FileDialogChoice,
    tui::{c_ui_input::UiInput, popups::PopupInput},
};
use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

pub(super) fn frame(
    app: &mut App,
    width: u16,
    height: u16,
) -> std::collections::HashMap<UiNodeId, Rect> {
    let area = Rect::new(0, 0, width, height);
    for _ in 0..4 {
        let rects = app.layout_engine.compute(&app.ui_tree, area);
        app.publish_ui_layout(&rects, area);
        pump(app);
    }
    app.layout_engine.compute(&app.ui_tree, area)
}
pub(super) fn run(app: &mut App, name: &str) {
    app.command_system
        .borrow_mut()
        .enqueue(name.into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.execute_queued_commands(&rects);
    pump(app);
}
pub(super) fn caption(app: &App, text: &str) -> UiNodeId {
    app.ui_tree
        .nodes()
        .find(|node| matches!(&node.content,UiContent::Text {text:value,..} if value==text))
        .unwrap()
        .id
}
pub(super) fn button(app: &App, text: &str) -> UiNodeId {
    let Some(UiParent::Node(id)) = app.ui_tree.parent(caption(app, text)) else {
        panic!()
    };
    id
}
pub(super) fn click(app: &mut App, id: UiNodeId, width: u16, height: u16) {
    let rects = frame(app, width, height);
    let area = rects[&id];
    assert!(!area.is_empty());
    let mut input = UiInput::new();
    let mut popup = PopupInput::default();
    let modal = app.ui_tree.top_popup().is_some();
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
        let event = if modal {
            popup
                .handle_event(&Event::Mouse(mouse), &mut app.ui_tree, &rects)
                .action
        } else {
            input.handle_mouse(mouse, &app.ui_tree, &rects)
        };
        if let Some(event) = event {
            app.plugins_system.handle_ui_event(&event);
        }
    }
    pump(app);
    frame(app, width, height);
}

#[test]
fn overflow_appears_only_when_needed_and_reserves_its_space_on_the_right() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    let rects = frame(&mut app, 31, 15);
    let overflow = button(&app, "▾");
    assert!(!app.ui_tree.node(overflow).unwrap().visible);
    assert!(!rects[&button(&app, " Untitled 1 ")].is_empty());
    let rects = frame(&mut app, 30, 15);
    assert!(app.ui_tree.node(overflow).unwrap().visible);
    assert_eq!(rects[&overflow], Rect::new(27, 1, 3, 1));
    assert!(rects[&button(&app, " Untitled 2 ")].width > 0);
    frame(&mut app, 80, 15);
    assert!(!app.ui_tree.node(overflow).unwrap().visible);
    // Another unchanged frame must not queue new UI commands.
    assert!(!app.update_lua_ui(std::time::Instant::now()));
}

#[test]
fn popup_selects_a_hidden_tab_and_makes_it_visible_in_the_strip() {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, "First document");
    for _ in 0..4 {
        run(&mut app, "file.new");
    }
    let rects = frame(&mut app, 30, 20);
    assert!(!rects.contains_key(&button(&app, " Untitled 1 * ")));
    let overflow = button(&app, "▾");
    click(&mut app, overflow, 30, 20);
    let root = app.ui_tree.top_popup().unwrap();
    let label = caption(&app, "  Untitled 1 *");
    assert!(app.ui_tree.is_descendant(label, root));
    let selected = button(&app, "  Untitled 1 *");
    click(&mut app, selected, 30, 20);
    assert!(app.ui_tree.top_popup().is_none());
    let rects = frame(&mut app, 30, 20);
    assert!(rects.contains_key(&view));
    assert!(rects[&button(&app, " Untitled 1 * ")].width > 0);
    assert_eq!(
        app.workspace.document(doc).unwrap().text().join("\n"),
        "First document"
    );
}

#[test]
fn popup_pages_make_every_tab_accessible_on_a_short_screen() {
    let (mut app, view, _, _) = with_tabs(vec![]);
    for _ in 0..9 {
        run(&mut app, "file.new");
    }
    frame(&mut app, 30, 7);
    let overflow = button(&app, "▾");
    click(&mut app, overflow, 30, 7);
    for _ in 0..2 {
        let previous = button(&app, "< Previous");
        click(&mut app, previous, 30, 7);
    }
    let selected = button(&app, "  Untitled 1");
    click(&mut app, selected, 30, 7);
    assert!(frame(&mut app, 30, 7).contains_key(&view));
    assert!(app.ui_tree.top_popup().is_none());
    assert_eq!(app.plugins_system.layout_views().len(), 1);
}

#[test]
fn dirty_mark_changes_overflow_and_long_tabs_keep_the_close_button_visible() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    frame(&mut app, 31, 15);
    let overflow = button(&app, "▾");
    assert!(!app.ui_tree.node(overflow).unwrap().visible);
    edit(&mut app, "Changed");
    pump(&mut app);
    frame(&mut app, 31, 15);
    assert!(app.ui_tree.node(overflow).unwrap().visible);
    run(&mut app, "editor.undo");
    frame(&mut app, 31, 15);
    assert!(!app.ui_tree.node(overflow).unwrap().visible);
    let rects = frame(&mut app, 10, 15);
    let title = button(&app, " Untitled 2 ");
    let Some(UiParent::Node(tab)) = app.ui_tree.parent(title) else {
        panic!()
    };
    let cross = app
        .ui_tree
        .children(tab)
        .unwrap()
        .iter()
        .copied()
        .find(|id| *id != title)
        .unwrap();
    assert_eq!(rects[&cross].width, 3);
}

#[test]
fn unicode_names_are_measured_in_cells_and_popup_reacts_to_resize() {
    let directory = temporary("unicode-overflow");
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("中🦀文.txt");
    std::fs::write(&path, "Text").unwrap();
    let (mut app, _, _, _) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    run(&mut app, "file.open");
    frame(&mut app, 31, 15);
    let overflow = button(&app, "▾");
    assert!(!app.ui_tree.node(overflow).unwrap().visible);
    frame(&mut app, 30, 15);
    assert!(app.ui_tree.node(overflow).unwrap().visible);
    click(&mut app, overflow, 30, 15);
    assert!(app.ui_tree.top_popup().is_some());
    frame(&mut app, 80, 15);
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 80, 15));
    assert!(PopupInput::default().refresh(&mut app.ui_tree, &rects));
    app.sync_ui_controls();
    assert!(app.ui_tree.top_popup().is_none());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(directory).unwrap();
}
