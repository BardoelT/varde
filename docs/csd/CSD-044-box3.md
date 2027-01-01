---
id: CSD-044
title: Box 3
status: approved
owner: Thijs Bardoel
version: 0.4
last_updated: 01/01/2027
related: [CSD-000, CSD-002, CSD-003, CSD-005, CSD-009, CSD-011, CSD-015, CSD-017, CSD-020, CSD-041]
---

# CSD-044: Box 3

## 1. Intent
Dutch households pay box 3 tax on wealth above a tax-free amount (heffingsvrij vermogen), measured on 1 January. This capability shows, per year, how the wealth in the project compares with that amount and what was counted. It is an indication, not tax advice. It is GitHub issue 145.

## 2. Scope
### 2.1 In scope
- A table on the Ratios page, its settings, and the choices on accounts, debts and houses.

### 2.2 Non-goals
- NG-1: An estimate of the tax, or of a return on the wealth.
- NG-2: Editing the amounts in the app, or fetching them.
- NG-3: Box 3 per person, or the split of the base between partners.
- NG-4: The box 3 system planned from 2029.
- NG-5: Rules the app cannot know, such as exempt green savings or a student loan that may become a gift. The user excludes such an item.

## 3. Definitions
| Term | Meaning |
|---|---|
| **1 January of a year** | The balances at the end of the year before, as the charts of the areas show them: per account the latest record of that year. |
| **Box 3 wealth** | The counted assets minus the counted debts above the debt threshold. |
| **Second home** | A house the user marked as such. Every other house is an own home. |

## 4. Requirements

**REQ-1: The setting** *(state-driven)*
While the currency is EUR, the Settings page shall offer "Show box 3", off in a new project. The box 3 panel and the box 3 fields of the forms are shown only while it is on and the currency is EUR.

```gherkin
@AC-1.1
Scenario: Off or not in euros
  Given box 3 is off, or the currency is USD
  Then there are no box 3 years

@AC-1.2
Scenario: Nothing is shown while off
  Given box 3 is off
  Then the Ratios page has no box 3 panel and the forms no box 3 field
```

**REQ-2: Fiscal partners** *(state-driven)*
While box 3 is on and the household has two or more adults, the Settings page shall offer "Fiscal partners", on by default, which doubles the tax-free amount and the debt threshold.

```gherkin
@AC-2.1
Scenario: Partners double the amounts
  Given two adults
  Then the tax-free amount of 2025 is 115,368.00
  And with "Fiscal partners" off it is 57,684.00

@AC-2.2
Scenario: A setting is saved
  When the user turns "Show box 3" off
  Then the choice is saved in the project and the panel disappears
```

**REQ-3: Choices on items** *(ubiquitous)*
The forms of bank accounts, investment accounts and debts shall offer "Exclude from box 3", and the form of a house "Second home (counts for box 3)", all off by default.

**REQ-4: The years** *(ubiquitous)*
The table shall hold, newest first, every year from 2018 up to the next 1 January for which the amounts of section 5 are known and a counted item has a balance, with the columns Year, Box 3 wealth, Tax-free amount and Room left. Room left is the tax-free amount minus the wealth, shown as a number alone; it is negative when the wealth is above the tax-free amount. It looks and works like the yearly totals of Income: the page shows the newest five years, and "See all years" opens all of them with a Back button.

```gherkin
@AC-4.1
Scenario: A year shows the balances of the year before
  Given bank balances in 2017 and 2025, and today in 2026
  Then the table holds 2027, 2026 and 2018

@AC-4.2
Scenario: The rows are shown as computed
  Then each year is one row

@AC-4.3
Scenario: Older years
  Given six years
  Then the Ratios page shows five and "See all years" shows all of them
```

**REQ-5: Provisional** *(state-driven)*
While the year before a row has not ended, the app shall use the latest balance of each account and mark the row "Provisional".

```gherkin
@AC-5.1
Scenario: The next 1 January
  Given today in 2026 and balances only up to 2025
  Then 2027 is provisional and uses the 2025 balances
```

**REQ-6: What counts** *(ubiquitous)*
The assets shall be the bank accounts, investment accounts and second homes; the debts shall be student loans, other debts, loans linked to no house, and mortgages and loans linked to a second home. An excluded item, an own home, a mortgage or loan linked to an own home, and a mortgage linked to no house do not count. An overdrawn account counts as a debt.

```gherkin
@AC-6.1
Scenario: Houses and their debts
  Given an own home with a mortgage, a second home with a mortgage, and a loan without a house
  Then the second home, its mortgage and the loan count

@AC-6.2
Scenario: Excluded items
  Given an excluded account and an excluded debt
  Then neither counts
```

**REQ-7: The debt threshold** *(ubiquitous)*
The counted debts shall be subtracted only for the part above the debt threshold of the year.

```gherkin
@AC-7.1
Scenario: Debts under the threshold
  Given 3,500.00 of counted debts on 1 January 2026
  Then nothing is subtracted
```

**REQ-8: Breakdown and household** *(event-driven)*
When the user opens a year line, the app shall show below it the items counted with their amounts, the debt threshold, the amount subtracted, and the items left out with the reason. The table is for the whole household and is hidden while one person is chosen (CSD-041).

```gherkin
@AC-8.1
Scenario: A year is chosen
  When the user chooses 2027
  Then its counted and left out items are listed
  And choosing it again closes the list
```

## 5. Interfaces and contracts
Commands: `get_box3` (the table and its settings), `get_box3_marks` (for the forms) and `set_box3_settings`; the create and update commands of bank accounts, investment accounts, debts and houses take an optional `box3`. File fields: CSD-002 REQ-42.

Amounts per person, in EUR, built into the app and extended with a release. The Belastingdienst publishes them per year.

| Year | Tax-free amount | Debt threshold |
|---|---|---|
| 2018 | 30,000 | 3,000 |
| 2019 | 30,360 | 3,100 |
| 2020 | 30,846 | 3,100 |
| 2021 | 50,000 | 3,200 |
| 2022 | 50,650 | 3,200 |
| 2023 | 57,000 | 3,400 |
| 2024 | 57,000 | 3,700 |
| 2025 | 57,684 | 3,800 |
| 2026 | 59,357 | 3,800 |
| 2027 | 60,280 | 3,900 |

## 6. Constraints
- CON-1: Rust computes every figure (CSD-000).
- CON-2: No network access.

## 7. Verification
`domain/box3/tests.rs` covers AC-1.1, AC-2.1, AC-4.1, AC-5.1, AC-6.1, AC-6.2 and AC-7.1; `ui/tests/box3.test.js` AC-1.2, AC-2.2, AC-4.2, AC-4.3 and AC-8.1.

## 8. Open questions
- OQ-1: The debt threshold of 2018 (3,000) is not confirmed on an official page. Two Belastingdienst pages disagree for 2023: the calculation page states 3,400, which is used, and the return guide 3,200.

## 9. Changelog
- 0.4 (01/01/2027): the last column is "Room left" and holds only the number, negative when above the tax-free amount (REQ-4); approved by the owner.
- 0.3 (01/01/2027): the table moved from the Net worth page to the Ratios page, below the ratios; approved by the owner.
- 0.2 (31/12/2026): the table follows the yearly totals of Income: rows that open in place, five years on the page and "See all years" (REQ-4, AC-4.3, REQ-8); approved by the owner.
- 0.1 (31/12/2026): first version, from GitHub issue 145 and the grill-me interview; approved by the owner.
