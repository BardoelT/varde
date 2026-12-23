//! The native menu bar. The project actions live in the File menu
//! (CSD-002 REQ-9), Undo and Redo in the Edit menu (CSD-027 REQ-10) and
//! Settings… in the app menu on macOS (CSD-003 REQ-2) or in the File menu on
//! Windows, which has no app menu (CSD-038 REQ-7); everything else is Tauri's
//! standard menu, which keeps copy and paste working in text fields.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::menu::{
    AboutMetadata, CheckMenuItem, CheckMenuItemBuilder, IsMenuItem, Menu, MenuItem,
    MenuItemBuilder, MenuItemKind, PredefinedMenuItem, Submenu,
};
use tauri::{AppHandle, Manager, Runtime};

use crate::storage::{ProjectStatus, StepLabel};

/// Event the frontend listens for; the payload is one of the item ids below.
pub const MENU_EVENT: &str = "menu-action";

/// The project items in menu order: id, label and shortcut.
pub const ITEMS: [(&str, &str, &str); 4] = [
    ("project-new", "New", "CmdOrCtrl+N"),
    ("project-open", "Open…", "CmdOrCtrl+O"),
    ("project-save", "Save", "CmdOrCtrl+S"),
    ("project-save-as", "Save As…", "CmdOrCtrl+Shift+S"),
];

/// The Settings… item of the app menu: id, label and shortcut (⌘,).
pub const SETTINGS: (&str, &str, &str) = ("open-settings", "Settings…", "CmdOrCtrl+,");

/// The Undo and Redo items of the Edit menu: id, verb and shortcut. They
/// replace the predefined ones (CSD-027 REQ-10, CON-3).
pub const UNDO: (&str, &str, &str) = ("project-undo", "Undo", "CmdOrCtrl+Z");
pub const REDO: (&str, &str, &str) = ("project-redo", "Redo", "CmdOrCtrl+Shift+Z");

/// What the About panel shows (CSD-031 REQ-1). Plain text, English only, like
/// the rest of the native menu.
#[derive(Debug, PartialEq, Eq)]
pub struct AboutInfo {
    pub name: &'static str,
    /// The version of the package as built, the one source of the number (REQ-2).
    pub version: &'static str,
    pub description: &'static str,
    pub copyright: &'static str,
    pub license: &'static str,
    pub website: &'static str,
}

/// The content of the About panel.
pub const ABOUT: AboutInfo = AboutInfo {
    name: "Varde",
    version: env!("CARGO_PKG_VERSION"),
    description: "Personal wealth tracking. Your data stays on this computer.",
    copyright: "© 2026 Thijs Bardoel",
    license: "GPL-3.0-only",
    website: "https://github.com/BardoelT/varde",
};

impl AboutInfo {
    /// The text under the name. macOS shows only the name, version, copyright
    /// and these credits, so the description, licence and website go here.
    #[must_use]
    pub fn credits(&self) -> String {
        format!(
            "{}\n\nLicence: {}\n{}",
            self.description, self.license, self.website
        )
    }

