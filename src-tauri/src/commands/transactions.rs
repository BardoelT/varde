#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;

use super::{typed_amount, AppState};
use crate::domain::money::Money;
use crate::domain::transactions::{
    parse_budget_amount, parse_budget_month, parse_budget_year, Account, AccountId, Bank,
    BudgetScope, BudgetSuggestions, BudgetYear, BudgetsView, CategorisationSummary, Category,
    CategoryId, Granularity, ImportSummary, NewCategory, ReapplyScope, Rule, RuleDraft, RuleId,
    RulePeriod, RuleSuggestions, SpendingPeriod, SpendingPeriods, SpendingShares, Transaction,
    TransactionDate, TransactionEntry, TransactionFilter, TransactionFilterInput, TransactionId,
    TransactionInsights, TransactionList, TransactionYearlyTotal, Transactions,
    UNCATEGORIZED_ENTITY,
};
use crate::domain::DomainError;
use crate::error::AppError;
use crate::storage::{Preferences, Record, StepLabel, StorageError, MAX_FILE_BYTES};

/// Rows the page shows before "Load more" (CSD-032 REQ-15).
const PAGE_ROWS: usize = 200;

/// Largest export the app reads, a bound on untrusted input.
const MAX_EXPORT_BYTES: u64 = 50 * 1024 * 1024;

const FILTER_NAME: &str = "Bank export (CSV, TAB)";
const FILTER_EXTENSIONS: &[&str] = &["csv", "tab", "txt"];

/// The filter of a list command as the frontend sent it, with the typed
/// amounts read in the number format of the app.
fn resolved_filter(
    filter: Option<TransactionFilterInput>,
    preferences: &Preferences,
) -> Option<TransactionFilter> {
    filter.map(|input| input.resolve(preferences.load_number_format()))
}

/// A category id as the frontend sends it for a transaction: empty or missing
/// means Uncategorized (CSD-032 REQ-11).
fn optional_category(text: Option<&str>) -> Result<Option<CategoryId>, DomainError> {
    text.filter(|text| !text.is_empty())
        .map(CategoryId::parse)
        .transpose()
}

/// Shows the native "open" dialog for a CSV file. Returns `None` when cancelled.
fn pick_export<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.dialog()
        .file()
        .add_filter(FILTER_NAME, FILTER_EXTENSIONS)
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
}

/// Reads an export as UTF-8 text, refusing anything that is not a regular file
/// or is larger than [`MAX_EXPORT_BYTES`]. The error never names the path.
fn read_export(path: &Path) -> Result<String, DomainError> {
    let unreadable = |_: io::Error| DomainError::TransactionImportUnreadable;
    let file = File::open(path).map_err(unreadable)?;
    let metadata = file.metadata().map_err(unreadable)?;
    if !metadata.is_file() || metadata.len() > MAX_EXPORT_BYTES {
        return Err(DomainError::TransactionImportUnreadable);
    }
    let mut text = String::new();
    file.take(MAX_EXPORT_BYTES)
        .read_to_string(&mut text)
        .map_err(unreadable)?;
    Ok(text)
}

/// Picks a file with `ask_path`, reads it and imports it into the account as
/// one undo step. `None` means the user cancelled (CSD-032 REQ-1, REQ-6,
/// CSD-034 REQ-3). The project is not locked while the dialog is open.
pub(crate) fn import_flow(
    state: &AppState,
    account_id: &str,
    ask_path: impl FnOnce() -> Option<PathBuf>,
) -> Result<Option<ImportSummary>, AppError> {
    import_flow_limited(state, account_id, ask_path, MAX_FILE_BYTES)
}

/// [`import_flow`] with the size limit of the project file given. An import
/// that would make the project file larger than `max_bytes` adds nothing and
/// fails with `PROJECT_TOO_LARGE`, so a project is never saved that cannot be
/// opened again (CSD-002 REQ-27).
pub(crate) fn import_flow_limited(
    state: &AppState,
    account_id: &str,
    ask_path: impl FnOnce() -> Option<PathBuf>,
    max_bytes: u64,
) -> Result<Option<ImportSummary>, AppError> {
    let account = AccountId::parse(account_id)?;
    // An account without an import is refused before the dialog opens (CSD-034 REQ-11).
    state.project()?.transactions().importable_bank(account)?;
    let Some(path) = ask_path() else {
        return Ok(None);
    };
    let text = read_export(&path)?;
    let mut project = state.edit(StepLabel::import(Record::Transactions))?;
    let (settings, transactions) = project.settings_and_transactions_mut();
    let currency = settings.currency;
    let summary = transactions.import(account, &text, currency)?;
    if project.file_size()? > max_bytes {
        project.discard();
        return Err(StorageError::ProjectTooLarge.into());
    }
    Ok(Some(summary))
}

