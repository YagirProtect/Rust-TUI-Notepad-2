use super::App;
use std::collections::HashMap;
use std::io;
use std::time::Instant;

// Coordinates native requests and queued Lua UI changes between input frames.
impl App {
    pub(super) fn publish_ui_layout(
        &self,
        rectangles: &HashMap<crate::contracts::UiNodeId, ratatui::layout::Rect>,
        viewport: ratatui::layout::Rect,
    ) {
        for id in self.plugins_system.layout_views() {
            let area = crate::tui::clipping::visible_area(id, &self.ui_tree, rectangles)
                .intersection(viewport);
            self.plugins_system.publish_layout(
                id,
                crate::contracts::UiLayoutSnapshot {
                    x: area.x,
                    y: area.y,
                    width: area.width,
                    height: area.height,
                    viewport_x: viewport.x,
                    viewport_y: viewport.y,
                    viewport_width: viewport.width,
                    viewport_height: viewport.height,
                },
            );
        }
    }
    pub(super) fn update_lua_ui(&mut self, now: Instant) -> bool {
        self.plugins_system.tick(now);
        let mut changed = self.apply_lua_ui();
        for request in self.plugins_system.take_generated_text_requests() {
            let result = self
                .editor_controls
                .set_generated_text(&request, &mut self.workspace)
                .and_then(|_| {
                    self.document_files
                        .view_state(request.view, &self.workspace, &self.ui_tree)
                        .ok_or_else(|| io::Error::other("Editor is closed"))
                });
            changed = true;
            self.plugins_system
                .finish_document_request(request.token, result);
        }
        for request in self.plugins_system.take_document_requests() {
            let result =
                self.document_files
                    .process(&request, &mut self.workspace, &mut self.ui_tree);
            changed = true;
            if result.as_ref().is_ok_and(|status| {
                matches!(
                    status.outcome,
                    crate::document_files::DocumentOutcome::ExitReady
                )
            }) {
                self.exit_requested = true;
            }
            self.sync_ui_controls();
            self.plugins_system
                .finish_document_request(request.token, result);
            if self.exit_requested {
                return true;
            }
        }
        changed |= self.apply_lua_ui();
        self.document_files.retain_state_cache(&self.workspace);
        for request in self.plugins_system.take_replace_requests() {
            let result =
                self.editor_controls
                    .replace_matches(&request, &mut self.workspace, &self.ui_tree);
            changed |= result.is_ok();
            self.plugins_system
                .finish_replacement(request.token, result);
        }
        for view in self.plugins_system.document_state_views() {
            if let Some(state) =
                self.document_files
                    .view_state(view, &self.workspace, &self.ui_tree)
            {
                self.plugins_system.publish_document_state(view, state);
            }
        }
        // Document subscribers may switch tabs; apply their UI commands before continuing.
        changed |= self.apply_lua_ui();
        if self.plugins_system.has_document_watchers() {
            self.plugins_system
                .publish_documents(&self.document_files.document_infos(&self.workspace));
        }
        for request in self.plugins_system.take_document_reads() {
            let snapshot = self
                .workspace
                .document(request.document_id)
                .map(|document| crate::contracts::DocumentSnapshot {
                    document_id: document.id(),
                    version: document.version(),
                    text: document.text().join("\n"),
                });
            self.plugins_system
                .finish_document_read(request.token, snapshot);
        }
        for request in self.plugins_system.take_document_searches() {
            let result = self
                .workspace
                .document(request.document_id)
                .map(|document| crate::contracts::DocumentSearchResult {
                    document_id: document.id(),
                    version: document.version(),
                    matches: document.find_matches(&request.query, request.match_case),
                });
            self.plugins_system
                .finish_document_search(request.token, result);
        }
        for request in self.plugins_system.take_selection_requests() {
            changed |=
                self.editor_controls
                    .apply_selection(request, &self.workspace, &self.ui_tree);
        }
        for update in self.plugins_system.take_decoration_updates() {
            match self
                .editor_controls
                .set_decorations(update, &self.workspace, &self.ui_tree)
            {
                Ok(updated) => changed |= updated,
                Err(error) => {
                    let _ = yaglog::Logger::log_error_with("Text decorations", error);
                }
            }
        }
        if self.plugins_system.has_editor_state_subscribers() {
            let state = self.editor_controls.active_state(&self.workspace);
            let document = state.as_ref().and_then(|state| {
                self.document_files
                    .view_state(state.view, &self.workspace, &self.ui_tree)
            });
            self.plugins_system.publish_editor_state(state, document);
        }
        self.apply_lua_ui() || changed
    }

    pub(super) fn apply_lua_ui(&mut self) -> bool {
        let commands = self.plugins_system.take_commands();
        let changed = !commands.is_empty();
        for command in commands {
            if let Err(error) = self.ui_tree.apply(command) {
                let _ = yaglog::Logger::log_error_with("Plugin UI command", error);
            }
        }
        if changed {
            self.sync_ui_controls();
        }
        changed
    }

    pub(super) fn sync_ui_controls(&mut self) {
        self.editor_controls
            .sync(&mut self.ui_tree, &mut self.workspace);
        self.plugins_system
            .retain_ui_handlers(&self.ui_tree.nodes().map(|node| node.id).collect());
    }
}
