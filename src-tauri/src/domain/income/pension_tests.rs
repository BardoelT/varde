use rust_decimal::Decimal;

use super::{what_if, yearly_rows, PensionSavingInput, YearRow};
use crate::domain::error::DomainError;
use crate::domain::household::{person_view, ItemKey, ItemKind, Owner, PersonId};
use crate::domain::money::{Amounts, Currency, Money};
use crate::domain::project_data::ProjectData;
use crate::domain::{JobInput, Year};

fn money(text: &str) -> Money {
    Money::parse(text).unwrap()
}

/// A project with the adult "Me" and one more adult per further gross.
fn project(year: &str, grosses: &[&str]) -> (ProjectData, Vec<PersonId>) {
    let mut data = ProjectData::default();
    let mut people = vec![data.household.people()[0].id];
    for index in 1..grosses.len() {
        people.push(
            data.household
                .add_person(&format!("Person {index}"), "adult")
                .unwrap()
                .id,
        );
    }
    for (person, gross) in people.iter().zip(grosses) {
        let job = data
            .income
            .create_job(&JobInput {
                employer: "Example Employer".to_owned(),
                start_date: Some("01/01/2019".to_owned()),
                period: Some("yearly".to_owned()),
                ..JobInput::default()
            })
            .unwrap();
        data.income
            .add_statement(
                job.id,
                Year::parse(year).unwrap(),
                Amounts::parse(gross, "0", "0").unwrap(),
            )
            .unwrap();
        data.household
            .set_owners(
                ItemKey::new(ItemKind::Job, job.id),
                &[Owner {
                    person: *person,
                    share: Decimal::new(10_000, 2),
                }],
            )
            .unwrap();
    }
    (data, people)
}

fn save(data: &mut ProjectData, person: PersonId, on: &str, saved: &str) {
    data.income
        .add_pension_saving(&input(person, on, saved))
        .unwrap();
}

fn input(person: PersonId, date: &str, amount: &str) -> PensionSavingInput {
    PensionSavingInput {
        person,
        date: date.to_owned(),
        amount: amount.to_owned(),
        note: String::new(),
    }
}

fn row(rows: &[YearRow], year: i32) -> &YearRow {
    rows.iter().find(|row| row.totals.year == year).unwrap()
}

#[test]
fn test_csd040_ac_2_1_faulty_input_is_refused() {
    let (mut data, people) = project("2026", &["50000.00"]);
    for amount in ["0.00", "-5.00", "abc"] {
        assert_eq!(
            data.income
                .add_pension_saving(&input(people[0], "15/03/2026", amount)),
            Err(DomainError::PensionSavingAmountInvalid)
        );
    }
    assert_eq!(
        data.income
            .add_pension_saving(&input(people[0], "31/02/2026", "1")),
        Err(DomainError::PensionSavingDateInvalid)
    );
    assert_eq!(data.income.pension_savings().len(), 0);
}

#[test]
fn test_csd040_ac_4_1_a_person_with_a_saving_stays() {
    let (mut data, _) = project("2026", &["50000.00"]);
    let sam = data.household.add_person("Sam", "adult").unwrap().id;
    save(&mut data, sam, "15/03/2026", "100");
    let index = data.item_index();
    assert_eq!(
        data.household.delete_person(sam, &index),
        Err(DomainError::PersonHasItems)
    );
    assert_eq!(
        data.household.update_person(sam, "Sam", "child", &index),
        Err(DomainError::PensionSavingOwnerNotAdult)
    );
}

#[test]
fn test_csd040_ac_6_1_tax_saved_and_room() {
    for (year, saved, tax_saved, room, rate) in [
        ("2026", "0", "0.00", "11117.00", "37.56"),
        ("2026", "5000", "1878.00", "6117.00", "37.56"),
        ("2026", "15000", "5563.72", "35000.00", "35.75"),
        ("2026", "60000", "18076.22", "0.00", "35.75"),
        ("2019", "0", "0.00", "29616.00", "38.10"),
    ] {
        let (mut data, people) = project(year, &["50000.00"]);
        if saved != "0" {
            save(&mut data, people[0], &format!("15/03/{year}"), saved);
        }
        let rows = yearly_rows(&data, None, 2026);
        let found = &rows[0];
        assert_eq!(found.tax_saved, Some(money(tax_saved)), "{year} {saved}");
        assert_eq!(found.room_amount, Some(money(room)), "{year} {saved}");
        assert_eq!(found.room_rate.unwrap().to_string(), rate);
        assert_eq!(found.people.len(), 0);
    }
}