    /// The metadata of the native panel, with the app icon passed explicitly so
    /// it also shows in a development run (REQ-1, AC-1.2).
    #[must_use]
    pub fn metadata(&self, icon: Option<tauri::image::Image<'static>>) -> AboutMetadata<'static> {
        AboutMetadata {
            name: Some(self.name.to_owned()),
            version: Some(self.version.to_owned()),
            copyright: Some(self.copyright.to_owned()),
            comments: Some(self.description.to_owned()),
            license: Some(self.license.to_owned()),
            website: Some(self.website.to_owned()),
            credits: Some(self.credits()),
            icon,
            ..AboutMetadata::default()
        }
    }
}

/// The checkable Discrete Mode item of the View menu: id, label and shortcut
/// (CSD-030 REQ-11).
pub const DISCRETE_MODE: (&str, &str, &str) =
    ("toggle-discrete-mode", "Discrete Mode", "CmdOrCtrl+Shift+D");

/// The Quick Search… item at the top of the View menu: id, label and shortcut
/// (CSD-039 REQ-1).
pub const QUICK_SEARCH: (&str, &str, &str) = ("open-quick-search", "Quick Search…", "CmdOrCtrl+K");

/// The Open Recent submenu of the File menu: id and label (CSD-002 REQ-32).
pub const RECENT: (&str, &str) = ("open-recent", "Open Recent");

/// The Clear Menu item at the bottom of the Open Recent submenu: id and label.
pub const RECENT_CLEAR: (&str, &str) = ("recent-clear", "Clear Menu");

const RECENT_OPEN_PREFIX: &str = "recent-open-";

/// The id of the item for the `index`th recent file. It carries the index and
/// never the path, which stays in Rust (CSD-002 REQ-33, CON-8).
#[must_use]
pub fn recent_item_id(index: usize) -> String {
    format!("{RECENT_OPEN_PREFIX}{index}")
}

/// The index an Open Recent item id stands for.
#[must_use]
pub fn recent_index(id: &str) -> Option<usize> {
    id.strip_prefix(RECENT_OPEN_PREFIX)?.parse().ok()
}

/// The labels of the recent entries: the file name, followed by the name of the
/// parent folder when another entry has the same file name (CSD-002 REQ-32).
/// Never a full path.
#[must_use]
pub fn recent_labels(paths: &[PathBuf]) -> Vec<String> {
    let name_of = |path: &Path| {
        path.file_name().map_or_else(
            || "?".to_owned(),
            |name| name.to_string_lossy().into_owned(),
        )
    };
    paths
        .iter()
        .map(|path| {
            let name = name_of(path);
            let shared = paths.iter().filter(|other| name_of(other) == name).count() > 1;
            let folder = path
                .parent()
                .and_then(Path::file_name)
                .map(|folder| folder.to_string_lossy().into_owned());
            match (shared, folder) {
                (true, Some(folder)) => format!("{name} — {folder}"),
                _ => name,
            }
        })
        .collect()
}

/// Whether `id` is an item whose action the frontend runs.
#[must_use]
pub fn is_forwarded_item(id: &str) -> bool {
    id == SETTINGS.0
        || recent_index(id).is_some()
        || id == DISCRETE_MODE.0
        || id == QUICK_SEARCH.0
        || id == UNDO.0
        || id == REDO.0
        || ITEMS.iter().any(|(item, _, _)| *item == id)
}

/// The text of an Undo or Redo item: the verb, followed by the step it applies
/// to when there is one, such as "Undo Delete Bank Account" (CSD-027 AC-10.1).
#[must_use]
pub fn history_text(verb: &str, step: Option<StepLabel>) -> String {
    step.map_or_else(|| verb.to_owned(), |step| format!("{verb} {step}"))
}

/// The two Edit items, kept so their text and state can follow the history.
pub struct HistoryItems<R: Runtime> {
    undo: MenuItem<R>,
    redo: MenuItem<R>,
}

/// Makes the Edit items show what Undo and Redo would apply, and disables an
/// item when there is no step for it (CSD-027 REQ-10). Without a built menu, as
/// in the IPC tests, there is nothing to update.
pub fn sync<R: Runtime>(app: &AppHandle<R>, status: ProjectStatus) {
    let Some(items) = app.try_state::<HistoryItems<R>>() else {
        return;
    };
    for (item, verb, step) in [
        (&items.undo, UNDO.1, status.undo_label),
        (&items.redo, REDO.1, status.redo_label),
    ] {
        // A menu that cannot be updated must not fail the command behind it.
        let _ = item.set_text(history_text(verb, step));
        let _ = item.set_enabled(step.is_some());
    }
}

/// The Discrete Mode item, kept so its check mark can follow the saved preference.
pub struct DiscreteModeItem<R: Runtime>(CheckMenuItem<R>);

/// Makes the check mark of the Discrete Mode item show `on`. Without a built
/// menu, as in the IPC tests, there is nothing to update.
pub fn sync_discrete_mode<R: Runtime>(app: &AppHandle<R>, on: bool) {
    if let Some(item) = app.try_state::<DiscreteModeItem<R>>() {
        // A menu that cannot be updated must not fail the command behind it.
        let _ = item.0.set_checked(on);
    }
}

/// The Open Recent submenu, kept so its entries can follow the recent list.
pub struct RecentMenu<R: Runtime> {
    submenu: Submenu<R>,
    /// The list the submenu shows now, so an unchanged list is not rebuilt.
    shown: Mutex<Option<Vec<PathBuf>>>,
}

/// Makes the Open Recent submenu show `paths`, newest first, and disables it
/// while the list is empty (CSD-002 REQ-32). Without a built menu, as in the
/// IPC tests, there is nothing to update.
pub fn sync_recent<R: Runtime>(app: &AppHandle<R>, paths: &[PathBuf]) {
    let Some(menu) = app.try_state::<RecentMenu<R>>() else {
        return;
    };
    let Ok(mut shown) = menu.shown.lock() else {
        return;
    };
    if shown.as_deref() == Some(paths) {
        return;
    }
    // A menu that cannot be updated must not fail the command behind it.
    if fill_recent(app, &menu.submenu, paths).is_ok() {
        *shown = Some(paths.to_vec());
    }
}

fn fill_recent<R: Runtime>(
    app: &AppHandle<R>,
    submenu: &Submenu<R>,
    paths: &[PathBuf],
) -> tauri::Result<()> {
    for item in submenu.items()? {
        submenu.remove(&item)?;
    }
    for (index, label) in recent_labels(paths).into_iter().enumerate() {
        let item = MenuItemBuilder::with_id(recent_item_id(index), label).build(app)?;
        submenu.append(&item)?;
    }
    submenu.append(&PredefinedMenuItem::separator(app)?)?;
    let clear = MenuItemBuilder::with_id(RECENT_CLEAR.0, RECENT_CLEAR.1).build(app)?;
    submenu.append(&clear)?;
    submenu.set_enabled(!paths.is_empty())
}

const FILE_MENU: &str = "File";
const VIEW_MENU: &str = "View";
const EDIT_MENU: &str = "Edit";
const HELP_MENU: &str = "Help";

/// Where the menu follows the conventions of the platform (CSD-038 REQ-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    MacOs,
    Windows,
}

