use std::path::Path;
use yaglog::{LogConfig, Logger};

pub(crate) fn initialize() {
    let fallback = std::env::temp_dir()
        .join("NOTEPAD2")
        .join(format!("notepad2-{}.log", std::process::id()));
    if let Err(error) = initialize_at(Path::new("logs/notepad2.log"), &fallback) {
        // Startup has not entered the alternate terminal screen yet.
        eprintln!("Logging is unavailable; continuing without a log file. {error}");
    }
}

pub(super) fn initialize_at(primary: &Path, fallback: &Path) -> Result<(), String> {
    match Logger::init(primary, LogConfig::default(), Vec::new()) {
        Ok(()) => Ok(()),
        Err(primary_error) => {
            Logger::init(fallback, LogConfig::default(), Vec::new()).map_err(|fallback_error| {
                format!(
                    "{}: {primary_error}; {}: {fallback_error}",
                    primary.display(),
                    fallback.display()
                )
            })?;
            let _ = Logger::log_warn(format_args!(
                "Could not open primary log {}: {primary_error}; using {}",
                primary.display(),
                fallback.display()
            ));
            Ok(())
        }
    }
}
