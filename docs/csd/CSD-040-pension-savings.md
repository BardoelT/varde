---
id: CSD-040
title: Pension savings and the tax they save
status: approved
owner: Thijs Bardoel
version: 0.7
last_updated: 23/12/2026
related: [CSD-000, CSD-001, CSD-002, CSD-003, CSD-022, CSD-028, CSD-029, CSD-030, CSD-039, CSD-041]
---

# CSD-040: Pension savings and the tax they save

## 1. Intent
Putting money into a pension lowers the taxable income of that year, and the gain is largest for the part taxed at the highest rate. This capability lets an adult record what they put in, shows per year what that saved in box 1 tax and how much income is still taxed at their highest rate, and answers what a further amount would cost and save (GitHub issue 125). It is an estimate on the box 1 rates only, not tax advice.

## 2. Scope
### 2.1 In scope
- A new entry type "Pension saving" on the Income page: person, date, amount and an optional note.
- Four more columns in "Yearly totals": pension saved, gross after pension, tax saved and room in the top bracket.
- Gross after pension on the Income insights chart (CSD-006 REQ-25 to REQ-28).
- A year that opens to one row per adult when the household has several adults.
- A what-if line under "Yearly totals".
- The box 1 rates of 2019 to 2027 for people below AOW age.

### 2.2 Non-goals
- NG-1: Tax credits (heffingskortingen). They are a later capability.
- NG-2: Any other deduction, a fiscal partner, the rates for people at or above AOW age, the 30% ruling, mortgage interest, box 2 and box 3.
- NG-3: The pension limit (jaarruimte), a recommended amount, or advice.
- NG-4: A tax amount or net income column, and a separate tab or page for tax.
- NG-5: A link between a pension saving and a job. Contributions withheld from the salary are not recorded here.
- NG-6: Tracking the pension pot as wealth. Dashboard, Net worth and Ratios do not change.
- NG-7: Storing the what-if amount.
- NG-8: Rates before 2019, and any network call to fetch rates.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Pension saving** | A record of money an adult put into a pension themselves. It counts in the calendar year of its date. |
| **Gross** | The total gross of one person's jobs in one year (CSD-001 REQ-11). |
| **Saved amount** | The sum of one person's pension savings in one year. |
| **Gross after pension** | The total gross of a year minus, for each person, their saved amount up to their own gross. It is never below 0.00. For one adult it equals the taxable income. |
| **Taxable income** | Gross minus saved amount, never below 0.00. |
| **Tax** | The sum over the brackets of rate times the part of the taxable income in that bracket, rounded once (CSD-000 CON-8). A bracket limit belongs to the bracket below it. |
| **Tax saved** | The tax on the gross minus the tax on the taxable income, both rounded. |
| **Room** | The part of the taxable income that is taxed at the highest rate that applies to it, with that rate. Neighbouring brackets with the same rate count as one. |

## 4. Requirements

### 4.0 Overview
```mermaid
flowchart LR
    E[Paychecks and statements] --> G[Gross per adult and year]
    P[Pension savings] --> S[Saved amount per adult and year]
    G --> T[Tax saved and room]
    S --> T
    T --> Y[Yearly totals]
    T --> W[What-if line]
```

**REQ-1: Record a pension saving** *(event-driven)*
When the user adds an entry of the type "Pension saving" in "Entries", the app shall ask for an adult, a date (`dd/mm/yyyy`), an amount and an optional note, and save the record. With one adult the app shall not ask for the person. The button for adding entries shall be available when the project has a job or a pension saving.

```gherkin
@AC-1.1
Scenario: Add a pension saving
  Given "Alex" and "Sam" are adults
  When the user adds a pension saving for "Sam" dated 15/03/2026 of 5000.00
  Then the entries show a "Pension saving" of "Sam" dated 15/03/2026 with 5000.00

@AC-1.2
Scenario: Only adults
  Given the household has a child "Kim"
  When the user adds a pension saving
  Then "Kim" cannot be chosen

@AC-1.3
Scenario: Several in one year
  Given "Sam" has a pension saving of 5000.00 dated 15/03/2026
  When the user adds one of 1000.00 dated 20/11/2026
  Then both are listed
```

**REQ-2: A faulty pension saving** *(unwanted behaviour)*
If the amount is not a number or is not above 0.00, or the date is not valid, or the person is not an adult of the household, then the app shall reject the record, save nothing and show a message.

