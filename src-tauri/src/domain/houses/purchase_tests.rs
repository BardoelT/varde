//! Tests for CSD-019: the purchase and sale of a house.
use crate::domain::YearMonth;

use super::*;
fn today() -> YearMonth {
    YearMonth::parse("2026-10").unwrap()
}

fn period(text: &str) -> Period {
    parse_period(text).unwrap()
}

/// Input with a purchase and, when `sell_date` is not empty, a sale; an empty
/// text means "not typed".
fn input(name: &str, kind: &str, bought: (&str, &str), sold: (&str, &str)) -> HouseInput {
    let text = |value: &str| Some(value.to_owned());
    HouseInput {
        note: None,
        name: name.to_owned(),
        period: text(kind),
        purchase_date: text(bought.0),
        purchase_amount: text(bought.1),
        sell_date: text(sold.0),
        sell_amount: text(sold.1),
    }
}

fn create(houses: &mut Houses, bought: (&str, &str), sold: (&str, &str)) -> HouseId {
    houses
        .create_house(&input("Example House", "Monthly", bought, sold))
        .unwrap()
        .id
}

fn held(houses: &mut Houses, kind: &str, purchase: &str) -> HouseId {
    houses
        .create_house(&input(
            "Example House",
            kind,
            (purchase, "250000.00"),
            ("", ""),
        ))
        .unwrap()
        .id
}

fn add(houses: &mut Houses, id: HouseId, at: &str, amount: &str) -> Result<(), DomainError> {
    houses
        .add_valuation(
            id,
            period(at),
            HouseValue::parse(amount).unwrap(),
            Note::default(),
        )
        .map(|_| ())
}

fn code<T>(result: Result<T, DomainError>) -> &'static str {
    result.err().map_or("OK", |error| error.code())
}

fn house(houses: &Houses, id: HouseId) -> House {
    houses
        .houses()
        .into_iter()
        .find(|house| house.id == id)
        .unwrap()
        .clone()
}

/// The closing value and change of `year` in the yearly values, as text.
fn yearly(houses: &Houses, year: i32) -> Option<(String, String)> {
    houses
        .yearly_values()
        .into_iter()
        .find(|row| row.year == year)
        .map(|row| {
            (
                row.closing_value.to_string(),
                row.change
                    .map_or_else(|| "none".to_owned(), |c| c.to_string()),
            )
        })
}

fn pair(closing: &str, change: &str) -> (String, String) {
    (closing.to_owned(), change.to_owned())
}

// REQ-1

#[test]
fn test_csd019_ac_1_1_a_house_with_a_purchase() {
    let mut houses = Houses::default();
    let id = create(&mut houses, ("15/03/2024", "250000.00"), ("", ""));
    let created = house(&houses, id);
    assert_eq!(
        serde_json::to_value(created.purchase_date).unwrap(),
        "2024-03-15"
    );
    assert_eq!(created.purchase_amount.value().to_string(), "250000.00");
    assert!(created.is_held());
    assert_eq!(created.sale, None);
}

#[test]
fn test_csd019_ac_1_2_a_missing_purchase_field_is_rejected() {
    for (date, amount, expected) in [
        ("", "250000.00", "HOUSE_PURCHASE_DATE_REQUIRED"),
        ("15/03/2024", "", "HOUSE_PURCHASE_AMOUNT_REQUIRED"),
    ] {
        let mut houses = Houses::default();
        let result =
            houses.create_house(&input("Example House", "Monthly", (date, amount), ("", "")));
        assert_eq!(code(result), expected);
        assert_eq!(houses.houses().len(), 0);
    }
}

// REQ-2

#[test]
fn test_csd019_ac_2_1_sell_a_house() {
    let mut houses = Houses::default();
    let id = create(&mut houses, ("15/03/2024", "250000.00"), ("", ""));
    houses
        .update_house(
            id,
            &input(
                "Example House",
                "Monthly",
                ("15/03/2024", "250000.00"),
                ("10/06/2026", "300000.00"),
            ),
        )
        .unwrap();
    let sold = house(&houses, id);
    assert!(!sold.is_held());
    let sale = sold.sale.unwrap();
    assert_eq!(serde_json::to_value(sale.date).unwrap(), "2026-06-10");
    assert_eq!(sale.amount.value().to_string(), "300000.00");
}

