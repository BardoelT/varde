//! Acceptance tests of CSD-037 (budgets) through the real commands: the names,
//! the argument names and the shapes the frontend relies on. Synthetic data only.

use serde_json::{json, Value};

use crate::ipc_tests::{harness, Harness};

fn category_id(app: &Harness, name: &str) -> String {
    app.ok("list_transaction_categories", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|category| category["name"] == name)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn set(app: &Harness, name: &str, month: &str, amount: &str, scope: &str) -> Value {
    app.ok(
        "set_budget",
        json!({ "categoryId": category_id(app, name), "month": month, "amount": amount, "scope": scope }),
    )
}

fn row<'a>(view: &'a Value, name: &str) -> &'a Value {
    view["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == name)
        .unwrap()
}

#[test]
fn test_csd037_ac_6_2_a_budget_is_set_and_the_month_is_returned() {
    let app = harness();
    let view = set(&app, "Groceries", "2026-10", "400.00", "all");
    assert_eq!(view["month"], "2026-10");
    assert_eq!(row(&view, "Groceries")["budget"], "400.00");
    assert_eq!(row(&view, "Groceries")["remaining"], "400.00");
    let again = app.ok("get_budgets", json!({ "month": "2026-10" }));
    assert_eq!(again, view);
}

#[test]
fn test_csd037_ac_11_1_any_scope_is_one_undo_step() {
    let app = harness();
    set(&app, "Groceries", "2026-01", "400.00", "all");
    set(&app, "Groceries", "2026-10", "450.00", "from");
    let status = app.ok("project_status", json!({}));
    assert_eq!(status["undo_label"], "Edit Budget");
    app.ok("undo", json!({}));
    let view = app.ok("get_budgets", json!({ "month": "2026-11" }));
    assert_eq!(row(&view, "Groceries")["budget"], "400.00");
    app.ok("redo", json!({}));
    let view = app.ok("get_budgets", json!({ "month": "2026-11" }));
    assert_eq!(row(&view, "Groceries")["budget"], "450.00");
}

#[test]
fn test_csd037_ac_7_1_a_budget_is_removed_with_a_scope() {
    let app = harness();
    set(&app, "Groceries", "2026-01", "400.00", "all");
    let view = app.ok(
        "remove_budget",
        json!({ "categoryId": category_id(&app, "Groceries"), "month": "2026-10", "scope": "from" }),
    );
    assert_eq!(row(&view, "Groceries")["budget"], Value::Null);
    let earlier = app.ok("get_budgets", json!({ "month": "2026-09" }));
    assert_eq!(row(&earlier, "Groceries")["budget"], "400.00");
    assert_eq!(
        app.ok("project_status", json!({}))["undo_label"],
        "Delete Budget"
    );
}

