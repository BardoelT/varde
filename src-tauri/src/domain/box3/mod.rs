//! How the wealth of a project compares with the Dutch box 3 tax-free amount
//! per 1 January (CSD-044). An indication only; no tax is computed.

use rust_decimal::Decimal;
use serde::Serialize;

use super::common::YearMonth;
use super::debts::{Debt, DebtCategory};
use super::household::Role;
use super::money::{Currency, Money};
use super::project_data::ProjectData;
use super::series::{SeriesAccount, SeriesData};

#[cfg(test)]
mod tests;

/// The first year the table shows (REQ-4).
const FIRST_YEAR: i32 = 2018;

/// The tax-free amount and the debt threshold per person, in whole euros, one
/// entry per year from [`FIRST_YEAR`] (CSD-044 section 5).
const AMOUNTS: [(i64, i64); 10] = [
    (30_000, 3_000),
    (30_360, 3_100),
    (30_846, 3_100),
    (50_000, 3_200),
    (50_650, 3_200),
    (57_000, 3_400),
    (57_000, 3_700),
    (57_684, 3_800),
    (59_357, 3_800),
    (60_280, 3_900),
];

/// What kind of item a line of the breakdown is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Box3Kind {
    /// A bank account.
    BankAccount,
    /// An investment account.
    Investment,
    /// A house.
    House,
    /// A debt.
    Debt,
}

/// Why an item does not count (REQ-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LeftOut {
    /// The user excluded it.
    Excluded,
    /// An own home.
    OwnHome,
    /// A mortgage or loan of an own home.
    OwnHomeDebt,
    /// A mortgage that is linked to no house.
    UnlinkedMortgage,
}

/// One item with its balance on 1 January.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Box3Line {
    /// What it is.
    pub kind: Box3Kind,
    /// Its name.
    pub name: String,
    /// Its balance. A debt, and an overdrawn account, is under the debts.
    pub amount: Money,
    /// Why it does not count, for an item left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<LeftOut>,
}

/// One 1 January.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Box3Year {
    /// The year whose 1 January is shown.
    pub year: i32,
    /// The assets minus the debts above the threshold.
    pub wealth: Money,
    /// The tax-free amount of the year.
    pub allowance: Money,
    /// The distance between the two, never negative.
    pub difference: Money,
    /// Whether the wealth is above the tax-free amount.
    pub above: bool,
    /// Whether the year before has not ended yet.
    pub provisional: bool,
    /// The bank accounts, investment accounts and second homes counted.
    pub assets: Vec<Box3Line>,
    /// The debts counted, with overdrawn accounts.
    pub debts: Vec<Box3Line>,
    /// The debt threshold of the year.
    pub threshold: Money,
    /// The debts above the threshold.
    pub deducted: Money,
    /// The items with a balance that do not count.
    pub left_out: Vec<Box3Line>,
}

/// The box 3 table and its settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a separate yes or no the settings page shows"
)]
pub struct Box3View {
    /// Whether the currency allows the table (EUR).
    pub offered: bool,
    /// Whether the user turned it on.
    pub enabled: bool,
    /// Whether the household has the two adults a fiscal partner needs.
    pub partner_offered: bool,
    /// Whether the amounts are doubled for a fiscal partner.
    pub partner: bool,
    /// Newest first; empty while off.
    pub years: Vec<Box3Year>,
}

/// The items of a year while they are collected.
#[derive(Default)]
struct Lines {
    assets: Vec<Box3Line>,
    debts: Vec<Box3Line>,
    left_out: Vec<Box3Line>,
}

impl Lines {
    /// Files one balance. A negative asset is a debt.
    fn add(&mut self, kind: Box3Kind, name: &str, amount: Money, reason: Option<LeftOut>) {
        let line = |amount| Box3Line {
            kind,
            name: name.to_owned(),
            amount,
            reason,
        };
        if reason.is_some() {
            self.left_out.push(line(amount));
        } else if kind == Box3Kind::Debt {
            self.debts.push(line(amount));
        } else if amount.value() < Decimal::ZERO {
            self.debts.push(line(-amount));
        } else {
            self.assets.push(line(amount));
        }
    }
}

/// The balances of the accounts of one area on 1 January of `year`: the latest
/// record of the year before, as the chart of the area shows it. While that
/// year is running or ahead, the latest record so far (REQ-5).
fn balances<S: SeriesData>(data: &S, year: i32, provisional: bool) -> Vec<(&S::Account, Money)> {
    if !provisional {
        return data.year_segments(year - 1);
    }
    data.accounts_list()
        .iter()
        .filter(|account| data.counts_in_year(account, year - 1))
        .filter_map(|account| {
            data.latest_before_year(account.id(), year)
                .map(|record| (account, super::series::SeriesRecord::amount(record)))
        })
        .collect()
}

