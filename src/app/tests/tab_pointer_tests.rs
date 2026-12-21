use super::{
    new_document_tests::{edit, pump, with_tabs},
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId, UiParent},
    tui::{
        c_ui_input::UiInput, c_ui_renderer::UiRenderer, clipping::visible_area, popups::PopupInput,
    },
};
use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, layout::Position};

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }
}
fn send(app: &mut App, input: &mut UiInput, event: MouseEvent, width: u16) {
    let rects = frame(app, width, 15);
    if let Some(action) = input.handle_mouse(event, &app.ui_tree, &rects) {
        app.plugins_system.handle_ui_event(&action);
    }
    pump(app);
    frame(app, width, 15);
}
fn widget(app: &App, title: &str) -> UiNodeId {
    let button = button(app, title);
    let Some(UiParent::Node(id)) = app.ui_tree.parent(button) else {
        panic!()
    };
    id
}
fn order(app: &App) -> Vec<String> {
    let first = app
        .ui_tree
        .nodes()
        .find(|node| matches!(node.content, UiContent::MaskedRow))
        .unwrap()
        .id;
    let Some(UiParent::Node(parent)) = app.ui_tree.parent(first) else {
        panic!()
    };
    app.ui_tree
        .children(parent)
        .unwrap()
        .iter()
        .map(|row| {
            let button = app.ui_tree.children(*row).unwrap()[0];
            let text = app.ui_tree.children(button).unwrap()[0];
            let UiContent::Text { text, .. } = &app.ui_tree.node(text).unwrap().content else {
                panic!()
            };
            text.trim().into()
        })
        .collect()
}
fn active_doc(app: &App) -> u64 {
    app.ui_tree
        .paint_order()
        .into_iter()
        .find_map(|id| match app.ui_tree.node(id).unwrap().content {
            UiContent::Editor {
                document_id: Some(doc),
            } => Some(doc),
            _ => None,
        })
        .unwrap()
}

#[test]
fn dragging_reorders_tabs_and_keyboard_cycle_uses_the_new_order() {
    let (mut app, _, first_doc, _) = with_tabs(vec![]);
    edit(&mut app, "First");
    run(&mut app, "file.new");
    let second_doc = active_doc(&app);
    run(&mut app, "file.new");
    let rects = frame(&mut app, 100, 15);
    let source = button(&app, " Untitled 1 * ");
    let from = rects[&source];
    let target = rects[&widget(&app, " Untitled 3 ")];
    let x = target.x + target.width / 2 + 1;
    let mut input = UiInput::new();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Down(MouseButton::Left), from.x + 2, 1),
        100,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), x, 1),
        100,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Up(MouseButton::Left), x, 1),
        100,
    );
    assert_eq!(order(&app), ["Untitled 2", "Untitled 3", "Untitled 1 *"]);
    assert_eq!(active_doc(&app), first_doc);
    assert_eq!(app.workspace.documents().count(), 3);
    assert_eq!(
        app.workspace.document(first_doc).unwrap().text().join("\n"),
        "First"
    );
    run(&mut app, "tabs.next");
    assert_eq!(active_doc(&app), second_doc);
}

#[test]
fn click_and_drag_from_the_close_button_do_not_reorder_or_close_tabs() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    run(&mut app, "file.new");
    let rects = frame(&mut app, 100, 15);
    let row = widget(&app, " Untitled 1 ");
    let cross = app.ui_tree.children(row).unwrap()[1];
    let area = rects[&cross];
    let mut input = UiInput::new();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Down(MouseButton::Left), area.x, 1),
        100,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 38, 1),
        100,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Up(MouseButton::Left), 38, 1),
        100,
    );
    assert_eq!(order(&app), ["Untitled 1", "Untitled 2", "Untitled 3"]);
    assert_eq!(app.workspace.documents().count(), 3);
    let title = button(&app, " Untitled 1 ");
    click(&mut app, title, 100, 15);
    assert_eq!(order(&app), ["Untitled 1", "Untitled 2", "Untitled 3"]);
}