#[test]
fn test_csd040_ac_7_2_a_saving_without_income_has_a_row() {
    let (mut data, people) = project("2026", &["50000.00"]);
    save(&mut data, people[0], "15/03/2025", "1000");
    let rows = yearly_rows(&data, None, 2026);
    let found = row(&rows, 2025);
    assert_eq!(found.pension_saved, money("1000"));
    assert_eq!(found.tax_saved, Some(Money::ZERO));
    assert_eq!(found.room_amount, Some(Money::ZERO));
    assert!(!found.current);
    assert!(row(&rows, 2026).current);
}

#[test]
fn test_csd040_ac_8_1_a_year_without_rates() {
    let (data, _) = project("2018", &["50000.00"]);
    let rows = yearly_rows(&data, None, 2026);
    assert!(rows[0].tax_shown);
    assert_eq!(rows[0].tax_saved, None);
    assert_eq!(rows[0].room_amount, None);
    assert_eq!(rows[0].totals.total_gross, money("50000"));
}

#[test]
fn test_csd040_ac_9_1_a_household_row_with_a_row_per_adult() {
    let (mut data, people) = project("2026", &["50000.00", "50000.00"]);
    save(&mut data, people[0], "15/03/2026", "2000");
    save(&mut data, people[1], "15/03/2026", "5000");
    let rows = yearly_rows(&data, None, 2026);
    assert_eq!(rows[0].pension_saved, money("7000"));
    assert_eq!(rows[0].tax_saved, Some(money("2629.20")));
    assert_eq!(rows[0].room_amount, None);
    assert_eq!(rows[0].totals.total_gross, money("100000"));
    let own: Vec<_> = rows[0]
        .people
        .iter()
        .map(|p| (p.tax_saved, p.room_amount))
        .collect();
    assert_eq!(
        own,
        vec![
            (Some(money("751.20")), Some(money("9117"))),
            (Some(money("1878")), Some(money("6117"))),
        ]
    );
}

#[test]
fn test_csd040_ac_9_3_one_person_selected() {
    let (mut data, people) = project("2026", &["50000.00", "50000.00"]);
    save(&mut data, people[0], "15/03/2026", "2000");
    save(&mut data, people[1], "15/03/2026", "5000");
    let view = person_view(&data, people[1]).unwrap();
    assert_eq!(view.income.pension_savings().len(), 1);
    let rows = yearly_rows(&view, Some(people[1]), 2026);
    assert_eq!(rows[0].pension_saved, money("5000"));
    assert_eq!(rows[0].room_amount, Some(money("6117")));
    assert_eq!(rows[0].people.len(), 0);
}

#[test]
fn test_csd040_ac_10_1_what_an_extra_saving_costs() {
    for (saved, extra, saves, costs) in [
        ("0", "5000", "1878.00", "3122.00"),
        ("5000", "10000", "3685.72", "6314.28"),
    ] {
        let (mut data, people) = project("2026", &["50000.00"]);
        if saved != "0" {
            save(&mut data, people[0], "15/03/2026", saved);
        }
        let answer = what_if(&data, 2026, people[0], money(extra)).unwrap();
        assert_eq!(answer.saves, money(saves));
        assert_eq!(answer.costs, money(costs));
    }
}

#[test]
fn test_csd040_ac_11_1_no_tax_figures_outside_euros() {
    let (mut data, people) = project("2026", &["50000.00"]);
    data.settings.currency = Currency::Usd;
    let rows = yearly_rows(&data, None, 2026);
    assert!(!rows[0].tax_shown);
    assert_eq!(rows[0].tax_saved, None);
    assert_eq!(
        what_if(&data, 2026, people[0], money("1")),
        Err(DomainError::PensionRatesUnavailable)
    );
}
