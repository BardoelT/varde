//! Tests for CSD-020 and CSD-026: debts linked to a house and settled on its sale.

use crate::domain::money::Money;

use crate::domain::common::Note;
use crate::domain::common::YearMonth;
use crate::domain::debts::{
    debt_note, parse_period, DebtBalance, DebtCategory, DebtId, DebtInput, Outcome,
};
use crate::domain::houses::linking::{self, DebtFormInput, DebtLinksInput, SettlementChoice};
use crate::domain::houses::{HouseId, HouseInput, HouseValue};
use crate::domain::net_worth::net_worth_insights;
use crate::domain::ratios::{ratios, RatioSources};
use crate::domain::ProjectData;

fn today() -> YearMonth {
    YearMonth::parse("2026-10").unwrap()
}

fn dec(text: &str) -> Money {
    Money::parse(text).unwrap()
}

fn debt(data: &mut ProjectData, name: &str, kind: &str) -> DebtId {
    data.debts
        .create_debt(&DebtInput {
            name: name.to_owned(),
            period: Some(kind.to_owned()),
            ..DebtInput::example()
        })
        .unwrap()
        .id
}

fn statement(data: &mut ProjectData, id: DebtId, at: &str, balance: &str, note: &str) {
    if data.debts.statement_count(id) == 0 {
        let first = DebtInput::first_balance(data.debts.get(id).unwrap(), balance);
        data.debts.update_debt(id, &first).unwrap();
    }
    data.debts
        .add_statement(
            id,
            parse_period(at).unwrap(),
            DebtBalance::parse(balance).unwrap(),
            debt_note(note).unwrap(),
        )
        .unwrap();
}

fn balance_of(data: &ProjectData, id: DebtId, at: &str) -> Option<(String, String)> {
    data.debts
        .all_statements()
        .into_iter()
        .find(|(d, s)| d.id == id && s.period == parse_period(at).unwrap())
        .map(|(_, s)| (s.balance.value().to_string(), s.note.as_str().to_owned()))
}

/// The statements of a debt for one period in table order (the settlement
/// statement first), as balance, note and whether it is the settlement one.
fn statements_of(data: &ProjectData, id: DebtId, at: &str) -> Vec<(String, String, bool)> {
    data.debts
        .all_statements()
        .into_iter()
        .filter(|(d, s)| d.id == id && s.period == parse_period(at).unwrap())
        .map(|(_, s)| {
            (
                s.balance.value().to_string(),
                s.note.as_str().to_owned(),
                s.is_settlement(),
            )
        })
        .collect()
}

fn links(choices: &[(DebtId, &str)], confirm_undo: bool) -> DebtLinksInput {
    DebtLinksInput {
        settlements: choices
            .iter()
            .map(|(id, outcome)| SettlementChoice {
                debt_id: id.to_string(),
                outcome: (*outcome).to_owned(),
            })
            .collect(),
        confirm_undo,
    }
}

/// Saves the category and house of a debt through the debt form.
fn link(
    data: &mut ProjectData,
    id: DebtId,
    category: &str,
    house: Option<HouseId>,
) -> Result<(), crate::domain::DomainError> {
    link_with(data, id, category, house, None)
}

/// The same with the Repaid or Cancelled choice for a sold house (REQ-17).
fn link_with(
    data: &mut ProjectData,
    id: DebtId,
    category: &str,
    house: Option<HouseId>,
    outcome: Option<&str>,
) -> Result<(), crate::domain::DomainError> {
    let kept = DebtInput::keeping(data.debts.get(id).unwrap());
    linking::update_debt(
        &data.houses,
        &mut data.debts,
        id,
        &DebtFormInput {
            debt: kept,
            category: Some(category.to_owned()),
            house_id: house.map(|house| house.to_string()),
            settlement: outcome.map(str::to_owned),
            ..Default::default()
        },
    )
    .map(|_| ())
}

fn input(name: &str, sold: (&str, &str)) -> HouseInput {
    HouseInput {
        note: None,
        name: name.to_owned(),
        period: Some("Monthly".to_owned()),
        purchase_date: Some("15/03/2024".to_owned()),
        purchase_amount: Some("250000.00".to_owned()),
        sell_date: Some(sold.0.to_owned()),
        sell_amount: Some(sold.1.to_owned()),
    }
}

fn add_house(data: &mut ProjectData, name: &str, ids: &[DebtId]) -> HouseId {
    let house = linking::create_house(
        &mut data.houses,
        &mut data.debts,
        &input(name, ("", "")),
        &links(&[], false),
    )
    .unwrap()
    .id;
    for id in ids {
        link(data, *id, "Loan", Some(house)).unwrap();
    }
    house
}

fn save(
    data: &mut ProjectData,
    id: HouseId,
    name: &str,
    sold: (&str, &str),
    links: &DebtLinksInput,
) -> Result<(), crate::domain::DomainError> {
    linking::update_house(
        &mut data.houses,
        &mut data.debts,
        id,
        &input(name, sold),
        links,
    )
    .map(|_| ())
}

fn code(result: Result<(), crate::domain::DomainError>) -> &'static str {
    result.unwrap_err().code()
}

