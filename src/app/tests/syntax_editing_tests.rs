use super::{
    new_document_tests::{edit, pump, with_tabs},
    tab_overflow_tests::{frame, run},
};
use crate::{app::App, contracts::UiNodeId};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn setup(mode: &str) -> (App, UiNodeId, u64) {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    app.plugins_system
        .execute_test_script(include_str!("../../../plugins/syntax/plugin.lua"))
        .unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script(&format!(
            "editor.plugins.require('syntax').set_language({doc}, '{mode}')"
        ))
        .unwrap();
    pump(&mut app);
    (app, view, doc)
}
fn press(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    let rectangles = frame(app, 100, 30);
    app.handle_editor_key(KeyEvent::new(code, modifiers), &rectangles);
    pump(app);
}
fn type_text(app: &mut App, text: &str) {
    for char in text.chars() {
        press(app, KeyCode::Char(char), KeyModifiers::NONE);
    }
}
fn text(app: &App, doc: u64) -> String {
    app.workspace.document(doc).unwrap().text().join("\n")
}
fn cursor(app: &mut App) -> usize {
    app.editor_controls
        .active_state(&app.workspace)
        .unwrap()
        .position
}

#[test]
fn opening_symbols_insert_pairs_and_closing_symbols_step_over_them() {
    for (open, close) in [('{', '}'), ('(', ')'), ('[', ']'), ('"', '"'), ('\'', '\'')] {
        let (mut app, _, doc) = setup("cs");
        type_text(&mut app, &open.to_string());
        assert_eq!(text(&app, doc), format!("{open}{close}"));
        assert_eq!(cursor(&mut app), 1);
        type_text(&mut app, &close.to_string());
        assert_eq!(text(&app, doc), format!("{open}{close}"));
        assert_eq!(cursor(&mut app), 2);
        // Skipping over the closing delimiter must not create another Undo entry.
        run(&mut app, "editor.undo");
        assert_eq!(text(&app, doc), "");
        run(&mut app, "editor.redo");
        assert_eq!(text(&app, doc), format!("{open}{close}"));
    }
}

#[test]
fn enter_between_scope_braces_creates_indented_body_and_aligned_closing_line() {
    let (mut app, _, doc) = setup("cs");
    type_text(&mut app, "{");
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "{\n    \n}");
    assert_eq!(cursor(&mut app), 6);
    type_text(&mut app, "{");
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "{\n    {\n        \n    }\n}");
    assert_eq!(cursor(&mut app), 16);
    run(&mut app, "editor.undo");
    assert_eq!(text(&app, doc), "{\n    {}\n}");
}

#[test]
fn enter_copies_existing_indentation_and_preserves_tabs() {
    for (source, expected) in [
        ("    var x = 1;", "    var x = 1;\n    "),
        ("\t\tcall();", "\t\tcall();\n\t\t"),
    ] {
        let (mut app, _, doc) = setup("cs");
        edit(&mut app, source);
        press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(text(&app, doc), expected);
    }
    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "\tif (ready) {");
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "\tif (ready) {\n\t\t");
}

#[test]
fn wrapping_unicode_selection_preserves_direction_and_is_one_transaction() {
    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "я🦀");
    for _ in 0..2 {
        press(&mut app, KeyCode::Left, KeyModifiers::SHIFT);
    }
    type_text(&mut app, "(");
    assert_eq!(text(&app, doc), "(я🦀)");
    let state = app.editor_controls.active_state(&app.workspace).unwrap();
    assert_eq!(
        (state.anchor, state.position, state.selected_characters),
        (3, 1, 2)
    );
    run(&mut app, "editor.undo");
    assert_eq!(text(&app, doc), "я🦀");
}

#[test]
fn backspace_between_pair_deletes_both_and_undo_restores_them() {
    let (mut app, _, doc) = setup("cs");
    type_text(&mut app, "(");
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "");
    assert_eq!(cursor(&mut app), 0);
    run(&mut app, "editor.undo");
    assert_eq!(text(&app, doc), "()");
}