#[test]
fn test_csd019_ac_2_2_undo_a_sale() {
    let mut houses = Houses::default();
    let id = create(
        &mut houses,
        ("15/03/2024", "250000.00"),
        ("10/06/2026", "300000.00"),
    );
    houses
        .update_house(
            id,
            &input(
                "Example House",
                "Monthly",
                ("15/03/2024", "250000.00"),
                ("", ""),
            ),
        )
        .unwrap();
    let held = house(&houses, id);
    assert!(held.is_held());
    assert_eq!(held.sale, None);
}

#[test]
fn test_csd019_ac_2_3_a_sale_on_the_day_of_purchase_is_allowed() {
    let mut houses = Houses::default();
    let result = houses.create_house(&input(
        "Example Cabin",
        "Monthly",
        ("01/09/2026", "10000.00"),
        ("01/09/2026", "9500.00"),
    ));
    assert_eq!(code(result), "OK");
}

// REQ-3

#[test]
fn test_csd019_ac_3_1_invalid_dates_are_rejected() {
    for (purchase, sell, sell_amount, expected) in [
        ("31/02/2024", "", "", "HOUSE_DATE_INVALID"),
        ("2024-03-15", "", "", "HOUSE_DATE_INVALID"),
        (
            "15/03/2024",
            "14/03/2024",
            "1000.00",
            "HOUSE_SELL_BEFORE_PURCHASE",
        ),
    ] {
        let mut houses = Houses::default();
        let result = houses.create_house(&input(
            "Example House",
            "Monthly",
            (purchase, "250000.00"),
            (sell, sell_amount),
        ));
        assert_eq!(code(result), expected, "{purchase} {sell}");
        assert_eq!(houses.houses().len(), 0);
    }
}

#[test]
fn test_csd019_ac_3_2_a_future_date_is_accepted() {
    let mut houses = Houses::default();
    held(&mut houses, "Monthly", "15/03/2040");
    assert_eq!(houses.houses().len(), 1);
    assert_eq!(houses.houses()[0].purchase_date.year(), 2040);
}

#[test]
fn test_csd019_ac_3_3_a_date_has_no_lower_bound() {
    let mut houses = Houses::default();
    held(&mut houses, "Monthly", "01/01/1850");
    assert_eq!(houses.houses().len(), 1);
}

// REQ-4

#[test]
fn test_csd019_ac_4_1_invalid_amounts_are_rejected() {
    for (amount, expected) in [
        ("abc", "HOUSE_AMOUNT_INVALID"),
        ("1e3", "HOUSE_AMOUNT_INVALID"),
        ("-0.01", "HOUSE_AMOUNT_NEGATIVE"),
        ("1000000000.01", "HOUSE_AMOUNT_TOO_LARGE"),
    ] {
        let mut houses = Houses::default();
        let id = create(&mut houses, ("15/03/2024", "250000.00"), ("", ""));
        let result = houses.update_house(
            id,
            &input(
                "Example House",
                "Monthly",
                ("15/03/2024", "250000.00"),
                ("10/06/2026", amount),
            ),
        );
        assert_eq!(code(result), expected, "{amount}");
        assert!(house(&houses, id).is_held());
    }
}

/// The sell amount of a held house after selling it for the typed `amount`.
fn sold_for(amount: &str) -> Result<String, DomainError> {
    let mut houses = Houses::default();
    let id = create(&mut houses, ("15/03/2024", "250000.00"), ("", ""));
    houses.update_house(
        id,
        &input(
            "Example House",
            "Monthly",
            ("15/03/2024", "250000.00"),
            ("10/06/2026", amount),
        ),
    )?;
    Ok(house(&houses, id).sale.unwrap().amount.value().to_string())
}

