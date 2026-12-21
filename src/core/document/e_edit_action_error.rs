use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EEditActionError {
    ReadOnlyDocument,
    NotGeneratedDocument,
    PositionOutOfBounds {
        position: usize,
        document_length: usize,
    },
    InvalidRange {
        start: usize,
        end: usize,
    },
    LineOutOfBounds {
        line: usize,
        line_count: usize,
    },
    ColumnOutOfBounds {
        line: usize,
        column: usize,
        line_length: usize,
    },
}

impl fmt::Display for EEditActionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnlyDocument => formatter.write_str("document is read-only"),
            Self::NotGeneratedDocument => formatter.write_str("document is not a generated buffer"),
            Self::PositionOutOfBounds {
                position,
                document_length,
            } => {
                write!(
                    formatter,
                    "position {position} exceeds document length {document_length}"
                )
            }
            Self::InvalidRange { start, end } => {
                write!(formatter, "range start {start} exceeds range end {end}")
            }
            Self::LineOutOfBounds { line, line_count } => {
                write!(
                    formatter,
                    "line {line} is outside the document's {line_count} lines"
                )
            }
            Self::ColumnOutOfBounds {
                line,
                column,
                line_length,
            } => {
                write!(
                    formatter,
                    "column {column} exceeds length {line_length} of line {line}"
                )
            }
        }
    }
}

impl Error for EEditActionError {}
