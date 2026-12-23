//! Pension savings of the adults (CSD-040 REQ-1 to REQ-3).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use time::macros::format_description;
use time::Date;

use super::Income;
use crate::domain::common::{Id, IdKind, Note};
use crate::domain::error::DomainError;
use crate::domain::household::PersonId;
use crate::domain::money::Money;

time::serde::format_description!(iso_date, Date, "[year]-[month]-[day]");

/// Identifies a pension saving.
pub type PensionSavingId = Id<PensionSaving>;

impl IdKind for PensionSaving {
    fn not_found() -> DomainError {
        DomainError::PensionSavingNotFound
    }
}

/// Money an adult put into a pension themselves. It counts in the calendar
/// year of its date.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PensionSaving {
    /// Identifier of the record.
    pub id: PensionSavingId,
    /// The adult who saved.
    pub person: PersonId,
    /// The day of the deposit.
    #[serde(with = "iso_date")]
    pub date: Date,
    /// The amount, above 0.00.
    pub amount: Money,
    /// Optional plain text.
    #[serde(default)]
    pub note: Note,
}

/// The fields of a pension saving as typed: the date as `dd/mm/yyyy` and the
/// amount in canonical decimal text.
#[derive(Clone, Debug)]
pub struct PensionSavingInput {
    /// The adult; the caller has checked the role.
    pub person: PersonId,
    /// The day of the deposit.
    pub date: String,
    /// The amount.
    pub amount: String,
    /// Optional plain text.
    pub note: String,
}

/// An extra or saved amount typed by the user: above 0.00, rounded to cents.
///
/// # Errors
/// Returns `PensionSavingAmountInvalid`.
pub fn parse_saving_amount(text: &str) -> Result<Money, DomainError> {
    let invalid = |_| DomainError::PensionSavingAmountInvalid;
    let amount = Money::parse_decimal(text)
        .and_then(Money::from_decimal)
        .map_err(invalid)?;
    if amount.value() <= Decimal::ZERO || amount > Money::MAX_BALANCE {
        return Err(DomainError::PensionSavingAmountInvalid);
    }
    Ok(amount)
}

impl PensionSavingInput {
    fn record(&self, id: PensionSavingId) -> Result<PensionSaving, DomainError> {
        let date = Date::parse(
            self.date.trim(),
            format_description!("[day]/[month]/[year]"),
        )
        .map_err(|_| DomainError::PensionSavingDateInvalid)?;
        Ok(PensionSaving {
            id,
            person: self.person,
            date,
            amount: parse_saving_amount(&self.amount)?,
            note: Note::new(&self.note).map_err(|_| DomainError::PensionSavingNoteTooLong)?,
        })
    }
}

impl Income {
    /// All pension savings, newest first.
    #[must_use]
    pub fn pension_savings(&self) -> Vec<&PensionSaving> {
        let mut savings: Vec<&PensionSaving> = self.pension_savings.iter().collect();
        savings.sort_by_key(|saving| std::cmp::Reverse(saving.date));
        savings
    }

    /// Adds a pension saving.
    ///
    /// # Errors
    /// Returns the error of the first invalid field.
    pub fn add_pension_saving(
        &mut self,
        input: &PensionSavingInput,
    ) -> Result<PensionSaving, DomainError> {
        let saving = input.record(PensionSavingId::new())?;
        self.pension_savings.push(saving.clone());
        Ok(saving)
    }

    /// Changes a pension saving; a refused change alters nothing.
    ///
    /// # Errors
    /// Returns `PensionSavingNotFound` or the error of the first invalid field.
    pub fn update_pension_saving(
        &mut self,
        id: PensionSavingId,
        input: &PensionSavingInput,
    ) -> Result<PensionSaving, DomainError> {
        let slot = self
            .pension_savings
            .iter_mut()
            .find(|saving| saving.id == id)
            .ok_or(DomainError::PensionSavingNotFound)?;
        *slot = input.record(id)?;
        Ok(slot.clone())
    }

    /// Removes a pension saving.
    ///
    /// # Errors
    /// Returns `PensionSavingNotFound`.
    pub fn delete_pension_saving(&mut self, id: PensionSavingId) -> Result<(), DomainError> {
        let before = self.pension_savings.len();
        self.pension_savings.retain(|saving| saving.id != id);
        if self.pension_savings.len() == before {
            return Err(DomainError::PensionSavingNotFound);
        }
        Ok(())
    }
}
