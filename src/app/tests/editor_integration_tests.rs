use crate::app::App;
use crate::contracts::{UiContent, UiNodeId};
use ratatui::layout::Rect;
use std::time::{Duration, Instant};

#[test]
fn app_routes_plugin_ui_changes_to_the_editor_controller() {
    let mut app =
        App::with_source("editor.after(0,function() editor.create_editor({region='center'}) end)")
            .unwrap();
    assert!(app.ui_tree.node(UiNodeId(1)).is_none());
    assert!(app.update_lua_ui(Instant::now() + Duration::from_secs(1)));
    let UiContent::Editor {
        document_id: Some(id),
    } = app.ui_tree.node(UiNodeId(1)).unwrap().content
    else {
        panic!("the editor controller must resolve the document binding");
    };
    assert!(app.workspace.document(id).is_some());
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 20, 4));
    let snapshots = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
    assert_eq!(snapshots[&UiNodeId(1)].cursor, Some((0, 0)));
}

#[test]
fn lua_can_queue_existing_editor_commands_through_the_same_registry() {
    use crate::command_system::tests::support::MemoryClipboard;
    use crate::command_system::{CommandContext, dispatch_shortcut, execute_pending};
    let mut app = App::with_source(r#"
        editor.create_editor({region='center'})
        editor.register_command('test.select', function() editor.run_command('editor.select_all') end)
        editor.bind_key('Ctrl+K', 'test.select', {context='editor'})
    "#).unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 30, 4));
    app.editor_controls
        .handle_paste("а🦀\n界", &mut app.workspace, &rectangles);
    let mut clipboard = MemoryClipboard::default();
    let mut context = CommandContext {
        editors: &mut app.editor_controls,
        workspace: &mut app.workspace,
        clipboard: &mut clipboard,
        rectangles: &rectangles,
    };
    assert_eq!(
        dispatch_shortcut(
            &app.command_system,
            &"Ctrl+K".parse().unwrap(),
            false,
            &mut context
        ),
        Some(true)
    );
    assert!(execute_pending(&app.command_system, &mut context));
    assert_eq!(
        dispatch_shortcut(
            &app.command_system,
            &"Ctrl+C".parse().unwrap(),
            false,
            &mut context
        ),
        Some(false)
    );
    assert_eq!(clipboard.text.as_deref(), Some("а🦀\n界"));
}

#[test]
fn kitty_base_key_routes_to_lua_and_preserves_original_document_input() {
    use crate::command_system::tests::support::MemoryClipboard;
    use crate::command_system::{CommandContext, dispatch_shortcut};
    use crate::tui::{shortcuts::key_chords_with_base, terminal_input::TerminalDecoder};
    use crossterm::event::Event;
    let mut app = App::with_source(
        r#"
        local label = editor.create_text('waiting')
        editor.create_editor({region='center'})
        editor.register_command('test.base', function() editor.set_text(label, 'called') end)
        editor.bind_key('Ctrl+K', 'test.base')
    "#,
    )
    .unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 6));
    let mut decoder = TerminalDecoder::new();
    let mut clipboard = MemoryClipboard::default();
    // Greek lambda on the physical K key, independent of the test machine's OS layouts.
    let input = decoder.feed(b"\x1b[955::107;5u").pop().unwrap();
    let Event::Key(key) = input.event else {
        panic!("key expected")
    };
    let handled = key_chords_with_base(key, input.base_layout_key).find_map(|chord| {
        dispatch_shortcut(
            &app.command_system,
            &chord,
            false,
            &mut CommandContext {
                editors: &mut app.editor_controls,
                workspace: &mut app.workspace,
                clipboard: &mut clipboard,
                rectangles: &rectangles,
            },
        )
    });
    assert_eq!(handled, Some(true));
    app.update_lua_ui(Instant::now());
    assert_eq!(
        app.ui_tree.node(UiNodeId(1)).unwrap().content,
        UiContent::Text {
            text: "called".into(),
            wrap: false
        }
    );

    // Without modifiers, base-layout-key must not translate typed Cyrillic text into Latin text.
    let input = decoder.feed(b"\x1b[1092::97;1u").pop().unwrap();
    let Event::Key(key) = input.event else {
        panic!("key expected")
    };
    assert!(
        app.editor_controls
            .handle_key(key, &mut app.workspace, &rectangles)
    );
    let UiContent::Editor {
        document_id: Some(doc),
    } = app.ui_tree.node(UiNodeId(2)).unwrap().content
    else {
        panic!("editor expected")
    };
    assert_eq!(app.workspace.document(doc).unwrap().text().join("\n"), "ф");
}

#[cfg(windows)]
#[test]
fn lua_shortcut_works_in_russian_layout_and_explicit_unicode_binding_has_priority() {
    use crate::command_system::tests::support::MemoryClipboard;
    use crate::command_system::{CommandContext, dispatch_shortcut};
    use crate::tui::shortcuts::key_chords_with_base;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    if crate::platform::keyboard::shortcut_char('л') != Some('k') {
        eprintln!("Russian layout is not loaded; OS-specific Lua shortcut regression skipped");
        return;
    }
    for explicit in [false, true] {
        let extra = if explicit {
            "editor.bind_key('Ctrl+Л', 'test.exact')"
        } else {
            ""
        };
        let source = format!(
            r#"
            local label = editor.create_text('waiting')
            editor.register_command('test.latin', function() editor.set_text(label, 'latin') end)
            editor.register_command('test.exact', function() editor.set_text(label, 'exact') end)
            editor.bind_key('Ctrl+K', 'test.latin')
            {extra}
        "#
        );
        let mut app = App::with_source(&source).unwrap();
        let rectangles = app
            .layout_engine
            .compute(&app.ui_tree, Rect::new(0, 0, 30, 4));
        let mut clipboard = MemoryClipboard::default();
        let mut context = CommandContext {
            editors: &mut app.editor_controls,
            workspace: &mut app.workspace,
            clipboard: &mut clipboard,
            rectangles: &rectangles,
        };
        let event = KeyEvent::new(KeyCode::Char('л'), KeyModifiers::CONTROL);
        let handled = key_chords_with_base(event, None)
            .find_map(|chord| dispatch_shortcut(&app.command_system, &chord, false, &mut context));
        assert_eq!(handled, Some(true));
        assert!(app.update_lua_ui(Instant::now()));
        assert_eq!(
            app.ui_tree.node(UiNodeId(1)).unwrap().content,
            UiContent::Text {
                text: if explicit { "exact" } else { "latin" }.into(),
                wrap: false,
            }
        );
    }
}
