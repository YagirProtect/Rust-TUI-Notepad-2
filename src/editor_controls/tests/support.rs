use std::collections::HashMap;
use std::io;
use std::path::Path;

use super::super::EditorControls;
use crate::contracts::{EditorSnapshot, UiNodeId};
use crate::core::c_workspace::Workspace;
use crate::file_system::c_file_system::FileSystem;
use crate::plugins_system::PluginsSystem;
use crate::tui::{
    c_ui_renderer::UiRenderer, layout::c_ui_layout_engine::UiLayoutEngine,
    ui_tree::c_ui_tree::UiTree,
};
use crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

// Controller test harness without App or a terminal session.
pub(super) struct EditorTest {
    pub(super) commands: std::rc::Rc<std::cell::RefCell<crate::command_system::CommandSystem>>,
    pub(super) clipboard: crate::command_system::tests::support::MemoryClipboard,
    pub(super) controls: EditorControls,
    pub(super) workspace: Workspace,
    pub(super) ui_tree: UiTree,
    pub(super) layout_engine: UiLayoutEngine,
    pub(super) renderer: UiRenderer,
}

impl EditorTest {
    pub(super) fn with_source(source: &str) -> io::Result<Self> {
        Self::with_plugins(PluginsSystem::from_source(source, "controller_test.lua")?)
    }

    pub(super) fn with_script(path: &Path) -> io::Result<Self> {
        Self::with_plugins(PluginsSystem::from_script(&FileSystem::new(None)?, path)?)
    }

    fn with_plugins(plugins: PluginsSystem) -> io::Result<Self> {
        let mut ui_tree = UiTree::new();
        for command in plugins.take_commands() {
            ui_tree
                .apply(command)
                .map_err(|error| io::Error::other(format!("{error:?}")))?;
        }
        let mut test = Self {
            commands: plugins.command_system(),
            clipboard: Default::default(),
            controls: EditorControls::new(),
            workspace: Workspace::new(),
            ui_tree,
            layout_engine: UiLayoutEngine::new(),
            renderer: UiRenderer::new(),
        };
        test.sync_editor_controls();
        Ok(test)
    }

    pub(super) fn sync_editor_controls(&mut self) {
        self.controls.sync(&mut self.ui_tree, &mut self.workspace);
    }
    pub(super) fn apply_document_notifications(&mut self) -> bool {
        self.controls.process_document_changes()
    }
    pub(super) fn editor_snapshots(
        &mut self,
        rectangles: &HashMap<UiNodeId, Rect>,
        focused: bool,
    ) -> HashMap<UiNodeId, EditorSnapshot> {
        self.controls
            .snapshots(&self.ui_tree, &self.workspace, rectangles, focused)
    }
    pub(super) fn handle_editor_key(
        &mut self,
        key: KeyEvent,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        self.controls.cancel_drag();
        let handled = crate::tui::shortcuts::key_chords_with_base(key, None).find_map(|chord| {
            crate::command_system::dispatch_shortcut(
                &self.commands,
                &chord,
                key.kind == crossterm::event::KeyEventKind::Repeat,
                &mut crate::command_system::CommandContext {
                    editors: &mut self.controls,
                    workspace: &mut self.workspace,
                    clipboard: &mut self.clipboard,
                    rectangles,
                },
            )
        });
        match handled {
            Some(changed) => changed,
            None => self
                .controls
                .handle_key(key, &mut self.workspace, rectangles),
        }
    }
    pub(super) fn handle_editor_paste(
        &mut self,
        text: &str,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        self.controls
            .handle_paste(text, &mut self.workspace, rectangles)
    }
    pub(super) fn handle_editor_mouse(
        &mut self,
        mouse: MouseEvent,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        self.controls
            .handle_mouse(mouse, &self.ui_tree, &self.workspace, rectangles)
    }
}

impl Drop for EditorTest {
    fn drop(&mut self) {
        self.controls.shutdown(&mut self.workspace);
    }
}
