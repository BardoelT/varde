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
use crate::domain::debts::OpenDebt;
use crate::domain::household::ItemKind;
use crate::domain::houses::linking::{self, DebtLinksInput, HousesView};
use crate::domain::houses::{house_note, parse_period, HouseInput, HouseValue};
use crate::domain::{apply_filter, NumberFormat, StatementFilter};
use crate::domain::{
    House, HouseId, HouseInsights, HouseValuation, HouseValuationPrefill, HouseYearlyValue, Houses,
};
use crate::error::AppError;
use crate::storage::{Preferences, Project, Record, StepLabel};

/// A valuation with the name of its house and its change, as the valuations
/// table shows it (CSD-015 REQ-21).
#[derive(Serialize)]
pub struct ValuationView {
    house_id: HouseId,
    house_name: String,
    /// `YYYY-MM` for a monthly house, `YYYY` for a yearly one.
    period: String,
    value: Money,
    /// The previous valuation's value minus this one; `None` for a first
    /// valuation (REQ-19).
    change: Option<Money>,
    note: String,
}

impl ValuationView {
    fn new(houses: &Houses, house: &House, valuation: &HouseValuation) -> Self {
        Self {
            house_id: house.id,
            house_name: house.name.clone(),
            period: valuation.period.to_string(),
            value: valuation.value.value(),
            change: houses.change(valuation),
            note: valuation.note.as_str().to_owned(),
        }
    }
}

/// The houses with their latest values and the total house (REQ-17).
#[tauri::command]
pub fn list_houses(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<HousesView, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(linking::houses_view(
        &data.houses,
        &data.debts,
        state.today_date(),
    ))
}

/// The linked debts with an open balance at a sale on `sell_date`, for the
/// settlement prompt (CSD-026 REQ-13).
#[tauri::command]
pub fn list_open_debts(
    state: State<'_, AppState>,
    house_id: String,
    sell_date: String,
) -> Result<Vec<OpenDebt>, AppError> {
    let project = state.project()?;
    Ok(linking::open_debts(
        project.debts(),
        HouseId::parse(&house_id)?,
        &sell_date,
    )?)
}

/// Reads the amounts of the house form in the chosen number format (CSD-029 REQ-6).
fn typed_house_amounts(input: &mut HouseInput, format: NumberFormat) {
    input.purchase_amount = typed_amount_opt(format, input.purchase_amount.take());
    input.sell_amount = typed_amount_opt(format, input.sell_amount.take());
}

#[tauri::command]
pub fn create_house(
    state: State<'_, AppState>,
    mut input: HouseInput,
    links: Option<DebtLinksInput>,
    owners: Option<Vec<OwnerInput>>,
    box3: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<House, AppError> {
    typed_house_amounts(&mut input, preferences.load_number_format());
    let mut project = state.edit(StepLabel::add(Record::House))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::House,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let (houses, debts) = project.houses_and_debts_mut();
    let house = linking::create_house(houses, debts, &input, &links.unwrap_or_default())?;
    save_owners(&mut project, ItemKind::House, house.id, owners);
    if let Some(flag) = box3 {
        project.houses_mut().set_second_home(house.id, flag)?;
    }
    Ok(house)
}

#[tauri::command]
pub fn update_house(
    state: State<'_, AppState>,
    house_id: String,
    mut input: HouseInput,
    links: Option<DebtLinksInput>,
    owners: Option<Vec<OwnerInput>>,
    box3: Option<bool>,
    preferences: State<'_, Preferences>,
) -> Result<House, AppError> {
    typed_house_amounts(&mut input, preferences.load_number_format());
    let mut project = state.edit(StepLabel::edit(Record::House))?;
    let owners = checked_form_owners(
        project.household(),
        ItemKind::House,
        preferences.load_number_format(),
        owners.as_deref(),
    )?;
    let (houses, debts) = project.houses_and_debts_mut();
    let house = linking::update_house(
        houses,
        debts,
        HouseId::parse(&house_id)?,
        &input,
        &links.unwrap_or_default(),
    )?;
    save_owners(&mut project, ItemKind::House, house.id, owners);
    if let Some(flag) = box3 {
        project.houses_mut().set_second_home(house.id, flag)?;
    }
    Ok(house)
}

#[tauri::command]
pub fn delete_house(state: State<'_, AppState>, house_id: String) -> Result<(), AppError> {
    let mut project = state.edit(StepLabel::delete(Record::House))?;
    let (houses, debts) = project.houses_and_debts_mut();
    linking::delete_house(houses, debts, HouseId::parse(&house_id)?)?;
    Ok(())
}

/// The valuations of all houses that pass the filter, newest period first
/// (REQ-18, CSD-028).
#[tauri::command]
pub fn list_house_valuations(
    state: State<'_, AppState>,
    filter: Option<StatementFilter>,
    person: Option<String>,
) -> Result<Vec<ValuationView>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let houses = &data.houses;
    let rows = apply_filter(
        houses.all_valuations(),
        filter.as_ref(),
        |(house, valuation)| (valuation.period.month(), house.id.to_string()),
    );
    Ok(rows
        .into_iter()
        .map(|(house, valuation)| ValuationView::new(houses, house, valuation))
        .collect())
}

