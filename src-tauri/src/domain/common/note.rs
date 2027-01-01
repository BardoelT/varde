//! The optional plain-text note of a statement, entry, valuation or of a record itself.

use serde::{Deserialize, Serialize};

use super::limits::MAX_NOTE_CHARS;
use crate::domain::error::DomainError;

/// The optional plain-text note of a statement, at most 2,000 characters
/// (CSD-005 REQ-10). It is kept exactly as typed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Note(String);

impl Note {
    /// Builds a note.
    ///
    /// # Errors
    /// Returns `InvestmentNoteTooLong` above 2,000 characters (CON-8); the
    /// areas map it to their own error code.
    pub fn new(text: &str) -> Result<Self, DomainError> {
        if text.chars().count() > MAX_NOTE_CHARS {
            return Err(DomainError::InvestmentNoteTooLong);
        }
        Ok(Self(text.to_owned()))
    }

    /// Whether there is no text.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The note text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The note typed for a house, debt, account or job; `None` leaves it as it is
/// (CSD-045 REQ-1, REQ-2).
///
/// # Errors
/// Returns `RecordNoteTooLong` above 2,000 characters.
pub(crate) fn typed_record_note(text: Option<&str>) -> Result<Option<Note>, DomainError> {
    text.map(|text| Note::new(text).map_err(|_| DomainError::RecordNoteTooLong))
        .transpose()
}
