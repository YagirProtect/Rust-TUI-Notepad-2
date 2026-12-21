use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent};
use crate::plugins_system::lua_bridge::tests::support::bridge_from_script;
use crate::tui::{
    c_ui_input::UiInput, c_ui_renderer::UiRenderer, layout::c_ui_layout_engine::UiLayoutEngine,
    popups::PopupInput, ui_tree::c_ui_tree::UiTree,
};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    layout::{Position, Rect},
};

const MESSAGE: &str = r#"
    results = {}
    box = editor.message_box({
        title = 'Changes', text = 'Save changes?', width = 24,
        buttons = {
            {id = 'save', text = 'Save'},
            {id = 'discard', text = 'Discard'},
            {id = 'cancel', text = 'Cancel'},
        },
    }, function(action) results[#results + 1] = action end)
"#;

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn apply(tree: &mut UiTree, commands: Vec<UiCommand>) {
    for command in commands {
        tree.apply(command).unwrap();
    }
}

fn panel(tree: &UiTree, id: UiNodeId) -> UiNodeId {
    match tree.node(id).unwrap().content {
        UiContent::Dialog { panel, .. } => panel,
        _ => panic!("Expected Dialog"),
    }
}

#[test]
fn dialog_is_centered_and_above_even_a_later_popup_with_maximum_z_index() {
    let bridge = bridge_from_script(
        &format!(
            r#"
        {MESSAGE}
        editor.popup({{position={{x=3,y=2}},width=24,z_index=2147483647}},function()
            editor.create_text('underlying popup')
        end)
    "#
        ),
        "dialog.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let root = tree.top_popup().unwrap();
    let panel = panel(&tree, root);
    let engine = UiLayoutEngine::new();
    let rects = engine.compute(&tree, Rect::new(0, 0, 30, 10));
    assert_eq!(rects[&root], Rect::new(0, 0, 30, 10));
    assert_eq!(rects[&panel], Rect::new(3, 2, 24, 6));
    let hit = UiInput::node_at(Position::new(3, 2), &tree, &rects).unwrap();
    assert!(tree.is_descendant(hit, root));
    assert_eq!(
        UiInput::node_at(Position::new(0, 0), &tree, &rects),
        Some(root)
    );
    let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
    terminal
        .draw(|frame| UiRenderer::new().render(frame, &tree, &rects))
        .unwrap();
    let line: String = (3..27)
        .map(|x| terminal.backend().buffer()[(x, 2)].symbol())
        .collect();
    assert!(line.contains("Changes"));
    assert!(!line.contains("underlying"));
    let resized = engine.compute(&tree, Rect::new(5, 7, 40, 12));
    assert_eq!(resized[&panel], Rect::new(13, 10, 24, 6));
}

#[test]
fn outside_click_focus_loss_typing_and_paste_preserve_the_dialog() {
    let bridge = bridge_from_script(MESSAGE, "dialog.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let root = tree.top_popup().unwrap();
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 30, 10));
    let mut input = PopupInput::default();
    for event in [
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        }),
        key(KeyCode::Char('x')),
        Event::Paste("must not reach document".into()),
        Event::FocusLost,
    ] {
        let result = input.handle_event(&event, &mut tree, &rects);
        assert!(!result.closed && result.action.is_none());
        assert!(result.consumed || matches!(event, Event::FocusLost));
        assert_eq!(tree.top_popup(), Some(root));
    }
    // Missing geometry in a minimized terminal must not release modal input capture.
    assert!(!input.refresh(&mut tree, &Default::default()));
    assert!(input.is_open());
    assert!(
        input
            .handle_event(&key(KeyCode::Char('x')), &mut tree, &Default::default())
            .consumed
    );
}

#[test]
fn escape_returns_cancel_once_and_restores_the_underlying_popup() {
    let source = format!(
        r#"
        editor.popup({{width=10}},function() editor.create_text('menu') end)
        {MESSAGE}
    "#
    );
    let bridge = bridge_from_script(&source, "dialog.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let root = tree.top_popup().unwrap();
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 30, 10));
    let mut input = PopupInput::default();
    let result = input.handle_event(&key(KeyCode::Esc), &mut tree, &rects);
    assert!(result.consumed && result.closed);
    let event = result.action.unwrap();
    // Match App's order: invoke callbacks before releasing their handlers.
    bridge.handle_ui_event(&event).unwrap();
    bridge.handle_ui_event(&event).unwrap();
    apply(&mut tree, bridge.take_commands());
    assert!(tree.node(root).is_none());
    assert!(matches!(
        tree.node(tree.top_popup().unwrap()).unwrap().content,
        UiContent::Popup { .. }
    ));
    bridge
        .execute_script(
            "assert(#results == 1 and results[1] == 'cancel')",
            "assert.lua",
        )
        .unwrap();
}