/// "Example House" with the mortgage (190000.00 in 2026-03) and the loan
/// (10000.00 in 2026-03), both linked, and the two debts.
fn house_with_two_debts() -> (ProjectData, HouseId, DebtId, DebtId) {
    let mut data = ProjectData::default();
    let mortgage = debt(&mut data, "Example Mortgage", "Monthly");
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, mortgage, "2026-03", "190000.00", "");
    statement(&mut data, loan, "2026-03", "10000.00", "");
    let house = add_house(&mut data, "Example House", &[mortgage, loan]);
    (data, house, mortgage, loan)
}

fn settlement_of(data: &ProjectData, id: DebtId) -> Option<(Outcome, String)> {
    data.debts
        .debts()
        .into_iter()
        .find(|d| d.id == id)
        .and_then(|d| d.settlement())
        .map(|s| (s.outcome, s.amount.value().to_string()))
}

// REQ-1: link a debt in the debt form

fn category_of(data: &ProjectData, id: DebtId) -> crate::domain::debts::DebtCategory {
    data.debts.get(id).unwrap().category()
}

#[test]
fn test_csd020_ac_15_1_link_a_mortgage() {
    let mut data = ProjectData::default();
    let mortgage = debt(&mut data, "Example Mortgage", "Monthly");
    let house = add_house(&mut data, "Example House", &[]);
    link(&mut data, mortgage, "Mortgage", Some(house)).unwrap();
    assert_eq!(category_of(&data, mortgage), DebtCategory::Mortgage);
    assert_eq!(data.debts.house_of(mortgage), Some(house));
}

#[test]
fn test_csd020_ac_15_2_unlink_a_debt() {
    let (mut data, _house, _mortgage, loan) = house_with_two_debts();
    link(&mut data, loan, "Loan", None).unwrap();
    assert_eq!(data.debts.house_of(loan), None);
    assert_eq!(category_of(&data, loan), DebtCategory::Loan);
    assert!(balance_of(&data, loan, "2026-03").is_some());
}

#[test]
fn test_csd020_ac_15_3_changing_the_category_to_other_removes_the_link() {
    let (mut data, _house, _mortgage, loan) = house_with_two_debts();
    link(&mut data, loan, "Other", None).unwrap();
    assert_eq!(category_of(&data, loan), DebtCategory::Other);
    assert_eq!(data.debts.house_of(loan), None);
}

#[test]
fn test_csd020_ac_15_4_link_while_adding_a_debt() {
    let mut data = ProjectData::default();
    let house = add_house(&mut data, "Example House", &[]);
    let created = linking::create_debt(
        &data.houses,
        &mut data.debts,
        &DebtFormInput {
            debt: DebtInput {
                name: "Example Mortgage".to_owned(),
                period: None,
                ..DebtInput::example()
            },
            category: Some("Mortgage".to_owned()),
            house_id: Some(house.to_string()),
            ..DebtFormInput::default()
        },
    )
    .unwrap();
    assert_eq!(created.house_id(), Some(house));
    assert_eq!(created.category(), DebtCategory::Mortgage);
}

#[test]
fn test_csd020_ac_15_5_the_category_defaults_to_other() {
    let mut data = ProjectData::default();
    let created = linking::create_debt(
        &data.houses,
        &mut data.debts,
        &DebtFormInput {
            debt: DebtInput {
                name: "Example Card".to_owned(),
                period: None,
                ..DebtInput::example()
            },
            ..DebtFormInput::default()
        },
    )
    .unwrap();
    assert_eq!(created.category(), DebtCategory::Other);
    assert_eq!(created.house_id(), None);
}

// REQ-2: category and link rules

#[test]
fn test_csd020_ac_16_1_a_forbidden_category_or_link_is_rejected() {
    let mut data = ProjectData::default();
    let house = add_house(&mut data, "Example House", &[]);
    let sold = add_house(&mut data, "Example Guesthouse", &[]);
    save(
        &mut data,
        sold,
        "Example Guesthouse",
        ("10/06/2026", "9000.00"),
        &links(&[], false),
    )
    .unwrap();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    link(&mut data, loan, "Loan", Some(house)).unwrap();
    let before = data.clone();
    assert_eq!(
        code(link(&mut data, loan, "Savings", None)),
        "DEBT_CATEGORY_INVALID"
    );
    assert_eq!(
        code(link(&mut data, loan, "Other", Some(house))),
        "DEBT_LINK_CATEGORY_INVALID"
    );
    let ghost = add_house(&mut data, "Example Ghost", &[]);
    data.houses.delete_house(ghost).unwrap();
    let before_ghost = data.clone();
    assert_eq!(
        code(link(&mut data, loan, "Loan", Some(ghost))),
        "HOUSE_NOT_FOUND"
    );
    assert_eq!(data, before_ghost);
    assert_eq!(before.debts, data.debts);
}

#[test]
fn test_csd026_ac_1_1_sell_with_two_outcomes() {
    let (mut data, house, mortgage, loan) = house_with_two_debts();
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid"), (loan, "Cancelled")], false),
    )
    .unwrap();
    assert_eq!(
        settlement_of(&data, mortgage),
        Some((Outcome::Repaid, "190000.00".to_owned()))
    );
    assert_eq!(
        settlement_of(&data, loan),
        Some((Outcome::Cancelled, "10000.00".to_owned()))
    );
    assert!(!data.houses.get(house).unwrap().is_held());
}

