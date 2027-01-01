//! The notes of houses, debts, accounts and jobs (CSD-045, CSD-002 REQ-42). Figures are made up.

use std::fs;

use tempfile::TempDir;

use super::Project;
use crate::domain::bank_accounts::BankAccountInput;
use crate::domain::debts::DebtInput;
use crate::domain::houses::HouseInput;
use crate::domain::{InvestmentAccountInput, JobInput};

fn bank(note: Option<&str>) -> BankAccountInput {
    BankAccountInput {
        name: "Example Bank".to_owned(),
        period: None,
        note: note.map(str::to_owned),
    }
}

/// A project with one of each of the five records, every one with a note.
fn project_with_notes() -> Project {
    let mut project = Project::new();
    project
        .bank_accounts_mut()
        .create_account(&bank(Some("Example bank note")))
        .unwrap();
    project
        .investments_mut()
        .create_account(&InvestmentAccountInput {
            name: "Example Brokerage".to_owned(),
            period: None,
            note: Some("Example investment note".to_owned()),
        })
        .unwrap();
    project
        .debts_mut()
        .create_debt(&DebtInput {
            name: "Example Loan".to_owned(),
            period: None,
            opening_date: "01/01/2025".to_owned(),
            opening_amount: "1000.00".to_owned(),
            note: Some("Example debt note".to_owned()),
        })
        .unwrap();
    let (houses, _) = project.houses_and_debts_mut();
    houses
        .create_house(&HouseInput {
            name: "Example House".to_owned(),
            period: None,
            purchase_date: Some("01/01/2025".to_owned()),
            purchase_amount: Some("100000.00".to_owned()),
            sell_date: None,
            sell_amount: None,
            note: Some("Example house note".to_owned()),
        })
        .unwrap();
    project
        .income_mut()
        .create_job(&JobInput {
            employer: "Example Employer".to_owned(),
            title: None,
            start_date: Some("01/01/2025".to_owned()),
            end_date: None,
            period: None,
            note: Some("Example job note\nsecond line".to_owned()),
        })
        .unwrap();
    project
}

fn notes(project: &Project) -> Vec<String> {
    let data = project.data();
    [
        data.bank_accounts.accounts()[0].note.as_str(),
        data.investments.accounts()[0].note.as_str(),
        data.debts.debts()[0].note.as_str(),
        data.houses.houses()[0].note.as_str(),
        data.income.jobs()[0].note.as_str(),
    ]
    .map(str::to_owned)
    .to_vec()
}

#[test]
fn test_csd045_ac_1_1_the_notes_of_all_five_records_are_saved_and_opened() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("example.varde");
    let mut project = project_with_notes();
    project.save_as(path.clone()).unwrap();
    let mut reopened = Project::new();
    reopened.open(&path).unwrap();
    assert_eq!(notes(&reopened), notes(&project));
    assert_eq!(notes(&reopened)[4], "Example job note\nsecond line");
}

#[test]
fn test_csd045_ac_1_2_an_edit_without_a_note_keeps_it_and_an_empty_one_clears_it() {
    let mut project = project_with_notes();
    let id = project.data().bank_accounts.accounts()[0].id;
    project
        .bank_accounts_mut()
        .update_account(id, &bank(None))
        .unwrap();
    assert_eq!(notes(&project)[0], "Example bank note");
    project
        .bank_accounts_mut()
        .update_account(id, &bank(Some("")))
        .unwrap();
    assert_eq!(notes(&project)[0], "");
}

#[test]
fn test_csd045_ac_2_1_a_note_of_more_than_2000_characters_is_rejected() {
    let mut project = project_with_notes();
    let id = project.data().bank_accounts.accounts()[0].id;
    let longest = "é".repeat(2000);
    project
        .bank_accounts_mut()
        .update_account(id, &bank(Some(&longest)))
        .unwrap();
    let error = project
        .bank_accounts_mut()
        .update_account(id, &bank(Some(&"é".repeat(2001))))
        .unwrap_err();
    assert_eq!(error.code(), "RECORD_NOTE_TOO_LONG");
    assert_eq!(notes(&project)[0], longest);
}

#[test]
fn test_csd002_ac_42_3_an_older_file_with_a_record_note_is_invalid() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("example.varde");
    project_with_notes().save_as(path.clone()).unwrap();
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("\"format_version\": 10", "\"format_version\": 9");
    fs::write(&path, text).unwrap();
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_INVALID_FILE");
}
