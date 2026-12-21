use super::{
    new_document_tests::{edit, pump, temporary, with_tabs},
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::{
    app::App,
    contracts::{EditorSnapshot, UiNodeId},
    platform::FileDialogChoice,
};
use ratatui::{Terminal, backend::TestBackend, style::Color};

fn install(app: &mut App) {
    app.plugins_system
        .execute_test_script(include_str!("../../../plugins/syntax/plugin.lua"))
        .unwrap();
    pump(app);
}
fn language(app: &App, doc: u64, expected: &str, manual: bool) {
    app.plugins_system.execute_test_script(&format!("local language, manual = editor.plugins.require('syntax').get_language({doc}); assert(language == '{expected}' and manual == {manual})")).unwrap();
}
fn set_language(app: &mut App, doc: u64, mode: &str) {
    app.plugins_system
        .execute_test_script(&format!(
            "editor.plugins.require('syntax').set_language({doc}, '{mode}')"
        ))
        .unwrap();
    pump(app);
}
fn snapshot(app: &mut App, view: UiNodeId) -> EditorSnapshot {
    let rectangles = frame(app, 100, 30);
    app.editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true)
        .remove(&view)
        .unwrap()
}

#[test]
fn plugin_attaches_to_existing_documents_and_menu_changes_language_without_editing_text() {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, "fn main() { let x = 42; }");
    let version = app.workspace.document(doc).unwrap().version();
    install(&mut app);
    language(&app, doc, "text", false);
    app.plugins_system
        .execute_test_script(&format!(
            "assert(not pcall(editor.plugins.require('syntax').set_language, {doc}, 1))"
        ))
        .unwrap();
    assert!(snapshot(&mut app, view).decorations.is_empty());
    let id = button(&app, " Plain Text ");
    click(&mut app, id, 100, 30);
    let root = app.ui_tree.top_popup().unwrap();
    for name in [
        "Auto Detect",
        "Rust (.rs)",
        "C# (.cs)",
        "YAML (.yaml)",
        "INI (.ini)",
        "Lua (.lua)",
        "JavaScript (.js)",
        "HTML (.html)",
        "TOML (.toml)",
        "JSON (.json)",
        "C (.c)",
        "PHP (.php)",
        "Plain Text",
    ] {
        assert!(
            app.ui_tree
                .is_descendant(caption(&app, &format!("  {name}")), root)
        );
    }
    let item = button(&app, "  Rust (.rs)");
    click(&mut app, item, 100, 30);
    language(&app, doc, "rs", true);
    assert!(app.ui_tree.top_popup().is_none());
    assert_eq!(button(&app, " Rust "), id);
    let spans = snapshot(&mut app, view).decorations;
    assert!(
        spans
            .iter()
            .any(|span| span.row == 0 && span.start_column == 0 && span.end_column == 2)
    );
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    set_language(&mut app, doc, "text");
    assert!(snapshot(&mut app, view).decorations.is_empty());
    set_language(&mut app, doc, "rs");
    assert!(!snapshot(&mut app, view).decorations.is_empty());
    // Selecting a language must not create Undo entries.
    run(&mut app, "editor.undo");
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
    assert!(snapshot(&mut app, view).decorations.is_empty());
    run(&mut app, "editor.redo");
    assert!(!snapshot(&mut app, view).decorations.is_empty());
}

#[test]
fn language_is_detected_on_open_and_save_as_respects_manual_override() {
    let path = temporary("syntax.RS");
    let lua = temporary("syntax.lua");
    let json = temporary("syntax.json");
    std::fs::write(&path, "pub fn main() {}\n").unwrap();
    let (mut app, _, _, _) = with_tabs(vec![
        FileDialogChoice::Selected(path.clone()),
        FileDialogChoice::Selected(lua.clone()),
        FileDialogChoice::Selected(json.clone()),
    ]);
    install(&mut app);
    run(&mut app, "file.open");
    let state = app.editor_controls.active_state(&app.workspace).unwrap();
    let doc = state.document_id;
    language(&app, doc, "rs", false);
    assert!(!snapshot(&mut app, state.view).decorations.is_empty());
    run(&mut app, "file.save_as");
    language(&app, doc, "lua", false);
    set_language(&mut app, doc, "cs");
    run(&mut app, "file.save_as");
    language(&app, doc, "cs", true);
    set_language(&mut app, doc, "auto");
    language(&app, doc, "json", false);
    for path in [path, lua, json] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn new_document_detects_language_on_first_save_and_tabs_keep_independent_choices() {
    let path = temporary("first-save.lua");
    let (mut app, first, doc, _) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    install(&mut app);
    edit(&mut app, "local value = 42");
    run(&mut app, "file.save");
    language(&app, doc, "lua", false);
    assert!(!snapshot(&mut app, first).decorations.is_empty());
    run(&mut app, "file.new");
    let other = app
        .editor_controls
        .active_state(&app.workspace)
        .unwrap()
        .document_id;
    language(&app, other, "text", false);
    set_language(&mut app, other, "rs");
    run(&mut app, "tabs.previous");
    language(&app, doc, "lua", false);
    caption(&app, " Lua ");
    run(&mut app, "tabs.next");
    language(&app, other, "rs", true);
    caption(&app, " Rust ");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn renderer_colors_unicode_and_tabs_and_selection_takes_priority() {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    install(&mut app);
    edit(&mut app, "🦀\tlet value = 42;");
    set_language(&mut app, doc, "rs");
    let rectangles = frame(&mut app, 100, 30);
    let editors = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
    let keyword = editors[&view]
        .decorations
        .iter()
        .find(|span| span.start_column == 4)
        .unwrap();
    assert_eq!(keyword.end_column, 7);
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
    let area = rectangles[&view];
    assert_eq!(
        terminal.backend().buffer()[(4, area.y)].fg,
        Color::Rgb(198, 145, 225)
    );
    run(&mut app, "editor.select_all");
    let rectangles = frame(&mut app, 100, 30);
    let editors = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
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
    let cell = &terminal.backend().buffer()[(4, area.y)];
    assert_eq!(cell.fg, Color::Rgb(255, 255, 255));
    assert_eq!(cell.bg, Color::Rgb(55, 95, 155));
}

#[test]
fn cursor_motion_does_not_reparse_or_read_the_document() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let (mut app, _, doc, _) = with_tabs(vec![]);
    install(&mut app);
    edit(&mut app, "let value = 42;");
    set_language(&mut app, doc, "rs");
    app.plugins_system
        .execute_test_script(
            r#"
        reads, parses = 0, 0
        local read = editor.documents.read
        editor.documents.read = function(...) reads = reads + 1; return read(...) end
        local highlighter = require('syntax.highlighter')
        local highlight = highlighter.highlight
        highlighter.highlight = function(...) parses = parses + 1; return highlight(...) end
    "#,
        )
        .unwrap();
    let rectangles = frame(&mut app, 100, 30);
    for _ in 0..4 {
        app.editor_controls.handle_key(
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            &mut app.workspace,
            &rectangles,
        );
        pump(&mut app);
    }
    app.plugins_system
        .execute_test_script("assert(reads == 0 and parses == 0)")
        .unwrap();
    edit(&mut app, "x");
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(reads == 1 and parses == 1)")
        .unwrap();
}
