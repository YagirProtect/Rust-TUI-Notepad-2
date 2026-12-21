use super::c_lua_callback_state::LuaCallbackState;
use super::c_parent_scope::ParentScope;
use super::{LuaBridge, ui_options};
use crate::contracts::{
    UiColor, UiCommand, UiContent, UiLayout, UiNode, UiNodeId, UiParent, UiPosition, UiSize,
};
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_popup_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        for (name, modal) in [("popup", false), ("dialog", true)] {
            let commands = Rc::clone(&self.commands);
            let handlers = Rc::clone(&self.action_handlers);
            let next_id = Rc::clone(&self.next_id);
            let current_parent = Rc::clone(&self.current_parent);
            let state = LuaCallbackState::new(self);
            editor.set(
                name,
                self.lua.create_function(
                    move |lua,
                          (options, body, on_cancel): (
                        mlua::Table,
                        mlua::Function,
                        Option<mlua::Function>,
                    )| {
                        if options.contains_key("parent")? || options.contains_key("region")? {
                            return Err(mlua::Error::external("Popup and Dialog belong to root"));
                        }
                        if modal && options.contains_key("anchor")? {
                            return Err(mlua::Error::external(
                                "Dialog uses position or screen center, not an anchor",
                            ));
                        }
                        if !modal && on_cancel.is_some() {
                            return Err(mlua::Error::external(
                                "Cancellation callback belongs to dialog",
                            ));
                        }
                        let mut layout = ui_options::layout(Some(&options))?;
                        if !options.contains_key("width")? {
                            layout.width = UiSize::Cells(if modal { 48 } else { 24 });
                        }
                        if !options.contains_key("height")? {
                            layout.height = UiSize::Auto;
                        }
                        if layout.position == UiPosition::Flow {
                            layout.position = if modal {
                                UiPosition::Centered
                            } else {
                                UiPosition::Absolute { x: 0, y: 0 }
                            };
                        }
                        let style_table = options.get::<Option<mlua::Table>>("style")?;
                        let mut style = ui_options::style(style_table.as_ref())?;
                        style.background.get_or_insert(UiColor::Rgb(40, 48, 62));
                        style.foreground.get_or_insert(UiColor::Rgb(230, 235, 245));
                        let backdrop_table =
                            options.get::<Option<mlua::Table>>("backdrop_style")?;
                        let backdrop = ui_options::style(backdrop_table.as_ref())?;
                        let backdrop_dim = options.get::<Option<u8>>("backdrop_dim")?.unwrap_or(50);
                        if backdrop_dim > 100 {
                            return Err(mlua::Error::external(
                                "backdrop_dim must be between 0 and 100",
                            ));
                        }
                        let z_index = options.get::<Option<i32>>("z_index")?.unwrap_or(if modal {
                            0
                        } else {
                            1000
                        });
                        let root = UiNodeId(next_id.get());
                        let panel =
                            UiNodeId(root.0.checked_add(1).ok_or_else(|| {
                                mlua::Error::external("UI identifiers exhausted")
                            })?);
                        let following = panel
                            .0
                            .checked_add(1)
                            .ok_or_else(|| mlua::Error::external("UI identifiers exhausted"))?;
                        state.run(|| {
                            next_id.set(following);
                            if let Some(on_cancel) = on_cancel {
                                let callback = lua.create_registry_value(on_cancel)?;
                                handlers.borrow_mut().insert(root, callback);
                            }
                            commands.borrow_mut().push(UiCommand::Create {
                                parent: UiParent::Root,
                                node: UiNode {
                                    id: root,
                                    z_index,
                                    layout: UiLayout {
                                        width: UiSize::Fill,
                                        height: UiSize::Fill,
                                        gap: 0,
                                        position: UiPosition::Absolute { x: 0, y: 0 },
                                    },
                                    style: backdrop,
                                    visible: true,
                                    content: if modal {
                                        UiContent::Dialog {
                                            panel,
                                            backdrop_dim,
                                            header: None,
                                            draggable: false,
                                            input: None,
                                        }
                                    } else {
                                        UiContent::Popup { panel }
                                    },
                                },
                            });
                            commands.borrow_mut().push(UiCommand::Create {
                                parent: UiParent::Node(root),
                                node: UiNode {
                                    id: panel,
                                    z_index: 0,
                                    layout,
                                    style,
                                    visible: true,
                                    content: UiContent::Column,
                                },
                            });
                            let _scope = ParentScope::enter(Rc::clone(&current_parent), panel);
                            body.call::<()>(root.0)?;
                            Ok(root.0)
                        })
                    },
                )?,
            )?;
        }
        for (name, modal) in [("close_popup", false), ("close_dialog", true)] {
            let commands = Rc::clone(&self.commands);
            editor.set(
                name,
                self.lua.create_function(move |_, id: u64| {
                    commands.borrow_mut().push(if modal {
                        UiCommand::CloseDialog { id: UiNodeId(id) }
                    } else {
                        UiCommand::ClosePopup { id: UiNodeId(id) }
                    });
                    Ok(())
                })?,
            )?;
        }
        let commands = Rc::clone(&self.commands);
        editor.set(
            "set_window_header",
            self.lua
                .create_function(move |_, (id, header, draggable): (u64, u64, bool)| {
                    commands.borrow_mut().push(UiCommand::SetDialogHeader {
                        id: UiNodeId(id),
                        header: UiNodeId(header),
                        draggable,
                    });
                    Ok(())
                })?,
        )?;
        let commands = self.commands.clone();
        let handlers = self.action_handlers.clone();
        editor.set(
            "set_window_input",
            self.lua.create_function(
                move |lua, (window, input, callback): (u64, u64, mlua::Function)| {
                    let key = lua.create_registry_value(callback)?;
                    handlers.borrow_mut().insert(UiNodeId(input), key);
                    commands.borrow_mut().push(UiCommand::SetDialogInput {
                        id: UiNodeId(window),
                        input: UiNodeId(input),
                    });
                    Ok(())
                },
            )?,
        )?;
        Ok(())
    }

    pub(crate) fn retain_ui_handlers(&self, alive: &std::collections::HashSet<UiNodeId>) {
        self.input_handlers
            .borrow_mut()
            .retain(|id, _| alive.contains(id));
        self.document_api.borrow_mut().retain(alive);
        self.editor_state_handlers
            .borrow_mut()
            .retain(|id, _| alive.contains(id));
        self.pointer_handlers
            .borrow_mut()
            .retain(|id, _| alive.contains(id));
        self.layout_handlers
            .borrow_mut()
            .retain(|id, _| alive.contains(id));
        self.document_state_handlers
            .borrow_mut()
            .retain(|id, _| alive.contains(id));
        self.action_handlers
            .borrow_mut()
            .retain(|id, _| alive.contains(id));
        self.lua.expire_registry_values();
    }
}
