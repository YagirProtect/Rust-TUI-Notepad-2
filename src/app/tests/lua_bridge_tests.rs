use ratatui::Terminal;
use ratatui::backend::TestBackend;

use crate::app::App;
use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiRegion};
use crate::plugins_system::lua_bridge::tests::support::run_script;
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crate::tui::ui_tree::e_ui_tree_error::UiTreeError;

#[test]
fn lua_queues_text_in_order_and_returns_distinct_ids() {
    let mut tree = UiTree::new();
    let commands = run_script(
        r#"
            local first = editor.create_text("Привет из Lua!")
            local second = editor.create_text("Следующая строка")
            assert(first == 10)
            assert(second == 11)
        "#,
        "test.lua",
        UiNodeId(10),
    )
    .unwrap();

    // The queued Lua calls have not changed the tree yet.
    assert_eq!(tree.roots(UiRegion::Top).count(), 0);
    assert_eq!(commands.len(), 2);
    for command in commands {
        tree.apply(command).unwrap();
    }

    assert_eq!(
        tree.roots(UiRegion::Top).collect::<Vec<_>>(),
        vec![UiNodeId(10), UiNodeId(11)],
    );
    for (id, expected) in [(10, "Привет из Lua!"), (11, "Следующая строка")]
    {
        assert_eq!(
            tree.parent(UiNodeId(id)),
            Some(UiParent::Region(UiRegion::Top))
        );
        assert_eq!(
            tree.node(UiNodeId(id)).unwrap().content,
            UiContent::Text {
                text: expected.to_owned(),
                wrap: false
            },
        );
    }
}

#[test]
fn a_second_script_starts_after_existing_node_ids() {
    let mut tree = UiTree::new();
    for text in ["Первый", "Второй"] {
        let first_id = tree.next_node_id().unwrap();
        let commands = run_script(
            &format!("editor.create_text('{text}')"),
            "test.lua",
            first_id,
        )
        .unwrap();
        for command in commands {
            tree.apply(command).unwrap();
        }
    }
    assert_eq!(
        tree.roots(UiRegion::Top).collect::<Vec<_>>(),
        vec![UiNodeId(1), UiNodeId(2)],
    );
}

