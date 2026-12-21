use super::c_transaction_error::TransactionError;
use crate::core::document::c_document_changed_data::DocumentChangedData;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::e_edit_action::EEditAction;
use crate::core::document::e_edit_action_error::EEditActionError;
use crate::events::event::{Event, SubscriptionId};
use std::range::Range;
use yaguid::uid;

uid!(
    pub DocUid: u64
);

/// Owns normalized lines and inverse transactions; views own all cursor/selection state.
/// Stored lines exclude LF, but every public character offset includes inter-line LF.
pub struct Document {
    generated: bool,
    doc_id: u64,
    doc_version: u64,
    text: Vec<String>,
    history: Vec<Transaction>,
    redo_history: Vec<Transaction>,

    on_document_change_event: Event<DocumentChangedData>,
}

impl Document {
    /// Creates a document from text, normalizing CRLF and CR line endings to LF.
    pub fn from_text(text: &str) -> Self {
        Self {
            text: text
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .split('\n')
                .map(str::to_owned)
                .collect(),
            ..Self::new()
        }
    }
    #[must_use]
    pub fn new() -> Self {
        Self {
            generated: false,
            doc_id: DocUid::get_id(),
            doc_version: 0,
            text: vec![String::new()],
            history: vec![],
            redo_history: vec![],
            on_document_change_event: Event::<DocumentChangedData>::new(),
        }
    }

    #[must_use]
    pub fn new_generated() -> Self {
        Self {
            generated: true,
            ..Self::new()
        }
    }

    #[must_use]
    pub fn is_generated(&self) -> bool {
        self.generated
    }

    /// Replaces generated output without recording Undo history for every frame.
    ///
    /// # Errors
    /// Returns `NotGeneratedDocument` for a regular editable document.
    pub fn replace_generated_text(&mut self, text: &str) -> Result<bool, EEditActionError> {
        if !self.generated {
            return Err(EEditActionError::NotGeneratedDocument);
        }
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<String> = normalized.split('\n').map(str::to_owned).collect();
        if self.text == lines {
            return Ok(false);
        }
        let length = self.char_count();
        let mut edits = Vec::new();
        if length > 0 {
            edits.push(EEditAction::Delete {
                range: Range::from(0..length),
            });
        }
        if !normalized.is_empty() {
            edits.push(EEditAction::Insert {
                position: 0,
                text: normalized,
            });
        }
        self.text = lines;
        let before = self.doc_version;
        self.doc_version += 1;
        self.on_document_change_event
            .fire(&DocumentChangedData::new(
                self.doc_id,
                before,
                self.doc_version,
                edits,
            ));
        Ok(true)
    }
    /// Registers a synchronous handler, called once after each successful text change.
    /// Failed and empty transactions do not emit a change.
    pub fn subscribe_document_changed(
        &mut self,
        handler: impl FnMut(&DocumentChangedData) + 'static,
    ) -> SubscriptionId {
        self.on_document_change_event.add(handler)
    }

    pub fn unsubscribe_document_changed(&mut self, id: SubscriptionId) {
        self.on_document_change_event.remove(id);
    }

    /// Applies edits in order; their offsets count Unicode scalar values, including LF.
    /// On failure, rolls back all preceding edits without changing history or version.
    ///
    /// # Errors
    /// Returns the failing action's zero-based index and its validation error.
    /// Generated documents reject user transactions as read-only.
    ///
    /// # Panics
    /// Panics if an internally generated inverse action fails during rollback,
    /// which indicates a bug in the document's editing implementation.
    pub fn transaction_apply(&mut self, transaction: Transaction) -> Result<(), TransactionError> {
        if self.generated {
            return Err(TransactionError {
                action_index: 0,
                cause: EEditActionError::ReadOnlyDocument,
            });
        }
        let mut inverse_actions = Vec::new();
        let mut edits = Vec::new();
        for (index, action) in transaction.into_iter().enumerate() {
            match self.action_apply(&action) {
                Ok(Some(inverse)) => {
                    inverse_actions.push(inverse);
                    edits.push(action);
                }
                Ok(None) => {}
                Err(error) => {
                    for inverse in inverse_actions.into_iter().rev() {
                        self.action_apply(&inverse)
                            .expect("rollback of a valid action must succeed");
                    }

                    return Err(TransactionError {
                        action_index: index,
                        cause: error,
                    });
                }
            }
        }

        if !inverse_actions.is_empty() {
            self.redo_history.clear();
            let change = DocumentChangedData::new(
                self.doc_id,
                self.doc_version,
                self.doc_version + 1,
                edits,
            );

            self.history.push(Transaction::from(inverse_actions));
            self.doc_version += 1;
            self.on_document_change_event.fire(&change);
        }

        Ok(())
    }

