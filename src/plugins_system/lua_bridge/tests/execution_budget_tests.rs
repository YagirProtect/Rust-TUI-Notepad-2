use super::support::{new_bridge, next_deadline};
use crate::contracts::{UiEvent, UiNodeId};
use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[test]
fn runaway_lua_is_interrupted_and_the_runtime_remains_usable() {
    for case in ["script", "button", "timer", "coroutine", "nested", "plugin"] {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "plugins_system::lua_bridge::tests::execution_budget_tests::budget_subprocess_case",
                "--ignored",
            ])
            .env("NOTEPAD2_TEST_LUA_BUDGET_CASE", case)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let started = Instant::now();
        loop {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            if started.elapsed() > Duration::from_secs(10) {
                child.kill().unwrap();
                let _ = child.wait();
                panic!("Lua budget did not interrupt {case}");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{case}: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
#[ignore = "Potentially runaway scripts are confined to a parent-supervised subprocess"]
fn budget_subprocess_case() {
    let mut bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    let case = std::env::var("NOTEPAD2_TEST_LUA_BUDGET_CASE").unwrap();
    let error = match case.as_str() {
        "script" => bridge.execute_script("editor.create_text('rollback'); while true do end", "runaway.lua").unwrap_err(),
        "coroutine" => bridge.execute_script("local co=coroutine.create(function() while true do end end); coroutine.resume(co)","coroutine.lua").unwrap_err(),
        "plugin" => {
            let mut validated = false;
            let error = bridge.execute_plugin(
                "leaked=true; editor.create_text('rollback'); local co=coroutine.create(function() while true do end end); coroutine.resume(co)",
                "plugin.lua",
                &mut |_| { validated = true; Ok(()) },
            ).unwrap_err();
            assert!(!validated, "An exhausted plugin must not commit its UI batch");
            assert!(bridge.lua.globals().get::<Option<bool>>("leaked").unwrap().is_none(), "Startup globals must be restored");
            error
        },
        "nested" => bridge.execute_script("while true do editor.column({},function() local n=0; for i=1,1000000 do n=n+i end end) end","nested.lua").unwrap_err(),
        "button" => {
            bridge.execute_script("editor.create_button({},function() editor.create_text('rollback'); while true do end end)","button.lua").unwrap();
            bridge.take_commands();
            bridge.handle_ui_event(&UiEvent::ActionInvoked{id:UiNodeId(1),action:"click".into()}).unwrap_err()
        },
        "timer" => {
            bridge.execute_script("editor.after(0,function() editor.create_text('rollback'); while true do end end)","timer.lua").unwrap();
            bridge.tick(next_deadline(&bridge)).unwrap_err()
        },
        _ => unreachable!(),
    };
    assert!(
        error.to_string().contains("Lua execution budget exceeded"),
        "{error}"
    );
    assert!(bridge.take_commands().is_empty());
    bridge
        .execute_script("editor.create_text('After interruption')", "after.lua")
        .unwrap();
    assert_eq!(bridge.take_commands().len(), 1);
}
