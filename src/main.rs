//! Binary entry point: capture launch context, initialize logging, and run the application.

use crate::app::App;

mod app;
mod application_arguments;
mod clipboard;
mod command_system;
mod configuration;
pub mod contracts;
pub mod core;
mod document_files;
mod editor_controls;
pub mod events;
pub mod file_system;
mod logging;
mod platform;
mod plugin_preferences;
pub mod plugins_system;
mod text;
pub mod tui;

fn main() -> std::io::Result<()> {
    use yaglog::{LogExt, Logger};
    logging::initialize();
    let _ = Logger::log_info("NOTEPAD2 started");
    let arguments = application_arguments::ApplicationArguments::capture()?;
    let mut app =
        App::new(std::rc::Rc::new(arguments)).log_error_with("Application initialization")?;
    let result = app.run().log_error_with("Application run loop");
    let _ = Logger::log_info("NOTEPAD2 stopped");
    result
}