#[test]
fn test_csd026_ac_1_2_a_missing_choice_saves_nothing() {
    let (mut data, house, mortgage, _loan) = house_with_two_debts();
    let before = data.clone();
    let result = save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid")], false),
    );
    assert_eq!(code(result), "HOUSE_SETTLEMENT_REQUIRED");
    assert_eq!(data, before);
}

#[test]
fn test_csd026_ac_1_3_a_choice_for_a_debt_that_needs_none_is_rejected() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    let house = add_house(&mut data, "Example House", &[loan]);
    let before = data.clone();
    let result = save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Repaid")], false),
    );
    assert_eq!(code(result), "HOUSE_SETTLEMENT_INVALID");
    assert_eq!(data, before);
}

#[test]
fn test_csd026_ac_1_4_a_house_without_open_debts_is_sold_directly() {
    let mut data = ProjectData::default();
    let house = add_house(&mut data, "Example House", &[]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[], false),
    )
    .unwrap();
    assert!(!data.houses.get(house).unwrap().is_held());
}

#[test]
fn test_csd026_ac_2_1_which_debts_need_a_choice() {
    type Case<'a> = (&'a [(&'a str, &'a str)], Option<&'a str>);
    let cases: [Case; 4] = [
        (
            &[("2026-02", "5000.00"), ("2026-05", "4000.00")],
            Some("4000.00"),
        ),
        (&[("2026-06", "3500.00")], Some("3500.00")),
        (&[], None),
        (&[("2026-04", "0.00")], None),
    ];
    for (statements, expected) in cases {
        let mut data = ProjectData::default();
        let loan = debt(&mut data, "Example Loan", "Monthly");
        for (at, balance) in statements {
            statement(&mut data, loan, at, balance, "");
        }
        let house = add_house(&mut data, "Example House", &[loan]);
        let open = linking::open_debts(&data.debts, house, "10/06/2026").unwrap();
        assert_eq!(
            open.first().map(|row| row.amount.to_string()).as_deref(),
            expected
        );
    }
}

#[test]
fn test_csd026_ac_2_2_a_statement_after_the_sale_period_blocks_the_sale() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, loan, "2026-04", "4000.00", "");
    statement(&mut data, loan, "2026-08", "3000.00", "");
    let house = add_house(&mut data, "Example House", &[loan]);
    let before = data.clone();
    let result = save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Repaid")], false),
    );
    assert_eq!(code(result), "DEBT_STATEMENT_AFTER_SALE");
    assert_eq!(data, before);
}

// REQ-5: the settlement

#[test]
fn test_csd026_ac_3_1_the_settlement_statement() {
    let (mut data, house, mortgage, loan) = house_with_two_debts();
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid"), (loan, "Repaid")], false),
    )
    .unwrap();
    assert_eq!(
        balance_of(&data, mortgage, "2026-06"),
        Some((
            "0.00".to_owned(),
            "Repaid on sale of Example House".to_owned()
        ))
    );
    assert_eq!(
        data.debts.overview().debts[1]
            .latest_balance
            .map(|b| b.to_string()),
        Some("0.00".to_owned())
    );
}

#[test]
fn test_csd026_ac_3_2_a_statement_in_the_sale_period_stays() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, loan, "2026-06", "3500.00", "Mid-June");
    let house = add_house(&mut data, "Example House", &[loan]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Cancelled")], false),
    )
    .unwrap();
    assert_eq!(
        statements_of(&data, loan, "2026-06"),
        vec![
            (
                "0.00".to_owned(),
                "Cancelled on sale of Example House".to_owned(),
                true
            ),
            ("3500.00".to_owned(), "Mid-June".to_owned(), false),
        ]
    );
    assert_eq!(
        settlement_of(&data, loan),
        Some((Outcome::Cancelled, "3500.00".to_owned()))
    );
    assert_eq!(
        data.debts.overview().debts[0]
            .latest_balance
            .map(|b| b.to_string()),
        Some("0.00".to_owned())
    );
}

#[test]
fn test_csd026_ac_3_3_a_yearly_debt_gets_a_second_statement_in_the_sale_year() {
    let mut data = ProjectData::default();
    let mortgage = debt(&mut data, "Example Mortgage", "Yearly");
    statement(&mut data, mortgage, "2025", "200000.00", "");
    statement(&mut data, mortgage, "2026", "150000.00", "");
    let house = add_house(&mut data, "Example House", &[mortgage]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid")], false),
    )
    .unwrap();
    let rows = statements_of(&data, mortgage, "2026");
    assert_eq!(rows.len(), 2);
    assert!(rows[0].2 && rows[0].0 == "0.00");
    assert!(!rows[1].2 && rows[1].0 == "150000.00");
    assert_eq!(
        settlement_of(&data, mortgage),
        Some((Outcome::Repaid, "150000.00".to_owned()))
    );
}

// REQ-6: undo