impl Platform {
    /// The platform this build runs on. Every platform but macOS gets the
    /// Windows layout; Linux is not supported (CSD-038 NG-6).
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Windows
        }
    }

    /// Whether the platform has an app menu. Where it has, Settings… and About
    /// live there; where it has not, Settings… goes in File above Exit and
    /// About in Help (CSD-038 REQ-7).
    #[must_use]
    pub const fn has_app_menu(self) -> bool {
        matches!(self, Self::MacOs)
    }
}

/// The position of Open… among the project items (the item Open Recent follows).
const OPEN_POSITION: usize = 1;

/// In the default macOS app menu: About, separator, then the rest. Settings…
/// goes right below About and that separator, as in other macOS apps.
const SETTINGS_POSITION: usize = 2;

/// Builds Tauri's default menu with the project items at the top of File and
/// Settings… in the app menu.
///
/// # Errors
/// Returns an error if the menu or one of its items cannot be created, or if
/// the default menu has no File or app menu.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let menu = Menu::default(app)?;
    let mut items = Vec::new();
    for (id, label, accelerator) in ITEMS {
        items.push(
            MenuItemBuilder::with_id(id, label)
                .accelerator(accelerator)
                .build(app)?,
        );
    }
    let separator = PredefinedMenuItem::separator(app)?;

    let file = find_submenu(&menu, |text| text == FILE_MENU)?;
    // Open Recent goes directly below Open… (CSD-002 REQ-32).
    let recent = Submenu::with_id(app, RECENT.0, RECENT.1, false)?;
    let mut entries: Vec<&dyn IsMenuItem<R>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        entries.push(item);
        if index == OPEN_POSITION {
            entries.push(&recent);
        }
    }
    entries.push(&separator);
    file.insert_items(&entries, 0)?;

    app.manage(RecentMenu {
        submenu: recent,
        shown: Mutex::new(None),
    });
    fill_recent_initial(app)?;

    let (id, label, accelerator) = SETTINGS;
    let settings = MenuItemBuilder::with_id(id, label)
        .accelerator(accelerator)
        .build(app)?;
    let after_settings = PredefinedMenuItem::separator(app)?;
    if Platform::current().has_app_menu() {
        // The app menu is the first one, named after the program.
        let app_menu = menu
            .items()?
            .into_iter()
            .find_map(|item| match item {
                MenuItemKind::Submenu(submenu) => Some(submenu),
                _ => None,
            })
            .ok_or(tauri::Error::InvalidWindowHandle)?;
        replace_about(app, &app_menu)?;
        app_menu.insert_items(&[&settings, &after_settings], SETTINGS_POSITION)?;
    } else {
        // Settings… goes directly above the last File item, Exit; About
        // replaces the one in Help.
        let before_exit = file.items()?.len().saturating_sub(1);
        file.insert_items(&[&after_settings, &settings], before_exit)?;
        replace_about(app, &find_submenu(&menu, |text| text == HELP_MENU)?)?;
    }

    replace_undo_and_redo(app, &menu)?;
    add_discrete_mode(app, &menu)?;
    Ok(menu)
}

