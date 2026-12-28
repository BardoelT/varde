---
id: CSD-037
title: Budgets
status: approved
owner: Thijs Bardoel
version: 0.8
last_updated: 27/12/2026
related: [CSD-000, CSD-002, CSD-036, CSD-003, CSD-022, CSD-027, CSD-029, CSD-030, CSD-032, CSD-033, CSD-035]
---

# CSD-037: Budgets

> Tabs: the tabs of the Transactions page are set by CSD-035 (Page tabs). This CSD adds the tab "Budgets" there (REQ-1).

## 1. Intent
The Transactions page (CSD-032, CSD-033) shows what was spent per category, but not what the owner meant to spend. This capability lets the owner set a monthly budget per category and see, for one month at a time, how much of each budget is spent and what is left. A budget is not always the same every month, so the owner chooses when setting it whether the amount holds for this month only, from this month on, or for all months. It comes from GitHub issue 82, and it reverses the earlier non-goal on budgets (CSD-032 NG-6). It is for one person keeping a private, local history, and it follows the categories the owner already keeps. GitHub issue 139 adds a suggestion: budgets proposed from the spending of the past year, which the owner reviews before anything is stored.

## 2. Scope
### 2.1 In scope
- The tab "Budgets" on the Transactions page: a choice between a Month view and a Year view; the Month view shows one month at a time, a row per category with its budget, the spending, what remains and a bar, a row "Not budgeted" and a total; the Year view shows one year at a time as a grid of the budget of every category in every month (REQ-18 to REQ-22).
- Setting and removing the budget of a category for this month only, from this month on, or for all months.
- Suggesting budgets from the average monthly spending of the last complete months, and applying the chosen ones from the month shown on (REQ-23 to REQ-28).
- Storage of the budgets as a section of the project file (CSD-002), and the consequences for category changes (CSD-032), undo (CSD-027), the currency confirmation (CSD-003), Discrete mode (CSD-030), the language (CSD-022) and the example project.

### 2.2 Non-goals
- NG-1: Carrying unused budget over to the next month.
- NG-2: Alerts and notifications when a budget is nearly spent or exceeded.
- NG-3: Forecasts and projections. The average of past spending of REQ-24 is the only figure derived for a budget that is not set yet.
- NG-4: Budgets for income, and credits counted against a budget.
- NG-5: A budget line or marker on the Insights chart of CSD-033.
- NG-6: Yearly, weekly or any other period than a calendar month.
- NG-7: A budget for a group of categories, a separate overall budget, and a budget for "Uncategorized".
- NG-8: Copying a budget from another month, a range of months other than the three scopes of REQ-6, and a history list or timeline of the changes. A suggestion (REQ-23) comes from spending, not from another budget.
- NG-12: A suggestion from the expenses of CSD-013, from a median or a period the user chooses, rounded to whole fives or tens, in the Year view, in the dialog of REQ-6, applied without confirmation, or with another scope than "From this month on".
- NG-9: Budgets for expenses (CSD-013), bank accounts (CSD-009) or any figure other than the debits of transactions.
- NG-10: Exporting budgets, and remembering the month, the year or the choice between Month and Year between sessions.
- NG-11: Spent amounts, bars and a "Not budgeted" row in the grid of the Year view, and a collapsible block per year.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Budget month** | A calendar month (`YYYY-MM`), taken from the date of a transaction. |
| **Budget** | An amount of 0.00 or more in the project currency for one category in one budget month, or no budget. |
| **No budget** | A category with no amount in a month. Its spending has no limit. It is not the same as a budget of 0.00. |
| **Spent** | The sum of the debits (negative amounts) of the category in the month, as a positive amount. Credits are not part of it (CSD-033 Spending). |
| **Remaining** | The budget minus the spent amount, rounded as CSD-000 CON-8 says. It is negative when the category is over budget. |
| **Over budget** | Spent is more than the budget. A budget of 0.00 with any spending is over budget. |
| **Scope** | What a change of a budget covers: "Only this month", "From this month on" or "All months" (REQ-6). |
| **Single-month amount** | A budget set with the scope "Only this month". |
| **Month view** | The view of REQ-2 to REQ-4: one budget month with a row per category, the spent amount and a bar. |
| **Year view** | The view of REQ-19 and REQ-20: one calendar year as a grid of the budget of every category in each of its 12 months. |
| **Budgetable category** | A category of CSD-032 other than "Uncategorized". |
| **Suggestion window** | The complete calendar months before the current month, from the month of the earliest transaction of the project on, and at most the last 12. It does not depend on the month shown. |
| **Suggested amount** | The spent amounts of a budgetable category over the suggestion window, added up and divided by the number of months in it. |

## 4. Requirements

### 4.0 Overview flow
```mermaid
sequenceDiagram
    actor U as User
    participant UI as Frontend (ui/)
    participant CMD as commands/
    participant DOM as domain/transactions
    participant DB as project (in memory)
    U->>UI: opens the tab Budgets
    UI->>CMD: get_budgets(month)
    CMD->>DOM: budgets(month, today)
    DOM-->>CMD: rows, Not budgeted and total
    CMD-->>UI: figures as decimal strings
    U->>UI: edits an amount, chooses a scope, confirms
    UI->>CMD: set_budget(category, month, amount, scope)
    CMD->>DOM: apply scope
    DOM->>DB: replace the budget entries it covers (one undo step)
    CMD-->>UI: the month again
```

**REQ-1: The tab Budgets** *(ubiquitous)*
The Transactions page shall have the tabs, left to right, "Accounts", "Categories", "Rules", "Yearly totals", "Transactions", "Insights" and "Budgets", the tab "Transactions" is selected when a project is opened, and the tab "Budgets" holds one panel "Budgets".

```gherkin
@AC-1.1
Scenario: Seven tabs
  When the user opens Transactions
  Then the tabs are "Accounts", "Categories", "Rules", "Yearly totals", "Transactions", "Insights" and "Budgets"
  And the tab "Transactions" is selected
  And choosing "Budgets" shows the panel "Budgets"

@AC-1.2
Scenario: No Budget page in the left pane
  Then the left pane has no item "Budget"
```

