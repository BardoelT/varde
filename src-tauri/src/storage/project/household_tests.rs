//! CSD-041: people, owner shares, the person view and the project file.

use std::fs;

use rust_decimal::Decimal;
use tempfile::TempDir;

use super::*;
use crate::domain::bank_accounts::{bank_note, parse_period, BankAccountInput};
use crate::domain::household::{person_view, ItemKey, ItemKind, Owner, Role};
use crate::domain::income::JobInput;
use crate::domain::{BankAccountId, BankBalance, DomainError};

fn account(project: &mut Project, name: &str) -> BankAccountId {
    project
        .bank_accounts_mut()
        .create_account(&BankAccountInput {
            note: None,
            name: name.to_owned(),
            period: Some("Monthly".to_owned()),
        })
        .unwrap()
        .id
}

fn balance(project: &mut Project, id: BankAccountId, amount: &str) {
    project
        .bank_accounts_mut()
        .add_entry(
            id,
            parse_period("2026-04").unwrap(),
            BankBalance::parse(amount).unwrap(),
            bank_note("").unwrap(),
        )
        .unwrap();
}

type Fault = Box<dyn Fn(&mut serde_json::Value)>;

fn share(person: crate::domain::household::PersonId, text: &str) -> Owner {
    Owner {
        person,
        share: text.parse::<Decimal>().unwrap(),
    }
}

fn saved(project: &mut Project, dir: &TempDir) -> (std::path::PathBuf, serde_json::Value) {
    let path = dir.path().join("example-a.varde");
    project.save_as(path.clone()).unwrap();
    let value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    (path, value)
}

#[test]
fn test_csd041_ac_1_1_a_new_project_has_one_adult_named_me() {
    let project = Project::new();
    let people = project.household().people();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Me");
    assert_eq!(people[0].role, Role::Adult);
}

#[test]
fn test_csd041_ac_1_2_an_eleventh_person_is_refused() {
    let mut project = Project::new();
    for number in 2..=10 {
        project
            .household_mut()
            .add_person(&format!("Person {number}"), "adult")
            .unwrap();
    }
    assert_eq!(
        project
            .household_mut()
            .add_person("Person 11", "child")
            .unwrap_err(),
        DomainError::PersonLimit
    );
    assert_eq!(project.household().people().len(), 10);
}

#[test]
fn test_csd041_ac_2_1_names_that_are_refused() {
    let mut project = Project::new();
    project.household_mut().add_person("Alex", "adult").unwrap();
    let long = "x".repeat(61);
    for (name, error) in [
        ("  ", DomainError::PersonNameRequired),
        ("alex", DomainError::PersonNameDuplicate),
        (long.as_str(), DomainError::PersonNameTooLong),
    ] {
        assert_eq!(
            project
                .household_mut()
                .add_person(name, "adult")
                .unwrap_err(),
            error,
            "{name:?}"
        );
    }
}

#[test]
fn test_csd041_ac_5_1_a_person_with_a_share_cannot_be_deleted() {
    let mut project = Project::new();
    let sam = project.household_mut().add_person("Sam", "adult").unwrap();
    let me = project.household().people()[0].id;
    let id = account(&mut project, "Example Joint Account");
    let key = ItemKey::new(ItemKind::BankAccount, id);
    project
        .household_mut()
        .set_owners(key, &[share(me, "50.00"), share(sam.id, "50.00")])
        .unwrap();
    let index = project.data().item_index();
    let error = project
        .household_mut()
        .delete_person(sam.id, &index)
        .unwrap_err();
    assert_eq!(error, DomainError::PersonHasItems);
    let owned = project.household().items_of(sam.id, &index);
    assert_eq!(owned.len(), 1);
    assert_eq!(owned[0].name, "Example Joint Account");
}

#[test]
fn test_csd041_ac_5_2_the_last_adult_cannot_be_deleted() {
    let mut project = Project::new();
    project.household_mut().add_person("Kim", "child").unwrap();
    let me = project.household().people()[0].id;
    let index = project.data().item_index();
    assert_eq!(
        project
            .household_mut()
            .delete_person(me, &index)
            .unwrap_err(),
        DomainError::LastAdult
    );
}

#[test]
fn test_csd041_ac_5_3_a_person_without_items_can_be_deleted() {
    let mut project = Project::new();
    let sam = project.household_mut().add_person("Sam", "adult").unwrap();
    let index = project.data().item_index();
    project
        .household_mut()
        .delete_person(sam.id, &index)
        .unwrap();
    assert_eq!(project.household().people().len(), 1);
}