    /// Undoes the latest transaction. Empty history leaves the document unchanged.
    ///
    /// # Errors
    /// Returns a validation error if a recorded inverse action cannot be applied.
    pub fn transaction_undo(&mut self) -> Result<(), EEditActionError> {
        if let Some(action) = self.history.last().cloned() {
            let edits: Vec<EEditAction> = action.into_iter().rev().collect();
            let mut redo_actions = Vec::new();

            for edit in &edits {
                if let Some(inverse) = self.action_apply(edit)? {
                    redo_actions.push(inverse);
                }
            }

            let change = DocumentChangedData::new(
                self.doc_id,
                self.doc_version,
                self.doc_version + 1,
                edits,
            );

            self.history.pop();
            self.redo_history.push(Transaction::from(redo_actions));
            self.doc_version += 1;

            self.on_document_change_event.fire(&change);
        }

        Ok(())
    }
    /// Reapplies the latest undone transaction. Empty redo history is a no-op.
    ///
    /// # Errors
    /// Returns a validation error if a recorded redo action cannot be applied.
    pub fn transaction_redo(&mut self) -> Result<(), EEditActionError> {
        if let Some(transaction) = self.redo_history.last().cloned() {
            let edits: Vec<EEditAction> = transaction.into_iter().rev().collect();
            let mut undo_actions = Vec::new();

            for edit in &edits {
                if let Some(inverse) = self.action_apply(edit)? {
                    undo_actions.push(inverse);
                }
            }

            self.redo_history.pop();
            self.history.push(Transaction::from(undo_actions));

            let version_before = self.doc_version;
            self.doc_version += 1;

            let change =
                DocumentChangedData::new(self.doc_id, version_before, self.doc_version, edits);

            self.on_document_change_event.fire(&change);
        }
        Ok(())
    }
    fn action_apply(
        &mut self,
        action: &EEditAction,
    ) -> Result<Option<EEditAction>, EEditActionError> {
        match action {
            EEditAction::Insert { position, text } => {
                let (line, char_index) = self.locate_position(*position)?;

                if text.is_empty() {
                    return Ok(None);
                }

                // Core positions count characters; String insertion needs a UTF-8 byte boundary.
                let byte_index = self.text[line]
                    .char_indices()
                    .nth(char_index)
                    .map_or(self.text[line].len(), |(index, _)| index);
                self.text[line].insert_str(byte_index, text);
                if text.contains('\n') {
                    let lines: Vec<_> = self.text[line].split('\n').map(str::to_owned).collect();
                    self.text.splice(line..=line, lines);
                }

                Ok(Some(EEditAction::Delete {
                    range: Range::from(*position..*position + text.chars().count()),
                }))
            }
            EEditAction::Delete { range } => {
                if range.start > range.end {
                    return Err(EEditActionError::InvalidRange {
                        start: range.start,
                        end: range.end,
                    });
                }

                let (start_line, start_char) = self.locate_position(range.start)?;

                let (end_line, end_char) = self.locate_position(range.end)?;

                if range.start == range.end {
                    return Ok(None);
                }

                let before: String = self.text[start_line].chars().take(start_char).collect();

                let after: String = self.text[end_line].chars().skip(end_char).collect();

                let merged = before + &after;

                let removed: String = self.text[start_line..=end_line]
                    .iter()
                    .flat_map(|line| line.chars().chain(std::iter::once('\n')))
                    .skip(start_char)
                    .take(range.end - range.start)
                    .collect();

                self.text
                    .splice(start_line..end_line + 1, std::iter::once(merged));

                Ok(Some(EEditAction::Insert {
                    position: range.start,
                    text: removed,
                }))
            }
        }
    }
    fn locate_position(&self, position: usize) -> Result<(usize, usize), EEditActionError> {
        let mut remaining = position;

        for (line_index, line) in self.text.iter().enumerate() {
            let length = line.chars().count();

            if remaining <= length {
                return Ok((line_index, remaining));
            }

            remaining -= length + 1;
        }

        Err(EEditActionError::PositionOutOfBounds {
            position,
            document_length: self.char_count(),
        })
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// Stored lines without separators. Even an empty document has one line.
    #[must_use]
    pub fn text(&self) -> &[String] {
        &self.text
    }

    #[must_use]
    pub fn version(&self) -> u64 {
        self.doc_version
    }

    #[must_use]
    pub fn id(&self) -> u64 {
        self.doc_id
    }
}

impl Document {
    /// Counts Unicode scalar values, including LF separators between stored lines.
    #[must_use]
    pub fn char_count(&self) -> usize {
        self.text
            .iter()
            .map(|line| line.chars().count())
            .sum::<usize>()
            + self.text.len().saturating_sub(1)
    }

    /// The range uses character offsets, including line breaks between stored lines.
    ///
    /// # Errors
    /// Returns an error if the half-open range is reversed or exceeds the document.
    pub fn text_in_range(&self, range: std::ops::Range<usize>) -> Result<String, EEditActionError> {
        if range.start > range.end {
            return Err(EEditActionError::InvalidRange {
                start: range.start,
                end: range.end,
            });
        }
        let (start_line, start_char) = self.locate_position(range.start)?;
        let (end_line, _) = self.locate_position(range.end)?;
        Ok(self.text[start_line..=end_line]
            .iter()
            .flat_map(|line| line.chars().chain(std::iter::once('\n')))
            .skip(start_char)
            .take(range.end - range.start)
            .collect())
    }

    /// Maps a character offset to a zero-based line and Unicode scalar column.
    /// The document length is a valid position at the end of the final line.
    ///
    /// # Errors
    /// Returns `PositionOutOfBounds` when the offset exceeds the document length.
    pub fn position_to_line_column(
        &self,
        position: usize,
    ) -> Result<(usize, usize), EEditActionError> {
        self.locate_position(position)
    }

    /// Maps a zero-based line and Unicode scalar column to a character offset.
    ///
    /// # Errors
    /// Returns an error for a missing line or a column past the line's end.
    pub fn line_column_to_position(
        &self,
        line: usize,
        column: usize,
    ) -> Result<usize, EEditActionError> {
        let text = self
            .text
            .get(line)
            .ok_or(EEditActionError::LineOutOfBounds {
                line,
                line_count: self.text.len(),
            })?;

        let line_length = text.chars().count();

        if column > line_length {
            return Err(EEditActionError::ColumnOutOfBounds {
                line,
                column,
                line_length,
            });
        }

        let line_start: usize = self.text[..line]
            .iter()
            .map(|text| text.chars().count() + 1)
            .sum();

        Ok(line_start + column)
    }
}
