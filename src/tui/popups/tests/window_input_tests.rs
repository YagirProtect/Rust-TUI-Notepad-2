use std::collections::HashMap;

use crate::contracts::{UiCommand, UiContent, UiNodeId};
use crate::plugins_system::lua_bridge::{LuaBridge, tests::support::bridge_from_script};
use crate::tui::{
    layout::c_ui_layout_engine::UiLayoutEngine, popups::PopupInput, ui_tree::c_ui_tree::UiTree,
};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

fn scene(source: &str) -> (LuaBridge, UiTree) {
    let bridge = bridge_from_script(source, "window_input.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&bridge, &mut tree);
    (bridge, tree)
}

fn apply(bridge: &LuaBridge, tree: &mut UiTree) {
    for command in bridge.take_commands() {
        tree.apply(command).unwrap();
    }
}

fn rectangles(tree: &UiTree) -> HashMap<UiNodeId, Rect> {
    UiLayoutEngine::new().compute(tree, Rect::new(0, 0, 40, 16))
}

fn panel(tree: &UiTree) -> UiNodeId {
    match tree.node(tree.top_popup().unwrap()).unwrap().content {
        UiContent::Dialog { panel, .. } => panel,
        _ => panic!("Expected window"),
    }
}

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> Event {
    Event::Mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    })
}

const WINDOW: &str = r#"
    cancellations = 0
    editor.window({title='Window',width=20},function()
        editor.create_text('Body')
    end,function() cancellations = cancellations + 1 end)
"#;

#[test]
fn dragging_keeps_the_grab_point_and_stops_at_screen_edges_and_mouse_release() {
    let (_bridge, mut tree) = scene(WINDOW);
    let id = panel(&tree);
    let mut rects = rectangles(&tree);
    let original = rects[&id];
    let mut input = PopupInput::default();
    input.handle_event(
        &mouse(
            MouseEventKind::Down(MouseButton::Left),
            original.x + 2,
            original.y,
        ),
        &mut tree,
        &rects,
    );
    let result = input.handle_event(
        &mouse(
            MouseEventKind::Drag(MouseButton::Left),
            original.x + 7,
            original.y + 3,
        ),
        &mut tree,
        &rects,
    );
    assert!(result.consumed && !result.closed && result.action.is_none());
    rects = rectangles(&tree);
    assert_eq!(
        rects[&id],
        Rect::new(
            original.x + 5,
            original.y + 3,
            original.width,
            original.height
        )
    );
    input.handle_event(
        &mouse(MouseEventKind::Drag(MouseButton::Left), 1000, 1000),
        &mut tree,
        &rects,
    );
    rects = rectangles(&tree);
    assert_eq!(rects[&id].right(), 40);
    assert_eq!(rects[&id].bottom(), 16);
    input.handle_event(
        &mouse(MouseEventKind::Drag(MouseButton::Left), 0, 0),
        &mut tree,
        &rects,
    );
    rects = rectangles(&tree);
    assert_eq!((rects[&id].x, rects[&id].y), (0, 0));
    assert!(
        input
            .handle_event(
                &mouse(MouseEventKind::Up(MouseButton::Left), 0, 0),
                &mut tree,
                &rects
            )
            .action
            .is_none()
    );
    let stopped = tree.node(id).unwrap().layout;
    input.handle_event(
        &mouse(MouseEventKind::Drag(MouseButton::Left), 20, 10),
        &mut tree,
        &rects,
    );
    assert_eq!(tree.node(id).unwrap().layout, stopped);
}

#[test]
fn drag_coordinates_are_relative_to_the_viewport_and_reclamp_after_resize() {
    let (_bridge, mut tree) = scene(WINDOW);
    let id = panel(&tree);
    let engine = UiLayoutEngine::new();
    let rects = engine.compute(&tree, Rect::new(5, 7, 40, 16));
    let original = rects[&id];
    let mut input = PopupInput::default();
    input.handle_event(
        &mouse(
            MouseEventKind::Down(MouseButton::Left),
            original.x + 2,
            original.y,
        ),
        &mut tree,
        &rects,
    );
    input.handle_event(
        &mouse(
            MouseEventKind::Drag(MouseButton::Left),
            original.x + 7,
            original.y + 3,
        ),
        &mut tree,
        &rects,
    );
    let moved = engine.compute(&tree, Rect::new(5, 7, 40, 16));
    assert_eq!(moved[&id].x, original.x + 5);
    assert_eq!(moved[&id].y, original.y + 3);
    input.handle_event(&Event::Resize(25, 10), &mut tree, &moved);
    let resized = engine.compute(&tree, Rect::new(5, 7, 25, 10));
    assert_eq!(
        resized[&id].intersection(Rect::new(5, 7, 25, 10)),
        resized[&id]
    );
    let layout = tree.node(id).unwrap().layout;
    input.handle_event(
        &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 7),
        &mut tree,
        &resized,
    );
    assert_eq!(tree.node(id).unwrap().layout, layout);
}

