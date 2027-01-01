use super::*;
use crate::domain::bank_accounts::{BankAccountInput, BankBalance};
use crate::domain::common::{Note, Period, YearMonth};
use crate::domain::debts::{DebtBalance, DebtInput};
use crate::domain::expenses::ExpenseInput;
use crate::domain::houses::{HouseInput, HouseValue};
use crate::domain::income::JobInput;
use crate::domain::investments::{Balance, InvestmentAccountInput, NetDeposits};
use crate::domain::money::{Amounts, Money};
use crate::domain::transactions::{Bank, BudgetScope, NewCategory, TransactionEntry};

/// The date of a transaction typed as `dd/mm/yyyy`.
fn date(text: &str) -> crate::domain::transactions::TransactionDate {
    crate::domain::transactions::TransactionDate::parse_typed(text).unwrap()
}

fn transaction(counterparty: &str, description: &str, at: &str, amount: &str) -> TransactionEntry {
    TransactionEntry {
        date: date(at),
        amount: Money::parse(amount).unwrap(),
        counterparty_name: counterparty.to_owned(),
        description: description.to_owned(),
    }
}

/// A project with one record of every kind.
#[allow(
    clippy::too_many_lines,
    reason = "one flat list of the records of every kind, one block per kind"
)]
fn one_of_each() -> ProjectData {
    let mut data = ProjectData::default();
    let job = data
        .income
        .create_job(&JobInput {
            note: None,
            employer: "Example Employer".into(),
            title: Some("Engineer".into()),
            start_date: Some("01/01/2024".into()),
            end_date: None,
            period: None,
        })
        .unwrap();
    data.income
        .add_paycheck(
            job.id,
            YearMonth::parse("2026-10").unwrap(),
            Amounts::parse("3000.00", "0.00", "0.00").unwrap(),
        )
        .unwrap();
    let invest = data
        .investments
        .create_account(&InvestmentAccountInput {
            note: None,
            name: "Example Broker".into(),
            period: None,
        })
        .unwrap();
    data.investments
        .add_statement(
            invest.id,
            Period::parse("2026-10").unwrap(),
            Balance::new(1000).unwrap(),
            NetDeposits::new(0).unwrap(),
            Note::default(),
        )
        .unwrap();
    let bank = data
        .bank_accounts
        .create_account(&BankAccountInput {
            note: None,
            name: "Example Savings".into(),
            period: None,
        })
        .unwrap();
    data.bank_accounts
        .add_entry(
            bank.id,
            Period::parse("2026-10").unwrap(),
            BankBalance::new(500).unwrap(),
            Note::default(),
        )
        .unwrap();
    let house = data
        .houses
        .create_house(&HouseInput {
            note: None,
            name: "Example House".into(),
            period: None,
            purchase_date: Some("15/03/2024".into()),
            purchase_amount: Some("250000.00".into()),
            sell_date: None,
            sell_amount: None,
        })
        .unwrap();
    data.houses
        .add_valuation(
            house.id,
            Period::parse("2026-10").unwrap(),
            HouseValue::new(260_000).unwrap(),
            Note::default(),
        )
        .unwrap();
    let debt = data
        .debts
        .create_debt(&DebtInput {
            name: "Example Loan".into(),
            ..DebtInput::example()
        })
        .unwrap();
    data.debts
        .add_statement(
            debt.id,
            Period::parse("2026-10").unwrap(),
            DebtBalance::new(900).unwrap(),
            Note::default(),
        )
        .unwrap();
    data.expenses
        .add_expense(&ExpenseInput {
            name: "Example Bike".into(),
            amount: "250.00".into(),
            date: "25/10/2026".into(),
            category: "Vehicle".into(),
            note: Some("a secret note".into()),
        })
        .unwrap();
    let account = data
        .transactions
        .add_account("Example Current", Bank::Knab)
        .unwrap();
    let groceries = data.transactions.add_category("Café Groceries").unwrap();
    data.transactions
        .add_rule("example shop", groceries.id)
        .unwrap();
    data.transactions
        .add_transaction(
            account.id,
            transaction("Example Shop", "Weekly shop", "25/10/2026", "-1250.00"),
            NewCategory::Chosen(Some(groceries.id)),
        )
        .unwrap();
    data.transactions
        .set_budget(
            groceries.id,
            YearMonth::parse("2026-10").unwrap(),
            Money::parse("100.00").unwrap(),
            BudgetScope::Month,
        )
        .unwrap();
    data
}

fn names(answer: &SearchAnswer, kind: Kind) -> Vec<String> {
    answer
        .groups
        .iter()
        .filter(|group| group.kind == kind)
        .flat_map(|group| group.results.iter().map(|result| result.name.clone()))
        .collect()
}

