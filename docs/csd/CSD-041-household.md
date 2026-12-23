---
id: CSD-041
title: Household (several people, shared ownership)
status: approved
owner: Thijs Bardoel
version: 0.3
last_updated: 23/12/2026
related: [CSD-001, CSD-002, CSD-004, CSD-005, CSD-009, CSD-011, CSD-015, CSD-017, CSD-018, CSD-020, CSD-024, CSD-027, CSD-035, CSD-039, CSD-040]
---

# CSD-041: Household

## 1. Intent
Until now the app assumes one person. Wealth is often shared with a partner and with under-age children: a joint bank account, a house bought together, a mortgage in two names, a child's savings. This capability adds the people of a household, lets every account, investment, house and debt say who owns it and in what share, lets every job say who earns it, and lets the user look at the household as a whole or at one person. It is also the base for the income tax estimate of issue 125, because tax belongs to one taxpayer. A project with one person looks and works as it does today.

## 2. Scope
### 2.1 In scope
- The people of a project (name and role), and the page "Household" that lists them with a figure per person.
- Owner shares on bank accounts, investment accounts, houses and debts, and one owner on a job.
- A person filter that shows the figures of one person's shares, on the pages listed in REQ-10.
- The project file format for people and owners, and the upgrade of older files.

### 2.2 Non-goals
- NG-1: Ownership that changes over time. A share is fixed for the whole history of an item. A real change is a new item, as with a sold house (CSD-019).
- NG-2: Expenses, budgets and bank transactions per person. They stay household level (CSD-013, CSD-032, CSD-037).
- NG-3: Ratios or views that count adults only.
- NG-4: Log-ins, sharing a project file between several users, or any cloud sync (CSD-002).
- NG-5: Splitting a job between people. Income belongs to whoever earns it.

## 3. Definitions

| Term | Meaning |
|---|---|
| **Person** | One member of the household: a name and a role, adult or child. |
| **Share** | The part of an item that a person owns, a percentage with 2 decimals. The shares of one item add up to 100.00%. |
| **Household figure** | A figure computed from the full amounts of all items. |
| **Person figure** | The same figure computed from one person's shares, rounded once (CSD-000 CON-8). |

## 4. Requirements

### 4.0 Overview flow

```mermaid
flowchart TD
    P[People: name + role] --> O[Owner shares on accounts,<br/>investments, houses, debts]
    P --> J[One owner per job]
    O --> F{Person filter}
    J --> F
    F -- Household --> H[Full amounts]
    F -- One person --> S[Person's shares, rounded once]
    H --> V[Dashboard, Net worth, Ratios,<br/>Income, account pages]
    S --> V
```

**REQ-1: People** *(ubiquitous)*
The app shall keep 1 to 10 people per project, each with a name and a role of adult or child, and at least one adult at all times.

```gherkin
@AC-1.1
Scenario: A new project has one adult
  Given the user creates a new project
  When the page "Household" is opened
  Then the list holds one person named "Me" with the role Adult

@AC-1.2
Scenario: An eleventh person is refused
  Given a project with 10 people
  When the user adds another person
  Then the app shows the error "A household can have at most 10 people." and adds nobody
```

**REQ-2: Person names** *(unwanted behaviour)*
If a person name is empty after trimming, longer than 60 characters, or equal to another person's name ignoring case, then the app shall refuse it with an error that says which rule failed.

```gherkin
@AC-2.1
Scenario Outline: Names that are refused
  Given a project with a person named "Alex"
  When the user saves a person named "<name>"
  Then the app refuses it with the error "<error>"

  Examples:
    | name | error                                  |
    |      | Enter a name.                          |
    | alex | A person with this name already exists. |
```

**REQ-3: The page Household** *(event-driven)*
When the user chooses "Household" in the left pane, the app shall show the page "Household" with the list of people. The figures per person are those the other pages show with the person filter, so the page has no table of its own.

The item "Household" sits in the group Overview, right under "Dashboard" (CSD-024 REQ-1).

```gherkin
@AC-3.1
Scenario: The page has no table of figures
  Given "Alex" and "Sam" are in the household
  When the user opens "Household"
  Then the page shows the list of people and no table of figures

@AC-3.2
Scenario: The item is under the Dashboard
  Given the app is open
  Then the group "Overview" holds "Dashboard" and "Household", in that order
```

**REQ-4: Add, edit and delete a person** *(event-driven)*
When the user adds, edits or deletes a person on the page "Household", the app shall save the change, show it at once, and make it undoable (CSD-027).

```gherkin
@AC-4.1
Scenario: Undo a delete
  Given a project with "Me" and "Sam", and Sam owns nothing
  When the user deletes "Sam" and then chooses Undo
  Then "Sam" is back in the list
```

**REQ-5: Deleting a person who owns something** *(unwanted behaviour)*
If the user deletes a person who still owns a share of an item, a job or a pension saving (CSD-040 REQ-4), or the last adult, then the app shall refuse, name what is attached (up to 5 items, then a count), and change nothing.

