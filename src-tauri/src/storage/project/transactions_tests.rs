//! Tests of CSD-032 for the project file and the undo history: the sections,
//! the strict schema and the memory budget. Synthetic data only.

use std::fs;

use tempfile::TempDir;

use super::history::History;
use super::*;
use crate::domain::money::Currency;
use crate::domain::transactions::Bank;

const HEADER: &str = "Rekeningnummer;Transactiedatum;Valutacode;CreditDebet;Bedrag;Tegenrekeningnummer;Tegenrekeninghouder;Valutadatum;Betaalwijze;Omschrijving;Type betaling;Machtigingsnummer;Incassant ID;Referentie;Boekdatum";

fn export(count: usize) -> String {
    let mut lines = vec![HEADER.to_owned()];
    for n in 0..count {
        lines.push(format!(
            "NL00EXAM0000000001;01-10-2026;EUR;Afschrijvingen;1,00; ;Example Shop;01-10-2026;Betaalautomaat;Example;;;;R{n};01-10-2026"
        ));
    }
    lines.join("\r\n") + "\r\n"
}

fn project_with(count: usize) -> Project {
    let mut project = Project::new();
    let account = project
        .transactions_mut()
        .add_account("Example Bank", Bank::Knab)
        .unwrap()
        .id;
    project
        .transactions_mut()
        .import(account, &export(count), Currency::Eur)
        .unwrap();
    project
}

fn saved_value(project: &mut Project, dir: &TempDir) -> (std::path::PathBuf, serde_json::Value) {
    let path = dir.path().join("example-a.varde");
    project.save_as(path.clone()).unwrap();
    let value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    (path, value)
}

#[test]
fn test_csd032_ac_17_1_transactions_survive_save_and_open() {
    let dir = TempDir::new().unwrap();
    let mut project = project_with(3);
    let id = project.transactions().categories().first().unwrap().id;
    project
        .transactions_mut()
        .add_rule("Example Shop", id)
        .unwrap();
    let (path, value) = saved_value(&mut project, &dir);
    assert_eq!(value["transactions"].as_array().unwrap().len(), 3);
    assert!(value["transaction_categories"].is_array());
    assert!(value["transaction_rules"].is_array());

    let mut reopened = Project::new();
    reopened.open(&path).unwrap();
    assert_eq!(reopened.transactions(), project.transactions());
    assert!(!reopened.status().unsaved_changes);
}

#[test]
fn test_csd032_ac_17_2_a_version_2_file_is_refused_as_older_until_upgraded() {
    let dir = TempDir::new().unwrap();
    let (path, mut value) = saved_value(&mut project_with(1), &dir);
    value["format_version"] = serde_json::json!(2);
    super::without_household(&mut value);
    for section in [
        "transactions",
        "transaction_accounts",
        "transaction_categories",
        "transaction_rules",
        "budgets",
    ] {
        value.as_object_mut().unwrap().remove(section);
    }
    fs::write(&path, value.to_string()).unwrap();
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_FILE_OLDER");
}

#[test]
fn test_csd032_ac_17_4_a_transaction_with_an_unknown_category_is_invalid() {
    let dir = TempDir::new().unwrap();
    let (path, mut value) = saved_value(&mut project_with(1), &dir);
    value["transactions"][0]["category_id"] =
        serde_json::json!("671166f4-5827-4794-bcdc-54d7824fb650");
    fs::write(&path, value.to_string()).unwrap();
    assert_eq!(
        Project::new().open(&path).unwrap_err().code(),
        "PROJECT_INVALID_FILE"
    );
}

#[test]
fn test_csd032_ac_17_5_an_amount_with_three_decimals_is_invalid() {
    let dir = TempDir::new().unwrap();
    let (path, mut value) = saved_value(&mut project_with(1), &dir);
    value["transactions"][0]["amount"] = serde_json::json!("-23.975");
    fs::write(&path, value.to_string()).unwrap();
    assert_eq!(
        Project::new().open(&path).unwrap_err().code(),
        "PROJECT_INVALID_FILE"
    );
    value["transactions"][0]["amount"] = serde_json::json!("-23.97");
    value["transactions"][0]["unknown"] = serde_json::json!("x");
    fs::write(&path, value.to_string()).unwrap();
    assert!(Project::new().open(&path).is_err());
}

