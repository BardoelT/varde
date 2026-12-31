//! `#[tauri::command]` handlers: validate input, call the domain, map errors.

pub mod bank_accounts;
pub mod box3;
pub mod dashboard;
pub mod debts;
pub mod expenses;
pub mod household;
pub mod houses;
pub mod income;
pub mod investments;
pub mod net_worth;
pub mod preferences;
pub mod project;
pub mod ratios;
pub mod search;
pub mod settings;
pub mod transactions;
pub mod updates;

use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use time::{Date, OffsetDateTime, UtcOffset};

use crate::domain::{window_title, NumberFormat, ProjectData, YearMonth};
use crate::error::AppError;
use crate::storage::{Project, StepLabel};

/// Text that no amount parser accepts. A typed amount that does not fit the
/// number format becomes this, so the area reports its own invalid-amount
/// error and nothing is guessed (CSD-029 REQ-7).
const NOT_AN_AMOUNT: &str = "?";

/// The canonical text of an amount typed in `format` (CSD-029 REQ-6). The area
/// that receives it still validates and rounds it (CSD-000 CON-8).
#[must_use]
pub(crate) fn typed_amount(format: NumberFormat, text: &str) -> String {
    format
        .typed_to_canonical(text)
        .unwrap_or_else(|| NOT_AN_AMOUNT.to_owned())
}

/// [`typed_amount`] for an amount that may be left out.
#[must_use]
pub(crate) fn typed_amount_opt(format: NumberFormat, text: Option<String>) -> Option<String> {
    text.map(|text| typed_amount(format, &text))
}

/// The project locked for one change. When it goes out of scope after a change
/// that altered the data, the change becomes one undo step (CSD-027 REQ-3).
/// A rejected change alters nothing and records nothing (REQ-7).
pub struct Edit<'a> {
    state: &'a AppState,
    project: MutexGuard<'a, Project>,
    label: StepLabel,
    before: Option<ProjectData>,
}

impl Deref for Edit<'_> {
    type Target = Project;

    fn deref(&self) -> &Project {
        &self.project
    }
}

impl DerefMut for Edit<'_> {
    fn deref_mut(&mut self) -> &mut Project {
        &mut self.project
    }
}

impl Edit<'_> {
    /// Takes the change back: the project is as it was when the edit began, no
    /// step is recorded and nothing is saved.
    pub fn discard(&mut self) {
        if let Some(before) = self.before.take() {
            self.project.restore_data(before);
        }
    }
}

impl Drop for Edit<'_> {
    fn drop(&mut self) {
        let mut changed = false;
        if let Some(before) = self.before.take() {
            changed = self.project.data() != &before;
            self.project.record_step(self.label, before);
        }
        if changed {
            self.state.autosave(&mut self.project);
        }
        self.state.sync_title(&self.project);
    }
}

/// Puts a title on the main window.
type TitleSink = Box<dyn Fn(&str) + Send + Sync>;

/// Tells the frontend that an autosave failed, with the safe error code.
type FailureSink = Box<dyn Fn(&AppError) + Send + Sync>;

/// Shared app state: the open project and the local UTC offset, read once at
/// startup while the process is still single-threaded.
pub struct AppState {
    project: Mutex<Project>,
    /// Sets the window title; installed once the app exists (CSD-024 section 5).
    title_sink: OnceLock<TitleSink>,
    /// Reports a failed autosave; installed once the app exists (CSD-002 REQ-26).
    failure_sink: OnceLock<FailureSink>,
    /// The Autosave preference, kept here so a step needs no file read (CSD-002 REQ-24).
    autosave: AtomicBool,
    /// The file the system handed over while the app runs, waiting for the
    /// frontend's confirmation (CSD-002 REQ-35). It never leaves Rust.
    pending_file: Mutex<Option<PathBuf>>,
    /// Whether the frontend has started and asked for the startup notice: a
    /// file handed over before that is the file of the start (REQ-36).
    started: AtomicBool,
    /// The code of the last failed autosave, which a test can read.
    #[cfg(test)]
    last_autosave_failure: Mutex<Option<&'static str>>,
    /// How many times an autosave wrote the file, which a test can read.
    #[cfg(test)]
    autosave_writes: Mutex<u32>,
    /// The title last set, which a test can read where the mock runtime keeps none.
    #[cfg(test)]
    last_title: Mutex<String>,
    utc_offset: UtcOffset,
    /// A fixed "today" so tests that compare whole outputs do not depend on
    /// the clock.
    #[cfg(test)]
    fixed_today: Mutex<Option<Date>>,
}

impl AppState {
    /// A fresh empty project (CSD-002 REQ-8).
    #[must_use]
    pub fn new(utc_offset: UtcOffset) -> Self {
        Self {
            project: Mutex::new(Project::new()),
            title_sink: OnceLock::new(),
            failure_sink: OnceLock::new(),
            autosave: AtomicBool::new(true),
            pending_file: Mutex::new(None),
            started: AtomicBool::new(false),
            #[cfg(test)]
            last_autosave_failure: Mutex::new(None),
            #[cfg(test)]
            autosave_writes: Mutex::new(0),
            #[cfg(test)]
            last_title: Mutex::new(String::new()),
            utc_offset,
            #[cfg(test)]
            fixed_today: Mutex::new(None),
        }
    }