#[test]
fn test_csd019_ac_15_1_a_typed_amount_is_rounded_half_up() {
    for (typed, stored) in [
        ("300000.505", "300000.51"),
        ("1.004", "1.00"),
        ("1.005", "1.01"),
        ("1000.999", "1001.00"),
        ("0.004", "0.00"),
        ("300000.5", "300000.50"),
    ] {
        assert_eq!(sold_for(typed).unwrap(), stored, "{typed}");
    }
}

#[test]
fn test_csd019_ac_15_2_the_limit_is_checked_after_rounding() {
    assert_eq!(sold_for("1000000000.004").unwrap(), "1000000000.00");
    assert_eq!(sold_for("-0.004").unwrap(), "0.00");
    assert_eq!(code(sold_for("1000000000.005")), "HOUSE_AMOUNT_TOO_LARGE");
    assert_eq!(code(sold_for("-0.005")), "HOUSE_AMOUNT_NEGATIVE");
}

#[test]
fn test_csd019_ac_15_3_a_typed_amount_in_an_edit_is_rounded() {
    let mut houses = Houses::default();
    let id = create(&mut houses, ("15/03/2024", "250000.00"), ("", ""));
    houses
        .update_house(
            id,
            &input(
                "Example House",
                "Monthly",
                ("15/03/2024", "250000.999"),
                ("", ""),
            ),
        )
        .unwrap();
    assert_eq!(
        house(&houses, id).purchase_amount.value().to_string(),
        "250001.00"
    );
}

#[test]
fn test_csd019_ac_4_2_a_worthless_sale_and_a_free_purchase_are_valid() {
    let mut houses = Houses::default();
    let id = create(&mut houses, ("15/03/2024", "0.00"), ("10/06/2026", "0.00"));
    assert_eq!(house(&houses, id).result().unwrap().to_string(), "0.00");
}

// REQ-5

#[test]
fn test_csd019_ac_5_1_half_a_sale_is_rejected() {
    for (date, amount) in [("10/06/2026", ""), ("", "300000.00")] {
        let mut houses = Houses::default();
        let id = create(&mut houses, ("15/03/2024", "250000.00"), ("", ""));
        let result = houses.update_house(
            id,
            &input(
                "Example House",
                "Monthly",
                ("15/03/2024", "250000.00"),
                (date, amount),
            ),
        );
        assert_eq!(code(result), "HOUSE_SALE_INCOMPLETE");
        assert!(house(&houses, id).is_held());
    }
}

// REQ-7

#[test]
fn test_csd019_ac_6_1_a_period_outside_the_window_is_rejected() {
    for (at, expected) in [
        ("2024-02", "HOUSE_VALUATION_OUTSIDE_HOLDING"),
        ("2024-03", "OK"),
        ("2026-06", "OK"),
        ("2026-07", "HOUSE_VALUATION_OUTSIDE_HOLDING"),
    ] {
        let mut houses = Houses::default();
        let id = create(
            &mut houses,
            ("15/03/2024", "250000.00"),
            ("10/06/2026", "300000.00"),
        );
        assert_eq!(code(add(&mut houses, id, at, "1000.00")), expected, "{at}");
    }
}

#[test]
fn test_csd019_ac_6_2_a_yearly_house_is_compared_by_year() {
    let mut houses = Houses::default();
    let id = held(&mut houses, "Yearly", "15/03/2024");
    assert_eq!(
        code(add(&mut houses, id, "2023", "1000.00")),
        "HOUSE_VALUATION_OUTSIDE_HOLDING"
    );
    assert_eq!(code(add(&mut houses, id, "2024", "1000.00")), "OK");
}

#[test]
fn test_csd019_ac_6_2_a_yearly_house_may_have_its_sale_year() {
    let mut houses = Houses::default();
    let id = houses
        .create_house(&input(
            "Example Lodge",
            "Yearly",
            ("15/03/2024", "1.00"),
            ("10/06/2026", "1.00"),
        ))
        .unwrap()
        .id;
    assert_eq!(code(add(&mut houses, id, "2026", "1000.00")), "OK");
}

