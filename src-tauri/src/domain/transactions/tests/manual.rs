//! Tests of CSD-032 REQ-37: adding and editing a transaction by hand.

use super::*;

fn entry(date: &str, amount: &str, name: &str, description: &str) -> TransactionEntry {
    TransactionEntry {
        date: day(date),
        amount: money(amount),
        counterparty_name: name.to_owned(),
        description: description.to_owned(),
    }
}

/// A project with the account "Example Cash" (bank "Other") and the rule
/// "Example Bakery*" → Groceries.
fn with_cash() -> (Transactions, AccountId, CategoryId) {
    let mut data = Transactions::default();
    let cash = data.add_account("Example Cash", Bank::Other).unwrap().id;
    let groceries = category(&data, "Groceries");
    data.add_rule("Example Bakery*", groceries).unwrap();
    (data, cash, groceries)
}

fn only(data: &Transactions) -> &Transaction {
    assert_eq!(data.transactions().len(), 1);
    data.transactions().first().unwrap()
}

#[test]
fn test_csd032_ac_37_2_a_cash_payment_is_added_with_a_generated_reference() {
    let (mut data, cash, _) = with_cash();
    let added = data
        .add_transaction(
            cash,
            entry("05-12-2026", "-12.50", "Example Shop", ""),
            NewCategory::Automatic,
        )
        .unwrap();
    let stored = only(&data);
    assert_eq!(stored, &added);
    assert_eq!(stored.account_id, cash);
    assert_eq!(stored.amount, money("-12.50"));
    assert!(stored.reference.starts_with("manual-"));
    assert_eq!(stored.counterparty_iban, "");
    assert_eq!(stored.own_account, "");
    assert_eq!(stored.payment_method, "");
    assert!(stored.is_consistent());
}

#[test]
fn test_csd032_ac_37_3_automatic_lets_the_rules_decide() {
    let (mut data, cash, groceries) = with_cash();
    data.add_transaction(
        cash,
        entry("05-12-2026", "-2.50", "Example Bakery", ""),
        NewCategory::Automatic,
    )
    .unwrap();
    let stored = only(&data);
    assert_eq!(stored.category_id, Some(groceries));
    assert!(!stored.manual);
}

#[test]
fn test_csd032_ac_37_4_a_chosen_category_is_manual_and_sticks() {
    let (mut data, cash, _) = with_cash();
    let shopping = category(&data, "Shopping");
    data.add_transaction(
        cash,
        entry("05-12-2026", "-2.50", "Example Bakery", ""),
        NewCategory::Chosen(Some(shopping)),
    )
    .unwrap();
    assert!(only(&data).manual);
    data.reapply_rules(ReapplyScope::AllNonManual);
    assert_eq!(only(&data).category_id, Some(shopping));
    data.add_transaction(
        cash,
        entry("05-12-2026", "-2.50", "Example Other", ""),
        NewCategory::Chosen(None),
    )
    .unwrap();
    let last = data.transactions().last().unwrap();
    assert_eq!((last.category_id, last.manual), (None, true));
}

#[test]
fn test_csd032_ac_37_5_texts_are_trimmed_and_the_amount_is_rounded() {
    let (mut data, cash, _) = with_cash();
    data.add_transaction(
        cash,
        entry("05-12-2026", "-12.505", " Example Shop ", "  "),
        NewCategory::Automatic,
    )
    .unwrap();
    let stored = only(&data);
    assert_eq!(stored.counterparty_name, "Example Shop");
    assert_eq!(stored.description, "");
    assert_eq!(stored.amount, money("-12.51"));
}

#[test]
fn test_csd032_ac_37_6_invalid_input_is_rejected_and_adds_nothing() {
    let (mut data, cash, groceries) = with_cash();
    let long = "x".repeat(1001);
    let gone = CategoryId::new();
    let cases = [
        (
            cash,
            entry("05-12-2026", "0", "Example", ""),
            NewCategory::Automatic,
            "TRANSACTION_AMOUNT_INVALID",
        ),
        (
            cash,
            entry("05-12-2026", "-1", " ", " "),
            NewCategory::Automatic,
            "TRANSACTION_TEXT_REQUIRED",
        ),
        (
            cash,
            entry("05-12-2026", "-1", &long, ""),
            NewCategory::Automatic,
            "TRANSACTION_TEXT_TOO_LONG",
        ),
        (
            cash,
            entry("05-12-2026", "-1", "", &long),
            NewCategory::Automatic,
            "TRANSACTION_TEXT_TOO_LONG",
        ),
        (
            AccountId::new(),
            entry("05-12-2026", "-1", "Example", ""),
            NewCategory::Automatic,
            "TRANSACTION_ACCOUNT_NOT_FOUND",
        ),
        (
            cash,
            entry("05-12-2026", "-1", "Example", ""),
            NewCategory::Chosen(Some(gone)),
            "TRANSACTION_CATEGORY_INVALID",
        ),
    ];
    for (account, typed, category, code) in cases {
        assert_eq!(
            data.add_transaction(account, typed, category)
                .unwrap_err()
                .code(),
            code
        );
    }
    assert_eq!(data.transactions().len(), 0);
    // A text of exactly 1,000 characters and a future day are fine.
    data.add_transaction(
        cash,
        entry("05-12-2099", "-1", &"x".repeat(1000), ""),
        NewCategory::Chosen(Some(groceries)),
    )
    .unwrap();
}