```gherkin
@AC-2.1
Scenario Outline: Rejected input
  When the user saves a pension saving with <field> "<value>"
  Then it is rejected with the error code "<code>"

  Examples:
    | field  | value      | code                          |
    | amount | 0.00       | PENSION_SAVING_AMOUNT_INVALID |
    | amount | -5.00      | PENSION_SAVING_AMOUNT_INVALID |
    | amount | abc        | PENSION_SAVING_AMOUNT_INVALID |
    | date   | 31/02/2026 | PENSION_SAVING_DATE_INVALID   |

@AC-2.2
Scenario: More than the income is accepted
  Given "Sam" has a gross of 50000.00 in 2026
  When the user adds a pension saving of 60000.00 for "Sam" in 2026
  Then it is saved
```

**REQ-3: Edit and delete** *(event-driven)*
When the user edits or deletes a pension saving, the app shall change the record under the rules of REQ-1 and REQ-2, ask for confirmation before deleting (CSD-001 REQ-31), and make each change an undoable step.

```gherkin
@AC-3.1
Scenario: Edit and undo
  Given a pension saving of 5000.00
  When the user changes it to 4000.00 and then undoes
  Then it shows 5000.00 again
```

**REQ-4: A person with pension savings** *(unwanted behaviour)*
If the user deletes a person who has a pension saving, or changes that person to a child, then the app shall refuse, as for other things a person owns (CSD-041 REQ-5).

```gherkin
@AC-4.1
Scenario: Delete is blocked
  Given "Sam" has a pension saving
  When the user deletes "Sam"
  Then it is refused with the error code "PERSON_HAS_ITEMS"
```

**REQ-5: The rates** *(ubiquitous)*
The app shall calculate with these box 1 rates for people below AOW age, which include the national insurance premiums, and with no others.

| Year | Up to and including | Rate | Up to and including | Rate | Up to and including | Rate | Above | Rate |
|---|---|---|---|---|---|---|---|---|
| 2019 | 20,384 | 36.65% | 34,300 | 38.10% | 68,507 | 38.10% | 68,507 | 51.75% |
| 2020 | 68,507 | 37.35% | | | | | 68,507 | 49.50% |
| 2021 | 68,507 | 37.10% | | | | | 68,507 | 49.50% |
| 2022 | 69,398 | 37.07% | | | | | 69,398 | 49.50% |
| 2023 | 73,031 | 36.93% | | | | | 73,031 | 49.50% |
| 2024 | 75,518 | 36.97% | | | | | 75,518 | 49.50% |
| 2025 | 38,441 | 35.82% | 76,817 | 37.48% | | | 76,817 | 49.50% |
| 2026 | 38,883 | 35.75% | 78,426 | 37.56% | | | 78,426 | 49.50% |
| 2027 | 39,337 | 35.84% | 80,819 | 38.02% | | | 80,819 | 49.50% |

Sources, all belastingdienst.nl: 2019 to 2024 `.../wps/wcm/connect/fisin/fisin<year>/belastingberekening` (read 23/12/2026); 2025 "Box 1: uitleg en tarieven" and 2026 and 2027 "Belastingschijven en tarieven" (read 20/12/2026).

**REQ-6: Tax saved and room per adult** *(ubiquitous)*
For each adult and each year with rates, the app shall calculate the tax saved and the room on that adult's own gross and saved amount.

```gherkin
@AC-6.1
Scenario Outline: Tax saved and room
  Given an adult with a gross of <gross> and a saved amount of <saved> in <year>
  When the figures are requested
  Then the tax saved is <tax_saved>
  And the room is <room> at <rate>

  Examples:
    | year | gross     | saved    | tax_saved | room     | rate   |
    | 2026 | 50000.00  | 0.00     | 0.00      | 11117.00 | 37.56% |
    | 2026 | 50000.00  | 5000.00  | 1878.00   | 6117.00  | 37.56% |
    | 2026 | 50000.00  | 15000.00 | 5563.72   | 35000.00 | 35.75% |
    | 2026 | 50000.00  | 60000.00 | 18076.22  | 0.00     | 35.75% |
    | 2019 | 50000.00  | 0.00     | 0.00      | 29616.00 | 38.10% |
```