#[test]
fn partial_tab_is_masked_without_reflowing_its_close_button_or_covering_overflow() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    run(&mut app, "file.new");
    run(&mut app, "tabs.next");
    let rects = frame(&mut app, 32, 15);
    let second = widget(&app, " Untitled 2 ");
    let cross = app.ui_tree.children(second).unwrap()[1];
    assert_eq!(rects[&second].width, 13);
    assert_eq!(rects[&cross].width, 3);
    assert_eq!(visible_area(cross, &app.ui_tree, &rects).width, 1);
    let overflow = button(&app, "▾");
    let hit = UiInput::node_at(Position::new(30, 1), &app.ui_tree, &rects).unwrap();
    assert!(app.ui_tree.is_descendant(hit, overflow));
    let mut terminal = Terminal::new(TestBackend::new(32, 15)).unwrap();
    terminal
        .draw(|frame| UiRenderer::new().render(frame, &app.ui_tree, &rects))
        .unwrap();
    assert_eq!(terminal.backend().buffer()[(28, 1)].symbol(), " ");
    assert_eq!(terminal.backend().buffer()[(30, 1)].symbol(), "▾");
}

#[test]
fn wheel_scrolls_tabs_without_switching_the_document_and_focus_loss_stops_dragging() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    run(&mut app, "file.new");
    run(&mut app, "tabs.next");
    frame(&mut app, 30, 15);
    let doc = active_doc(&app);
    let mut input = UiInput::new();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::ScrollDown, 2, 1),
        30,
    );
    let rects = frame(&mut app, 30, 15);
    assert!(!rects.contains_key(&button(&app, " Untitled 1 ")));
    assert_eq!(active_doc(&app), doc);
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::ScrollUp, 2, 1),
        30,
    );
    assert!(frame(&mut app, 30, 15).contains_key(&button(&app, " Untitled 1 ")));
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Down(MouseButton::Left), 2, 1),
        30,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 3, 1),
        30,
    );
    let before = order(&app);
    input.reset();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 20, 1),
        30,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Up(MouseButton::Left), 20, 1),
        30,
    );
    assert_eq!(order(&app), before);
}

#[test]
fn wheel_scrolls_the_popup_by_one_entry_and_is_blocked_outside_it() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    for _ in 0..9 {
        run(&mut app, "file.new");
    }
    frame(&mut app, 30, 7);
    let overflow = button(&app, "▾");
    click(&mut app, overflow, 30, 7);
    let doc = active_doc(&app);
    let rects = frame(&mut app, 30, 7);
    let root = app.ui_tree.top_popup().unwrap();
    let UiContent::Popup { panel } = app.ui_tree.node(root).unwrap().content else {
        panic!()
    };
    let area = rects[&panel];
    let mut popup = PopupInput::default();
    let result = popup.handle_event(
        &Event::Mouse(mouse(MouseEventKind::ScrollUp, area.x, area.y)),
        &mut app.ui_tree,
        &rects,
    );
    assert!(result.consumed);
    app.plugins_system.handle_ui_event(&result.action.unwrap());
    pump(&mut app);
    frame(&mut app, 30, 7);
    assert!(app.ui_tree.node(caption(&app, "  Untitled 6")).is_some());
    assert_eq!(active_doc(&app), doc);
    let rects = frame(&mut app, 30, 7);
    let result = popup.handle_event(
        &Event::Mouse(mouse(MouseEventKind::ScrollUp, 0, 0)),
        &mut app.ui_tree,
        &rects,
    );
    assert!(result.consumed);
    assert!(result.action.is_none());
    assert_eq!(active_doc(&app), doc);
}

#[test]
fn dragging_at_the_edge_reaches_hidden_tabs_without_losing_capture() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    for _ in 0..4 {
        run(&mut app, "file.new");
    }
    run(&mut app, "tabs.next");
    frame(&mut app, 30, 15);
    let mut input = UiInput::new();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Down(MouseButton::Left), 2, 1),
        30,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 26, 1),
        30,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 26, 1),
        30,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 26, 1),
        30,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Up(MouseButton::Left), 25, 1),
        30,
    );
    assert_eq!(
        order(&app),
        [
            "Untitled 2",
            "Untitled 3",
            "Untitled 4",
            "Untitled 5",
            "Untitled 1"
        ]
    );
    assert_eq!(active_doc(&app), doc);
    assert_eq!(app.workspace.documents().count(), 5);
}

