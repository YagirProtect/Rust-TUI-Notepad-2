use std::sync::mpsc;

use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;

use super::initial_ui::create_initial_ui;
use super::ui_events::process_ui_events;
use crate::contracts::{UiCommand, UiContent, UiEvent, UiNodeId};
use crate::tui::c_ui_input::UiInput;
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn button_release_queues_action_then_dispatch_changes_the_next_frame() {
    let mut tree = create_initial_ui().unwrap();
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 60, 18));
    let button = rectangles[&UiNodeId(3)];
    let original = tree.node(UiNodeId(4)).unwrap().clone();
    let mut input = UiInput::new();
    let (sender, receiver) = mpsc::channel();

    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Down(MouseButton::Left), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
    let event = input
        .handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &rectangles,
        )
        .unwrap();
    assert_eq!(
        event,
        UiEvent::ActionInvoked {
            id: UiNodeId(3),
            action: "settings.open".to_owned()
        }
    );
    sender.send(event).unwrap();
    assert_eq!(tree.node(UiNodeId(4)), Some(&original));

    assert!(process_ui_events(&mut tree, &receiver).unwrap());
    assert!(!process_ui_events(&mut tree, &receiver).unwrap());
    let mut terminal = Terminal::new(TestBackend::new(60, 18)).unwrap();
    terminal
        .draw(|frame| {
            let updated = UiLayoutEngine::new().compute(&tree, frame.area());
            UiRenderer::new().render(frame, &tree, &updated);
        })
        .unwrap();
    assert_eq!(terminal.backend().buffer()[(20, 2)].symbol(), "К");
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
}

#[test]
fn release_outside_or_without_a_press_does_not_activate_button() {
    let tree = create_initial_ui().unwrap();
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 60, 18));
    let button = rectangles[&UiNodeId(3)];
    let mut input = UiInput::new();
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), button.x, button.y),
        &tree,
        &rectangles,
    );
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), 0, 0),
            &tree,
            &rectangles
        ),
        None
    );
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Down(MouseButton::Right), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Right), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
}

#[test]
fn resize_cancels_press_and_next_click_uses_new_layout() {
    let tree = create_initial_ui().unwrap();
    let engine = UiLayoutEngine::new();
    let old = engine.compute(&tree, Rect::new(0, 0, 60, 18));
    let button = old[&UiNodeId(3)];
    let mut input = UiInput::new();
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), button.x, button.y),
        &tree,
        &old,
    );
    input.cancel_press();

    let updated = engine.compute(&tree, Rect::new(0, 0, 80, 24));
    let button = updated[&UiNodeId(3)];
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &updated
        ),
        None
    );
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), button.x, button.y),
        &tree,
        &updated,
    );
    assert!(matches!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &updated
        ),
        Some(UiEvent::ActionInvoked { .. })
    ));
}

#[test]
fn hiding_button_between_press_and_release_cancels_action() {
    let mut tree = create_initial_ui().unwrap();
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 60, 18));
    let button = rectangles[&UiNodeId(3)];
    let mut input = UiInput::new();
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), button.x, button.y),
        &tree,
        &rectangles,
    );
    tree.apply(UiCommand::SetVisible {
        id: UiNodeId(3),
        visible: false,
    })
    .unwrap();
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
            &tree,
            &rectangles
        ),
        None
    );
}

#[test]
fn unknown_actions_do_not_change_tree_and_rejections_are_displayed() {
    let mut tree = create_initial_ui().unwrap();
    let original = tree.node(UiNodeId(4)).unwrap().clone();
    let (sender, receiver) = mpsc::channel();
    sender
        .send(UiEvent::ActionInvoked {
            id: UiNodeId(3),
            action: "unknown".to_owned(),
        })
        .unwrap();
    assert!(!process_ui_events(&mut tree, &receiver).unwrap());
    assert_eq!(tree.node(UiNodeId(4)), Some(&original));
    sender
        .send(UiEvent::CommandRejected {
            id: UiNodeId(99),
            reason: "Элемент не найден".to_owned(),
        })
        .unwrap();
    assert!(process_ui_events(&mut tree, &receiver).unwrap());
    assert!(
        matches!(&tree.node(UiNodeId(4)).unwrap().content, UiContent::Text { text, .. } if text.contains("Элемент не найден"))
    );
}