#[test]
fn test_csd026_ac_4_1_undo_removes_only_the_settlement_statement() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, loan, "2026-06", "3500.00", "Mid-June");
    let house = add_house(&mut data, "Example House", &[loan]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Cancelled")], false),
    )
    .unwrap();
    save(
        &mut data,
        house,
        "Example House",
        ("", ""),
        &links(&[], true),
    )
    .unwrap();
    assert!(data.houses.get(house).unwrap().is_held());
    assert_eq!(settlement_of(&data, loan), None);
    assert_eq!(data.debts.house_of(loan), Some(house));
    assert_eq!(
        statements_of(&data, loan, "2026-06"),
        vec![("3500.00".to_owned(), "Mid-June".to_owned(), false)]
    );
}

#[test]
fn test_csd026_ac_4_2_undo_without_confirmation() {
    let (mut data, house, mortgage, loan) = house_with_two_debts();
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid"), (loan, "Repaid")], false),
    )
    .unwrap();
    let before = data.clone();
    let result = save(
        &mut data,
        house,
        "Example House",
        ("", ""),
        &links(&[], false),
    );
    assert_eq!(code(result), "HOUSE_SALE_UNDO_UNCONFIRMED");
    assert_eq!(data, before);
}

// REQ-7, REQ-8: locks

fn sold_house() -> (ProjectData, HouseId, DebtId) {
    let mut data = ProjectData::default();
    let mortgage = debt(&mut data, "Example Mortgage", "Monthly");
    statement(&mut data, mortgage, "2026-03", "190000.00", "");
    let house = add_house(&mut data, "Example House", &[mortgage]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid")], false),
    )
    .unwrap();
    (data, house, mortgage)
}

#[test]
fn test_csd026_ac_5_1_the_sell_date_is_locked() {
    let (mut data, house, _mortgage) = sold_house();
    let result = save(
        &mut data,
        house,
        "Example House",
        ("11/06/2026", "300000.00"),
        &links(&[], false),
    );
    assert_eq!(code(result), "HOUSE_SELL_DATE_LOCKED");
}

#[test]
fn test_csd026_ac_5_2_the_sell_amount_can_change() {
    let (mut data, house, mortgage) = sold_house();
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "310000.00"),
        &links(&[], false),
    )
    .unwrap();
    assert_eq!(
        data.houses
            .get(house)
            .unwrap()
            .sale
            .unwrap()
            .amount
            .value()
            .to_string(),
        "310000.00"
    );
    assert!(settlement_of(&data, mortgage).is_some());
}

#[test]
fn test_csd026_ac_6_1_a_settled_debt_is_locked() {
    let (mut data, house, mortgage) = sold_house();
    let add = data.debts.add_statement(
        mortgage,
        parse_period("2026-07").unwrap(),
        DebtBalance::parse("0.00").unwrap(),
        Note::default(),
    );
    assert_eq!(add.unwrap_err().code(), "DEBT_SETTLED_LOCKED");
    let edit = data.debts.update_statement(
        mortgage,
        parse_period("2026-06").unwrap(),
        parse_period("2026-06").unwrap(),
        DebtBalance::parse("5.00").unwrap(),
        Note::default(),
    );
    assert_eq!(edit.unwrap_err().code(), "DEBT_SETTLED_LOCKED");
    let delete = data
        .debts
        .delete_statement(mortgage, parse_period("2026-06").unwrap());
    assert_eq!(delete.unwrap_err().code(), "DEBT_SETTLED_LOCKED");
    let _ = house;
}

#[test]
fn test_csd026_ac_6_2_earlier_statements_stay_editable() {
    let (mut data, _house, mortgage) = sold_house();
    data.debts
        .update_statement(
            mortgage,
            parse_period("2026-03").unwrap(),
            parse_period("2026-03").unwrap(),
            DebtBalance::parse("189000.00").unwrap(),
            Note::default(),
        )
        .unwrap();
    assert_eq!(
        settlement_of(&data, mortgage),
        Some((Outcome::Repaid, "190000.00".to_owned()))
    );
}

// REQ-9: deleting

#[test]
fn test_csd026_ac_7_1_a_house_with_linked_debts_cannot_be_deleted() {
    let (mut data, house, _mortgage, _loan) = house_with_two_debts();
    let result = linking::delete_house(&mut data.houses, &data.debts, house);
    assert_eq!(result.unwrap_err().code(), "HOUSE_HAS_LINKED_DEBTS");
    assert!(data.houses.get(house).is_some());
}

#[test]
fn test_csd026_ac_7_2_deleting_a_settled_debt_removes_its_settlement() {
    let (mut data, house, mortgage) = sold_house();
    data.debts.delete_debt(mortgage).unwrap();
    assert_eq!(data.debts.debts().len(), 0);
    assert!(!data.houses.get(house).unwrap().is_held());
}

// REQ-10: net worth and total debt

