use std::collections::HashMap;

use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::style::Color;

use crate::contracts::{
    UiColor, UiCommand, UiContent, UiEvent, UiLayout, UiNode, UiNodeId, UiParent, UiRegion, UiStyle,
};
use crate::tui::c_ui_input::UiInput;
use crate::tui::c_ui_interaction_state::UiInteractionState;
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::ui_tree::c_ui_tree::UiTree;

fn fixture() -> (UiTree, HashMap<UiNodeId, Rect>) {
    let mut tree = UiTree::new();
    for (id, parent, content, style) in [
        (
            1,
            UiParent::Region(UiRegion::Center),
            UiContent::Row,
            UiStyle {
                foreground: Some(UiColor::Rgb(21, 11, 3)),
                background: Some(UiColor::Rgb(220, 170, 40)),
                bold: false,
                ..UiStyle::default()
            },
        ),
        (
            2,
            UiParent::Node(UiNodeId(1)),
            UiContent::Button {
                action: "confirm".to_owned(),
            },
            UiStyle::default(),
        ),
        (
            3,
            UiParent::Node(UiNodeId(1)),
            UiContent::Button {
                action: "close".to_owned(),
            },
            UiStyle::default(),
        ),
    ] {
        tree.apply(UiCommand::Create {
            parent,
            node: UiNode {
                z_index: 0,
                id: UiNodeId(id),
                layout: UiLayout::default(),
                style,
                visible: true,
                content,
            },
        })
        .unwrap();
    }
    for (id, parent, caption) in [(100, 2, "[OK]"), (101, 3, "[X]")] {
        tree.apply(UiCommand::Create {
            parent: UiParent::Node(UiNodeId(parent)),
            node: UiNode {
                z_index: 0,
                id: UiNodeId(id),
                layout: UiLayout::default(),
                style: UiStyle::default(),
                visible: true,
                content: UiContent::Text {
                    text: caption.to_owned(),
                    wrap: false,
                },
            },
        })
        .unwrap();
    }
    (
        tree,
        HashMap::from([
            (UiNodeId(1), Rect::new(0, 0, 12, 1)),
            (UiNodeId(2), Rect::new(1, 0, 4, 1)),
            (UiNodeId(3), Rect::new(7, 0, 3, 1)),
            (UiNodeId(100), Rect::new(1, 0, 4, 1)),
            (UiNodeId(101), Rect::new(7, 0, 3, 1)),
        ]),
    )
}

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }
}

fn state(hovered: Option<u64>, pressed: Option<u64>) -> UiInteractionState {
    UiInteractionState {
        hovered_button: hovered.map(UiNodeId),
        focused_button: None,
        focused_input: None,
        pressed_button: pressed.map(UiNodeId),
    }
}

#[test]
fn hover_press_drag_return_and_release_have_distinct_visual_states() {
    let (tree, rectangles) = fixture();
    let mut input = UiInput::new();
    assert_eq!(input.state(), state(None, None));
    for (kind, x, expected) in [
        (MouseEventKind::Moved, 1, state(Some(2), None)),
        (
            MouseEventKind::Down(MouseButton::Left),
            1,
            state(Some(2), Some(2)),
        ),
        (
            MouseEventKind::Drag(MouseButton::Left),
            6,
            state(None, None),
        ),
        (
            MouseEventKind::Drag(MouseButton::Left),
            2,
            state(Some(2), Some(2)),
        ),
    ] {
        assert_eq!(
            input.handle_mouse(mouse(kind, x, 0), &tree, &rectangles),
            None
        );
        assert_eq!(input.state(), expected);
    }
    let release = mouse(MouseEventKind::Up(MouseButton::Left), 2, 0);
    assert_eq!(
        input.handle_mouse(release, &tree, &rectangles),
        Some(UiEvent::ActionInvoked {
            id: UiNodeId(2),
            action: "confirm".to_owned(),
        })
    );
    assert_eq!(input.state(), state(Some(2), None));
    assert_eq!(input.handle_mouse(release, &tree, &rectangles), None);
}