#[test]
fn disabled_drag_and_clicks_in_the_body_do_not_move_the_window() {
    for source in [
        WINDOW.replace("width=20", "width=20,draggable=false"),
        WINDOW.to_owned(),
    ] {
        let (_bridge, mut tree) = scene(&source);
        let id = panel(&tree);
        let rects = rectangles(&tree);
        let area = rects[&id];
        let disabled = source.contains("draggable=false");
        let y = area.y + if disabled { 0 } else { 2 };
        let layout = tree.node(id).unwrap().layout;
        let mut input = PopupInput::default();
        input.handle_event(
            &mouse(MouseEventKind::Down(MouseButton::Left), area.x + 2, y),
            &mut tree,
            &rects,
        );
        input.handle_event(
            &mouse(MouseEventKind::Drag(MouseButton::Left), area.x + 6, y + 2),
            &mut tree,
            &rects,
        );
        assert_eq!(tree.node(id).unwrap().layout, layout);
    }
}

#[test]
fn focus_loss_header_removal_and_another_window_cancel_the_mouse_capture() {
    for mode in ["focus", "remove", "nested"] {
        let (bridge, mut tree) = scene(WINDOW);
        let id = panel(&tree);
        let mut rects = rectangles(&tree);
        let area = rects[&id];
        let layout = tree.node(id).unwrap().layout;
        let mut input = PopupInput::default();
        input.handle_event(
            &mouse(MouseEventKind::Down(MouseButton::Left), area.x + 2, area.y),
            &mut tree,
            &rects,
        );
        match mode {
            "focus" => {
                input.handle_event(&Event::FocusLost, &mut tree, &rects);
            }
            "remove" => {
                let header = match tree.node(tree.top_popup().unwrap()).unwrap().content {
                    UiContent::Dialog {
                        header: Some(header),
                        ..
                    } => header,
                    _ => panic!(),
                };
                tree.apply(UiCommand::Remove { id: header }).unwrap();
                rects = rectangles(&tree);
            }
            _ => {
                bridge.execute_script("editor.window({title='Second'},function() editor.create_text('Other') end)","nested.lua").unwrap();
                apply(&bridge, &mut tree);
                rects = rectangles(&tree);
            }
        }
        input.handle_event(
            &mouse(MouseEventKind::Drag(MouseButton::Left), 0, 0),
            &mut tree,
            &rects,
        );
        assert_eq!(tree.node(id).unwrap().layout, layout);
    }
}

#[test]
fn close_button_is_not_a_drag_handle_and_notifies_cancellation_once() {
    let (bridge, mut tree) = scene(WINDOW);
    let id = panel(&tree);
    let rects = rectangles(&tree);
    let close = tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text=="×"))
        .unwrap()
        .id;
    let area = rects[&close];
    let layout = tree.node(id).unwrap().layout;
    let mut input = PopupInput::default();
    input.handle_event(
        &mouse(MouseEventKind::Down(MouseButton::Left), area.x, area.y),
        &mut tree,
        &rects,
    );
    input.handle_event(
        &mouse(MouseEventKind::Drag(MouseButton::Left), 0, 0),
        &mut tree,
        &rects,
    );
    assert!(
        input
            .handle_event(
                &mouse(MouseEventKind::Up(MouseButton::Left), 0, 0),
                &mut tree,
                &rects
            )
            .action
            .is_none()
    );
    assert_eq!(tree.node(id).unwrap().layout, layout);
    input.handle_event(
        &mouse(MouseEventKind::Down(MouseButton::Left), area.x, area.y),
        &mut tree,
        &rects,
    );
    let event = input
        .handle_event(
            &mouse(MouseEventKind::Up(MouseButton::Left), area.x, area.y),
            &mut tree,
            &rects,
        )
        .action
        .unwrap();
    bridge.handle_ui_event(&event).unwrap();
    bridge.handle_ui_event(&event).unwrap();
    apply(&bridge, &mut tree);
    assert!(tree.top_popup().is_none());
    bridge
        .execute_script("assert(cancellations == 1)", "assert.lua")
        .unwrap();
}

