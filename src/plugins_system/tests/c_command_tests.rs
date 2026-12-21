use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::command_system::tests::support::MemoryClipboard;
use crate::command_system::{CommandContext, dispatch_shortcut, execute_pending};
use crate::contracts::{UiCommand, UiContent, UiNodeId};
use crate::core::c_workspace::Workspace;
use crate::editor_controls::EditorControls;
use crate::plugins_system::lua_bridge::{LuaBridge, tests::support::bridge_from_script};

fn dispatch(bridge: &LuaBridge, key: &str, repeat: bool) -> Option<bool> {
    dispatch_shortcut(
        &bridge.command_system,
        &key.parse().unwrap(),
        repeat,
        &mut CommandContext {
            editors: &mut EditorControls::new(),
            workspace: &mut Workspace::new(),
            clipboard: &mut MemoryClipboard::default(),
            rectangles: &HashMap::new(),
        },
    )
}

fn created_text(bridge: &LuaBridge) -> Vec<String> {
    bridge
        .take_commands()
        .into_iter()
        .filter_map(|command| match command {
            UiCommand::Create { node, .. } => match node.content {
                UiContent::Text { text, .. } => Some(text),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[test]
fn lua_command_runs_globally_without_an_editor_and_repeat_is_opt_in() {
    let bridge = bridge_from_script(
        r#"
        editor.register_command('test.message', function() editor.create_text('called') end)
        editor.bind_key('Ctrl+K', 'test.message')
        editor.bind_key('F5', 'test.message', {allow_repeat=true})
    "#,
        "command.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert_eq!(dispatch(&bridge, "Ctrl+K", false), Some(true));
    assert_eq!(dispatch(&bridge, "Ctrl+K", true), Some(false));
    assert_eq!(dispatch(&bridge, "F5", true), Some(true));
    assert_eq!(dispatch(&bridge, "Ctrl+J", false), None);
    assert_eq!(created_text(&bridge), ["called", "called"]);
}

#[test]
fn callback_can_unbind_and_unregister_itself_without_borrow_conflicts() {
    let bridge = bridge_from_script(
        r#"
        local binding
        editor.register_command('test.once', function()
            assert(editor.unbind_key(binding))
            assert(not editor.unbind_key(binding))
            assert(editor.unregister_command('test.once'))
            editor.register_command('test.next', function() editor.create_text('next') end)
            editor.bind_key('Ctrl+K', 'test.next')
            editor.create_text('once')
        end)
        binding = editor.bind_key('Ctrl+K', 'test.once')
    "#,
        "reentrant.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert_eq!(dispatch(&bridge, "Ctrl+K", false), Some(true));
    assert_eq!(dispatch(&bridge, "Ctrl+K", false), Some(true));
    assert_eq!(created_text(&bridge), ["once", "next"]);
}

#[test]
fn failed_command_rolls_back_ui_timers_commands_and_replaced_bindings() {
    let bridge = bridge_from_script(
        r#"
        editor.register_command('test.old', function() editor.create_text('old') end)
        local old = editor.bind_key('Ctrl+J', 'test.old')
        editor.register_command('test.broken', function()
            editor.create_text('discard')
            editor.after(0, function() error('discarded timer') end)
            editor.unregister_command('test.old')
            editor.register_command('test.temporary', function() end)
            editor.bind_key('Ctrl+J', 'test.temporary')
            editor.run_command('test.temporary')
            error('command failed')
        end)
        editor.bind_key('Ctrl+K', 'test.broken')
    "#,
        "failing_command.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert_eq!(dispatch(&bridge, "Ctrl+K", false), Some(false));
    assert!(created_text(&bridge).is_empty());
    assert!(bridge.command_system.borrow_mut().take_pending().is_empty());
    assert!(
        bridge
            .command_system
            .borrow()
            .handler("test.temporary")
            .is_err()
    );
    assert_eq!(
        bridge.poll_timeout(Instant::now(), Duration::from_secs(1)),
        Duration::from_secs(1)
    );
    assert_eq!(dispatch(&bridge, "Ctrl+J", false), Some(true));
    assert_eq!(created_text(&bridge), ["old"]);
}

#[test]
fn lua_reports_invalid_names_shortcuts_contexts_and_conflicts() {
    for script in [
        "editor.bind_key('Ctrl+K','missing')",
        "editor.register_command('',function() end)",
        "editor.register_command('editor.copy',function() end)",
        "editor.bind_key('Ctrl+','editor.copy')",
        "editor.bind_key('Ctrl+K','editor.copy',{context='unknown'})",
        "editor.bind_key('Ctrl+C','editor.cut',{context='editor'})",
    ] {
        assert!(
            bridge_from_script(script, "invalid_command.lua", UiNodeId(1)).is_err(),
            "{script}"
        );
    }
}

#[test]
fn queued_command_can_schedule_another_command_for_the_next_pass() {
    let bridge = bridge_from_script(
        r#"
        editor.register_command('test.second', function() editor.create_text('second') end)
        editor.register_command('test.first', function()
            editor.create_text('first')
            editor.run_command('test.second')
        end)
        editor.run_command('test.first')
    "#,
        "queued_commands.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut editors = EditorControls::new();
    let mut workspace = Workspace::new();
    let mut clipboard = MemoryClipboard::default();
    let rectangles = HashMap::new();
    let mut context = CommandContext {
        editors: &mut editors,
        workspace: &mut workspace,
        clipboard: &mut clipboard,
        rectangles: &rectangles,
    };
    assert!(execute_pending(&bridge.command_system, &mut context));
    assert_eq!(created_text(&bridge), ["first"]);
    assert!(execute_pending(&bridge.command_system, &mut context));
    assert_eq!(created_text(&bridge), ["second"]);
    assert!(!execute_pending(&bridge.command_system, &mut context));
}

#[test]
fn rust_registry_does_not_keep_lua_alive_after_bridge_is_dropped() {
    let bridge = bridge_from_script(
        "editor.register_command('test.command',function() end); editor.bind_key('Ctrl+K','test.command')",
        "lifetime.lua", UiNodeId(1),
    ).unwrap();
    let lua = crate::plugins_system::lua_bridge::tests::support::weak_lua(&bridge);
    let commands = bridge.command_system.clone();
    drop(bridge);
    assert!(lua.try_upgrade().is_none());
    let handler = commands.borrow().handler("test.command").unwrap();
    assert!(
        handler(&mut CommandContext {
            editors: &mut EditorControls::new(),
            workspace: &mut Workspace::new(),
            clipboard: &mut MemoryClipboard::default(),
            rectangles: &HashMap::new(),
        })
        .is_err()
    );
}
