use super::{
    new_document_tests::pump,
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::{
    app::App,
    contracts::{UiColor, UiContent, UiNodeId, UiParent},
};

fn setup() -> App {
    App::with_source(include_str!("tabs_control.lua")).unwrap()
}

fn tab_row(app: &App, title: &str) -> UiNodeId {
    let Some(UiParent::Node(row)) = app.ui_tree.parent(button(app, title)) else {
        panic!("Tab button must belong to its masked row")
    };
    row
}

#[test]
fn arbitrary_content_is_built_once_and_keeps_its_state_when_switching() {
    let mut app = setup();
    assert_eq!(app.workspace.documents().count(), 0);
    let body = caption(&app, "Tools body");
    let counter = caption(&app, "Count 0");
    let id = button(&app, "Count 0");
    click(&mut app, id, 100, 20);
    assert_eq!(caption(&app, "Count 1"), counter);
    let settings = button(&app, " Settings ");
    click(&mut app, settings, 100, 20);
    let rects = frame(&mut app, 100, 20);
    assert!(!rects.contains_key(&body));
    assert!(rects.contains_key(&caption(&app, "Nested content")));
    let tools = button(&app, " Tools ");
    click(&mut app, tools, 100, 20);
    assert!(frame(&mut app, 100, 20).contains_key(&body));
    click(&mut app, id, 100, 20);
    assert_eq!(caption(&app, "Count 2"), counter);
    run(&mut app, "test.inspect");
    caption(&app, "Verified 3");
}

#[test]
fn shared_and_per_tab_styles_combine_for_active_and_inactive_tabs() {
    let mut app = setup();
    let tools = tab_row(&app, " Tools ");
    let settings = tab_row(&app, " Settings ");
    let style = &app.ui_tree.node(tools).unwrap().style;
    assert_eq!(style.foreground, Some(UiColor::Rgb(200, 210, 220)));
    assert_eq!(style.background, Some(UiColor::Rgb(50, 60, 70)));
    assert!(style.bold);
    let body = caption(&app, "Tools body");
    let Some(UiParent::Node(content)) = app.ui_tree.parent(body) else {
        panic!()
    };
    assert_eq!(
        app.ui_tree.node(content).unwrap().style.background,
        Some(UiColor::Rgb(7, 8, 9))
    );
    let settings_button = button(&app, " Settings ");
    click(&mut app, settings_button, 100, 20);
    let style = &app.ui_tree.node(tools).unwrap().style;
    assert_eq!(style.background, Some(UiColor::Rgb(20, 30, 40)));
    assert!(!style.bold);
    let style = &app.ui_tree.node(settings).unwrap().style;
    assert_eq!(style.foreground, Some(UiColor::Rgb(110, 120, 130)));
    assert_eq!(style.background, Some(UiColor::Rgb(50, 60, 70)));
}

#[test]
fn close_requests_do_not_delete_content_until_the_owner_removes_it() {
    let mut app = setup();
    let tools = tab_row(&app, " Tools ");
    let cross = app.ui_tree.children(tools).unwrap()[1];
    let body = caption(&app, "Tools body");
    click(&mut app, cross, 100, 20);
    caption(&app, "Close requested 1");
    assert!(frame(&mut app, 100, 20).contains_key(&body));
    let pinned = tab_row(&app, " Pinned ");
    assert_eq!(app.ui_tree.children(pinned).unwrap().len(), 1);
    run(&mut app, "test.remove");
    caption(&app, "Removed and added");
    assert!(app.ui_tree.node(body).is_none());
    assert!(app.ui_tree.node(tools).is_none());
    assert!(frame(&mut app, 100, 20).contains_key(&caption(&app, "Added later")));
    assert_eq!(app.workspace.documents().count(), 0);
}

#[test]
fn programmatic_reorder_and_rename_preserve_content_and_cycle_order() {
    let mut app = setup();
    let tools = tab_row(&app, " Tools ");
    let settings = tab_row(&app, " Settings ");
    let body = caption(&app, "Nested content");
    run(&mut app, "test.move");
    caption(&app, "Order verified");
    assert_eq!(tab_row(&app, " Preferences "), settings);
    let Some(UiParent::Node(list)) = app.ui_tree.parent(settings) else {
        panic!()
    };
    assert_eq!(
        &app.ui_tree.children(list).unwrap()[..2],
        &[settings, tools]
    );
    assert!(app.ui_tree.node(body).is_some());
}

#[test]
fn removing_a_tab_or_destroying_the_control_closes_its_overflow_popup() {
    let mut app = setup();
    frame(&mut app, 20, 12);
    let overflow = button(&app, "▾");
    click(&mut app, overflow, 20, 12);
    assert!(app.ui_tree.top_popup().is_some());
    run(&mut app, "test.popup_remove");
    assert!(app.ui_tree.top_popup().is_none());
    let overflow = button(&app, "▾");
    click(&mut app, overflow, 12, 12);
    assert!(app.ui_tree.top_popup().is_some());
    run(&mut app, "test.destroy");
    caption(&app, "Destroyed");
    assert!(app.ui_tree.top_popup().is_none());
    assert_eq!(app.ui_tree.nodes().count(), 1);
    assert!(app.plugins_system.layout_views().is_empty());
    pump(&mut app);
}

#[test]
fn multiple_controls_have_independent_selection_and_close_behaviour() {
    let mut app = App::with_source(
        r#"
        editor.row({region='center',height='fill'},function()
            local left=editor.tabs({width='fill'})
            left:add({title='Left A'},function() editor.create_text('Left A body') end)
            left:add({title='Left B',select=false},function() editor.create_text('Left B body') end)
            local right=editor.tabs({width='fill'})
            right:add({title='Right A'},function() editor.create_text('Right A body') end)
            right:add({title='Right B',select=false},function() editor.create_text('Right B body') end)
        end)
        "#,
    )
    .unwrap();
    let left = button(&app, " Left B ");
    click(&mut app, left, 100, 20);
    let rects = frame(&mut app, 100, 20);
    assert!(rects.contains_key(&caption(&app, "Left B body")));
    assert!(rects.contains_key(&caption(&app, "Right A body")));
    assert!(!rects.contains_key(&caption(&app, "Right B body")));
    let row = tab_row(&app, " Right A ");
    let cross = app.ui_tree.children(row).unwrap()[1];
    click(&mut app, cross, 100, 20);
    let rects = frame(&mut app, 100, 20);
    assert!(rects.contains_key(&caption(&app, "Left B body")));
    assert!(rects.contains_key(&caption(&app, "Right B body")));
    assert!(!app.ui_tree.nodes().any(|node| matches!(&node.content,
        UiContent::Text {text,..} if text == "Right A body")));
    assert_eq!(app.workspace.documents().count(), 0);
}

#[test]
fn failed_body_and_foreign_handles_do_not_change_the_controls() {
    let app = App::with_source(
        r#"
        local tabs=editor.tabs({region='center'})
        local first=tabs:add({title='First'},function() editor.create_text('Kept') end)
        local ok=pcall(function()
            tabs:add({title='Broken'},function()
                editor.create_text('Uncommitted content')
                error('Plugin body failed')
            end)
        end)
        assert(not ok and #tabs:items()==1 and tabs:active()==first)
        local other=editor.tabs({region='right',width=30})
        local foreign=other:add({title='Other'},function() editor.create_text('Other body') end)
        assert(not tabs:select(foreign) and not tabs:remove(foreign))
        assert(not tabs:close(foreign) and not tabs:move(foreign,1))
        assert(not tabs:set_title(foreign,'Wrong owner'))
        local called=0
        local own=tabs:add({title='Custom close',on_close=function() called=called+1 end},function()
            editor.create_text('Custom body')
        end)
        assert(tabs:close(own) and called==1 and #tabs:items()==2)
        assert(tabs:remove(own))
        tabs:add({title='After failure',select=false},function() editor.create_text('Still usable') end)
        assert(#tabs:items()==2 and tabs:active()==first)
        "#,
    )
    .unwrap();
    caption(&app, "Kept");
    caption(&app, "Other body");
    caption(&app, "Still usable");
    assert!(!app.ui_tree.nodes().any(|node| matches!(&node.content,
        UiContent::Text {text,..} if text == "Uncommitted content" || text == "Custom body")));
}
