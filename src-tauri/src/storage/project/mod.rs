use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

mod history;

pub use history::{Record, StepLabel};

use history::{Entry, History};

use super::{file, RecentProjects, StorageError};
use crate::domain::household::Household;
use crate::domain::{
    BankAccounts, Debts, Expenses, Houses, Income, Investments, ProjectData, Settings, Transactions,
};

/// The extension of project files.
const EXTENSION: &str = "varde";

/// Whether the project differs from disk, whether it has a file yet, and what
/// Edit > Undo and Redo would apply (CSD-027 REQ-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectStatus {
    pub unsaved_changes: bool,
    pub has_path: bool,
    /// The step Undo would take back, if any.
    pub undo_label: Option<StepLabel>,
    /// The step Redo would apply again, if any.
    pub redo_label: Option<StepLabel>,
}

/// Result of a save that may ask for a path first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    Saved,
    /// The user cancelled the path dialog; nothing was written.
    Cancelled,
}

/// Where a save would write, and whether it would replace another file (REQ-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveTarget {
    /// The path with the `.varde` extension (REQ-15).
    pub path: PathBuf,
    /// A file other than the project's own already exists there.
    pub replaces_other_file: bool,
}

/// Result of an open that asks for a file first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenOutcome {
    Opened,
    /// The user cancelled the file dialog; nothing changed.
    Cancelled,
}

/// The project in memory: its data, the file it belongs to and the state last
/// written to or read from that file (CSD-002).
#[derive(Debug, Default)]
pub struct Project {
    data: ProjectData,
    saved: ProjectData,
    path: Option<PathBuf>,
    /// The file that was backed up, or created, by a save in this session: the
    /// backup is made once per file per session, before the first write
    /// (CSD-002 REQ-28).
    backed_up: Option<PathBuf>,
    /// The steps that can be undone and redone (CSD-027). Memory only.
    history: History,
    /// Where the last used path is remembered, if anywhere (REQ-10).
    memory: Option<RecentProjects>,
    /// Why the remembered file could not be reopened at start (REQ-11).
    startup_notice: Option<StorageError>,
}

impl Project {
    /// An empty project with no path (REQ-6, REQ-8).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// All the data of the project, for the figures that span every area
    /// (CSD-004).
    #[must_use]
    pub fn data(&self) -> &ProjectData {
        &self.data
    }

    /// The income data.
    #[must_use]
    pub fn income(&self) -> &Income {
        &self.data.income
    }

    /// Mutable income data. Edits show up in [`Project::status`] by comparison
    /// with the last saved state, so no separate flag can go stale (REQ-3).
    pub fn income_mut(&mut self) -> &mut Income {
        &mut self.data.income
    }

    /// The investment accounts and statements (CSD-005).
    #[must_use]
    pub fn investments(&self) -> &Investments {
        &self.data.investments
    }

    /// Mutable investments. Like the income data, changes show up in
    /// [`Project::status`] by comparison with the last saved state.
    pub fn investments_mut(&mut self) -> &mut Investments {
        &mut self.data.investments
    }

    /// The bank accounts and their entries (CSD-009).
    #[must_use]
    pub fn bank_accounts(&self) -> &BankAccounts {
        &self.data.bank_accounts
    }

    /// Mutable bank accounts. Like the income data, changes show up in
    /// [`Project::status`] by comparison with the last saved state.
    pub fn bank_accounts_mut(&mut self) -> &mut BankAccounts {
        &mut self.data.bank_accounts
    }

    /// The debts and their statements (CSD-011).
    #[must_use]
    pub fn debts(&self) -> &Debts {
        &self.data.debts
    }

    /// Mutable debts. Like the income data, changes show up in
    /// [`Project::status`] by comparison with the last saved state.
    pub fn debts_mut(&mut self) -> &mut Debts {
        &mut self.data.debts
    }

    /// The houses and their valuations (CSD-015).
    #[must_use]
    pub fn houses(&self) -> &Houses {
        &self.data.houses
    }