/// Fills the new submenu with its empty state: Clear Menu only, disabled.
fn fill_recent_initial<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let menu = app.state::<RecentMenu<R>>();
    fill_recent(app, &menu.submenu, &[])
}

/// The first submenu of `menu` whose text satisfies `wanted`.
fn find_submenu<R: Runtime>(
    menu: &Menu<R>,
    wanted: impl Fn(&str) -> bool,
) -> tauri::Result<tauri::menu::Submenu<R>> {
    menu.items()?
        .into_iter()
        .find_map(|item| match item {
            MenuItemKind::Submenu(submenu) if submenu.text().is_ok_and(|t| wanted(&t)) => {
                Some(submenu)
            }
            _ => None,
        })
        .ok_or(tauri::Error::InvalidWindowHandle)
}

/// Puts Quick Search… and the checkable Discrete Mode item at the top of the
/// View menu. Windows has no View menu in Tauri's default menu, so one is added
/// after Edit.
fn add_discrete_mode<R: Runtime>(app: &AppHandle<R>, menu: &Menu<R>) -> tauri::Result<()> {
    let (id, label, accelerator) = DISCRETE_MODE;
    let item = CheckMenuItemBuilder::with_id(id, label)
        .accelerator(accelerator)
        .checked(false)
        .build(app)?;
    let (search_id, search_label, search_accelerator) = QUICK_SEARCH;
    let search = MenuItemBuilder::with_id(search_id, search_label)
        .accelerator(search_accelerator)
        .build(app)?;
    if let Ok(view) = find_submenu(menu, |text| text == VIEW_MENU) {
        let separator = PredefinedMenuItem::separator(app)?;
        view.insert_items(&[&search, &item, &separator], 0)?;
    } else {
        let view = Submenu::with_items(app, VIEW_MENU, true, &[&search, &item])?;
        let after_edit = menu
            .items()?
            .iter()
            .position(|entry| {
                matches!(entry, MenuItemKind::Submenu(sub) if sub.text().is_ok_and(|t| t == EDIT_MENU))
            })
            .map_or(0, |index| index + 1);
        menu.insert(&view, after_edit)?;
    }
    app.manage(DiscreteModeItem(item));
    Ok(())
}

/// Whether the text of a predefined menu item is the default About item. On
/// Windows the text carries a mnemonic marker ("&About"), which macOS lacks.
fn is_about_text(text: &str) -> bool {
    text.replace('&', "").starts_with("About")
}

/// Swaps the predefined About item of the app menu for one with the Varde
/// content (CSD-031). It keeps the first position.
fn replace_about<R: Runtime>(
    app: &AppHandle<R>,
    app_menu: &tauri::menu::Submenu<R>,
) -> tauri::Result<()> {
    for item in app_menu.items()? {
        if let MenuItemKind::Predefined(predefined) = &item {
            if predefined.text().is_ok_and(|text| is_about_text(&text)) {
                app_menu.remove(&item)?;
            }
        }
    }
    // The icon is embedded in the binary from the first icon of tauri.conf.json.
    let icon = app
        .default_window_icon()
        .map(|icon| icon.clone().to_owned());
    let about = PredefinedMenuItem::about(app, Some("About Varde"), Some(ABOUT.metadata(icon)))?;
    app_menu.insert(&about, 0)
}