#[test]
fn test_csd037_ac_9_1_invalid_changes_are_rejected_and_record_no_step() {
    let app = harness();
    let groceries = category_id(&app, "Groceries");
    let call = |category: &str, month: &str, amount: &str, scope: &str| {
        app.err(
            "set_budget",
            json!({ "categoryId": category, "month": month, "amount": amount, "scope": scope }),
        )["code"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(
        call(&groceries, "2026-10", "abc", "all"),
        "BUDGET_AMOUNT_INVALID"
    );
    assert_eq!(
        call(&groceries, "2026-10", "-5.00", "all"),
        "BUDGET_AMOUNT_INVALID"
    );
    assert_eq!(
        call(&groceries, "2026-10", "1000000000.01", "all"),
        "BUDGET_AMOUNT_INVALID"
    );
    assert_eq!(
        call("uncategorized", "2026-10", "1.00", "all"),
        "BUDGET_CATEGORY_PROTECTED"
    );
    assert_eq!(
        call(
            "671166f4-5827-4794-bcdc-54d7824fb650",
            "2026-10",
            "1.00",
            "all"
        ),
        "BUDGET_CATEGORY_UNKNOWN"
    );
    assert_eq!(
        call(&groceries, "2026-13", "1.00", "all"),
        "BUDGET_MONTH_INVALID"
    );
    assert_eq!(
        call(&groceries, "2026-10", "1.00", "sometimes"),
        "BUDGET_SCOPE_INVALID"
    );
    assert_eq!(
        app.ok("project_status", json!({}))["undo_label"],
        Value::Null
    );
    assert_eq!(
        app.err("get_budgets", json!({ "month": "2026-13" }))["code"],
        "BUDGET_MONTH_INVALID"
    );
}

#[test]
fn test_csd037_ac_6_6_a_typed_amount_is_read_in_the_number_format() {
    let app = harness();
    let view = set(&app, "Groceries", "2026-10", "400.505", "all");
    assert_eq!(row(&view, "Groceries")["budget"], "400.51");
}

#[test]
fn test_csd037_ac_10_2_deleting_a_category_removes_its_budget_and_undo_restores_both() {
    let app = harness();
    let groceries = category_id(&app, "Groceries");
    set(&app, "Groceries", "2026-01", "400.00", "all");
    app.ok(
        "delete_transaction_category",
        json!({ "categoryId": groceries }),
    );
    let view = app.ok("get_budgets", json!({ "month": "2026-10" }));
    assert!(view["rows"]
        .as_array()
        .unwrap()
        .iter()
        .all(|row| row["name"] != "Groceries"));
    app.ok("undo", json!({}));
    let view = app.ok("get_budgets", json!({ "month": "2026-10" }));
    assert_eq!(row(&view, "Groceries")["budget"], "400.00");
}

#[test]
fn test_csd037_ac_13_1_budgets_count_as_entries_for_the_currency_confirmation() {
    let app = harness();
    assert_eq!(app.ok("get_settings", json!({}))["entry_count"], 0);
    set(&app, "Groceries", "2026-10", "400.00", "all");
    assert_eq!(app.ok("get_settings", json!({}))["entry_count"], 1);
}

#[test]
fn test_csd037_ac_22_the_year_is_asked_from_rust_and_an_invalid_year_is_rejected() {
    let app = harness();
    set(&app, "Groceries", "2026-01", "400.00", "all");
    let year = app.ok("get_budget_year", json!({ "year": "2026" }));
    assert_eq!(year["year"], 2026);
    assert_eq!(year["total"], "4800.00");
    assert_eq!(year["figures"]["budget"], "4800.00");
    let groceries = year["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "Groceries")
        .unwrap();
    assert_eq!(groceries["months"].as_array().unwrap().len(), 12);
    assert_eq!(groceries["months"][0]["budget"], "400.00");
    let current = app.ok("get_budget_year", json!({}));
    assert!(current["year"].as_i64().unwrap() > 2000);
    for bad in ["26", "20266", "abcd", "0000"] {
        let error = app.err("get_budget_year", json!({ "year": bad }));
        assert_eq!(error["code"], "BUDGET_YEAR_INVALID", "{bad}");
    }
}

#[test]
fn test_csd037_ac_21_5_a_change_made_from_a_cell_is_one_undo_step_and_the_year_follows() {
    let app = harness();
    set(&app, "Groceries", "2026-01", "400.00", "all");
    set(&app, "Groceries", "2026-03", "450.00", "month");
    let year = app.ok("get_budget_year", json!({ "year": "2026" }));
    let groceries = year["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "Groceries")
        .unwrap();
    assert_eq!(groceries["months"][2]["budget"], "450.00");
    assert_eq!(groceries["months"][2]["single_month"], true);
    app.ok("undo", json!({}));
    let year = app.ok("get_budget_year", json!({ "year": "2026" }));
    let groceries = year["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "Groceries")
        .unwrap();
    assert_eq!(groceries["months"][2]["budget"], "400.00");
}

/// Two debits in the month before the current one, both in Groceries.
fn add_last_month_spending(app: &Harness) {
    let account = app.ok(
        "add_transaction_account",
        json!({ "name": "Example Bank", "bank": "knab" }),
    );
    let month = app.ok("get_budgets", json!({}))["month"]
        .as_str()
        .unwrap()
        .to_owned();
    let (year, number) = month.split_once('-').unwrap();
    let (year, number): (i32, u8) = (year.parse().unwrap(), number.parse().unwrap());
    let (year, number) = if number == 1 {
        (year - 1, 12)
    } else {
        (year, number - 1)
    };
    let date = format!("01/{number:02}/{year}");
    for amount in ["-100.00", "-20.00"] {
        app.ok(
            "add_transaction",
            json!({
                "accountId": account["id"], "date": date, "amount": amount,
                "counterpartyName": "Example Grocer", "description": "",
                "category": category_id(app, "Groceries"),
            }),
        );
    }
}

#[test]
fn test_csd037_ac_26_1_suggestions_are_listed_and_applied_as_one_step() {
    let app = harness();
    add_last_month_spending(&app);
    let month = app.ok("get_budgets", json!({}));
    assert_eq!(month["can_suggest"], true);
    let month = month["month"].as_str().unwrap().to_owned();
    let suggestions = app.ok("get_budget_suggestions", json!({ "month": month }));
    assert_eq!(suggestions["month_count"], 1);
    assert_eq!(row(&suggestions, "Groceries")["suggested"], "120.00");
    assert_eq!(row(&suggestions, "Groceries")["current"], Value::Null);

    let items = json!([
        { "category": category_id(&app, "Groceries"), "amount": "120.00" },
        { "category": category_id(&app, "Leisure"), "amount": "80" },
    ]);
    let view = app.ok(
        "apply_budget_suggestions",
        json!({ "month": month, "items": items }),
    );
    assert_eq!(row(&view, "Groceries")["budget"], "120.00");
    assert_eq!(row(&view, "Leisure")["budget"], "80.00");
    app.ok("undo", json!({}));
    let view = app.ok("get_budgets", json!({ "month": month }));
    assert_eq!(row(&view, "Groceries")["budget"], Value::Null);
    assert_eq!(row(&view, "Leisure")["budget"], Value::Null);
}

#[test]
fn test_csd037_ac_27_1_one_bad_amount_rejects_the_whole_apply() {
    let app = harness();
    let before = app.ok("project_status", json!({}));
    let items = json!([
        { "category": category_id(&app, "Leisure"), "amount": "80.00" },
        { "category": category_id(&app, "Shopping"), "amount": "-5" },
    ]);
    let error = app.err(
        "apply_budget_suggestions",
        json!({ "month": "2026-10", "items": items }),
    );
    assert_eq!(error["code"], "BUDGET_AMOUNT_INVALID");
    assert_eq!(app.ok("project_status", json!({})), before);
}
