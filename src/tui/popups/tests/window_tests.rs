use crate::contracts::{UiContent, UiNodeId, UiParent};
use crate::plugins_system::lua_bridge::tests::support::{bridge_from_script, next_deadline};
use crate::tui::{
    layout::c_ui_layout_engine::UiLayoutEngine, popups::PopupInput, ui_tree::c_ui_tree::UiTree,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

fn apply(tree: &mut UiTree, bridge: &crate::plugins_system::lua_bridge::LuaBridge) {
    for command in bridge.take_commands() {
        tree.apply(command).unwrap();
    }
}

fn text(tree: &UiTree, value: &str) -> UiNodeId {
    tree.nodes()
        .find(|node| matches!(&node.content, UiContent::Text {text,..} if text == value))
        .unwrap()
        .id
}

fn panel(tree: &UiTree) -> UiNodeId {
    let root = tree.top_popup().unwrap();
    match tree.node(root).unwrap().content {
        UiContent::Dialog { panel, .. } => panel,
        _ => panic!("Expected modal window"),
    }
}

#[test]
fn window_accepts_regular_controls_and_owns_title_padding_and_close() {
    let bridge = bridge_from_script(
        r#"
        clicked = 0
        editor.window({title='Settings',width=20},function(window,content)
            editor.create_text('Body')
            local close = editor.create_button({height=1},function()
                clicked = clicked + 1
                editor.close_window(window)
            end)
            editor.create_text('Close',{parent=close})
        end)
    "#,
        "window.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, &bridge);
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 12));
    let area = rects[&panel(&tree)];
    assert_eq!(area, Rect::new(10, 3, 20, 5));
    assert_eq!(rects[&text(&tree, "Settings")], Rect::new(10, 3, 17, 1));
    assert_eq!(rects[&text(&tree, "Body")], Rect::new(11, 5, 18, 1));
    assert_eq!(rects[&text(&tree, "Close")], Rect::new(11, 6, 18, 1));
    let action = PopupInput::default()
        .handle_event(
            &Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            &mut tree,
            &rects,
        )
        .action
        .unwrap();
    bridge.handle_ui_event(&action).unwrap();
    apply(&mut tree, &bridge);
    assert_eq!(tree.nodes().count(), 0);
    bridge
        .execute_script("assert(clicked == 1)", "assert.lua")
        .unwrap();
}

#[test]
fn window_returns_the_content_parent_for_controls_added_later() {
    let mut bridge = bridge_from_script(
        r#"
        local window,content = editor.window({title='Live',width=20},function(window,body)
            editor.create_text('First')
            body_parent = body
        end)
        assert(content == body_parent)
        editor.after(0,function()
            editor.create_text('Later',{parent=content})
        end)
    "#,
        "window.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, &bridge);
    bridge.tick(next_deadline(&bridge)).unwrap();
    apply(&mut tree, &bridge);
    assert_eq!(
        tree.parent(text(&tree, "First")),
        tree.parent(text(&tree, "Later"))
    );
    assert!(matches!(
        tree.parent(text(&tree, "Later")),
        Some(UiParent::Node(_))
    ));
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 12));
    assert_eq!(
        rects[&text(&tree, "Later")].y,
        rects[&text(&tree, "First")].y + 1
    );
    assert_eq!(rects[&text(&tree, "Later")].x, rects[&panel(&tree)].x + 1);
}

#[test]
fn title_is_optional_and_padding_can_be_configured_without_changing_controls() {
    for padding in [0, 2] {
        let bridge = bridge_from_script(
            &format!(
                r#"
            editor.window({{position={{x=4,y=3}},width=20,padding={padding}}},function()
                editor.create_text('Body')
            end)
        "#
            ),
            "window.lua",
            UiNodeId(1),
        )
        .unwrap();
        let mut tree = UiTree::new();
        apply(&mut tree, &bridge);
        let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 12));
        assert_eq!(rects[&panel(&tree)], Rect::new(4, 3, 20, padding * 2 + 2));
        assert_eq!(
            rects[&text(&tree, "Body")],
            Rect::new(4 + padding, 4 + padding, 20 - padding * 2, 1)
        );
    }
}

#[test]
fn fixed_window_height_allocates_remaining_space_to_its_content() {
    let bridge = bridge_from_script(
        r#"
        editor.window({title='Fixed',width=20,height=10},function()
            editor.create_text('Body',{height='fill'})
        end)
    "#,
        "window.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, &bridge);
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 16));
    assert_eq!(rects[&panel(&tree)].height, 10);
    assert_eq!(rects[&text(&tree, "Body")].height, 7);
}

#[test]
fn failed_window_body_rolls_back_its_header_content_and_callbacks() {
    let bridge = bridge_from_script(
        r#"
        assert(not pcall(function()
            editor.window({title='Must disappear'},function()
                editor.create_button({},function() end)
                editor.after(0,function() error('must never run') end)
                error('body failed')
            end)
        end))
    "#,
        "window.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert!(bridge.take_commands().is_empty());
    assert_eq!(
        bridge.poll_timeout(std::time::Instant::now(), std::time::Duration::from_secs(1)),
        std::time::Duration::from_secs(1)
    );
}

#[test]
fn message_box_uses_the_common_window_builder() {
    let bridge = bridge_from_script(
        r#"
        local window = editor.window
        editor.window = function(options,body,on_cancel)
            options.title = 'Custom window title'
            options.padding = 2
            return window(options,body,on_cancel)
        end
        editor.message_box({title='Original',text='Body',width=24,
            buttons={{id='cancel',text='Close'}}},function() end)
    "#,
        "window.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    apply(&mut tree, &bridge);
    assert!(tree.nodes().any(
        |node| matches!(&node.content, UiContent::Text {text,..} if text == "Custom window title")
    ));
    let rects = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 40, 16));
    assert_eq!(rects[&text(&tree, "Body")].x, rects[&panel(&tree)].x + 2);
}