#[test]
fn test_csd041_ac_7_1_shares_must_add_up_to_100() {
    let mut project = Project::new();
    let sam = project.household_mut().add_person("Sam", "adult").unwrap();
    let me = project.household().people()[0].id;
    let household = project.household();
    assert_eq!(
        household
            .checked_owners(
                ItemKind::BankAccount,
                &[share(me, "60.00"), share(sam.id, "30.00")]
            )
            .unwrap_err(),
        DomainError::SharesInvalid
    );
    let ok = household
        .checked_owners(
            ItemKind::BankAccount,
            &[share(me, "50"), share(sam.id, "50.004")],
        )
        .unwrap();
    assert_eq!(ok.len(), 2);
    assert_eq!(ok[1].share.to_string(), "50.00");
}

#[test]
fn test_csd041_ac_9_1_a_job_has_one_adult_owner() {
    let mut project = Project::new();
    let kim = project.household_mut().add_person("Kim", "child").unwrap();
    let me = project.household().people()[0].id;
    let household = project.household();
    assert_eq!(
        household
            .checked_owners(ItemKind::Job, &[share(kim.id, "100.00")])
            .unwrap_err(),
        DomainError::JobOwnerNotAdult
    );
    assert_eq!(
        household
            .checked_owners(ItemKind::Job, &[share(me, "50.00"), share(kim.id, "50.00")])
            .unwrap_err(),
        DomainError::JobOwnerNotAdult
    );
}

#[test]
fn test_csd041_ac_10_1_a_person_sees_the_share_of_an_account() {
    let mut project = Project::new();
    let sam = project.household_mut().add_person("Sam", "adult").unwrap();
    let me = project.household().people()[0].id;
    let joint = account(&mut project, "Example Joint Account");
    let savings = account(&mut project, "Example Savings");
    balance(&mut project, joint, "10000.00");
    balance(&mut project, savings, "400.00");
    project
        .household_mut()
        .set_owners(
            ItemKey::new(ItemKind::BankAccount, joint),
            &[share(me, "50.00"), share(sam.id, "50.00")],
        )
        .unwrap();
    // Savings stay with the first adult.
    let view = person_view(project.data(), sam.id).unwrap();
    let rows = view.bank_accounts.overview();
    assert_eq!(rows.accounts.len(), 1, "no share, not listed");
    assert_eq!(
        rows.accounts[0].latest_balance.unwrap().to_string(),
        "5000.00"
    );
    let household = project.data().bank_accounts.overview();
    assert_eq!(household.accounts.len(), 2);
}

#[test]
fn test_csd041_ac_12_2_thirds_of_an_odd_amount() {
    let mut project = Project::new();
    let sam = project.household_mut().add_person("Sam", "adult").unwrap();
    let kim = project.household_mut().add_person("Kim", "child").unwrap();
    let me = project.household().people()[0].id;
    let id = account(&mut project, "Example Joint Account");
    balance(&mut project, id, "0.10");
    project
        .household_mut()
        .set_owners(
            ItemKey::new(ItemKind::BankAccount, id),
            &[
                share(me, "33.34"),
                share(sam.id, "33.33"),
                share(kim.id, "33.33"),
            ],
        )
        .unwrap();
    for person in [me, sam.id, kim.id] {
        let view = person_view(project.data(), person).unwrap();
        let overview = view.bank_accounts.overview();
        assert_eq!(
            overview.accounts[0].latest_balance.unwrap().to_string(),
            "0.03"
        );
    }
    let household = project.data().bank_accounts.overview();
    assert_eq!(
        household.accounts[0].latest_balance.unwrap().to_string(),
        "0.10"
    );
}

