#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use crate::domain::money::Money;
use serde::Serialize;
use tauri::State;

use super::household::view_data;
use super::household::{checked_form_owners, save_owners, OwnerInput};
use super::{typed_amount, typed_amount_opt, AppState};
use crate::domain::charts::Axis;
use crate::domain::household::ItemKind;
use crate::domain::{apply_filter, StatementFilter};
use crate::domain::{
    Balance, CalculationInput, InvestmentAccount, InvestmentAccountId, InvestmentAccountInput,
    InvestmentInsightsYear, InvestmentStatement, InvestmentStatementPrefill, InvestmentYearlyTotal,
    Investments, InvestmentsOverview, NetDeposits, Note, Period, StatementCalculation,
};
use crate::error::AppError;
use crate::storage::{Preferences, Record, StepLabel};

/// A statement with the name of its account, as the statements table shows it
/// (CSD-005 REQ-17).
#[derive(Serialize)]
pub struct StatementView {
    account_id: InvestmentAccountId,
    account_name: String,
    /// `YYYY-MM` for a monthly account, `YYYY` for a yearly one.
    period: String,
    balance: Money,
    net_deposits: Money,
    /// Derived from the previous statement, or from 0.00 for the first
    /// statement of an account (REQ-23).
    capital_growth: Money,
    note: String,
}

impl StatementView {
    fn new(
        investments: &Investments,
        account: &InvestmentAccount,
        statement: &InvestmentStatement,
    ) -> Self {
        Self {
            account_id: account.id,
            account_name: account.name.clone(),
            period: statement.period.to_string(),
            balance: statement.balance.value(),
            net_deposits: statement.net_deposits.value(),
            capital_growth: investments.capital_growth(statement),
            note: statement.note.as_str().to_owned(),
        }
    }
}

/// The accounts with their latest balances and the total of those (REQ-15).
#[tauri::command]
pub fn list_investment_accounts(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<InvestmentsOverview, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(data.investments.overview())
}

