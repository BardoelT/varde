//! All the data of one project: the areas and the settings, as stored in the project file.

use super::bank_accounts::BankAccounts;
use super::debts::Debts;
use super::expenses::Expenses;
use super::household::{Household, ItemIndex, ItemKey, ItemKind};
use super::houses::Houses;
use super::income::Income;
use super::investments::Investments;
use super::settings::Settings;
use super::transactions::Transactions;

/// Everything a project file holds: the income data, the investments, the bank
/// accounts, the debts, the expenses, the houses, the bank transactions and
/// the project settings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectData {
    /// The income data.
    pub income: Income,
    /// The investment data.
    pub investments: Investments,
    /// The bank account data.
    pub bank_accounts: BankAccounts,
    /// The debt data.
    pub debts: Debts,
    /// The house data.
    pub houses: Houses,
    /// The expense data.
    pub expenses: Expenses,
    /// The project settings.
    pub settings: Settings,
    /// The bank transactions, their categories and the rules (CSD-032).
    pub transactions: Transactions,
    /// The people and who owns what (CSD-041).
    pub household: Household,
}

impl ProjectData {
    /// Every item that has owners, with its name.
    #[must_use]
    pub fn item_index(&self) -> ItemIndex {
        let mut items = Vec::new();
        for job in self.income.jobs() {
            items.push((ItemKey::new(ItemKind::Job, job.id), job.employer.clone()));
        }
        for account in self.bank_accounts.accounts() {
            items.push((
                ItemKey::new(ItemKind::BankAccount, account.id),
                account.name.clone(),
            ));
        }
        for account in self.investments.accounts() {
            items.push((
                ItemKey::new(ItemKind::Investment, account.id),
                account.name.clone(),
            ));
        }
        for house in self.houses.houses() {
            items.push((ItemKey::new(ItemKind::House, house.id), house.name.clone()));
        }
        for debt in self.debts.debts() {
            items.push((ItemKey::new(ItemKind::Debt, debt.id), debt.name.clone()));
        }
        ItemIndex::new(items).with_savers(
            self.income
                .pension_savings()
                .iter()
                .map(|saving| saving.person)
                .collect(),
        )
    }
}