#[tauri::command]
pub fn add_house_valuation(
    state: State<'_, AppState>,
    house_id: String,
    period: String,
    value: String,
    note: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<ValuationView, AppError> {
    let house_id = HouseId::parse(&house_id)?;
    let period = parse_period(&period)?;
    let value = HouseValue::parse(&typed_amount(preferences.load_number_format(), &value))?;
    let note = house_note(note.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::add(Record::HouseValuation))?;
    let valuation = project
        .houses_mut()
        .add_valuation(house_id, period, value, note)?;
    valuation_view(&project, &valuation)
}

#[tauri::command]
pub fn update_house_valuation(
    state: State<'_, AppState>,
    house_id: String,
    period: String,
    new_period: String,
    value: String,
    note: Option<String>,
    preferences: State<'_, Preferences>,
) -> Result<ValuationView, AppError> {
    let house_id = HouseId::parse(&house_id)?;
    let period = parse_period(&period)?;
    let new_period = parse_period(&new_period)?;
    let value = HouseValue::parse(&typed_amount(preferences.load_number_format(), &value))?;
    let note = house_note(note.as_deref().unwrap_or_default())?;
    let mut project = state.edit(StepLabel::edit(Record::HouseValuation))?;
    let valuation = project
        .houses_mut()
        .update_valuation(house_id, period, new_period, value, note)?;
    valuation_view(&project, &valuation)
}

#[tauri::command]
pub fn delete_house_valuation(
    state: State<'_, AppState>,
    house_id: String,
    period: String,
) -> Result<(), AppError> {
    let house_id = HouseId::parse(&house_id)?;
    let period = parse_period(&period)?;
    let mut project = state.edit(StepLabel::delete(Record::HouseValuation))?;
    project.houses_mut().delete_valuation(house_id, period)?;
    Ok(())
}

/// Form values for "copy previous month" or "copy previous year" (REQ-15).
#[tauri::command]
pub fn copy_previous_house_valuation(
    state: State<'_, AppState>,
    house_id: String,
) -> Result<HouseValuationPrefill, AppError> {
    let project = state.project()?;
    Ok(project
        .houses()
        .prefill_from_latest(HouseId::parse(&house_id)?)?)
}

/// Yearly values over all houses, newest year first (REQ-20).
#[tauri::command]
pub fn yearly_house_values(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<Vec<HouseYearlyValue>, AppError> {
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(data.houses.yearly_values())
}

/// The houses and the yearly series of the Insights chart, computed from the
/// project as it is now, saved or not (CSD-016 REQ-15).
#[tauri::command]
pub fn get_house_insights(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<HouseInsights, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(data.houses.insights(today))
}

fn valuation_view(
    project: &Project,
    valuation: &HouseValuation,
) -> Result<ValuationView, AppError> {
    let houses = project.houses();
    let house = houses
        .houses()
        .into_iter()
        .find(|house| house.id == valuation.house_id)
        .ok_or(AppError::Internal)?;
    Ok(ValuationView::new(houses, house, valuation))
}
