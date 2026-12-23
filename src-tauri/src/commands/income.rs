#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use crate::domain::money::Money;
use serde::{Deserialize, Serialize};
use tauri::State;

use super::household::view_data;
use super::household::{checked_form_owners, save_owners, OwnerInput};
use super::{typed_amount, AppState};
use crate::domain::charts::Axis;
use crate::domain::household::{ItemKind, PersonId};
use crate::domain::income::{
    add_pension, parse_saving_amount, what_if, yearly_rows, PensionSaving, PensionSavingId,
    PensionSavingInput, WhatIf, YearRow,
};
use crate::domain::ProjectData;
use crate::domain::{apply_filter, StatementFilter};
use crate::domain::{
    Amounts, Entry, Income, IncomeInsightsYear, IncomeJobSeries, Job, JobId, JobInput,
    NumberFormat, PaycheckPrefill, Year, YearMonth,
};
use crate::error::AppError;
use crate::storage::{Preferences, Record, StepLabel};

#[derive(Serialize)]
pub struct JobView {
    #[serde(flatten)]
    job: Job,
    /// Paychecks of a monthly job, or annual statements of a yearly job.
    entry_count: usize,
}

impl JobView {
    fn new(income: &Income, job: &Job) -> Self {
        Self {
            job: job.clone(),
            entry_count: income.entry_count(job.id),
        }
    }
}

/// A paycheck or an annual statement with the job it belongs to, as the entries
/// table shows it (CSD-001 REQ-23).
#[derive(Serialize)]
pub struct EntryView {
    job_id: JobId,
    employer: String,
    /// `"paycheck"` or `"statement"`.
    kind: &'static str,
    /// `YYYY-MM` for a paycheck, `YYYY` for an annual statement.
    period: String,
    gross_salary: Money,
    holiday_pay: Money,
    bonus: Money,
    total_gross: Money,
}

impl EntryView {
    fn new(job: &Job, entry: Entry<'_>) -> Self {
        let amounts = entry.amounts();
        Self {
            job_id: job.id,
            employer: job.employer.clone(),
            kind: if entry.is_statement() {
                "statement"
            } else {
                "paycheck"
            },
            period: entry.period(),
            gross_salary: amounts.gross_salary(),
            holiday_pay: amounts.holiday_pay(),
            bonus: amounts.bonus(),
            total_gross: amounts.total_gross(),
        }
    }

    fn of(income: &Income, entry: Entry<'_>) -> Result<Self, AppError> {
        Ok(Self::new(income.job(entry.job_id())?, entry))
    }
}

/// Amounts as typed in the form; empty holiday pay and bonus mean `0.00`.
#[derive(Deserialize)]
pub struct AmountsInput {
    #[serde(default)]
    gross_salary: String,
    #[serde(default)]
    holiday_pay: String,
    #[serde(default)]
    bonus: String,
}

impl AmountsInput {
    fn parse(&self, format: NumberFormat) -> Result<Amounts, AppError> {
        Ok(Amounts::parse(
            &typed_amount(format, &self.gross_salary),
            &typed_amount(format, &self.holiday_pay),
            &typed_amount(format, &self.bonus),
        )?)
    }
}

#[tauri::command]
pub fn list_jobs(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<Vec<JobView>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let income = &data.income;
    Ok(income
        .jobs()
        .into_iter()
        .map(|job| JobView::new(income, job))
        .collect())
}

#[tauri::command]
pub fn create_job(
    state: State<'_, AppState>,
    input: JobInput,
    owners: Option<Vec<OwnerInput>>,
    preferences: State<'_, Preferences>,
) -> Result<JobView, AppError> {
    let mut project = state.edit(StepLabel::add(Record::Job))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::Job,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let job = project.income_mut().create_job(&input)?;
    save_owners(&mut project, ItemKind::Job, job.id, owners);
    Ok(JobView::new(project.income(), &job))
}

#[tauri::command]
pub fn update_job(
    state: State<'_, AppState>,
    job_id: String,
    input: JobInput,
    owners: Option<Vec<OwnerInput>>,
    preferences: State<'_, Preferences>,
) -> Result<JobView, AppError> {
    let mut project = state.edit(StepLabel::edit(Record::Job))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::Job,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let job = project
        .income_mut()
        .update_job(JobId::parse(&job_id)?, &input)?;
    save_owners(&mut project, ItemKind::Job, job.id, owners);
    Ok(JobView::new(project.income(), &job))
}

#[tauri::command]
pub fn delete_job(state: State<'_, AppState>, job_id: String) -> Result<(), AppError> {
    let mut project = state.edit(StepLabel::delete(Record::Job))?;
    project.income_mut().delete_job(JobId::parse(&job_id)?)?;
    Ok(())
}