**REQ-2: One month at a time** *(state-driven)*
While the tab "Budgets" shows the Month view, the app shall show one budget month, which is the current month when the tab is first opened for a project, with buttons "Previous month" and "Next month" that move it by one month. Back shall stop at the earliest month that holds a transaction or a budget entry (the current month when there is none), and forward shall have no limit. The month is written `YYYY-MM`, and while it is the current month the panel says that it is partial ("MTD", as CSD-033 REQ-3). The label of the month is also a control with a calendar button that opens the date picker of CSD-036 on the months of the year shown, where the months before the earliest one are grey and not selectable and every later month can be chosen (CSD-036 REQ-12); choosing a month shows it, as the buttons do, and the label keeps its text.

```gherkin
@AC-2.1
Scenario: Opens on the current month
  Given today is 15/10/2026
  When the user opens the tab "Budgets"
  Then the month "2026-10 MTD" is shown

@AC-2.2
Scenario: Moving between months
  Given the earliest transaction is dated 12/08/2026 and today is 15/10/2026
  When the user chooses "Previous month" twice
  Then the month "2026-08" is shown and "Previous month" is disabled
  When the user chooses "Next month" four times
  Then the month "2026-12" is shown and "Next month" is still enabled

@AC-2.5
Scenario: The label opens the date picker
  Given the earliest transaction is dated 12/08/2026 and today is 15/10/2026
  When the user chooses the label "2026-10 MTD"
  Then the date picker shows the months of 2026 with "Aug" to "Dec" selectable and "Jan" to "Jul" grey
  When the user chooses "Dec"
  Then the picker closes, the month "2026-12" is shown and Rust was asked for it
  And the label still reads "2026-12"

@AC-2.3
Scenario: Nothing to go back to
  Given no transactions and no budgets, and today is 15/10/2026
  Then "Previous month" is disabled in the month "2026-10 MTD"

@AC-2.4
Scenario: The month stays while the tab is reopened
  Given the user moved to the month "2026-08"
  When the user goes to the tab "Insights" and back to "Budgets"
  Then the month "2026-08" is shown, and after another project is opened it is the current month again
```

**REQ-3: What a month shows** *(ubiquitous)*
For the month shown, the panel shall list every budgetable category in the order of the category list of CSD-032, each as a row with its budget, the spent amount, the remaining amount and a bar. The panel shall end with a row "Not budgeted" that holds the spending of "Uncategorized", and a row "Total" with the sum of the budgets and the sum of the spent amounts and remaining amounts of the categories that have a budget. A category with no budget shows its spent amount, no remaining amount and no bar, and a button "Set budget" in place of the budget. Rust computes every figure and the frontend draws what it receives.

```gherkin
@AC-3.1
Scenario: A month with budgets
  Given the budgets Groceries 400.00 and Leisure 100.00 for 2026-10
  And debits in 2026-10 of Groceries 150.00, Leisure 120.00 and Uncategorized 30.00, and of Shopping 45.00 (no budget)
  Then the row Groceries shows 400.00, 150.00 and 250.00
  And the row Leisure shows 100.00, 120.00 and -20.00 and its bar is marked as over budget
  And the row Shopping shows 45.00 and "Set budget", with no remaining amount and no bar
  And the row "Not budgeted" shows 30.00
  And the row "Total" shows 500.00, 270.00 and 230.00

@AC-3.2
Scenario: The bar
  Given the budget Groceries 400.00 and spending of 100.00
  Then the bar of Groceries is a quarter full
  And with spending of 400.00 it is full and not marked, and with 450.00 it is full and marked as over budget

@AC-3.3
Scenario: A budget of 0.00
  Given the budget Leisure 0.00 for 2026-10
  Then with spending of 0.00 the row shows 0.00, 0.00 and 0.00, an empty bar and is not marked
  And with spending of 5.00 the row shows 0.00, 5.00 and -5.00 and is marked as over budget

@AC-3.4
Scenario: A month without transactions
  Given the budget Groceries 400.00 and no transaction in 2026-11
  Then in the month 2026-11 the row Groceries shows 400.00, 0.00 and 400.00
```

**REQ-4: What counts as spent** *(ubiquitous)*
The spent amount of a category in a month shall be the sum of its debits dated in that month, and credits shall not be counted in it or netted against it.

```gherkin
@AC-4.1
Scenario: Credits are ignored
  Given in 2026-10 the debits Groceries 150.00 and a credit Groceries 20.00 (a refund)
  Then Groceries shows spent 150.00

@AC-4.2
Scenario: The month comes from the date
  Given a debit of Groceries 10.00 dated 31/10/2026 and one of 20.00 dated 01/11/2026
  Then Groceries shows spent 10.00 in 2026-10 and 20.00 in 2026-11
```

**REQ-5: Which budget a month has** *(ubiquitous)*
The budget of a category in a month shall be the amount last set for that month by one of the three scopes of REQ-6 and REQ-7, in the order they were applied, and the month has no budget when the last such change removed it or none covers it.

```gherkin
@AC-5.1
Scenario: Later changes win
  Given the user sets Groceries to 400.00 for all months
  And then sets 450.00 from 2026-10 on
  Then Groceries has 400.00 in 2026-09 and 450.00 in 2026-10 and in 2027-03

@AC-5.2
Scenario: No budget until one is set
  Given a category that never had a budget
  Then it has no budget in any month and shows "Set budget"
```

**REQ-6: Set a budget with a scope** *(event-driven)*
When the user chooses "Set budget" on a row, or edits its budget, the app shall open a dialog with the amount and the options "Only this month", "From this month on" and "All months", in which "From this month on" is selected, and when the user confirms, the app shall apply the amount to the month M shown and the category with the chosen scope. "Only this month" shall set M alone and leave every other month as it was. "From this month on" shall set M and every later month, replacing every amount that was set for a month after M, and leave earlier months as they were. "All months" shall set every month, earlier and later, and replace every amount of that category.

