#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

//! The page Household and the owners of items (CSD-041).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tauri::State;

use super::{typed_amount, AppState};
use crate::domain::dashboard::dashboard;
use crate::domain::household::{
    person_view, Household, ItemKey, ItemKind, OwnedItem, Owner, Person, PersonId,
};
use crate::domain::money::Money;
use crate::domain::{DomainError, NumberFormat, ProjectData};
use crate::error::AppError;
use crate::storage::{Project, Record, StepLabel};

/// One owner as the form sends it: the person and the typed share.
#[derive(Clone, Debug, Deserialize)]
pub struct OwnerInput {
    /// The person id.
    pub person: String,
    /// The share in percent, typed in the number format of the user.
    pub share: String,
}

/// Reads the typed owners of a form (CSD-041 REQ-7). A share left empty is 0.00.
///
/// # Errors
/// Returns `PersonNotFound` or `SharesInvalid`.
pub fn owners_from_input(
    format: NumberFormat,
    input: &[OwnerInput],
) -> Result<Vec<Owner>, DomainError> {
    input
        .iter()
        .map(|owner| {
            let text = owner.share.trim();
            let share = if text.is_empty() {
                Decimal::ZERO
            } else {
                typed_amount(format, text)
                    .parse::<Decimal>()
                    .map_err(|_| DomainError::SharesInvalid)?
            };
            Ok(Owner {
                person: PersonId::parse(&owner.person)?,
                share,
            })
        })
        .collect()
}

/// Checks the owners of a form before anything is saved, so a refused form
/// changes nothing. `None` means the form had no owners block.
///
/// # Errors
/// As [`owners_from_input`] and the checks of the household.
pub fn checked_form_owners(
    household: &Household,
    kind: ItemKind,
    format: NumberFormat,
    input: Option<&[OwnerInput]>,
) -> Result<Option<Vec<Owner>>, DomainError> {
    input
        .map(|input| household.checked_owners(kind, &owners_from_input(format, input)?))
        .transpose()
}

/// Saves the owners a form sent to an item that was just saved.
pub fn save_owners(
    project: &mut Project,
    kind: ItemKind,
    id: impl std::fmt::Display,
    owners: Option<Vec<Owner>>,
) {
    if let Some(owners) = owners {
        // Checked before the item was saved, so this cannot fail.
        let _ = project
            .household_mut()
            .set_owners(ItemKey::new(kind, id), &owners);
    }
}

/// A debt linked to a house starts with the shares of the house (CSD-041 REQ-8).
pub fn follow_house(
    project: &mut Project,
    debt_id: impl std::fmt::Display,
    house_id: impl std::fmt::Display,
) {
    project.household_mut().copy_owners(
        &ItemKey::new(ItemKind::House, house_id),
        ItemKey::new(ItemKind::Debt, debt_id),
    );
}

/// The three figures of the table of the page Household (CSD-041 REQ-3).
#[derive(Serialize)]
pub struct Figures {
    /// Net worth now, none without data.
    net_worth: Option<Money>,
    /// Total gross of the latest year with income, none without income.
    income: Option<Money>,
    /// The latest debts, none without data.
    debts: Option<Money>,
}

/// A person with what they own and their figures.
#[derive(Serialize)]
pub struct PersonView {
    #[serde(flatten)]
    person: Person,
    items: Vec<OwnedItem>,
    #[serde(flatten)]
    figures: Figures,
}

/// The payload of `get_household`.
#[derive(Serialize)]
pub struct HouseholdView {
    people: Vec<PersonView>,
    household: Figures,
    max_people: usize,
}

fn figures(data: &ProjectData, today: time::Date) -> Figures {
    let board = dashboard(data, today);
    let income = data
        .income
        .yearly_totals()
        .into_iter()
        .max_by_key(|total| total.year)
        .map(|total| total.total_gross);
    Figures {
        net_worth: board.net_worth.value,
        income,
        debts: board.debts.value,
    }
}

