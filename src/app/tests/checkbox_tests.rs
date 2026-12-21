use super::{
    new_document_tests::pump,
    tab_overflow_tests::{button, caption, click, frame},
};
use crate::{app::App, tui::popups::PopupInput};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

#[test]
fn checkbox_toggles_by_keyboard_and_mouse_through_the_same_callback() {
    let mut app = App::with_source(
        r#"
        editor.window({title='Options'},function()
            local result=editor.create_text('Value false')
            editor.checkbox({text='Enabled'},function(value)
                editor.set_text(result,'Value '..tostring(value))
            end)
        end)
    "#,
    )
    .unwrap();
    let rects = frame(&mut app, 80, 24);
    let event = PopupInput::default().handle_event(
        &Event::Key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE)),
        &mut app.ui_tree,
        &rects,
    );
    app.plugins_system.handle_ui_event(&event.action.unwrap());
    pump(&mut app);
    caption(&app, "Value true");
    let check = button(&app, "[x] Enabled");
    click(&mut app, check, 80, 24);
    caption(&app, "[ ] Enabled");
    caption(&app, "Value false");
}

#[test]
fn programmatic_updates_are_silent_and_the_change_callback_can_veto_a_toggle() {
    let mut app = App::with_source(
        r#"
        local calls=0
        local status=editor.create_text('Calls 0',{region='bottom'})
        local check=editor.checkbox({text='Keep enabled',region='center'},function(value)
            calls=calls+1
            assert(value==false)
            editor.set_text(status,'Calls '..calls)
            return false
        end)
        check:set_checked(true)
        assert(check:checked() and calls==0)
    "#,
    )
    .unwrap();
    let check = button(&app, "[x] Keep enabled");
    click(&mut app, check, 80, 24);
    caption(&app, "Calls 1");
    caption(&app, "[x] Keep enabled");
}

#[test]
fn failed_change_callback_keeps_the_previous_checkbox_state() {
    let mut app = App::with_source(
        r#"
        editor.checkbox({text='Unchanged',region='center'},function()
            editor.create_text('Rolled back')
            error('Change rejected')
        end)
    "#,
    )
    .unwrap();
    let check = button(&app, "[ ] Unchanged");
    click(&mut app, check, 80, 24);
    caption(&app, "[ ] Unchanged");
    assert!(!app.ui_tree.nodes().any(|node| matches!(&node.content,
        crate::contracts::UiContent::Text {text,..} if text=="Rolled back")));
}
