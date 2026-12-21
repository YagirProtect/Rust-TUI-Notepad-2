use crate::plugins_system::lua_bridge::tests::support::{
    bridge_from_script, new_bridge, next_deadline,
};
use std::time::{Duration, Instant};

use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiRegion};
use crate::tui::ui_tree::c_ui_tree::UiTree;

fn tree_from(commands: Vec<UiCommand>) -> UiTree {
    let mut tree = UiTree::new();
    for command in commands {
        tree.apply(command).unwrap();
    }
    tree
}

#[test]
fn nested_builders_restore_parent_and_return_container_ids() {
    let bridge = bridge_from_script(
        r#"
        local row = editor.row({gap=2}, function(row_id)
            assert(row_id == 1)
            editor.column({}, function(column_id)
                assert(column_id == 2)
                editor.create_text('first')
                editor.create_text('second')
            end)
            editor.create_text('row child')
        end)
        assert(row == 1)
        editor.create_text('root sibling')
    "#,
        "containers.lua",
        UiNodeId(1),
    )
    .unwrap();
    let tree = tree_from(bridge.take_commands());
    assert_eq!(
        tree.children(UiNodeId(1)).unwrap(),
        &[UiNodeId(2), UiNodeId(5)]
    );
    assert_eq!(
        tree.children(UiNodeId(2)).unwrap(),
        &[UiNodeId(3), UiNodeId(4)]
    );
    assert_eq!(
        tree.parent(UiNodeId(6)),
        Some(UiParent::Region(UiRegion::Top))
    );
    assert_eq!(tree.node(UiNodeId(1)).unwrap().content, UiContent::Row);
    assert_eq!(tree.node(UiNodeId(2)).unwrap().content, UiContent::Column);
    assert_eq!(
        tree.node(UiNodeId(2)).unwrap().layout.height,
        crate::contracts::UiSize::Auto
    );
}

#[test]
fn explicit_parent_or_region_overrides_the_current_container() {
    let bridge = bridge_from_script(
        r#"
        editor.row({}, function(row)
            editor.column({region='bottom'}, function()
                editor.create_text('explicit', {parent=row})
                editor.create_text('implicit')
                editor.create_text('right', {region='right'})
            end)
        end)
    "#,
        "parents.lua",
        UiNodeId(1),
    )
    .unwrap();
    let tree = tree_from(bridge.take_commands());
    assert_eq!(
        tree.parent(UiNodeId(2)),
        Some(UiParent::Region(UiRegion::Bottom))
    );
    assert_eq!(tree.parent(UiNodeId(3)), Some(UiParent::Node(UiNodeId(1))));
    assert_eq!(tree.parent(UiNodeId(4)), Some(UiParent::Node(UiNodeId(2))));
    assert_eq!(
        tree.parent(UiNodeId(5)),
        Some(UiParent::Region(UiRegion::Right))
    );
}

#[test]
fn caught_inner_error_rolls_back_its_commands_timers_and_callbacks() {
    let mut bridge = bridge_from_script(
        r#"
        editor.column({}, function()
            editor.create_text('before')
            local ok = pcall(function()
                editor.row({}, function()
                    editor.create_button({}, function() editor.create_text('orphan') end)
                    editor.after(0, function() error('orphan timer') end)
                    error('broken block')
                end)
            end)
            assert(not ok)
            editor.create_text('after')
        end)
        editor.create_text('outside')
    "#,
        "rollback.lua",
        UiNodeId(1),
    )
    .unwrap();
    let tree = tree_from(bridge.take_commands());
    assert_eq!(
        tree.children(UiNodeId(1)).unwrap(),
        &[UiNodeId(2), UiNodeId(5)]
    );
    assert!(tree.node(UiNodeId(3)).is_none());
    assert!(tree.node(UiNodeId(4)).is_none());
    assert_eq!(
        tree.parent(UiNodeId(6)),
        Some(UiParent::Region(UiRegion::Top))
    );
    bridge.tick(Instant::now()).unwrap();
    bridge
        .handle_ui_event(&crate::contracts::UiEvent::ActionInvoked {
            id: UiNodeId(4),
            action: "click".to_owned(),
        })
        .unwrap();
    assert!(bridge.take_commands().is_empty());
    assert_eq!(
        bridge.poll_timeout(Instant::now(), Duration::from_secs(1)),
        Duration::from_secs(1)
    );
}