    /// Mutable houses. Like the income data, changes show up in
    /// [`Project::status`] by comparison with the last saved state.
    pub fn houses_mut(&mut self) -> &mut Houses {
        &mut self.data.houses
    }

    /// The houses and the debts together, for the changes that touch both
    /// (CSD-019, CSD-020, CSD-026).
    pub fn houses_and_debts_mut(&mut self) -> (&mut Houses, &mut Debts) {
        (&mut self.data.houses, &mut self.data.debts)
    }

    /// The expenses (CSD-013).
    #[must_use]
    pub fn expenses(&self) -> &Expenses {
        &self.data.expenses
    }

    /// Mutable expenses. Like the income data, changes show up in
    /// [`Project::status`] by comparison with the last saved state.
    pub fn expenses_mut(&mut self) -> &mut Expenses {
        &mut self.data.expenses
    }

    /// The bank transactions, categories and rules (CSD-032).
    #[must_use]
    pub fn transactions(&self) -> &Transactions {
        &self.data.transactions
    }

    /// Mutable transactions. Like the income data, changes show up in
    /// [`Project::status`] by comparison with the last saved state.
    pub fn transactions_mut(&mut self) -> &mut Transactions {
        &mut self.data.transactions
    }

    /// The people and the owner shares (CSD-041).
    #[must_use]
    pub fn household(&self) -> &Household {
        &self.data.household
    }

    /// Mutable household data.
    pub fn household_mut(&mut self) -> &mut Household {
        &mut self.data.household
    }

