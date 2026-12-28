---
id: CSD-042
title: Landing pages without tabs, one Charts page, Update and Setup
status: approved
owner: Thijs Bardoel
version: 1.0
last_updated: 28/12/2026
related: [CSD-000, CSD-022, CSD-024, CSD-025, CSD-028, CSD-035, CSD-039]
---

# CSD-042: Landing pages without tabs, one Charts page, Update and Setup

## 1. Intent
A smaller interface: no tabs, the charts under their own heading "Insights", one place to type the figures of a month or a year (Update) and a guided start for a new project (Setup).

## 2. Scope
### 2.1 In scope
- A landing page without tabs for every page, with views that open from it.
- The group "Insights" with the pages "Net worth", "Ratios" and "Charts" (every other chart).
- The page "Update" for the figures of one month or year.
- The page "Setup" for a new, empty project.

### 2.2 Non-goals
- NG-1: A change to Rust commands, the project file or any computed figure.
- NG-2: Expenses and transactions on the Update page, and paychecks of monthly jobs in its year view.
- NG-3: Remembering that Setup was finished.
- NG-4: Yearly totals per single account, house, debt or job.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Landing page** | What a page shows when it is opened: its headline figures, what you own, the yearly totals and the newest records. |
| **View** | One part of a page shown in full, with "Back" to the landing page. |
| **Empty project** | A project with at most one person and no job, account, house, debt, transaction account or expense. |

## 4. Requirements

**REQ-1: The left pane** *(ubiquitous)*
The app shall show, under Overview: Dashboard, Setup (REQ-4 only), Update and Household, and under Insights, last: Net worth, Ratios and Charts. No page shall have a tab "Insights".

**REQ-2: The Charts page** *(event-driven)*
When the user opens Charts, the app shall request every chart and show one: that of the area chosen with a chip (Income, Expenses, Transactions, Bank accounts, Investments, Houses or Debts; first Income). "From year" and "To year", empty at first, shall limit every chart to those years; the figures and the axis stay as Rust returned them. "All years" shall empty both fields.

```gherkin
@AC-2.3
Scenario: One chart at a time
  When the user opens Charts and chooses "Debts"
  Then only the debts chart is shown

@AC-2.4
Scenario: One range for every chart
  When the user sets "From year" to 2026
  Then no chart shows a year before 2026
```

**REQ-3: The Update page** *(event-driven)*
When the user opens Update, the app shall list, for the chosen month (first the current month), every bank account, investment account, held house, open debt and held job with a monthly period, with the figures already saved for that month. When the user chooses "Save all", the app shall save each changed row with the command of its own page, and shall keep a refused row as typed with its message.

```gherkin
@AC-1.1
Scenario: Monthly items with their saved figures
  Given "Example Current Account" has a balance of 2500.50 for 2026-08
  When the user chooses the month 2026-08
  Then its row shows 2500.50 and "Saved", and no yearly account is listed

@AC-2.1
Scenario: Only changed rows are saved
  When the user changes one balance and chooses "Save all"
  Then only that balance is saved

@AC-2.2
Scenario: A refused figure
  When the user types "abc" as a balance and chooses "Save all"
  Then the row still shows "abc" with the message
```

**REQ-4: The Setup page** *(event-driven)*
When an empty project is started or opened, the app shall show the item "Setup" and open that page, with a step per kind of data that opens the add dialog of that kind, a step to save the project and a step to Update. When the user chooses "Finish setup", or opens a project that is not empty, the app shall hide the item.

```gherkin
@AC-3.1
Scenario: A new project
  Given an empty project
  Then Setup is shown, and "Add job" opens the dialog "Add job"

@AC-3.2
Scenario: Finishing
  When the user chooses "Finish setup"
  Then the Dashboard is shown and there is no item "Setup"

@AC-3.3
Scenario: A project with data
  Then there is no item "Setup"
```

**REQ-5: Landing pages** *(ubiquitous)*
No page shall have tabs. Income, Expenses, Bank accounts, Investments, Houses and Debts shall show on their landing page: the headline figures of the newest years (from Rust), the list of jobs, categories or items, the yearly totals and the five newest records. Transactions shall show this month's figures, the accounts, below them the five newest transactions, the categories of this month (REQ-12) and the links "Categories and rules" and "Yearly totals".

```gherkin
@AC-5.1
Scenario: No tabs
  When the user opens any page
  Then it shows its landing page and no tab

@AC-5.2
Scenario: Headline figures
  When the user opens Bank accounts
  Then the total and the closing balance of the newest years are shown

@AC-5.3
Scenario: Accounts above the transactions
  When the user opens Transactions
  Then the accounts are shown above the transactions
```

**REQ-6: Views** *(event-driven)*
When the user chooses "See all and filter" or a link under "Manage", the app shall show that part in full, with its filters and totals, and "Back".

```gherkin
@AC-6.1
Scenario: All records and back
  When the user chooses "See all and filter" and then "Back"
  Then the records are shown in full and then the landing page again
```

**REQ-7: One item** *(event-driven)*
When the user chooses the name of a job, category, account, house or debt, the app shall show that item with only its records, filtered by Rust, and shall start a new record on it. "Back" shall clear the filter.

```gherkin
@AC-7.1
Scenario: One account
  When the user chooses "Example Current Account"
  Then only that account and its balances are shown

@AC-7.2
Scenario: Adding on it
  When the user chooses "Add balance" there
  Then the dialog starts on that account
```

