//! CSD-040 and CSD-002 REQ-41: pension savings in the project file.

use std::fs;

use tempfile::TempDir;

use super::*;
use crate::domain::income::PensionSavingInput;

fn project_with_a_saving() -> Project {
    let mut project = Project::new();
    let person = project.household().people()[0].id;
    project
        .income_mut()
        .add_pension_saving(&PensionSavingInput {
            person,
            date: "15/03/2026".to_owned(),
            amount: "5000".to_owned(),
            note: "Example".to_owned(),
        })
        .unwrap();
    project
}

fn saved(project: &mut Project, dir: &TempDir) -> (std::path::PathBuf, serde_json::Value) {
    let path = dir.path().join("example-a.varde");
    project.save_as(path.clone()).unwrap();
    let value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    (path, value)
}

fn refused(path: &std::path::Path, value: &serde_json::Value) -> bool {
    fs::write(path, serde_json::to_string(value).unwrap()).unwrap();
    Project::new().open(path).is_err()
}

#[test]
fn test_csd040_ac_13_1_a_saving_survives_save_and_open() {
    let dir = TempDir::new().unwrap();
    let mut project = project_with_a_saving();
    let (path, value) = saved(&mut project, &dir);
    assert_eq!(value["income"]["pension_savings"][0]["date"], "2026-03-15");
    assert_eq!(value["income"]["pension_savings"][0]["amount"], "5000.00");
    let mut fresh = Project::new();
    fresh.open(&path).unwrap();
    assert_eq!(
        fresh.income().pension_savings(),
        project.income().pension_savings()
    );
}

#[test]
fn test_csd040_ac_13_2_and_csd002_ac_41_1_a_version_8_file_opens_without_savings() {
    let dir = TempDir::new().unwrap();
    let mut project = Project::new();
    let (path, mut value) = saved(&mut project, &dir);
    value["format_version"] = serde_json::json!(8);
    value["income"]
        .as_object_mut()
        .unwrap()
        .remove("pension_savings");
    let text = serde_json::to_string_pretty(&value).unwrap();
    fs::write(&path, &text).unwrap();

    let mut opened = Project::new();
    opened.open(&path).unwrap();
    assert_eq!(opened.income().pension_savings().len(), 0);
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "file unchanged");
    assert!(!opened.status().unsaved_changes);
    opened.save().unwrap();
    let again: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(again["format_version"], 10);
}

#[test]
fn test_csd040_a_faulty_saving_in_the_file_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut project = project_with_a_saving();
    let (path, value) = saved(&mut project, &dir);

    let mut zero = value.clone();
    zero["income"]["pension_savings"][0]["amount"] = serde_json::json!("0.00");
    assert!(refused(&path, &zero));

    let mut stranger = value.clone();
    stranger["income"]["pension_savings"][0]["person"] =
        serde_json::json!("00000000-0000-0000-0000-000000000009");
    assert!(refused(&path, &stranger));

    let mut too_old = value.clone();
    too_old["format_version"] = serde_json::json!(8);
    assert!(refused(&path, &too_old));
}