```gherkin
@AC-6.1
Scenario: The dialog
  When the user chooses "Set budget" on the row Groceries of 2026-10
  Then a dialog asks for the amount and shows the options "Only this month", "From this month on" (selected) and "All months"
  And nothing changes before the user confirms, and cancelling changes nothing

@AC-6.2
Scenario: Only this month
  Given Groceries has 400.00 in every month
  When the user sets 500.00 for 2026-10 with "Only this month"
  Then Groceries has 400.00 in 2026-09, 500.00 in 2026-10 and 400.00 in 2026-11

@AC-6.3
Scenario: From this month on
  Given Groceries has 400.00 in every month and 700.00 only in 2026-12
  When the user sets 450.00 for 2026-10 with "From this month on"
  Then Groceries has 400.00 in 2026-09, and 450.00 in 2026-10, 2026-11, 2026-12 and 2027-01

@AC-6.4
Scenario: All months
  Given Groceries has 400.00 until 2026-09, 450.00 from 2026-10 on and 700.00 only in 2026-12
  When the user sets 500.00 for 2026-10 with "All months"
  Then Groceries has 500.00 in every month, including 2025-01 and 2026-12

@AC-6.5
Scenario: Only this month does not touch what follows
  Given Groceries has 450.00 from 2026-12 on and nothing before
  When the user sets 300.00 for 2026-10 with "Only this month"
  Then Groceries has no budget in 2026-09, 300.00 in 2026-10, no budget in 2026-11 and 450.00 in 2026-12

@AC-6.6
Scenario: The amount is rounded
  When the user sets 400.505 with any scope
  Then the budget is 400.51
```

**REQ-7: Remove a budget** *(event-driven)*
When the user chooses "Remove budget" on a row that has a budget, the app shall open the dialog of REQ-6 without an amount and, when the user confirms, remove the budget of that category with the chosen scope, so that the months covered have no budget (not 0.00), by the same rules as REQ-6.

```gherkin
@AC-7.1
Scenario: Remove from this month on
  Given Groceries has 400.00 in every month
  When the user removes the budget for 2026-10 with "From this month on"
  Then Groceries has 400.00 in 2026-09 and no budget in 2026-10 and later

@AC-7.2
Scenario: Remove for this month only
  Given Groceries has 400.00 in every month
  When the user removes the budget for 2026-10 with "Only this month"
  Then Groceries has no budget in 2026-10 and 400.00 in 2026-09 and 2026-11

@AC-7.3
Scenario: Remove for all months
  Given Groceries has 400.00 until 2026-09 and 450.00 from 2026-10 on
  When the user removes the budget for 2026-10 with "All months"
  Then Groceries has no budget in any month

@AC-7.4
Scenario: 0.00 is not no budget
  Given the budget Leisure 0.00 for 2026-10
  Then the row shows the budget 0.00, and after "Remove budget" for 2026-10 it shows "Set budget"

@AC-7.5
Scenario: No remove button without a budget
  Given Shopping has no budget in 2026-10
  Then its row has "Set budget" and no "Remove budget"
```

**REQ-8: The label for a single month** *(state-driven)*
While the budget of a category in the month shown is a single-month amount, the app shall show the label "This month only" next to it.

```gherkin
@AC-8.1
Scenario: A single-month amount is labelled
  Given Groceries has 400.00 in every month and 500.00 for 2026-10 set with "Only this month"
  Then the row Groceries in 2026-10 shows "This month only" and in 2026-11 it does not

@AC-8.2
Scenario: A later scope replaces the label
  Given the label "This month only" on Groceries in 2026-10
  When the user sets 450.00 for 2026-10 with "From this month on"
  Then the label is gone
```

**REQ-9: Invalid input** *(unwanted behaviour)*
If the amount is not a plain number, is negative after rounding or exceeds 1,000,000,000.00, or the category is "Uncategorized" or does not exist, or the month is not a valid `YYYY-MM`, or the scope is not one of the three, then the app shall reject the change with an error code and a safe message, store nothing and record no undo step. A typed amount with more than two decimals is rounded, not rejected (CSD-000 CON-8), and 0.00 is valid.

```gherkin
@AC-9.1
Scenario Outline: Invalid changes are rejected
  When the user tries to set <what>
  Then it is rejected with error code "<code>"
  And no budget changes and no undo step is recorded

  Examples:
    | what                                  | code                      |
    | the amount "abc"                      | BUDGET_AMOUNT_INVALID     |
    | the amount "-5.00"                    | BUDGET_AMOUNT_INVALID     |
    | the amount "1000000000.01"            | BUDGET_AMOUNT_INVALID     |
    | a budget for "Uncategorized"          | BUDGET_CATEGORY_PROTECTED |
    | a budget for a category that is gone  | BUDGET_CATEGORY_UNKNOWN   |
    | the month "2026-13"                   | BUDGET_MONTH_INVALID      |
    | the scope "sometimes"                 | BUDGET_SCOPE_INVALID      |

@AC-9.2
Scenario: Rounding to zero is valid
  When the user sets "0.004"
  Then the budget is 0.00
```

**REQ-10: Category changes** *(event-driven)*
When the user renames a category, its budgets shall stay with it, and when the user confirms deleting a category, the app shall delete its budgets in the same change as the move of its transactions (CSD-032 REQ-13), so that one undo restores them together.

```gherkin
@AC-10.1
Scenario: Rename keeps the budget
  Given Groceries has 400.00 in every month
  When the user renames it to "Food"
  Then "Food" has 400.00 in every month

@AC-10.2
Scenario: Delete removes the budget, undo restores it
  Given Groceries has 400.00 in every month and transactions
  When the user confirms deleting Groceries
  Then no budget remains for it and its transactions are Uncategorized
  When the user chooses Edit > Undo
  Then Groceries, its transactions and its budget are back
```

