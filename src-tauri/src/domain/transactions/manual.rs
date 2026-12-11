//! Adding and editing a transaction by hand (CSD-032 REQ-37).

use std::sync::Arc;

use crate::domain::error::DomainError;
use crate::domain::money::Money;

use super::category::{fields_of, CompiledRules};
use super::transaction::MAX_FIELD_CHARS;
use super::{AccountId, CategoryId, Transaction, TransactionDate, TransactionId, Transactions};

/// What the user typed for a transaction (CSD-032 REQ-37); Rust checks it, the
/// frontend never does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionEntry {
    /// The day of the transaction.
    pub date: TransactionDate,
    /// The signed amount, a debit negative; never zero.
    pub amount: Money,
    /// The counterparty name as typed.
    pub counterparty_name: String,
    /// The description as typed.
    pub description: String,
}

/// The category a transaction added by hand gets (CSD-032 REQ-37).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewCategory {
    /// The rules decide, as for an import; the transaction is not manual.
    Automatic,
    /// A chosen category, `None` for Uncategorized; the transaction is manual.
    Chosen(Option<CategoryId>),
}

impl TransactionEntry {
    /// Checks the texts and trims them, so every stored text is trimmed (REQ-7).
    fn checked(self) -> Result<Self, DomainError> {
        let counterparty_name = self.counterparty_name.trim().to_owned();
        let description = self.description.trim().to_owned();
        if counterparty_name.is_empty() && description.is_empty() {
            return Err(DomainError::TransactionTextRequired);
        }
        if counterparty_name.chars().count() > MAX_FIELD_CHARS
            || description.chars().count() > MAX_FIELD_CHARS
        {
            return Err(DomainError::TransactionTextTooLong);
        }
        if self.amount.is_zero() {
            return Err(DomainError::TransactionAmountInvalid);
        }
        Ok(Self {
            counterparty_name,
            description,
            ..self
        })
    }
}

impl Transactions {
    /// Adds a transaction typed by the user to `account`: a generated bank
    /// reference `manual-<id>`, empty IBAN, own account and payment method, and
    /// no duplicate check (REQ-37).
    ///
    /// # Errors
    /// Returns `TransactionAccountNotFound`, `TransactionCategoryInvalid` or the
    /// violated rule of the texts and the amount.
    pub fn add_transaction(
        &mut self,
        account: AccountId,
        entry: TransactionEntry,
        category: NewCategory,
    ) -> Result<Transaction, DomainError> {
        if !self.has_account(account) {
            return Err(DomainError::TransactionAccountNotFound);
        }
        let entry = entry.checked()?;
        let (category_id, manual) = match category {
            NewCategory::Automatic => {
                let compiled = CompiledRules::new(&self.rules);
                let fields = fields_of(&entry.counterparty_name, &entry.description);
                (compiled.category_of(entry.date, &fields), false)
            }
            NewCategory::Chosen(chosen) => {
                self.check_category(chosen)?;
                (chosen, true)
            }
        };
        let id = TransactionId::new();
        let transaction = Transaction {
            id,
            account_id: account,
            date: entry.date,
            amount: entry.amount,
            counterparty_name: entry.counterparty_name,
            counterparty_iban: String::new(),
            description: entry.description,
            own_account: String::new(),
            reference: format!("manual-{id}"),
            payment_method: String::new(),
            category_id,
            manual,
        };
        Arc::make_mut(&mut self.list).push(transaction.clone());
        Ok(transaction)
    }

    /// Changes the date, amount, counterparty, description and category of a
    /// transaction; its id, account and bank reference stay. When `category` is
    /// the category it already has, a transaction that is not manual gets the
    /// category of the rules again if its date, counterparty or description
    /// changed, and a manual one keeps its category; another category is stored
    /// and makes the transaction manual (REQ-37).
    ///
    /// # Errors
    /// Returns `TransactionNotFound`, `TransactionCategoryInvalid` or the
    /// violated rule of the texts and the amount.
    pub fn edit_transaction(
        &mut self,
        id: TransactionId,
        entry: TransactionEntry,
        category: Option<CategoryId>,
    ) -> Result<Transaction, DomainError> {
        let position = self
            .list
            .iter()
            .position(|transaction| transaction.id == id)
            .ok_or(DomainError::TransactionNotFound)?;
        let entry = entry.checked()?;
        self.check_category(category)?;
        let compiled = CompiledRules::new(&self.rules);
        let list = Arc::make_mut(&mut self.list);
        let transaction = list
            .get_mut(position)
            .ok_or(DomainError::TransactionNotFound)?;
        let text_changed = transaction.date != entry.date
            || transaction.counterparty_name != entry.counterparty_name
            || transaction.description != entry.description;
        if category != transaction.category_id {
            transaction.category_id = category;
            transaction.manual = true;
        } else if text_changed && !transaction.manual {
            let fields = fields_of(&entry.counterparty_name, &entry.description);
            transaction.category_id = compiled.category_of(entry.date, &fields);
        }
        transaction.date = entry.date;
        transaction.amount = entry.amount;
        transaction.counterparty_name = entry.counterparty_name;
        transaction.description = entry.description;
        Ok(transaction.clone())
    }

    /// A category choice must be Uncategorized or an existing category.
    fn check_category(&self, category: Option<CategoryId>) -> Result<(), DomainError> {
        if category.is_some_and(|category| !self.has_category(category)) {
            return Err(DomainError::TransactionCategoryInvalid);
        }
        Ok(())
    }
}