#[test]
fn keyboard_navigation_and_mouse_deliver_stable_button_ids() {
    for (event, expected) in [
        (key(KeyCode::Enter), "save"),
        (key(KeyCode::Right), "discard"),
    ] {
        let bridge = bridge_from_script(MESSAGE, "dialog.lua", UiNodeId(1)).unwrap();
        let mut tree = UiTree::new();
        apply(&mut tree, bridge.take_commands());
        let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 10));
        let mut input = PopupInput::default();
        let mut result = input.handle_event(&event, &mut tree, &rects);
        if result.action.is_none() {
            result = input.handle_event(&key(KeyCode::Enter), &mut tree, &rects);
        }
        let action = result.action.unwrap();
        bridge.handle_ui_event(&action).unwrap();
        bridge.handle_ui_event(&action).unwrap();
        apply(&mut tree, bridge.take_commands());
        assert!(tree.top_popup().is_none());
        bridge
            .execute_script(
                &format!("assert(#results == 1 and results[1] == '{expected}')"),
                "assert.lua",
            )
            .unwrap();
    }

    let bridge = bridge_from_script(MESSAGE, "dialog.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 10));
    let caption = tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text == "Cancel"))
        .unwrap()
        .id;
    let area = rects[&caption];
    let mut input = PopupInput::default();
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        let result = input.handle_event(
            &Event::Mouse(MouseEvent {
                kind,
                column: area.x,
                row: area.y,
                modifiers: KeyModifiers::NONE,
            }),
            &mut tree,
            &rects,
        );
        if let Some(action) = result.action {
            bridge.handle_ui_event(&action).unwrap();
        }
    }
    apply(&mut tree, bridge.take_commands());
    assert!(tree.top_popup().is_none());
    bridge
        .execute_script(
            "assert(#results == 1 and results[1] == 'cancel')",
            "assert.lua",
        )
        .unwrap();
}

#[test]
fn callback_error_does_not_trap_the_user_and_rolls_back_callback_ui_changes() {
    let bridge = bridge_from_script(r#"
        editor.message_box({title='Error',text='Test',buttons={{id='cancel',text='Close'}}},function()
            editor.create_text('must be rolled back')
            error('callback failed')
        end)
    "#, "dialog.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 10));
    let action = PopupInput::default()
        .handle_event(&key(KeyCode::Enter), &mut tree, &rects)
        .action
        .unwrap();
    bridge.handle_ui_event(&action).unwrap();
    apply(&mut tree, bridge.take_commands());
    assert_eq!(tree.nodes().count(), 0);
}

