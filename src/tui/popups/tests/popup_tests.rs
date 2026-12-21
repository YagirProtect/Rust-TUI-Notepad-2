use crate::contracts::{UiCommand, UiContent, UiNodeId};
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
use std::collections::HashMap;

fn tree(source: &str) -> UiTree {
    let bridge = bridge_from_script(source, "popup_test.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    for command in bridge.take_commands() {
        tree.apply(command).unwrap();
    }
    tree
}

fn geometry(tree: &UiTree) -> HashMap<UiNodeId, Rect> {
    UiLayoutEngine::new().compute(tree, Rect::new(0, 0, 30, 10))
}
fn click(x: u16, y: u16) -> Event {
    Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    })
}
fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

const POPUP: &str = r#"
    editor.create_text('background',{region='center',height='fill'})
    editor.popup({position={x=4,y=3},width=10},function()
        local button=editor.create_button({height=1},function() end)
        editor.create_text('Action',{parent=button})
    end)
"#;

#[test]
fn popup_backdrop_covers_root_and_panel_does_not_reserve_flow_space() {
    let tree = tree(POPUP);
    let rects = geometry(&tree);
    assert_eq!(rects[&UiNodeId(1)], Rect::new(0, 0, 30, 10));
    let root = tree.top_popup().unwrap();
    let UiContent::Popup { panel } = tree.node(root).unwrap().content else {
        panic!()
    };
    assert_eq!(rects[&root], Rect::new(0, 0, 30, 10));
    assert_eq!(rects[&panel], Rect::new(4, 3, 10, 1));
    assert_eq!(
        UiInput::node_at(Position::new(0, 0), &tree, &rects),
        Some(root)
    );
    assert!(tree.is_descendant(
        UiInput::node_at(Position::new(4, 3), &tree, &rects).unwrap(),
        panel
    ));
}

#[test]
fn click_outside_is_consumed_and_escape_closes_only_the_top_popup() {
    let mut tree = tree(POPUP);
    let rects = geometry(&tree);
    let mut input = PopupInput::default();
    let result = input.handle_event(&click(0, 0), &mut tree, &rects);
    assert!(result.closed && result.consumed);
    assert!(tree.top_popup().is_none());
    assert!(
        !input
            .handle_event(&key(KeyCode::Esc), &mut tree, &rects)
            .consumed
    );
    let mut tree = self::tree(&format!(
        "{POPUP}\neditor.popup({{position={{x=2,y=2}}}},function() editor.create_text('second') end)"
    ));
    let root = tree.top_popup().unwrap();
    let rects = geometry(&tree);
    let result = input.handle_event(&key(KeyCode::Esc), &mut tree, &rects);
    assert!(result.closed && result.consumed);
    assert!(tree.node(root).is_none());
    assert!(tree.top_popup().is_some());
}

#[test]
fn inside_click_typing_and_paste_do_not_reach_the_editor() {
    let mut tree = tree(POPUP);
    let rects = geometry(&tree);
    let mut input = PopupInput::default();
    assert!(!input.handle_event(&click(5, 3), &mut tree, &rects).closed);
    for event in [key(KeyCode::Char('x')), Event::Paste("text".into())] {
        let result = input.handle_event(&event, &mut tree, &rects);
        assert!(result.consumed && !result.closed);
    }
    input.handle_event(&key(KeyCode::Down), &mut tree, &rects);
    assert!(
        input
            .handle_event(&key(KeyCode::Enter), &mut tree, &rects)
            .action
            .is_some()
    );
}

#[test]
fn anchor_placement_flips_and_keeps_panel_inside_root() {
    let tree = tree(
        r#"
        local anchor=editor.create_button({root=true,position={x=28,y=8},width=2,height=1},function() end)
        editor.popup({anchor=anchor,width=10},function()
            editor.create_text('one')
            editor.create_text('two')
        end)
    "#,
    );
    let rects = geometry(&tree);
    let root = tree.top_popup().unwrap();
    let UiContent::Popup { panel } = tree.node(root).unwrap().content else {
        panic!()
    };
    assert_eq!(rects[&panel], Rect::new(20, 6, 10, 2));
}

