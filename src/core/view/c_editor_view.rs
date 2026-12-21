use crate::core::document::c_document::Document;
use crate::core::document::c_document_changed_data::DocumentChangedData;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::e_edit_action::EEditAction;
use crate::core::document::e_edit_action_error::EEditActionError;
use crate::core::view::c_selection::Selection;

pub use super::e_direction::EDirection;

/// Per-view caret state. The caller supplies the document rather than sharing ownership.
pub struct EditorView {
    document_id: u64,
    selection: Selection,
    preferred_column: Option<usize>,
}

impl EditorView {
    #[must_use]
    pub fn new(document_id: u64) -> Self {
        Self {
            document_id,
            selection: Selection::default(),
            preferred_column: None,
        }
    }

    #[must_use]
    pub fn document_id(&self) -> u64 {
        self.document_id
    }
    #[must_use]
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Collapses the selection at a Unicode scalar offset and clears the preferred column.
    ///
    /// # Errors
    /// Returns `PositionOutOfBounds` if `pos` exceeds the supplied document length.
    pub fn set_cursor(&mut self, pos: usize, doc_length: usize) -> Result<(), EEditActionError> {
        if pos > doc_length {
            return Err(EEditActionError::PositionOutOfBounds {
                position: pos,
                document_length: doc_length,
            });
        }

        self.selection.collapse_to(pos);
        self.preferred_column = None;
        Ok(())
    }

    /// Moves the selection head while preserving its anchor.
    ///
    /// # Errors
    /// Returns `PositionOutOfBounds` if `pos` exceeds the supplied document length.
    pub fn extend_selection(
        &mut self,
        pos: usize,
        doc_length: usize,
    ) -> Result<(), EEditActionError> {
        if pos > doc_length {
            return Err(EEditActionError::PositionOutOfBounds {
                position: pos,
                document_length: doc_length,
            });
        }

        self.selection.extend_to(pos);
        self.preferred_column = None;
        Ok(())
    }

    pub fn apply_document_change(&mut self, change: &DocumentChangedData) {
        if change.doc_id != self.document_id {
            return;
        }

        let mut anchor = self.selection.anchor();
        let mut head = self.selection.head();

        for edit in &change.edits {
            anchor = Self::map_position(anchor, edit);
            head = Self::map_position(head, edit);
        }

        self.selection = Selection::new(anchor, head);
        self.preferred_column = None;
    }

    fn map_position(pos: usize, edit: &EEditAction) -> usize {
        match edit {
            EEditAction::Insert { position, text } => {
                if pos >= *position {
                    pos + text.chars().count()
                } else {
                    pos
                }
            }
            EEditAction::Delete { range } => {
                if pos <= range.start {
                    pos
                } else if pos >= range.end {
                    pos - (range.end - range.start)
                } else {
                    range.start
                }
            }
        }
    }

    /// Moves within the document, optionally extending the selection.
    /// Vertical movement retains the preferred Unicode scalar column across short lines.
    ///
    /// # Errors
    /// Returns a position error if the current selection is invalid for the document.
    pub fn move_cursor(
        &mut self,
        dir: EDirection,
        document: &Document,
        extend: bool,
    ) -> Result<(), EEditActionError> {
        let head = self.selection.head();
        let length = document.char_count();
        let collapse = !extend && !self.selection.is_empty();

        let mut preferred_column = None;

        let position = match dir {
            EDirection::Left => {
                if collapse {
                    self.selection.range().start
                } else {
                    head.saturating_sub(1)
                }
            }
            EDirection::Right => {
                if collapse {
                    self.selection.range().end
                } else {
                    head.saturating_add(1).min(length)
                }
            }
            EDirection::Up | EDirection::Down => {
                let (line, column) = document.position_to_line_column(head)?;

                let desired = self.preferred_column.unwrap_or(column);
                preferred_column = Some(desired);

                let target_line = if dir == EDirection::Up {
                    line.saturating_sub(1)
                } else {
                    (line + 1).min(document.text().len() - 1)
                };

                if target_line == line {
                    head
                } else {
                    let target_length = document.text()[target_line].chars().count();

                    document.line_column_to_position(target_line, desired.min(target_length))?
                }
            }
        };

        if extend {
            self.extend_selection(position, length)?;
        } else {
            self.set_cursor(position, length)?;
        }

        self.preferred_column = preferred_column;
        Ok(())
    }

    pub fn insert_transaction(&self, text: String) -> Transaction {
        let range = self.selection.range();
        let position = range.start;
        let mut actions = Vec::new();

        if !range.is_empty() {
            actions.push(EEditAction::Delete {
                range: range.into(),
            });
        }

        actions.push(EEditAction::Insert { position, text });

        Transaction::from(actions)
    }

    pub fn backspace_transaction(&self) -> Transaction {
        let range = if !self.selection.is_empty() {
            self.selection.range()
        } else {
            let head = self.selection.head();
            if head == 0 {
                return Transaction::new(&[]);
            }

            head - 1..head
        };

        Transaction::new(&[EEditAction::Delete {
            range: range.into(),
        }])
    }

    pub fn delete_transaction(&self, doc_length: usize) -> Transaction {
        let range = if !self.selection.is_empty() {
            self.selection.range()
        } else {
            let head = self.selection.head();
            if head >= doc_length {
                return Transaction::new(&[]);
            }

            head..head + 1
        };

        Transaction::new(&[EEditAction::Delete {
            range: range.into(),
        }])
    }
}