#[test]
fn custom_dialog_builder_failure_rolls_back_its_controls_and_handlers() {
    let bridge = bridge_from_script(
        r#"
        assert(not pcall(function()
            editor.dialog({}, function()
                editor.create_button({}, function() end)
                error('builder failed')
            end, function() error('must never run') end)
        end))
        editor.create_text('survivor')
    "#,
        "dialog.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    assert_eq!(tree.nodes().count(), 1);
    assert!(tree.top_popup().is_none());
}

#[test]
fn invalid_message_boxes_leave_no_partial_ui() {
    for options in [
        "{title='Test',text='Body',buttons={}}",
        "{title='Test',text='Body',buttons={{id='save',text='Save'}}}",
        "{title='Test',text='Body',buttons={{id='cancel',text='One'},{id='cancel',text='Two'}}}",
        "{title='Test',text='Body',anchor=10,buttons={{id='cancel',text='Close'}}}",
    ] {
        let bridge = bridge_from_script(
            &format!(
                "assert(not pcall(function() editor.message_box({options},function() end) end))"
            ),
            "dialog.lua",
            UiNodeId(1),
        )
        .unwrap();
        assert!(bridge.take_commands().is_empty());
    }
}

#[test]
fn closing_custom_dialog_is_typed_idempotent_and_nested_dialogs_restore_in_order() {
    let bridge = bridge_from_script(
        r#"
        editor.dialog({},function() editor.create_text('first') end)
        editor.dialog({},function() editor.create_text('second') end)
    "#,
        "dialog.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let top = tree.top_popup().unwrap();
    let top_panel = panel(&tree, top);
    assert!(tree.apply(UiCommand::ClosePopup { id: top }).is_err());
    assert!(
        tree.apply(UiCommand::CloseDialog { id: top_panel })
            .is_err()
    );
    tree.apply(UiCommand::CloseDialog { id: top }).unwrap();
    tree.apply(UiCommand::CloseDialog { id: top }).unwrap();
    assert_ne!(tree.top_popup(), Some(top));
    let remaining = tree.top_popup().unwrap();
    let mut invalid = tree.node(remaining).unwrap().clone();
    invalid.id = UiNodeId(100);
    assert!(
        tree.apply(UiCommand::Create {
            parent: UiParent::Node(panel(&tree, remaining)),
            node: invalid
        })
        .is_err()
    );
}

#[test]
fn message_text_wraps_and_dialog_geometry_stays_inside_a_small_terminal() {
    let bridge = bridge_from_script(r#"
        editor.message_box({title='Title',text='one two three four five six seven eight nine ten',width=12,
            buttons={{id='cancel',text='Close'}}},function() end)
    "#, "dialog.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let root = tree.top_popup().unwrap();
    let body = tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text.starts_with("one")))
        .unwrap()
        .id;
    let engine = UiLayoutEngine::new();
    let rects = engine.compute(&tree, Rect::new(0, 0, 30, 20));
    assert!(rects[&body].height > 1);
    let tiny = Rect::new(0, 0, 8, 3);
    let rects = engine.compute(&tree, tiny);
    assert_eq!(
        rects[&panel(&tree, root)].intersection(tiny),
        rects[&panel(&tree, root)]
    );
}

#[test]
fn dialog_callbacks_do_not_keep_the_lua_runtime_alive() {
    let bridge = bridge_from_script(MESSAGE, "dialog.lua", UiNodeId(1)).unwrap();
    let weak = crate::plugins_system::lua_bridge::tests::support::weak_lua(&bridge);
    drop(bridge);
    assert!(weak.try_upgrade().is_none());
}

#[test]
fn timers_continue_to_update_controls_while_a_dialog_is_open() {
    let mut bridge = bridge_from_script(
        r#"
        editor.dialog({},function()
            local text = editor.create_text('waiting')
            editor.after(0,function() editor.set_text(text,'updated') end)
        end)
    "#,
        "dialog.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let root = tree.top_popup().unwrap();
    bridge
        .tick(crate::plugins_system::lua_bridge::tests::support::next_deadline(&bridge))
        .unwrap();
    apply(&mut tree, bridge.take_commands());
    assert_eq!(tree.top_popup(), Some(root));
    assert!(
        tree.nodes()
            .any(|node| matches!(&node.content, UiContent::Text {text,..} if text == "updated"))
    );
}

#[test]
fn backdrop_dimming_preserves_symbols_and_bold_without_dimming_the_dialog() {
    use ratatui::style::{Color, Modifier};
    let bridge = bridge_from_script(
        r#"
        editor.create_text('界 background',{region='center',height='fill',style={
            foreground={r=200,g=100,b=50},background={r=80,g=60,b=40},bold=true,
        }})
        editor.dialog({position={x=3,y=2},width=12},function()
            editor.create_text('Window',{style={foreground={r=240,g=220,b=200}}})
        end)
    "#,
        "dim.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let root = tree.top_popup().unwrap();
    let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
    for _ in 0..2 {
        terminal
            .draw(|frame| {
                let rects = UiLayoutEngine::new().compute(&tree, frame.area());
                UiRenderer::new().render(frame, &tree, &rects);
            })
            .unwrap();
        let underlay = &terminal.backend().buffer()[(0, 0)];
        assert_eq!(underlay.symbol(), "界");
        assert_eq!(underlay.fg, Color::Rgb(100, 50, 25));
        assert_eq!(underlay.bg, Color::Rgb(40, 30, 20));
        assert!(underlay.modifier.contains(Modifier::BOLD));
        let panel = &terminal.backend().buffer()[(3, 2)];
        assert_eq!(panel.symbol(), "W");
        assert_eq!(panel.fg, Color::Rgb(240, 220, 200));
        assert_eq!(panel.bg, Color::Rgb(40, 48, 62));
    }
    tree.apply(UiCommand::CloseDialog { id: root }).unwrap();
    terminal
        .draw(|frame| {
            let rects = UiLayoutEngine::new().compute(&tree, frame.area());
            UiRenderer::new().render(frame, &tree, &rects);
        })
        .unwrap();
    assert_eq!(
        terminal.backend().buffer()[(0, 0)].fg,
        Color::Rgb(200, 100, 50)
    );
    assert_eq!(
        terminal.backend().buffer()[(0, 0)].bg,
        Color::Rgb(80, 60, 40)
    );
}

#[test]
fn backdrop_dimming_accepts_zero_and_full_dimming_and_rejects_invalid_percentages() {
    use ratatui::style::Color;
    for (percent, expected) in [(0, 200), (100, 0)] {
        let bridge = bridge_from_script(
            &format!(
                r#"
            editor.create_text('Background',{{region='center',height='fill',style={{
                foreground={{r=200,g=200,b=200}},background={{r=200,g=200,b=200}}
            }}}})
            editor.dialog({{position={{x=3,y=2}},width=10,backdrop_dim={percent}}},function()
                editor.create_text('Window')
            end)
        "#
            ),
            "dim.lua",
            UiNodeId(1),
        )
        .unwrap();
        let mut tree = UiTree::new();
        apply(&mut tree, bridge.take_commands());
        let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
        terminal
            .draw(|frame| {
                let rects = UiLayoutEngine::new().compute(&tree, frame.area());
                UiRenderer::new().render(frame, &tree, &rects);
            })
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(0, 0)].fg,
            Color::Rgb(expected, expected, expected)
        );
        assert_eq!(
            terminal.backend().buffer()[(0, 0)].bg,
            Color::Rgb(expected, expected, expected)
        );
    }
    for percent in [-1, 101, 256] {
        let bridge = bridge_from_script(&format!("assert(not pcall(function() editor.dialog({{backdrop_dim={percent}}},function() end) end))"), "dim.lua", UiNodeId(1)).unwrap();
        assert!(bridge.take_commands().is_empty());
    }
}

#[test]
fn palette_colors_keep_their_indices_and_use_terminal_dim_for_foreground() {
    use ratatui::style::{Color, Modifier};
    let bridge = bridge_from_script(r#"
        editor.create_text('Palette',{region='center',height='fill',style={foreground=3,background=4}})
        editor.dialog({position={x=3,y=2},width=10},function() editor.create_text('Window') end)
    "#, "dim.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
    terminal
        .draw(|frame| {
            let rects = UiLayoutEngine::new().compute(&tree, frame.area());
            UiRenderer::new().render(frame, &tree, &rects);
        })
        .unwrap();
    let cell = &terminal.backend().buffer()[(0, 0)];
    assert_eq!(cell.fg, Color::Indexed(3));
    assert_eq!(cell.bg, Color::Indexed(4));
    assert!(cell.modifier.contains(Modifier::DIM));
    assert!(
        !terminal.backend().buffer()[(3, 2)]
            .modifier
            .contains(Modifier::DIM)
    );
}

#[test]
fn nested_dialog_dims_the_previous_window_but_keeps_its_own_colors() {
    use ratatui::style::Color;
    let bridge = bridge_from_script(r#"
        editor.create_text('Background',{region='center',height='fill',style={foreground={r=200,g=200,b=200}}})
        editor.dialog({position={x=1,y=1},width=10},function()
            editor.create_text('First',{style={foreground={r=240,g=200,b=160}}})
        end)
        editor.dialog({position={x=3,y=3},width=10},function()
            editor.create_text('Second',{style={foreground={r=240,g=200,b=160}}})
        end)
    "#, "dim.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, bridge.take_commands());
    let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
    terminal
        .draw(|frame| {
            let rects = UiLayoutEngine::new().compute(&tree, frame.area());
            UiRenderer::new().render(frame, &tree, &rects);
        })
        .unwrap();
    assert_eq!(
        terminal.backend().buffer()[(0, 0)].fg,
        Color::Rgb(50, 50, 50)
    );
    assert_eq!(
        terminal.backend().buffer()[(1, 1)].fg,
        Color::Rgb(120, 100, 80)
    );
    assert_eq!(
        terminal.backend().buffer()[(3, 3)].fg,
        Color::Rgb(240, 200, 160)
    );
}
