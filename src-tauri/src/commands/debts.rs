#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use crate::domain::money::Money;
use serde::Serialize;
use tauri::State;

use super::household::view_data;
use super::household::{checked_form_owners, follow_house, save_owners, OwnerInput};
use super::{typed_amount, AppState};
use crate::domain::debts::{debt_note, parse_period, DebtBalance};
use crate::domain::debts::{OpenDebt, Outcome, StatementRow};
use crate::domain::household::ItemKind;
use crate::domain::houses::linking::{self, DebtFormInput, DebtsView};
use crate::domain::{apply_filter, StatementFilter, YearMonth};
use crate::domain::{
    Debt, DebtId, DebtInsights, DebtStatement, DebtStatementPrefill, DebtYearlyTotal, Debts,
};
use crate::domain::{HouseId, NumberFormat};
use crate::error::AppError;
use crate::storage::{Preferences, Project, Record, StepLabel};

/// A statement with the name of its debt and its change, as the statements
/// table shows it (CSD-011 REQ-20).
#[derive(Serialize)]
pub struct StatementView {
    debt_id: DebtId,
    debt_name: String,
    /// `YYYY-MM` for a monthly debt, `YYYY` for a yearly one.
    period: String,
    balance: Money,
    /// The previous statement's balance minus this one; `None` for a first
    /// statement (REQ-25).
    change: Option<Money>,
    note: String,
    /// The settlement statement a sale added (CSD-026 REQ-3).
    settlement: bool,
    /// `Repaid` or `Cancelled` on the settlement statement.
    outcome: Option<Outcome>,
    /// Whether the statement can no longer change (CSD-026 REQ-14).
    locked: bool,
    /// The read-only Opening row of a debt (CSD-011 REQ-33): `period` holds
    /// the opening date as `YYYY-MM-DD`, `balance` the opening amount.
    opening: bool,
}

impl StatementView {
    fn new(debts: &Debts, debt: &Debt, statement: &DebtStatement) -> Self {
        Self {
            debt_id: debt.id,
            debt_name: debt.name.clone(),
            period: statement.period.to_string(),
            balance: statement.balance.value(),
            change: debts.change(statement),
            note: statement.note.as_str().to_owned(),
            settlement: statement.is_settlement(),
            outcome: statement
                .is_settlement()
                .then(|| debt.settlement().map(|settled| settled.outcome))
                .flatten(),
            locked: debts.statement_locked(statement),
            opening: false,
        }
    }

    fn opening(debt: &Debt) -> Self {
        Self {
            debt_id: debt.id,
            debt_name: debt.name.clone(),
            period: debt.opening_date().iso(),
            balance: debt.opening_amount().value(),
            change: None,
            note: String::new(),
            settlement: false,
            outcome: None,
            locked: true,
            opening: true,
        }
    }
}

/// The debts with their latest balances and the total debt (REQ-17).
#[tauri::command]
pub fn list_debts(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<DebtsView, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(linking::debts_view(
        &data.debts,
        &data.houses,
        state.today_date(),
    ))
}

/// Reads the amounts of the debt form in the chosen number format (CSD-029 REQ-6).
fn typed_debt_amounts(input: &mut DebtFormInput, format: NumberFormat) {
    input.debt.opening_amount = typed_amount(format, &input.debt.opening_amount);
    input.closing.amount = typed_amount(format, &input.closing.amount);
}

