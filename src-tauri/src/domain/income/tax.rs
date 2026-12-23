//! The box 1 rates and the figures built on them (CSD-040 REQ-5, REQ-6).

use rust_decimal::Decimal;

use crate::domain::money::Money;

/// One bracket of box 1: the upper limit in whole euros (the limit belongs to
/// the bracket; `None` for the last bracket) and the rate in hundredths of a
/// percent (`3575` is 35.75%).
struct Bracket {
    upper: Option<i64>,
    hundredths: i64,
}

/// The brackets of one year for a person below AOW age.
pub(super) struct YearRates {
    year: i32,
    brackets: &'static [Bracket],
}

/// The box 1 rates, which include the national insurance premiums (CSD-040
/// REQ-5). Sources, all belastingdienst.nl: 2019 to 2024 the pages
/// `.../wps/wcm/connect/fisin/fisin<year>/belastingberekening` (read
/// 23/12/2026); 2025 "Box 1: uitleg en tarieven" and 2026 and 2027
/// "Belastingschijven en tarieven" (read 20/12/2026). A year is added by
/// adding one entry here and its tests (CSD-040 CON-3).
const RATES: [YearRates; 9] = [
    YearRates {
        year: 2019,
        brackets: &[
            Bracket {
                upper: Some(20_384),
                hundredths: 3665,
            },
            Bracket {
                upper: Some(34_300),
                hundredths: 3810,
            },
            Bracket {
                upper: Some(68_507),
                hundredths: 3810,
            },
            Bracket {
                upper: None,
                hundredths: 5175,
            },
        ],
    },
    YearRates {
        year: 2020,
        brackets: &[
            Bracket {
                upper: Some(68_507),
                hundredths: 3735,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2021,
        brackets: &[
            Bracket {
                upper: Some(68_507),
                hundredths: 3710,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2022,
        brackets: &[
            Bracket {
                upper: Some(69_398),
                hundredths: 3707,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2023,
        brackets: &[
            Bracket {
                upper: Some(73_031),
                hundredths: 3693,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2024,
        brackets: &[
            Bracket {
                upper: Some(75_518),
                hundredths: 3697,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2025,
        brackets: &[
            Bracket {
                upper: Some(38_441),
                hundredths: 3582,
            },
            Bracket {
                upper: Some(76_817),
                hundredths: 3748,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2026,
        brackets: &[
            Bracket {
                upper: Some(38_883),
                hundredths: 3575,
            },
            Bracket {
                upper: Some(78_426),
                hundredths: 3756,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
    YearRates {
        year: 2027,
        brackets: &[
            Bracket {
                upper: Some(39_337),
                hundredths: 3584,
            },
            Bracket {
                upper: Some(80_819),
                hundredths: 3802,
            },
            Bracket {
                upper: None,
                hundredths: 4950,
            },
        ],
    },
];

/// The rates of `year`, if the app has them.
pub(super) fn rates_of(year: i32) -> Option<&'static YearRates> {
    RATES.iter().find(|rates| rates.year == year)
}

/// The part of `taxable` in each rate, lowest first. Neighbouring brackets with
/// the same rate count as one.
fn portions(rates: &YearRates, taxable: Decimal) -> Vec<(Decimal, Decimal)> {
    let mut lower = Decimal::ZERO;
    let mut parts: Vec<(Decimal, Decimal)> = Vec::new();
    for bracket in rates.brackets {
        let upper = bracket.upper.map(Decimal::from);
        let top = upper.map_or(taxable, |limit| taxable.min(limit));
        let part = (top - lower).max(Decimal::ZERO);
        let rate = Decimal::new(bracket.hundredths, 2);
        match parts.last_mut() {
            Some(last) if last.1 == rate => last.0 += part,
            _ => parts.push((part, rate)),
        }
        if let Some(limit) = upper {
            lower = limit;
        }
    }
    parts
}

/// The tax on `taxable`, rounded once (CSD-000 CON-8).
pub(super) fn tax_on(rates: &YearRates, taxable: Money) -> Money {
    let exact: Decimal = portions(rates, taxable.value())
        .into_iter()
        .map(|(part, rate)| part * rate / Decimal::ONE_HUNDRED)
        .sum();
    Money::round_half_up(exact).unwrap_or(Money::LARGEST)
}

/// The part of `taxable` taxed at the highest rate that applies, and that rate
/// in percent. 0.00 at the lowest rate when nothing is taxable.
pub(super) fn room(rates: &YearRates, taxable: Money) -> (Money, Decimal) {
    let parts = portions(rates, taxable.value());
    let (part, rate) = parts
        .iter()
        .rev()
        .find(|(part, _)| *part > Decimal::ZERO)
        .or_else(|| parts.first())
        .copied()
        .unwrap_or_default();
    (Money::round_half_up(part).unwrap_or(Money::LARGEST), rate)
}