**REQ-11: Undo** *(ubiquitous)*
Setting or removing a budget shall be one undo step (CSD-027 REQ-3), whatever the scope, and a rejected change shall record none.

```gherkin
@AC-11.1
Scenario: One step for any scope
  Given Groceries has 400.00 in every month
  When the user sets 450.00 from 2026-10 on and chooses Edit > Undo once
  Then Groceries has 400.00 in every month
  And Edit > Redo sets the 450.00 again
```

**REQ-12: The project file** *(ubiquitous)*
The project file shall hold the required section `budgets` in addition to the sections of CSD-002 REQ-16, with `format_version` 5, and the strict schema of CSD-002 REQ-17 shall apply: the file is rejected with `PROJECT_INVALID_FILE` when a budget names an unknown category or "Uncategorized", holds a negative amount or one with more than two decimals, a malformed month, or two amounts for the same category and month. A version 4 file shall be opened as a version 5 project with no budgets and written as version 5 on the next save (CSD-002 REQ-30).

```gherkin
@AC-12.1
Scenario: A saved new project has the section
  When the user saves a new project
  Then the file has "format_version" 5 and the section "budgets", which is empty

@AC-12.2
Scenario: A version 4 file is upgraded on opening
  Given a version 4 project file without budgets
  When the user opens it
  Then the project opens with no budgets (CSD-002 AC-30.1)

@AC-12.3
Scenario: The first save writes version 5
  Given the project of AC-12.2 is open
  When the user saves it
  Then the file has "format_version" 5 and the section "budgets", and the original is kept as ".bak" (CSD-002 AC-30.2)

@AC-12.4
Scenario Outline: Invalid budgets in the file
  Given a project file whose budgets hold <what>
  When the user opens it
  Then it is rejected with error code "PROJECT_INVALID_FILE"

  Examples:
    | what                                           |
    | a category id that does not exist              |
    | the category "Uncategorized"                   |
    | the amount "-1.00"                             |
    | the amount "400.005"                           |
    | the month "2026-13"                            |
    | two amounts for Groceries and 2026-10          |

@AC-12.5
Scenario: Budgets survive saving and opening
  Given Groceries has 400.00 in every month and 500.00 for 2026-10 only
  When the user saves the project and opens it again
  Then the months show the same budgets and "This month only" on 2026-10
```

**REQ-13: Currency confirmation** *(event-driven)*
When the user changes the project currency in a project that holds at least one budget, the app shall show the confirmation of CSD-003 REQ-5, and shall count budgets as entries; the budgets are not converted.

```gherkin
@AC-13.1
Scenario: Budgets count as entries
  Given a project whose only entry is one budget
  When the user changes the currency
  Then the confirmation is shown
```

**REQ-14: Discrete mode** *(state-driven)*
While Discrete mode is on (CSD-030), the panel shall hide the budget, spent and remaining amounts and the totals in the Month view and in the Year view, and blur the amount in the dialog (CSD-030 REQ-9), and the bars and the over-budget mark stay visible.

```gherkin
@AC-14.1
Scenario: Amounts are hidden, bars are not
  Given Discrete mode is on and Groceries with a budget of 400.00 and spent 150.00
  Then the budget, spent and remaining show "•••••"
  And the bar is drawn and the page text and accessible names hold no digit of the amounts

@AC-14.2
Scenario: The Year view hides its amounts
  Given Discrete mode is on and the Year view of 2026 is shown
  Then every cell, the totals and the three figures show "•••••" and no digit of an amount is in the page text or the accessible names
```

**REQ-15: Language and number format** *(ubiquitous)*
The app shall show the texts of the tab in the language setting (CSD-022), the name of a category as stored, except "Uncategorized", which is translated, amounts in the number format the user chose (CSD-029) and months as `YYYY-MM`.

```gherkin
@AC-15.1
Scenario: Dutch
  Given the language is Dutch
  Then the tab reads "Budgetten", the row "Not budgeted" reads "Niet begroot" and "Uncategorized" is "Zonder categorie"
```

**REQ-16: No categories and fresh figures** *(state-driven)*
While the project has no budgetable category, the panel shall show the note "No categories yet. Add a category on the tab Categories to set a budget." and no table or grid, in the Month view and in the Year view. When the user opens the tab, and after a project is opened, the language changes or a change is applied, the app shall compute the figures from the project as it is now, saved or not.

```gherkin
@AC-16.1
Scenario: No categories
  Given every user-defined category was deleted
  Then the note is shown and the table is not, in the Month view and, after choosing "Year", the grid is not either

@AC-16.2
Scenario: Reopening the tab
  Given a transaction was recategorized on the tab "Transactions"
  When the user selects the tab "Budgets"
  Then Rust is asked again and the spent amounts show the change
```

**REQ-17: Example project** *(ubiquitous)*
The example project (CSD-002 REQ-21) shall hold budgets for a few categories, one of them with a different amount from a month on and one with a single-month amount, and every test fixture shall be obviously fake.

```gherkin
@AC-17.1
Scenario: The example project has budgets
  When the example project is generated
  Then it holds budgets for at least three categories and a single-month amount
```

**REQ-18: Month or Year** *(event-driven)*
When the user opens the tab "Budgets", the app shall show a choice "Year | Month" at the top of the panel, next to the title with the same space as the choice "Yearly | Monthly" of the Insights tab (CSD-033 REQ-1), in which "Month" is pressed and the Month view is shown; when the user chooses "Year", the app shall show the Year view of the year of the month that was shown, and when the user chooses "Month", the app shall show the month that was shown before, whatever year the user went to in the Year view. Choosing the option that is already shown shall change nothing. The choice and the period of each view stay while the user goes to another tab and comes back, and are not remembered after another project is opened (NG-10).

