//! The box 3 choices in the project file (CSD-002 REQ-42). Figures are made up.

use std::fs;

use tempfile::TempDir;

use super::Project;
use crate::domain::bank_accounts::BankAccountInput;

fn saved_with_choices(dir: &TempDir) -> std::path::PathBuf {
    let mut project = Project::new();
    let id = project
        .bank_accounts_mut()
        .create_account(&BankAccountInput {
            note: None,
            name: "Example Bank".to_owned(),
            period: None,
        })
        .unwrap()
        .id;
    project
        .bank_accounts_mut()
        .set_exclude_box3(id, true)
        .unwrap();
    project.settings_mut().box3 = true;
    let path = dir.path().join("example.varde");
    project.save_as(path.clone()).unwrap();
    path
}

#[test]
fn test_csd002_ac_42_1_a_version_9_file_opens_with_box_3_off_and_choices_survive() {
    let dir = TempDir::new().unwrap();
    let path = saved_with_choices(&dir);
    let mut reopened = Project::new();
    reopened.open(&path).unwrap();
    assert!(reopened.data().settings.box3);
    assert!(reopened.data().bank_accounts.accounts()[0].exclude_box3);

    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["format_version"] = 9.into();
    value["settings"].as_object_mut().unwrap().remove("box3");
    value["bank_accounts"]["accounts"][0]
        .as_object_mut()
        .unwrap()
        .remove("exclude_box3");
    let old = dir.path().join("old.varde");
    fs::write(&old, value.to_string()).unwrap();
    let mut project = Project::new();
    project.open(&old).unwrap();
    assert!(!project.data().settings.box3);
}

#[test]
fn test_csd002_ac_42_2_an_older_file_with_a_box_3_field_is_invalid() {
    let dir = TempDir::new().unwrap();
    let path = saved_with_choices(&dir);
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("\"format_version\": 10", "\"format_version\": 9");
    fs::write(&path, text).unwrap();
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_INVALID_FILE");
}