/// Imports a Knab CSV or an ABN AMRO TAB file chosen in a native dialog into
/// an account (CSD-032 REQ-1 to REQ-6, REQ-34, CSD-034 REQ-3).
#[tauri::command(async)]
pub fn import_transactions<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    account_id: String,
) -> Result<Option<ImportSummary>, AppError> {
    import_flow(&state, &account_id, || pick_export(&app))
}

/// The transactions that pass the filter, newest first, `limit` rows of them
/// (200 when not given), with the count and total of all matches (REQ-15).
#[tauri::command]
pub fn list_transactions(
    state: State<'_, AppState>,
    filter: Option<TransactionFilterInput>,
    manual_only: Option<bool>,
    limit: Option<usize>,
    preferences: State<'_, Preferences>,
) -> Result<TransactionList, AppError> {
    let filter = resolved_filter(filter, &preferences);
    let project = state.project()?;
    Ok(project.transactions().list_filtered(
        filter.as_ref(),
        manual_only.unwrap_or(false),
        limit.unwrap_or(PAGE_ROWS),
    ))
}

/// The transactions behind the count of a category, newest first, `limit` rows
/// of them (CSD-032 REQ-39).
#[tauri::command]
pub fn list_category_transactions(
    state: State<'_, AppState>,
    category_id: String,
    limit: Option<usize>,
) -> Result<TransactionList, AppError> {
    let id = CategoryId::parse(&category_id)?;
    let project = state.project()?;
    Ok(project
        .transactions()
        .category_transactions(id, limit.unwrap_or(PAGE_ROWS))?)
}

/// The transactions behind the count of a rule, newest first, `limit` rows of
/// them (CSD-032 REQ-39).
#[tauri::command]
pub fn list_rule_transactions(
    state: State<'_, AppState>,
    rule_id: String,
    limit: Option<usize>,
) -> Result<TransactionList, AppError> {
    let id = RuleId::parse(&rule_id)?;
    let project = state.project()?;
    Ok(project
        .transactions()
        .rule_transactions(id, limit.unwrap_or(PAGE_ROWS))?)
}

/// Yearly totals over all transactions, newest year first (CSD-032 REQ-24).
#[tauri::command]
pub fn yearly_transaction_totals(
    state: State<'_, AppState>,
) -> Result<Vec<TransactionYearlyTotal>, AppError> {
    let project = state.project()?;
    Ok(project.transactions().yearly_totals())
}

/// What was spent per category, per year or per month, computed from the
/// project as it is now, saved or not (CSD-033 REQ-13).
#[tauri::command]
pub fn get_transaction_insights(
    state: State<'_, AppState>,
    granularity: Option<Granularity>,
) -> Result<TransactionInsights, AppError> {
    let today = state.today();
    let project = state.project()?;
    Ok(project
        .transactions()
        .insights(granularity.unwrap_or_default(), today))
}

/// The years and months that have at least one debit, newest first, for the
/// dropdowns of the donut charts (CSD-032 REQ-35).
#[tauri::command]
pub fn transaction_spending_periods(
    state: State<'_, AppState>,
) -> Result<SpendingPeriods, AppError> {
    let project = state.project()?;
    Ok(project.transactions().spending_periods())
}

/// What was spent per category in one year (`2026`) or month (`2026-11`), for
/// a donut chart (CSD-032 REQ-35).
#[tauri::command]
pub fn transaction_spending_shares(
    state: State<'_, AppState>,
    period: String,
) -> Result<SpendingShares, AppError> {
    let period = SpendingPeriod::parse(&period)?;
    let project = state.project()?;
    Ok(project.transactions().spending_shares(period))
}