```gherkin
@AC-18.1
Scenario: The tab opens on the Month view
  When the user opens the tab "Budgets"
  Then "Month" is pressed, the month "2026-10 MTD" is shown and Rust was asked for the month

@AC-18.2
Scenario: Year opens on the year of the month shown
  Given the month "2026-03" is shown
  When the user chooses "Year"
  Then "Year" is pressed and the year "2026" is shown

@AC-18.3
Scenario: Month returns to the month it was on
  Given the user chose "Year" from the month "2026-03" and moved to the year 2024
  When the user chooses "Month"
  Then the month "2026-03" is shown

@AC-18.4
Scenario: The choice is kept while the tab is reopened
  Given the user chose "Year"
  When the user goes to the tab "Insights" and back to "Budgets"
  Then the Year view is shown, and after another project is opened the Month view is shown

@AC-18.5
Scenario: Choosing the shown option again
  When the user chooses "Month" while the Month view is shown
  Then Rust is not asked again
```

**REQ-19: One year at a time** *(state-driven)*
While the tab "Budgets" shows the Year view, the app shall show one calendar year, which is the current year when the Year view is first shown for a project, with the buttons in the same place as those of the Month view, reading "Previous year" and "Next year", that move it by one year. Back shall stop at the year of the earliest month that holds a transaction or a budget entry (the current year when there is none), and forward shall have no limit. The year is written `YYYY`, and while it is the current year the panel says that it is partial ("YTD", as CSD-033 REQ-3). The label of the year is also a control that opens the date picker of CSD-036 on the years (the decade, without months), where the years before the earliest one are grey and not selectable and every later year can be chosen (CSD-036 REQ-12); choosing a year shows it and the label keeps its text.

```gherkin
@AC-19.1
Scenario: Opens on the current year
  Given today is 15/10/2026
  When the user chooses "Year" with no month moved to
  Then the year "2026 YTD" is shown

@AC-19.2
Scenario: Moving between years
  Given the earliest transaction is dated 12/08/2024 and today is 15/10/2026
  When the user chooses "Previous year" twice
  Then the year "2024" is shown and "Previous year" is disabled
  When the user chooses "Next year" four times
  Then the year "2028" is shown and "Next year" is still enabled

@AC-19.5
Scenario: The label opens the date picker on the years
  Given the earliest transaction is dated 12/08/2024 and today is 15/10/2026
  When the user chooses the label "2026 YTD" in the Year view
  Then the date picker shows "2020 – 2029" with 2024 to 2029 selectable and 2020 to 2023 grey
  When the user chooses 2028
  Then the picker closes and the year "2028" is shown and Rust was asked for it

@AC-19.3
Scenario: Nothing to go back to
  Given no transactions and no budgets, and today is 15/10/2026
  Then "Previous year" is disabled in the year "2026 YTD"

@AC-19.4
Scenario: The buttons are the same buttons
  Then the buttons "Previous month" and "Next month" of the Month view and "Previous year" and "Next year" of the Year view are in the same place in the panel header
```

**REQ-20: What the Year view shows** *(ubiquitous)*
For the year shown, the panel shall show a line with the figures "Budget", "Spent" and "Remaining", and below it an always-open grid with a row per budgetable category in the order of the category list, a column per month from Jan to Dec, a column "Total" and a row "Total". A cell shall hold the budget of the category in that month, or a dash when there is no budget (it is a budget of 0.00 only when the amount is 0.00), and the cell of a single-month amount shall be marked. The "Total" column shall hold the sum of the budgets of the category over the year, the "Total" row the sum of the budgets of the month, and the cell where they meet the sum of the budgets of the year, a total with no budget behind it being a dash. "Budget" shall be the sum of the budgets of the year, "Spent" the sum of the debits of the year that fall in a category in a month in which it has a budget, and "Remaining" the budget minus spent. The grid shall hold no spent amount, no bar and no row for "Not budgeted", and every month of the year, also one still to come, shall show its budget. Rust computes every figure and the frontend draws what it receives.

```gherkin
@AC-20.1
Scenario: A year with budgets
  Given Groceries has 400.00 in every month and Leisure has 100.00 from 2026-10 on
  And in 2026 the debits Groceries 20.00 in Jan, Groceries 150.00 in Oct, Leisure 120.00 in Oct and Shopping 45.00 (no budget)
  When the year 2026 is shown
  Then the row Groceries shows 400.00 in every month and the Total 4,800.00
  And the row Leisure shows a dash from Jan to Sep, 100.00 in Oct, Nov and Dec and the Total 300.00
  And the row Total shows 400.00 from Jan to Sep, 500.00 in Oct, Nov and Dec and 5,100.00 in the corner
  And the figures read Budget 5,100.00, Spent 290.00 and Remaining 4,810.00

@AC-20.2
Scenario: Months to come show their budget
  Given today is 15/10/2026 and Groceries has 400.00 in every month
  Then in the year 2026 the cells of Nov and Dec show 400.00

@AC-20.3
Scenario: A single-month amount is marked
  Given Groceries has 400.00 in every month and 500.00 for 2026-10 set with "Only this month"
  Then the cell of Oct is marked "This month only" and the other cells are not

@AC-20.4
Scenario: Nothing but budgets in the grid
  Then the grid has no bar, no spent amount and no row "Not budgeted"
  And "Uncategorized" is not a row

@AC-20.5
Scenario: A budget of 0.00 is not a dash
  Given Leisure has 0.00 in 2026-10 and no budget in the other months
  Then its cell in Oct shows 0.00 and the others show a dash, and its Total is 0.00

@AC-20.6
Scenario: A year without a budget
  Given no budget in 2026
  Then every cell, the Total column and the Total row show a dash, and the figures read Budget 0.00, Spent 0.00 and Remaining 0.00
```

**REQ-21: Change a budget from the Year view** *(event-driven)*
When the user chooses a cell of the grid, the app shall open the dialog of REQ-6 for that category and the month of that cell, with the amount filled in when the cell has a budget, and when that cell has a budget the dialog shall also have a button "Remove budget" that turns it into the removal of REQ-7, and after saving or removing the app shall show the year again with the change.