#[test]
fn test_csd026_ac_8_1_both_outcomes_drop_to_zero() {
    for outcome in ["Repaid", "Cancelled"] {
        let mut data = ProjectData::default();
        let mortgage = debt(&mut data, "Example Mortgage", "Monthly");
        statement(&mut data, mortgage, "2026-03", "190000.00", "");
        let house = add_house(&mut data, "Example House", &[mortgage]);
        data.houses
            .add_valuation(
                house,
                crate::domain::houses::parse_period("2026-03").unwrap(),
                HouseValue::parse("300000.00").unwrap(),
                Note::default(),
            )
            .unwrap();
        save(
            &mut data,
            house,
            "Example House",
            ("10/06/2026", "300000.00"),
            &links(&[(mortgage, outcome)], false),
        )
        .unwrap();
        assert_eq!(
            data.debts.overview().total.map(|t| t.to_string()),
            Some("0.00".to_owned())
        );
        let net = net_worth_insights(
            &data.houses,
            &data.investments,
            &data.bank_accounts,
            &data.debts,
            today(),
        );
        let row = net.years.iter().find(|row| row.year == 2026).unwrap();
        assert_eq!(row.debts, Money::ZERO);
        assert_eq!(row.houses, Money::ZERO);
        assert_eq!(row.net_worth, Money::ZERO);
    }
}

// REQ-11, REQ-12: wealth accumulation

fn repaid_2026(data: &ProjectData) -> Option<Money> {
    ratios(
        &RatioSources {
            income: &data.income,
            expenses: &data.expenses,
            houses: &data.houses,
            investments: &data.investments,
            bank_accounts: &data.bank_accounts,
            debts: &data.debts,
        },
        today(),
    )
    .years
    .into_iter()
    .find(|row| row.year == 2026)
    .and_then(|row| row.wealth_accumulation)
}

fn settle_mortgage(outcome: &str, first: &[(&str, &str)], sold_on: &str) -> ProjectData {
    let mut data = ProjectData::default();
    let mortgage = debt(&mut data, "Example Mortgage", "Monthly");
    for (at, balance) in first {
        statement(&mut data, mortgage, at, balance, "");
    }
    let house = add_house(&mut data, "Example House", &[mortgage]);
    save(
        &mut data,
        house,
        "Example House",
        (sold_on, "300000.00"),
        &links(&[(mortgage, outcome)], false),
    )
    .unwrap();
    data
}

#[test]
fn test_csd026_ac_9_1_a_repaid_debt_counts_in_full() {
    let data = settle_mortgage(
        "Repaid",
        &[("2025-12", "200000.00"), ("2026-03", "190000.00")],
        "10/06/2026",
    );
    assert_eq!(repaid_2026(&data), Some(dec("200000.00")));
}

#[test]
fn test_csd026_ac_10_1_a_cancelled_debt_is_taken_out_of_the_repaid_amount() {
    let data = settle_mortgage(
        "Cancelled",
        &[("2025-12", "200000.00"), ("2026-03", "190000.00")],
        "10/06/2026",
    );
    assert_eq!(repaid_2026(&data), Some(dec("10000.00")));
}

#[test]
fn test_csd026_ac_10_2_a_debt_cancelled_in_the_year_it_started_nets_to_zero() {
    let data = settle_mortgage("Cancelled", &[("2026-02", "5000.00")], "10/06/2026");
    assert_eq!(repaid_2026(&data), Some(dec("0.00")));
}

#[test]
fn test_csd026_ac_10_3_more_cancelled_than_repaid_is_shown_as_is() {
    let data = settle_mortgage(
        "Cancelled",
        &[("2025-12", "200000.00"), ("2026-02", "200000.00")],
        "10/06/2026",
    );
    assert_eq!(repaid_2026(&data), Some(dec("0.00")));
    let grown = settle_mortgage(
        "Cancelled",
        &[("2025-12", "100000.00"), ("2026-02", "150000.00")],
        "10/06/2026",
    );
    assert_eq!(repaid_2026(&grown), Some(dec("-50000.00")));
}

// REQ-13, REQ-14: views

#[test]
fn test_csd026_ac_12_2_the_houses_view_lists_the_linked_debts() {
    let (mut data, house, mortgage, loan) = house_with_two_debts();
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(mortgage, "Repaid"), (loan, "Cancelled")], false),
    )
    .unwrap();
    let view = linking::houses_view(&data.houses, &data.debts, time::Date::MIN);
    let rows = &view.houses[0].linked_debts;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|row| row.debt_name == "Example Loan"
        && row.category == DebtCategory::Loan
        && row.latest_balance == Some(dec("0.00"))
        && row.settlement.as_ref().is_some_and(
            |s| s.outcome == Outcome::Cancelled && s.amount.value() == dec("10000.00")
        )));
}

#[test]
fn test_csd020_ac_30_1_the_debts_view_names_the_house() {
    let (data, _house, _mortgage, _loan) = house_with_two_debts();
    let view = linking::debts_view(&data.debts, &data.houses, time::Date::MIN);
    assert!(view
        .debts
        .iter()
        .all(|row| row.house_name.as_deref() == Some("Example House")));
}

// REQ-17: link a debt to a house that is already sold

