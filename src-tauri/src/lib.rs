#![forbid(unsafe_code)]

mod commands;
mod domain;
mod error;
mod menu;
mod storage;
mod system_open;

use tauri::{Emitter, Manager, RunEvent, Runtime, WindowEvent};
use time::UtcOffset;

use commands::{
    bank_accounts, box3, dashboard, debts, expenses, household, houses, income, investments,
    net_worth, preferences, project, ratios, search, settings, transactions, updates, AppState,
};

/// The label of the one window.
const MAIN_WINDOW: &str = "main";

/// Event the frontend listens for to ask "quit with unsaved changes?".
const CLOSE_REQUESTED_EVENT: &str = "close-requested";

/// The event that tells the frontend an autosave failed (CSD-002 REQ-26).
const AUTOSAVE_FAILED_EVENT: &str = "autosave-failed";

/// The event that tells the frontend the system handed the running app a file:
/// it asks the confirmation of CSD-002 REQ-7 and calls `open_pending_file`.
/// It carries no payload, so the path stays in Rust (CSD-002 REQ-35, CON-8).
const OPEN_FILE_REQUESTED_EVENT: &str = "open-file-requested";

/// Takes the files the system handed to the app (CSD-002 REQ-35, REQ-36): an
/// invalid one is ignored. Before the frontend has started it is the file of
/// the start and replaces whatever was reopened; later it waits for the
/// frontend's confirmation.
fn handle_system_paths<R: Runtime>(app: &tauri::AppHandle<R>, paths: Vec<std::path::PathBuf>) {
    let Some(path) = system_open::first_valid(paths) else {
        return;
    };
    let state = app.state::<AppState>();
    if state.is_started() {
        state.set_pending_file(path);
        if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
        let _ = app.emit(OPEN_FILE_REQUESTED_EVENT, ());
    } else if let Ok(mut project) = state.project() {
        project.start_with(&path);
        state.sync_title(&project);
        menu::sync_recent(app, &project.recent_paths());
    }
}

fn has_unsaved_changes(state: &AppState) -> bool {
    // If the lock is poisoned, err on the side of asking.
    state
        .project()
        .map_or(true, |project| project.status().unsaved_changes)
}

/// Registers state, commands and the close confirmation on a builder. Shared by
/// the real app and by the IPC tests, which run it on the mock runtime.
#[cfg(test)]
fn configure<R: Runtime>(builder: tauri::Builder<R>, utc_offset: UtcOffset) -> tauri::Builder<R> {
    configure_with(builder, utc_offset, |_| Ok(()))
}