#[test]
fn test_csd019_ac_6_3_moving_a_valuation_out_of_the_window_is_rejected() {
    let mut houses = Houses::default();
    let id = held(&mut houses, "Monthly", "15/03/2024");
    add(&mut houses, id, "2024-05", "1000.00").unwrap();
    let result = houses.update_valuation(
        id,
        period("2024-05"),
        period("2024-01"),
        HouseValue::parse("1000.00").unwrap(),
        Note::default(),
    );
    assert_eq!(code(result), "HOUSE_VALUATION_OUTSIDE_HOLDING");
    assert_eq!(houses.valuation_count(id), 1);
    assert!(houses
        .all_valuations()
        .iter()
        .any(|(_, valuation)| valuation.period == period("2024-05")));
}

// REQ-8

#[test]
fn test_csd019_ac_7_1_narrowing_the_window_is_rejected() {
    for (bought, sold) in [
        (("01/06/2024", "250000.00"), ("", "")),
        (("15/03/2024", "250000.00"), ("10/06/2026", "1.00")),
    ] {
        let mut houses = Houses::default();
        let id = held(&mut houses, "Monthly", "15/03/2024");
        add(&mut houses, id, "2024-05", "1000.00").unwrap();
        add(&mut houses, id, "2026-09", "1000.00").unwrap();
        let before = house(&houses, id);
        let result = houses.update_house(id, &input("Example House", "Monthly", bought, sold));
        assert_eq!(code(result), "HOUSE_DATES_EXCLUDE_VALUATIONS");
        assert_eq!(house(&houses, id), before);
    }
}

#[test]
fn test_csd019_ac_7_2_widening_the_window_is_accepted() {
    let mut houses = Houses::default();
    let id = held(&mut houses, "Monthly", "15/03/2024");
    add(&mut houses, id, "2024-05", "1000.00").unwrap();
    houses
        .update_house(
            id,
            &input(
                "Example House",
                "Monthly",
                ("01/01/2024", "250000.00"),
                ("", ""),
            ),
        )
        .unwrap();
    assert_eq!(
        serde_json::to_value(house(&houses, id).purchase_date).unwrap(),
        "2024-01-01"
    );
}

// REQ-9

#[test]
fn test_csd019_ac_8_1_a_held_house() {
    let mut houses = Houses::default();
    let id = held(&mut houses, "Monthly", "15/03/2024");
    let overview = houses.overview();
    let row = &overview.houses[0];
    assert_eq!(row.house.id, id);
    assert!(row.held);
    assert_eq!(row.result, None);
}

#[test]
fn test_csd019_ac_8_2_a_sold_house_with_its_result() {
    for (sell, result) in [
        ("300000.00", "50000.00"),
        ("240000.00", "-10000.00"),
        ("250000.00", "0.00"),
    ] {
        let mut houses = Houses::default();
        create(
            &mut houses,
            ("15/03/2024", "250000.00"),
            ("10/06/2026", sell),
        );
        let overview = houses.overview();
        assert!(!overview.houses[0].held);
        assert_eq!(overview.houses[0].result.unwrap().to_string(), result);
    }
}

#[test]
fn test_csd019_ac_8_3_a_sold_house_stays_in_the_list() {
    let mut houses = Houses::default();
    create(
        &mut houses,
        ("15/03/2024", "250000.00"),
        ("10/06/2026", "300000.00"),
    );
    houses
        .create_house(&input(
            "Example Lodge",
            "Monthly",
            ("15/03/2024", "1.00"),
            ("", ""),
        ))
        .unwrap();
    let names: Vec<String> = houses
        .overview()
        .houses
        .into_iter()
        .map(|row| row.house.name)
        .collect();
    assert_eq!(names, ["Example House", "Example Lodge"]);
}

// REQ-10

