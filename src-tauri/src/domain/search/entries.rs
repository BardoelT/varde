//! The records of a project as things the search can find: the texts a query is
//! matched against, the name and the secondary text shown (CSD-039 REQ-4).
//! No amount and no note is ever put in an entry (REQ-13, NG-8).

use serde::Serialize;

use super::{fold, Entry, Kind, SearchResult, Status};
use crate::domain::common::wire_name;
use crate::domain::household::Role;
use crate::domain::income::Entry as IncomeEntry;
use crate::domain::project_data::ProjectData;
use crate::domain::transactions::{Bank, Category, CategoryId};

/// Every record of the project as a search entry.
pub(super) fn all(data: &ProjectData) -> Vec<Entry> {
    let mut entries = Vec::new();
    people(data, &mut entries);
    income(data, &mut entries);
    investments(data, &mut entries);
    bank_accounts(data, &mut entries);
    houses(data, &mut entries);
    debts(data, &mut entries);
    expenses(data, &mut entries);
    transactions(data, &mut entries);
    entries
}

/// A new entry. `texts` are folded here, so a query only needs folding once.
fn entry(
    kind: Kind,
    id: String,
    name: &str,
    detail: Option<&str>,
    status: Option<Status>,
    texts: &[&str],
) -> Entry {
    Entry {
        result: SearchResult {
            kind,
            id,
            name: name.to_owned(),
            detail: detail.filter(|text| !text.is_empty()).map(str::to_owned),
            detail_is_label: false,
            status,
        },
        texts: texts
            .iter()
            .filter(|text| !text.is_empty())
            .map(|text| fold(text))
            .collect(),
    }
}

/// The date `YYYY-MM-DD` as the user types it (`dd/mm/yyyy`) and as a month
/// (`YYYY-MM`), so a date is found either way (REQ-6).
fn date_texts(iso: &str) -> Vec<String> {
    let mut parts = iso.splitn(3, '-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(year), Some(month), Some(day)) => {
            vec![format!("{day}/{month}/{year}"), format!("{year}-{month}")]
        }
        _ => vec![iso.to_owned()],
    }
}

/// The serde text of a date type, which writes `YYYY-MM-DD`.
fn iso_of<T: Serialize>(date: &T) -> String {
    wire_name(date)
}

/// The people of the household, found by name; the role is the secondary text
/// (CSD-039 REQ-4, CSD-041 REQ-16).
fn people(data: &ProjectData, entries: &mut Vec<Entry>) {
    for person in data.household.people() {
        let mut found = entry(
            Kind::Person,
            person.id.to_string(),
            &person.name,
            Some(match person.role {
                Role::Adult => "Adult",
                Role::Child => "Child",
            }),
            None,
            &[&person.name],
        );
        found.result.detail_is_label = true;
        entries.push(found);
    }
}

fn income(data: &ProjectData, entries: &mut Vec<Entry>) {
    for job in data.income.jobs() {
        let title = job.title.as_deref().unwrap_or_default();
        entries.push(entry(
            Kind::Job,
            job.id.to_string(),
            &job.employer,
            Some(title),
            None,
            &[&job.employer, title],
        ));
    }
    for (job, item) in data.income.all_entries() {
        let period = match item {
            IncomeEntry::Paycheck(paycheck) => paycheck.month.to_string(),
            IncomeEntry::AnnualStatement(statement) => statement.year.to_string(),
        };
        entries.push(entry(
            Kind::Paycheck,
            format!("{}|{period}", job.id),
            &period,
            Some(&job.employer),
            None,
            &[&job.employer, &period],
        ));
    }
}

fn investments(data: &ProjectData, entries: &mut Vec<Entry>) {
    for account in data.investments.accounts() {
        entries.push(entry(
            Kind::InvestmentAccount,
            account.id.to_string(),
            &account.name,
            None,
            None,
            &[&account.name],
        ));
    }
    for (account, statement) in data.investments.all_statements() {
        let period = statement.period.to_string();
        entries.push(entry(
            Kind::InvestmentStatement,
            format!("{}|{period}", account.id),
            &period,
            Some(&account.name),
            None,
            &[&account.name, &period],
        ));
    }
}

fn bank_accounts(data: &ProjectData, entries: &mut Vec<Entry>) {
    for account in data.bank_accounts.accounts() {
        entries.push(entry(
            Kind::BankAccount,
            account.id.to_string(),
            &account.name,
            None,
            None,
            &[&account.name],
        ));
    }
    for (account, bank_entry) in data.bank_accounts.all_entries() {
        let period = bank_entry.period.to_string();
        entries.push(entry(
            Kind::BankEntry,
            format!("{}|{period}", account.id),
            &period,
            Some(&account.name),
            None,
            &[&account.name, &period],
        ));
    }
}