/// [`configure`] plus `startup`, which runs once the app exists and the window
/// title follows the project (CSD-024 section 5).
#[allow(
    clippy::too_many_lines,
    reason = "one flat list of the registered commands, one line per command"
)]
fn configure_with<R: Runtime>(
    builder: tauri::Builder<R>,
    utc_offset: UtcOffset,
    startup: impl FnOnce(&mut tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> + Send + 'static,
) -> tauri::Builder<R> {
    builder
        .manage(AppState::new(utc_offset))
        .setup(move |app| {
            let handle = app.handle().clone();
            app.state::<AppState>().set_title_sink(move |title| {
                if let Some(window) = handle.get_webview_window(MAIN_WINDOW) {
                    let _ = window.set_title(title);
                }
            });
            let handle = app.handle().clone();
            app.state::<AppState>().set_failure_sink(move |error| {
                let _ = handle.emit(AUTOSAVE_FAILED_EVENT, error);
            });
            startup(app)?;
            let state = app.state::<AppState>();
            if let Ok(project) = state.project() {
                state.sync_title(&project);
            }
            Ok(())
        })
        .on_menu_event(|app, event| {
            // CSD-002 REQ-9: the frontend runs the action behind the item.
            let id = event.id().as_ref();
            if menu::is_forwarded_item(id) {
                let _ = app.emit(menu::MENU_EVENT, id);
            } else if id == menu::RECENT_CLEAR.0 {
                // CSD-002 REQ-32: handled here; the open project is untouched.
                if let Ok(project) = app.state::<AppState>().project() {
                    project.clear_recent();
                    menu::sync_recent(app, &project.recent_paths());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            income::list_jobs,
            income::create_job,
            income::update_job,
            income::delete_job,
            income::list_entries,
            income::add_paycheck,
            income::add_statement,
            income::update_paycheck,
            income::update_statement,
            income::delete_paycheck,
            income::delete_statement,
            income::copy_previous_entry,
            income::yearly_totals,
            income::list_pension_savings,
            income::add_pension_saving,
            income::update_pension_saving,
            income::delete_pension_saving,
            income::pension_what_if,
            household::get_household,
            household::add_person,
            household::update_person,
            household::delete_person,
            household::get_owners,
            income::get_income_insights,
            investments::list_investment_accounts,
            investments::create_investment_account,
            investments::update_investment_account,
            investments::delete_investment_account,
            investments::list_investment_statements,
            investments::add_investment_statement,
            investments::update_investment_statement,
            investments::delete_investment_statement,
            investments::copy_previous_investment_statement,
            investments::calculate_investment_statement,
            investments::yearly_investment_totals,
            investments::get_investment_insights,
            bank_accounts::list_bank_accounts,
            bank_accounts::create_bank_account,
            bank_accounts::update_bank_account,
            bank_accounts::delete_bank_account,
            bank_accounts::list_bank_entries,
            bank_accounts::add_bank_entry,
            bank_accounts::update_bank_entry,
            bank_accounts::delete_bank_entry,
            bank_accounts::copy_previous_bank_entry,
            bank_accounts::yearly_bank_totals,
            bank_accounts::get_bank_insights,
            debts::list_debts,
            debts::debt_open_balance,
            debts::create_debt,
            debts::update_debt,
            debts::delete_debt,
            debts::list_debt_statements,
            debts::add_debt_statement,
            debts::update_debt_statement,
            debts::delete_debt_statement,
            debts::copy_previous_debt_statement,
            debts::yearly_debt_totals,
            debts::get_debt_insights,
            houses::list_houses,
            houses::list_open_debts,
            houses::create_house,
            houses::update_house,
            houses::delete_house,
            houses::list_house_valuations,
            houses::add_house_valuation,
            houses::update_house_valuation,
            houses::delete_house_valuation,
            houses::copy_previous_house_valuation,
            houses::yearly_house_values,
            houses::get_house_insights,
            expenses::list_expenses,
            expenses::add_expense,
            expenses::update_expense,
            expenses::delete_expense,
            expenses::copy_previous_expense,
            expenses::yearly_expense_totals,
            expenses::get_expense_insights,
            transactions::import_transactions,
            transactions::list_transactions,
            transactions::list_category_transactions,
            transactions::list_rule_transactions,
            transactions::yearly_transaction_totals,
            transactions::get_transaction_insights,
            transactions::transaction_spending_periods,
            transactions::transaction_spending_shares,
            transactions::get_budgets,
            transactions::get_budget_year,
            transactions::set_budget,
            transactions::get_budget_suggestions,
            transactions::apply_budget_suggestions,
            transactions::remove_budget,
            transactions::set_transaction_category,
            transactions::add_transaction,
            transactions::edit_transaction,
            transactions::unset_transaction_manual,
            transactions::delete_transaction,
            transactions::list_transaction_ids,
            transactions::set_transactions_category,
            transactions::delete_transactions,
            transactions::list_transaction_categories,
            transactions::add_transaction_category,
            transactions::rename_transaction_category,
            transactions::delete_transaction_category,
            transactions::list_transaction_rules,
            transactions::get_categorisation_summary,
            transactions::list_transaction_accounts,
            transactions::add_transaction_account,
            transactions::edit_transaction_account,
            transactions::delete_transaction_account,
            transactions::delete_account_transactions,
            transactions::get_transactions_overview,
            transactions::add_transaction_rule,
            transactions::edit_transaction_rule,
            transactions::move_transaction_rule,
            transactions::delete_transaction_rule,
            transactions::reapply_transaction_rules,
            transactions::suggest_transaction_rules,
            transactions::count_transaction_rule_matches,
            transactions::add_transaction_rules,
            net_worth::get_net_worth_insights,
            box3::get_box3,
            box3::get_box3_marks,
            box3::set_box3_settings,
            ratios::get_ratios,
            search::search,
            dashboard::get_dashboard,
            settings::get_settings,
            settings::set_currency,
            preferences::get_preferences,
            preferences::set_theme,
            preferences::set_language,
            preferences::set_number_format,
            preferences::set_discrete_mode,
            preferences::set_autosave,
            project::project_status,
            project::undo,
            project::redo,
            project::take_startup_notice,
            project::new_project,
            project::open_project,
            project::open_recent_project,
            project::open_pending_file,
            project::save_project,
            project::save_project_as,
            project::quit_app,
            updates::app_version,
            updates::check_for_update,
            updates::install_update,
        ])
        .on_window_event(|window, event| {
            // CSD-002 REQ-4: closing with unsaved changes needs a confirmation.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if has_unsaved_changes(&window.state::<AppState>()) {
                    api.prevent_close();
                    let _ = window.emit(CLOSE_REQUESTED_EVENT, ());
                }
            }
        })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Must happen before any thread starts: the local offset cannot be read
    // safely afterwards.
    let utc_offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);

    let builder = tauri::Builder::default();
    // CSD-002 REQ-35: on Windows a double-click starts a second process. It hands
    // its command line to the running app and exits, so there is one window. The
    // plugin has to be the first one registered.
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
        if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
        let paths = args.into_iter().map(std::path::PathBuf::from).collect();
        handle_system_paths(app, paths);
    }));

    let built = configure_with(
        builder
            .plugin(tauri_plugin_dialog::init())
            // CSD-023: used from Rust only; no updater permission is granted to the webview.
            .plugin(tauri_plugin_updater::Builder::new().build()),
        utc_offset,
        |app| {
            // CSD-002 REQ-8: reopen the last used project. Without a config
            // folder the app simply starts empty.
            let config_dir = app.path().app_config_dir().ok();
            if let Some(dir) = &config_dir {
                if let Ok(mut project) = app.state::<AppState>().project() {
                    // CSD-002 REQ-36: a file in the command line (Windows) is the file of the start.
                    let handed = system_open::from_args(std::env::args().skip(1));
                    project.restore_with(storage::RecentProjects::in_dir(dir), handed);
                    menu::sync_recent(app.handle(), &project.recent_paths());
                }
            }

            // CSD-008: the saved theme also goes to the native window, so
            // it is right before the first page is shown (REQ-6, REQ-7).
            let saved = config_dir.as_deref().map_or_else(
                storage::Preferences::unavailable,
                storage::Preferences::in_dir,
            );
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_theme(preferences::window_theme(saved.load_theme()));
            }
            app.state::<AppState>().set_autosave(saved.load_autosave());
            app.manage(saved);
            Ok(())
        },
    )
    // Native menus need the main thread, so the IPC tests skip this.
    .menu(menu::build)
    .build(tauri::generate_context!());

    let Ok(app) = built else {
        eprintln!("error while building the application");
        return;
    };

    app.run(|handle, event| {
        // macOS: a double-clicked file arrives as an open-file event, at start
        // or while the app runs (CSD-002 REQ-35, REQ-36).
        #[cfg(target_os = "macos")]
        if let RunEvent::Opened { urls } = &event {
            handle_system_paths(handle, system_open::from_urls(urls));
        }

        // Quit requests that do not come from closing a window (such as the
        // macOS Quit menu item) get the same confirmation. An explicit exit
        // code means the frontend already confirmed.
        if let RunEvent::ExitRequested {
            api, code: None, ..
        } = event
        {
            if has_unsaved_changes(&handle.state::<AppState>()) {
                api.prevent_exit();
                let _ = handle.emit(CLOSE_REQUESTED_EVENT, ());
            }
        }
    });
}

#[cfg(test)]
mod example_project_tests;
#[cfg(test)]
mod golden_tests;
#[cfg(test)]
mod ipc_ac_tests_a;
#[cfg(test)]
mod ipc_ac_tests_b;
#[cfg(test)]
mod ipc_ac_tests_c1;
#[cfg(test)]
mod ipc_ac_tests_c2;
#[cfg(test)]
mod ipc_ac_tests_d;
#[cfg(test)]
mod ipc_autosave_tests;
#[cfg(test)]
mod ipc_budgets_tests;
#[cfg(test)]
mod ipc_discrete_mode_tests;
#[cfg(test)]
mod ipc_filter_tests;
#[cfg(test)]
mod ipc_history_tests;
#[cfg(test)]
mod ipc_number_format_tests;
#[cfg(test)]
mod ipc_recent_tests;
#[cfg(test)]
mod ipc_tests;
#[cfg(test)]
mod ipc_transactions_tests;
#[cfg(test)]
mod ipc_window_title_tests;
#[cfg(test)]
mod privacy_tests;
