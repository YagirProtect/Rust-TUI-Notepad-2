//! Composition root and event scheduling. Native and plugin work is delivered to its owning service.

mod c_app;
mod editor_input;
mod initialization;
mod run_loop;

pub use c_app::App;

#[cfg(test)]
mod tests;

mod plugin_updates;
