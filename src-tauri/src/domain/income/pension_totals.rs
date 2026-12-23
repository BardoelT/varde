//! The yearly totals with the pension figures, and the what-if line (CSD-040
//! REQ-6 to REQ-11).

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;
use serde::Serialize;

use super::tax::{rates_of, room, tax_on};
use super::IncomeYearlyTotal;
use crate::domain::error::DomainError;
use crate::domain::household::{ItemKey, ItemKind, PersonId, Role};
use crate::domain::money::{Currency, Money};
use crate::domain::project_data::ProjectData;

/// The tax saved and the room of one adult in one year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Estimate {
    tax_saved: Money,
    room_amount: Money,
    room_rate: Decimal,
}

/// The figures of one adult in one year (CSD-040 REQ-6, REQ-9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PersonYear {
    /// The adult.
    pub person_id: PersonId,
    /// Their name.
    pub name: String,
    /// The totals of their jobs.
    #[serde(flatten)]
    pub totals: IncomeYearlyTotal,
    /// Their pension savings of the year.
    pub pension_saved: Money,
    /// Their total gross minus those savings, never below 0.00 (REQ-15).
    pub after_pension: Money,
    /// None without rates or outside euros.
    pub tax_saved: Option<Money>,
    /// The income taxed at the highest applied rate.
    pub room_amount: Option<Money>,
    /// That rate in percent.
    pub room_rate: Option<Decimal>,
}

/// One row of "Yearly totals" (CSD-040 REQ-7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct YearRow {
    /// The totals over the jobs shown.
    #[serde(flatten)]
    pub totals: IncomeYearlyTotal,
    /// The pension savings of the year.
    pub pension_saved: Money,
    /// The total gross minus what each adult saved of their own (REQ-15).
    pub after_pension: Money,
    /// False outside euros: the tax columns are hidden (REQ-11).
    pub tax_shown: bool,
    /// The current year, which starts open (REQ-9).
    pub current: bool,
    /// The sum of the adults' tax saved; none without rates.
    pub tax_saved: Option<Money>,
    /// Empty on a household row.
    pub room_amount: Option<Money>,
    /// The rate of the room.
    pub room_rate: Option<Decimal>,
    /// One row per adult on a household row, otherwise empty.
    pub people: Vec<PersonYear>,
}

/// What an extra pension saving saves and costs (CSD-040 REQ-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct WhatIf {
    /// The extra tax saved.
    pub saves: Money,
    /// The amount minus what it saves.
    pub costs: Money,
}

fn empty_total(year: i32) -> IncomeYearlyTotal {
    IncomeYearlyTotal {
        year,
        gross_salary: Money::ZERO,
        holiday_pay: Money::ZERO,
        bonus: Money::ZERO,
        total_gross: Money::ZERO,
        entry_count: 0,
    }
}

fn add(sum: &mut IncomeYearlyTotal, own: &IncomeYearlyTotal) {
    sum.gross_salary = sum.gross_salary.saturating_add(own.gross_salary);
    sum.holiday_pay = sum.holiday_pay.saturating_add(own.holiday_pay);
    sum.bonus = sum.bonus.saturating_add(own.bonus);
    sum.total_gross = sum.total_gross.saturating_add(own.total_gross);
    sum.entry_count += own.entry_count;
}

fn taxable(gross: Money, saved: Money) -> Money {
    gross
        .checked_sub(saved)
        .map_or(Money::ZERO, |rest| rest.max(Money::ZERO))
}

fn estimate(year: i32, gross: Money, saved: Money) -> Option<Estimate> {
    let rates = rates_of(year)?;
    let rest = taxable(gross, saved);
    let (room_amount, room_rate) = room(rates, rest);
    Some(Estimate {
        tax_saved: tax_on(rates, gross).checked_sub(tax_on(rates, rest))?,
        room_amount,
        room_rate,
    })
}

/// The gross per year of the jobs `person` holds.
fn gross_by_year(data: &ProjectData, person: PersonId) -> BTreeMap<i32, IncomeYearlyTotal> {
    let jobs: BTreeSet<_> = data
        .income
        .jobs()
        .into_iter()
        .filter(|job| {
            !data
                .household
                .share_of(&ItemKey::new(ItemKind::Job, job.id), person)
                .is_zero()
        })
        .map(|job| job.id)
        .collect();
    let mut years = BTreeMap::new();
    for entry in data.income.entries().filter(|e| jobs.contains(&e.job_id())) {
        let amounts = entry.amounts();
        let total = years
            .entry(entry.year())
            .or_insert_with(|| empty_total(entry.year()));
        add(
            total,
            &IncomeYearlyTotal {
                year: entry.year(),
                gross_salary: amounts.gross_salary(),
                holiday_pay: amounts.holiday_pay(),
                bonus: amounts.bonus(),
                total_gross: amounts.total_gross(),
                entry_count: 1,
            },
        );
    }
    years
}