#[test]
fn moving_within_same_button_does_not_request_a_new_visual_state() {
    let (tree, rectangles) = fixture();
    let mut input = UiInput::new();
    input.handle_mouse(mouse(MouseEventKind::Moved, 1, 0), &tree, &rectangles);
    let hovered = input.state();
    input.handle_mouse(mouse(MouseEventKind::Moved, 3, 0), &tree, &rectangles);
    assert_eq!(input.state(), hovered);
    assert!(!input.refresh(&tree, &rectangles));
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), 3, 0),
        &tree,
        &rectangles,
    );
    let pressed = input.state();
    assert_ne!(pressed, hovered);
    input.handle_mouse(
        mouse(MouseEventKind::Drag(MouseButton::Left), 4, 0),
        &tree,
        &rectangles,
    );
    assert_eq!(input.state(), pressed);
    assert!(!input.refresh(&tree, &rectangles));
}

#[test]
fn releasing_over_another_button_cancels_action_and_keeps_its_hover() {
    let (tree, rectangles) = fixture();
    let mut input = UiInput::new();
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), 1, 0),
        &tree,
        &rectangles,
    );
    input.handle_mouse(
        mouse(MouseEventKind::Drag(MouseButton::Left), 7, 0),
        &tree,
        &rectangles,
    );
    assert_eq!(input.state(), state(Some(3), None));
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), 7, 0),
            &tree,
            &rectangles
        ),
        None
    );
    assert_eq!(input.state(), state(Some(3), None));
}

#[test]
fn focus_reset_discards_hover_and_capture_until_next_mouse_event() {
    let (tree, rectangles) = fixture();
    let mut input = UiInput::new();
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), 1, 0),
        &tree,
        &rectangles,
    );
    input.reset();
    assert_eq!(input.state(), state(None, None));
    assert!(!input.refresh(&tree, &rectangles));
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), 1, 0),
            &tree,
            &rectangles
        ),
        None
    );
    assert_eq!(input.state(), state(Some(2), None));
}

#[test]
fn resize_cancel_and_geometry_refresh_do_not_keep_a_pressed_button() {
    let (tree, mut rectangles) = fixture();
    let mut input = UiInput::new();
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), 1, 0),
        &tree,
        &rectangles,
    );
    input.cancel_press();
    rectangles.insert(UiNodeId(1), Rect::new(0, 0, 12, 3));
    rectangles.insert(UiNodeId(2), Rect::new(1, 2, 4, 1));
    assert!(input.refresh(&tree, &rectangles));
    assert_eq!(input.state(), state(None, None));
    assert_eq!(
        input.handle_mouse(
            mouse(MouseEventKind::Up(MouseButton::Left), 1, 2),
            &tree,
            &rectangles
        ),
        None
    );
    assert_eq!(input.state(), state(Some(2), None));
}

#[test]
fn stationary_pointer_updates_hover_after_layout_changes() {
    let (tree, mut rectangles) = fixture();
    let mut input = UiInput::new();
    input.handle_mouse(mouse(MouseEventKind::Moved, 1, 0), &tree, &rectangles);
    rectangles.insert(UiNodeId(2), Rect::new(4, 0, 2, 1));
    rectangles.insert(UiNodeId(3), Rect::new(1, 0, 3, 1));
    assert!(input.refresh(&tree, &rectangles));
    assert_eq!(input.state(), state(Some(3), None));
}

