use crate::plugins_system::lua_bridge::tests::support::{
    bridge_from_script, new_bridge, next_deadline,
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::contracts::{UiColor, UiCommand, UiContent, UiNodeId, UiParent, UiRegion, UiSize};
use crate::plugins_system::PluginsSystem;

struct LogCollector(Arc<Mutex<Vec<String>>>);

impl yaglog::LoggerSubService for LogCollector {
    fn on_log(&self, record: &str) {
        self.0.lock().unwrap().push(record.to_owned());
    }
}

#[test]
fn callback_error_is_logged_without_stopping_other_callbacks_or_the_system() {
    let records = Arc::new(Mutex::new(Vec::new()));
    yaglog::Logger::init(
        "logs/runtime-tests.log",
        yaglog::LogConfig::default(),
        vec![Box::new(LogCollector(Arc::clone(&records)))],
    )
    .unwrap();
    let bridge = bridge_from_script(
        r#"
        editor.after(10, function()
            editor.set_text(1, 'must be discarded')
            editor.after(0, function() error('must not be scheduled') end)
            error('test-runtime-provider')
        end)
        editor.after(10, function() editor.set_text(1, 'still working') end)
    "#,
        "error_provider.lua",
        UiNodeId(1),
    )
    .unwrap();
    let catalog = crate::plugins_system::lua_bridge::tests::support::plugin_catalog(&bridge);
    let mut system = PluginsSystem { bridge, catalog };
    system.tick(Instant::now() + Duration::from_secs(1));
    assert_eq!(
        system.take_commands(),
        vec![UiCommand::SetContent {
            id: UiNodeId(1),
            content: UiContent::Text {
                text: "still working".to_owned(),
                wrap: false
            },
        }]
    );
    system.tick(Instant::now() + Duration::from_secs(2));
    assert!(system.take_commands().is_empty());
    assert!(records.lock().unwrap().iter().any(|record| {
        record.contains("test-runtime-provider")
            && record.contains("error_provider.lua")
            && record.contains("stack traceback")
    }));
}

#[test]
fn lua_timers_use_real_registration_time_even_when_tick_checks_a_future_deadline() {
    let mut bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    let before = Instant::now();
    bridge.execute_script("local first=editor.now_ms(); assert(editor.now_ms() >= first); editor.after(1000, function() editor.after(1000, function() end) end)", "live_time.lua").unwrap();
    let after = Instant::now();
    let deadline = next_deadline(&bridge);
    assert!(deadline >= before + Duration::from_secs(1));
    assert!(deadline <= after + Duration::from_secs(1));
    bridge.tick(deadline - Duration::from_nanos(1)).unwrap();
    let before_callback = Instant::now();
    bridge.tick(deadline).unwrap();
    let after_callback = Instant::now();
    let next = next_deadline(&bridge);
    assert!(next >= before_callback + Duration::from_secs(1));
    assert!(next <= after_callback + Duration::from_secs(1));
}

#[test]
fn lua_controls_text_region_layout_and_style() {
    let bridge = bridge_from_script(
        r#"
        local id = editor.create_text('styled', {
            region = 'center', width = 'fill', height = 'auto', gap = 2,
            style = { foreground = {r=10,g=20,b=30}, background=42, bold=true }
        })
        editor.set_style(id, { foreground='default' })
        editor.set_layout(id, { width=25, height=3 })
    "#,
        "style.lua",
        UiNodeId(1),
    )
    .unwrap();
    let commands = bridge.take_commands();
    let UiCommand::Create { parent, node } = &commands[0] else {
        panic!("Create expected")
    };
    assert_eq!(*parent, UiParent::Region(UiRegion::Center));
    assert_eq!(node.layout.height, UiSize::Auto);
    assert_eq!(node.layout.gap, 2);
    assert_eq!(node.style.foreground, Some(UiColor::Rgb(10, 20, 30)));
    assert_eq!(node.style.background, Some(UiColor::Indexed(42)));
    assert!(node.style.bold);
    let UiCommand::SetStyle { style, .. } = &commands[1] else {
        panic!("SetStyle expected")
    };
    assert_eq!(style.foreground, Some(UiColor::Default));
    assert_eq!(style.background, None);
    assert!(!style.bold);
    let UiCommand::SetLayout { layout, .. } = &commands[2] else {
        panic!("SetLayout expected")
    };
    assert_eq!(layout.width, UiSize::Cells(25));
    assert_eq!(layout.height, UiSize::Cells(3));
}

#[test]
fn invalid_styles_and_layouts_do_not_enter_the_queue() {
    for source in [
        "editor.create_text('text', {region='invalid'})",
        "editor.create_text('text', {style={foreground={r=256,g=0,b=0}}})",
        "editor.create_text('text', {width=-1})",
        "editor.set_style(1, {background=256})",
        "editor.set_layout(1, {height='invalid'})",
    ] {
        let bridge = new_bridge(
            UiNodeId(1),
            crate::command_system::tests::support::command_system(),
        )
        .unwrap();
        assert!(bridge.execute_script(source, "invalid_style.lua").is_err());
        assert!(bridge.take_commands().is_empty());
    }
}