    /// The project settings (CSD-003).
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.data.settings
    }

    /// Mutable project settings. Like the income data, changes show up in
    /// [`Project::status`] by comparison (CSD-003 AC-4.2).
    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.data.settings
    }

    /// Unsaved-changes indicator, whether a path is set, and the undo and redo
    /// labels.
    #[must_use]
    pub fn status(&self) -> ProjectStatus {
        ProjectStatus {
            unsaved_changes: self.data != self.saved,
            has_path: self.path.is_some(),
            undo_label: self.history.undo_label(),
            redo_label: self.history.redo_label(),
        }
    }

    /// The name of the project file with its extension, without its folder
    /// (CSD-024 REQ-8). `None` while the project has no path.
    #[must_use]
    pub fn file_name(&self) -> Option<String> {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
    }

    /// A copy of the data as it is now, taken before a change so the change
    /// can become a step (CSD-027 CON-1).
    #[must_use]
    pub fn snapshot(&self) -> ProjectData {
        self.data.clone()
    }

    /// Records a step when the data now differs from `before`. A change that
    /// did nothing, such as a rejected one, records no step and leaves the redo
    /// steps alone (CSD-027 REQ-7).
    pub fn record_step(&mut self, label: StepLabel, before: ProjectData) {
        if self.data != before {
            self.history.push(label, before);
        }
    }

    /// Takes back the most recent step (CSD-027 REQ-1).
    ///
    /// # Errors
    /// Returns `NothingToUndo` when there is no step to take back.
    pub fn undo(&mut self) -> Result<StepLabel, StorageError> {
        let entry = self.history.pop_undo().ok_or(StorageError::NothingToUndo)?;
        let label = entry.label;
        let current = self.swap_data(entry.data);
        self.history.keep_for_redo(Entry {
            label,
            data: current,
        });
        Ok(label)
    }

    /// Applies again the step that was last undone (CSD-027 REQ-2).
    ///
    /// # Errors
    /// Returns `NothingToRedo` when there is no step to apply.
    pub fn redo(&mut self) -> Result<StepLabel, StorageError> {
        let entry = self.history.pop_redo().ok_or(StorageError::NothingToRedo)?;
        let label = entry.label;
        let current = self.swap_data(entry.data);
        self.history.keep_for_undo(Entry {
            label,
            data: current,
        });
        Ok(label)
    }

    /// The project settings and the transactions together, for the import,
    /// which reads the currency and changes the transactions.
    pub fn settings_and_transactions_mut(&mut self) -> (&Settings, &mut Transactions) {
        (&self.data.settings, &mut self.data.transactions)
    }

    /// Puts `data` in place and returns what was there. The settings stay as
    /// they are: the currency is not part of any step (CSD-027 REQ-4).
    fn swap_data(&mut self, mut data: ProjectData) -> ProjectData {
        data.settings = self.data.settings;
        std::mem::replace(&mut self.data, data)
    }

    /// The size of the project file as it would be written now, in bytes
    /// (CSD-002 REQ-27).
    ///
    /// # Errors
    /// Returns `SaveFailed` when the project cannot be rendered.
    pub fn file_size(&self) -> Result<u64, StorageError> {
        file::size_of(&self.data)
    }

    /// Writes to `path` with a given size limit, for the tests of REQ-27.
    #[cfg(test)]
    pub(crate) fn write_limited_for_test(
        &self,
        path: &Path,
        max_bytes: u64,
    ) -> Result<(), StorageError> {
        file::write_limited(path, &self.data, max_bytes)
    }

    /// Puts back the data a change started from, without recording a step: the
    /// change was refused after it was made (CSD-002 REQ-27).
    pub(crate) fn restore_data(&mut self, data: ProjectData) {
        self.data = data;
    }

    /// Replaces the project with an empty one that has no path (REQ-6).
    ///
    /// The remembered path is left alone: starting a new project is not using
    /// another file (REQ-10).
    pub fn reset(&mut self) {
        let memory = self.memory.take();
        *self = Self::new();
        self.memory = memory;
    }

    /// Starts using `memory` and reopens the file it remembers, if any (REQ-8).
    ///
    /// If that file cannot be opened the project stays empty and the reason is
    /// kept for [`Project::take_startup_notice`] (REQ-11). The path is forgotten
    /// only when the file is gone for good, that is its folder exists and the
    /// file does not (REQ-12); in every other case, such as an unmounted drive or
    /// an unusable file, it is kept (REQ-13).
    #[cfg(test)]
    pub fn restore(&mut self, memory: RecentProjects) {
        self.restore_with(memory, None);
    }

    /// [`Project::restore`] where the system handed over `handed` at start
    /// (REQ-36): that file is opened instead of the remembered one. If it cannot
    /// be opened the project stays empty, the reason is kept for the startup
    /// notice and the recent list is left as it was.
    pub fn restore_with(&mut self, memory: RecentProjects, handed: Option<PathBuf>) {
        let remembered = memory.latest();
        self.memory = Some(memory);
        if let Some(path) = handed {
            self.start_with(&path);
            return;
        }
        let Some(path) = remembered else {
            return;
        };
        if let Err(error) = self.open(&path) {
            if is_gone_for_good(&path, &error) {
                if let Some(memory) = &self.memory {
                    memory.remove(&path);
                }
            }
            self.startup_notice = Some(error);
        }
    }

    /// Replaces whatever is open with the file the system handed over at start
    /// (REQ-36). A failure leaves an empty project and a startup notice.
    pub fn start_with(&mut self, path: &Path) {
        let memory = self.memory.take();
        *self = Self::new();
        self.memory = memory;
        if let Err(error) = self.open(path) {
            self.startup_notice = Some(error);
        }
    }

    /// The recent list, newest first (REQ-31). Empty without a config folder.
    #[must_use]
    pub fn recent_paths(&self) -> Vec<PathBuf> {
        self.memory.as_ref().map_or_default(RecentProjects::load)
    }

    /// The project's path, for the tests.
    #[cfg(test)]
    pub(crate) fn path_for_test(&self) -> Option<PathBuf> {
        self.path.clone()
    }

    /// Opens the `index`th entry of the recent list (REQ-33). The entry is
    /// removed when the file is gone for good and kept in every other case.
    ///
    /// # Errors
    /// Returns `OpenFailed` for an index outside the list, or the errors of
    /// [`Project::open`]; the project is left unchanged.
    pub fn open_recent(&mut self, index: usize) -> Result<(), StorageError> {
        let path = self.recent_paths().into_iter().nth(index).ok_or_else(|| {
            StorageError::OpenFailed(io::Error::from(io::ErrorKind::InvalidInput))
        })?;
        self.open_forgetting(&path)
    }

    /// Opens `path` as File > Open does; a file that is gone for good is
    /// removed from the recent list (REQ-12, REQ-33).
    ///
    /// # Errors
    /// The errors of [`Project::open`]; the project is left unchanged.
    pub fn open_forgetting(&mut self, path: &Path) -> Result<(), StorageError> {
        self.open(path).inspect_err(|error| {
            if is_gone_for_good(path, error) {
                if let Some(memory) = &self.memory {
                    memory.remove(path);
                }
            }
        })
    }

    /// Empties the recent list (REQ-32). The open project is untouched.
    pub fn clear_recent(&self) {
        if let Some(memory) = &self.memory {
            memory.clear();
        }
    }

    /// The reason the last project was not reopened, once.
    pub fn take_startup_notice(&mut self) -> Option<StorageError> {
        self.startup_notice.take()
    }

    /// Remembers the current path. Best effort: a project that was saved or
    /// opened fine must not fail because the settings could not be written.
    fn remember(&self) {
        if let (Some(memory), Some(path)) = (&self.memory, &self.path) {
            let _ = memory.record(path);
        }
    }

    /// Writes to the current path.
    ///
    /// # Errors
    /// Returns `NoPath` when the project has no file yet, or `SaveFailed`; in
    /// both cases the unsaved indicator stays and any existing file is intact.
    pub fn save(&mut self) -> Result<(), StorageError> {
        let path = self.path.clone().ok_or(StorageError::NoPath)?;
        self.save_as(path)
    }

    /// Writes to `path`, which becomes the project's path (REQ-1).
    ///
    /// # Errors
    /// Returns `SaveFailed`; the project keeps its previous path and stays unsaved.
    pub fn save_as(&mut self, path: PathBuf) -> Result<(), StorageError> {
        let path = with_extension(path);
        if self.backed_up.as_deref() != Some(path.as_path()) {
            file::backup(&path)?;
        }
        file::write(&path, &self.data)?;
        self.backed_up = Some(path.clone());
        self.saved = self.data.clone();
        self.path = Some(path);
        self.remember();
        Ok(())
    }

    /// The file a save to `path` writes, and whether that replaces a file that
    /// is not the project's own (REQ-14, REQ-15).
    #[must_use]
    pub fn save_target(&self, path: PathBuf) -> SaveTarget {
        let path = with_extension(path);
        let replaces_other_file = path.exists() && self.path.as_deref() != Some(path.as_path());
        SaveTarget {
            path,
            replaces_other_file,
        }
    }

    /// Saves to the current path, or asks for one if there is none yet. A
    /// `None` from `ask_path` means the user cancelled (AC-1.3, AC-1.5);
    /// `confirm_overwrite` is asked with the final path before another file is
    /// replaced, and a `false` cancels the save (REQ-14).
    ///
    /// # Errors
    /// Returns `SaveFailed`.
    pub fn save_asking(
        &mut self,
        ask_path: impl FnOnce() -> Option<PathBuf>,
        confirm_overwrite: impl FnOnce(&Path) -> bool,
    ) -> Result<SaveOutcome, StorageError> {
        if self.path.is_some() {
            self.save()?;
            return Ok(SaveOutcome::Saved);
        }
        self.save_as_asking(ask_path, confirm_overwrite)
    }

    /// Always asks for a path, even if there is one (Save As, AC-1.4).
    ///
    /// # Errors
    /// Returns `SaveFailed`.
    pub fn save_as_asking(
        &mut self,
        ask_path: impl FnOnce() -> Option<PathBuf>,
        confirm_overwrite: impl FnOnce(&Path) -> bool,
    ) -> Result<SaveOutcome, StorageError> {
        let Some(path) = ask_path() else {
            return Ok(SaveOutcome::Cancelled);
        };
        let target = self.save_target(path);
        if target.replaces_other_file && !confirm_overwrite(&target.path) {
            return Ok(SaveOutcome::Cancelled);
        }
        self.save_as(target.path)?;
        Ok(SaveOutcome::Saved)
    }

    /// Replaces the project with the contents of `path` (REQ-2).
    ///
    /// # Errors
    /// Returns `OpenFailed` or `InvalidFile`; the project is left unchanged.
    pub fn open(&mut self, path: &Path) -> Result<(), StorageError> {
        let data = file::read(path)?;
        self.saved = data.clone();
        self.data = data;
        self.path = Some(path.to_path_buf());
        // A different project starts with no history (CSD-027 REQ-8). A failed
        // open returned above and keeps it (AC-8.2).
        self.history.clear();
        self.remember();
        Ok(())
    }

    /// Opens the file `ask_path` returns; `None` means the user cancelled.
    ///
    /// # Errors
    /// Returns `OpenFailed` or `InvalidFile`; the project is left unchanged.
    pub fn open_asking(
        &mut self,
        ask_path: impl FnOnce() -> Option<PathBuf>,
    ) -> Result<OpenOutcome, StorageError> {
        let Some(path) = ask_path() else {
            return Ok(OpenOutcome::Cancelled);
        };
        self.open(&path)?;
        Ok(OpenOutcome::Opened)
    }
}