    /// Locks the project. Keep the guard short-lived: never hold it across a
    /// native dialog, or closing the window could deadlock.
    ///
    /// # Errors
    /// Returns `Internal` if a previous holder panicked.
    pub fn project(&self) -> Result<MutexGuard<'_, Project>, AppError> {
        self.project.lock().map_err(|_| AppError::Internal)
    }

    /// Locks the project for one change that is undoable as `label`. Every
    /// command that changes project data (not settings) goes through here, so
    /// there is one place that records steps (CSD-027 CON-1). Keep the guard
    /// short-lived, like [`AppState::project`].
    ///
    /// # Errors
    /// Returns `Internal` if a previous holder panicked.
    pub fn edit(&self, label: StepLabel) -> Result<Edit<'_>, AppError> {
        let project = self.project()?;
        let before = Some(project.snapshot());
        Ok(Edit {
            state: self,
            project,
            label,
            before,
        })
    }

    /// Installs what sets the window title. Only the first call counts.
    pub fn set_title_sink(&self, sink: impl Fn(&str) + Send + Sync + 'static) {
        let _ = self.title_sink.set(Box::new(sink));
    }

    /// Installs what reports a failed autosave. Only the first call counts.
    pub fn set_failure_sink(&self, sink: impl Fn(&AppError) + Send + Sync + 'static) {
        let _ = self.failure_sink.set(Box::new(sink));
    }

    /// Holds `path` until the frontend has confirmed and asks for it.
    pub fn set_pending_file(&self, path: PathBuf) {
        if let Ok(mut pending) = self.pending_file.lock() {
            *pending = Some(path);
        }
    }

    /// Takes the file waiting for the frontend, once.
    pub fn take_pending_file(&self) -> Option<PathBuf> {
        self.pending_file.lock().ok()?.take()
    }

    /// Notes that the frontend has started (it asked for the startup notice).
    pub fn mark_started(&self) {
        self.started.store(true, Ordering::Relaxed);
    }

    /// Whether the frontend has started.
    #[must_use]
    pub fn is_started(&self) -> bool {
        self.started.load(Ordering::Relaxed)
    }

    /// Switches autosave on or off (the saved preference, CSD-002 REQ-24).
    pub fn set_autosave(&self, enabled: bool) {
        self.autosave.store(enabled, Ordering::Relaxed);
    }

    /// Whether autosave is on.
    #[must_use]
    pub fn autosave_on(&self) -> bool {
        self.autosave.load(Ordering::Relaxed)
    }

    /// Writes the project file after a step when autosave is on, the project
    /// has a path and it differs from the file (CSD-002 REQ-23). A failed write
    /// keeps the change and the unsaved indicator and is reported without the
    /// path (REQ-26); the next step writes again.
    pub fn autosave(&self, project: &mut Project) {
        let status = project.status();
        if !self.autosave_on() || !status.has_path || !status.unsaved_changes {
            return;
        }
        let saved = project.save();
        #[cfg(test)]
        if saved.is_ok() {
            if let Ok(mut writes) = self.autosave_writes.lock() {
                *writes += 1;
            }
        }
        if let Err(error) = saved {
            let error = AppError::from(error);
            #[cfg(test)]
            if let Ok(mut last) = self.last_autosave_failure.lock() {
                *last = Some(error.code());
            }
            if let Some(sink) = self.failure_sink.get() {
                sink(&error);
            }
        }
    }

    /// How many times an autosave wrote the project file.
    #[cfg(test)]
    pub fn autosave_writes(&self) -> u32 {
        self.autosave_writes.lock().map_or(0, |writes| *writes)
    }

    /// The code of the last failed autosave. Only a Unix-only test reads it (it makes a folder read-only).
    #[cfg(all(test, unix))]
    pub fn last_autosave_failure(&self) -> Option<&'static str> {
        self.last_autosave_failure
            .lock()
            .ok()
            .and_then(|last| *last)
    }

    /// Makes the window title follow `project`: its file name and whether it
    /// has unsaved changes (CSD-024 REQ-8, REQ-9). Called after every change
    /// of the project state, while the project is still locked.
    pub fn sync_title(&self, project: &Project) {
        let title = window_title(
            project.file_name().as_deref(),
            project.status().unsaved_changes,
        );
        #[cfg(test)]
        if let Ok(mut last) = self.last_title.lock() {
            last.clone_from(&title);
        }
        if let Some(sink) = self.title_sink.get() {
            sink(&title);
        }
    }

    /// The title last set on the window.
    #[cfg(test)]
    pub fn last_title(&self) -> String {
        self.last_title.lock().map_or_default(|t| t.clone())
    }

    /// The current calendar month in local time (CSD-001 REQ-5).
    #[must_use]
    pub fn today(&self) -> YearMonth {
        YearMonth::from_date(self.today_date())
    }

    /// The current calendar date in local time (CSD-013 CON-11).
    #[must_use]
    pub fn today_date(&self) -> Date {
        #[cfg(test)]
        if let Some(date) = self.fixed_today.lock().ok().and_then(|date| *date) {
            return date;
        }
        OffsetDateTime::now_utc().to_offset(self.utc_offset).date()
    }

    /// Makes `today` return `date` for the rest of a test.
    #[cfg(test)]
    pub fn fix_today(&self, date: Date) {
        if let Ok(mut fixed) = self.fixed_today.lock() {
            *fixed = Some(date);
        }
    }
}