#[test]
fn an_uncaught_block_error_does_not_leave_parent_context_for_the_next_script() {
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    assert!(
        bridge
            .execute_script(
                "editor.column({}, function() editor.row({}, function() error('failed') end) end)",
                "bad.lua"
            )
            .is_err()
    );
    assert!(bridge.take_commands().is_empty());
    bridge
        .execute_script("editor.create_text('next script')", "next.lua")
        .unwrap();
    let tree = tree_from(bridge.take_commands());
    assert_eq!(tree.roots(UiRegion::Top).count(), 1);
}

#[test]
fn delayed_callbacks_use_explicit_parent_instead_of_a_stale_builder_context() {
    let mut bridge = bridge_from_script(
        r#"
        editor.column({}, function(id)
            editor.after(0, function()
                editor.create_text('root')
                editor.create_text('child', {parent=id})
                editor.row({}, function() editor.create_text('nested later') end)
            end)
        end)
    "#,
        "later.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut commands = bridge.take_commands();
    bridge.tick(next_deadline(&bridge)).unwrap();
    commands.extend(bridge.take_commands());
    let tree = tree_from(commands);
    assert_eq!(
        tree.parent(UiNodeId(2)),
        Some(UiParent::Region(UiRegion::Top))
    );
    assert_eq!(tree.parent(UiNodeId(3)), Some(UiParent::Node(UiNodeId(1))));
    assert_eq!(
        tree.parent(UiNodeId(4)),
        Some(UiParent::Region(UiRegion::Top))
    );
    assert_eq!(tree.parent(UiNodeId(5)), Some(UiParent::Node(UiNodeId(4))));
}

#[test]
fn invalid_builder_options_or_body_do_not_create_a_container() {
    for source in [
        "editor.row({}, 42)",
        "editor.column({height=-1}, function() end)",
        "editor.row({parent=1,region='top'}, function() end)",
    ] {
        let bridge = new_bridge(
            UiNodeId(1),
            crate::command_system::tests::support::command_system(),
        )
        .unwrap();
        assert!(bridge.execute_script(source, "invalid.lua").is_err());
        assert!(bridge.take_commands().is_empty());
    }
}

#[test]
fn failed_container_restores_command_registrations_and_bindings() {
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge
        .execute_script(
            r#"
        editor.register_command('test.keep', function() end)
        editor.bind_key('Ctrl+K', 'test.keep')
        local ok = pcall(function()
            editor.row({}, function()
                editor.unregister_command('test.keep')
                editor.register_command('test.discard', function() end)
                editor.bind_key('Ctrl+J', 'test.discard')
                editor.run_command('test.discard')
                editor.create_text('discard')
                error('abort container')
            end)
        end)
        assert(not ok)
        editor.create_text('survived')
    "#,
            "rollback_registrations.lua",
        )
        .unwrap();
    let commands = bridge.command_system.borrow();
    assert!(commands.handler("test.keep").is_ok());
    assert!(commands.handler("test.discard").is_err());
    assert!(
        commands
            .resolve(&"Ctrl+K".parse().unwrap(), false)
            .is_some()
    );
    assert!(
        commands
            .resolve(&"Ctrl+J".parse().unwrap(), false)
            .is_none()
    );
    drop(commands);
    assert!(bridge.command_system.borrow_mut().take_pending().is_empty());
    assert_eq!(bridge.take_commands().len(), 1);
}