/// Sets the category of a transaction by hand; no category means
/// Uncategorized (REQ-11).
#[tauri::command]
pub fn set_transaction_category(
    state: State<'_, AppState>,
    transaction_id: String,
    category_id: Option<String>,
) -> Result<(), AppError> {
    let id = TransactionId::parse(&transaction_id)?;
    let category = optional_category(category_id.as_deref())?;
    let mut project = state.edit(StepLabel::edit(Record::Transaction))?;
    project.transactions_mut().set_category(id, category)?;
    Ok(())
}

/// The typed fields of the dialog "Add transaction" and "Edit transaction":
/// the date as `dd/mm/yyyy` and the amount in the number format of the app
/// (CSD-032 REQ-37). Rust validates them.
fn typed_entry(
    preferences: &Preferences,
    date: &str,
    amount: &str,
    counterparty_name: String,
    description: String,
) -> Result<TransactionEntry, DomainError> {
    let date = TransactionDate::parse_typed(date).ok_or(DomainError::TransactionDateInvalid)?;
    let amount = Money::parse(&typed_amount(preferences.load_number_format(), amount))
        .map_err(|_| DomainError::TransactionAmountInvalid)?;
    Ok(TransactionEntry {
        date,
        amount,
        counterparty_name,
        description,
    })
}

/// A category of the dialog: a category id, or `uncategorized` (REQ-37).
fn chosen_category(text: &str) -> Result<Option<CategoryId>, DomainError> {
    if text == UNCATEGORIZED_ENTITY {
        return Ok(None);
    }
    CategoryId::parse(text)
        .map(Some)
        .map_err(|_| DomainError::TransactionCategoryInvalid)
}

/// Adds a transaction typed by the user to an account as one undo step. The
/// `category` is `automatic`, `uncategorized` or a category id (CSD-032 REQ-37).
#[tauri::command]
#[allow(
    clippy::too_many_arguments,
    reason = "one argument per field of the dialog keeps the payload flat like the other commands"
)]
pub fn add_transaction(
    state: State<'_, AppState>,
    preferences: State<'_, Preferences>,
    account_id: String,
    date: String,
    amount: String,
    counterparty_name: String,
    description: String,
    category: String,
) -> Result<Transaction, AppError> {
    let account = AccountId::parse(&account_id)?;
    let entry = typed_entry(&preferences, &date, &amount, counterparty_name, description)?;
    let category = if category == "automatic" {
        NewCategory::Automatic
    } else {
        NewCategory::Chosen(chosen_category(&category)?)
    };
    let mut project = state.edit(StepLabel::add(Record::Transaction))?;
    Ok(project
        .transactions_mut()
        .add_transaction(account, entry, category)?)
}

/// Changes the date, amount, counterparty, description and category of a
/// transaction as one undo step (CSD-032 REQ-37).
#[tauri::command]
#[allow(
    clippy::too_many_arguments,
    reason = "one argument per field of the dialog keeps the payload flat like the other commands"
)]
pub fn edit_transaction(
    state: State<'_, AppState>,
    preferences: State<'_, Preferences>,
    transaction_id: String,
    date: String,
    amount: String,
    counterparty_name: String,
    description: String,
    category: String,
) -> Result<Transaction, AppError> {
    let id = TransactionId::parse(&transaction_id)?;
    let entry = typed_entry(&preferences, &date, &amount, counterparty_name, description)?;
    let category = chosen_category(&category)?;
    let mut project = state.edit(StepLabel::edit(Record::Transaction))?;
    Ok(project
        .transactions_mut()
        .edit_transaction(id, entry, category)?)
}

/// Takes the manual mark off a transaction; its category stays (REQ-11).
#[tauri::command]
pub fn unset_transaction_manual(
    state: State<'_, AppState>,
    transaction_id: String,
) -> Result<(), AppError> {
    let id = TransactionId::parse(&transaction_id)?;
    let mut project = state.edit(StepLabel::edit(Record::Transaction))?;
    project.transactions_mut().unset_manual(id)?;
    Ok(())
}

#[tauri::command]
pub fn delete_transaction(
    state: State<'_, AppState>,
    transaction_id: String,
) -> Result<(), AppError> {
    let id = TransactionId::parse(&transaction_id)?;
    let mut project = state.edit(StepLabel::delete(Record::Transaction))?;
    project.transactions_mut().delete_transaction(id)?;
    Ok(())
}