```gherkin
@AC-21.1
Scenario: An empty cell opens the dialog for its month
  Given the year 2026 is shown and Shopping has no budget in Mar
  When the user chooses the cell of Shopping in Mar
  Then the dialog "Set budget" opens for "Shopping, 2026-03" with the scopes "Only this month", "From this month on" (selected) and "All months", and no "Remove budget" button

@AC-21.2
Scenario: Saving applies the scope to the month of the cell
  When the user enters 75.00 and confirms
  Then Rust is asked to set 75.00 for Shopping in 2026-03 with the scope "from"
  And the year is shown again with the change and the dialog is closed

@AC-21.3
Scenario: A cell with a budget offers to remove it
  Given Groceries has 400.00 in every month
  When the user chooses the cell of Groceries in Jun
  Then the dialog shows the amount 400.00 and a button "Remove budget"
  When the user chooses "Remove budget" and confirms with the scope "Only this month"
  Then Rust is asked to remove the budget of Groceries in 2026-06 with the scope "month"
  And the cell of Jun shows a dash

@AC-21.4
Scenario: A rejected amount stays in the dialog
  When the user enters "-5" for a cell and confirms
  Then the dialog stays open and shows the message of "BUDGET_AMOUNT_INVALID" (REQ-9)

@AC-21.5
Scenario: The change is one undo step
  When the user sets a budget from a cell and chooses Edit > Undo
  Then the budget is as before (REQ-11)
```

**REQ-22: The year comes from Rust** *(ubiquitous)*
The app shall ask Rust for the year shown each time the Year view is opened, the user chooses "Year", the year changes, or a change is applied, and the command shall reject a year that is not four digits with the error code `BUDGET_YEAR_INVALID`, storing nothing.

```gherkin
@AC-22.1
Scenario: Fresh figures
  Given a transaction was recategorized on the tab "Transactions"
  When the user selects the tab "Budgets" with the Year view chosen
  Then Rust is asked for the year again and the figures show the change

@AC-22.2
Scenario: Rust is asked for the year shown
  When the user chooses "Year" and then "Previous year"
  Then Rust was asked for 2026 and then for 2025

@AC-22.3
Scenario Outline: An invalid year is rejected
  When Rust is asked for the year "<year>"
  Then it is rejected with error code "BUDGET_YEAR_INVALID"

  Examples:
    | year  |
    | 26    |
    | 20266 |
    | abcd  |
    | 0000  |
```

**REQ-23: The button "Suggest budgets"** *(state-driven)*
While the Month view shows its table, the app shall offer a button "Suggest budgets" in the panel, which is disabled while the suggestion window holds no month.

```gherkin
@AC-23.1
Scenario: Offered in the Month view only
  Given today is 15/10/2026 and the earliest transaction is dated 12/08/2026
  Then the Month view has an enabled button "Suggest budgets"
  And the Year view has no such button

@AC-23.2
Scenario: No complete month yet
  Given today is 15/10/2026 and the earliest transaction is dated 01/10/2026
  Then the button "Suggest budgets" is disabled
```

**REQ-24: The suggested amounts** *(event-driven)*
When the user chooses "Suggest budgets", the app shall compute the suggested amount of every budgetable category that has a debit in the suggestion window, rounded as CSD-000 CON-8 says, where a month without debits of that category counts as 0.00.

```gherkin
@AC-24.1
Scenario: Twelve months
  Given today is 15/10/2026 and the earliest transaction is dated 01/03/2025
  And from 10/2025 to 09/2026 debits of Groceries of 400.00 each month and one of Insurance of 600.00
  Then Groceries is suggested at 400.00 and Insurance at 50.00
  And debits dated before 01/10/2025 or in 2026-10 are not counted

@AC-24.2
Scenario: A shorter history
  Given today is 15/10/2026 and the earliest transaction is dated 12/06/2026
  And debits of Groceries of 1,000.00 from 12/06/2026 to 30/09/2026
  Then the window is 2026-06 to 2026-09 and Groceries is suggested at 250.00

@AC-24.3
Scenario: Rounded half-up, credits not counted
  Given a window of 4 months with debits of Leisure of 0.10 and a credit of Leisure of 0.05
  Then Leisure is suggested at 0.03

@AC-24.4
Scenario: Categories left out
  Given a category with only credits in the window, one without transactions, and debits of Uncategorized
  Then none of the three is in the suggestions
```

**REQ-25: What the suggestion dialog shows** *(event-driven)*
When the suggestions are computed, the app shall show them in a dialog that names the month shown M, says on how many months they are based, and lists them in the order of the category list, each with a checkbox, the category, its budget in M (a dash when there is none) and the suggested amount in an editable field, where the checkbox is ticked only for a category without a budget in M.

```gherkin
@AC-25.1
Scenario: Existing budgets are not ticked
  Given in 2026-10 Groceries has the budget 350.00 and Leisure none, and a window of 4 months
  When the user chooses "Suggest budgets" in 2026-10
  Then the dialog says the suggestions are based on 4 months
  And Groceries shows 350.00 and its suggestion, not ticked
  And Leisure shows a dash and its suggestion, ticked

@AC-25.2
Scenario: The month shown does not move the window
  Given today is 15/10/2026
  When the user chooses "Suggest budgets" in 2027-03
  Then the suggested amounts are those of the dialog opened in 2026-10
  And the current budgets are those of 2027-03

@AC-25.3
Scenario: Nothing to suggest
  Given a window whose debits are all Uncategorized
  Then the dialog says there is no spending to base a suggestion on, and it cannot apply
```

**REQ-26: Apply the suggestions** *(event-driven)*
When the user confirms the dialog with "Apply", the app shall set for every ticked category the amount in its field from the month M on, with the meaning of the scope "From this month on" of REQ-6, as one undo step (CSD-027 REQ-3).

