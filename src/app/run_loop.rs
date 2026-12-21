use std::collections::HashMap;
use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{Event, KeyCode, KeyEventKind};

use super::App;
use crate::command_system::{CommandContext, dispatch_shortcut, execute_pending};
use crate::contracts::UiEvent;
use crate::tui::c_terminal_session::TerminalSession;
use crate::tui::c_ui_input::UiInput;
use crate::tui::popups::PopupInput;
use crate::tui::scrollbars::{ScrollBarInput, scrollbar_snapshots};
use crate::tui::shortcuts::key_chords_with_base;

impl App {
    pub fn run(&mut self) -> io::Result<()> {
        // Enable terminal modes only after preparing application components.
        // The local session restores the terminal on normal exit and on errors.
        let mut session = TerminalSession::enter()?;
        let mut input = UiInput::new();
        let mut popup_input = PopupInput::default();
        let mut rectangles = HashMap::new();
        let mut scrollbars = HashMap::new();
        let mut scrollbar_input = ScrollBarInput::default();
        let mut redraw = true;
        let mut terminal_focused = true;
        let mut viewport = ratatui::layout::Rect::default();

        loop {
            // Run Lua timers on this thread before calculating the next frame.
            redraw |= self.update_lua_ui(Instant::now());
            if self.exit_requested {
                break;
            }
            redraw |= execute_pending(
                &self.command_system,
                &mut CommandContext {
                    editors: &mut self.editor_controls,
                    workspace: &mut self.workspace,
                    clipboard: &mut self.clipboard,
                    rectangles: &rectangles,
                },
            );
            // A command callback may have queued additional UI changes for this frame.
            redraw |= self.apply_lua_ui();
            redraw |= self.editor_controls.process_document_changes();

            if redraw {
                session.draw(|frame| {
                    viewport = frame.area();
                    // Mouse hit-testing must use the geometry of the last rendered frame.
                    let extents = self.editor_controls.content_extents(&self.workspace);
                    rectangles = self.layout_engine.compute_with_scrollbars(
                        &self.ui_tree,
                        frame.area(),
                        &extents,
                    );
                    if popup_input.refresh(&mut self.ui_tree, &rectangles) {
                        self.sync_ui_controls();
                    }
                    if popup_input.is_open() {
                        self.editor_controls.cancel_drag();
                        scrollbar_input.cancel();
                        input.reset();
                    }
                    let editors = self.editor_controls.snapshots(
                        &self.ui_tree,
                        &self.workspace,
                        &rectangles,
                        terminal_focused && !popup_input.is_open(),
                    );
                    let viewports = self.editor_controls.scroll_viewports(&rectangles, &extents);
                    scrollbars = scrollbar_snapshots(&self.ui_tree, &rectangles, &viewports);
                    scrollbar_input.refresh(&self.ui_tree, &rectangles, &scrollbars);
                    input.refresh(&self.ui_tree, &rectangles);
                    self.renderer.render_with_controls(
                        frame,
                        &self.ui_tree,
                        &rectangles,
                        if popup_input.is_open() {
                            popup_input.state()
                        } else {
                            input.state()
                        },
                        &editors,
                        &scrollbars,
                    );
                })?;
                self.publish_ui_layout(&rectangles, viewport);
                redraw = false;
            }

            let timeout = self
                .plugins_system
                .poll_timeout(Instant::now(), Duration::from_millis(50));
            let Some(event) = session.poll_event(timeout)? else {
                continue;
            };

            let popup_result =
                popup_input.handle_event(&event.event, &mut self.ui_tree, &rectangles);
            // Escape has removed the dialog, but its cancellation callback is still alive.
            // Deliver the callback before releasing handlers owned by the removed nodes.
            if let Some(action) = popup_result.action {
                self.plugins_system.handle_ui_event(&action);
            }
            if popup_result.closed {
                self.sync_ui_controls();
                input.reset();
                redraw = true;
            }
            if popup_result.consumed {
                redraw = true;
                continue;
            }

            match event.event {
                Event::Mouse(mouse) => {
                    if let Some(event) = UiInput::wheel_event(mouse, &self.ui_tree, &rectangles) {
                        self.editor_controls.cancel_drag();
                        scrollbar_input.cancel();
                        let _ = input.handle_mouse(mouse, &self.ui_tree, &rectangles);
                        self.plugins_system.handle_ui_event(&event);
                        redraw = true;
                        continue;
                    }
                    if let Some(UiEvent::ScrollRequested {
                        target,
                        orientation,
                        offset,
                    }) =
                        scrollbar_input.handle_mouse(mouse, &self.ui_tree, &rectangles, &scrollbars)
                    {
                        self.editor_controls.cancel_drag();
                        let previous = input.state();
                        let _ = input.handle_mouse(mouse, &self.ui_tree, &rectangles);
                        input.cancel_press();
                        redraw |= input.state() != previous;
                        redraw |= self.editor_controls.scroll_to(
                            target,
                            orientation,
                            offset,
                            &self.workspace,
                            &rectangles,
                        );
                        continue;
                    }
                    redraw |= self.editor_controls.handle_mouse(
                        mouse,
                        &self.ui_tree,
                        &self.workspace,
                        &rectangles,
                    );
                    let previous = input.state();
                    if let Some(event) = input.handle_mouse(mouse, &self.ui_tree, &rectangles) {
                        self.plugins_system.handle_ui_event(&event);
                    }
                    redraw |= input.state() != previous;
                }
                Event::Paste(text) => {
                    redraw |=
                        self.editor_controls
                            .handle_paste(&text, &mut self.workspace, &rectangles);
                }
                Event::Resize(_, _) => {
                    scrollbar_input.cancel();
                    scrollbars.clear();
                    self.editor_controls.cancel_drag();
                    input.cancel_press();
                    rectangles.clear();
                    redraw = true;
                }
                Event::FocusLost => {
                    scrollbar_input.cancel();
                    self.editor_controls.cancel_drag();
                    input.reset();
                    terminal_focused = false;
                    redraw = true;
                }
                Event::FocusGained => {
                    terminal_focused = true;
                    redraw = true;
                }
                Event::Key(key)
                    if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) =>
                {
                    self.editor_controls.cancel_drag();
                    scrollbar_input.cancel();
                    input.cancel_press();
                    let handled =
                        key_chords_with_base(key, event.base_layout_key).find_map(|chord| {
                            dispatch_shortcut(
                                &self.command_system,
                                &chord,
                                key.kind == KeyEventKind::Repeat,
                                &mut CommandContext {
                                    editors: &mut self.editor_controls,
                                    workspace: &mut self.workspace,
                                    clipboard: &mut self.clipboard,
                                    rectangles: &rectangles,
                                },
                            )
                        });
                    redraw |= match handled {
                        Some(changed) => changed,
                        None if key.kind == KeyEventKind::Press && key.code == KeyCode::Esc => {
                            self.plugins_system.request_exit();
                            true
                        }
                        None => self.handle_editor_key(key, &rectangles),
                    };
                }
                _ => {}
            }
        }

        Ok(())
    }
}