#[test]
fn a_script_without_ui_calls_returns_no_commands() {
    assert!(
        run_script("return 42", "test.lua", UiNodeId(1))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_script_with_a_utf8_bom_can_create_text() {
    let commands = run_script(
        "\u{feff}editor.create_text('Привет')",
        "test.lua",
        UiNodeId(1),
    )
    .unwrap();
    assert!(matches!(
        &commands[..],
        [UiCommand::Create { node, .. }]
            if node.content == UiContent::Text { text: "Привет".to_owned(), wrap: false }
    ));
}

#[test]
fn a_runtime_error_does_not_return_partial_ui_commands() {
    let error = run_script(
        "editor.create_text('До ошибки'); error('plugin failed')",
        "broken.lua",
        UiNodeId(1),
    )
    .unwrap_err();
    assert!(error.to_string().contains("broken.lua"));
    assert!(error.to_string().contains("plugin failed"));
}

#[test]
fn invalid_text_argument_and_invalid_lua_report_errors() {
    for source in ["editor.create_text({})", "local ="] {
        assert!(run_script(source, "broken.lua", UiNodeId(1)).is_err());
    }
}

#[test]
fn exhausted_ids_report_an_error_instead_of_wrapping() {
    let error = run_script(
        "editor.create_text('Текст')",
        "test.lua",
        UiNodeId(u64::MAX),
    )
    .unwrap_err();
    assert!(error.to_string().contains("Закончились идентификаторы UI"));
}

#[test]
fn create_and_set_text_share_a_queue_and_preserve_call_order() {
    let commands = run_script(
        r#"
            local first = editor.create_text("Загрузка...")
            editor.set_text(first, "Готово")
            local second = editor.create_text("Второй")
            assert(second == first + 1)
            editor.set_text(second, "Обновлённый второй")
            editor.set_text(first, "Последнее обновление")
        "#,
        "test.lua",
        UiNodeId(10),
    )
    .unwrap();

    let mut tree = UiTree::new();
    assert_eq!(commands.len(), 5);
    // Check state after every command: updates must follow node creation.
    for (command, (id, expected)) in commands.into_iter().zip([
        (10, "Загрузка..."),
        (10, "Готово"),
        (11, "Второй"),
        (11, "Обновлённый второй"),
        (10, "Последнее обновление"),
    ]) {
        tree.apply(command).unwrap();
        assert_eq!(
            tree.node(UiNodeId(id)).unwrap().content,
            UiContent::Text {
                text: expected.to_owned(),
                wrap: false
            },
        );
    }
    assert_eq!(
        tree.roots(UiRegion::Top).collect::<Vec<_>>(),
        vec![UiNodeId(10), UiNodeId(11)]
    );
}

#[test]
fn set_text_updates_existing_nodes_only_when_the_host_applies_commands() {
    let mut tree = UiTree::new();
    for command in run_script("editor.create_text('Исходный')", "create.lua", UiNodeId(1)).unwrap()
    {
        tree.apply(command).unwrap();
    }
    let original = tree.node(UiNodeId(1)).unwrap().clone();
    let commands = run_script(
        "editor.set_text(1, 'Обновлённый')",
        "update.lua",
        tree.next_node_id().unwrap(),
    )
    .unwrap();

    assert_eq!(tree.node(UiNodeId(1)), Some(&original));
    assert_eq!(commands.len(), 1);
    for command in commands {
        tree.apply(command).unwrap();
    }
    let updated = tree.node(UiNodeId(1)).unwrap();
    assert_eq!(updated.layout, original.layout);
    assert_eq!(updated.style, original.style);
    assert_eq!(updated.visible, original.visible);
    assert_eq!(
        tree.parent(updated.id),
        Some(UiParent::Region(UiRegion::Top))
    );
    assert_eq!(
        updated.content,
        UiContent::Text {
            text: "Обновлённый".to_owned(),
            wrap: false
        }
    );
    assert_eq!(tree.next_node_id(), Some(UiNodeId(2)));
}

#[test]
fn set_text_preserves_unicode_and_newlines_and_accepts_empty_text() {
    let commands = run_script(
        r#"
            local label = editor.create_text("Начало")
            editor.set_text(label, "Привет 🌍\n猫")
            editor.set_text(label, "")
        "#,
        "test.lua",
        UiNodeId(1),
    )
    .unwrap();
    let mut tree = UiTree::new();
    assert_eq!(commands.len(), 3);
    for (command, expected) in commands.into_iter().zip(["Начало", "Привет 🌍\n猫", ""])
    {
        tree.apply(command).unwrap();
        assert_eq!(
            tree.node(UiNodeId(1)).unwrap().content,
            UiContent::Text {
                text: expected.to_owned(),
                wrap: false
            },
        );
    }
}

#[test]
fn rendering_shorter_or_empty_updated_text_clears_previous_cells() {
    let mut tree = UiTree::new();
    for command in run_script(
        "editor.create_text('Очень длинная строка')",
        "create.lua",
        UiNodeId(1),
    )
    .unwrap()
    {
        tree.apply(command).unwrap();
    }
    let mut terminal = Terminal::new(TestBackend::new(40, 4)).unwrap();
    for source in ["", "editor.set_text(1, 'Готово')", "editor.set_text(1, '')"] {
        for command in run_script(source, "update.lua", tree.next_node_id().unwrap()).unwrap() {
            tree.apply(command).unwrap();
        }
        terminal
            .draw(|frame| {
                let rectangles = UiLayoutEngine::new().compute(&tree, frame.area());
                UiRenderer::new().render(frame, &tree, &rectangles);
            })
            .unwrap();
        let UiContent::Text { text: expected, .. } = &tree.node(UiNodeId(1)).unwrap().content
        else {
            panic!("expected a text node");
        };
        let buffer = terminal.backend().buffer();
        let actual: String = (0..40).map(|column| buffer[(column, 0)].symbol()).collect();
        assert_eq!(actual.trim_end(), expected);
    }
}

#[test]
fn set_text_with_invalid_arguments_reports_the_script_name() {
    for source in [
        "editor.set_text()",
        "editor.set_text({}, 'Текст')",
        "editor.set_text('not-an-id', 'Текст')",
        "editor.set_text(1, {})",
        "editor.set_text(1, nil)",
    ] {
        let error = run_script(source, "invalid_update.lua", UiNodeId(1)).unwrap_err();
        assert!(error.to_string().contains("invalid_update.lua"));
    }
}

#[test]
fn updating_a_missing_node_is_rejected_when_the_host_applies_the_command() {
    let commands = run_script("editor.set_text(99, 'Текст')", "test.lua", UiNodeId(1)).unwrap();
    let mut tree = UiTree::new();
    assert_eq!(commands.len(), 1);
    for command in commands {
        assert_eq!(
            tree.apply(command),
            Err(UiTreeError::NodeNotFound(UiNodeId(99)))
        );
    }
    assert_eq!(tree.roots(UiRegion::Top).count(), 0);
}

#[test]
fn open_file_reports_path_and_argument_errors_to_lua() {
    for source in [
        "editor.open_file({})",
        "editor.open_file('plugins/bad_apple/nonexistent-for-open-file-test.mp4')",
        "editor.open_file('invalid\\0name.mp4')",
    ] {
        let error = run_script(source, "open_file.lua", UiNodeId(1)).unwrap_err();
        assert!(error.to_string().contains("open_file.lua"));
    }
    let commands = run_script(
        "local ok = pcall(editor.open_file, 'plugins/bad_apple/nonexistent-for-open-file-test.mp4'); assert(not ok); editor.create_text('Продолжаем')",
        "open_file.lua", UiNodeId(1),
    ).unwrap();
    assert_eq!(commands.len(), 1);
}

#[test]
fn app_renders_only_the_interface_created_by_demo_lua() {
    let app = App::with_source(include_str!("demo_fixture.lua")).unwrap();
    assert_eq!(app.ui_tree.roots(UiRegion::Top).count(), 6);
    for region in [
        UiRegion::Bottom,
        UiRegion::Left,
        UiRegion::Right,
        UiRegion::Center,
    ] {
        assert_eq!(app.ui_tree.roots(region).count(), 0);
    }

    let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
    terminal
        .draw(|frame| {
            let rectangles = UiLayoutEngine::new().compute(&app.ui_tree, frame.area());
            UiRenderer::new().render(frame, &app.ui_tree, &rectangles);
        })
        .unwrap();

    let buffer = terminal.backend().buffer();
    for (row, expected) in [
        (0, "Привет из Lua!"),
        (1, "Плагин создал ещё одну строку. Esc — выход."),
        (2, "Загрузка..."),
        (3, "Нажатий: 0"),
        (5, "        Нажми меня"),
        (7, "Контейнеры Row / Column"),
    ] {
        let text: String = (0..60)
            .map(|column| buffer[(column, row)].symbol())
            .collect();
        assert_eq!(text.trim_end(), expected);
    }
}