/// "Example House" sold on 10/06/2026 and a mortgage with the given statements.
fn sold_house_and_mortgage(statements: &[(&str, &str)]) -> (ProjectData, HouseId, DebtId) {
    let mut data = ProjectData::default();
    let mortgage = debt(&mut data, "Example Mortgage", "Monthly");
    for (at, balance) in statements {
        statement(&mut data, mortgage, at, balance, "");
    }
    let house = add_house(&mut data, "Example House", &[]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[], false),
    )
    .unwrap();
    (data, house, mortgage)
}

#[test]
fn test_csd020_ac_17_1_link_a_mortgage_to_a_sold_house() {
    let (mut data, house, mortgage) = sold_house_and_mortgage(&[("2026-03", "190000.00")]);
    let open = linking::debt_open_balance(&data.houses, &data.debts, mortgage, house)
        .unwrap()
        .unwrap();
    assert_eq!(open.amount.to_string(), "190000.00");
    link_with(&mut data, mortgage, "Mortgage", Some(house), Some("Repaid")).unwrap();
    assert_eq!(data.debts.house_of(mortgage), Some(house));
    assert_eq!(
        settlement_of(&data, mortgage),
        Some((Outcome::Repaid, "190000.00".to_owned()))
    );
    assert_eq!(
        balance_of(&data, mortgage, "2026-06"),
        Some((
            "0.00".to_owned(),
            "Repaid on sale of Example House".to_owned()
        ))
    );
}

#[test]
fn test_csd020_ac_17_2_the_outcome_is_required() {
    let (mut data, house, mortgage) = sold_house_and_mortgage(&[("2026-03", "190000.00")]);
    let before = data.clone();
    assert_eq!(
        code(link(&mut data, mortgage, "Mortgage", Some(house))),
        "HOUSE_SETTLEMENT_REQUIRED"
    );
    assert_eq!(data, before);
}

#[test]
fn test_csd020_ac_17_3_a_debt_without_an_open_balance_links_directly() {
    let (mut data, house, loan) = sold_house_and_mortgage(&[]);
    assert!(
        linking::debt_open_balance(&data.houses, &data.debts, loan, house)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        code(link_with(
            &mut data,
            loan,
            "Loan",
            Some(house),
            Some("Repaid")
        )),
        "HOUSE_SETTLEMENT_INVALID"
    );
    link(&mut data, loan, "Loan", Some(house)).unwrap();
    assert_eq!(data.debts.house_of(loan), Some(house));
    assert_eq!(settlement_of(&data, loan), None);
}

#[test]
fn test_csd020_ac_17_4_a_statement_after_the_sale_blocks_the_link() {
    let (mut data, house, mortgage) =
        sold_house_and_mortgage(&[("2026-03", "190000.00"), ("2026-08", "180000.00")]);
    let before = data.clone();
    assert_eq!(
        code(link_with(
            &mut data,
            mortgage,
            "Mortgage",
            Some(house),
            Some("Repaid")
        )),
        "DEBT_STATEMENT_AFTER_SALE"
    );
    assert_eq!(data, before);
}

#[test]
fn test_csd020_ac_17_5_undoing_the_sale_later_undoes_the_settlement() {
    let (mut data, house, mortgage) = sold_house_and_mortgage(&[("2026-03", "190000.00")]);
    link_with(&mut data, mortgage, "Mortgage", Some(house), Some("Repaid")).unwrap();
    save(
        &mut data,
        house,
        "Example House",
        ("", ""),
        &links(&[], true),
    )
    .unwrap();
    assert_eq!(settlement_of(&data, mortgage), None);
    assert_eq!(data.debts.house_of(mortgage), Some(house));
    assert_eq!(balance_of(&data, mortgage, "2026-06"), None);
}

#[test]
fn test_csd020_ac_15_6_a_scholarship_cannot_be_linked() {
    let mut data = ProjectData::default();
    let house = add_house(&mut data, "Example House", &[]);
    let study = debt(&mut data, "Example Study Debt", "Yearly");
    link(&mut data, study, "Scholarship", None).unwrap();
    assert_eq!(category_of(&data, study), DebtCategory::Scholarship);
    assert_eq!(data.debts.house_of(study), None);
    assert_eq!(
        code(link(&mut data, study, "Scholarship", Some(house))),
        "DEBT_LINK_CATEGORY_INVALID"
    );
}

#[test]
fn test_csd020_ac_15_6_changing_a_linked_loan_to_scholarship_removes_the_link() {
    let (mut data, _house, _mortgage, loan) = house_with_two_debts();
    link(&mut data, loan, "Scholarship", None).unwrap();
    assert_eq!(category_of(&data, loan), DebtCategory::Scholarship);
    assert_eq!(data.debts.house_of(loan), None);
}

// REQ-8, REQ-18: the settlement statement

#[test]
fn test_csd026_ac_3_4_the_settlement_statement_cannot_be_deleted() {
    let (mut data, _house, mortgage) = sold_house();
    assert_eq!(
        data.debts
            .delete_statement(mortgage, parse_period("2026-06").unwrap())
            .unwrap_err()
            .code(),
        "DEBT_SETTLED_LOCKED"
    );
    assert_eq!(statements_of(&data, mortgage, "2026-06").len(), 1);
}

