//! Tests of CSD-044. All names and figures are made up.

use super::*;
use crate::domain::bank_accounts::{self, BankAccountId, BankAccountInput, BankBalance};
use crate::domain::common::Note;
use crate::domain::debts::{DebtBalance, DebtId, DebtInput};
use crate::domain::houses::linking::{self, DebtFormInput};
use crate::domain::houses::{self, HouseId, HouseInput, HouseValue};

fn today() -> YearMonth {
    YearMonth::parse("2026-06").unwrap()
}

fn project() -> ProjectData {
    let mut data = ProjectData::default();
    data.settings.box3 = true;
    data
}

fn money(text: &str) -> Money {
    Money::parse(text).unwrap()
}

fn bank(data: &mut ProjectData, name: &str, entries: &[(i32, &str)]) -> BankAccountId {
    let id = data
        .bank_accounts
        .create_account(&BankAccountInput {
            note: None,
            name: name.to_owned(),
            period: Some("Yearly".to_owned()),
        })
        .unwrap()
        .id;
    for (year, amount) in entries {
        data.bank_accounts
            .add_entry(
                id,
                bank_accounts::parse_period(&year.to_string()).unwrap(),
                BankBalance::parse(amount).unwrap(),
                Note::default(),
            )
            .unwrap();
    }
    id
}

fn house(data: &mut ProjectData, name: &str, value: &str) -> HouseId {
    let id = data
        .houses
        .create_house(&HouseInput {
            name: name.to_owned(),
            period: Some("Yearly".to_owned()),
            purchase_date: Some("01/01/2000".to_owned()),
            purchase_amount: Some("100000.00".to_owned()),
            ..HouseInput::default()
        })
        .unwrap()
        .id;
    data.houses
        .add_valuation(
            id,
            houses::parse_period("2025").unwrap(),
            HouseValue::parse(value).unwrap(),
            Note::default(),
        )
        .unwrap();
    id
}

fn debt(
    data: &mut ProjectData,
    name: &str,
    category: &str,
    link: Option<HouseId>,
    balance: &str,
) -> DebtId {
    let input = DebtFormInput {
        debt: DebtInput {
            note: None,
            name: name.to_owned(),
            period: Some("Yearly".to_owned()),
            opening_date: "01/01/2020".to_owned(),
            opening_amount: balance.to_owned(),
        },
        category: Some(category.to_owned()),
        house_id: link.map(|id| id.to_string()),
        ..DebtFormInput::default()
    };
    let id = linking::create_debt(&data.houses, &mut data.debts, &input)
        .unwrap()
        .id;
    data.debts
        .add_statement(
            id,
            crate::domain::debts::parse_period("2025").unwrap(),
            DebtBalance::parse(balance).unwrap(),
            Note::default(),
        )
        .unwrap();
    id
}

fn row(view: &Box3View, year: i32) -> &Box3Year {
    view.years.iter().find(|row| row.year == year).unwrap()
}

fn names(lines: &[Box3Line]) -> Vec<&str> {
    lines.iter().map(|line| line.name.as_str()).collect()
}

#[test]
fn test_csd044_ac_1_1_the_table_is_empty_while_off_or_not_in_euros() {
    let mut data = project();
    bank(&mut data, "Example Bank", &[(2025, "1000.00")]);
    assert_ne!(box3_view(&data, today()).years, Vec::new());
    data.settings.box3 = false;
    assert_eq!(box3_view(&data, today()).years, Vec::new());
    data.settings.box3 = true;
    data.settings.set_currency("USD").unwrap();
    let view = box3_view(&data, today());
    assert!(!view.offered);
    assert_eq!(view.years, Vec::new());
}

#[test]
fn test_csd044_ac_2_1_a_partner_doubles_the_amounts_and_can_be_turned_off() {
    let mut data = project();
    bank(&mut data, "Example Bank", &[(2024, "90000.00")]);
    let view = box3_view(&data, today());
    assert!(!view.partner_offered);
    assert_eq!(row(&view, 2025).allowance, money("57684.00"));
    data.household
        .add_person("Example Partner", "adult")
        .unwrap();
    let view = box3_view(&data, today());
    assert!(view.partner);
    assert_eq!(row(&view, 2025).allowance, money("115368.00"));
    assert_eq!(row(&view, 2025).room, money("25368.00"));
    data.settings.box3_without_partner = true;
    let view = box3_view(&data, today());
    assert_eq!(row(&view, 2025).allowance, money("57684.00"));
    assert_eq!(row(&view, 2025).room, money("-32316.00"));
}

