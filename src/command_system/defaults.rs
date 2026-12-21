use std::io;

use super::{CommandScope, CommandSystem};
use crate::editor_controls::{ClipboardAction, HistoryAction};
use std::rc::Rc;

impl CommandSystem {
    pub(crate) fn editor_defaults() -> io::Result<Self> {
        let mut commands = Self::new();
        commands.register_editor_commands()?;
        for (key, name, repeat) in [
            ("Ctrl+A", "editor.select_all", false),
            ("Ctrl+C", "editor.copy", false),
            ("Ctrl+X", "editor.cut", false),
            ("Ctrl+V", "editor.paste", false),
            ("Ctrl+Z", "editor.undo", true),
            ("Ctrl+Y", "editor.redo", true),
            ("Ctrl+Shift+Z", "editor.redo", true),
        ] {
            commands.bind(
                key.parse()?,
                name.to_owned(),
                CommandScope::Editor,
                false, // Do not replace an existing binding.
                repeat,
            )?;
        }
        Ok(commands)
    }
    fn register_editor_commands(&mut self) -> io::Result<()> {
        self.register(
            "editor.select_all".into(),
            Rc::new(|ctx| ctx.editors.select_all(ctx.workspace, ctx.rectangles)),
        )?;
        self.register(
            "editor.copy".into(),
            Rc::new(|ctx| {
                ctx.editors.transfer_selection(
                    ClipboardAction::Copy,
                    ctx.workspace,
                    ctx.rectangles,
                    ctx.clipboard,
                )
            }),
        )?;
        self.register(
            "editor.cut".into(),
            Rc::new(|ctx| {
                ctx.editors.transfer_selection(
                    ClipboardAction::Cut,
                    ctx.workspace,
                    ctx.rectangles,
                    ctx.clipboard,
                )
            }),
        )?;
        self.register(
            "editor.paste".into(),
            Rc::new(|ctx| {
                if !ctx
                    .editors
                    .has_focused_editor(ctx.workspace, ctx.rectangles)
                {
                    return Ok(false);
                }
                match ctx.clipboard.read_text()? {
                    Some(text) => {
                        Ok(ctx
                            .editors
                            .handle_paste(&text, ctx.workspace, ctx.rectangles))
                    }
                    None => Ok(false),
                }
            }),
        )?;
        self.register(
            "editor.undo".into(),
            Rc::new(|ctx| {
                ctx.editors
                    .change_history(HistoryAction::Undo, ctx.workspace, ctx.rectangles)
            }),
        )?;
        self.register(
            "editor.redo".into(),
            Rc::new(|ctx| {
                ctx.editors
                    .change_history(HistoryAction::Redo, ctx.workspace, ctx.rectangles)
            }),
        )?;
        Ok(())
    }
}