#[test]
fn pairs_are_not_inserted_in_comments_or_strings_and_escaped_quotes_do_not_skip() {
    for source in ["// comment ", "/* comment "] {
        let (mut app, _, doc) = setup("cs");
        edit(&mut app, source);
        type_text(&mut app, "{");
        assert_eq!(text(&app, doc), format!("{source}{{"));
    }
    let (mut app, _, doc) = setup("cs");
    type_text(&mut app, "\"{");
    assert_eq!(text(&app, doc), "\"{\"");
    let (mut app, _, doc) = setup("cs");
    type_text(&mut app, "\"\\\"");
    assert_eq!(text(&app, doc), "\"\\\"\"");
    assert_eq!(cursor(&mut app), 3);
    type_text(&mut app, "\"");
    assert_eq!(cursor(&mut app), 4);
    press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "\"\\\"");
}

#[test]
fn json_yaml_and_lua_indent_their_scopes_and_plain_text_uses_normal_input() {
    for (mode, source, expected) in [
        ("json", "{", "{\n  "),
        ("yaml", "items:", "items:\n  "),
        ("lua", "if ready then", "if ready then\n    "),
        ("lua", "function run()", "function run()\n    "),
    ] {
        let (mut app, _, doc) = setup(mode);
        edit(&mut app, source);
        press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(text(&app, doc), expected);
    }
    let (mut app, _, doc) = setup("text");
    type_text(&mut app, "{");
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "{\n");
}

#[test]
fn enter_does_not_double_existing_whitespace_before_a_closing_brace() {
    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "{   }");
    for _ in 0..4 {
        press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    }
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "{\n    \n}");
}

#[test]
fn enter_after_statement_before_closer_keeps_cursor_in_body_and_aligns_braces() {
    for indent in ["    ", "\t"] {
        let (mut app, _, doc) = setup("cs");
        let source = format!("{indent}{{\n{indent}{indent}return value;}}");
        edit(&mut app, &source);
        press(&mut app, KeyCode::Left, KeyModifiers::NONE);
        press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            text(&app, doc),
            format!("{indent}{{\n{indent}{indent}return value;\n{indent}{indent}\n{indent}}}")
        );
        let state = app.editor_controls.active_state(&app.workspace).unwrap();
        assert_eq!((state.line, state.column), (2, indent.chars().count() * 2));
        run(&mut app, "editor.undo");
        assert_eq!(text(&app, doc), source);
    }
}

#[test]
fn matching_scope_ignores_braces_in_strings_and_comments() {
    let (mut app, _, doc) = setup("cs");
    edit(
        &mut app,
        "    {\n        var text = \"}\"; // { ignored\n        return Regex.Replace(str, @\"\\p{Ll}\\p{Lu}\", \" $0\");}",
    );
    press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert!(text(&app, doc).ends_with(";\n        \n    }"));
}

#[test]
fn closer_uses_its_matching_nested_opening_indent_instead_of_subtracting_a_fixed_width() {
    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "{\n   {\n          Work();}");
    press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        text(&app, doc),
        "{\n   {\n          Work();\n          \n   }"
    );
}

#[test]
fn backspace_at_end_of_indented_blank_line_removes_line_and_indent_in_one_undo_step() {
    for indent in ["        ", "\t\t", " \t  "] {
        let (mut app, _, doc) = setup("cs");
        let previous = "    Work(\"🦀\");";
        let source = format!("{previous}\n{indent}\n}}");
        edit(&mut app, &source);
        for _ in 0..2 {
            press(&mut app, KeyCode::Left, KeyModifiers::NONE);
        }
        press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
        assert_eq!(text(&app, doc), format!("{previous}\n}}"));
        assert_eq!(cursor(&mut app), previous.chars().count());
        run(&mut app, "editor.undo");
        assert_eq!(text(&app, doc), source);
        run(&mut app, "editor.redo");
        assert_eq!(text(&app, doc), format!("{previous}\n}}"));
    }
}

#[test]
fn backspace_clears_first_indented_line_without_deleting_outside_the_document() {
    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "    ");
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "");
    assert_eq!(cursor(&mut app), 0);
}

#[test]
fn blank_line_backspace_rule_does_not_consume_remaining_text_or_override_selection() {
    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "    }");
    press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "   }");

    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "    ");
    press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "   ");
    assert_eq!(cursor(&mut app), 2);

    let (mut app, _, doc) = setup("cs");
    edit(&mut app, "x\n    ");
    for _ in 0..2 {
        press(&mut app, KeyCode::Left, KeyModifiers::SHIFT);
    }
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, doc), "x\n  ");
}