#[test]
fn test_csd032_ac_17_7_a_file_without_a_new_section_is_invalid() {
    for section in [
        "transactions",
        "transaction_categories",
        "transaction_rules",
    ] {
        let dir = TempDir::new().unwrap();
        let (path, mut value) = saved_value(&mut project_with(1), &dir);
        value.as_object_mut().unwrap().remove(section);
        fs::write(&path, value.to_string()).unwrap();
        assert_eq!(
            Project::new().open(&path).unwrap_err().code(),
            "PROJECT_INVALID_FILE",
            "{section}"
        );
    }
}

#[test]
fn test_csd032_ac_19_1_undo_works_with_a_large_project() {
    let mut project = project_with(20_000);
    let id = project.transactions().transactions().first().unwrap().id;
    let before = project.snapshot();
    project.transactions_mut().set_category(id, None).unwrap();
    project.record_step(StepLabel::edit(Record::Transaction), before);
    project.undo().unwrap();
    assert!(
        !project
            .transactions()
            .transactions()
            .first()
            .unwrap()
            .manual
    );
}

#[test]
fn test_csd032_ac_19_2_the_budget_drops_the_oldest_steps_but_keeps_the_newest() {
    // 1,000 transactions weigh about 500 KB; a 1 MB budget holds two lists.
    let mut project = project_with(1000);
    let mut history = History::default();
    for step in 0..10 {
        let before = project.snapshot();
        let id = project.transactions().transactions().first().unwrap().id;
        let category = project.transactions().categories().get(step).map(|c| c.id);
        project
            .transactions_mut()
            .set_category(id, category)
            .unwrap();
        history.push_with_budget(StepLabel::edit(Record::Transaction), before, 1024 * 1024);
    }
    assert!(history.undo_len() < 10);
    assert!(history.undo_len() >= 1);
}

#[test]
fn test_csd032_ac_19_3_steps_that_share_a_list_cost_it_once() {
    // Ten steps that never touch the transactions all share one list.
    let mut project = project_with(1000);
    let mut history = History::default();
    for _ in 0..10 {
        let before = project.snapshot();
        project.settings_mut().set_currency("EUR").unwrap();
        history.push_with_budget(StepLabel::edit(Record::Transaction), before, 1024 * 1024);
    }
    assert_eq!(history.undo_len(), 10);
}

#[test]
fn test_csd032_ac_17_3_the_script_gives_a_version_2_file_the_default_sections() {
    // The script and the app each hold the default categories and rules; this
    // proves they agree. It needs Node, as `npm test` does.
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("scripts")
        .join("migrate-debt-opening.mjs");
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed: the script is not run");
        return;
    }
    let dir = TempDir::new().unwrap();
    let mut fresh = Project::new();
    let (path, mut value) = saved_value(&mut fresh, &dir);
    value["format_version"] = serde_json::json!(2);
    super::without_household(&mut value);
    for section in [
        "transactions",
        "transaction_accounts",
        "transaction_categories",
        "transaction_rules",
        "budgets",
    ] {
        value.as_object_mut().unwrap().remove(section);
    }
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    let output = std::process::Command::new("node")
        .arg(&script)
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success());
    let mut upgraded = Project::new();
    upgraded.open(&path).unwrap();
    assert_eq!(upgraded.transactions(), fresh.transactions());
}

