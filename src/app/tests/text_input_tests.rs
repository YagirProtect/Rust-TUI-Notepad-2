use super::{new_document_tests::pump, tab_overflow_tests::frame};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId},
    tui::popups::PopupInput,
};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::{Terminal, backend::TestBackend};

pub(super) fn event(app: &mut App, router: &mut PopupInput, event: Event) {
    let rectangles = frame(app, 100, 30);
    let result = router.handle_event(&event, &mut app.ui_tree, &rectangles);
    assert!(result.consumed);
    if let Some(action) = result.action {
        app.plugins_system.handle_ui_event(&action);
    }
    if result.closed {
        app.sync_ui_controls();
    }
    pump(app);
}
pub(super) fn click_control(app: &mut App, router: &mut PopupInput, id: UiNodeId) {
    let rectangles = frame(app, 100, 30);
    let area = rectangles[&id];
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        event(
            app,
            router,
            Event::Mouse(MouseEvent {
                kind,
                column: area.x,
                row: area.y,
                modifiers: KeyModifiers::NONE,
            }),
        );
    }
}
pub(super) fn key(app: &mut App, router: &mut PopupInput, code: KeyCode, modifiers: KeyModifiers) {
    event(app, router, Event::Key(KeyEvent::new(code, modifiers)));
}
pub(super) fn replace(app: &mut App, router: &mut PopupInput, value: &str) {
    key(app, router, KeyCode::Char('a'), KeyModifiers::CONTROL);
    event(app, router, Event::Paste(value.into()));
}
fn field(app: &App, value: &str) -> UiNodeId {
    app.ui_tree
        .nodes()
        .find_map(|node| {
            matches!(&node.content,UiContent::TextInput{text,..} if text==value).then_some(node.id)
        })
        .unwrap()
}

#[test]
fn multiline_form_supports_normalized_paste_newlines_navigation_and_rendered_cursor() {
    let mut app=App::with_source(r#"
        editor.window({title='Multiline',width=24,height=9},function()
            editor.text_input({value='',multiline=true,width=8,height=3},function(value) saved=value end)
        end)
    "#).unwrap();
    let id = field(&app, "");
    let mut router = PopupInput::default();
    click_control(&mut app, &mut router, id);
    replace(&mut app, &mut router, "é🦀\r\nx\ryz");
    field(&app, "é🦀\nx\nyz");
    key(&mut app, &mut router, KeyCode::Home, KeyModifiers::NONE);
    key(&mut app, &mut router, KeyCode::Up, KeyModifiers::NONE);
    assert!(matches!(
        app.ui_tree.node(id).unwrap().content,
        UiContent::TextInput { cursor: 3, .. }
    ));
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::CONTROL);
    field(&app, "é🦀\n\nx\nyz");
    key(&mut app, &mut router, KeyCode::End, KeyModifiers::NONE);
    key(&mut app, &mut router, KeyCode::Down, KeyModifiers::NONE);
    let rectangles = frame(&mut app, 100, 30);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer
                .render_with_interaction(frame, &app.ui_tree, &rectangles, router.state())
        })
        .unwrap();
    let cursor = terminal.get_cursor_position().unwrap();
    assert!(rectangles[&id].contains(cursor));
    // Clicking the second visible line must account for both viewport coordinates.
    let area = rectangles[&id];
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        event(
            &mut app,
            &mut router,
            Event::Mouse(MouseEvent {
                kind,
                column: area.x,
                row: area.y + 1,
                modifiers: KeyModifiers::NONE,
            }),
        );
    }
    assert!(matches!(
        app.ui_tree.node(id).unwrap().content,
        UiContent::TextInput { cursor: 4, .. }
    ));
    key(&mut app, &mut router, KeyCode::Tab, KeyModifiers::NONE);
    app.plugins_system
        .execute_test_script("assert(saved=='é🦀\\n\\nx\\nyz')")
        .unwrap();
    assert_eq!(app.workspace.documents().count(), 0);
}

#[test]
fn text_field_double_click_selects_the_word_and_typing_replaces_it() {
    let mut app = App::with_source(
        r#"
        editor.window({title='Words',width=30,height=7},function()
            editor.text_input({value='hello Привет tail',width='fill'})
        end)
    "#,
    )
    .unwrap();
    let mut router = PopupInput::default();
    let id = field(&app, "hello Привет tail");
    let rectangles = frame(&mut app, 100, 30);
    let area = rectangles[&id];
    for _ in 0..2 {
        for kind in [
            MouseEventKind::Down(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),
        ] {
            event(
                &mut app,
                &mut router,
                Event::Mouse(MouseEvent {
                    kind,
                    column: area.x + 8,
                    row: area.y,
                    modifiers: KeyModifiers::NONE,
                }),
            );
        }
    }
    assert!(matches!(
        app.ui_tree.node(id).unwrap().content,
        UiContent::TextInput {
            cursor: 12,
            anchor: 6,
            ..
        }
    ));
    event(&mut app, &mut router, Event::Paste("word".into()));
    field(&app, "hello word tail");
}