```gherkin
@AC-26.1
Scenario: Only the ticked categories change
  Given the dialog of 2026-10 with Leisure ticked at 80.00 and Groceries (350.00) not ticked
  When the user chooses "Apply"
  Then Leisure has 80.00 in 2026-10 and later and no budget in 2026-09
  And Groceries keeps 350.00
  And the Month view shows the change

@AC-26.2
Scenario: Later amounts are replaced, one undo restores them
  Given Groceries has 350.00 in every month and 700.00 only in 2026-12, and Leisure has no budget
  When the user ticks Groceries at 400.00 and Leisure at 80.00 in 2026-10 and chooses "Apply"
  Then Groceries has 350.00 in 2026-09 and 400.00 in 2026-10 and in 2026-12
  And one Edit > Undo restores the budgets of both categories

@AC-26.3
Scenario: Cancel, or nothing ticked
  When the user cancels the dialog
  Then no budget changes and no undo step is recorded
  And while no row is ticked "Apply" is disabled
```

**REQ-27: An invalid suggestion amount** *(unwanted behaviour)*
If a ticked amount, category or month breaks the rules of REQ-9, then the app shall reject the whole apply with the error code of REQ-9, store nothing, record no undo step and keep the dialog open.

```gherkin
@AC-27.1
Scenario: One bad amount rejects all
  Given Leisure ticked at 80.00 and Shopping ticked at "-5"
  When the user chooses "Apply"
  Then the dialog stays open with the message of "BUDGET_AMOUNT_INVALID"
  And Leisure has no new budget

@AC-27.2
Scenario: An unticked amount is not checked
  Given Leisure ticked at 80.00 and Shopping not ticked with "abc" in its field
  When the user chooses "Apply"
  Then Leisure is set and Shopping is unchanged
```

**REQ-28: Suggestions in Discrete mode and Dutch** *(state-driven)*
While Discrete mode is on (CSD-030), the suggestion dialog shall blur the current and suggested amounts, as the dialog of REQ-14 does, and ticking and applying stay possible. The texts of the button and the dialog follow REQ-15.

```gherkin
@AC-28.1
Scenario: Amounts are blurred
  Given Discrete mode is on
  When the user opens the suggestion dialog
  Then the current and suggested amounts are blurred and "Apply" works

@AC-28.2
Scenario: Dutch
  Given the language is Dutch
  Then the button reads "Budgetten voorstellen"
```

## 5. Interfaces and contracts
Commands (indicative names; the owner of the code may rename them):

- `get_budgets(month?)` where `month` is `YYYY-MM` (default: the current month) returns:

```json
{
  "month": "2026-10", "is_partial": true, "earliest_month": "2026-08",
  "rows": [{ "category": "…", "budget": "400.00", "single_month": false, "spent": "150.00", "remaining": "250.00", "bar_percent": "37.50", "over": false },
           { "category": "…", "budget": null, "single_month": false, "spent": "45.00", "remaining": null, "bar_percent": null, "over": false }],
  "not_budgeted": "30.00",
  "total": { "budget": "500.00", "spent": "270.00", "remaining": "230.00" }
}
```

- `get_budget_year(year?)` where `year` is `YYYY` (default: the current year) returns:

```json
{
  "year": 2026, "is_partial": true, "earliest_year": 2024,
  "figures": { "budget": "5100.00", "spent": "290.00", "remaining": "4810.00" },
  "rows": [{ "category": "…", "name": "Groceries", "total": "4800.00",
             "months": [{ "budget": "400.00", "single_month": false }, { "budget": null, "single_month": false }] }],
  "months": ["400.00", null], "total": "5100.00"
}
```

  `months` of a row holds 12 cells, January first; the list `months` holds the total of each of the 12 months, `null` when no category has a budget in it, and `total` is `null` when no month has one.
- `set_budget(category, month, amount, scope)` and `remove_budget(category, month, scope)` with `scope` `"month"`, `"from"` or `"all"`; both return the month as `get_budgets` does.
- `get_budget_suggestions(month)` returns `{ "month": "2026-10", "month_count": 4, "rows": [{ "category": "…", "current": "350.00", "suggested": "400.00" }] }`, with `current` `null` when the category has no budget in the month. `get_budgets` also tells whether the suggestion window holds a month (REQ-23).
- `apply_budget_suggestions(month, items)` with `items` `[{ category, amount }]`, the ticked rows only; returns the month as `get_budgets` does.
- Error codes: `BUDGET_AMOUNT_INVALID`, `BUDGET_CATEGORY_UNKNOWN`, `BUDGET_CATEGORY_PROTECTED`, `BUDGET_MONTH_INVALID`, `BUDGET_SCOPE_INVALID`, `BUDGET_YEAR_INVALID`.
- Project file section `budgets`, one entry per category that has any: `{ category_id, from: [{ month, amount }], only: [{ month, amount }] }`. In `from` a `month` of `null` means "since the first month" (the scope "All months") and an `amount` of `null` means "no budget"; the entry with the latest `month` at or before the budget month applies, and an `only` entry for the month wins over `from`. The scopes of REQ-6 replace entries as follows: "All months" clears both lists and sets `from` to one entry with month `null`; "From this month on" removes the `from` and `only` entries of M and later and adds a `from` entry at M; "Only this month" sets the `only` entry of M.

## 6. Constraints
- CON-1: The figures are computed in Rust (`domain/transactions/budgets.rs`); the frontend only draws what it receives (`CLAUDE.md` layout rule). Rationale: the frontend never computes financial figures.
- CON-2: Amounts are `Money` (2 decimals, half-up, CSD-000 CON-8), never floats. Rationale: `CLAUDE.md` money rules.
- CON-3: No new dependency, Tauri permission or network access, and no `style=` attributes in `ui/`. Rationale: `CLAUDE.md` Tauri security.
- CON-5: The golden files do not hold `get_budgets`, `get_budget_year` or `get_budget_suggestions` (the project file holds the budgets), because the ids of its categories would renumber the ids of the other areas in `ipc-reads.json`; the IPC and DOM tests cover it. Rationale: the numbering follows the first appearance of an id, as for CSD-033 CON-3.
- CON-4: Budgets are never part of net worth or the dashboard, and no budget ever changes a transaction. Rationale: transactions stand apart from the rest of the app (CSD-032 NG-3).