#[test]
fn test_csd034_ac_7_1_accounts_and_the_account_of_every_transaction_are_saved() {
    let dir = TempDir::new().unwrap();
    let mut project = project_with(2);
    project
        .transactions_mut()
        .add_account("Example Savings", Bank::AbnAmro)
        .unwrap();
    let (path, value) = saved_value(&mut project, &dir);
    assert_eq!(value["format_version"], 10);
    let accounts = value["transaction_accounts"].as_array().unwrap();
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0]["name"], "Example Bank");
    let first = accounts[0]["id"].clone();
    assert!(value["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .all(|transaction| transaction["account_id"] == first));
    let mut reopened = Project::new();
    reopened.open(&path).unwrap();
    assert_eq!(reopened.transactions(), project.transactions());
}

/// A change that breaks a saved file.
type Change = fn(&mut serde_json::Value);

#[test]
fn test_csd034_ac_7_2_a_file_with_a_bad_account_is_invalid() {
    let dir = TempDir::new().unwrap();
    let broken: [(&str, Change); 5] = [
        ("an unknown account on a transaction", |value| {
            value["transactions"][0]["account_id"] =
                serde_json::json!("671166f4-5827-4794-bcdc-54d7824fb650");
        }),
        ("no account on a transaction", |value| {
            value["transactions"][0]
                .as_object_mut()
                .unwrap()
                .remove("account_id");
        }),
        ("no accounts section", |value| {
            value
                .as_object_mut()
                .unwrap()
                .remove("transaction_accounts");
        }),
        ("an empty account name", |value| {
            value["transaction_accounts"][0]["name"] = serde_json::json!("");
        }),
        ("an unknown field on an account", |value| {
            value["transaction_accounts"][0]["bank"] = serde_json::json!("Example");
        }),
    ];
    for (what, change) in broken {
        let (path, mut value) = saved_value(&mut project_with(1), &dir);
        change(&mut value);
        fs::write(&path, value.to_string()).unwrap();
        assert_eq!(
            Project::new().open(&path).unwrap_err().code(),
            "PROJECT_INVALID_FILE",
            "{what}"
        );
    }
}

/// A project file of the given version whose account "Example Bank" has no `bank`
/// (version 5 and below) written to `old.varde`.
fn old_file_with_account(dir: &TempDir, version: u64, with_bank: bool) -> std::path::PathBuf {
    let mut project = project_with(2);
    let (_, mut value) = saved_value(&mut project, dir);
    value["format_version"] = serde_json::json!(version);
    super::without_household(&mut value);
    if version < 5 {
        value.as_object_mut().unwrap().remove("budgets");
    }
    if !with_bank {
        for account in value["transaction_accounts"].as_array_mut().unwrap() {
            account.as_object_mut().unwrap().remove("bank");
        }
    }
    let path = dir.path().join("old.varde");
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    path
}

#[test]
fn test_csd034_ac_7_1_the_bank_of_an_account_is_saved() {
    let dir = TempDir::new().unwrap();
    let mut project = project_with(1);
    let (_, value) = saved_value(&mut project, &dir);
    assert_eq!(value["transaction_accounts"][0]["bank"], "knab");
}

#[test]
fn test_csd034_ac_7_2_an_account_without_a_bank_or_with_an_unknown_one_is_invalid() {
    for bank in [None, Some("ing"), Some("")] {
        let dir = TempDir::new().unwrap();
        let mut project = project_with(1);
        let (path, mut value) = saved_value(&mut project, &dir);
        let account = value["transaction_accounts"][0].as_object_mut().unwrap();
        account.remove("bank");
        if let Some(bank) = bank {
            account.insert("bank".to_owned(), serde_json::json!(bank));
        }
        fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
        let error = Project::new().open(&path).unwrap_err();
        assert_eq!(error.code(), "PROJECT_INVALID_FILE", "{bank:?}");
    }
}

#[test]
fn test_csd002_ac_37_1_a_version_5_file_opens_with_the_bank_other_and_without_changes() {
    let dir = TempDir::new().unwrap();
    let path = old_file_with_account(&dir, 5, false);
    let original = fs::read_to_string(&path).unwrap();
    let mut project = Project::new();
    project.open(&path).unwrap();
    let accounts = project.transactions().accounts();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts.first().unwrap().bank, Bank::Other);
    assert_eq!(project.transactions().total_count(), 2);
    assert!(!project.status().unsaved_changes);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn test_csd002_ac_37_2_the_first_save_writes_version_6_and_keeps_the_original() {
    let dir = TempDir::new().unwrap();
    let path = old_file_with_account(&dir, 5, false);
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
    assert_eq!(saved["transaction_accounts"][0]["bank"], "other");
}

#[test]
fn test_csd002_ac_37_3_a_version_5_file_with_a_bank_is_invalid() {
    let dir = TempDir::new().unwrap();
    let path = old_file_with_account(&dir, 5, true);
    let error = Project::new().open(&path).unwrap_err();
    assert_eq!(error.code(), "PROJECT_INVALID_FILE");
}

#[test]
fn test_csd002_ac_37_4_a_version_4_file_passes_through_both_upgrades() {
    let dir = TempDir::new().unwrap();
    let path = old_file_with_account(&dir, 4, false);
    let mut project = Project::new();
    project.open(&path).unwrap();
    assert_eq!(
        project.transactions().accounts().first().unwrap().bank,
        Bank::Other
    );
    assert_eq!(project.transactions().budgets().len(), 0);
}
