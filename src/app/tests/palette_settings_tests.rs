use super::{
    delimiter_tests::{rendered_color, setup},
    new_document_tests::{edit, pump},
    tab_overflow_tests::{button, caption, click, frame, run},
    text_input_tests::{click_control, key, replace},
};
use crate::{
    app::App,
    contracts::{UiColor, UiContent, UiNodeId, UiParent},
    plugin_preferences::PreferenceValue,
    tui::popups::PopupInput,
};
use crossterm::event::{KeyCode, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, style::Color};

fn open(app: &mut App) {
    let id = button(app, " {} ");
    click(app, id, 100, 30);
    caption(app, "Syntax Delimiters — Settings");
}
fn row(app: &App, index: usize) -> UiNodeId {
    let root = app.ui_tree.top_popup().unwrap();
    let label = app
        .ui_tree
        .nodes()
        .find(|node| {
            app.ui_tree.is_descendant(node.id, root)
                && matches!(&node.content,UiContent::Text{text,..} if text==&format!("{index}."))
        })
        .unwrap();
    let UiParent::Node(row) = app.ui_tree.parent(label.id).unwrap() else {
        panic!("Palette row expected")
    };
    row
}
fn action(app: &App, index: usize, title: &str) -> Option<UiNodeId> {
    let root = row(app, index);
    app.ui_tree.nodes().find_map(|node| {
        if !app.ui_tree.is_descendant(node.id, root)
            || !matches!(&node.content,UiContent::Text{text,..} if text==title)
        {
            return None;
        }
        let UiParent::Node(parent) = app.ui_tree.parent(node.id)? else {
            return None;
        };
        matches!(app.ui_tree.node(parent)?.content, UiContent::Button { .. }).then_some(parent)
    })
}
fn field(app: &App, index: usize) -> UiNodeId {
    app.ui_tree
        .children(row(app, index))
        .unwrap()
        .iter()
        .copied()
        .find(|id| {
            matches!(
                app.ui_tree.node(*id).unwrap().content,
                UiContent::TextInput { .. }
            )
        })
        .unwrap()
}
fn value(app: &App, index: usize) -> String {
    let UiContent::TextInput { text, .. } = &app.ui_tree.node(field(app, index)).unwrap().content
    else {
        panic!("Input expected")
    };
    text.clone()
}
fn preview(app: &App, index: usize) -> UiNodeId {
    app.ui_tree
        .children(row(app, index))
        .unwrap()
        .iter()
        .copied()
        .find(|id| {
            let node = app.ui_tree.node(*id).unwrap();
            node.style.background.is_some()
                && matches!(&node.content,UiContent::Text{text,..} if text=="    ")
        })
        .unwrap()
}
fn script(app: &mut App, source: &str) {
    app.plugins_system.execute_test_script(source).unwrap();
    pump(app);
}
fn focus(app: &mut App, router: &mut PopupInput, index: usize) {
    let id = field(app, index);
    click_control(app, router, id);
}
fn caption_if_present(app: &App, text: &str) -> Option<UiNodeId> {
    app.ui_tree.nodes().find_map(|node| {
        matches!(&node.content,UiContent::Text{text:value,..} if value==text).then_some(node.id)
    })
}

#[test]
fn palette_settings_show_inline_inputs_and_render_actual_preview_backgrounds() {
    let (_fixture, mut app, _, _) = setup(false);
    open(&mut app);
    caption(&app, "6 colors");
    caption(&app, "Default palette");
    for index in 1..=6 {
        assert!(action(&app, index, "Edit").is_none());
        assert!(action(&app, index, "Remove").is_some());
        field(&app, index);
    }
    assert_eq!(value(&app, 1), "#FFD166");
    let first = preview(&app, 1);
    assert_eq!(
        app.ui_tree.node(first).unwrap().style.background,
        Some(UiColor::Rgb(255, 209, 102))
    );
    let rectangles = frame(&mut app, 100, 30);
    let editors = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_editors(
                frame,
                &app.ui_tree,
                &rectangles,
                Default::default(),
                &editors,
            )
        })
        .unwrap();
    let area = rectangles[&first];
    assert_eq!(
        terminal.backend().buffer()[(area.x, area.y)].bg,
        Color::Rgb(255, 209, 102)
    );
    assert_eq!(app.workspace.documents().count(), 1);
}