#[test]
fn test_csd026_ac_14_1_both_rows_show_and_are_locked() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, loan, "2026-05", "4000.00", "");
    statement(&mut data, loan, "2026-06", "3500.00", "Mid-June");
    let house = add_house(&mut data, "Example House", &[loan]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Cancelled")], false),
    )
    .unwrap();
    let rows: Vec<_> = data
        .debts
        .all_statements()
        .into_iter()
        .map(|(_, s)| {
            (
                s.period.to_string(),
                s.is_settlement(),
                data.debts.statement_locked(s),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            ("2026-06".to_owned(), true, true),
            ("2026-06".to_owned(), false, false),
            ("2026-05".to_owned(), false, false),
        ]
    );
}

#[test]
fn test_csd026_ac_14_2_the_change_of_the_settlement_statement() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, loan, "2026-05", "4000.00", "");
    statement(&mut data, loan, "2026-06", "3500.00", "");
    let house = add_house(&mut data, "Example House", &[loan]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Cancelled")], false),
    )
    .unwrap();
    let changes: Vec<_> = data
        .debts
        .all_statements()
        .into_iter()
        .map(|(_, s)| data.debts.change(s).map(|c| c.to_string()))
        .collect();
    assert_eq!(
        changes,
        vec![
            Some("3500.00".to_owned()),
            Some("500.00".to_owned()),
            Some("0.00".to_owned())
        ]
    );
}

#[test]
fn test_csd026_ac_6_3_the_regular_statement_of_the_settlement_period_stays_editable() {
    let mut data = ProjectData::default();
    let loan = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, loan, "2026-06", "3500.00", "Mid-June");
    let house = add_house(&mut data, "Example House", &[loan]);
    save(
        &mut data,
        house,
        "Example House",
        ("10/06/2026", "300000.00"),
        &links(&[(loan, "Cancelled")], false),
    )
    .unwrap();
    data.debts
        .update_statement(
            loan,
            parse_period("2026-06").unwrap(),
            parse_period("2026-06").unwrap(),
            DebtBalance::parse("3400.00").unwrap(),
            Note::default(),
        )
        .unwrap();
    let rows = statements_of(&data, loan, "2026-06");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "0.00");
    assert!(rows[0].2);
    assert_eq!(rows[1].0, "3400.00");
    assert_eq!(
        settlement_of(&data, loan),
        Some((Outcome::Cancelled, "3500.00".to_owned()))
    );
    data.debts
        .delete_statement(loan, parse_period("2026-06").unwrap())
        .unwrap();
    assert_eq!(statements_of(&data, loan, "2026-06").len(), 1);
    assert_eq!(
        data.debts
            .delete_statement(loan, parse_period("2026-06").unwrap())
            .unwrap_err()
            .code(),
        "DEBT_SETTLED_LOCKED"
    );
}

// REQ-33: the file

fn debts_json(data: &ProjectData) -> serde_json::Value {
    serde_json::to_value(&data.debts).unwrap()
}

fn links_valid(data: &ProjectData, debts: serde_json::Value) -> Result<(), &'static str> {
    let debts: crate::domain::Debts = serde_json::from_value(debts).unwrap();
    debts
        .validate_links(&data.houses)
        .map_err(|error| error.code())
}

#[test]
fn test_csd020_ac_33_1_a_statement_keeps_its_boolean_settlement_key_on_the_wire() {
    let (data, _house, mortgage) = sold_house();
    let json = debts_json(&data);
    let statements = json["statements"].as_array().unwrap();
    let settlement: Vec<bool> = statements
        .iter()
        .map(|s| s.get("settlement") == Some(&serde_json::json!(true)))
        .collect();
    assert_eq!(settlement, [false, true]);
    assert!(statements[0].get("settlement").is_none());
    assert!(statements[0].get("kind").is_none());
    assert!(links_valid(&data, json).is_ok());
    assert!(settlement_of(&data, mortgage).is_some());
}

#[test]
fn test_csd020_ac_33_2_a_settlement_statement_without_a_settlement_is_invalid() {
    let (data, _house, _mortgage) = sold_house();
    let mut json = debts_json(&data);
    json["debts"][0]
        .as_object_mut()
        .unwrap()
        .remove("settlement");
    assert_eq!(links_valid(&data, json), Err("DEBT_DATA_INVALID"));
}

#[test]
fn test_csd020_ac_33_2_a_settlement_without_a_settlement_statement_is_invalid() {
    let (data, _house, _mortgage) = sold_house();
    let mut json = debts_json(&data);
    json["statements"][1]
        .as_object_mut()
        .unwrap()
        .remove("settlement");
    assert_eq!(links_valid(&data, json), Err("DEBT_DATA_INVALID"));
}

// A settlement and its statement only come to be together (CSD-026 REQ-3,
// REQ-6; CSD-020 REQ-33): `Debts::settle` is the only way to make either, and
// it takes the date and the period from the sold house itself.

/// The sold house of `sold_house_and_mortgage` with the mortgage linked to it
/// by the lowest-level calls, not yet settled.
fn linked_unsettled() -> (ProjectData, HouseId, DebtId) {
    let (mut data, house, mortgage) = sold_house_and_mortgage(&[("2026-03", "190000.00")]);
    data.debts
        .set_category(mortgage, DebtCategory::Mortgage)
        .unwrap();
    data.debts.set_house(mortgage, Some(house)).unwrap();
    (data, house, mortgage)
}

