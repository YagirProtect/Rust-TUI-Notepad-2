use super::{new_document_tests::pump, tab_overflow_tests::frame};
use crate::{app::App, contracts::UiContent};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn setup(handler: &str) -> App {
    let source = format!(
        r#"
        owner=editor.create_text('Owner',{{region='bottom'}})
        view=editor.create_editor({{region='center',width='fill',height='fill'}})
        calls=0
        editor.on_editor_input(owner,function(input) calls=calls+1; {handler} end)
    "#
    );
    App::with_source(&source).unwrap()
}
fn press(app: &mut App, code: KeyCode) {
    let rectangles = frame(app, 100, 30);
    app.handle_editor_key(KeyEvent::new(code, KeyModifiers::NONE), &rectangles);
    pump(app);
}
fn text(app: &App) -> String {
    app.workspace.documents().next().unwrap().text().join("\n")
}

#[test]
fn plugin_input_transform_applies_text_and_final_cursor_in_one_transaction() {
    let mut app = setup(
        "return {edits={{start=input.selection_start,['end']=input.selection_end,text='abc'}},anchor=1,head=1}",
    );
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(text(&app), "abc");
    assert_eq!(
        app.editor_controls
            .active_state(&app.workspace)
            .unwrap()
            .position,
        1
    );
    assert_eq!(app.workspace.documents().next().unwrap().version(), 1);
}

#[test]
fn invalid_edits_or_cursor_and_callback_errors_fall_back_without_partial_mutations() {
    for handler in [
        "return {edits={{start=0,['end']=0,text='abc'}},anchor=99,head=99}",
        "return {edits={{start=0,['end']=0,text='abc'},{start=0,['end']=99,text='bad'}},anchor=0,head=0}",
        "editor.create_text('Leak'); error('failure')",
        "return {edits='bad',anchor=0,head=0}",
    ] {
        let mut app = setup(handler);
        press(&mut app, KeyCode::Char('x'));
        assert_eq!(text(&app), "x");
        assert_eq!(app.workspace.documents().next().unwrap().version(), 1);
        assert!(
            !app.ui_tree
                .nodes()
                .any(|node| matches!(&node.content,UiContent::Text{text,..} if text=="Leak"))
        );
    }
}

#[test]
fn removing_owner_unsubscribes_and_paste_and_modified_keys_bypass_hooks() {
    let mut app = setup("return nil");
    let rectangles = frame(&mut app, 100, 30);
    app.editor_controls
        .handle_paste("paste{", &mut app.workspace, &rectangles);
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
        &rectangles,
    );
    app.plugins_system
        .execute_test_script("assert(calls==0)")
        .unwrap();
    press(&mut app, KeyCode::Char('x'));
    app.plugins_system
        .execute_test_script("assert(calls==1); editor.remove(owner)")
        .unwrap();
    pump(&mut app);
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(text(&app), "paste{xy");
    app.plugins_system
        .execute_test_script("assert(calls==1)")
        .unwrap();
}

#[test]
fn generated_editors_do_not_offer_input_to_plugins() {
    let mut app = App::with_source(
        r#"
        owner=editor.create_text('Owner',{region='bottom'})
        editor.create_generated_editor({region='center',width='fill',height='fill'})
        calls=0
        editor.on_editor_input(owner,function() calls=calls+1 end)
    "#,
    )
    .unwrap();
    press(&mut app, KeyCode::Char('{'));
    press(&mut app, KeyCode::Enter);
    assert_eq!(text(&app), "");
    app.plugins_system
        .execute_test_script("assert(calls==0)")
        .unwrap();
}

#[test]
fn failed_container_rolls_back_its_input_handler() {
    let mut app = App::with_source(
        r#"
        calls=0
        assert(not pcall(function()
            editor.row({region='bottom'},function(owner)
                editor.on_editor_input(owner,function() calls=calls+1 end)
                error('rollback')
            end)
        end))
        editor.create_editor({region='center',width='fill',height='fill'})
    "#,
    )
    .unwrap();
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(text(&app), "x");
    app.plugins_system
        .execute_test_script("assert(calls==0)")
        .unwrap();
}
