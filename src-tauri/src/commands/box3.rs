#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use serde::Serialize;
use tauri::State;

use super::AppState;
use crate::domain::box3::{box3_view, Box3View};
use crate::error::AppError;

/// The box 3 table of the whole household (CSD-044 REQ-4).
#[tauri::command]
pub fn get_box3(state: State<'_, AppState>) -> Result<Box3View, AppError> {
    let today = state.today();
    let project = state.project()?;
    Ok(box3_view(project.data(), today))
}

/// What the forms need: whether to show their box 3 field, and which items
/// have it ticked.
#[derive(Serialize)]
pub struct Box3Marks {
    shown: bool,
    excluded: Vec<String>,
    second_homes: Vec<String>,
}

#[tauri::command]
pub fn get_box3_marks(state: State<'_, AppState>) -> Result<Box3Marks, AppError> {
    let today = state.today();
    let project = state.project()?;
    let data = project.data();
    let view = box3_view(data, today);
    let banks = data.bank_accounts.accounts().into_iter();
    let investments = data.investments.accounts().into_iter();
    let debts = data.debts.debts().into_iter();
    let excluded = banks
        .filter(|account| account.exclude_box3)
        .map(|account| account.id.to_string())
        .chain(
            investments
                .filter(|account| account.exclude_box3)
                .map(|account| account.id.to_string()),
        )
        .chain(
            debts
                .filter(|debt| debt.exclude_box3)
                .map(|debt| debt.id.to_string()),
        )
        .collect();
    let second_homes = data
        .houses
        .houses()
        .iter()
        .filter(|house| house.second_home)
        .map(|house| house.id.to_string())
        .collect();
    Ok(Box3Marks {
        shown: view.offered && view.enabled,
        excluded,
        second_homes,
    })
}

/// Turns the table on or off and says whether two adults are fiscal partners
/// (CSD-044 REQ-1, REQ-2).
#[tauri::command]
pub fn set_box3_settings(
    state: State<'_, AppState>,
    enabled: bool,
    partner: bool,
) -> Result<Box3View, AppError> {
    let today = state.today();
    let mut project = state.project()?;
    let before = project.snapshot();
    let settings = project.settings_mut();
    settings.box3 = enabled;
    settings.box3_without_partner = !partner;
    if project.data() != &before {
        state.autosave(&mut project);
    }
    state.sync_title(&project);
    Ok(box3_view(project.data(), today))
}
