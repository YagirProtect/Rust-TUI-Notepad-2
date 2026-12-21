use crate::command_system::{CommandScope, CommandSystem, KeyChord};
use std::rc::Rc;

#[test]
fn bindings_require_registered_commands_and_explicit_replacement() {
    let mut commands = CommandSystem::new();
    let key: KeyChord = "Ctrl+K".parse().unwrap();
    assert!(
        commands
            .bind(
                key.clone(),
                "missing".into(),
                CommandScope::Global,
                false,
                false
            )
            .is_err()
    );
    commands
        .register("test".into(), Rc::new(|_| Ok(false)))
        .unwrap();
    assert!(
        commands
            .register("test".into(), Rc::new(|_| Ok(false)))
            .is_err()
    );
    let old = commands
        .bind(
            key.clone(),
            "test".into(),
            CommandScope::Global,
            false,
            false,
        )
        .unwrap();
    assert!(
        commands
            .bind(
                key.clone(),
                "test".into(),
                CommandScope::Global,
                false,
                false
            )
            .is_err()
    );
    let new = commands
        .bind(
            key.clone(),
            "test".into(),
            CommandScope::Global,
            true,
            false,
        )
        .unwrap();
    assert!(!commands.unbind(old));
    assert!(commands.unbind(new));
    assert!(commands.resolve(&key, false).is_none());
}

#[test]
fn editor_scope_overrides_global_only_when_editor_is_focused() {
    let mut commands = CommandSystem::new();
    let global = Rc::new(|_: &mut crate::command_system::CommandContext<'_>| Ok(false))
        as crate::command_system::CommandHandler;
    let local = Rc::new(|_: &mut crate::command_system::CommandContext<'_>| Ok(true))
        as crate::command_system::CommandHandler;
    commands.register("global".into(), global.clone()).unwrap();
    commands.register("local".into(), local.clone()).unwrap();
    let key: KeyChord = "Ctrl+K".parse().unwrap();
    commands
        .bind(
            key.clone(),
            "global".into(),
            CommandScope::Global,
            false,
            false,
        )
        .unwrap();
    commands
        .bind(
            key.clone(),
            "local".into(),
            CommandScope::Editor,
            false,
            false,
        )
        .unwrap();
    assert!(Rc::ptr_eq(&commands.resolve(&key, true).unwrap().0, &local));
    assert!(Rc::ptr_eq(
        &commands.resolve(&key, false).unwrap().0,
        &global
    ));
    assert!(commands.unregister("local"));
    assert!(Rc::ptr_eq(
        &commands.resolve(&key, true).unwrap().0,
        &global
    ));
}

#[test]
fn shortcut_parser_and_terminal_adapter_agree() {
    use crate::tui::shortcuts::key_chord;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    for (text, event) in [
        (
            "Ctrl+C",
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        ),
        (
            "Ctrl+Shift+Z",
            KeyEvent::new(
                KeyCode::Char('Z'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
        ),
        (
            "Shift+Tab",
            KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
        ),
        ("Alt+F12", KeyEvent::new(KeyCode::F(12), KeyModifiers::ALT)),
        (
            "Ctrl+Insert",
            KeyEvent::new(KeyCode::Insert, KeyModifiers::CONTROL),
        ),
    ] {
        assert_eq!(Some(text.parse().unwrap()), key_chord(event));
    }
    for text in ["", "Ctrl+", "Ctrl+Ctrl+A", "Unknown+A", "Ctrl+F25"] {
        assert!(
            text.parse::<crate::command_system::KeyChord>().is_err(),
            "{text}"
        );
    }
}
