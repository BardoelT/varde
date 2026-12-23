//! The household as seen by one person: the project with every amount cut to
//! the person's share and the items without a share left out (CSD-041 REQ-10).
//! Every read of the areas then runs on that view unchanged.

use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use serde_json::Value;

use super::{ItemKey, ItemKind, PersonId};
use crate::domain::error::DomainError;
use crate::domain::project_data::ProjectData;

/// Every item that has owners, with its name, in a fixed order.
#[derive(Clone, Debug, Default)]
pub struct ItemIndex {
    items: Vec<(ItemKey, String)>,
    /// The people with a pension saving (CSD-040 REQ-4).
    savers: Vec<PersonId>,
}

impl ItemIndex {
    /// An index of the given items.
    #[must_use]
    pub fn new(items: Vec<(ItemKey, String)>) -> Self {
        Self {
            items,
            savers: Vec::new(),
        }
    }

    /// The same index with the people who have a pension saving.
    #[must_use]
    pub fn with_savers(mut self, savers: Vec<PersonId>) -> Self {
        self.savers = savers;
        self
    }

    /// Whether `person` has a pension saving.
    #[must_use]
    pub fn has_savings(&self, person: PersonId) -> bool {
        self.savers.contains(&person)
    }

    /// The items and their names.
    #[must_use]
    pub fn items(&self) -> &[(ItemKey, String)] {
        &self.items
    }
}

/// An item a person owns, as the page Household lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OwnedItem {
    /// What it is.
    #[serde(serialize_with = "kind_name")]
    pub kind: ItemKind,
    /// Its id.
    pub id: String,
    /// Its name (the employer for a job).
    pub name: String,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde `serialize_with` passes a reference"
)]
fn kind_name<S: serde::Serializer>(kind: &ItemKind, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(match kind {
        ItemKind::BankAccount => "bank_account",
        ItemKind::Investment => "investment",
        ItemKind::House => "house",
        ItemKind::Debt => "debt",
        ItemKind::Job => "job",
    })
}

/// The share as a factor: 50.00 is 0.5.
fn factor(share: Decimal) -> Decimal {
    share / Decimal::ONE_HUNDRED
}

/// `text` cut by `factor`, rounded half-up to 2 decimals (CSD-000 CON-8).
fn scaled(text: &str, factor: Decimal) -> Option<String> {
    let value: Decimal = text.parse().ok()?;
    let mut cut =
        (value * factor).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    cut.rescale(2);
    Some(cut.to_string())
}

fn scale_field(object: &mut Value, field: &str, factor: Decimal) {
    if let Some(text) = object.get(field).and_then(Value::as_str) {
        if let Some(cut) = scaled(text, factor) {
            object[field] = Value::String(cut);
        }
    }
}

/// Keeps the entries of `list` whose `id_field` names a kept item, and returns
/// the share of each kept entry through `scale`.
fn keep_records(
    area: &mut Value,
    list: &str,
    id_field: &str,
    shares: &std::collections::BTreeMap<String, Decimal>,
    amounts: &[&str],
) {
    if let Some(records) = area.get_mut(list).and_then(Value::as_array_mut) {
        records.retain_mut(|record| {
            let Some(share) = record
                .get(id_field)
                .and_then(Value::as_str)
                .and_then(|id| shares.get(id))
                .copied()
            else {
                return false;
            };
            for field in amounts {
                scale_field(record, field, factor(share));
            }
            true
        });
    }
}

/// Keeps the items of `list` the person has a share of, scaling `own_amounts`
/// on each, and returns the shares by id.
fn keep_items(
    area: &mut Value,
    list: &str,
    own_amounts: &[&str],
    share_of: &dyn Fn(&str) -> Decimal,
) -> std::collections::BTreeMap<String, Decimal> {
    let mut shares = std::collections::BTreeMap::new();
    if let Some(items) = area.get_mut(list).and_then(Value::as_array_mut) {
        items.retain_mut(|item| {
            let Some(id) = item.get("id").and_then(Value::as_str).map(str::to_owned) else {
                return false;
            };
            let share = share_of(&id);
            if share.is_zero() {
                return false;
            }
            for field in own_amounts {
                scale_field(item, field, factor(share));
            }
            shares.insert(id, share);
            true
        });
    }
    shares
}

fn roundtrip<T: serde::Serialize + serde::de::DeserializeOwned>(
    area: &T,
    change: impl FnOnce(&mut Value),
) -> Result<T, DomainError> {
    let mut value = serde_json::to_value(area).map_err(|_| DomainError::PersonNotFound)?;
    change(&mut value);
    serde_json::from_value(value).map_err(|_| DomainError::PersonNotFound)
}

/// The project as `person` sees it: only the jobs, accounts, investments,
/// houses and debts the person has a share of, with every amount cut to that
/// share. Expenses and transactions stay as they are (CSD-041 REQ-11).
///
/// # Errors
/// Returns `PersonNotFound` for an unknown person.
pub fn person_view(data: &ProjectData, person: PersonId) -> Result<ProjectData, DomainError> {
    data.household.person(person)?;
    let share =
        |kind: ItemKind| move |id: &str| data.household.share_of(&ItemKey::new(kind, id), person);
    let mut view = data.clone();
    view.income = roundtrip(&data.income, |area| {
        let shares = keep_items(area, "jobs", &[], &share(ItemKind::Job));
        let whole: std::collections::BTreeMap<String, Decimal> = shares
            .into_keys()
            .map(|id| (id, Decimal::ONE_HUNDRED))
            .collect();
        keep_records(area, "paychecks", "job_id", &whole, &[]);
        keep_records(area, "statements", "job_id", &whole, &[]);
        if let Some(savings) = area
            .get_mut("pension_savings")
            .and_then(Value::as_array_mut)
        {
            let own = person.to_string();
            savings.retain(|saving| saving.get("person").and_then(Value::as_str) == Some(&own));
        }
    })?;
    view.bank_accounts = roundtrip(&data.bank_accounts, |area| {
        let shares = keep_items(area, "accounts", &[], &share(ItemKind::BankAccount));
        keep_records(area, "entries", "account_id", &shares, &["balance"]);
    })?;
    view.investments = roundtrip(&data.investments, |area| {
        let shares = keep_items(area, "accounts", &[], &share(ItemKind::Investment));
        keep_records(
            area,
            "statements",
            "account_id",
            &shares,
            &["balance", "net_deposits"],
        );
    })?;
    view.debts = roundtrip(&data.debts, |area| {
        let shares = keep_items(area, "debts", &["opening_amount"], &share(ItemKind::Debt));
        if let Some(debts) = area.get_mut("debts").and_then(Value::as_array_mut) {
            for debt in debts {
                let share = debt
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(|id| shares.get(id))
                    .copied()
                    .unwrap_or(Decimal::ONE_HUNDRED);
                if let Some(settlement) = debt.get_mut("settlement") {
                    scale_field(settlement, "amount", factor(share));
                }
            }
        }
        keep_records(area, "statements", "debt_id", &shares, &["balance"]);
    })?;
    view.houses = roundtrip(&data.houses, |area| {
        let shares = keep_items(
            area,
            "houses",
            &["purchase_amount", "sell_amount"],
            &share(ItemKind::House),
        );
        keep_records(area, "valuations", "house_id", &shares, &["value"]);
    })?;
    Ok(view)
}
