//! Quick search (CSD-039): finds records of the open project by typed words.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]

use tauri::State;

use super::AppState;
use crate::domain::search::{self, Kind, SearchAnswer};
use crate::error::AppError;

/// The records that match `query`, grouped by kind (CSD-039 REQ-6, REQ-7). The
/// query and the limit are bounded in the domain (REQ-19); the query is never
/// logged (CON-4). Read only: nothing in the project changes (REQ-16).
#[tauri::command]
pub fn search(
    state: State<'_, AppState>,
    query: String,
    limit: u32,
    kind: Option<Kind>,
) -> Result<SearchAnswer, AppError> {
    let project = state.project()?;
    Ok(search::search(project.data(), &query, limit, kind))
}