#[tauri::command]
pub fn create_investment_account(
    state: State<'_, AppState>,
    input: InvestmentAccountInput,
    owners: Option<Vec<OwnerInput>>,
    box3: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<InvestmentAccount, AppError> {
    let mut project = state.edit(StepLabel::add(Record::InvestmentAccount))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::Investment,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let account = project.investments_mut().create_account(&input)?;
    save_owners(&mut project, ItemKind::Investment, account.id, owners);
    if let Some(flag) = box3 {
        project
            .investments_mut()
            .set_exclude_box3(account.id, flag)?;
    }
    Ok(account)
}

#[tauri::command]
pub fn update_investment_account(
    state: State<'_, AppState>,
    account_id: String,
    input: InvestmentAccountInput,
    owners: Option<Vec<OwnerInput>>,
    box3: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<InvestmentAccount, AppError> {
    let mut project = state.edit(StepLabel::edit(Record::InvestmentAccount))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::Investment,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let account = project
        .investments_mut()
        .update_account(InvestmentAccountId::parse(&account_id)?, &input)?;
    save_owners(&mut project, ItemKind::Investment, account.id, owners);
    if let Some(flag) = box3 {
        project
            .investments_mut()
            .set_exclude_box3(account.id, flag)?;
    }
    Ok(account)
}

#[tauri::command]
pub fn delete_investment_account(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<(), AppError> {
    let mut project = state.edit(StepLabel::delete(Record::InvestmentAccount))?;
    project
        .investments_mut()
        .delete_account(InvestmentAccountId::parse(&account_id)?)?;
    Ok(())
}

/// The statements of all accounts that pass the filter, newest period first
/// (REQ-16, CSD-028).
#[tauri::command]
pub fn list_investment_statements(
    state: State<'_, AppState>,
    filter: Option<StatementFilter>,
    person: Option<String>,
) -> Result<Vec<StatementView>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let investments = &data.investments;
    let rows = apply_filter(
        investments.all_statements(),
        filter.as_ref(),
        |(account, statement)| (statement.period.month(), account.id.to_string()),
    );
    Ok(rows
        .into_iter()
        .map(|(account, statement)| StatementView::new(investments, account, statement))
        .collect())
}

#[tauri::command]
pub fn add_investment_statement(
    state: State<'_, AppState>,
    account_id: String,
    period: String,
    balance: String,
    net_deposits: Option<String>,
    note: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<StatementView, AppError> {
    let account_id = InvestmentAccountId::parse(&account_id)?;
    let period = Period::parse(&period)?;
    let format = preferences.load_number_format();
    let balance = Balance::parse(&typed_amount(format, &balance))?;
    let net_deposits = typed_amount_opt(format, net_deposits);
    let net_deposits = NetDeposits::parse(net_deposits.as_deref().unwrap_or_default())?;
    let note = Note::new(note.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::add(Record::InvestmentStatement))?;
    let statement =
        project
            .investments_mut()
            .add_statement(account_id, period, balance, net_deposits, note)?;
    statement_view(&project, &statement)
}

#[tauri::command]
#[allow(
    clippy::too_many_arguments,
    reason = "the arguments are the fields of the form, plus the managed state Tauri injects"
)]
pub fn update_investment_statement(
    state: State<'_, AppState>,
    account_id: String,
    period: String,
    new_period: String,
    balance: String,
    net_deposits: Option<String>,
    note: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<StatementView, AppError> {
    let account_id = InvestmentAccountId::parse(&account_id)?;
    let period = Period::parse(&period)?;
    let new_period = Period::parse(&new_period)?;
    let format = preferences.load_number_format();
    let balance = Balance::parse(&typed_amount(format, &balance))?;
    let net_deposits = typed_amount_opt(format, net_deposits);
    let net_deposits = NetDeposits::parse(net_deposits.as_deref().unwrap_or_default())?;
    let note = Note::new(note.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::edit(Record::InvestmentStatement))?;
    let statement = project.investments_mut().update_statement(
        account_id,
        period,
        new_period,
        balance,
        net_deposits,
        note,
    )?;
    statement_view(&project, &statement)
}

#[tauri::command]
pub fn delete_investment_statement(
    state: State<'_, AppState>,
    account_id: String,
    period: String,
) -> Result<(), AppError> {
    let account_id = InvestmentAccountId::parse(&account_id)?;
    let period = Period::parse(&period)?;
    let mut project = state.edit(StepLabel::delete(Record::InvestmentStatement))?;
    project
        .investments_mut()
        .delete_statement(account_id, period)?;
    Ok(())
}

/// Form values for "copy previous month" or "copy previous year" (REQ-13).
#[tauri::command]
pub fn copy_previous_investment_statement(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<InvestmentStatementPrefill, AppError> {
    let project = state.project()?;
    Ok(project
        .investments()
        .prefill_from_latest(InvestmentAccountId::parse(&account_id)?)?)
}

/// Yearly totals over all accounts, newest year first (REQ-26).
#[tauri::command]
pub fn yearly_investment_totals(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<Vec<InvestmentYearlyTotal>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(data.investments.yearly_totals())
}

/// The yearly series of the Insights chart, computed from the project as it is
/// now, saved or not (CSD-007 REQ-13).
#[tauri::command]
pub fn get_investment_insights(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<InvestmentInsights, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let years = data.investments.insights(today);
    Ok(InvestmentInsights {
        axis: Axis::of_years(&years),
        years,
    })
}

/// Payload of `get_investment_insights` (CSD-007 section 5).
#[derive(Serialize)]
pub struct InvestmentInsights {
    /// The axis of the chart (CSD-025 REQ-3).
    axis: Axis,
    years: Vec<InvestmentInsightsYear>,
}

/// Calculates the balance or the capital growth for the statement form
/// (REQ-24, REQ-25). Stores nothing.
#[tauri::command]
#[allow(
    clippy::too_many_arguments,
    reason = "the arguments are the fields of the form, plus the managed state Tauri injects"
)]
pub fn calculate_investment_statement(
    state: State<'_, AppState>,
    account_id: String,
    period: String,
    net_deposits: Option<String>,
    input: CalculationInput,
    value: String,
    ignore_period: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<StatementCalculation, AppError> {
    let account_id = InvestmentAccountId::parse(&account_id)?;
    let period = Period::parse(&period)?;
    let ignore_period = ignore_period.as_deref().map(Period::parse).transpose()?;
    let format = preferences.load_number_format();
    let net_deposits = typed_amount_opt(format, net_deposits);
    let value = typed_amount(format, &value);
    let project = state.project()?;
    Ok(project.investments().calculate(
        account_id,
        period,
        net_deposits.as_deref().unwrap_or_default(),
        input,
        &value,
        ignore_period,
    )?)
}

fn statement_view(
    project: &crate::storage::Project,
    statement: &InvestmentStatement,
) -> Result<StatementView, AppError> {
    let account = project
        .investments()
        .accounts()
        .into_iter()
        .find(|account| account.id == statement.account_id)
        .ok_or(AppError::Internal)?;
    Ok(StatementView::new(
        project.investments(),
        account,
        statement,
    ))
}