**REQ-7: Yearly totals columns** *(ubiquitous)*
"Yearly totals" shall show, after "Total gross", the columns "Pension saved", "Gross after pension", "Tax saved" and "Room in top bracket" (amount and rate). A year with a pension saving and no income shall have a row, with gross after pension, tax saved and room 0.00.

```gherkin
@AC-7.1
Scenario: The columns
  Given one adult with a gross of 50000.00 and a saved amount of 5000.00 in 2026
  When the user opens "Yearly totals"
  Then the row 2026 shows pension saved 5000.00, gross after pension 45000.00, tax saved 1878.00 and room "6117.00 at 37.56%"

@AC-7.2
Scenario: A record without income
  Given a pension saving of 1000.00 in 2025 and no income in 2025
  Then there is a row 2025 with pension saved 1000.00, gross after pension 0.00 and tax saved 0.00
```

**REQ-8: A year without rates** *(unwanted behaviour)*
If a year has no rates in REQ-5, then the app shall show "—" for its tax saved and room, and still show its income and pension saved.

```gherkin
@AC-8.1
Scenario: 2018
  Given an annual statement for 2018
  Then the row 2018 shows "—" for tax saved and room
```

**REQ-9: Several adults** *(state-driven)*
While the person filter is "Household" and the household has more than one adult, each year row shall show the household totals, with the room left empty, and shall open to one row per adult who has income or a pension saving that year. The household tax saved shall be the sum of the adults' tax saved. The current year shall start open and every other year closed. With one adult, or one person selected, the rows shall not open and close, and show that person's figures.

```gherkin
@AC-9.1
Scenario: Household row and details
  Given "Alex" and "Sam" each have a gross of 50000.00 in 2026
  And "Alex" saved 2000.00 and "Sam" saved 5000.00
  When the user opens "Yearly totals"
  Then the row 2026 shows pension saved 7000.00 and tax saved 2629.20 with no room
  And it is open, with a row "Alex" (tax saved 751.20, room 9117.00 at 37.56%)
  And a row "Sam" (tax saved 1878.00, room 6117.00 at 37.56%)

@AC-9.2
Scenario: Closing a year
  When the user closes the row 2026
  Then the rows "Alex" and "Sam" of 2026 are hidden

@AC-9.3
Scenario: One person selected
  When the user selects "Sam"
  Then the row 2026 shows Sam's figures and cannot be opened
```

**REQ-10: What-if** *(event-driven)*
When the user enters an extra amount above 0.00 in the what-if line under "Yearly totals", with a year that has rates (default: the current year) and an adult, the app shall show the tax it saves on top of what is recorded and what it costs (the amount minus that tax saved). The amount shall not be stored, and shall not change the columns.

```gherkin
@AC-10.1
Scenario Outline: What an extra saving costs
  Given "Sam" has a gross of 50000.00 and a saved amount of <saved> in 2026
  When the user enters <extra>
  Then the line shows that it saves <saves> and costs <costs>

  Examples:
    | saved   | extra    | saves   | costs   |
    | 0.00    | 5000.00  | 1878.00 | 3122.00 |
    | 5000.00 | 10000.00 | 3685.72 | 6314.28 |
```

**REQ-11: Only for euros** *(state-driven)*
While the project currency is not EUR, the app shall record and show pension savings, and shall hide the columns "Tax saved" and "Room in top bracket" and the what-if line.

```gherkin
@AC-11.1
Scenario: A project in dollars
  Given the project currency is USD
  Then "Yearly totals" shows "Pension saved" and no tax columns or what-if line
```

**REQ-12: Note** *(ubiquitous)*
Under the table the app shall show "Estimate, not tax advice. Tax credits and your pension limit (jaarruimte) are not included."

**REQ-13: The project file** *(ubiquitous)*
Pension savings shall be stored in the project file as `format_version` 9. An older file shall open with none and shall not be rewritten until the next save (CSD-002 REQ-39). A version 9 file with an invalid record shall be rejected with `PROJECT_INVALID_FILE`.

```gherkin
@AC-13.1
Scenario: Round trip
  Given a project with a pension saving
  When it is saved and opened again
  Then the pension saving is the same

@AC-13.2
Scenario: An older file
  Given a version 8 file
  When it is opened
  Then it has no pension savings and the file on disk is unchanged
```