#[test]
fn masked_row_does_not_draw_a_partial_wide_character_over_its_neighbour() {
    let mut app = App::with_source(
        r#"
        editor.row({region='top',height=1},function()
            editor.row({width='fill',height=1},function()
                editor.masked_row({width=6,height=1},function()
                    editor.create_text('界界界',{width=6,height=1})
                end)
            end)
            local button=editor.create_button({width=3,height=1},function() end)
            editor.create_text('▾',{parent=button,style={align='center'}})
        end)
    "#,
    )
    .unwrap();
    let rects = frame(&mut app, 6, 4);
    let mut terminal = Terminal::new(TestBackend::new(6, 4)).unwrap();
    terminal
        .draw(|frame| UiRenderer::new().render(frame, &app.ui_tree, &rects))
        .unwrap();
    assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "界");
    assert_eq!(terminal.backend().buffer()[(2, 0)].symbol(), " ");
    assert_eq!(terminal.backend().buffer()[(4, 0)].symbol(), "▾");
}

#[test]
fn dragging_a_tab_to_the_left_preserves_ids_and_invalid_reorder_is_rejected() {
    use crate::contracts::UiCommand;
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    run(&mut app, "file.new");
    let rects = frame(&mut app, 100, 15);
    let source = button(&app, " Untitled 3 ");
    let from = rects[&source];
    let mut input = UiInput::new();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Down(MouseButton::Left), from.x + 2, 1),
        100,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Drag(MouseButton::Left), 5, 1),
        100,
    );
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Up(MouseButton::Left), 5, 1),
        100,
    );
    assert_eq!(order(&app), ["Untitled 3", "Untitled 1", "Untitled 2"]);
    assert_eq!(button(&app, " Untitled 3 "), source);
    let node = widget(&app, " Untitled 3 ");
    assert!(
        app.ui_tree
            .apply(UiCommand::MoveChild {
                id: node,
                index: 99
            })
            .is_err()
    );
    assert_eq!(order(&app), ["Untitled 3", "Untitled 1", "Untitled 2"]);
}

fn middle_click(app: &mut App, id: UiNodeId, width: u16) {
    let rects = frame(app, width, 15);
    let area = visible_area(id, &app.ui_tree, &rects);
    assert!(!area.is_empty());
    let mut input = UiInput::new();
    for kind in [
        MouseEventKind::Down(MouseButton::Middle),
        MouseEventKind::Up(MouseButton::Middle),
    ] {
        send(app, &mut input, mouse(kind, area.x, area.y), width);
    }
}