/// The most ids one bulk command takes, a bound on what the frontend can send.
const MAX_BULK_IDS: usize = 200_000;

fn parse_ids(texts: &[String]) -> Result<Vec<TransactionId>, AppError> {
    if texts.len() > MAX_BULK_IDS {
        return Err(DomainError::TransactionInputTooLarge.into());
    }
    texts
        .iter()
        .map(|text| TransactionId::parse(text).map_err(AppError::from))
        .collect()
}

/// The ids of every transaction that passes the filters of the list, for
/// "select all in the filter" (REQ-28).
#[tauri::command]
pub fn list_transaction_ids(
    state: State<'_, AppState>,
    filter: Option<TransactionFilterInput>,
    manual_only: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<Vec<TransactionId>, AppError> {
    let filter = resolved_filter(filter, &preferences);
    let project = state.project()?;
    Ok(project
        .transactions()
        .matching_ids(filter.as_ref(), manual_only.unwrap_or(false)))
}

/// Sets the category of the chosen transactions by hand, as one change; no
/// category means Uncategorized. Returns how many were set (REQ-28).
#[tauri::command]
pub fn set_transactions_category(
    state: State<'_, AppState>,
    transaction_ids: Vec<String>,
    category_id: Option<String>,
) -> Result<usize, AppError> {
    let ids = parse_ids(&transaction_ids)?;
    let category = optional_category(category_id.as_deref())?;
    let mut project = state.edit(StepLabel::edit(Record::Transactions))?;
    Ok(project
        .transactions_mut()
        .set_category_of_many(&ids, category)?)
}

/// Deletes the chosen transactions and nothing else, as one change. Returns
/// how many were deleted (REQ-28).
#[tauri::command]
pub fn delete_transactions(
    state: State<'_, AppState>,
    transaction_ids: Vec<String>,
) -> Result<usize, AppError> {
    let ids = parse_ids(&transaction_ids)?;
    let mut project = state.edit(StepLabel::delete(Record::Transactions))?;
    Ok(project.transactions_mut().delete_many(&ids)?)
}

/// An account with the number of transactions in it (CSD-034 REQ-1).
#[derive(Serialize)]
pub struct AccountRow {
    #[serde(flatten)]
    account: Account,
    transaction_count: usize,
}

fn account_rows(transactions: &Transactions) -> Vec<AccountRow> {
    transactions
        .account_rows()
        .into_iter()
        .map(|(account, transaction_count)| AccountRow {
            account: account.clone(),
            transaction_count,
        })
        .collect()
}

/// The accounts, in the order they were added, each with its number of
/// transactions (CSD-034 REQ-1).
#[tauri::command]
pub fn list_transaction_accounts(state: State<'_, AppState>) -> Result<Vec<AccountRow>, AppError> {
    let project = state.project()?;
    Ok(account_rows(project.transactions()))
}

/// Adds an account (CSD-034 REQ-2).
#[tauri::command]
pub fn add_transaction_account(
    state: State<'_, AppState>,
    name: String,
    bank: Option<String>,
) -> Result<Account, AppError> {
    let bank = parse_bank(bank.as_deref())?;
    let mut project = state.edit(StepLabel::add(Record::TransactionAccount))?;
    Ok(project.transactions_mut().add_account(&name, bank)?)
}

/// Changes the name and the bank of an account (CSD-034 REQ-2, REQ-10).
#[tauri::command]
pub fn edit_transaction_account(
    state: State<'_, AppState>,
    account_id: String,
    name: String,
    bank: Option<String>,
) -> Result<Account, AppError> {
    let id = AccountId::parse(&account_id)?;
    let bank = parse_bank(bank.as_deref())?;
    let mut project = state.edit(StepLabel::edit(Record::TransactionAccount))?;
    Ok(project.transactions_mut().edit_account(id, &name, bank)?)
}

/// The bank the frontend sent; a missing or unknown one is `TransactionAccountBankRequired`.
fn parse_bank(text: Option<&str>) -> Result<Bank, DomainError> {
    text.and_then(Bank::parse)
        .ok_or(DomainError::TransactionAccountBankRequired)
}

/// Deletes an account with its transactions, as one undo step, and returns
/// how many transactions went. The frontend has asked for the confirmation
/// (CSD-034 REQ-2).
#[tauri::command]
pub fn delete_transaction_account(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<usize, AppError> {
    let id = AccountId::parse(&account_id)?;
    let mut project = state.edit(StepLabel::delete(Record::TransactionAccount))?;
    Ok(project.transactions_mut().delete_account(id)?)
}

/// Removes every transaction of an account; the account, the categories and the
/// rules stay (CSD-034 REQ-4). One undo step; returns how many were removed.
#[tauri::command]
pub fn delete_account_transactions(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<usize, AppError> {
    let id = AccountId::parse(&account_id)?;
    let mut project = state.edit(StepLabel::delete(Record::Transactions))?;
    Ok(project.transactions_mut().delete_account_transactions(id)?)
}

/// A category with the number of transactions in it (REQ-30).
#[derive(Serialize)]
pub struct CategoryRow {
    #[serde(flatten)]
    category: Category,
    transaction_count: usize,
}

fn category_rows(transactions: &Transactions) -> Vec<CategoryRow> {
    transactions
        .category_rows()
        .into_iter()
        .map(|(category, transaction_count)| CategoryRow {
            category: category.clone(),
            transaction_count,
        })
        .collect()
}

/// The categories, in the order they were added, each with its number of
/// transactions; "Uncategorized" is built in and not listed (REQ-8, REQ-30).
#[tauri::command]
pub fn list_transaction_categories(
    state: State<'_, AppState>,
) -> Result<Vec<CategoryRow>, AppError> {
    let project = state.project()?;
    Ok(category_rows(project.transactions()))
}

#[tauri::command]
pub fn add_transaction_category(
    state: State<'_, AppState>,
    name: String,
) -> Result<Category, AppError> {
    let mut project = state.edit(StepLabel::add(Record::TransactionCategory))?;
    Ok(project.transactions_mut().add_category(&name)?)
}

#[tauri::command]
pub fn rename_transaction_category(
    state: State<'_, AppState>,
    category_id: String,
    name: String,
) -> Result<Category, AppError> {
    let id = editable_category(&category_id)?;
    let mut project = state.edit(StepLabel::edit(Record::TransactionCategory))?;
    Ok(project.transactions_mut().rename_category(id, &name)?)
}

/// Deletes a category; its transactions become Uncategorized and its rules go
/// with it (REQ-13). The frontend has asked for the confirmation.
#[tauri::command]
pub fn delete_transaction_category(
    state: State<'_, AppState>,
    category_id: String,
) -> Result<(), AppError> {
    let id = editable_category(&category_id)?;
    let mut project = state.edit(StepLabel::delete(Record::TransactionCategory))?;
    project.transactions_mut().delete_category(id)?;
    Ok(())
}

/// A rule with the number of transactions it would categorise (REQ-27).
#[derive(Serialize)]
pub struct RuleRow {
    #[serde(flatten)]
    rule: Rule,
    transaction_count: usize,
}

fn rule_rows(transactions: &Transactions) -> Vec<RuleRow> {
    transactions
        .rule_rows()
        .into_iter()
        .map(|(rule, transaction_count)| RuleRow {
            rule: rule.clone(),
            transaction_count,
        })
        .collect()
}

/// The rules, in the order they are applied, each with the number of
/// non-manual transactions it is the first match of (REQ-9, REQ-27).
#[tauri::command]
pub fn list_transaction_rules(state: State<'_, AppState>) -> Result<Vec<RuleRow>, AppError> {
    let project = state.project()?;
    Ok(rule_rows(project.transactions()))
}

/// Everything the Transactions page shows besides the list, read from one
/// state of the project (CSD-032 REQ-33).
#[derive(Serialize)]
pub struct TransactionsOverview {
    accounts: Vec<AccountRow>,
    categories: Vec<CategoryRow>,
    rules: Vec<RuleRow>,
    summary: CategorisationSummary,
    totals: Vec<TransactionYearlyTotal>,
}

/// The categories and rules with their counts, the share of categorized
/// transactions and the yearly totals, in one answer, so the page is drawn
/// from one state and loads with one call (REQ-33).
#[tauri::command]
pub fn get_transactions_overview(
    state: State<'_, AppState>,
) -> Result<TransactionsOverview, AppError> {
    let project = state.project()?;
    let transactions = project.transactions();
    Ok(TransactionsOverview {
        accounts: account_rows(transactions),
        categories: category_rows(transactions),
        rules: rule_rows(transactions),
        summary: transactions.categorisation_summary(),
        totals: transactions.yearly_totals(),
    })
}

/// How many transactions are categorized and what share that is (REQ-31).
#[tauri::command]
pub fn get_categorisation_summary(
    state: State<'_, AppState>,
) -> Result<CategorisationSummary, AppError> {
    let project = state.project()?;
    Ok(project.transactions().categorisation_summary())
}

/// The rules worth adding, from the counterparties of the transactions (REQ-29).
#[tauri::command]
pub fn suggest_transaction_rules(
    state: State<'_, AppState>,
    min_count: usize,
) -> Result<RuleSuggestions, AppError> {
    let project = state.project()?;
    Ok(project.transactions().suggest_rules(min_count)?)
}

/// How many transactions a rule with this text would match (REQ-29).
#[tauri::command]
pub fn count_transaction_rule_matches(
    state: State<'_, AppState>,
    text: String,
) -> Result<usize, AppError> {
    let project = state.project()?;
    Ok(project.transactions().count_rule_matches(&text)?)
}

/// One rule of "Add rules": a text and the id of its category.
#[derive(Deserialize)]
pub struct NewRule {
    text: String,
    category_id: String,
}

/// The first invalid rule of "Add rules", by its position in the list sent.
#[derive(Serialize)]
pub struct RejectedRule {
    index: usize,
    code: &'static str,
    message: String,
}

/// The result of "Add rules": how many rules were added and how many
/// transactions the rules then changed, or the first invalid rule when
/// nothing was added.
#[derive(Serialize)]
pub struct AddRulesResult {
    added: usize,
    changed: usize,
    rejected: Option<RejectedRule>,
}

/// The most rules one "Add rules" takes, a bound on what the frontend can send
/// (the dialog lists at most 100 suggestions).
const MAX_NEW_RULES: usize = 1000;

/// Adds the rules at the end of the list and applies the rules to the
/// transactions that are not manual, as one change; when one rule is invalid,
/// nothing changes and the answer names it (REQ-29).
#[tauri::command]
pub fn add_transaction_rules(
    state: State<'_, AppState>,
    rules: Vec<NewRule>,
) -> Result<AddRulesResult, AppError> {
    if rules.len() > MAX_NEW_RULES {
        return Err(DomainError::TransactionInputTooLarge.into());
    }
    let mut parsed = Vec::with_capacity(rules.len());
    for (index, rule) in rules.into_iter().enumerate() {
        match CategoryId::parse(&rule.category_id) {
            Ok(category) => parsed.push((rule.text, category)),
            Err(error) => return Ok(rejected(index, &error)),
        }
    }
    let mut project = state.edit(StepLabel::add(Record::TransactionRule))?;
    match project.transactions_mut().add_rules(&parsed) {
        Ok(added) => {
            let changed = project
                .transactions_mut()
                .reapply_rules(ReapplyScope::AllNonManual);
            Ok(AddRulesResult {
                added: added.len(),
                changed,
                rejected: None,
            })
        }
        Err((index, error)) => Ok(rejected(index, &error)),
    }
}

fn rejected(index: usize, error: &DomainError) -> AddRulesResult {
    AddRulesResult {
        added: 0,
        changed: 0,
        rejected: Some(RejectedRule {
            index,
            code: error.code(),
            message: error.to_string(),
        }),
    }
}

/// The id of a category to rename or delete. The built-in Uncategorized has
/// no id, and the frontend names it `uncategorized`: it is protected (REQ-8).
fn editable_category(text: &str) -> Result<CategoryId, DomainError> {
    if text.trim().eq_ignore_ascii_case(UNCATEGORIZED_ENTITY) {
        return Err(DomainError::TransactionCategoryProtected);
    }
    CategoryId::parse(text)
}

/// A rule's category as typed: text that is no category id is an invalid
/// category of the rule, not a missing category.
fn rule_category(text: &str) -> Result<CategoryId, DomainError> {
    CategoryId::parse(text).map_err(|_| DomainError::TransactionRuleCategoryInvalid)
}

/// One end of a rule's period as typed, `dd/mm/yyyy`; empty leaves the end
/// open (REQ-32).
fn typed_day(typed: Option<&str>) -> Result<Option<TransactionDate>, DomainError> {
    match typed.map(str::trim).filter(|text| !text.is_empty()) {
        None => Ok(None),
        Some(text) => TransactionDate::parse_typed(text)
            .map(Some)
            .ok_or(DomainError::TransactionRuleDateInvalid),
    }
}

/// The draft of a rule from what the form sent: the text and the two typed
/// days (REQ-9, REQ-32).
fn typed_draft(
    text: String,
    from: Option<&str>,
    to: Option<&str>,
) -> Result<RuleDraft, DomainError> {
    Ok(RuleDraft::new(
        text,
        RulePeriod {
            from: typed_day(from)?,
            to: typed_day(to)?,
        },
    ))
}

/// Adds a rule, optionally limited to the days `from` to `to` (REQ-32). With
/// `new_category` the rule names a category that is created with it, as one
/// undo step; otherwise it names `category_id` (REQ-9).
#[tauri::command]
pub fn add_transaction_rule(
    state: State<'_, AppState>,
    text: String,
    category_id: Option<String>,
    new_category: Option<String>,
    from: Option<String>,
    to: Option<String>,
) -> Result<Rule, AppError> {
    let draft = typed_draft(text, from.as_deref(), to.as_deref())?;
    if let Some(name) = new_category {
        let mut project = state.edit(StepLabel::add(Record::TransactionRule))?;
        let (_, rule) = project
            .transactions_mut()
            .add_rule_with_new_category(&draft, &name)?;
        return Ok(rule);
    }
    let category = rule_category(category_id.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::add(Record::TransactionRule))?;
    Ok(project.transactions_mut().add_rule_with(&draft, category)?)
}

#[tauri::command]
pub fn edit_transaction_rule(
    state: State<'_, AppState>,
    rule_id: String,
    text: String,
    category_id: String,
    from: Option<String>,
    to: Option<String>,
) -> Result<Rule, AppError> {
    let id = RuleId::parse(&rule_id)?;
    let category = rule_category(&category_id)?;
    let draft = typed_draft(text, from.as_deref(), to.as_deref())?;
    let mut project = state.edit(StepLabel::edit(Record::TransactionRule))?;
    Ok(project.transactions_mut().edit_rule(id, &draft, category)?)
}

/// Moves a rule to a position, counted from 0 at the top (REQ-9).
#[tauri::command]
pub fn move_transaction_rule(
    state: State<'_, AppState>,
    rule_id: String,
    position: usize,
) -> Result<(), AppError> {
    let id = RuleId::parse(&rule_id)?;
    let mut project = state.edit(StepLabel::edit(Record::TransactionRule))?;
    project.transactions_mut().move_rule(id, position)?;
    Ok(())
}

#[tauri::command]
pub fn delete_transaction_rule(
    state: State<'_, AppState>,
    rule_id: String,
) -> Result<(), AppError> {
    let id = RuleId::parse(&rule_id)?;
    let mut project = state.edit(StepLabel::delete(Record::TransactionRule))?;
    project.transactions_mut().delete_rule(id)?;
    Ok(())
}

/// How many transactions a re-apply changed (REQ-12).
#[derive(Serialize)]
pub struct ReapplyResult {
    changed: usize,
}

/// Runs the rules again on the uncategorized or all non-manual transactions.
#[tauri::command]
pub fn reapply_transaction_rules(
    state: State<'_, AppState>,
    scope: ReapplyScope,
) -> Result<ReapplyResult, AppError> {
    let mut project = state.edit(StepLabel::reapply(Record::TransactionRule))?;
    let changed = project.transactions_mut().reapply_rules(scope);
    Ok(ReapplyResult { changed })
}

/// The category of a budget as typed. The built-in Uncategorized cannot have
/// one, and text that is no category id names no category (CSD-037 REQ-9).
fn budget_category(text: &str) -> Result<CategoryId, DomainError> {
    if text.trim().eq_ignore_ascii_case(UNCATEGORIZED_ENTITY) {
        return Err(DomainError::BudgetCategoryProtected);
    }
    CategoryId::parse(text).map_err(|_| DomainError::BudgetCategoryUnknown)
}

/// The month the Budgets tab shows: the one asked for, else the current one
/// (CSD-037 REQ-2).
#[tauri::command]
pub fn get_budgets(
    state: State<'_, AppState>,
    month: Option<String>,
) -> Result<BudgetsView, AppError> {
    let today = state.today();
    let month = month
        .as_deref()
        .map(parse_budget_month)
        .transpose()?
        .unwrap_or(today);
    let project = state.project()?;
    Ok(project.transactions().budgets_view(month, today))
}

/// The year the Year view shows: the one asked for, else the current one
/// (CSD-037 REQ-19, REQ-22).
#[tauri::command]
pub fn get_budget_year(
    state: State<'_, AppState>,
    year: Option<String>,
) -> Result<BudgetYear, AppError> {
    let today = state.today();
    let year = year
        .as_deref()
        .map(parse_budget_year)
        .transpose()?
        .unwrap_or_else(|| today.year());
    let project = state.project()?;
    Ok(project.transactions().budget_year(year, today))
}

/// Budgets suggested from past spending, with the current budgets of the month
/// shown (CSD-037 REQ-24, REQ-25).
#[tauri::command]
pub fn get_budget_suggestions(
    state: State<'_, AppState>,
    month: String,
) -> Result<BudgetSuggestions, AppError> {
    let month = parse_budget_month(&month)?;
    let today = state.today();
    let project = state.project()?;
    Ok(project.transactions().budget_suggestions(month, today))
}

/// A ticked row of the suggestion dialog, as typed.
#[derive(serde::Deserialize)]
pub struct SuggestedBudget {
    category: String,
    amount: String,
}

/// Sets every ticked suggestion from the month on, as one undo step, and
/// returns the month again (CSD-037 REQ-26, REQ-27).
#[tauri::command]
pub fn apply_budget_suggestions(
    state: State<'_, AppState>,
    preferences: State<'_, Preferences>,
    month: String,
    items: Vec<SuggestedBudget>,
) -> Result<BudgetsView, AppError> {
    let month = parse_budget_month(&month)?;
    let format = preferences.load_number_format();
    let items = items
        .iter()
        .map(|item| {
            Ok((
                budget_category(&item.category)?,
                parse_budget_amount(&typed_amount(format, &item.amount))?,
            ))
        })
        .collect::<Result<Vec<_>, DomainError>>()?;
    let today = state.today();
    let mut project = state.edit(StepLabel::edit(Record::Budget))?;
    project
        .transactions_mut()
        .apply_budget_suggestions(month, &items)?;
    Ok(project.transactions().budgets_view(month, today))
}

/// Sets the budget of a category for the month with a scope, as one undo step,
/// and returns the month again (CSD-037 REQ-6, REQ-11).
#[tauri::command]
pub fn set_budget(
    state: State<'_, AppState>,
    category_id: String,
    month: String,
    amount: String,
    scope: String,
    preferences: State<'_, Preferences>,
) -> Result<BudgetsView, AppError> {
    let category = budget_category(&category_id)?;
    let month = parse_budget_month(&month)?;
    let amount = parse_budget_amount(&typed_amount(preferences.load_number_format(), &amount))?;
    let scope = BudgetScope::parse(&scope)?;
    let today = state.today();
    let mut project = state.edit(StepLabel::edit(Record::Budget))?;
    project
        .transactions_mut()
        .set_budget(category, month, amount, scope)?;
    Ok(project.transactions().budgets_view(month, today))
}

/// Removes the budget of a category for the month with a scope, as one undo
/// step, and returns the month again (CSD-037 REQ-7, REQ-11).
#[tauri::command]
pub fn remove_budget(
    state: State<'_, AppState>,
    category_id: String,
    month: String,
    scope: String,
) -> Result<BudgetsView, AppError> {
    let category = budget_category(&category_id)?;
    let month = parse_budget_month(&month)?;
    let scope = BudgetScope::parse(&scope)?;
    let today = state.today();
    let mut project = state.edit(StepLabel::delete(Record::Budget))?;
    project
        .transactions_mut()
        .remove_budget(category, month, scope)?;
    Ok(project.transactions().budgets_view(month, today))
}
