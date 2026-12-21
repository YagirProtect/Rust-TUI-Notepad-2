use super::support::{new_bridge, next_deadline};
use crate::{
    contracts::{UiContent, UiEvent, UiNodeId, UiParent},
    tui::ui_tree::c_ui_tree::UiTree,
};

fn button(tree: &UiTree, label: &str) -> UiEvent {
    let text = tree
        .nodes()
        .find(|node| matches!(&node.content, UiContent::Text { text, .. } if text == label))
        .unwrap();
    let Some(UiParent::Node(id)) = tree.parent(text.id) else {
        panic!("Button label must have a parent")
    };
    UiEvent::ActionInvoked {
        id,
        action: "click".into(),
    }
}

#[test]
fn error_demo_buttons_report_errors_and_leave_following_callbacks_usable() {
    let mut bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge
        .execute_script(
            include_str!("../../../../plugins/default/plugin.lua"),
            "default/plugin.lua",
        )
        .unwrap();
    bridge
        .execute_script(
            include_str!("../../../../plugins/error_demo/plugin.lua"),
            "error_demo/plugin.lua",
        )
        .unwrap();
    let mut tree = UiTree::new();
    tree.apply_batch(&bridge.take_commands()).unwrap();

    let error = bridge
        .handle_ui_event(&button(&tree, "Runtime error"))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("failures.lua:") && error.contains("stack traceback"),
        "{error}"
    );
    assert!(bridge.take_commands().is_empty());

    let error = bridge
        .handle_ui_event(&button(&tree, "Syntax error"))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("error_demo/generated_syntax") && error.contains(":2:"),
        "{error}"
    );
    assert!(bridge.take_commands().is_empty());

    bridge
        .handle_ui_event(&button(&tree, "Timer error (1s)"))
        .unwrap();
    tree.apply_batch(&bridge.take_commands()).unwrap();
    let error = bridge.tick(next_deadline(&bridge)).unwrap_err().to_string();
    assert!(
        error.contains("intentional runtime failure") && error.contains("failures.lua:"),
        "{error}"
    );
    assert!(bridge.take_commands().is_empty());

    bridge
        .handle_ui_event(&button(&tree, "Invalid UI command"))
        .unwrap();
    assert!(tree.apply_batch(&bridge.take_commands()).is_err());
    bridge
        .handle_ui_event(&button(&tree, "Still working"))
        .unwrap();
    tree.apply_batch(&bridge.take_commands()).unwrap();
    assert!(tree.nodes().any(|node| matches!(&node.content, UiContent::Text {text,..} if text == "Still working: successful callback after an error.")));
}

#[test]
fn error_demo_startup_failure_is_opt_in_and_creates_no_partial_interface() {
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge
        .execute_script(
            include_str!("../../../../plugins/default/plugin.lua"),
            "default/plugin.lua",
        )
        .unwrap();
    bridge.take_commands();
    bridge
        .execute_script(
            "editor.prefs.set('error_demo.fail_on_startup', true)",
            "enable_failure.lua",
        )
        .unwrap();
    let mut validated = false;
    let error = bridge
        .execute_plugin(
            include_str!("../../../../plugins/error_demo/plugin.lua"),
            "error_demo/plugin.lua",
            &mut |_| {
                validated = true;
                Ok(())
            },
        )
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("intentional startup failure") && error.contains("failures.lua:"),
        "{error}"
    );
    assert!(!validated);
    assert!(bridge.take_commands().is_empty());
    bridge
        .execute_script(
            "editor.create_text('Runtime still usable')",
            "after_failure.lua",
        )
        .unwrap();
    assert_eq!(bridge.take_commands().len(), 1);
}