#[test]
fn test_csd041_the_household_survives_save_and_open() {
    let dir = TempDir::new().unwrap();
    let mut project = Project::new();
    let sam = project.household_mut().add_person("Sam", "adult").unwrap();
    let me = project.household().people()[0].id;
    let id = account(&mut project, "Example Joint Account");
    project
        .household_mut()
        .set_owners(
            ItemKey::new(ItemKind::BankAccount, id),
            &[share(me, "60.00"), share(sam.id, "40.00")],
        )
        .unwrap();
    let job = project
        .income_mut()
        .create_job(&JobInput {
            employer: "Example Employer".to_owned(),
            start_date: Some("01/01/2024".to_owned()),
            ..JobInput::default()
        })
        .unwrap();
    project
        .household_mut()
        .set_owners(
            ItemKey::new(ItemKind::Job, job.id),
            &[share(sam.id, "100.00")],
        )
        .unwrap();
    let (path, value) = saved(&mut project, &dir);
    assert_eq!(value["format_version"], 10);
    assert_eq!(value["people"][1]["name"], "Sam");
    assert_eq!(
        value["bank_accounts"]["accounts"][0]["owners"][1]["share"],
        "40.00"
    );
    assert_eq!(value["income"]["jobs"][0]["owner"], sam.id.to_string());

    let mut fresh = Project::new();
    fresh.open(&path).unwrap();
    assert_eq!(fresh.household().people(), project.household().people());
    let key = ItemKey::new(ItemKind::BankAccount, id);
    assert_eq!(
        fresh.household().owners_of(&key),
        project.household().owners_of(&key)
    );
    assert!(!fresh.status().unsaved_changes);
}

#[test]
fn test_csd002_ac_39_1_a_version_7_file_opens_with_one_owner() {
    let dir = TempDir::new().unwrap();
    let mut project = Project::new();
    let id = account(&mut project, "Example Current");
    let (path, mut value) = saved(&mut project, &dir);
    value["format_version"] = serde_json::json!(7);
    super::without_household(&mut value);
    let text = serde_json::to_string_pretty(&value).unwrap();
    fs::write(&path, &text).unwrap();

    let mut opened = Project::new();
    opened.open(&path).unwrap();
    let people = opened.household().people();
    assert_eq!(people.len(), 1);
    let owners = opened
        .household()
        .owners_of(&ItemKey::new(ItemKind::BankAccount, id));
    assert_eq!(owners.len(), 1);
    assert_eq!(owners[0].person, people[0].id);
    assert_eq!(owners[0].share.to_string(), "100.00");
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "file unchanged");
    assert!(!opened.status().unsaved_changes);

    opened.save().unwrap();
    let again: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(again["format_version"], 10);
    assert!(path.with_extension("varde.bak").exists());
}

#[test]
fn test_csd002_ac_39_3_a_version_7_file_with_people_is_invalid() {
    let dir = TempDir::new().unwrap();
    let mut project = Project::new();
    let (path, mut value) = saved(&mut project, &dir);
    value["format_version"] = serde_json::json!(7);
    fs::write(&path, value.to_string()).unwrap();
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_INVALID_FILE");
}

#[test]
fn test_csd002_ac_40_1_a_faulty_household_is_rejected() {
    let dir = TempDir::new().unwrap();
    let mut project = Project::new();
    project.household_mut().add_person("Kim", "child").unwrap();
    account(&mut project, "Example Current");
    project
        .income_mut()
        .create_job(&JobInput {
            employer: "Example Employer".to_owned(),
            start_date: Some("01/01/2024".to_owned()),
            ..JobInput::default()
        })
        .unwrap();
    let (path, good) = saved(&mut project, &dir);
    let kim = good["people"][1]["id"].clone();

    let faults: [(&str, Fault); 5] = [
        (
            "shares 60 and 30",
            Box::new(|value| {
                let first = value["people"][0]["id"].clone();
                let second = value["people"][1]["id"].clone();
                value["bank_accounts"]["accounts"][0]["owners"] = serde_json::json!([
                    {"person": first, "share": "60.00"},
                    {"person": second, "share": "30.00"},
                ]);
            }),
        ),
        (
            "unknown person",
            Box::new(|value| {
                value["bank_accounts"]["accounts"][0]["owners"][0]["person"] =
                    serde_json::json!("00000000-0000-0000-0000-0000000000ff");
            }),
        ),
        (
            "a child owns a job",
            Box::new(move |value| {
                value["income"]["jobs"][0]["owner"] = kim.clone();
            }),
        ),
        (
            "no adult",
            Box::new(|value| {
                value["people"][0]["role"] = serde_json::json!("child");
            }),
        ),
        (
            "owners missing",
            Box::new(|value| {
                value["bank_accounts"]["accounts"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("owners");
            }),
        ),
    ];
    for (name, fault) in faults {
        let mut value = good.clone();
        fault(&mut value);
        let bad = dir.path().join("bad.varde");
        fs::write(&bad, value.to_string()).unwrap();
        let mut other = Project::new();
        let error = other.open(&bad).unwrap_err();
        assert_eq!(error.code(), "PROJECT_INVALID_FILE", "{name}");
    }
    assert!(path.exists());
}