/// The people, what each owns, and the figures per person and for the
/// household (CSD-041 REQ-3).
#[tauri::command]
pub fn get_household(state: State<'_, AppState>) -> Result<HouseholdView, AppError> {
    let today = state.today_date();
    let project = state.project()?;
    let data = project.data();
    let index = data.item_index();
    let household = figures(data, today);
    let mut people = Vec::new();
    for person in data.household.people() {
        let view = person_view(data, person.id)?;
        let mut own = figures(&view, today);
        // A person without income shows 0.00 while the household has some.
        if own.income.is_none() && household.income.is_some() {
            own.income = Some(Money::default());
        }
        people.push(PersonView {
            person: person.clone(),
            items: data.household.items_of(person.id, &index),
            figures: own,
        });
    }
    Ok(HouseholdView {
        people,
        household,
        max_people: crate::domain::household::MAX_PEOPLE,
    })
}

/// Adds a person (CSD-041 REQ-4).
#[tauri::command]
pub fn add_person(
    state: State<'_, AppState>,
    name: String,
    role: String,
) -> Result<Person, AppError> {
    let mut project = state.edit(StepLabel::add(Record::Person))?;
    Ok(project.household_mut().add_person(&name, &role)?)
}

/// Changes the name and role of a person.
#[tauri::command]
pub fn update_person(
    state: State<'_, AppState>,
    person_id: String,
    name: String,
    role: String,
) -> Result<Person, AppError> {
    let mut project = state.edit(StepLabel::edit(Record::Person))?;
    let index = project.data().item_index();
    Ok(project
        .household_mut()
        .update_person(PersonId::parse(&person_id)?, &name, &role, &index)?)
}

/// Deletes a person who owns nothing (CSD-041 REQ-5).
#[tauri::command]
pub fn delete_person(state: State<'_, AppState>, person_id: String) -> Result<(), AppError> {
    let mut project = state.edit(StepLabel::delete(Record::Person))?;
    let index = project.data().item_index();
    project
        .household_mut()
        .delete_person(PersonId::parse(&person_id)?, &index)?;
    Ok(())
}

/// One owner of an item: a person and a share.
#[derive(Serialize)]
pub struct OwnerView {
    person: PersonId,
    share: Decimal,
}

/// The owner shares of every item of a kind, by item id, for the forms and
/// the "Share" tags (CSD-041 REQ-7, REQ-10).
#[tauri::command]
pub fn get_owners(
    state: State<'_, AppState>,
    kind: String,
) -> Result<std::collections::BTreeMap<String, Vec<OwnerView>>, AppError> {
    let kind = match kind.as_str() {
        "bank_account" => ItemKind::BankAccount,
        "investment" => ItemKind::Investment,
        "house" => ItemKind::House,
        "debt" => ItemKind::Debt,
        "job" => ItemKind::Job,
        _ => return Err(DomainError::SharesInvalid.into()),
    };
    let project = state.project()?;
    let data = project.data();
    Ok(data
        .item_index()
        .items()
        .iter()
        .filter(|(key, _)| key.kind == kind)
        .map(|(key, _)| {
            (
                key.id.clone(),
                data.household
                    .owners_of(key)
                    .into_iter()
                    .map(|owner| OwnerView {
                        person: owner.person,
                        share: owner.share,
                    })
                    .collect(),
            )
        })
        .collect())
}

/// The project as the person filter shows it: the whole project, or the
/// shares of one person (CSD-041 REQ-10).
///
/// # Errors
/// Returns `PersonNotFound` for an unknown person id.
pub fn view_data<'a>(
    project: &'a Project,
    person: Option<&str>,
) -> Result<std::borrow::Cow<'a, ProjectData>, AppError> {
    match person.filter(|person| !person.is_empty()) {
        None => Ok(std::borrow::Cow::Borrowed(project.data())),
        Some(person) => Ok(std::borrow::Cow::Owned(person_view(
            project.data(),
            PersonId::parse(person)?,
        )?)),
    }
}