/// Why a debt does not count (REQ-6).
fn debt_left_out(data: &ProjectData, debt: &Debt) -> Option<LeftOut> {
    if debt.exclude_box3 {
        return Some(LeftOut::Excluded);
    }
    let second_home = debt.house_id().map(|id| {
        data.houses
            .houses()
            .iter()
            .any(|house| house.id == id && house.second_home)
    });
    match (debt.category(), second_home) {
        (DebtCategory::Mortgage | DebtCategory::Loan, Some(false)) => Some(LeftOut::OwnHomeDebt),
        (DebtCategory::Mortgage, None) => Some(LeftOut::UnlinkedMortgage),
        _ => None,
    }
}

/// The items of one 1 January.
fn lines_of(data: &ProjectData, year: i32, provisional: bool) -> Lines {
    let excluded = |flag: bool| flag.then_some(LeftOut::Excluded);
    let mut lines = Lines::default();
    for (account, amount) in balances(&data.bank_accounts, year, provisional) {
        let reason = excluded(account.exclude_box3);
        lines.add(Box3Kind::BankAccount, account.name(), amount, reason);
    }
    for (account, amount) in balances(&data.investments, year, provisional) {
        let reason = excluded(account.exclude_box3);
        lines.add(Box3Kind::Investment, account.name(), amount, reason);
    }
    for (house, amount) in balances(&data.houses, year, provisional) {
        let reason = (!house.second_home).then_some(LeftOut::OwnHome);
        lines.add(Box3Kind::House, house.name(), amount, reason);
    }
    for (debt, amount) in balances(&data.debts, year, provisional) {
        if amount.value() > Decimal::ZERO {
            let reason = debt_left_out(data, debt);
            lines.add(Box3Kind::Debt, debt.name(), amount, reason);
        }
    }
    lines
}

/// A built-in amount; all of them are far inside what `Money` holds.
fn euros(units: i64) -> Money {
    Money::from_decimal(Decimal::from(units)).unwrap_or(Money::LARGEST)
}

fn total(lines: &[Box3Line]) -> Money {
    Money::saturating_sum(lines.iter().map(|line| line.amount))
}

fn year_of(
    year: i32,
    (allowance, threshold): (i64, i64),
    people: i64,
    provisional: bool,
    lines: Lines,
) -> Box3Year {
    let allowance = euros(allowance * people);
    let threshold = euros(threshold * people);
    let owed = total(&lines.debts);
    let deducted = if owed > threshold {
        owed.saturating_sub(threshold)
    } else {
        Money::ZERO
    };
    let wealth = total(&lines.assets).saturating_sub(deducted);
    let above = wealth > allowance;
    let difference = if above {
        wealth.saturating_sub(allowance)
    } else {
        allowance.saturating_sub(wealth)
    };
    Box3Year {
        year,
        wealth,
        allowance,
        difference,
        above,
        provisional,
        assets: lines.assets,
        debts: lines.debts,
        threshold,
        deducted,
        left_out: lines.left_out,
    }
}

/// The table for the whole household: every 1 January from 2018 up to the next
/// one for which a counted item has a balance, newest first (REQ-4 to REQ-7).
#[must_use]
pub fn box3_view(data: &ProjectData, today: YearMonth) -> Box3View {
    let offered = data.settings.currency == Currency::Eur;
    let enabled = data.settings.box3;
    let adults = data
        .household
        .people()
        .iter()
        .filter(|person| person.role == Role::Adult)
        .count();
    let partner_offered = adults >= 2;
    let partner = partner_offered && !data.settings.box3_without_partner;
    let people = if partner { 2 } else { 1 };
    let mut years = Vec::new();
    if offered && enabled {
        for (year, amounts) in (FIRST_YEAR..).zip(AMOUNTS) {
            if year > today.year() + 1 {
                break;
            }
            let provisional = year > today.year();
            let lines = lines_of(data, year, provisional);
            if !lines.assets.is_empty() || !lines.debts.is_empty() {
                years.push(year_of(year, amounts, people, provisional, lines));
            }
        }
        years.reverse();
    }
    Box3View {
        offered,
        enabled,
        partner_offered,
        partner,
        years,
    }
}
