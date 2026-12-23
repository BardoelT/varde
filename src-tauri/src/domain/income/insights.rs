//! The yearly series behind the Income Insights chart (CSD-006).

use std::collections::BTreeMap;

use crate::domain::money::Money;
use rust_decimal::Decimal;
use serde::Serialize;

use crate::domain::charts::{percent_label, stack_from_zero, ChartYear, Marker, Piece, Rounding};
use crate::domain::common::ColourSlot;
use crate::domain::money::percent_of;

use super::{Entry, Income, IncomeYearlyTotal, Job, YearRow};
use crate::domain::common::{series_years, YearMonth};

/// One year of the insights chart: sums over all jobs, whether the year is
/// still running, and its growth against the year before (CSD-006).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IncomeInsightsYear {
    /// The calendar year.
    pub year: i32,
    /// Gross salary.
    pub gross_salary: Money,
    /// Holiday pay.
    pub holiday_pay: Money,
    /// Bonus.
    pub bonus: Money,
    /// Gross salary, holiday pay and bonus together.
    pub total_gross: Money,
    /// Number of entries in the year.
    pub entry_count: usize,
    /// Whether the year is still running, so its figures cover only part of it.
    pub is_partial: bool,
    /// Percent with two decimals, `None` when there is nothing to compare.
    pub growth_percent: Option<Decimal>,
    /// The growth as the chart shows it: "+6.42%", "-2.50%", "0.00%" or a dash
    /// (CSD-006 REQ-8).
    pub growth_label: String,
    /// The stacked pieces of the bar, bottom to top (CSD-025 section 5).
    pub pieces: Vec<Piece>,
    /// The pension savings of the year (CSD-006 REQ-27).
    pub pension_saved: Money,
    /// The total gross minus those savings (CSD-040 REQ-15).
    pub after_pension: Money,
    /// The line at gross after pension, in a year with entries (CSD-006 REQ-25).
    pub marker: Option<Marker>,
    /// The stacked pieces of the bar in the view By job, one per job with a
    /// total gross other than 0.00, in the order of the job series (CSD-006 REQ-21).
    pub job_pieces: Vec<Piece>,
    /// The total gross of each job that has an entry in the year, in the order
    /// of the job series, for the tooltip (CSD-006 REQ-23).
    pub job_totals: Vec<IncomeJobTotal>,
}

/// The total gross of one job in one year (CSD-006 REQ-23).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IncomeJobTotal {
    /// The legend key of the job series.
    pub series: String,
    /// Gross salary, holiday pay and bonus of the job's entries in the year.
    pub total_gross: Money,
}

/// One job in the view By job: the legend entry (CSD-006 REQ-20).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IncomeJobSeries {
    /// The legend key, also the `series` of its pieces.
    pub key: String,
    /// The employer, with the title or the start date when that tells two jobs
    /// of one employer apart.
    pub name: String,
    /// The stored colour of the job (CSD-001 REQ-33).
    pub colour_slot: ColourSlot,
}

fn job_key(job: &Job) -> String {
    format!("job-{}", job.id)
}

impl ChartYear for IncomeInsightsYear {
    fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    fn marker(&self) -> Option<&Marker> {
        self.marker.as_ref()
    }
}

/// Takes the pension savings of `rows` (the yearly totals of the same persons)
/// off the chart: the marker moves to gross after pension, and what was taken
/// off hangs from the top of the bar in both views (CSD-006 REQ-25, REQ-26).
pub fn add_pension(years: &mut [IncomeInsightsYear], rows: &[YearRow]) {
    for year in years {
        let Some(row) = rows.iter().find(|row| row.totals.year == year.year) else {
            continue;
        };
        year.pension_saved = row.pension_saved;
        if year.entry_count == 0 {
            continue;
        }
        let taken_off = row
            .totals
            .total_gross
            .checked_sub(row.after_pension)
            .unwrap_or(Money::ZERO);
        let after = year
            .total_gross
            .checked_sub(taken_off)
            .map_or(Money::ZERO, |rest| rest.max(Money::ZERO));
        year.after_pension = after;
        year.marker = Some(Marker::at(after));
        if after < year.total_gross {
            let piece = Piece {
                series: "pension".to_owned(),
                low: after,
                high: year.total_gross,
                hangs: true,
                rounding: Rounding::Top,
            };
            year.pieces.push(piece.clone());
            year.job_pieces.push(piece);
        }
    }
}