#[test]
fn z_index_changes_paint_and_hit_order_without_affecting_layout() {
    let tree = tree(
        r#"
        editor.create_text('upper',{root=true,position={x=2,y=2},width=8,z_index=10})
        editor.create_text('lower',{root=true,position={x=2,y=2},width=8,z_index=1})
    "#,
    );
    let rects = geometry(&tree);
    assert_eq!(rects[&UiNodeId(1)], rects[&UiNodeId(2)]);
    assert_eq!(
        UiInput::node_at(Position::new(2, 2), &tree, &rects),
        Some(UiNodeId(1))
    );
    let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
    terminal
        .draw(|frame| UiRenderer::new().render(frame, &tree, &rects))
        .unwrap();
    assert_eq!(terminal.backend().buffer()[(2, 2)].symbol(), "u");
}

#[test]
fn closing_a_popup_is_idempotent_and_does_not_remove_other_controls() {
    let mut tree = tree(POPUP);
    let root = tree.top_popup().unwrap();
    tree.apply(UiCommand::ClosePopup { id: root }).unwrap();
    tree.apply(UiCommand::ClosePopup { id: root }).unwrap();
    assert!(
        tree.apply(UiCommand::ClosePopup { id: UiNodeId(1) })
            .is_err()
    );
    assert!(tree.node(UiNodeId(1)).is_some());
}

#[test]
fn removing_the_anchor_closes_the_full_screen_capture() {
    let mut tree = tree(
        r#"
        local anchor=editor.create_button({height=1},function() end)
        editor.popup({anchor=anchor},function() editor.create_text('panel') end)
    "#,
    );
    tree.apply(UiCommand::Remove { id: UiNodeId(1) }).unwrap();
    let rects = geometry(&tree);
    let mut input = PopupInput::default();
    assert!(input.refresh(&mut tree, &rects));
    assert!(!input.is_open());
    assert!(tree.top_popup().is_none());
}

#[test]
fn changing_z_index_reorders_both_rendering_and_mouse() {
    let mut tree = tree(
        r#"
        editor.create_text('first',{root=true,position={x=0,y=0},width=5})
        editor.create_text('last',{root=true,position={x=0,y=0},width=5})
    "#,
    );
    let rects = geometry(&tree);
    assert_eq!(
        UiInput::node_at(Position::new(0, 0), &tree, &rects),
        Some(UiNodeId(2))
    );
    tree.apply(UiCommand::SetZIndex {
        id: UiNodeId(1),
        z_index: 1,
    })
    .unwrap();
    assert_eq!(
        UiInput::node_at(Position::new(0, 0), &tree, &rects),
        Some(UiNodeId(1))
    );
}

#[test]
fn popup_builder_error_rolls_back_both_rectangles_and_handlers() {
    let tree = tree(
        r#"
        local ok=pcall(function()
            editor.popup({position={x=1,y=1}},function()
                editor.create_button({},function() end)
                editor.register_command('popup.temporary',function() end)
                error('abort popup')
            end)
        end)
        assert(not ok)
        editor.register_command('popup.temporary',function() end)
        editor.create_text('survived')
    "#,
    );
    assert!(tree.top_popup().is_none());
    assert_eq!(tree.nodes().count(), 1);
}

#[test]
fn reentrant_lua_z_index_validation_does_not_borrow_the_ui_queue() {
    let tree = tree(
        r#"
        local options=setmetatable({}, {__index=function(_,key)
            if key=='z_index' then editor.create_text('nested'); return 7 end
        end})
        editor.create_text('outer',options)
    "#,
    );
    assert_eq!(tree.nodes().count(), 2);
    assert_eq!(tree.node(UiNodeId(2)).unwrap().z_index, 7);
}

#[test]
fn positioned_elements_handle_empty_and_extreme_viewports() {
    let tree = tree(
        "editor.create_text('x',{root=true,position={x=-2147483648,y=2147483647},width=65535,height=65535})",
    );
    for root in [
        Rect::new(0, 0, 0, 0),
        Rect::new(65535, 65535, 1, 1),
        Rect::new(5, 7, 2, 1),
    ] {
        let rectangles = UiLayoutEngine::new().compute(&tree, root);
        if let Some(area) = rectangles.get(&UiNodeId(1)) {
            assert!(area.x >= root.x && area.y >= root.y);
            assert!(area.right() <= root.right() && area.bottom() <= root.bottom());
        }
    }
}