## 7. Verification
| ACs | Proven by |
|---|---|
| AC-2.1 to AC-2.3 (month range), AC-3.1 to AC-3.4, AC-4.1, AC-4.2, AC-5.1, AC-5.2, AC-6.2 to AC-6.6, AC-7.1 to AC-7.5, AC-9.1, AC-9.2, AC-10.1, AC-10.2, AC-11.1, AC-12.1 to AC-12.5, AC-13.1, AC-17.1 | `cargo test test_csd037_` (Rust, `domain/transactions` and `storage/project`, with IPC tests) |
| AC-1.1, AC-1.2, AC-2.1 to AC-2.4, AC-3.1 to AC-3.3, AC-6.1, AC-8.1, AC-8.2, AC-14.1, AC-15.1, AC-16.1, AC-16.2 | `npm test` (`ui/tests/`, titled `test_csd037_ac_n_m_...`) |
| AC-19.2 (year range), AC-20.1, AC-20.2, AC-20.5, AC-20.6, AC-22.3, and the scopes of AC-21.2 to AC-21.3 | `cargo test test_csd037_` (Rust: `domain/transactions` and the IPC tests) |
| AC-14.2, AC-18.1 to AC-18.5, AC-19.1 to AC-19.4, AC-20.1 to AC-20.4, AC-21.1 to AC-21.5, AC-22.1, AC-22.2 | `npm test` (`ui/tests/`, titled `test_csd037_ac_n_m_...`) |
| AC-23.2 (window), AC-24.1 to AC-24.4, AC-25.2, AC-26.1, AC-26.2, AC-27.1, AC-27.2 | `cargo test test_csd037_` (Rust: `domain/transactions` and the IPC tests) |
| AC-23.1, AC-23.2, AC-25.1, AC-25.3, AC-26.1, AC-26.3, AC-27.1, AC-28.1, AC-28.2 | `npm test` (`ui/tests/`, titled `test_csd037_ac_n_m_...`) |
| Golden files | `GOLDEN_UPDATE=1 cargo test golden` once, then the diff reviewed by the owner |
| Manual | open `examples/example.varde`, visit the tab "Budgets", set and remove a budget with each scope |

## 8. Open questions
- OQ-1 (resolved 22/11/2026): Does a version 4 file need the upgrade script? Answer: no. The first release is out, so the app opens a version 4 file, adds the empty section in memory and writes version 5 on the next save (REQ-12, CSD-002 REQ-30). The section is still required in every file the app writes.
- OQ-2 (resolved 22/11/2026): Does "Not budgeted" hold the spending of categories without a budget? Answer: no. Every budgetable category is its own row, and "Not budgeted" holds only the spending of "Uncategorized" (REQ-3), so nothing is counted twice.
- OQ-4 (resolved 22/11/2026): How does the user remove a budget from the grid? Answer: a button "Remove budget" in the dialog of a cell that has a budget (REQ-21).
- OQ-3 (resolved 22/11/2026): Is a single-month amount that equals its neighbours still labelled? Answer: yes, the label follows how the amount was set, not its value (REQ-8).

## 9. Changelog
- 0.8 (27/12/2026): Budget suggestions from past spending (GitHub issue 139): a button "Suggest budgets" in the Month view (REQ-23), the average over the last complete months, at most 12 (REQ-24), a dialog to choose and edit them (REQ-25), applied from the month shown on as one undo step (REQ-26, REQ-27), Discrete mode and Dutch (REQ-28). NG-3 and NG-8 reworded, NG-12 added. Owner answers from the grill-me interview. Back to `draft` until re-approved.
- 0.7 (22/11/2026): The label of the month and of the year opens the date picker of CSD-036, with the periods before the earliest one grey and none after it (REQ-2, AC-2.5; REQ-19, AC-19.5). Owner request. Back to `draft` until re-approved.
- 0.6 (22/11/2026): The choice at the top of the Budgets tab reads "Year | Month", as "Yearly | Monthly" does on the Insights tab, and has the same space after the title (REQ-18). "Month" stays the pressed one when the tab opens. Owner request. Back to `draft` until re-approved.
- 0.5 (22/11/2026): OQ-4 resolved by the owner: the drafted answer stands, a button "Remove budget" in the dialog of a cell (REQ-21). No other change.
- 0.4 (22/11/2026): A Year view next to the Month view: a choice "Month | Year" at the top of the Budgets tab (REQ-18), one year at a time with the same previous and next buttons (REQ-19), a grid of the budget of every category in every month with totals and three figures (REQ-20), cells that open the dialog of REQ-6 and REQ-7 (REQ-21), and the year computed by Rust (REQ-22, `get_budget_year`, `BUDGET_YEAR_INVALID`); REQ-2, REQ-14 and REQ-16 name the Month view or both views, NG-10 and NG-11 added. GitHub issue 82, owner request. Back to `draft` until re-approved.
- 0.3 (22/11/2026): OQ-2 and OQ-3 resolved by the owner: the drafted answers stand (REQ-3, REQ-8). No other change.
- 0.2 (22/11/2026): A version 4 file is opened and upgraded in the app instead of through the script (REQ-12, AC-12.2, AC-12.3; CSD-002 REQ-30). OQ-1 resolved. Owner decision.
- 0.1 (22/11/2026): First draft, from GitHub issue 82 and the grill-me interview. Owner answers: a new CSD and a tab "Budgets" on the Transactions page (last tab), a monthly amount per category, scopes "Only this month", "From this month on" and "All months" with a dialog that preselects "From this month on", debits only, no budget for "Uncategorized", no separate total, the budget follows a rename and goes with a deleted category in one undo step, Discrete mode hides amounts and keeps the bars.