fn saved_in(data: &ProjectData, person: PersonId, year: i32) -> Money {
    data.income
        .pension_savings()
        .into_iter()
        .filter(|saving| saving.person == person && saving.date.year() == year)
        .fold(Money::ZERO, |sum, saving| sum.saturating_add(saving.amount))
}

/// The yearly totals, newest first. `data` is the project or the view of
/// `selected`; a household with several adults and nobody selected gets a row
/// per adult under each year.
#[must_use]
pub fn yearly_rows(
    data: &ProjectData,
    selected: Option<PersonId>,
    today_year: i32,
) -> Vec<YearRow> {
    let tax_shown = data.settings.currency == Currency::Eur;
    let adults: Vec<_> = data
        .household
        .people()
        .iter()
        .filter(|person| person.role == Role::Adult)
        .filter(|person| selected.is_none_or(|id| id == person.id))
        .collect();
    let grouped = selected.is_none() && adults.len() > 1;
    let mut by_year: BTreeMap<i32, Vec<PersonYear>> = BTreeMap::new();
    for person in adults {
        let gross = gross_by_year(data, person.id);
        let mut years: BTreeSet<i32> = gross.keys().copied().collect();
        years.extend(
            data.income
                .pension_savings()
                .into_iter()
                .filter(|saving| saving.person == person.id)
                .map(|saving| saving.date.year()),
        );
        for year in years {
            let totals = gross
                .get(&year)
                .cloned()
                .unwrap_or_else(|| empty_total(year));
            let saved = saved_in(data, person.id, year);
            let figures = tax_shown
                .then(|| estimate(year, totals.total_gross, saved))
                .flatten();
            let after_pension = taxable(totals.total_gross, saved);
            by_year.entry(year).or_default().push(PersonYear {
                person_id: person.id,
                name: person.name.clone(),
                totals,
                pension_saved: saved,
                after_pension,
                tax_saved: figures.map(|f| f.tax_saved),
                room_amount: figures.map(|f| f.room_amount),
                room_rate: figures.map(|f| f.room_rate),
            });
        }
    }
    by_year
        .into_iter()
        .rev()
        .map(|(year, people)| {
            let mut totals = empty_total(year);
            let mut pension_saved = Money::ZERO;
            let mut tax_saved: Option<Money> = None;
            let mut taken_off = Money::ZERO;
            for person in &people {
                add(&mut totals, &person.totals);
                pension_saved = pension_saved.saturating_add(person.pension_saved);
                taken_off = taken_off.saturating_add(
                    person
                        .totals
                        .total_gross
                        .checked_sub(person.after_pension)
                        .unwrap_or(Money::ZERO),
                );
                if let Some(own) = person.tax_saved {
                    tax_saved = Some(tax_saved.unwrap_or(Money::ZERO).saturating_add(own));
                }
            }
            let single = (!grouped).then(|| people.first()).flatten();
            let after_pension = taxable(totals.total_gross, taken_off);
            YearRow {
                totals,
                pension_saved,
                after_pension,
                tax_shown,
                current: year == today_year,
                tax_saved,
                room_amount: single.and_then(|p| p.room_amount),
                room_rate: single.and_then(|p| p.room_rate),
                people: if grouped { people } else { Vec::new() },
            }
        })
        .collect()
}

/// What `extra` on top of the recorded savings of `person` in `year` saves and
/// costs.
///
/// # Errors
/// Returns `PensionRatesUnavailable` outside euros or for a year without rates.
pub fn what_if(
    data: &ProjectData,
    year: i32,
    person: PersonId,
    extra: Money,
) -> Result<WhatIf, DomainError> {
    let unavailable = DomainError::PensionRatesUnavailable;
    if data.settings.currency != Currency::Eur {
        return Err(unavailable);
    }
    let Some(rates) = rates_of(year) else {
        return Err(unavailable);
    };
    let gross = gross_by_year(data, person)
        .get(&year)
        .map_or(Money::ZERO, |total| total.total_gross);
    let recorded = taxable(gross, saved_in(data, person, year));
    let saves = tax_on(rates, recorded)
        .checked_sub(tax_on(rates, taxable(recorded, extra)))
        .ok_or(DomainError::PensionSavingAmountInvalid)?;
    let costs = extra
        .checked_sub(saves)
        .ok_or(DomainError::PensionSavingAmountInvalid)?;
    Ok(WhatIf { saves, costs })
}