#[test]
fn test_csd019_ac_9_1_a_sold_house_is_not_in_the_total() {
    let mut houses = Houses::default();
    let sold = create(
        &mut houses,
        ("15/03/2024", "250000.00"),
        ("10/06/2026", "300000.00"),
    );
    add(&mut houses, sold, "2026-05", "300000.00").unwrap();
    let land = houses
        .create_house(&input(
            "Example Lodge",
            "Monthly",
            ("15/03/2024", "1.00"),
            ("", ""),
        ))
        .unwrap()
        .id;
    add(&mut houses, land, "2026-09", "50000.00").unwrap();
    let overview = houses.overview();
    assert_eq!(overview.total.unwrap().to_string(), "50000.00");
    let house = overview
        .houses
        .iter()
        .find(|row| row.house.id == sold)
        .unwrap();
    assert_eq!(house.latest_value.unwrap().to_string(), "300000.00");
    assert_eq!(house.latest_period, Some(period("2026-05")));
}

#[test]
fn test_csd019_ac_9_2_selling_a_house_lowers_the_total() {
    let mut houses = Houses::default();
    let house = held(&mut houses, "Monthly", "15/03/2024");
    add(&mut houses, house, "2026-09", "300000.00").unwrap();
    let land = houses
        .create_house(&input(
            "Example Lodge",
            "Monthly",
            ("15/03/2024", "1.00"),
            ("", ""),
        ))
        .unwrap()
        .id;
    add(&mut houses, land, "2026-09", "50000.00").unwrap();
    assert_eq!(houses.overview().total.unwrap().to_string(), "350000.00");
    houses
        .update_house(
            house,
            &input(
                "Example House",
                "Monthly",
                ("15/03/2024", "250000.00"),
                ("10/10/2026", "310000.00"),
            ),
        )
        .unwrap();
    assert_eq!(houses.overview().total.unwrap().to_string(), "50000.00");
}

// REQ-11

fn sold_house_with_valuations() -> (Houses, HouseId) {
    let mut houses = Houses::default();
    let id = create(
        &mut houses,
        ("15/03/2024", "250000.00"),
        ("10/06/2026", "300000.00"),
    );
    add(&mut houses, id, "2024-12", "200000.00").unwrap();
    add(&mut houses, id, "2025-12", "210000.00").unwrap();
    add(&mut houses, id, "2026-03", "215000.00").unwrap();
    (houses, id)
}

#[test]
fn test_csd019_ac_10_1_a_sold_house_stops_counting_in_its_sale_year() {
    let (houses, _) = sold_house_with_valuations();
    assert_eq!(yearly(&houses, 2025), Some(pair("210000.00", "10000.00")));
    assert_eq!(yearly(&houses, 2024), Some(pair("200000.00", "none")));
    assert_eq!(yearly(&houses, 2026), None);
}

#[test]
fn test_csd019_ac_10_2_the_insights_show_zero_from_the_sale_year() {
    let (houses, _) = sold_house_with_valuations();
    let insights = houses.insights(today());
    let year = |y: i32| insights.years.iter().find(|row| row.year == y).unwrap();
    assert_eq!(year(2025).closing_value.to_string(), "210000.00");
    assert_eq!(year(2026).closing_value.to_string(), "0.00");
    assert_eq!(year(2026).segments.len(), 0);
}

#[test]
fn test_csd019_ac_10_3_year_end_boundary() {
    for (sell, expected) in [
        (("31/12/2025", "1.00"), None),
        (("", ""), Some(pair("1000.00", "none"))),
    ] {
        let mut houses = Houses::default();
        let id = create(&mut houses, ("15/03/2024", "250000.00"), sell);
        add(&mut houses, id, "2025-12", "1000.00").unwrap();
        assert_eq!(yearly(&houses, 2025), expected, "{sell:?}");
    }
}

#[test]
fn test_csd019_ac_10_4_other_houses_are_unaffected() {
    let (mut houses, _) = sold_house_with_valuations();
    let land = houses
        .create_house(&input(
            "Example Lodge",
            "Monthly",
            ("15/03/2024", "1.00"),
            ("", ""),
        ))
        .unwrap()
        .id;
    add(&mut houses, land, "2026-03", "50000.00").unwrap();
    assert_eq!(yearly(&houses, 2026), Some(pair("50000.00", "none")));
}