#[test]
fn multiline_field_renders_selected_empty_lines_tabs_and_wide_characters_inside_its_viewport() {
    let mut app = App::with_source(
        r#"
        editor.window({title='Selection',width=24,height=9},function()
            editor.text_input({value='é🦀\n\n\t界x\nend',multiline=true,width=8,height=3})
        end)
    "#,
    )
    .unwrap();
    let mut router = PopupInput::default();
    let id = field(&app, "é🦀\n\n\t界x\nend");
    click_control(&mut app, &mut router, id);
    key(
        &mut app,
        &mut router,
        KeyCode::Char('a'),
        KeyModifiers::CONTROL,
    );
    let rectangles = frame(&mut app, 100, 30);
    let area = rectangles[&id];
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer
                .render_with_interaction(frame, &app.ui_tree, &rectangles, router.state())
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(
        buffer[(area.x, area.y)].bg,
        ratatui::style::Color::Rgb(55, 95, 155)
    );
    // The backend does not receive a wide character's continuation cell separately.
    for x in (area.x..area.right()).filter(|x| *x != area.x + 5) {
        assert_eq!(
            buffer[(x, area.y + 1)].bg,
            ratatui::style::Color::Rgb(55, 95, 155)
        );
    }
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (area.x + 3, area.y + 2));
}

#[test]
fn text_input_supports_unicode_selection_cancel_commit_and_keyboard_focus() {
    let mut app=App::with_source(r#"
        commits=0
        editor.window({title='Form',width=30,height=9},function()
            first=editor.text_input({value='first',width='fill',select_on_focus=true},function(value) commits=commits+1; saved=value end)
            second=editor.text_input({value='second',width='fill'},function() end)
        end)
    "#).unwrap();
    let mut router = PopupInput::default();
    let id = field(&app, "first");
    click_control(&mut app, &mut router, id);
    replace(&mut app, &mut router, "é🦀");
    assert!(
        matches!(&app.ui_tree.node(id).unwrap().content,UiContent::TextInput{text,cursor:2,anchor:2} if text=="é🦀")
    );
    key(&mut app, &mut router, KeyCode::Left, KeyModifiers::SHIFT);
    event(&mut app, &mut router, Event::Paste("x".into()));
    field(&app, "éx");
    key(&mut app, &mut router, KeyCode::Esc, KeyModifiers::NONE);
    field(&app, "first");
    assert!(app.ui_tree.top_popup().is_some());
    click_control(&mut app, &mut router, id);
    replace(&mut app, &mut router, "saved\nvalue");
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::NONE);
    app.plugins_system
        .execute_test_script("assert(saved=='savedvalue' and commits==1)")
        .unwrap();
    assert!(app.ui_tree.top_popup().is_some());
    replace(&mut app, &mut router, "blurred");
    key(&mut app, &mut router, KeyCode::Tab, KeyModifiers::NONE);
    app.plugins_system
        .execute_test_script("assert(saved=='blurred' and commits==2)")
        .unwrap();
    assert_eq!(router.state().focused_input, Some(field(&app, "second")));
    assert_eq!(app.workspace.documents().count(), 0);
}

#[test]
fn field_mouse_cursor_and_horizontal_scrolling_stay_within_the_control() {
    let mut app = App::with_source(
        r#"
        editor.window({title='Form',width=20,height=7},function()
            local other=editor.create_button({height=1},function() end)
            editor.create_text('Other',{parent=other})
            editor.text_input({value='é🦀abcdef',width=4},function() end)
        end)
    "#,
    )
    .unwrap();
    let mut router = PopupInput::default();
    let id = field(&app, "é🦀abcdef");
    click_control(&mut app, &mut router, id);
    assert!(matches!(
        app.ui_tree.node(id).unwrap().content,
        UiContent::TextInput { cursor: 0, .. }
    ));
    key(&mut app, &mut router, KeyCode::End, KeyModifiers::NONE);
    let rectangles = frame(&mut app, 100, 30);
    let area = rectangles[&id];
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer
                .render_with_interaction(frame, &app.ui_tree, &rectangles, router.state())
        })
        .unwrap();
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (area.x + 3, area.y));
    key(
        &mut app,
        &mut router,
        KeyCode::Char('a'),
        KeyModifiers::CONTROL,
    );
    key(
        &mut app,
        &mut router,
        KeyCode::Backspace,
        KeyModifiers::NONE,
    );
    field(&app, "");
}