#[test]
fn inline_color_commit_updates_preview_preferences_and_document_without_opening_another_window() {
    let (fixture, mut app, view, doc) = setup(false);
    edit(&mut app, "{}()");
    let version = app.workspace.document(doc).unwrap().version();
    open(&mut app);
    let window = app.ui_tree.top_popup();
    let mut router = PopupInput::default();
    focus(&mut app, &mut router, 1);
    replace(&mut app, &mut router, "#123456");
    assert_eq!(
        app.ui_tree.node(preview(&app, 1)).unwrap().style.background,
        Some(UiColor::Rgb(18, 52, 86))
    );
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.ui_tree.top_popup(), window);
    caption(&app, "Custom palette");
    assert_eq!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette"),
        Some(&PreferenceValue::Text(
            "#123456, #62D9FF, #FF7FC8, #9DE36F, #BDA2FF, #FF9E64".into()
        ))
    );
    let close = button(&app, "Close");
    click_control(&mut app, &mut router, close);
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(18, 52, 86));
    assert_eq!(rendered_color(&mut app, view, 2), Color::Rgb(98, 217, 255));
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
}

#[test]
fn blur_saves_valid_color_and_clicking_remove_still_removes_the_requested_row() {
    let (fixture, mut app, _, _) = setup(false);
    open(&mut app);
    let mut router = PopupInput::default();
    focus(&mut app, &mut router, 1);
    replace(&mut app, &mut router, "#112233");
    let remove = action(&app, 2, "Remove").unwrap();
    click_control(&mut app, &mut router, remove);
    caption(&app, "5 colors");
    assert_eq!(value(&app, 1), "#112233");
    assert_eq!(value(&app, 2), "#FF7FC8");
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_some()
    );
}

#[test]
fn adding_removing_and_resetting_palette_work_without_input_dialogs() {
    let (fixture, mut app, _, _) = setup(false);
    open(&mut app);
    let window = app.ui_tree.top_popup();
    let add = button(&app, "Add color");
    click(&mut app, add, 100, 30);
    assert_eq!(app.ui_tree.top_popup(), window);
    caption(&app, "7 colors");
    assert_eq!(value(&app, 7), "#FFFFFF");
    let remove = action(&app, 7, "Remove").unwrap();
    click(&mut app, remove, 100, 30);
    caption(&app, "6 colors");
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
    let remove = action(&app, 2, "Remove").unwrap();
    click(&mut app, remove, 100, 30);
    caption(&app, "5 colors");
    assert_eq!(value(&app, 2), "#FF7FC8");
    let reset = button(&app, "Reset palette");
    click(&mut app, reset, 100, 30);
    caption(&app, "6 colors");
    caption(&app, "Default palette");
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
}

