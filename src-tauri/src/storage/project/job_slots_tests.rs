//! Tests of CSD-002 REQ-38: a version 6 file is upgraded on opening, every job
//! getting a colour slot in start order. Synthetic data only.

use std::fs;

use tempfile::TempDir;

use super::*;
use crate::domain::JobInput;

fn job(employer: &str, start: &str) -> JobInput {
    JobInput {
        note: None,
        employer: employer.to_owned(),
        title: None,
        start_date: Some(start.to_owned()),
        end_date: None,
        period: None,
    }
}

/// A project file of `version` with two jobs, "Example Agency" (started
/// 01/01/2025) and "Example Employer" (started 01/03/2024), with or without
/// the colour slots, written to `old.varde`.
fn old_file(dir: &TempDir, version: u64, with_slots: bool) -> std::path::PathBuf {
    let mut project = Project::new();
    project
        .income_mut()
        .create_job(&job("Example Agency", "01/01/2025"))
        .unwrap();
    project
        .income_mut()
        .create_job(&job("Example Employer", "01/03/2024"))
        .unwrap();
    let path = dir.path().join("old.varde");
    project.save_as(path.clone()).unwrap();
    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["format_version"] = serde_json::json!(version);
    super::without_household(&mut value);
    if version < 5 {
        value.as_object_mut().unwrap().remove("budgets");
    }
    for account in value["transaction_accounts"].as_array_mut().unwrap() {
        account.as_object_mut().unwrap().remove("bank");
    }
    if !with_slots {
        for job in value["income"]["jobs"].as_array_mut().unwrap() {
            job.as_object_mut().unwrap().remove("colour_slot");
        }
    }
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    path
}

fn slots(project: &Project) -> Vec<(String, u8)> {
    let mut jobs: Vec<(String, u8)> = project
        .income()
        .jobs()
        .iter()
        .map(|job| (job.employer.clone(), job.colour_slot.get()))
        .collect();
    jobs.sort();
    jobs
}

#[test]
fn test_csd002_ac_38_1_a_version_6_file_opens_with_slots_in_start_order() {
    let dir = TempDir::new().unwrap();
    let path = old_file(&dir, 6, false);
    let original = fs::read_to_string(&path).unwrap();
    let mut project = Project::new();
    project.open(&path).unwrap();
    assert_eq!(
        slots(&project),
        [
            ("Example Agency".to_owned(), 1),
            ("Example Employer".to_owned(), 0)
        ]
    );
    assert!(!project.status().unsaved_changes);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn test_csd002_ac_38_2_the_first_save_writes_version_7_and_keeps_the_original() {
    let dir = TempDir::new().unwrap();
    let path = old_file(&dir, 6, false);
    let original = fs::read_to_string(&path).unwrap();
    let mut project = Project::new();
    project.open(&path).unwrap();
    project.save().unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join("old.varde.bak")).unwrap(),
        original
    );
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved["format_version"], 10);
    for job in saved["income"]["jobs"].as_array().unwrap() {
        assert!(job["colour_slot"].is_u64());
    }
}

#[test]
fn test_csd002_ac_38_3_a_version_6_file_with_a_colour_slot_is_invalid() {
    let dir = TempDir::new().unwrap();
    let path = old_file(&dir, 6, true);
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_INVALID_FILE");
}

#[test]
fn test_csd002_ac_38_4_a_version_5_file_passes_through_both_upgrades() {
    let dir = TempDir::new().unwrap();
    let path = old_file(&dir, 5, false);
    let mut project = Project::new();
    project.open(&path).unwrap();
    assert_eq!(slots(&project)[1], ("Example Employer".to_owned(), 0));
}

#[test]
fn test_csd002_ac_38_5_a_version_7_file_without_a_colour_slot_is_invalid() {
    let dir = TempDir::new().unwrap();
    let path = old_file(&dir, 7, false);
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_INVALID_FILE");
}

#[test]
fn test_csd002_ac_38_6_the_ninth_job_in_start_order_gets_slot_0() {
    let dir = TempDir::new().unwrap();
    let mut project = Project::new();
    for n in 0..9 {
        project
            .income_mut()
            .create_job(&job(&format!("Job {n}"), &format!("01/01/20{:02}", 10 + n)))
            .unwrap();
    }
    let path = dir.path().join("old.varde");
    project.save_as(path.clone()).unwrap();
    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["format_version"] = serde_json::json!(6);
    super::without_household(&mut value);
    for account in value["transaction_accounts"].as_array_mut().unwrap() {
        account.as_object_mut().unwrap().remove("bank");
    }
    for job in value["income"]["jobs"].as_array_mut().unwrap() {
        job.as_object_mut().unwrap().remove("colour_slot");
    }
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    let mut opened = Project::new();
    opened.open(&path).unwrap();
    let ninth = slots(&opened)
        .into_iter()
        .find(|(name, _)| name == "Job 8")
        .unwrap();
    assert_eq!(ninth.1, 0);
}