```gherkin
@AC-5.1
Scenario: A person with a share
  Given "Sam" owns 50.00% of the account "Example Joint Account"
  When the user deletes "Sam"
  Then the app shows "Sam still owns: Example Joint Account. Move it first." and keeps "Sam"

@AC-5.2
Scenario: The last adult
  Given a project with one adult "Me" and one child "Kim"
  When the user deletes "Me"
  Then the app shows "A household needs at least one adult." and keeps "Me"
```

**REQ-6: Owner shares** *(ubiquitous)*
The app shall give every bank account, investment account, house and debt owner shares of people that add up to 100.00%, and shall default a new item to 100.00% for the first adult.

**REQ-7: Entering owners** *(event-driven)*
When the project has more than one person and the user opens the form of an account, investment account, house or debt, the app shall show an "Owners" block with one percentage field per person and a button "Split equally", and shall refuse to save while the shares do not add up to 100.00%. In a project with one person the block is not shown.

```gherkin
@AC-7.1
Scenario: Shares that do not add up
  Given a project with "Me" and "Sam"
  When the user enters 60.00 for "Me" and 30.00 for "Sam" and saves
  Then the app shows "The shares must add up to 100.00%." and saves nothing

@AC-7.2
Scenario: Split equally
  Given a project with "Me", "Sam" and "Kim"
  When the user presses "Split equally"
  Then the fields show 33.34, 33.33 and 33.33

@AC-7.3
Scenario: One person, no block
  Given a project with one person
  When the user opens the form "Add account"
  Then there is no "Owners" block
```

**REQ-8: A debt linked to a house** *(event-driven)*
When the user links a debt to a house (CSD-020), the app shall fill the debt's shares with the house's shares, and shall leave them editable.

```gherkin
@AC-8.1
Scenario: Shares follow the house
  Given the house "Example Home" is owned 50.00% by "Me" and 50.00% by "Sam"
  When the user links the debt "Example Mortgage" to it
  Then the debt's shares are 50.00% and 50.00% and can be changed
```

**REQ-9: A job has one owner** *(event-driven)*
When the project has more than one person and the user opens the form of a job, the app shall show a "Person" field that lists the adults, and shall save exactly one owner. Annual statements and paychecks belong to the owner of their job.

```gherkin
@AC-9.1
Scenario: Children cannot earn
  Given a project with the adult "Me" and the child "Kim"
  When the user opens the form "Add job"
  Then the field "Person" lists "Me" only
```

**REQ-10: The person filter** *(state-driven)*
While the project has more than one person, the app shall show a selector in the top bar with "Household" and each person. While a person is selected, the Dashboard, Net worth, Ratios, Income, Bank accounts, Investments, Houses and Debts pages, and the Insights of each, shall show that person's shares, and the accounts, investments, houses and debts where the person's share is 0.00% shall not be listed. The choice is kept while the project is open and is not saved in the file.

```gherkin
@AC-10.1
Scenario: A share on the account page
  Given "Alex" owns 50.00% of the account "Example Joint Account" with a balance of 10000.00
  When "Alex" is selected and the page "Bank accounts" is open
  Then the row "Example Joint Account" shows 5000.00 with the tag "Share 50.00%"

@AC-10.2
Scenario: An account without a share
  Given "Sam" owns 0.00% of the account "Example Savings"
  When "Sam" is selected
  Then "Example Savings" is not listed

@AC-10.3
Scenario: The choice is not saved
  Given "Alex" is selected
  When the project is saved and opened again
  Then "Household" is selected
```

**REQ-11: Pages that stay household level** *(state-driven)*
While a person is selected, the pages Expenses and Transactions shall show the household figures, the selector shall be disabled there, and a note shall say why. Ratios that need expenses shall show "Not available for one person" while a person is selected.

```gherkin
@AC-11.1
Scenario: Expenses ignore the filter
  Given "Alex" is selected
  When the user opens "Expenses"
  Then the figures are those of the household
  And the selector is disabled, and hovering it shows the tooltip "Expenses are shared by the household."
```

**REQ-12: Rounding** *(ubiquitous)*
The app shall compute household figures from the full amounts of all items, never as the sum of rounded person figures, and shall round each person figure once (CSD-000 CON-8). The page "Household" shall say that persons can differ from the household by a few cents.

```gherkin
@AC-12.1
Scenario: Thirds of 100.00
  Given three people each own a third (33.34, 33.33, 33.33) of an account with a balance of 100.00
  Then the person figures are 33.34, 33.33 and 33.33
  And the household figure is 100.00

@AC-12.2
Scenario: Thirds of an odd amount
  Given three people own 33.34%, 33.33% and 33.33% of an account with a balance of 0.10
  Then each person figure is 0.03 and the household figure is 0.10
```

**REQ-13: The project file** *(ubiquitous)*
The project file shall hold the section `people` (id, name, role) and, on every account, investment account, house and debt, an `owners` list of person id and share, and on every job one `owner`, and its `format_version` shall go from 7 to 8 (CSD-002).

**REQ-14: Older files** *(event-driven)*
When the app opens a project file with a `format_version` below 8, the app shall add one adult named "Me", give that person 100.00% of every item and every job, and treat the file as version 8 when it is next saved. The file shall not be rewritten until the user saves.