#[test]
fn invalid_inline_color_is_rejected_and_escape_restores_saved_value() {
    let (fixture, mut app, _, _) = setup(false);
    open(&mut app);
    let window = app.ui_tree.top_popup();
    let mut router = PopupInput::default();
    focus(&mut app, &mut router, 1);
    replace(&mut app, &mut router, "#GGGGGG");
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::NONE);
    caption(&app, "Enter one color in #RRGGBB format.");
    assert_eq!(value(&app, 1), "#GGGGGG");
    assert_eq!(app.ui_tree.top_popup(), window);
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
    key(&mut app, &mut router, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(value(&app, 1), "#FFD166");
    assert_eq!(
        app.ui_tree.node(preview(&app, 1)).unwrap().style.background,
        Some(UiColor::Rgb(255, 209, 102))
    );
    focus(&mut app, &mut router, 1);
    replace(&mut app, &mut router, "#000000");
    key(&mut app, &mut router, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(value(&app, 1), "#FFD166");
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
}

#[test]
fn last_color_has_no_remove_button_and_long_palettes_can_be_paged() {
    let (_fixture, mut app, _, _) = setup(false);
    script(
        &mut app,
        "editor.plugins.set_setting('syntax_delimiters','palette','#102030');editor.plugins.require('syntax_delimiters').refresh()",
    );
    open(&mut app);
    caption(&app, "1 color");
    assert!(action(&app, 1, "Remove").is_none());
    let close = button(&app, "Close");
    click(&mut app, close, 100, 30);
    let palette = (1..=20)
        .map(|index| format!("#{index:02X}2233"))
        .collect::<Vec<_>>()
        .join(", ");
    script(
        &mut app,
        &format!(
            "editor.plugins.set_setting('syntax_delimiters','palette','{palette}');editor.plugins.require('syntax_delimiters').refresh()"
        ),
    );
    open(&mut app);
    caption(&app, "20 colors");
    let next = button(&app, "Next >");
    click(&mut app, next, 100, 30);
    assert!(caption_if_present(&app, "1.").is_none());
    let add = button(&app, "Add color");
    click(&mut app, add, 100, 30);
    caption(&app, "21 colors");
    assert_eq!(value(&app, 21), "#FFFFFF");
    let remove = action(&app, 21, "Remove").unwrap();
    click(&mut app, remove, 100, 30);
    caption(&app, "20 colors");
    assert!(action(&app, 20, "Remove").is_some());
}

#[test]
fn plugins_settings_entry_uses_custom_factory_and_destroy_removes_all_fields() {
    let (_fixture, mut app, _, _) = setup(false);
    run(&mut app, "app.plugins");
    frame(&mut app, 100, 30);
    let settings = app
        .ui_tree
        .nodes()
        .find_map(|node| {
            if !matches!(&node.content,UiContent::Text{text,..} if text=="Settings") {
                return None;
            }
            let UiParent::Node(parent) = app.ui_tree.parent(node.id)? else {
                return None;
            };
            matches!(app.ui_tree.node(parent)?.content, UiContent::Button { .. }).then_some(parent)
        })
        .unwrap();
    click(&mut app, settings, 100, 30);
    field(&app, 1);
    script(
        &mut app,
        "editor.plugins.require('syntax_delimiters').destroy()",
    );
    assert!(caption_if_present(&app, "Syntax Delimiters — Settings").is_none());
    assert!(
        !app.ui_tree
            .nodes()
            .any(|node| matches!(node.content, UiContent::TextInput { .. }))
    );
    caption(&app, "Settings");
}

#[test]
fn failed_inline_save_keeps_actual_palette_and_shows_error_in_the_same_window() {
    let (fixture, mut app, _, _) = setup(false);
    let path = fixture.file_system.plugin_prefs_path();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    open(&mut app);
    let window = app.ui_tree.top_popup();
    let mut router = PopupInput::default();
    focus(&mut app, &mut router, 1);
    replace(&mut app, &mut router, "#123456");
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.ui_tree.nodes().any(
        |node| matches!(&node.content,UiContent::Text{text,..} if text.starts_with("Save failed:"))
    ));
    assert_eq!(app.ui_tree.top_popup(), window);
    assert_eq!(
        app.ui_tree.node(preview(&app, 1)).unwrap().style.background,
        Some(UiColor::Rgb(255, 209, 102))
    );
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
}

#[test]
fn scrolling_to_another_palette_page_commits_the_current_valid_field() {
    let (fixture, mut app, _, _) = setup(false);
    let palette = (1..=20)
        .map(|index| format!("#{index:02X}2233"))
        .collect::<Vec<_>>()
        .join(", ");
    script(
        &mut app,
        &format!(
            "editor.plugins.set_setting('syntax_delimiters','palette','{palette}');editor.plugins.require('syntax_delimiters').refresh()"
        ),
    );
    open(&mut app);
    let mut router = PopupInput::default();
    focus(&mut app, &mut router, 1);
    replace(&mut app, &mut router, "#ABCDEF");
    let rectangles = frame(&mut app, 100, 30);
    let area = rectangles[&field(&app, 1)];
    super::text_input_tests::event(
        &mut app,
        &mut router,
        crossterm::event::Event::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::ScrollDown,
            column: area.x,
            row: area.y,
            modifiers: KeyModifiers::NONE,
        }),
    );
    assert!(caption_if_present(&app, "1.").is_none());
    assert!(
        matches!(fixture.preferences.borrow().get("syntax_delimiters.palette"),Some(PreferenceValue::Text(value)) if value.starts_with("#ABCDEF, "))
    );
}