impl Income {
    /// One figure set per calendar year from the first entry up to and
    /// including the later of the current year and the latest entry, at most 50
    /// years back from it, oldest first (CSD-006 REQ-2). An older entry has no
    /// slot but still counts in the yearly totals. Years without entries are
    /// zero. The current year is partial and its growth is as REQ-29 says; a
    /// year without entries or after one has no growth. A year after the
    /// current year is not partial.
    #[must_use]
    pub fn insights(&self, today: YearMonth) -> Vec<IncomeInsightsYear> {
        let totals: BTreeMap<i32, IncomeYearlyTotal> = self
            .yearly_totals()
            .into_iter()
            .map(|total| (total.year, total))
            .collect();
        let ordered = self.job_order();
        let mut by_job: BTreeMap<(i32, String), Money> = BTreeMap::new();
        for entry in self.entries() {
            let slot = by_job
                .entry((entry.year(), entry.job_id().to_string()))
                .or_insert(Money::ZERO);
            *slot = slot.saturating_add(entry.amounts().total_gross());
        }
        let mut series: Vec<IncomeInsightsYear> = Vec::new();
        for year in series_years(totals.keys().copied(), today.year()) {
            let job_totals: Vec<IncomeJobTotal> = ordered
                .iter()
                .filter_map(|job| {
                    by_job
                        .get(&(year, job.id.to_string()))
                        .map(|total| IncomeJobTotal {
                            series: job_key(job),
                            total_gross: *total,
                        })
                })
                .collect();
            let job_pieces = stack_from_zero(
                job_totals
                    .iter()
                    .map(|total| (total.series.clone(), total.total_gross)),
            );
            let (gross_salary, holiday_pay, bonus, total_gross, entry_count) =
                totals.get(&year).map_or_else(
                    || (Money::ZERO, Money::ZERO, Money::ZERO, Money::ZERO, 0),
                    |t| {
                        (
                            t.gross_salary,
                            t.holiday_pay,
                            t.bonus,
                            t.total_gross,
                            t.entry_count,
                        )
                    },
                );
            let is_partial = year == today.year();
            let previous = if is_partial {
                self.comparison_for_current_year(year)
            } else {
                totals.get(&(year - 1)).map(|t| t.total_gross)
            };
            let growth_percent = match previous {
                Some(previous) if entry_count > 0 => total_gross
                    .checked_sub(previous)
                    .and_then(|change| percent_of(change, previous)),
                _ => None,
            };
            let pieces = stack_from_zero([
                ("salary".to_owned(), gross_salary),
                ("holiday".to_owned(), holiday_pay),
                ("bonus".to_owned(), bonus),
            ]);
            series.push(IncomeInsightsYear {
                year,
                gross_salary,
                holiday_pay,
                bonus,
                total_gross,
                entry_count,
                is_partial,
                growth_percent,
                growth_label: percent_label(growth_percent),
                pieces,
                pension_saved: Money::ZERO,
                after_pension: total_gross,
                marker: (entry_count > 0).then(|| Marker::at(total_gross)),
                job_pieces,
                job_totals,
            });
        }
        series
    }

    /// What the total gross of the current year is compared with (CSD-006
    /// REQ-29). With paychecks only, that is the paychecks of the year before
    /// up to the latest month paid this year; an annual statement in either
    /// year cannot be split, so then it is the whole year before.
    fn comparison_for_current_year(&self, year: i32) -> Option<Money> {
        let before = year - 1;
        let has_statement = self
            .entries()
            .any(|e| matches!(e, Entry::AnnualStatement(_)) && [year, before].contains(&e.year()));
        let last_month = self
            .paychecks
            .iter()
            .map(|p| p.month)
            .filter(|month| month.year() == year)
            .map(YearMonth::month)
            .max();
        self.entries()
            .filter(|e| e.year() == before)
            .filter(|e| match e {
                Entry::Paycheck(p) if !has_statement => {
                    last_month.is_some_and(|last| p.month.month() <= last)
                }
                _ => true,
            })
            .map(|e| e.amounts().total_gross())
            .reduce(Money::saturating_add)
    }

    /// Jobs in the order of the job series: start date, oldest first, then
    /// employer name ignoring case, then id (CSD-006 REQ-20).
    fn job_order(&self) -> Vec<&Job> {
        let mut jobs: Vec<&Job> = self.jobs.iter().collect();
        jobs.sort_by(|a, b| {
            a.start_date
                .cmp(&b.start_date)
                .then_with(|| a.employer.to_lowercase().cmp(&b.employer.to_lowercase()))
                .then_with(|| a.id.to_string().cmp(&b.id.to_string()))
        });
        jobs
    }

    /// The job series of the years given: every job with an entry in one of
    /// them, in order, each named so that no two series share a name where the
    /// title or the start date can tell them apart (CSD-006 REQ-20).
    #[must_use]
    pub fn job_series(&self, years: &[IncomeInsightsYear]) -> Vec<IncomeJobSeries> {
        let present: Vec<&Job> = self
            .job_order()
            .into_iter()
            .filter(|job| {
                let key = job_key(job);
                years
                    .iter()
                    .any(|year| year.job_totals.iter().any(|total| total.series == key))
            })
            .collect();
        present
            .iter()
            .map(|job| IncomeJobSeries {
                key: job_key(job),
                name: job_name(job, &present),
                colour_slot: job.colour_slot,
            })
            .collect()
    }
}

/// "Employer", "Employer (Title)" or "Employer (dd/mm/yyyy)" (CSD-006 REQ-20).
fn job_name(job: &Job, all: &[&Job]) -> String {
    let same_employer = |other: &&&Job| {
        other.id != job.id && other.employer.to_lowercase() == job.employer.to_lowercase()
    };
    if !all.iter().any(|other| same_employer(&other)) {
        return job.employer.clone();
    }
    let title_is_unique = job.title.as_ref().is_some_and(|title| {
        !all.iter().any(|other| {
            same_employer(&other)
                && other
                    .title
                    .as_ref()
                    .is_some_and(|t| t.to_lowercase() == title.to_lowercase())
        })
    });
    if let (Some(title), true) = (&job.title, title_is_unique) {
        return format!("{} ({title})", job.employer);
    }
    let date = job
        .start_date
        .format(time::macros::format_description!("[day]/[month]/[year]"))
        .unwrap_or_default();
    format!("{} ({date})", job.employer)
}