#[test]
fn test_csd019_ac_10_5_a_purchase_after_year_end_is_not_counted_in_that_year() {
    let mut houses = Houses::default();
    let id = held(&mut houses, "Monthly", "15/01/2026");
    add(&mut houses, id, "2026-03", "1000.00").unwrap();
    assert_eq!(yearly(&houses, 2025), None);
    assert_eq!(yearly(&houses, 2026), Some(pair("1000.00", "none")));
}

// REQ-13

#[test]
fn test_csd019_ac_13_1_the_purchase_and_sale_survive_a_round_trip() {
    let mut houses = Houses::default();
    let id = create(
        &mut houses,
        ("15/03/2024", "250000.00"),
        ("10/06/2026", "300000.00"),
    );
    let json = serde_json::to_string(&houses).unwrap();
    let restored: Houses = serde_json::from_str(&json).unwrap();
    restored.validate().unwrap();
    assert_eq!(restored, houses);
    assert_eq!(
        house(&restored, id).result().unwrap().to_string(),
        "50000.00"
    );
}

#[test]
fn test_csd019_ac_13_2_a_damaged_sale_is_invalid() {
    let mut houses = Houses::default();
    held(&mut houses, "Monthly", "15/03/2024");
    let mut json = serde_json::to_value(&houses).unwrap();
    json["houses"][0]["sell_date"] = serde_json::json!("2023-06-10");
    json["houses"][0]["sell_amount"] = serde_json::json!("300000.00");
    let damaged: Houses = serde_json::from_value(json).unwrap();
    assert_eq!(damaged.validate().unwrap_err().code(), "HOUSE_DATA_INVALID");
}

#[test]
fn test_csd019_ac_5_1_a_sale_with_only_one_of_its_two_fields_cannot_be_read() {
    let mut houses = Houses::default();
    held(&mut houses, "Monthly", "15/03/2024");
    let json = serde_json::to_value(&houses).unwrap();
    for (field, value) in [
        ("sell_date", serde_json::json!("2026-06-10")),
        ("sell_amount", serde_json::json!("300000.00")),
    ] {
        let mut damaged = json.clone();
        damaged["houses"][0][field] = value;
        assert!(
            serde_json::from_value::<Houses>(damaged).is_err(),
            "{field}"
        );
    }
    let mut missing = json.clone();
    missing["houses"][0]
        .as_object_mut()
        .unwrap()
        .remove("sell_date");
    missing["houses"][0]
        .as_object_mut()
        .unwrap()
        .remove("sell_amount");
    let read: Houses = serde_json::from_value(missing).unwrap();
    assert_eq!(read, houses);
}

#[test]
fn test_csd019_ac_13_1_a_house_keeps_its_flat_wire_format() {
    let mut houses = Houses::default();
    let held_id = held(&mut houses, "Monthly", "15/03/2024");
    let mut sold_houses = Houses::default();
    let sold_id = create(
        &mut sold_houses,
        ("15/03/2024", "250000.00"),
        ("10/06/2026", "300000.00"),
    );
    let held_json = serde_json::to_value(house(&houses, held_id)).unwrap();
    let object = held_json.as_object().unwrap();
    assert_eq!(object["sell_date"], serde_json::Value::Null);
    assert_eq!(object["sell_amount"], serde_json::Value::Null);
    assert!(!object.contains_key("sale"));
    let sold_json = serde_json::to_value(house(&sold_houses, sold_id)).unwrap();
    assert_eq!(sold_json["sell_date"], "2026-06-10");
    assert_eq!(sold_json["sell_amount"], "300000.00");
    assert!(sold_json.get("sale").is_none());
}

#[test]
fn test_csd019_ac_13_3_a_valuation_outside_the_window_is_invalid() {
    let mut houses = Houses::default();
    let id = held(&mut houses, "Monthly", "15/03/2024");
    add(&mut houses, id, "2024-05", "1000.00").unwrap();
    let mut json = serde_json::to_value(&houses).unwrap();
    json["valuations"][0]["period"] = serde_json::json!("2023-12");
    let damaged: Houses = serde_json::from_value(json).unwrap();
    assert_eq!(damaged.validate().unwrap_err().code(), "HOUSE_DATA_INVALID");
}