#[tauri::command]
pub fn create_debt(
    state: State<'_, AppState>,
    mut input: DebtFormInput,
    owners: Option<Vec<OwnerInput>>,
    box3: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<Debt, AppError> {
    typed_debt_amounts(&mut input, preferences.load_number_format());
    let mut project = state.edit(StepLabel::add(Record::Debt))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::Debt,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let (houses, debts) = project.houses_and_debts_mut();
    let debt = linking::create_debt(houses, debts, &input)?;
    match (owners, debt.house_id()) {
        (None, Some(house)) => follow_house(&mut project, debt.id, house),
        (owners, _) => save_owners(&mut project, ItemKind::Debt, debt.id, owners),
    }
    if let Some(flag) = box3 {
        project.debts_mut().set_exclude_box3(debt.id, flag)?;
    }
    Ok(debt)
}

#[tauri::command]
pub fn update_debt(
    state: State<'_, AppState>,
    debt_id: String,
    mut input: DebtFormInput,
    owners: Option<Vec<OwnerInput>>,
    box3: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<Debt, AppError> {
    typed_debt_amounts(&mut input, preferences.load_number_format());
    let mut project = state.edit(StepLabel::edit(Record::Debt))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::Debt,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let (houses, debts) = project.houses_and_debts_mut();
    let debt = linking::update_debt(houses, debts, DebtId::parse(&debt_id)?, &input)?;
    save_owners(&mut project, ItemKind::Debt, debt.id, owners);
    if let Some(flag) = box3 {
        project.debts_mut().set_exclude_box3(debt.id, flag)?;
    }
    Ok(debt)
}

#[tauri::command]
pub fn delete_debt(state: State<'_, AppState>, debt_id: String) -> Result<(), AppError> {
    let mut project = state.edit(StepLabel::delete(Record::Debt))?;
    project.debts_mut().delete_debt(DebtId::parse(&debt_id)?)?;
    Ok(())
}

/// The open balance of a debt at the sale of the house it would be linked to,
/// for the settlement prompt (CSD-026 REQ-13, CSD-020 REQ-17).
#[tauri::command]
pub fn debt_open_balance(
    state: State<'_, AppState>,
    debt_id: String,
    house_id: String,
) -> Result<Option<OpenDebt>, AppError> {
    let project = state.project()?;
    Ok(linking::debt_open_balance(
        project.houses(),
        project.debts(),
        DebtId::parse(&debt_id)?,
        HouseId::parse(&house_id)?,
    )?)
}

/// The statements of all debts that pass the filter, newest period first
/// (REQ-18, CSD-028). The opening row counts in the month of the opening date.
#[tauri::command]
pub fn list_debt_statements(
    state: State<'_, AppState>,
    filter: Option<StatementFilter>,
    person: Option<String>,
) -> Result<Vec<StatementView>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let debts = &data.debts;
    let rows = apply_filter(debts.statement_rows(), filter.as_ref(), |row| match row {
        StatementRow::Statement(debt, statement) => (statement.period.month(), debt.id.to_string()),
        StatementRow::Opening(debt) => (
            YearMonth::new(debt.opening_date().year(), debt.opening_date().month()),
            debt.id.to_string(),
        ),
    });
    Ok(rows
        .into_iter()
        .map(|row| match row {
            StatementRow::Statement(debt, statement) => StatementView::new(debts, debt, statement),
            StatementRow::Opening(debt) => StatementView::opening(debt),
        })
        .collect())
}

#[tauri::command]
pub fn add_debt_statement(
    state: State<'_, AppState>,
    debt_id: String,
    period: String,
    balance: String,
    note: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<StatementView, AppError> {
    let debt_id = DebtId::parse(&debt_id)?;
    let period = parse_period(&period)?;
    let balance = DebtBalance::parse(&typed_amount(preferences.load_number_format(), &balance))?;
    let note = debt_note(note.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::add(Record::DebtStatement))?;
    let statement = project
        .debts_mut()
        .add_statement(debt_id, period, balance, note)?;
    statement_view(&project, &statement)
}

#[tauri::command]
pub fn update_debt_statement(
    state: State<'_, AppState>,
    debt_id: String,
    period: String,
    new_period: String,
    balance: String,
    note: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<StatementView, AppError> {
    let debt_id = DebtId::parse(&debt_id)?;
    let period = parse_period(&period)?;
    let new_period = parse_period(&new_period)?;
    let balance = DebtBalance::parse(&typed_amount(preferences.load_number_format(), &balance))?;
    let note = debt_note(note.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::edit(Record::DebtStatement))?;
    let statement = project
        .debts_mut()
        .update_statement(debt_id, period, new_period, balance, note)?;
    statement_view(&project, &statement)
}

#[tauri::command]
pub fn delete_debt_statement(
    state: State<'_, AppState>,
    debt_id: String,
    period: String,
) -> Result<(), AppError> {
    let debt_id = DebtId::parse(&debt_id)?;
    let period = parse_period(&period)?;
    let mut project = state.edit(StepLabel::delete(Record::DebtStatement))?;
    project.debts_mut().delete_statement(debt_id, period)?;
    Ok(())
}

/// Form values for "copy previous month" or "copy previous year" (REQ-15).
#[tauri::command]
pub fn copy_previous_debt_statement(
    state: State<'_, AppState>,
    debt_id: String,
) -> Result<DebtStatementPrefill, AppError> {
    let project = state.project()?;
    Ok(project
        .debts()
        .prefill_from_latest(DebtId::parse(&debt_id)?)?)
}

/// Yearly totals over all debts, newest year first (REQ-19).
#[tauri::command]
pub fn yearly_debt_totals(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<Vec<DebtYearlyTotal>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(data.debts.yearly_totals())
}

/// The debts and the yearly series of the Insights chart, computed from the
/// project as it is now, saved or not (CSD-012 REQ-15).
#[tauri::command]
pub fn get_debt_insights(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<DebtInsights, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(data.debts.insights(today))
}

fn statement_view(project: &Project, statement: &DebtStatement) -> Result<StatementView, AppError> {
    let debts = project.debts();
    let debt = debts
        .debts()
        .into_iter()
        .find(|debt| debt.id == statement.debt_id)
        .ok_or(AppError::Internal)?;
    Ok(StatementView::new(debts, debt, statement))
}