#[test]
fn middle_click_closes_inactive_active_and_last_document_tabs() {
    let (mut app, _, first_doc, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    let second_doc = active_doc(&app);
    run(&mut app, "file.new");
    let third_doc = active_doc(&app);
    let first = button(&app, " Untitled 1 ");
    middle_click(&mut app, first, 100);
    assert!(app.workspace.document(first_doc).is_none());
    assert_eq!(active_doc(&app), third_doc);
    assert_eq!(order(&app), ["Untitled 2", "Untitled 3"]);

    let third = button(&app, " Untitled 3 ");
    middle_click(&mut app, third, 100);
    assert!(app.workspace.document(third_doc).is_none());
    assert_eq!(active_doc(&app), second_doc);
    let second = button(&app, " Untitled 2 ");
    middle_click(&mut app, second, 100);
    assert!(app.workspace.document(second_doc).is_none());
    assert_eq!(app.workspace.documents().count(), 1);
    assert_eq!(order(&app), ["Untitled 4"]);
}

#[test]
fn middle_click_on_a_dirty_inactive_tab_can_cancel_or_discard_without_switching() {
    use super::new_document_tests::choose;
    let (mut app, _, doc, _) = with_tabs(vec![]);
    edit(&mut app, "Unsaved");
    run(&mut app, "file.new");
    edit(&mut app, "Active");
    let current = active_doc(&app);
    let first = button(&app, " Untitled 1 * ");
    middle_click(&mut app, first, 100);
    assert!(app.ui_tree.top_popup().is_some());
    assert_eq!(active_doc(&app), current);
    choose(&mut app, "Cancel");
    assert!(app.workspace.document(doc).is_some());
    assert_eq!(button(&app, " Untitled 1 * "), first);
    middle_click(&mut app, first, 100);
    choose(&mut app, "Don't Save");
    assert!(app.workspace.document(doc).is_none());
    assert_eq!(active_doc(&app), current);
    assert_eq!(order(&app), ["Untitled 2 *"]);
}

#[test]
fn middle_click_close_can_save_the_document_before_removing_the_tab() {
    use super::new_document_tests::{choose, temporary};
    use crate::platform::FileDialogChoice;
    let path = temporary("middle-click-save.txt");
    let (mut app, _, doc, calls) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    edit(&mut app, "Saved via middle click");
    run(&mut app, "file.new");
    let current = active_doc(&app);
    let first = button(&app, " Untitled 1 * ");
    middle_click(&mut app, first, 100);
    choose(&mut app, "Save");
    assert_eq!(calls.get(), 1);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "Saved via middle click"
    );
    assert!(app.workspace.document(doc).is_none());
    assert_eq!(active_doc(&app), current);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn middle_click_uses_generic_close_hooks_and_respects_non_closable_tabs() {
    let mut app = App::with_source(
        r#"
        local status=editor.create_text('Requests 0',{region='bottom'})
        local count=0
        local tabs=editor.tabs({region='center',on_close=function()
            count=count+1
            editor.set_text(status,'Requests '..count)
        end})
        tabs:add({title='Closable'},function() editor.create_text('Body') end)
        tabs:add({title='Pinned',closable=false,select=false},function() end)
        "#,
    )
    .unwrap();
    let pinned = button(&app, " Pinned ");
    middle_click(&mut app, pinned, 100);
    caption(&app, "Requests 0");
    let closable = button(&app, " Closable ");
    middle_click(&mut app, closable, 100);
    caption(&app, "Requests 1");
    assert_eq!(button(&app, " Closable "), closable);
    let row = widget(&app, " Closable ");
    let cross = app.ui_tree.children(row).unwrap()[1];
    middle_click(&mut app, cross, 100);
    caption(&app, "Requests 2");
    assert_eq!(order(&app), ["Closable", "Pinned"]);
    assert_eq!(app.workspace.documents().count(), 0);
}

#[test]
fn middle_release_without_a_click_or_after_drag_or_reset_does_not_close_tabs() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    let rects = frame(&mut app, 100, 15);
    let first = rects[&button(&app, " Untitled 1 ")];
    let second = rects[&button(&app, " Untitled 2 ")];
    let mut input = UiInput::new();
    for (kind, x) in [
        (MouseEventKind::Up(MouseButton::Middle), first.x),
        (MouseEventKind::Down(MouseButton::Middle), first.x),
        (MouseEventKind::Up(MouseButton::Middle), second.x),
        (MouseEventKind::Down(MouseButton::Middle), first.x),
        (MouseEventKind::Drag(MouseButton::Middle), first.x + 1),
        (MouseEventKind::Up(MouseButton::Middle), first.x),
        (MouseEventKind::Down(MouseButton::Middle), first.x),
    ] {
        send(&mut app, &mut input, mouse(kind, x, first.y), 100);
    }
    input.reset();
    send(
        &mut app,
        &mut input,
        mouse(MouseEventKind::Up(MouseButton::Middle), first.x, first.y),
        100,
    );
    assert_eq!(order(&app), ["Untitled 1", "Untitled 2"]);
    assert_eq!(app.workspace.documents().count(), 2);
}

#[test]
fn middle_click_in_the_overflow_list_closes_the_hidden_tab() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    for _ in 0..4 {
        run(&mut app, "file.new");
    }
    let current = active_doc(&app);
    let overflow = button(&app, "▾");
    click(&mut app, overflow, 30, 15);
    let rects = frame(&mut app, 30, 15);
    let entry = button(&app, "  Untitled 1");
    let area = rects[&entry];
    let mut popup = PopupInput::default();
    for kind in [
        MouseEventKind::Down(MouseButton::Middle),
        MouseEventKind::Up(MouseButton::Middle),
    ] {
        let rects = frame(&mut app, 30, 15);
        let result = popup.handle_event(
            &Event::Mouse(mouse(kind, area.x, area.y)),
            &mut app.ui_tree,
            &rects,
        );
        assert!(result.consumed);
        if let Some(event) = result.action {
            app.plugins_system.handle_ui_event(&event);
        }
        pump(&mut app);
    }
    assert!(app.workspace.document(doc).is_none());
    assert_eq!(active_doc(&app), current);
    assert!(app.ui_tree.top_popup().is_none());
}
