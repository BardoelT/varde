#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use tauri::State;

use super::household::view_data;
use super::AppState;
use crate::domain::ratios::{ratios, RatioSources};
use crate::domain::Ratios;
use crate::error::AppError;
use serde::Serialize;

/// The yearly ratios between income, wealth, growth and expenses, computed from
/// the project as it is now, saved or not (CSD-018 REQ-12).
#[tauri::command]
pub fn get_ratios(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<RatiosView, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    let for_person = person.as_deref().is_some_and(|person| !person.is_empty());
    let mut result = ratios(
        &RatioSources {
            income: &data.income,
            expenses: &data.expenses,
            houses: &data.houses,
            investments: &data.investments,
            bank_accounts: &data.bank_accounts,
            debts: &data.debts,
        },
        today,
    );
    if for_person {
        // Expenses stay with the household, so the ratios that need them have
        // no figure for one person (CSD-041 REQ-11).
        for year in &mut result.years {
            year.disposable_income = None;
            year.disposable_percent = None;
            year.disposable_percent_label = crate::domain::charts::percent_label(None);
        }
    }
    Ok(RatiosView {
        ratios: result,
        expenses_unavailable: for_person,
    })
}

/// The ratios, and whether the ones that need expenses are left out because a
/// person is selected.
#[derive(Serialize)]
pub struct RatiosView {
    #[serde(flatten)]
    ratios: Ratios,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    expenses_unavailable: bool,
}