#[test]
fn hiding_or_removing_button_or_parent_cancels_capture_even_with_stale_rectangles() {
    for command in [
        UiCommand::SetVisible {
            id: UiNodeId(2),
            visible: false,
        },
        UiCommand::SetVisible {
            id: UiNodeId(1),
            visible: false,
        },
        UiCommand::Remove { id: UiNodeId(2) },
        UiCommand::SetContent {
            id: UiNodeId(2),
            content: UiContent::Text {
                text: "text".to_owned(),
                wrap: false,
            },
        },
    ] {
        let (mut tree, rectangles) = fixture();
        let mut input = UiInput::new();
        input.handle_mouse(
            mouse(MouseEventKind::Down(MouseButton::Left), 1, 0),
            &tree,
            &rectangles,
        );
        if matches!(command, UiCommand::SetContent { .. }) {
            tree.apply(UiCommand::Remove { id: UiNodeId(100) }).unwrap();
        }
        tree.apply(command).unwrap();
        assert!(input.refresh(&tree, &rectangles));
        assert_eq!(input.state(), state(None, None));
        // Showing it again must not resurrect the captured press.
        if tree.node(UiNodeId(2)).is_some() {
            for id in [UiNodeId(1), UiNodeId(2)] {
                tree.apply(UiCommand::SetVisible { id, visible: true })
                    .unwrap();
            }
        }
        assert_eq!(
            input.handle_mouse(
                mouse(MouseEventKind::Up(MouseButton::Left), 1, 0),
                &tree,
                &rectangles
            ),
            None
        );
    }
}

#[test]
fn render_dims_inherited_rgb_colors_without_accumulation_or_tree_changes() {
    let (tree, rectangles) = fixture();
    let original = tree.node(UiNodeId(1)).unwrap().clone();
    let mut terminal = Terminal::new(TestBackend::new(12, 1)).unwrap();
    for (interaction, foreground, background) in [
        (
            state(None, None),
            Color::Rgb(21, 11, 3),
            Color::Rgb(220, 170, 40),
        ),
        (
            state(Some(2), None),
            Color::Rgb(16, 8, 2),
            Color::Rgb(176, 136, 32),
        ),
        (
            state(Some(2), None),
            Color::Rgb(16, 8, 2),
            Color::Rgb(176, 136, 32),
        ),
        (
            state(Some(2), Some(2)),
            Color::Rgb(10, 5, 1),
            Color::Rgb(110, 85, 20),
        ),
        (
            state(Some(2), None),
            Color::Rgb(16, 8, 2),
            Color::Rgb(176, 136, 32),
        ),
        (
            state(None, None),
            Color::Rgb(21, 11, 3),
            Color::Rgb(220, 170, 40),
        ),
    ] {
        terminal
            .draw(|frame| {
                UiRenderer::new().render_with_interaction(frame, &tree, &rectangles, interaction)
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        for x in 1..5 {
            assert_eq!(buffer[(x, 0)].fg, foreground);
            assert_eq!(buffer[(x, 0)].bg, background);
        }
        assert_eq!(buffer[(1, 0)].symbol(), "[");
        assert_eq!(buffer[(2, 0)].symbol(), "O");
        assert_eq!(buffer[(7, 0)].bg, Color::Rgb(220, 170, 40));
        assert_eq!(buffer[(0, 0)].bg, Color::Rgb(220, 170, 40));
        assert_eq!(tree.node(UiNodeId(1)), Some(&original));
        assert_eq!(tree.node(UiNodeId(2)).unwrap().style, UiStyle::default());
    }
}

#[test]
fn indexed_and_default_colors_are_not_converted_or_dimmed() {
    for (foreground, background, expected_fg, expected_bg) in [
        (
            UiColor::Indexed(7),
            UiColor::Default,
            Color::Indexed(7),
            Color::Reset,
        ),
        (
            UiColor::Default,
            UiColor::Indexed(3),
            Color::Reset,
            Color::Indexed(3),
        ),
    ] {
        let (mut tree, rectangles) = fixture();
        tree.apply(UiCommand::SetStyle {
            id: UiNodeId(2),
            style: UiStyle {
                foreground: Some(foreground),
                background: Some(background),
                bold: true,
                ..UiStyle::default()
            },
        })
        .unwrap();
        let mut terminal = Terminal::new(TestBackend::new(12, 1)).unwrap();
        for interaction in [state(Some(2), None), state(Some(2), Some(2))] {
            terminal
                .draw(|frame| {
                    UiRenderer::new().render_with_interaction(
                        frame,
                        &tree,
                        &rectangles,
                        interaction,
                    )
                })
                .unwrap();
            assert_eq!(terminal.backend().buffer()[(2, 0)].fg, expected_fg);
            assert_eq!(terminal.backend().buffer()[(2, 0)].bg, expected_bg);
        }
    }
}