#[test]
fn test_csd026_ac_3_1_settle_takes_the_date_and_the_period_from_the_sold_house() {
    let (mut data, house, mortgage) = linked_unsettled();
    let sold = data.houses.get(house).unwrap().clone();
    data.debts.settle(mortgage, Outcome::Repaid, &sold).unwrap();
    let settlement = data.debts.get(mortgage).unwrap().settlement().unwrap();
    assert_eq!(Some(settlement.date), sold.sale.map(|sale| sale.date));
    assert_eq!(settlement.amount.value().to_string(), "190000.00");
    assert_eq!(
        statements_of(&data, mortgage, "2026-06"),
        [(
            "0.00".to_owned(),
            "Repaid on sale of Example House".to_owned(),
            true
        )]
    );
    assert!(data.debts.validate_links(&data.houses).is_ok());
}

#[test]
fn test_csd026_ac_3_1_a_debt_is_settled_once_and_gets_one_settlement_statement() {
    let (mut data, house, mortgage) = linked_unsettled();
    let sold = data.houses.get(house).unwrap().clone();
    data.debts.settle(mortgage, Outcome::Repaid, &sold).unwrap();
    let again = data.debts.settle(mortgage, Outcome::Cancelled, &sold);
    assert_eq!(again.unwrap_err().code(), "HOUSE_SETTLEMENT_INVALID");
    assert_eq!(statements_of(&data, mortgage, "2026-06").len(), 1);
    assert_eq!(
        settlement_of(&data, mortgage),
        Some((Outcome::Repaid, "190000.00".to_owned()))
    );
}

#[test]
fn test_csd026_ac_3_1_only_a_debt_linked_to_a_sold_house_is_settled() {
    let (mut data, house, mortgage) = sold_house_and_mortgage(&[("2026-03", "190000.00")]);
    let sold = data.houses.get(house).unwrap().clone();
    // Not linked to the house.
    let unlinked = data.debts.settle(mortgage, Outcome::Repaid, &sold);
    assert_eq!(unlinked.unwrap_err().code(), "HOUSE_SETTLEMENT_INVALID");
    // Linked, but the house is held.
    let held = add_house(&mut data, "Held House", &[]);
    data.debts
        .set_category(mortgage, DebtCategory::Mortgage)
        .unwrap();
    data.debts.set_house(mortgage, Some(held)).unwrap();
    let held_house = data.houses.get(held).unwrap().clone();
    let result = data.debts.settle(mortgage, Outcome::Repaid, &held_house);
    assert_eq!(result.unwrap_err().code(), "HOUSE_SETTLEMENT_INVALID");
    assert!(data.debts.get(mortgage).unwrap().settlement().is_none());
    assert!(data
        .debts
        .all_statements()
        .iter()
        .all(|(_, s)| !s.is_settlement()));
}

#[test]
fn test_csd020_ac_15_6_the_link_itself_refuses_a_debt_that_is_not_a_mortgage_or_a_loan() {
    let (mut data, house, mortgage) = sold_house_and_mortgage(&[("2026-03", "190000.00")]);
    let result = data.debts.set_house(mortgage, Some(house));
    assert_eq!(result.unwrap_err().code(), "DEBT_LINK_CATEGORY_INVALID");
    assert_eq!(data.debts.house_of(mortgage), None);
}

/// The `active` flag of each row of both views on `today`.
fn active_on_date(data: &ProjectData, today: time::Date) -> (Vec<bool>, Vec<bool>) {
    let debts = linking::debts_view(&data.debts, &data.houses, today);
    let houses = linking::houses_view(&data.houses, &data.debts, today);
    (
        debts.debts.iter().map(|row| row.active).collect(),
        houses.houses.iter().map(|row| row.active).collect(),
    )
}

#[test]
fn test_csd011_ac_37_1_a_debt_without_a_closing_is_inactive_at_a_zero_balance() {
    let mut data = ProjectData::default();
    let owed = debt(&mut data, "Example Loan", "Monthly");
    statement(&mut data, owed, "2026-03", "100.00", "");
    let paid = debt(&mut data, "Example Card", "Monthly");
    statement(&mut data, paid, "2026-03", "0.00", "");
    debt(&mut data, "Example New Loan", "Monthly");
    let view = linking::debts_view(
        &data.debts,
        &data.houses,
        time::Date::from_calendar_date(2026, time::Month::September, 15).unwrap(),
    );
    for row in view.debts {
        let inactive = row.summary.debt.id == paid;
        assert_eq!(row.active, !inactive, "{}", row.summary.debt.name);
    }
}

#[test]
fn test_csd011_ac_37_1_and_csd015_ac_31_1_a_closing_and_a_sale_count_from_their_date() {
    let (data, _house, _mortgage) = sold_house();
    let day = |day| time::Date::from_calendar_date(2026, time::Month::June, day).unwrap();
    assert_eq!(active_on_date(&data, day(9)), (vec![true], vec![true]));
    assert_eq!(active_on_date(&data, day(10)), (vec![false], vec![false]));
}