```gherkin
@AC-14.1
Scenario: An older file
  Given a project file with "format_version" 7 and one bank account
  When the app opens it
  Then the project has one person "Me" and the account is owned 100.00% by "Me"
  And the file on disk is unchanged
```

**REQ-15: A faulty household in a file** *(unwanted behaviour)*
If a project file has shares that do not add up to 100.00, an unknown person id, a job owned by a child, a duplicate person name, or no adult, then the app shall reject the file with the error code `PROJECT_INVALID_FILE`, and leave the open project unchanged.

```gherkin
@AC-15.1
Scenario Outline: Invalid households
  Given a project file where <fault>
  When the app opens it
  Then it is rejected with "PROJECT_INVALID_FILE"

  Examples:
    | fault                                           |
    | the shares of an account are 60.00 and 30.00    |
    | an account is owned by a person that is not listed |
    | a job is owned by a child                       |
    | no person is an adult                           |
```

**REQ-16: Search** *(event-driven)*
When the user searches by a person's name, the quick search (CSD-039) shall list the person and, when chosen, open the page "Household" with that person highlighted.

```gherkin
@AC-16.1
Scenario: Find a person
  Given a person named "Sam"
  When the user searches "sam"
  Then a result "Sam" of kind Person is listed
```

## 5. Interfaces and contracts
- `list_people()`, `add_person(name, role)`, `update_person(id, name, role)`, `delete_person(id)`, and `get_household()` for the table of REQ-3. Person errors: `PERSON_NAME_REQUIRED`, `PERSON_NAME_TOO_LONG`, `PERSON_NAME_DUPLICATE`, `PERSON_LIMIT`, `PERSON_NOT_FOUND`, `PERSON_ROLE_UNSUPPORTED`, `PERSON_HAS_ITEMS`, `LAST_ADULT`; owner errors: `SHARES_INVALID`, `JOB_OWNER_NOT_ADULT`.
- Existing record commands take `owners` (list of person id and share) or `owner` for a job, and answer `SHARES_INVALID` when they do not add up.
- Read commands take an optional `person` (a person id); without it they answer the household figures. The answer for a person carries the share per item.
- Shares are decimal strings with 2 decimals in IPC and in the file.

```mermaid
erDiagram
    PERSON ||--o{ OWNERSHIP : holds
    OWNERSHIP }o--|| ITEM : of
    PERSON ||--o{ JOB : earns
    PERSON { string id string name string role }
    OWNERSHIP { string share }
    ITEM { string kind "account, investment, house, debt" }
```

## 6. Constraints
- CON-1: People, shares and every figure are computed in Rust. The frontend only displays and filters (CLAUDE.md). Rationale: one place for money math.
- CON-2: Shares are `Decimal` percentages with 2 decimals, never floats (CLAUDE.md, CSD-000 CON-8).
- CON-3: Names and the role label are project data. Names are never translated, and are not hidden in discrete mode; shares are not amounts and are not hidden either (CSD-022, CSD-030). Rationale: names are what the user chose, shares are not sensitive amounts.
- CON-4: No real names or financial data in fixtures. Examples use "Me", "Sam", "Kim" and "Example ...".

## 7. Verification
- Rust: `cargo test test_csd041_` covers every AC of REQ-1 to REQ-9, REQ-12 and REQ-14 to REQ-16 in `domain/`, and the golden tests pin the new reads.
- DOM: `npm test` with test titles `test_csd041_ac_n_m_...` covers the screens of REQ-3, REQ-7, REQ-10 and REQ-11.
- Before approval each affected CSD (CSD-001, 002, 004, 005, 009, 011, 015, 017, 018, 020, 024, 027, 035, 039) is amended and set back to `draft` where its tables change, and the amendment is listed in this CSD's changelog.

## 8. Open questions
- OQ-1: Should the example project (`examples/example.varde`) get a second person to show the feature? Owner: Thijs. Blocks: CSD-002 REQ-21.
- OQ-2: Should the child role limit anything else later, for example hide the child from the income tax tab? Owner: Thijs. Blocks: nothing now.
- OQ-3: The yearly income on the page "Household" uses the latest year with income. Is a year selector wanted? Owner: Thijs. Blocks: REQ-3.

## 9. Changelog
- 0.3 (23/12/2026): A person with a pension saving cannot be deleted (REQ-5, CSD-040, GitHub issue 125). Back to `draft` until re-approved.
- 0.2 (20/12/2026): Amendments written to CSD-001 (v2.4), 002 (v3.8), 004 (v3.2), 005 (v2.3), 009 (v2.5), 011 (v3.5), 015 (v2.3), 017 (v1.4), 018 (v1.6), 020 (v3.2), 024 (v0.14), 027 (v0.6), 035 (v0.5) and 039 (v0.4); CSD-005, 020 and 027 added to the list. The error code is `PROJECT_INVALID_FILE` as in CSD-002.
- 0.1 (20/12/2026): First draft from GitHub issue 18 and the grill-me interview. Owner answers: the page "Household" under Dashboard (not in Settings), fixed shares per item, one owner per job, a global person filter, household-level expenses and transactions, automatic upgrade of older files, delivery in five slices.