#[test]
fn optional_cross_does_not_disable_escape_and_message_box_cross_returns_cancel() {
    let (bridge, mut tree) = scene(&WINDOW.replace("width=20", "width=20,closable=false"));
    assert!(
        !tree
            .nodes()
            .any(|node| matches!(&node.content, UiContent::Text {text,..} if text=="×"))
    );
    let rects = rectangles(&tree);
    let result = PopupInput::default().handle_event(
        &Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        &mut tree,
        &rects,
    );
    bridge.handle_ui_event(&result.action.unwrap()).unwrap();
    assert!(result.closed);
    bridge
        .execute_script("assert(cancellations == 1)", "assert.lua")
        .unwrap();

    let (bridge, mut tree) = scene(
        r#"
        results = {}
        editor.message_box({title='Save',text='Save changes?',buttons={
            {id='save',text='Save'}, {id='cancel',text='Cancel'}
        }},function(result) results[#results+1] = result end)
    "#,
    );
    let rects = rectangles(&tree);
    let mut input = PopupInput::default();
    // Initial focus stays on Save; BackTab moves it to the title-bar close button.
    input.handle_event(
        &Event::Key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT)),
        &mut tree,
        &rects,
    );
    let action = input
        .handle_event(
            &Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            &mut tree,
            &rects,
        )
        .action
        .unwrap();
    bridge.handle_ui_event(&action).unwrap();
    apply(&bridge, &mut tree);
    assert!(tree.top_popup().is_none());
    bridge
        .execute_script(
            "assert(#results == 1 and results[1] == 'cancel')",
            "assert.lua",
        )
        .unwrap();
}

#[test]
fn cancellation_handler_error_still_closes_the_window() {
    let (bridge, mut tree) = scene(
        r#"
        editor.window({title='Error'},function() end,function()
            editor.create_text('must be rolled back')
            error('cancel failed')
        end)
    "#,
    );
    let rects = rectangles(&tree);
    let action = PopupInput::default()
        .handle_event(
            &Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            &mut tree,
            &rects,
        )
        .action
        .unwrap();
    bridge.handle_ui_event(&action).unwrap();
    apply(&bridge, &mut tree);
    assert_eq!(tree.nodes().count(), 0);
}

#[test]
fn keyboard_focus_does_not_dim_close_when_the_pointer_hovers_the_cross() {
    use crate::{contracts::UiParent, tui::c_ui_renderer::UiRenderer};
    use ratatui::{
        Terminal,
        backend::TestBackend,
        style::{Color, Modifier},
    };
    let (_bridge, mut tree) = scene(
        r#"
        editor.message_box({title='About',text='Description',cancel='close',buttons={
            {id='close',text='Close'}
        }},function() end)
    "#,
    );
    let rects = rectangles(&tree);
    let close_text = tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text=="Close"))
        .unwrap()
        .id;
    let cross_text = tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text=="×"))
        .unwrap()
        .id;
    let Some(UiParent::Node(close)) = tree.parent(close_text) else {
        panic!()
    };
    let Some(UiParent::Node(cross)) = tree.parent(cross_text) else {
        panic!()
    };
    let close_area = rects[&close_text];
    let cross_area = rects[&cross_text];
    let mut input = PopupInput::default();
    input.refresh(&mut tree, &rects);
    assert_eq!(input.state().focused_button, Some(close));
    assert_eq!(input.state().hovered_button, None);
    let mut terminal = Terminal::new(TestBackend::new(40, 16)).unwrap();
    terminal
        .draw(|frame| {
            UiRenderer::new().render_with_interaction(frame, &tree, &rects, input.state())
        })
        .unwrap();
    let cell = &terminal.backend().buffer()[(close_area.x, close_area.y)];
    assert_eq!(cell.bg, Color::Rgb(65, 88, 120));
    assert!(cell.modifier.contains(Modifier::BOLD));
    assert!(!cell.modifier.contains(Modifier::UNDERLINED));

    input.handle_event(
        &mouse(MouseEventKind::Moved, cross_area.x, cross_area.y),
        &mut tree,
        &rects,
    );
    input.refresh(&mut tree, &rects);
    assert_eq!(input.state().focused_button, Some(close));
    assert_eq!(input.state().hovered_button, Some(cross));
    terminal
        .draw(|frame| {
            UiRenderer::new().render_with_interaction(frame, &tree, &rects, input.state())
        })
        .unwrap();
    assert_eq!(
        terminal.backend().buffer()[(close_area.x, close_area.y)].bg,
        Color::Rgb(65, 88, 120)
    );
    assert_eq!(
        terminal.backend().buffer()[(cross_area.x, cross_area.y)].bg,
        Color::Rgb(84, 40, 48)
    );

    input.handle_event(
        &Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
        &mut tree,
        &rects,
    );
    assert_eq!(input.state().focused_button, Some(cross));
    assert_eq!(input.state().hovered_button, None);
    terminal
        .draw(|frame| {
            UiRenderer::new().render_with_interaction(frame, &tree, &rects, input.state())
        })
        .unwrap();
    let cell = &terminal.backend().buffer()[(cross_area.x, cross_area.y)];
    assert_eq!(cell.bg, Color::Rgb(105, 50, 60));
    assert!(cell.modifier.contains(Modifier::BOLD));
    assert!(!cell.modifier.contains(Modifier::UNDERLINED));
    assert!(
        !terminal.backend().buffer()[(close_area.x, close_area.y)]
            .modifier
            .contains(Modifier::BOLD)
    );
}