fn with_transactions(entries: &[(&str, &str)]) -> ProjectData {
    let mut data = ProjectData::default();
    let account = data
        .transactions
        .add_account("Example Current", Bank::Other)
        .unwrap();
    for (counterparty, description) in entries {
        data.transactions
            .add_transaction(
                account.id,
                transaction(counterparty, description, "25/10/2026", "-10.00"),
                NewCategory::Automatic,
            )
            .unwrap();
    }
    data
}

#[test]
fn test_csd039_ac_4_2_every_kind_is_found_by_its_text() {
    let data = one_of_each();
    let cases = [
        ("example employer", Kind::Job),
        ("2026-10 employer", Kind::Paycheck),
        ("broker", Kind::InvestmentAccount),
        ("broker 2026-10", Kind::InvestmentStatement),
        ("savings", Kind::BankAccount),
        ("savings 2026-10", Kind::BankEntry),
        ("example house", Kind::House),
        ("house 2026-10", Kind::HouseValuation),
        ("example loan", Kind::Debt),
        ("loan 2026-10", Kind::DebtStatement),
        ("bike", Kind::Expense),
        ("example current", Kind::TransactionAccount),
        ("groceries", Kind::Category),
        ("example shop", Kind::Rule),
        ("weekly shop", Kind::Transaction),
    ];
    for (query, kind) in cases {
        let answer = search(&data, query, 50, None);
        assert!(
            answer.groups.iter().any(|group| group.kind == kind),
            "{query} should find {kind:?}"
        );
    }
}

#[test]
fn test_csd039_ac_4_4_a_person_is_found_by_name_with_the_role() {
    let mut data = one_of_each();
    data.household.add_person("Sam", "child").unwrap();
    let answer = search(&data, "sam", 50, None);
    let group = answer
        .groups
        .iter()
        .find(|group| group.kind == Kind::Person)
        .unwrap();
    assert_eq!(group.results.len(), 1);
    assert_eq!(group.results[0].name, "Sam");
    assert_eq!(group.results[0].detail.as_deref(), Some("Child"));
    assert!(group.results[0].detail_is_label);
    assert_eq!(answer.groups[0].kind, Kind::Person, "people come first");
}

#[test]
fn test_csd039_ac_6_1_all_words_must_match() {
    let data = with_transactions(&[("Example Employer", "Salary October")]);
    assert_eq!(
        names(
            &search(&data, "salary example", 50, None),
            Kind::Transaction
        ),
        ["Example Employer"]
    );
    assert_eq!(search(&data, "salary landlord", 50, None).groups.len(), 0);
}

#[test]
fn test_csd039_ac_6_2_case_and_accents_make_no_difference() {
    let data = one_of_each();
    let answer = search(&data, "CAFE", 50, None);
    assert_eq!(names(&answer, Kind::Category), ["Café Groceries"]);
}

#[test]
fn test_csd039_ac_6_3_a_word_matches_inside_a_text() {
    let data = one_of_each();
    assert_eq!(
        names(&search(&data, "ings", 50, None), Kind::BankAccount),
        ["Example Savings"]
    );
}

#[test]
fn test_csd039_ac_6_4_a_date_is_found_as_typed_and_as_a_month() {
    let data = with_transactions(&[("Example Shop", "")]);
    for query in ["25/10/2026", "2026-10"] {
        let answer = search(&data, query, 50, None);
        assert_eq!(
            names(&answer, Kind::Transaction),
            ["Example Shop"],
            "{query}"
        );
    }
}

#[test]
fn test_csd039_ac_6_5_only_spaces_is_an_empty_query() {
    let data = one_of_each();
    assert_eq!(search(&data, "   ", 50, None).groups.len(), 0);
    assert_eq!(search(&data, "", 50, None).groups.len(), 0);
}

#[test]
fn test_csd039_ac_7_1_names_that_start_with_the_query_come_first() {
    let mut data = ProjectData::default();
    data.transactions.add_category("Online pets").unwrap();
    data.transactions.add_category("Pets").unwrap();
    let answer = search(&data, "pet", 50, None);
    assert_eq!(names(&answer, Kind::Category), ["Pets", "Online pets"]);
}

#[test]
fn test_csd039_ac_7_2_a_group_shows_five_and_counts_all() {
    let entries: Vec<(String, String)> = (1..=12)
        .map(|n| (format!("Example Shop {n:02}"), "Salary".to_owned()))
        .collect();
    let refs: Vec<(&str, &str)> = entries
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let data = with_transactions(&refs);
    let answer = search(&data, "salary", 50, None);
    let group = answer
        .groups
        .iter()
        .find(|group| group.kind == Kind::Transaction)
        .unwrap();
    assert_eq!(group.results.len(), 5);
    assert_eq!(group.total, 12);
}

#[test]
fn test_csd039_ac_7_3_the_total_is_capped_at_the_limit() {
    let data = one_of_each();
    // "e" is in every kind; a limit of 7 fills the first group and part of the next.
    let answer = search(&data, "e", 7, None);
    let shown: usize = answer.groups.iter().map(|group| group.results.len()).sum();
    assert_eq!(shown, 7);
    assert!(answer
        .groups
        .iter()
        .all(|group| group.results.len() <= GROUP_SIZE));
}

