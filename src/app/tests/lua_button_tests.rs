use crate::plugins_system::lua_bridge::tests::support::bridge_from_script;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, layout::Rect, style::Color};
use std::time::Instant;

use crate::app::App;
use crate::contracts::{UiCommand, UiContent, UiEvent, UiNodeId, UiParent};
use crate::tui::{
    c_ui_input::UiInput, c_ui_renderer::UiRenderer, layout::c_ui_layout_engine::UiLayoutEngine,
    ui_tree::c_ui_tree::UiTree,
};

fn mouse(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn demo_button_has_child_text_and_clicks_on_both_caption_and_background_reach_lua() {
    let mut app = App::with_source(include_str!("demo_fixture.lua")).unwrap();
    let geometry = UiLayoutEngine::new().compute(&app.ui_tree, Rect::new(0, 0, 60, 12));
    let button = geometry[&UiNodeId(5)];
    assert_eq!((button.width, button.height), (26, 3));
    assert_eq!(geometry[&UiNodeId(6)], button);
    assert_eq!(
        app.ui_tree.parent(UiNodeId(6)),
        Some(UiParent::Node(UiNodeId(5)))
    );
    let mut input = UiInput::new();
    for (index, (x, y)) in [(button.x + 8, button.y + 1), (button.x, button.y)]
        .into_iter()
        .enumerate()
    {
        assert!(
            input
                .handle_mouse(
                    mouse(MouseEventKind::Down(MouseButton::Left), x, y),
                    &app.ui_tree,
                    &geometry
                )
                .is_none()
        );
        let event = input
            .handle_mouse(
                mouse(MouseEventKind::Up(MouseButton::Left), x, y),
                &app.ui_tree,
                &geometry,
            )
            .unwrap();
        assert_eq!(
            event,
            UiEvent::ActionInvoked {
                id: UiNodeId(5),
                action: "click".to_owned()
            }
        );
        app.plugins_system.handle_ui_event(&event);
        app.execute_queued_commands(&geometry);
        app.update_lua_ui(Instant::now());
        assert_eq!(
            app.ui_tree.node(UiNodeId(4)).unwrap().content,
            UiContent::Text {
                text: format!("Нажатий: {}", index + 1),
                wrap: false,
            }
        );
    }
}

#[test]
fn demo_lays_out_columns_side_by_side_and_nested_button_resets_the_counter() {
    let mut app = App::with_source(include_str!("demo_fixture.lua")).unwrap();
    let rectangles = UiLayoutEngine::new().compute(&app.ui_tree, Rect::new(0, 0, 60, 12));
    assert_eq!(rectangles[&UiNodeId(10)], Rect::new(0, 9, 18, 2));
    assert_eq!(rectangles[&UiNodeId(13)], Rect::new(20, 9, 18, 2));
    assert_eq!(rectangles[&UiNodeId(16)], Rect::new(40, 9, 14, 2));
    assert_eq!(
        app.ui_tree.parent(UiNodeId(16)),
        Some(UiParent::Node(UiNodeId(9)))
    );
    let mut input = UiInput::new();
    for (id, expected) in [(5, "Нажатий: 1"), (16, "Нажатий: 0")] {
        let area = rectangles[&UiNodeId(id)];
        input.handle_mouse(
            mouse(MouseEventKind::Down(MouseButton::Left), area.x, area.y),
            &app.ui_tree,
            &rectangles,
        );
        let event = input
            .handle_mouse(
                mouse(MouseEventKind::Up(MouseButton::Left), area.x, area.y),
                &app.ui_tree,
                &rectangles,
            )
            .unwrap();
        app.plugins_system.handle_ui_event(&event);
        app.execute_queued_commands(&rectangles);
        app.update_lua_ui(Instant::now());
        assert_eq!(
            app.ui_tree.node(UiNodeId(4)).unwrap().content,
            UiContent::Text {
                text: expected.to_owned(),
                wrap: false
            }
        );
    }
}

#[test]
fn centered_caption_uses_child_color_and_inherits_button_interaction_once() {
    let app = App::with_source(include_str!("demo_fixture.lua")).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
    let geometry = UiLayoutEngine::new().compute(&app.ui_tree, Rect::new(0, 0, 60, 12));
    let button = geometry[&UiNodeId(5)];
    let mut input = UiInput::new();
    for (kind, foreground, background) in [
        (
            MouseEventKind::Moved,
            Color::Rgb(204, 192, 144),
            Color::Rgb(24, 80, 144),
        ),
        (
            MouseEventKind::Down(MouseButton::Left),
            Color::Rgb(127, 120, 90),
            Color::Rgb(15, 50, 90),
        ),
    ] {
        input.handle_mouse(
            mouse(kind, button.x + 8, button.y + 1),
            &app.ui_tree,
            &geometry,
        );
        terminal
            .draw(|frame| {
                UiRenderer::new().render_with_interaction(
                    frame,
                    &app.ui_tree,
                    &geometry,
                    input.state(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let caption = &buffer[(button.x + 8, button.y + 1)];
        assert_eq!(caption.symbol(), "Н");
        assert_eq!(caption.fg, foreground);
        assert_eq!(caption.bg, background);
        assert_eq!(buffer[(button.x, button.y)].bg, background);
    }
    assert_eq!(
        app.ui_tree.node(UiNodeId(6)).unwrap().style.foreground,
        Some(crate::contracts::UiColor::Rgb(255, 240, 180))
    );
}

#[test]
fn text_alignment_supports_all_axes_and_unicode_width() {
    for (align, vertical, x, y) in [
        ("left", "top", 0, 0),
        ("center", "center", 2, 1),
        ("right", "bottom", 4, 2),
    ] {
        let source = format!(
            "editor.create_text('界', {{region='center', width=6, height=3, style={{align='{align}', vertical_align='{vertical}'}}}})"
        );
        let bridge = bridge_from_script(&source, "align.lua", UiNodeId(1)).unwrap();
        let mut tree = UiTree::new();
        for command in bridge.take_commands() {
            tree.apply(command).unwrap();
        }
        let mut terminal = Terminal::new(TestBackend::new(6, 3)).unwrap();
        terminal
            .draw(|frame| {
                let rectangles = UiLayoutEngine::new().compute(&tree, frame.area());
                UiRenderer::new().render(frame, &tree, &rectangles);
            })
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(x, y)].symbol(), "界");
    }
}

#[test]
fn button_callback_can_create_buttons_and_errors_do_not_keep_orphan_callbacks() {
    let bridge = bridge_from_script(
        r#"
        editor.create_button({}, function()
            editor.create_button({}, function() editor.set_text(1, 'orphan') end)
            error('failed click')
        end)
        editor.create_button({}, function() editor.set_text(1, 'ok') end)
    "#,
        "click.lua",
        UiNodeId(1),
    )
    .unwrap();
    bridge.take_commands();
    let click = |id| UiEvent::ActionInvoked {
        id: UiNodeId(id),
        action: "click".to_owned(),
    };
    assert!(
        bridge
            .handle_ui_event(&click(1))
            .unwrap_err()
            .to_string()
            .contains("failed click")
    );
    assert!(bridge.take_commands().is_empty());
    bridge.handle_ui_event(&click(3)).unwrap();
    assert!(bridge.take_commands().is_empty());
    bridge.handle_ui_event(&click(2)).unwrap();
    assert_eq!(bridge.take_commands().len(), 1);
}

#[test]
fn removing_button_removes_caption_and_stale_geometry_does_not_capture_mouse() {
    let mut app = App::with_source(include_str!("demo_fixture.lua")).unwrap();
    let geometry = UiLayoutEngine::new().compute(&app.ui_tree, Rect::new(0, 0, 60, 12));
    let button = geometry[&UiNodeId(5)];
    let mut input = UiInput::new();
    input.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), button.x, button.y),
        &app.ui_tree,
        &geometry,
    );
    app.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(5) })
        .unwrap();
    assert!(app.ui_tree.node(UiNodeId(6)).is_none());
    assert!(
        input
            .handle_mouse(
                mouse(MouseEventKind::Up(MouseButton::Left), button.x, button.y),
                &app.ui_tree,
                &geometry
            )
            .is_none()
    );
}