/// Swaps the predefined Undo and Redo of the Edit menu for the project items.
/// Cut, copy, paste and select all stay (CSD-027 CON-3).
fn replace_undo_and_redo<R: Runtime>(app: &AppHandle<R>, menu: &Menu<R>) -> tauri::Result<()> {
    let edit = find_submenu(menu, |text| text == EDIT_MENU)?;
    for item in edit.items()? {
        let MenuItemKind::Predefined(predefined) = &item else {
            continue;
        };
        if predefined
            .text()
            .is_ok_and(|text| text == UNDO.1 || text == REDO.1)
        {
            edit.remove(&item)?;
        }
    }
    let make = |(id, verb, accelerator): (&str, &str, &str)| {
        MenuItemBuilder::with_id(id, verb)
            .accelerator(accelerator)
            .enabled(false)
            .build(app)
    };
    let undo = make(UNDO)?;
    let redo = make(REDO)?;
    edit.insert_items(&[&undo, &redo], 0)?;
    app.manage(HistoryItems { undo, redo });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Record;

    // Native menus can only be created on the main thread, which unit tests do
    // not run on. The table the menu is built from is tested here; the built
    // menu is part of the manual checklist (CSD-002 section 7).
    #[test]
    fn test_csd002_ac_32_1_the_labels_are_file_names() {
        let paths = [
            PathBuf::from("/folder-1/example-a.varde"),
            PathBuf::from("/folder-2/example-b.varde"),
        ];
        assert_eq!(
            recent_labels(&paths),
            vec!["example-a.varde".to_owned(), "example-b.varde".to_owned()]
        );
        assert_eq!(RECENT, ("open-recent", "Open Recent"));
        assert_eq!(RECENT_CLEAR, ("recent-clear", "Clear Menu"));
        assert_eq!(OPEN_POSITION, 1);
        assert_eq!(ITEMS[OPEN_POSITION].0, "project-open");
    }

    #[test]
    fn test_csd002_ac_32_2_equal_file_names_show_the_folder() {
        let paths = [
            PathBuf::from("/folder-1/example.varde"),
            PathBuf::from("/folder-2/example.varde"),
            PathBuf::from("/folder-3/other.varde"),
        ];
        assert_eq!(
            recent_labels(&paths),
            vec![
                "example.varde — folder-1".to_owned(),
                "example.varde — folder-2".to_owned(),
                "other.varde".to_owned(),
            ]
        );
    }

    #[test]
    fn test_csd002_ac_33_5_the_item_id_carries_an_index_only() {
        assert_eq!(recent_item_id(2), "recent-open-2");
        assert_eq!(recent_index("recent-open-2"), Some(2));
        assert_eq!(recent_index("recent-open-"), None);
        assert_eq!(recent_index("recent-open--1"), None);
        assert_eq!(recent_index("recent-clear"), None);
        assert_eq!(recent_index("project-open"), None);
        assert!(is_forwarded_item("recent-open-0"));
        // Clear Menu is handled in Rust and never reaches the frontend.
        assert!(!is_forwarded_item(RECENT_CLEAR.0));
    }

    #[test]
    fn test_csd030_ac_11_1_the_item_has_the_shortcut() {
        assert_eq!(
            DISCRETE_MODE,
            ("toggle-discrete-mode", "Discrete Mode", "CmdOrCtrl+Shift+D")
        );
    }

    #[test]
    fn test_csd039_ac_1_2_the_item_has_the_shortcut() {
        assert_eq!(
            QUICK_SEARCH,
            ("open-quick-search", "Quick Search…", "CmdOrCtrl+K")
        );
        assert!(is_forwarded_item(QUICK_SEARCH.0));
    }

    #[test]
    fn test_csd031_ac_1_1_the_panel_shows_the_app_information() {
        assert_eq!(ABOUT.name, "Varde");
        assert_eq!(
            ABOUT.description,
            "Personal wealth tracking. Your data stays on this computer."
        );
        assert_eq!(ABOUT.copyright, "© 2026 Thijs Bardoel");
        assert_eq!(ABOUT.license, "GPL-3.0-only");
        assert_eq!(ABOUT.website, "https://github.com/BardoelT/varde");
        let metadata = ABOUT.metadata(None);
        assert_eq!(metadata.name.as_deref(), Some("Varde"));
        assert_eq!(metadata.copyright.as_deref(), Some("© 2026 Thijs Bardoel"));
        // macOS shows the credits, so they carry the description, licence and website.
        let credits = metadata.credits.unwrap();
        for text in [ABOUT.description, ABOUT.license, ABOUT.website] {
            assert!(credits.contains(text), "{credits}");
        }
    }

    #[test]
    fn test_csd031_ac_1_3_the_panel_text_is_english() {
        // Constants, not translated texts (CSD-022 NG-6): the language setting never reaches them.
        assert!(ABOUT.credits().starts_with("Personal wealth tracking."));
    }

    #[test]
    fn test_csd031_ac_2_1_the_version_is_the_package_version() {
        assert_eq!(ABOUT.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(ABOUT.metadata(None).version.as_deref(), Some(ABOUT.version));
    }

    #[test]
    fn test_csd031_ac_2_2_package_and_bundle_versions_agree() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let bundle = config["version"].as_str().unwrap();
        assert_eq!(
            bundle,
            env!("CARGO_PKG_VERSION"),
            "tauri.conf.json says {bundle}, Cargo.toml says {}",
            env!("CARGO_PKG_VERSION")
        );
    }

    #[test]
    fn test_csd031_ac_1_2_the_first_configured_icon_is_a_large_png() {
        // The About panel gets the default window icon, which Tauri takes from the
        // first .png in tauri.conf.json: it must be the sharp one.
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let first = config["bundle"]["icon"][0].as_str().unwrap();
        assert_eq!(first, "icons/128x128@2x.png");
    }

    #[test]
    fn test_csd002_ac_9_1_menu_table_matches_the_spec() {
        let spec = [
            ("project-new", "New", "CmdOrCtrl+N"),
            ("project-open", "Open…", "CmdOrCtrl+O"),
            ("project-save", "Save", "CmdOrCtrl+S"),
            ("project-save-as", "Save As…", "CmdOrCtrl+Shift+S"),
        ];
        assert_eq!(ITEMS, spec);
    }

    #[test]
    fn test_csd003_ac_2_1_settings_item_is_in_the_app_menu_with_the_shortcut() {
        assert_eq!(SETTINGS, ("open-settings", "Settings…", "CmdOrCtrl+,"));
        // Right below About and its separator.
        assert_eq!(SETTINGS_POSITION, 2);
    }

    #[test]
    fn test_csd027_ac_10_1_edit_items_have_the_shortcuts_and_the_step_in_the_text() {
        assert_eq!(UNDO, ("project-undo", "Undo", "CmdOrCtrl+Z"));
        assert_eq!(REDO, ("project-redo", "Redo", "CmdOrCtrl+Shift+Z"));
        let step = StepLabel::delete(Record::BankAccount);
        assert_eq!(history_text("Undo", Some(step)), "Undo Delete Bank Account");
        assert_eq!(history_text("Redo", None), "Redo");
    }

    #[test]
    fn test_csd027_ac_10_2_the_text_follows_the_step() {
        let add = StepLabel::add(Record::Expense);
        assert_eq!(history_text("Undo", Some(add)), "Undo Add Expense");
        assert_eq!(history_text("Redo", Some(add)), "Redo Add Expense");
    }

    #[test]
    fn test_csd038_ac_7_5_the_default_about_item_is_found_with_or_without_a_mnemonic() {
        // Windows names it "&About", macOS "About <app>": both are replaced, so Help keeps one About.
        assert!(is_about_text("&About"));
        assert!(is_about_text("About"));
        assert!(is_about_text("About varde"));
        assert!(!is_about_text("&Copy"));
    }

    #[test]
    fn test_csd038_ac_7_1_windows_has_no_app_menu() {
        // So Settings… goes in File above Exit and About in Help (REQ-7).
        assert!(!Platform::Windows.has_app_menu());
        assert_eq!(SETTINGS.2, "CmdOrCtrl+,");
    }

    #[test]
    fn test_csd038_ac_7_3_macos_keeps_its_app_menu() {
        assert!(Platform::MacOs.has_app_menu());
        assert_eq!(SETTINGS_POSITION, 2);
    }

    #[test]
    fn test_csd038_ac_7_4_the_current_platform_is_one_of_the_two() {
        let expected = if cfg!(target_os = "macos") {
            Platform::MacOs
        } else {
            Platform::Windows
        };
        assert_eq!(Platform::current(), expected);
    }

    #[test]
    fn test_csd038_ac_8_1_every_shortcut_uses_cmd_or_ctrl() {
        // CmdOrCtrl is Ctrl on Windows: New, Open, Save, Save As, Settings, Undo, Redo, Discrete Mode.
        let accelerators = ITEMS.iter().map(|(_, _, accelerator)| *accelerator).chain([
            SETTINGS.2,
            UNDO.2,
            REDO.2,
            DISCRETE_MODE.2,
            QUICK_SEARCH.2,
        ]);
        for accelerator in accelerators {
            assert!(accelerator.starts_with("CmdOrCtrl+"), "{accelerator}");
        }
    }

    #[test]
    fn only_known_items_are_forwarded_to_the_frontend() {
        for (id, _, _) in ITEMS {
            assert!(is_forwarded_item(id));
        }
        assert!(is_forwarded_item("project-undo"));
        assert!(is_forwarded_item("project-redo"));
        assert!(is_forwarded_item("open-settings"));
        assert!(is_forwarded_item("toggle-discrete-mode"));
        assert!(!is_forwarded_item("quit"));
        assert!(!is_forwarded_item(""));
    }
}
