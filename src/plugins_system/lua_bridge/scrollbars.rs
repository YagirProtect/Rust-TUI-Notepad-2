use super::{LuaBridge, ui_options};
use crate::contracts::{ScrollOrientation, UiCommand, UiContent, UiNode, UiNodeId, UiSize};
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_scrollbar_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let commands = Rc::clone(&self.commands);
        let next_id = Rc::clone(&self.next_id);
        let current_parent = Rc::clone(&self.current_parent);
        editor.set(
            "create_scrollbar",
            self.lua.create_function(move |_, options: mlua::Table| {
                let orientation = match options.get::<String>("orientation")?.as_str() {
                    "vertical" => ScrollOrientation::Vertical,
                    "horizontal" => ScrollOrientation::Horizontal,
                    value => {
                        return Err(mlua::Error::external(format!(
                            "Unknown scrollbar orientation: {value}"
                        )));
                    }
                };
                let target = UiNodeId(options.get::<u64>("target")?);
                let auto_hide = options.get::<Option<bool>>("auto_hide")?.unwrap_or(true);
                let mut layout = ui_options::layout(Some(&options))?;
                if !options.contains_key("width")? {
                    layout.width = if orientation == ScrollOrientation::Vertical {
                        UiSize::Cells(1)
                    } else {
                        UiSize::Fill
                    };
                }
                if !options.contains_key("height")? {
                    layout.height = if orientation == ScrollOrientation::Vertical {
                        UiSize::Fill
                    } else {
                        UiSize::Cells(1)
                    };
                }
                let parent = ui_options::parent(Some(&options), current_parent.get())?;
                let style_options = options.get::<Option<mlua::Table>>("style")?;
                let style = ui_options::style(style_options.as_ref())?;
                let z_index = ui_options::z_index(Some(&options))?;
                let id = UiNodeId(next_id.get());
                let following =
                    id.0.checked_add(1)
                        .ok_or_else(|| mlua::Error::external("UI identifiers exhausted"))?;
                next_id.set(following);
                commands.borrow_mut().push(UiCommand::Create {
                    parent,
                    node: UiNode {
                        z_index,
                        id,
                        layout,
                        style,
                        visible: true,
                        content: UiContent::ScrollBar {
                            target,
                            orientation,
                            auto_hide,
                        },
                    },
                });
                Ok(id.0)
            })?,
        )?;
        Ok(())
    }
}
