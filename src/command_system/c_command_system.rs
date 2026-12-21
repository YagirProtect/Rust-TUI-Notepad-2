use std::collections::HashMap;
use std::io;
use std::rc::Rc;

use super::{CommandContext, CommandScope, KeyBinding, KeyChord};

pub(crate) type CommandHandler = Rc<dyn Fn(&mut CommandContext<'_>) -> io::Result<bool>>;

// Keep a state snapshot so failed Lua callbacks can roll back registry changes.
#[derive(Clone, Default)]
pub(crate) struct CommandSystem {
    handlers: HashMap<String, CommandHandler>,
    bindings: HashMap<(CommandScope, KeyChord), KeyBinding>,
    pending: Vec<String>,
    next_binding: u64,
}

impl CommandSystem {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn register(&mut self, name: String, handler: CommandHandler) -> io::Result<()> {
        if name.trim().is_empty() || self.handlers.contains_key(&name) {
            return Err(io::Error::other(format!(
                "Empty or duplicate command: {name}"
            )));
        }
        self.handlers.insert(name, handler);
        Ok(())
    }

    pub(crate) fn unregister(&mut self, name: &str) -> bool {
        if self.handlers.remove(name).is_none() {
            return false;
        }
        self.bindings.retain(|_, binding| binding.command != name);
        self.pending.retain(|command| command != name);
        true
    }

    pub(crate) fn bind(
        &mut self,
        chord: KeyChord,
        command: String,
        scope: CommandScope,
        replace: bool,
        repeat: bool,
    ) -> io::Result<u64> {
        self.handler(&command)?;
        let key = (scope, chord);
        if !replace && self.bindings.contains_key(&key) {
            return Err(io::Error::other(
                "Shortcut is already bound; use replace = true",
            ));
        }
        let id = self
            .next_binding
            .checked_add(1)
            .ok_or_else(|| io::Error::other("Shortcut identifiers exhausted"))?;
        self.next_binding = id;
        self.bindings.insert(
            key,
            KeyBinding {
                id,
                command,
                repeat,
            },
        );
        Ok(id)
    }

    pub(crate) fn unbind(&mut self, id: u64) -> bool {
        let before = self.bindings.len();
        self.bindings.retain(|_, binding| binding.id != id);
        self.bindings.len() != before
    }

    pub(crate) fn handler(&self, name: &str) -> io::Result<CommandHandler> {
        self.handlers
            .get(name)
            .cloned()
            .ok_or_else(|| io::Error::other(format!("Unknown command: {name}")))
    }

    pub(crate) fn resolve(
        &self,
        chord: &KeyChord,
        editor_focused: bool,
    ) -> Option<(CommandHandler, bool)> {
        let binding = editor_focused
            .then(|| self.bindings.get(&(CommandScope::Editor, chord.clone())))
            .flatten()
            .or_else(|| self.bindings.get(&(CommandScope::Global, chord.clone())))?;
        Some((self.handlers.get(&binding.command)?.clone(), binding.repeat))
    }

    pub(crate) fn enqueue(&mut self, name: String) -> io::Result<()> {
        self.handler(&name)?;
        self.pending.push(name);
        Ok(())
    }

    pub(crate) fn take_pending(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending)
    }

    pub(crate) fn restore(&mut self, mut snapshot: Self) {
        // Never reuse IDs: Lua may have retained a handle before an error occurred.
        snapshot.next_binding = snapshot.next_binding.max(self.next_binding);
        *self = snapshot;
    }
}
