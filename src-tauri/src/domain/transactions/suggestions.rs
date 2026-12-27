//! Budgets suggested from the spending of the last complete months (CSD-037
//! REQ-23 to REQ-27).

use std::collections::HashMap;

use rust_decimal::Decimal;
use serde::Serialize;

use crate::domain::common::YearMonth;
use crate::domain::error::DomainError;
use crate::domain::money::Money;

use super::budgets::{valid_amount, BudgetScope};
use super::category::CategoryId;
use super::Transactions;

/// The most months a suggestion looks back.
const MAX_WINDOW: i32 = 12;

/// One category of the suggestions (CSD-037 REQ-25).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BudgetSuggestion {
    /// The id of the category.
    pub category: String,
    /// The name of the category.
    pub name: String,
    /// The budget of the month shown, or `None` for no budget.
    pub current: Option<Money>,
    /// The average monthly spending over the window.
    pub suggested: Money,
}

/// The payload of `get_budget_suggestions` (CSD-037 section 5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BudgetSuggestions {
    /// The month shown, from which the budgets would apply.
    pub month: YearMonth,
    /// The number of months the averages are taken over.
    pub month_count: u32,
    /// A row per category with debits in the window, in the order of the
    /// category list.
    pub rows: Vec<BudgetSuggestion>,
}

/// A month as a number, so that months can be counted.
fn month_index(month: YearMonth) -> i32 {
    month.year() * 12 + i32::from(month.month()) - 1
}

impl Transactions {
    /// The index of the first month of the suggestion window and the number of
    /// months in it: the complete months before `today`, from the month of the
    /// earliest transaction on, at most the last 12.
    pub(super) fn suggestion_window(&self, today: YearMonth) -> (i32, u32) {
        let end = month_index(today);
        let first = self
            .transactions()
            .iter()
            .map(|transaction| month_index(transaction.date.year_month()))
            .min()
            .map_or(end, |earliest| earliest.max(end - MAX_WINDOW).min(end));
        (first, u32::try_from(end - first).unwrap_or(0))
    }

    /// The suggested budgets with the current budgets of `month` (CSD-037
    /// REQ-24, REQ-25).
    #[must_use]
    pub fn budget_suggestions(&self, month: YearMonth, today: YearMonth) -> BudgetSuggestions {
        let (first, month_count) = self.suggestion_window(today);
        let window = first..month_index(today);
        let mut spent: HashMap<CategoryId, Money> = HashMap::new();
        for transaction in self.transactions() {
            let Some(category) = transaction.category_id else {
                continue;
            };
            if transaction.amount.is_negative()
                && window.contains(&month_index(transaction.date.year_month()))
            {
                let sum = spent.entry(category).or_insert(Money::ZERO);
                *sum = sum.saturating_add(transaction.amount.abs());
            }
        }
        let rows = self
            .categories()
            .iter()
            .filter_map(|category| {
                let sum = spent.get(&category.id)?;
                let average = sum.value().checked_div(Decimal::from(month_count))?;
                Some(BudgetSuggestion {
                    category: category.id.to_string(),
                    name: category.name.clone(),
                    current: self
                        .budgets()
                        .iter()
                        .find(|budget| budget.category_id == category.id)
                        .and_then(|budget| budget.amount_in(month)),
                    suggested: Money::round_half_up(average)?,
                })
            })
            .collect();
        BudgetSuggestions {
            month,
            month_count,
            rows,
        }
    }

    /// Sets every item from `month` on; nothing changes when one of them is
    /// not valid (CSD-037 REQ-26, REQ-27).
    ///
    /// # Errors
    /// Returns `BudgetCategoryUnknown` or `BudgetAmountInvalid`.
    pub fn apply_budget_suggestions(
        &mut self,
        month: YearMonth,
        items: &[(CategoryId, Money)],
    ) -> Result<(), DomainError> {
        for (category, amount) in items {
            if !self.has_category(*category) {
                return Err(DomainError::BudgetCategoryUnknown);
            }
            valid_amount(*amount)?;
        }
        for (category, amount) in items {
            self.set_budget(*category, month, *amount, BudgetScope::From)?;
        }
        Ok(())
    }
}