#[test]
fn test_csd032_ac_37_8_equal_payments_are_both_kept() {
    let (mut data, cash, _) = with_cash();
    for _ in 0..2 {
        data.add_transaction(
            cash,
            entry("05-12-2026", "-2.50", "Example Bakery", ""),
            NewCategory::Automatic,
        )
        .unwrap();
    }
    assert_eq!(data.transactions().len(), 2);
    let references: HashSet<_> = data.transactions().iter().map(|t| &t.reference).collect();
    assert_eq!(references.len(), 2);
}

/// One imported transaction "Example Shop" of -10.00 with the reference R1.
fn imported_shop() -> (Transactions, TransactionId) {
    let mut data = imported(&[simple(
        "30-10-2026",
        "Afschrijvingen",
        "10,00",
        "Example Shop",
        "R1",
    )]);
    let id = data.transactions().first().unwrap().id;
    let groceries = category(&data, "Groceries");
    data.add_rule("Example Cafe*", groceries).unwrap();
    (data, id)
}

#[test]
fn test_csd032_ac_37_10_editing_an_imported_transaction_keeps_its_identity() {
    let (mut data, id) = imported_shop();
    let before = only(&data).clone();
    let edited = data
        .edit_transaction(
            id,
            entry("01-11-2026", "-12.00", "Example Shop", "New description"),
            None,
        )
        .unwrap();
    assert_eq!(edited.id, id);
    assert_eq!(edited.account_id, before.account_id);
    assert_eq!(edited.reference, "R1");
    assert_eq!(edited.own_account, before.own_account);
    assert_eq!(edited.amount, money("-12.00"));
    assert_eq!(edited.description, "New description");
    assert_eq!(edited.date, day("01-11-2026"));
    // The same file again is still skipped as a duplicate.
    let text = export(&[simple(
        "30-10-2026",
        "Afschrijvingen",
        "10,00",
        "Example Shop",
        "R1",
    )]);
    let account = data.accounts().first().unwrap().id;
    let summary = data.import(account, &text, Currency::Eur).unwrap();
    assert_eq!((summary.added, summary.skipped), (0, 1));
}

#[test]
fn test_csd032_ac_37_11_editing_the_texts_of_a_non_manual_transaction_runs_the_rules_again() {
    let (mut data, id) = imported_shop();
    let groceries = category(&data, "Groceries");
    assert_eq!(only(&data).category_id, None);
    let edited = data
        .edit_transaction(id, entry("30-10-2026", "-10.00", "Example Cafe", ""), None)
        .unwrap();
    assert_eq!(edited.category_id, Some(groceries));
    assert!(!edited.manual);
}

#[test]
fn test_csd032_ac_37_11_an_edit_of_the_amount_alone_leaves_the_category_as_it_is() {
    let (mut data, id) = imported_shop();
    let shopping = category(&data, "Shopping");
    // The category of a transaction that is not manual may differ from the
    // rules until they are applied; an amount edit does not apply them.
    Arc::make_mut(&mut data.list)[0].category_id = Some(shopping);
    let edited = data
        .edit_transaction(
            id,
            entry(
                "30-10-2026",
                "-99.00",
                "Example Shop",
                "Example description",
            ),
            Some(shopping),
        )
        .unwrap();
    assert_eq!(edited.category_id, Some(shopping));
    assert!(!edited.manual);
}

#[test]
fn test_csd032_ac_37_12_a_manual_category_stays_when_the_texts_change() {
    let (mut data, id) = imported_shop();
    let shopping = category(&data, "Shopping");
    data.set_category(id, Some(shopping)).unwrap();
    let edited = data
        .edit_transaction(
            id,
            entry("30-10-2026", "-10.00", "Example Cafe", ""),
            Some(shopping),
        )
        .unwrap();
    assert_eq!(edited.category_id, Some(shopping));
    assert!(edited.manual);
}

#[test]
fn test_csd032_ac_37_13_choosing_another_category_makes_the_transaction_manual() {
    let (mut data, id) = imported_shop();
    let shopping = category(&data, "Shopping");
    let edited = data
        .edit_transaction(
            id,
            entry("30-10-2026", "-10.00", "Example Shop", ""),
            Some(shopping),
        )
        .unwrap();
    assert_eq!(edited.category_id, Some(shopping));
    assert!(edited.manual);
}

#[test]
fn test_csd032_ac_37_14_editing_a_gone_transaction_or_with_bad_input_is_rejected() {
    let (mut data, id) = imported_shop();
    let good = || entry("30-10-2026", "-10.00", "Example Shop", "");
    assert_eq!(
        data.edit_transaction(TransactionId::new(), good(), None)
            .unwrap_err()
            .code(),
        "TRANSACTION_NOT_FOUND"
    );
    assert_eq!(
        data.edit_transaction(id, entry("30-10-2026", "0", "Example", ""), None)
            .unwrap_err()
            .code(),
        "TRANSACTION_AMOUNT_INVALID"
    );
    assert_eq!(
        data.edit_transaction(id, good(), Some(CategoryId::new()))
            .unwrap_err()
            .code(),
        "TRANSACTION_CATEGORY_INVALID"
    );
    assert_eq!(
        data.edit_transaction(id, entry("30-10-2026", "-1", "", ""), None)
            .unwrap_err()
            .code(),
        "TRANSACTION_TEXT_REQUIRED"
    );
    assert_eq!(only(&data).amount, money("-10.00"), "nothing changed");
}