**REQ-8: Keeping the view** *(state-driven)*
While the app runs, a page shall keep its view and filters when another page is chosen. Choosing the shown page again in the left pane, or opening another project, shall return to the landing page.

```gherkin
@AC-8.1
Scenario: Switching pages
  Given the view of all debt balances
  When the user opens Bank accounts and then Debts
  Then that view is still shown
  When the user chooses Debts again
  Then the landing page is shown

@AC-8.2
Scenario: Another project
  When the user opens another project
  Then every page shows its landing page
```

**REQ-9: Yearly totals** *(state-driven)*
While a landing page is shown, its yearly totals shall show the five newest years. When there are more, "See all years" shall show all of them, with "Back".

```gherkin
@AC-9.1
Scenario: All years
  Given totals for six years
  When the user chooses "See all years"
  Then all six years are shown
```

**REQ-10: Page header** *(ubiquitous)*
The title of every page shall be centred at the top of the page. "Back" shall be on the line of the title and stay in view while the page scrolls.

```gherkin
@AC-10.1
Scenario: Back while scrolling
  Given a view of a page
  When the user scrolls down
  Then "Back" and the title stay at the top
```

**REQ-11: Group name** *(ubiquitous)*
The group of Income, Expenses and Transactions in the left pane shall be named "Cashflow".

**REQ-12: One table of categories** *(ubiquitous)*
Transactions shall show the categories and their budgets as one table "Categories": per category its number of transactions, budget, spending and remaining amount. The landing page shall show the first ten categories and "All categories"; the view "Categories and rules" shall show all of them, with "Uncategorized", the month and year choice, "Suggest budgets" and the rules. A budget shall be changed or removed by choosing its amount.

```gherkin
@AC-12.1
Scenario: Ten on the overview
  Given twelve categories
  When the user opens Transactions
  Then ten categories are shown
  When the user chooses "All categories"
  Then all twelve are shown under "Categories and rules"
```

**REQ-13: The year view** *(event-driven)*
When the user chooses "Year" on Update, the app shall list, for the chosen year (first the current year; any year can be chosen), every bank account, investment account, house, debt and job with a yearly period that existed in that year, with what is saved for it. It shall also list each monthly account, house and debt of that year, with its newest figure in the year, and save a changed figure as December. Net deposits of an earlier month are not carried over. "Last" and "Same as last" shall use the newest figure of the year before.

```gherkin
@AC-13.1
Scenario: The figures of the year and of the year before
  Given a monthly account with 2500.50 for 2026-08 and 2000.00 for 2025-12
  When the user chooses the year 2026
  Then its row shows 2500.50 "From 2026-08" and "Last: 2,000.00 (2025-12)"

@AC-13.2
Scenario: A yearly job
  When the user types a bonus for a yearly job and chooses "Save all"
  Then the annual statement of that year is saved
```

**REQ-14: Pension saving** *(ubiquitous)*
The year view shall show a field for every pension saving of an adult dated in the chosen year, with its date and, for a date after today, "Scheduled". A change keeps its date and note. An adult without a saving in that year gets one field, saved as a pension saving of 31/12 of that year.

```gherkin
@AC-14.1
Scenario: No saving yet
  Given an adult without a pension saving in 2026
  When the user types 1000 and saves
  Then a saving of 31/12/2026 is added

@AC-14.2
Scenario: Savings done or scheduled
  Given a saving dated after today
  When the user chooses its year
  Then its field shows it as "Scheduled for" that date
```

**REQ-15: Draft** *(state-driven)*
While the chosen year is the current year or later, the button shall read "Save draft", else "Save all". The figures are saved and counted the same way in both cases.

```gherkin
@AC-15.1
Scenario: A year that is not over
  When the user chooses the current year
  Then the button reads "Save draft"
```

**REQ-16: Opening on the year** *(event-driven)*
When the user opens Update without unsaved values and the month has nothing left to fill in (no monthly item, or every one saved), the app shall show the year view.

```gherkin
@AC-16.1
Scenario: Nothing to fill in for the month
  Given no monthly item
  When the user opens Update
  Then "Year" is chosen
```

## 5. Interfaces and contracts
Frontend only: the existing list, yearly total, insight, add, update and copy commands. No new command, permission or dependency.

## 6. Constraints
- CON-1: Where CSD-024, CSD-025, CSD-035 or an insights CSD names the group "Insights", a tab "Insights" or any tab of a page, this CSD governs; CSD-035 and CSD-025 REQ-15.2 no longer apply. Where CSD-024 names the group "Finance", it is now "Cashflow". Their Gherkin is not rewritten; this CSD takes precedence.

## 7. Verification
`npm test`: `ui/tests/ac-q-update-setup.test.js` and `ui/tests/ac-r-landing-pages.test.js`.

## 8. Open questions
None.

## 9. Changelog
- 1.0 (28/12/2026): Approved by the owner. NG-2 matches the year view.
- 0.6 (28/12/2026): Charts shows one chart, chosen with a chip, over one range of years.
- 0.5 (28/12/2026): Update has a year view (REQ-13 to REQ-16).
- 0.4 (28/12/2026): Categories and budgets are one table, ten on the overview.
- 0.3 (28/12/2026): "Insights" is a group again with Net worth, Ratios and Charts; Setup follows Dashboard.
- 0.2 (28/12/2026): Every page is a landing page with views instead of tabs.
- 0.1 (27/12/2026): First draft, owner request for a trial interface.