**REQ-14: Display rules** *(ubiquitous)*
Amounts shall follow the number format (CSD-029) and discrete mode (CSD-030), every text shall have a Dutch version (CSD-022), and pension savings shall follow the period filter of the entries table (CSD-028). While a job is selected in the job filter, no pension saving is listed.

**REQ-15: Gross after pension** *(ubiquitous)*
The app shall show gross after pension (section 3) for every year of "Yearly totals", whatever the currency and whether or not the year has rates. A year without a pension saving shows the total gross. With several adults, each adult row shows that adult's figure, and the household row the total gross minus what is taken off for each adult.

```gherkin
@AC-15.1
Scenario: Saving more than the gross
  Given an adult with a gross of 50000.00 and a saved amount of 60000.00 in 2026
  Then the row 2026 shows gross after pension 0.00

@AC-15.2
Scenario: One adult's excess does not lower another's figure
  Given "Alex" has a gross of 50000.00 and saved 0.00 in 2026
  And "Sam" has a gross of 20000.00 and saved 30000.00 in 2026
  Then the row 2026 shows gross after pension 50000.00

@AC-15.3
Scenario: No rates and no euros
  Given a project in USD with a gross of 50000.00 and a saved amount of 5000.00 in 2018
  Then the row 2018 shows gross after pension 45000.00
```

## 5. Interfaces and contracts
- `add_pension_saving(person_id, date, amount, note)`, `update_pension_saving(id, person_id, date, amount, note)`, `delete_pension_saving(id)`, `list_pension_savings(filter?, person?)`.
- `yearly_totals(person?)` also returns per year `pension_saved`, `after_pension`, `tax_shown` (false outside euros), `current`, `tax_saved`, `room_amount`, `room_rate` (null for a year without rates) and, for several adults, `people` with the same figures per adult.
- `pension_what_if(year, person_id, amount)` returns `saves` and `costs`.
- Error codes: `PENSION_SAVING_AMOUNT_INVALID`, `PENSION_SAVING_DATE_INVALID`, `PENSION_SAVING_OWNER_NOT_ADULT`, `PENSION_SAVING_NOT_FOUND`.
- Project file: `income.pension_savings`, a list of `{ id, person, date, amount, note }`, the date in ISO 8601.

## 6. Constraints
- CON-1: Money and rates are `Decimal`. Tax is rounded once per tax figure (CSD-000 CON-8).
- CON-2: Rust computes every figure shown, including the household sums (`CLAUDE.md`).
- CON-3: The rates live in one module of `domain/income/` with their sources. A year is added with one entry and its tests.
- CON-4: No new dependency, permission or network access.

## 7. Verification
| Check | Command | Covers |
|---|---|---|
| Domain and file | `cargo test test_csd040_` | REQ-2 to REQ-6, REQ-8 to REQ-11, REQ-13 |
| Golden files | `cargo test golden` | REQ-7, REQ-13 |
| Display | `npm test` (filter `test_csd040_`) | REQ-1, REQ-3, REQ-7 to REQ-12, REQ-14 |

## 8. Open questions
- OQ-1: (resolved 23/12/2026) The 2027 rates are used as the Belastingdienst publishes them.
- OQ-2: Should quick search (CSD-039) find pension savings? Blocks: nothing.
- OQ-3: Rates before 2019 have no source yet. Blocks: nothing.

Amended with this CSD: CSD-001 (NG-1, REQ-11, REQ-23, REQ-31, REQ-35), CSD-002 (format 9), CSD-018 (NG-1), CSD-041 (REQ-5). CSD-039 follows if OQ-2 is yes.

## 9. Changelog
- 0.7 (23/12/2026): Wording (GitHub issue 132): the tabs, buttons and messages on screen say "Balances" for investments, bank accounts and debts, and "Entries" for income. Approved by the owner.
- 0.6 (23/12/2026): "Gross after pension" column in "Yearly totals" and on the Income insights chart (scope, section 3, REQ-7, new REQ-15, GitHub issue 133). Approved by the owner.
- 0.5 (23/12/2026): Approved by the owner.
- 0.4 (23/12/2026): Rewritten from a second interview (GitHub issue 125). Pension savings are stored records, the figures sit in "Yearly totals" instead of a separate tab, years open to one row per adult, and a what-if line replaces the typed saving per row. Requirement IDs start again, as no earlier draft was committed.
- 0.1 to 0.3 (20/12/2026): Drafts of an "Income tax" tab, not committed.