#[test]
fn test_csd044_ac_4_1_a_year_shows_the_balances_of_the_year_before_newest_first() {
    let mut data = project();
    bank(
        &mut data,
        "Example Bank",
        &[(2016, "1.00"), (2017, "1000.00"), (2025, "2000.00")],
    );
    let view = box3_view(&data, today());
    let years: Vec<i32> = view.years.iter().map(|row| row.year).collect();
    // 2027 is the next 1 January; 2019 to 2025 have no balance the year before.
    assert_eq!(years, [2027, 2026, 2018]);
    assert_eq!(row(&view, 2018).wealth, money("1000.00"));
    assert_eq!(row(&view, 2018).allowance, money("30000.00"));
    assert_eq!(row(&view, 2026).wealth, money("2000.00"));
}

#[test]
fn test_csd044_ac_5_1_a_year_before_that_has_not_ended_is_provisional() {
    let mut data = project();
    bank(&mut data, "Example Bank", &[(2025, "2000.00")]);
    let view = box3_view(&data, today());
    assert!(!row(&view, 2026).provisional);
    assert!(row(&view, 2027).provisional);
    // 2026 has no balance yet, so the latest one is used.
    assert_eq!(row(&view, 2027).wealth, money("2000.00"));
}

#[test]
fn test_csd044_ac_6_1_only_second_homes_and_their_debts_count() {
    let mut data = project();
    let own = house(&mut data, "Example Home", "300000.00");
    let second = house(&mut data, "Example Cabin", "100000.00");
    data.houses.set_second_home(second, true).unwrap();
    debt(
        &mut data,
        "Home Mortgage",
        "Mortgage",
        Some(own),
        "200000.00",
    );
    debt(&mut data, "Home Loan", "Loan", Some(own), "5000.00");
    debt(
        &mut data,
        "Cabin Mortgage",
        "Mortgage",
        Some(second),
        "40000.00",
    );
    debt(&mut data, "Loose Mortgage", "Mortgage", None, "7000.00");
    debt(&mut data, "Car Loan", "Loan", None, "3000.00");
    debt(&mut data, "Study Debt", "Scholarship", None, "2000.00");
    let view = box3_view(&data, today());
    let row = row(&view, 2026);
    assert_eq!(names(&row.assets), ["Example Cabin"]);
    assert_eq!(
        names(&row.debts),
        ["Cabin Mortgage", "Car Loan", "Study Debt"]
    );
    let left: Vec<(&str, LeftOut)> = row
        .left_out
        .iter()
        .map(|line| (line.name.as_str(), line.reason.unwrap()))
        .collect();
    assert_eq!(
        left,
        [
            ("Example Home", LeftOut::OwnHome),
            ("Home Mortgage", LeftOut::OwnHomeDebt),
            ("Home Loan", LeftOut::OwnHomeDebt),
            ("Loose Mortgage", LeftOut::UnlinkedMortgage),
        ]
    );
    assert_eq!(row.deducted, money("41200.00"));
    assert_eq!(row.wealth, money("58800.00"));
}

#[test]
fn test_csd044_ac_6_2_excluded_items_are_left_out() {
    let mut data = project();
    bank(&mut data, "Example Bank", &[(2025, "1000.00")]);
    let pension = bank(&mut data, "Example Pension", &[(2025, "90000.00")]);
    let study = debt(&mut data, "Study Debt", "Scholarship", None, "9000.00");
    data.bank_accounts.set_exclude_box3(pension, true).unwrap();
    data.debts.set_exclude_box3(study, true).unwrap();
    let view = box3_view(&data, today());
    let row = row(&view, 2026);
    assert_eq!(row.wealth, money("1000.00"));
    assert_eq!(names(&row.left_out), ["Example Pension", "Study Debt"]);
    assert_eq!(row.debts, Vec::new());
}

#[test]
fn test_csd044_ac_7_1_debts_count_only_above_the_threshold() {
    let mut data = project();
    bank(&mut data, "Example Bank", &[(2025, "10000.00")]);
    bank(&mut data, "Example Overdraft", &[(2025, "-500.00")]);
    debt(&mut data, "Car Loan", "Loan", None, "3000.00");
    let view = box3_view(&data, today());
    let row = row(&view, 2026);
    // 3,500 of debt stays under the threshold of 3,800.
    assert_eq!(names(&row.debts), ["Example Overdraft", "Car Loan"]);
    assert_eq!(row.deducted, Money::ZERO);
    assert_eq!(row.wealth, money("10000.00"));
}
