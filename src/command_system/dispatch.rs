use std::cell::RefCell;

use super::{CommandContext, CommandSystem, KeyChord};

// Some(false) means handled without redraw; None means no matching binding.
pub(crate) fn dispatch_shortcut(
    commands: &RefCell<CommandSystem>,
    chord: &KeyChord,
    repeat: bool,
    context: &mut CommandContext<'_>,
) -> Option<bool> {
    let focused = context
        .editors
        .has_focused_editor(context.workspace, context.rectangles);
    let (handler, allow_repeat) = commands.borrow().resolve(chord, focused)?;
    if repeat && !allow_repeat {
        return Some(false);
    }
    // Release the registry borrow first so the handler can modify registrations.
    Some(invoke(handler, context))
}

pub(crate) fn execute_pending(
    commands: &RefCell<CommandSystem>,
    context: &mut CommandContext<'_>,
) -> bool {
    let pending = commands.borrow_mut().take_pending();
    let mut redraw = false;
    // Commands queued by callbacks run on the next pass.
    for name in pending {
        let handler = commands.borrow().handler(&name);
        match handler {
            Ok(handler) => redraw |= invoke(handler, context),
            Err(error) => {
                let _ = yaglog::Logger::log_error_with("Command", error);
            }
        }
    }
    redraw
}

fn invoke(handler: super::CommandHandler, context: &mut CommandContext<'_>) -> bool {
    match handler(context) {
        Ok(redraw) => redraw,
        Err(error) => {
            let _ = yaglog::Logger::log_error_with("Command", error);
            false
        }
    }
}