fn houses(data: &ProjectData, entries: &mut Vec<Entry>) {
    for house in data.houses.houses() {
        let status = house.sale.is_some().then_some(Status::Sold);
        entries.push(entry(
            Kind::House,
            house.id.to_string(),
            &house.name,
            None,
            status,
            &[&house.name],
        ));
    }
    for (house, valuation) in data.houses.all_valuations() {
        let period = valuation.period.to_string();
        entries.push(entry(
            Kind::HouseValuation,
            format!("{}|{period}", house.id),
            &period,
            Some(&house.name),
            None,
            &[&house.name, &period],
        ));
    }
}

fn debts(data: &ProjectData, entries: &mut Vec<Entry>) {
    for debt in data.debts.debts() {
        let house = debt
            .house_id()
            .and_then(|id| data.houses.get(id))
            .map(|house| house.name.as_str());
        let status = debt.settlement().is_some().then_some(Status::Settled);
        entries.push(entry(
            Kind::Debt,
            debt.id.to_string(),
            &debt.name,
            house,
            status,
            &[&debt.name, house.unwrap_or_default()],
        ));
    }
    for (debt, statement) in data.debts.all_statements() {
        let period = statement.period.to_string();
        entries.push(entry(
            Kind::DebtStatement,
            format!("{}|{period}", debt.id),
            &period,
            Some(&debt.name),
            None,
            &[&debt.name, &period],
        ));
    }
}

fn expenses(data: &ProjectData, entries: &mut Vec<Entry>) {
    for expense in data.expenses.list_filtered(None).expenses {
        let category = wire_name(&expense.category);
        let dates = date_texts(&iso_of(&expense.date));
        let mut texts: Vec<&str> = vec![&expense.name, &category];
        texts.extend(dates.iter().map(String::as_str));
        let mut found = entry(
            Kind::Expense,
            expense.id.to_string(),
            &expense.name,
            Some(&category),
            None,
            &texts,
        );
        found.result.detail_is_label = true;
        entries.push(found);
    }
}

fn transactions(data: &ProjectData, entries: &mut Vec<Entry>) {
    let store = &data.transactions;
    let category_name = |id: Option<CategoryId>| -> String {
        id.and_then(|id| store.categories().iter().find(|category| category.id == id))
            .map_or_else(String::new, |category: &Category| category.name.clone())
    };
    for account in store.accounts() {
        let bank = match account.bank {
            Bank::Knab => "Knab",
            Bank::AbnAmro => "ABN AMRO",
            Bank::Other => "",
        };
        entries.push(entry(
            Kind::TransactionAccount,
            account.id.to_string(),
            &account.name,
            None,
            None,
            &[&account.name, bank],
        ));
    }
    for category in store.categories() {
        entries.push(entry(
            Kind::Category,
            category.id.to_string(),
            &category.name,
            None,
            None,
            &[&category.name],
        ));
    }
    for rule in store.rules() {
        let category = category_name(Some(rule.category_id));
        entries.push(entry(
            Kind::Rule,
            rule.id.to_string(),
            &rule.text,
            Some(&category),
            None,
            &[&rule.text, &category],
        ));
    }
    for transaction in store.transactions() {
        let account = store
            .accounts()
            .iter()
            .find(|account| account.id == transaction.account_id)
            .map_or("", |account| account.name.as_str());
        let category = category_name(transaction.category_id);
        let dates = date_texts(&iso_of(&transaction.date));
        let name = if transaction.counterparty_name.is_empty() {
            &transaction.description
        } else {
            &transaction.counterparty_name
        };
        let mut texts: Vec<&str> = vec![
            &transaction.counterparty_name,
            &transaction.description,
            &category,
        ];
        texts.extend(dates.iter().map(String::as_str));
        entries.push(entry(
            Kind::Transaction,
            transaction.id.to_string(),
            name,
            Some(account),
            None,
            &texts,
        ));
    }
    for budget in store.budgets() {
        let category = category_name(Some(budget.category_id));
        let mut months: Vec<String> = budget
            .from
            .iter()
            .filter_map(|from| from.month)
            .chain(budget.only.iter().map(|only| only.month))
            .map(|month| month.to_string())
            .collect();
        months.sort();
        months.dedup();
        let mut texts: Vec<&str> = vec![&category];
        texts.extend(months.iter().map(String::as_str));
        entries.push(entry(
            Kind::Budget,
            budget.category_id.to_string(),
            &category,
            None,
            None,
            &texts,
        ));
    }
}