/// Whether a remembered file that failed to open is gone for good: its folder
/// exists and the file does not (REQ-12). Anything else, such as a missing
/// folder, an unreadable folder or a file that exists but is unusable, may be
/// temporary (REQ-13).
fn is_gone_for_good(path: &Path, error: &StorageError) -> bool {
    let missing = matches!(
        error,
        StorageError::OpenFailed(cause) if cause.kind() == std::io::ErrorKind::NotFound
    );
    missing && path.parent().is_some_and(Path::is_dir)
}

/// Appends `.varde` unless the name already ends in it (REQ-15).
fn with_extension(path: PathBuf) -> PathBuf {
    let has_extension = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION));
    if has_extension {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(".");
    name.push(EXTENSION);
    PathBuf::from(name)
}

#[cfg(test)]
mod ac_tests;
#[cfg(test)]
mod ac_tests_csd003;
#[cfg(test)]
mod ac_tests_csd013;
#[cfg(test)]
mod bank_accounts_tests;
#[cfg(test)]
mod box3_tests;
#[cfg(test)]
mod budgets_tests;
#[cfg(test)]
mod debts_tests;
#[cfg(test)]
mod expenses_tests;
#[cfg(test)]
mod history_tests;
#[cfg(test)]
mod household_tests;
#[cfg(test)]
mod houses_tests;
#[cfg(test)]
mod investments_tests;
#[cfg(test)]
mod job_slots_tests;
#[cfg(test)]
mod notes_tests;
#[cfg(test)]
mod opening_tests;
#[cfg(test)]
mod pension_tests;
#[cfg(test)]
mod recent_tests;
#[cfg(test)]
mod safety_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transactions_tests;

/// Takes the household out of a project file value, as a file of version 7 or
/// below has none (CSD-002 REQ-39). Tests use it to make an older file.
#[cfg(test)]
pub(crate) fn without_household(value: &mut serde_json::Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    object.remove("people");
    // Pension savings came with version 9.
    if let Some(income) = object
        .get_mut("income")
        .and_then(serde_json::Value::as_object_mut)
    {
        income.remove("pension_savings");
    }
    for (area, list) in [
        ("income", "jobs"),
        ("investments", "accounts"),
        ("bank_accounts", "accounts"),
        ("debts", "debts"),
        ("houses", "houses"),
    ] {
        let items = object
            .get_mut(area)
            .and_then(|area| area.get_mut(list))
            .and_then(serde_json::Value::as_array_mut);
        for item in items.into_iter().flatten() {
            if let Some(item) = item.as_object_mut() {
                item.remove("owner");
                item.remove("owners");
            }
        }
    }
}