/// The paychecks and annual statements of all jobs that pass the filter,
/// newest period first (CSD-001 REQ-12, CSD-028).
#[tauri::command]
pub fn list_entries(
    state: State<'_, AppState>,
    filter: Option<StatementFilter>,
    person: Option<String>,
) -> Result<Vec<EntryView>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let rows = apply_filter(
        data.income.all_entries(),
        filter.as_ref(),
        |(job, entry)| (entry.month(), job.id.to_string()),
    );
    Ok(rows
        .into_iter()
        .map(|(job, entry)| EntryView::new(job, entry))
        .collect())
}

#[tauri::command]
pub fn add_paycheck(
    state: State<'_, AppState>,
    job_id: String,
    month: String,
    amounts: AmountsInput,
    preferences: State<'_, Preferences>,
) -> Result<EntryView, AppError> {
    let job_id = JobId::parse(&job_id)?;
    let month = YearMonth::parse(&month)?;
    let amounts = amounts.parse(preferences.load_number_format())?;
    let mut project = state.edit(StepLabel::add(Record::Paycheck))?;
    let paycheck = project.income_mut().add_paycheck(job_id, month, amounts)?;
    EntryView::of(project.income(), Entry::Paycheck(&paycheck))
}

#[tauri::command]
pub fn add_statement(
    state: State<'_, AppState>,
    job_id: String,
    year: String,
    amounts: AmountsInput,
    preferences: State<'_, Preferences>,
) -> Result<EntryView, AppError> {
    let job_id = JobId::parse(&job_id)?;
    let year = Year::parse(&year)?;
    let amounts = amounts.parse(preferences.load_number_format())?;
    let mut project = state.edit(StepLabel::add(Record::Statement))?;
    let statement = project.income_mut().add_statement(job_id, year, amounts)?;
    EntryView::of(project.income(), Entry::AnnualStatement(&statement))
}

#[tauri::command]
pub fn update_paycheck(
    state: State<'_, AppState>,
    job_id: String,
    month: String,
    new_month: String,
    amounts: AmountsInput,
    preferences: State<'_, Preferences>,
) -> Result<EntryView, AppError> {
    let job_id = JobId::parse(&job_id)?;
    let month = YearMonth::parse(&month)?;
    let new_month = YearMonth::parse(&new_month)?;
    let amounts = amounts.parse(preferences.load_number_format())?;
    let mut project = state.edit(StepLabel::edit(Record::Paycheck))?;
    let paycheck = project
        .income_mut()
        .update_paycheck(job_id, month, new_month, amounts)?;
    EntryView::of(project.income(), Entry::Paycheck(&paycheck))
}

#[tauri::command]
pub fn update_statement(
    state: State<'_, AppState>,
    job_id: String,
    year: String,
    new_year: String,
    amounts: AmountsInput,
    preferences: State<'_, Preferences>,
) -> Result<EntryView, AppError> {
    let job_id = JobId::parse(&job_id)?;
    let year = Year::parse(&year)?;
    let new_year = Year::parse(&new_year)?;
    let amounts = amounts.parse(preferences.load_number_format())?;
    let mut project = state.edit(StepLabel::edit(Record::Statement))?;
    let statement = project
        .income_mut()
        .update_statement(job_id, year, new_year, amounts)?;
    EntryView::of(project.income(), Entry::AnnualStatement(&statement))
}

#[tauri::command]
pub fn delete_paycheck(
    state: State<'_, AppState>,
    job_id: String,
    month: String,
) -> Result<(), AppError> {
    let job_id = JobId::parse(&job_id)?;
    let month = YearMonth::parse(&month)?;
    let mut project = state.edit(StepLabel::delete(Record::Paycheck))?;
    project.income_mut().delete_paycheck(job_id, month)?;
    Ok(())
}

#[tauri::command]
pub fn delete_statement(
    state: State<'_, AppState>,
    job_id: String,
    year: String,
) -> Result<(), AppError> {
    let job_id = JobId::parse(&job_id)?;
    let year = Year::parse(&year)?;
    let mut project = state.edit(StepLabel::delete(Record::Statement))?;
    project.income_mut().delete_statement(job_id, year)?;
    Ok(())
}

/// Form values for "copy previous month" or "copy previous year" (CSD-001 REQ-9).
#[tauri::command]
pub fn copy_previous_entry(
    state: State<'_, AppState>,
    job_id: String,
) -> Result<PaycheckPrefill, AppError> {
    let project = state.project()?;
    Ok(project
        .income()
        .prefill_from_latest(JobId::parse(&job_id)?)?)
}

