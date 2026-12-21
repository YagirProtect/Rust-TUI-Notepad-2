use super::support::new_bridge;
use crate::contracts::UiNodeId;
use std::collections::HashSet;

#[test]
fn documented_api_functions_exist_on_the_live_host_and_returned_objects() {
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge
        .execute_script(
            include_str!("../../../../plugins/default/plugin.lua"),
            "default.lua",
        )
        .unwrap();
    bridge
        .execute_script(
            include_str!("../../../../plugins/syntax/plugin.lua"),
            "syntax.lua",
        )
        .unwrap();
    bridge.execute_script(r#"
        local bar=editor.status_bar({region='bottom'})
        local panel=editor.column({region='center'},function() end)
        documentation_objects={
            editor=editor, Documents=editor.documents, Config=editor.config,
            Prefs=editor.prefs, Plugins=editor.plugins, Application=editor.app,
            DefaultPlugin=editor.plugins.require('default'), SyntaxPlugin=editor.plugins.require('syntax'),
            TextInput=editor.text_input({parent=panel}),
            Checkbox=editor.checkbox({parent=panel,text='Enabled',checked=true},function() end),
            GeneratedEditor=editor.create_generated_editor({parent=panel}),
            Tabs=editor.tabs({parent=panel}), DocumentTabs=editor.document_tabs({parent=panel}),
            StatusBar=bar, StatusItem=bar:add_text({text='Example'}),
            HostedTab=editor.plugins.require('default').create_tab({title='Example'},function() end),
        }
    "#, "documentation_objects.lua").unwrap();
    let objects: mlua::Table = bridge.lua.globals().get("documentation_objects").unwrap();
    let mut documented = HashSet::new();
    for line in include_str!("../../../../lua_api/editor.lua").lines() {
        let Some(declaration) = line.strip_prefix("function ") else {
            continue;
        };
        let name = declaration.split('(').next().unwrap();
        let parts: Vec<_> = name.split(['.', ':']).collect();
        assert_eq!(parts.len(), 2, "Unexpected API declaration: {name}");
        let table: mlua::Table = objects.get(parts[0]).unwrap();
        let value: mlua::Value = table.get(parts[1]).unwrap();
        assert!(
            matches!(value, mlua::Value::Function(_)),
            "Documented API is unavailable: {name}"
        );
        documented.insert((parts[0].to_owned(), parts[1].to_owned()));
    }
    let mut missing = Vec::new();
    for pair in objects.pairs::<String, mlua::Table>() {
        let (namespace, table) = pair.unwrap();
        for pair in table.pairs::<String, mlua::Value>() {
            let (name, value) = pair.unwrap();
            if matches!(value, mlua::Value::Function(_))
                && !name.starts_with('_')
                && !documented.contains(&(namespace.clone(), name.clone()))
            {
                missing.push(format!("{namespace}.{name}"));
            }
        }
    }
    missing.sort();
    assert!(
        missing.is_empty(),
        "Public functions lack documentation: {missing:?}"
    );
}

#[test]
fn installable_examples_load_through_the_public_api() {
    let examples = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    for name in [
        "hello",
        "clock",
        "document_tools",
        "forms",
        "commands",
        "bad_apple",
    ] {
        let bridge = new_bridge(
            UiNodeId(1),
            crate::command_system::tests::support::command_system(),
        )
        .unwrap();
        bridge
            .configure_modules(
                crate::file_system::c_file_system::FileSystem::new(Some(examples.clone())).unwrap(),
            )
            .unwrap();
        bridge
            .execute_script(
                include_str!("../../../../plugins/default/plugin.lua"),
                "default.lua",
            )
            .unwrap();
        let path = examples.join("plugins").join(name).join("plugin.lua");
        bridge
            .execute_script(
                &std::fs::read_to_string(&path).unwrap(),
                &path.to_string_lossy(),
            )
            .unwrap();
        let mut tree = crate::tui::ui_tree::c_ui_tree::UiTree::new();
        tree.apply_batch(&bridge.take_commands()).unwrap();
        assert!(
            tree.nodes().next().is_some(),
            "Example {name} produced no UI"
        );
    }
}

#[test]
fn lua_examples_in_markdown_are_valid_lua() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lua = mlua::Lua::new();
    let mut pending = vec![root.to_path_buf()];
    let mut checked = 0;
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if !matches!(
                    path.file_name().and_then(|name| name.to_str()),
                    Some("target" | "dist" | ".git" | ".idea" | ".vscode")
                ) {
                    pending.push(path);
                }
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            let mut in_fence = false;
            let mut is_lua = false;
            let mut snippet = String::new();
            for (index, line) in source.lines().enumerate() {
                if line.starts_with("```") {
                    if in_fence && is_lua {
                        lua.load(&snippet)
                            .set_name(format!("{}:{}", path.display(), index + 1))
                            .into_function()
                            .unwrap();
                        checked += 1;
                    }
                    is_lua = !in_fence && line.trim_end() == "```lua";
                    in_fence = !in_fence;
                    snippet.clear();
                } else if is_lua {
                    snippet.push_str(line);
                    snippet.push('\n');
                }
            }
        }
    }
    assert!(checked > 126, "Expected API calls and walkthrough examples");
}
