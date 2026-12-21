use crate::plugins_system::lua_bridge::tests::support::{bridge_from_script, next_deadline};
use std::time::{Duration, Instant};

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use crate::app::App;
use crate::contracts::{UiCommand, UiContent, UiNodeId};
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;

fn updated_texts(commands: Vec<UiCommand>) -> Vec<String> {
    commands
        .into_iter()
        .map(|command| {
            let UiCommand::SetContent {
                content: UiContent::Text { text, .. },
                ..
            } = command
            else {
                panic!("expected a text update");
            };
            text
        })
        .collect()
}

#[test]
fn timer_keeps_its_captured_node_and_fires_once_at_the_deadline() {
    let mut bridge = bridge_from_script(
        r#"
            local label = editor.create_text("Загрузка...")
            editor.after(1000, function() editor.set_text(label, "Готово") end)
        "#,
        "timer.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert_eq!(bridge.take_commands().len(), 1);
    let deadline = next_deadline(&bridge);
    bridge.tick(deadline - Duration::from_nanos(1)).unwrap();
    assert!(bridge.take_commands().is_empty());
    bridge.tick(deadline).unwrap();
    assert_eq!(
        bridge.take_commands(),
        vec![UiCommand::SetContent {
            id: UiNodeId(1),
            content: UiContent::Text {
                text: "Готово".to_owned(),
                wrap: false
            },
        }]
    );
    bridge
        .tick(Instant::now() + Duration::from_secs(2))
        .unwrap();
    assert!(bridge.take_commands().is_empty());
}

#[test]
fn callback_can_schedule_the_next_update_without_borrow_conflicts() {
    let mut bridge = bridge_from_script(
        r#"
            local count = 0
            local function update()
                count = count + 1
                editor.set_text(1, tostring(count))
                editor.after(1000, update)
            end
            editor.after(1000, update)
        "#,
        "clock.lua",
        UiNodeId(1),
    )
    .unwrap();
    for second in 1..=3 {
        let deadline = next_deadline(&bridge);
        bridge.tick(deadline).unwrap();
        assert_eq!(
            updated_texts(bridge.take_commands()),
            vec![second.to_string()]
        );
        bridge
            .tick(next_deadline(&bridge) - Duration::from_nanos(1))
            .unwrap();
        assert!(bridge.take_commands().is_empty());
    }
}

#[test]
fn overdue_timers_run_by_deadline_and_preserve_order_for_equal_deadlines() {
    let mut bridge = bridge_from_script(
        r#"
            editor.after(300, function() editor.set_text(1, "last") end)
            editor.after(100, function() editor.set_text(1, "first") end)
            editor.after(100, function() editor.set_text(1, "second") end)
        "#,
        "order.lua",
        UiNodeId(1),
    )
    .unwrap();
    bridge
        .tick(Instant::now() + Duration::from_secs(1))
        .unwrap();
    assert_eq!(
        updated_texts(bridge.take_commands()),
        vec!["first", "second", "last"]
    );
}

#[test]
fn zero_delay_scheduled_in_a_callback_waits_until_the_next_tick() {
    let mut bridge = bridge_from_script(
        r#"
            local function update()
                editor.set_text(1, "tick")
                editor.after(0, update)
            end
            editor.after(0, update)
        "#,
        "zero.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert!(bridge.take_commands().is_empty());
    for _ in 0..3 {
        bridge.tick(next_deadline(&bridge)).unwrap();
        assert_eq!(updated_texts(bridge.take_commands()), vec!["tick"]);
    }
}

#[test]
fn callbacks_can_create_new_nodes_using_the_original_id_counter() {
    let mut bridge = bridge_from_script(
        r#"
            local first = editor.create_text("first")
            editor.after(1000, function()
                local second = editor.create_text("second")
                assert(second == first + 1)
            end)
        "#,
        "create_later.lua",
        UiNodeId(10),
    )
    .unwrap();
    bridge.take_commands();
    bridge.tick(next_deadline(&bridge)).unwrap();
    assert!(
        matches!(&bridge.take_commands()[..], [UiCommand::Create { node, .. }] if node.id == UiNodeId(11))
    );
}

#[test]
fn callback_errors_are_reported_with_the_script_name() {
    let mut bridge = bridge_from_script(
        "editor.after(1000, function() error('timer failed') end)",
        "broken_timer.lua",
        UiNodeId(1),
    )
    .unwrap();
    let error = bridge.tick(next_deadline(&bridge)).unwrap_err().to_string();
    assert!(error.contains("broken_timer.lua"));
    assert!(error.contains("timer failed"));
    bridge
        .tick(Instant::now() + Duration::from_secs(2))
        .unwrap();
}

#[test]
fn invalid_timer_arguments_are_rejected() {
    for source in [
        "editor.after(-1, function() end)",
        "editor.after(1000, 'not a function')",
        "editor.after({}, function() end)",
        "editor.after(1000)",
    ] {
        assert!(bridge_from_script(source, "invalid.lua", UiNodeId(1)).is_err());
    }
}

#[test]
fn app_applies_clock_updates_and_renders_them_without_input_events() {
    let mut app = App::with_source(include_str!("demo_fixture.lua")).unwrap();
    let now = Instant::now();
    let now = now
        + app
            .plugins_system
            .poll_timeout(now, Duration::from_secs(10));
    assert!(app.update_lua_ui(now));
    assert!(!app.update_lua_ui(Instant::now()));

    let UiContent::Text { text, .. } = &app.ui_tree.node(UiNodeId(3)).unwrap().content else {
        panic!("expected the clock text");
    };
    let time = text.strip_prefix("Время: ").unwrap();
    assert_eq!(time.len(), 8);
    assert_eq!(&time[2..3], ":");
    assert_eq!(&time[5..6], ":");
    assert!(time.chars().all(|ch| ch.is_ascii_digit() || ch == ':'));

    let mut terminal = Terminal::new(TestBackend::new(60, 8)).unwrap();
    terminal
        .draw(|frame| {
            let rectangles = UiLayoutEngine::new().compute(&app.ui_tree, frame.area());
            UiRenderer::new().render(frame, &app.ui_tree, &rectangles);
        })
        .unwrap();
    let rendered: String = (0..60)
        .map(|column| terminal.backend().buffer()[(column, 2)].symbol())
        .collect();
    assert_eq!(rendered.trim_end(), text);
    let now = Instant::now();
    let next = now
        + app
            .plugins_system
            .poll_timeout(now, Duration::from_secs(10));
    assert!(app.update_lua_ui(next));
}