/// Yearly totals with the pension figures (CSD-001 REQ-11, CSD-040 REQ-7).
#[tauri::command]
pub fn yearly_totals(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<Vec<YearRow>, AppError> {
    let year = state.today_date().year();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let selected = person.as_deref().map(PersonId::parse).transpose()?;
    Ok(yearly_rows(&data, selected, year))
}

/// The yearly chart of the Income page, over all jobs, from the project as it
/// is now, saved or not (CSD-006 REQ-11).
#[tauri::command]
pub fn get_income_insights(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<IncomeInsights, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let selected = person.as_deref().map(PersonId::parse).transpose()?;
    let mut years = data.income.insights(today);
    add_pension(
        &mut years,
        &yearly_rows(&data, selected, state.today_date().year()),
    );
    let job_series = data.income.job_series(&years);
    Ok(IncomeInsights {
        axis: Axis::of_years(&years),
        job_series,
        years,
    })
}

/// Payload of `get_income_insights` (CSD-006 section 5).
#[derive(Serialize)]
pub struct IncomeInsights {
    /// The axis of the chart (CSD-025 REQ-3).
    axis: Axis,
    /// The jobs of the view By job, in order (CSD-006 REQ-20).
    job_series: Vec<IncomeJobSeries>,
    years: Vec<IncomeInsightsYear>,
}

/// A pension saving with the name of its adult (CSD-040 REQ-1).
#[derive(Serialize)]
pub struct PensionSavingView {
    #[serde(flatten)]
    saving: PensionSaving,
    name: String,
}

fn saving_view(data: &ProjectData, saving: PensionSaving) -> Result<PensionSavingView, AppError> {
    let name = data.household.person(saving.person)?.name.clone();
    Ok(PensionSavingView { saving, name })
}

/// The fields of the pension saving form.
#[derive(Deserialize)]
pub struct PensionSavingForm {
    person_id: String,
    #[serde(default)]
    date: String,
    #[serde(default)]
    amount: String,
    #[serde(default)]
    note: String,
}

impl PensionSavingForm {
    fn input(
        &self,
        data: &ProjectData,
        format: NumberFormat,
    ) -> Result<PensionSavingInput, AppError> {
        let person = data.household.saver(PersonId::parse(&self.person_id)?)?.id;
        Ok(PensionSavingInput {
            person,
            date: self.date.clone(),
            amount: typed_amount(format, &self.amount),
            note: self.note.clone(),
        })
    }
}

/// The pension savings that pass the filter, newest first. No saving passes a
/// job filter (CSD-040 REQ-14).
#[tauri::command]
pub fn list_pension_savings(
    state: State<'_, AppState>,
    filter: Option<StatementFilter>,
    person: Option<String>,
) -> Result<Vec<PensionSavingView>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    apply_filter(data.income.pension_savings(), filter.as_ref(), |saving| {
        let month = YearMonth::parse(&format!(
            "{:04}-{:02}",
            saving.date.year(),
            u8::from(saving.date.month())
        ))
        .ok();
        (month, String::new())
    })
    .into_iter()
    .map(|saving| saving_view(&data, saving.clone()))
    .collect()
}

#[tauri::command]
pub fn add_pension_saving(
    state: State<'_, AppState>,
    input: PensionSavingForm,
    preferences: State<'_, Preferences>,
) -> Result<PensionSavingView, AppError> {
    let mut project = state.edit(StepLabel::add(Record::PensionSaving))?;
    let input = input.input(project.data(), preferences.load_number_format())?;
    let saving = project.income_mut().add_pension_saving(&input)?;
    saving_view(project.data(), saving)
}

#[tauri::command]
pub fn update_pension_saving(
    state: State<'_, AppState>,
    saving_id: String,
    input: PensionSavingForm,
    preferences: State<'_, Preferences>,
) -> Result<PensionSavingView, AppError> {
    let id = PensionSavingId::parse(&saving_id)?;
    let mut project = state.edit(StepLabel::edit(Record::PensionSaving))?;
    let input = input.input(project.data(), preferences.load_number_format())?;
    let saving = project.income_mut().update_pension_saving(id, &input)?;
    saving_view(project.data(), saving)
}

#[tauri::command]
pub fn delete_pension_saving(
    state: State<'_, AppState>,
    saving_id: String,
) -> Result<(), AppError> {
    let id = PensionSavingId::parse(&saving_id)?;
    let mut project = state.edit(StepLabel::delete(Record::PensionSaving))?;
    project.income_mut().delete_pension_saving(id)?;
    Ok(())
}

/// What an extra pension saving saves and costs; nothing is stored (CSD-040
/// REQ-10).
#[tauri::command]
pub fn pension_what_if(
    state: State<'_, AppState>,
    year: i32,
    person_id: String,
    amount: String,
    preferences: State<'_, Preferences>,
) -> Result<WhatIf, AppError> {
    let amount = parse_saving_amount(&typed_amount(preferences.load_number_format(), &amount))?;
    let project = state.project()?;
    let data = project.data();
    let person = data.household.saver(PersonId::parse(&person_id)?)?.id;
    Ok(what_if(data, year, person, amount)?)
}