#[test]
fn test_csd039_ac_10_5_a_kind_shows_up_to_the_limit_and_counts_all() {
    let entries: Vec<(String, String)> = (1..=60)
        .map(|n| (format!("Example Shop {n:02}"), String::new()))
        .collect();
    let refs: Vec<(&str, &str)> = entries
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let data = with_transactions(&refs);
    let answer = search(&data, "shop", 50, Some(Kind::Transaction));
    assert_eq!(answer.groups.len(), 1);
    assert_eq!(answer.groups[0].results.len(), 50);
    assert_eq!(answer.groups[0].total, 60);
}

#[test]
fn test_csd039_ac_8_1_a_sold_house_has_a_status() {
    let mut data = ProjectData::default();
    data.houses
        .create_house(&HouseInput {
            note: None,
            name: "Example House".into(),
            period: None,
            purchase_date: Some("15/03/2024".into()),
            purchase_amount: Some("250000.00".into()),
            sell_date: Some("15/03/2026".into()),
            sell_amount: Some("300000.00".into()),
        })
        .unwrap();
    let answer = search(&data, "example house", 50, None);
    assert_eq!(answer.groups[0].results[0].status, Some(Status::Sold));
}

#[test]
fn test_csd039_ac_8_2_an_active_record_has_no_status() {
    let data = one_of_each();
    let answer = search(&data, "example house", 50, None);
    assert_eq!(answer.groups[0].results[0].status, None);
}

#[test]
fn test_csd039_ac_9_1_a_transaction_shows_its_account_and_no_amount() {
    let data = one_of_each();
    let answer = search(&data, "weekly shop", 50, None);
    let result = &answer.groups[0].results[0];
    assert_eq!(result.name, "Example Shop");
    assert_eq!(result.detail.as_deref(), Some("Example Current"));
    let json = serde_json::to_string(&answer).unwrap();
    assert!(!json.contains("1250"), "{json}");
}

#[test]
fn test_csd039_ac_13_1_an_amount_does_not_match() {
    let data = one_of_each();
    assert_eq!(search(&data, "1250", 50, None).groups.len(), 0);
    assert_eq!(search(&data, "250000", 50, None).groups.len(), 0);
}

#[test]
fn test_csd039_ng_8_a_note_is_not_searched() {
    let data = one_of_each();
    assert_eq!(search(&data, "secret", 50, None).groups.len(), 0);
}

#[test]
fn test_csd039_ac_19_1_out_of_range_input_is_bounded() {
    let data = one_of_each();
    let long = format!("example {}", "x".repeat(150));
    assert_eq!(search(&data, &long, 20, None).groups.len(), 0);
    // A word cut at 100 characters still matches nothing but does not fail.
    let shown = |limit| -> usize {
        search(&data, "e", limit, None)
            .groups
            .iter()
            .map(|group| group.results.len())
            .sum()
    };
    assert_eq!(shown(0), 1);
    assert_eq!(shown(500), shown(50));
    assert!(shown(50) <= 50);
}

#[test]
fn test_csd039_ac_19_2_a_long_query_is_cut_to_its_first_100_characters() {
    let data = one_of_each();
    let query = format!("example{}", " ".repeat(93)) + "zzzz";
    // 7 + 93 = 100 characters: the word "zzzz" is cut off, so "example" alone matches.
    assert_ne!(search(&data, &query, 50, None).groups.len(), 0);
}

#[test]
fn test_csd039_ac_4_3_the_ids_of_records_without_one_carry_their_period() {
    let data = one_of_each();
    let answer = search(&data, "savings 2026-10", 50, None);
    let entry = answer
        .groups
        .iter()
        .find(|group| group.kind == Kind::BankEntry)
        .unwrap();
    assert!(entry.results[0].id.ends_with("|2026-10"));
}

#[test]
fn test_csd039_ac_7_1_records_with_the_same_name_are_ordered_by_their_detail() {
    let mut data = ProjectData::default();
    let loans = ["F", "B", "E", "A", "D", "C"];
    for loan in loans {
        let debt = data
            .debts
            .create_debt(&DebtInput {
                name: format!("Example Loan {loan}"),
                ..DebtInput::example()
            })
            .unwrap();
        data.debts
            .add_statement(
                debt.id,
                Period::parse("2026-10").unwrap(),
                DebtBalance::new(900).unwrap(),
                Note::default(),
            )
            .unwrap();
    }
    let answer = search(&data, "2026-10", 50, Some(Kind::DebtStatement));
    let details: Vec<&str> = answer.groups[0]
        .results
        .iter()
        .filter_map(|result| result.detail.as_deref())
        .collect();
    let expected: Vec<String> = "ABCDEF"
        .chars()
        .map(|l| format!("Example Loan {l}"))
        .collect();
    assert_eq!(details, expected);
}
