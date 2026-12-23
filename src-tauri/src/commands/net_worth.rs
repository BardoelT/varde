#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use tauri::State;

use super::household::view_data;
use super::AppState;
use crate::domain::net_worth::net_worth_insights;
use crate::domain::NetWorthInsights;
use crate::error::AppError;

/// The yearly net worth: houses, investments, cash and debts, computed from
/// the project as it is now, saved or not (CSD-017 REQ-13).
#[tauri::command]
pub fn get_net_worth_insights(
    state: State<'_, AppState>,
    person: Option<String>,
) -> Result<NetWorthInsights, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = view_data(&project, person.as_deref())?;
    Ok(net_worth_insights(
        &data.houses,
        &data.investments,
        &data.bank_accounts,
        &data.debts,
        today,
    ))
}
