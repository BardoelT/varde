---
id: CSD-003
title: Project settings
status: approved
owner: Thijs Bardoel
version: 1.5
last_updated: 23/12/2026
related: [CSD-001, CSD-002, CSD-005, CSD-008, CSD-009, CSD-011, CSD-013, CSD-015, CSD-019, CSD-032, CSD-037]
---

# CSD-003: Project settings

## 1. Intent
Settings that belong to the whole project, such as its currency, need one place in the app. Until now every job carried its own currency, which let the yearly totals add euros to dollars. This capability adds a Settings page where project settings are changed, and its first setting is one currency for the whole project. It is for a single user working on one project file, and the settings are saved in that file so they travel with it.

## 2. Scope
### 2.1 In scope
- A Settings page in the left pane, and a Settings… item with ⌘, in the macOS app menu.
- The project currency (EUR, USD or GBP): choosing, confirming, saving and showing it.
- Saving the settings in the project file.

### 2.2 Non-goals
- NG-1: Converting amounts between currencies, and exchange rates.
- NG-2: A currency per job or per paycheck.
- NG-3: Settings that live outside the project file (application preferences). They are specified in CSD-008, and appear on the same page in their own panel.
- NG-4: Currencies other than EUR, USD and GBP.
- NG-5: (removed in v1.0) Migrating or defaulting project files made before this capability. The app is not released yet, so there are no old files, and a file without a `settings` section is invalid (CSD-002 REQ-17).

## 3. Definitions
| Term | Meaning |
|---|---|
| **Project currency** | The one currency of every amount in the project. |
| **Settings page** | The page "Settings", reached from the left pane or the app menu. Its "General" panel holds the project settings, and its "Appearance" panel holds the application preferences theme (CSD-008) and language (CSD-022). |

## 4. Requirements

### 4.0 Overview flow
```mermaid
sequenceDiagram
    actor U as User
    participant MENU as macOS app menu
    participant UI as Frontend (ui/)
    participant CMD as commands/
    participant DOM as domain/
    U->>MENU: Settings… (⌘,)
    MENU->>UI: menu-action "open-settings"
    UI->>UI: show Settings page
    U->>UI: chooses currency "USD"
    opt project has paychecks
        UI->>U: confirm: amounts are not converted
    end
    UI->>CMD: set_currency("USD")
    CMD->>DOM: validate and change
    DOM-->>CMD: Settings
    CMD-->>UI: settings, project is now unsaved
```

**REQ-1: Settings page** *(ubiquitous)*
The app shall offer a page "Settings" as the last navigation item of the left pane, pinned at the bottom (CSD-024 REQ-4).

```gherkin
@AC-1.1
Scenario: Settings is the last item in the left pane
  Given the app has started
  Then the left pane shows "Settings" below the other navigation items
  And it is the last item of the left pane

@AC-1.2
Scenario: The page shows the currency setting
  Given the app has started
  When the user opens Settings
  Then the page "Settings" shows a "General" panel with a "Currency" choice with the current project currency
```

**REQ-2: Settings in the app menu** *(ubiquitous)*
The app shall offer "Settings…" as an item of the macOS app menu, directly below "About", with the shortcut ⌘, and shall open the Settings page when it is chosen.

```gherkin
@AC-2.1
Scenario: Menu item and shortcut exist
  Given the app has started
  Then the app menu contains "Settings…" with ⌘, below "About"

@AC-2.2
Scenario Outline: Opening Settings from anywhere
  Given the user is viewing "<page>"
  When the user chooses Settings… from the app menu or presses ⌘,
  Then the Settings page is shown

  Examples:
    | page      |
    | Dashboard |
    | Income    |
```

**REQ-3: One project currency** *(ubiquitous)*
The project shall have exactly one currency, EUR, USD or GBP, used for every amount in the app, and a new project shall start in EUR.

```gherkin
@AC-3.1
Scenario: A new project uses EUR
  When the user starts a new project
  Then the project currency is "EUR"

@AC-3.2
Scenario: Jobs and paychecks have no currency of their own
  Given a project in "USD" with a job and a paycheck for 2026-09 with gross salary 3000.00
  Then the amounts of the paycheck are in "USD"
  And the job and the paycheck carry no currency
```

**REQ-4: Change the currency** *(event-driven)*
When the user chooses another currency on the Settings page, the app shall change the project currency without converting any amount and show the project as having unsaved changes.

```gherkin
@AC-4.1
Scenario: Amounts keep their value
  Given a project in "EUR" with a paycheck for 2026-09 with gross salary 3000.00
  When the user changes the currency to "USD"
  Then the project currency is "USD"
  And the paycheck still has gross salary 3000.00

@AC-4.2
Scenario: The change is an unsaved change
  Given a saved project in "EUR"
  When the user changes the currency to "GBP"
  Then the unsaved indicator is shown

@AC-4.3
Scenario: Choosing the current currency changes nothing
  Given a saved project in "EUR"
  When the user chooses "EUR"
  Then the project currency is "EUR"
  And the unsaved indicator is not shown
```

**REQ-5: Confirm when amounts exist** *(event-driven)*
While the project has entries (paychecks, annual statements, investment statements, bank entries, debt statements, expenses, house valuations, transactions or budgets), when the user chooses another currency, the app shall ask for confirmation before changing the currency, with the text "Existing amounts keep their values and only the currency changes. Amounts are not converted.", without stating a number of entries.

```gherkin
@AC-5.1
Scenario: Confirmation with paychecks
  Given a project in "EUR" with 1 paycheck
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted
  And choosing "Cancel" keeps "EUR" and shows "EUR" on the page

@AC-5.2
Scenario: Confirming applies the change
  Given a project in "EUR" with 1 paycheck
  When the user chooses "USD" and confirms
  Then the project currency is "USD"

@AC-5.3
Scenario: No confirmation without paychecks
  Given a project in "EUR" with a job and no entries
  When the user chooses "USD"
  Then no confirmation is asked
  And the project currency is "USD"

@AC-5.4
Scenario: Confirmation with only an annual statement
  Given a project in "EUR" with a yearly job and 1 annual statement
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted

@AC-5.5
Scenario: Confirmation with only an investment statement
  Given a project in "EUR" with no jobs and an investment account with 1 statement for 2026-09 with balance 12500.00
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted
  And choosing "Cancel" keeps "EUR" and the balance 12500.00

@AC-5.6
Scenario: An investment account without statements needs no confirmation
  Given a project in "EUR" with an investment account and no statements
  When the user chooses "USD"
  Then no confirmation is asked
  And the project currency is "USD"

@AC-5.7
Scenario: Confirmation with only a bank entry
  Given a project in "EUR" with no jobs, no investments and a bank account with 1 entry for 2026-09 with balance 2500.00
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted
  And choosing "Cancel" keeps "EUR" and the balance 2500.00

@AC-5.8
Scenario: A bank account without entries needs no confirmation
  Given a project in "EUR" with a bank account and no entries
  When the user chooses "USD"
  Then no confirmation is asked
  And the project currency is "USD"

@AC-5.9
Scenario: Confirmation with only a debt statement
  Given a project in "EUR" with no jobs, no investments, no bank accounts and a debt with 1 statement for 2026-09 with balance 150000.00
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted
  And choosing "Cancel" keeps "EUR" and the balance 150000.00

@AC-5.10
Scenario: A debt without statements needs no confirmation
  Given a project in "EUR" with a debt and no statements
  When the user chooses "USD"
  Then no confirmation is asked
  And the project currency is "USD"

@AC-5.11
Scenario: Confirmation with only a expense
  Given a project in "EUR" with no jobs, no investments, no bank accounts, no debts and a expense with amount 4500.00
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted
  And choosing "Cancel" keeps "EUR" and the amount 4500.00

@AC-5.12
Scenario: A project without expenses needs no confirmation for them
  Given a project in "EUR" with no entries of any kind
  When the user chooses "USD"
  Then no confirmation is asked
  And the project currency is "USD"

@AC-5.13
Scenario: Confirmation with only a house valuation
  Given a project in "EUR" with no jobs, no investments, no bank accounts, no debts, no expenses and a house with 1 valuation for 2026-09 with value 300000.00
  When the user chooses "USD"
  Then a confirmation says the amounts are not converted
  And choosing "Cancel" keeps "EUR" and the value 300000.00

@AC-5.14
Scenario: A house without valuations needs no confirmation
  Given a project in "EUR" with a house and no valuations
  When the user chooses "USD"
  Then no confirmation is asked
  And the project currency is "USD"

@AC-5.15
Scenario Outline: The confirmation states no number of entries
  Given a project in "EUR" with <entries>
  When the user chooses "USD"
  Then the confirmation reads "Existing amounts keep their values and only the currency changes. Amounts are not converted."
  And it states no number of entries

  Examples:
    | entries                                |
    | 1 paycheck                             |
    | 3 debt statements and 2 house valuations |
```

**REQ-6: Unsupported currency** *(unwanted behaviour)*
If a currency other than EUR, USD or GBP is requested, then the app shall reject it with the error code `PROJECT_CURRENCY_UNSUPPORTED` and keep the project currency.

```gherkin
@AC-6.1
Scenario Outline: Unsupported currencies are rejected
  Given a project in "EUR"
  When the currency "<currency>" is requested
  Then it is rejected with error code "PROJECT_CURRENCY_UNSUPPORTED"
  And the project currency is "EUR"

  Examples:
    | currency |
    | CHF      |
    | euro     |
    |          |
```

**REQ-7: Settings are saved with the project** *(ubiquitous)*
The app shall save the project settings in the project file and restore them when the file is opened.

```gherkin
@AC-7.1
Scenario: Currency survives save and open
  Given a project in "GBP" saved to "example-a.varde"
  When the file is opened in a fresh session
  Then the project currency is "GBP"

# @AC-7.2 (removed in v1.0): a file without a settings section is rejected, see AC-7.4.

@AC-7.3
Scenario: The settings are in their own section
  Given a project in "USD" saved to "example-a.varde"
  Then the file has a settings section with the currency "USD"

@AC-7.4
Scenario: A file without settings is rejected
  Given a project file that has no settings section
  And the app holds a project in memory
  When the user opens it
  Then an error with code "PROJECT_INVALID_FILE" is shown
  And the project in memory is unchanged
```

**REQ-8: The currency is shown only in Settings** *(ubiquitous)*
The app shall show the project currency only on the Settings page, and shall show no currency in any other view: not in section titles, on the jobs or accounts, or in the tables.

```gherkin
@AC-8.1
Scenario: Other views show no currency
  Given a project in "USD" with a job and a paycheck
  Then the sections are titled "Yearly totals" and "Entries"
  And the Jobs section and the paychecks table show no currency
  And only the Settings page shows "USD"
```

## 5. Interfaces and contracts

Commands: `get_settings()` returns `{ currency, entry_count }` (the frontend reads the currency only for the Settings page), and `set_currency(currency)` returns the same. `entry_count` (paychecks, annual statements, investment statements, bank entries, debt statements, expenses, house valuations, transactions and budgets) lets the frontend decide whether REQ-5 applies; the number is not displayed.

Menu: the item `open-settings` is added to the app menu, below About, with the accelerator ⌘,. Choosing it emits the event `menu-action` with that id, as the File menu items do (CSD-002 REQ-9).

Project file: the section `settings`, one of the required sections of the project file (CSD-002 REQ-16), for example `"settings": { "currency": "EUR" }`. A file without it, or with an unknown field in it, is rejected (CSD-002 REQ-17).

Error code: `PROJECT_CURRENCY_UNSUPPORTED`.

## 6. Constraints
- CON-1: Amounts are never converted between currencies. Changing the project currency only changes the label. Rationale: no exchange rates exist in the app (NG-1), and `CLAUDE.md` forbids adding amounts across currencies without a conversion.
- CON-2: The settings are stored only in the project file. Rationale: the currency must travel with the data it describes.
- CON-3: The menu item uses Tauri's built-in menu API: no plugin and no extra permission. Rationale: least privilege per `CLAUDE.md`.
- CON-4: The frontend displays the currency it is given and decides nothing about amounts. Rationale: `CLAUDE.md` layout rule.
- CON-5: Tests use synthetic data only. Rationale: the repo is public.
- CON-6: Changing the currency never rounds or reformats an amount: amounts keep their two decimals (CSD-000 CON-8). Rationale: the change only changes the label (CON-1).

## 7. Verification
All behaviour except the screens is proven by `cargo test`. Tests are named `test_csd003_ac_<n>_<m>_<description>` (CSD-000 REQ-6).

| What | How |
|---|---|
| Rust tests | `cargo test test_csd003_` |
| AC-2.1 | `cargo test test_csd003_ac_2_1` checks the table the menu item is built from. Native menus can only be created on the main thread, so the built menu is on the manual checklist |
| Display ACs (left pane order, Settings page, the currency confirmation dialogs, titles without a currency) | `npm test`: `ac-a-settings.test.js` (AC-1.1, AC-1.2, AC-2.2, AC-5.1 to AC-5.3, AC-5.15, AC-8.1). Whether a project has entries is counted by Rust: `cargo test test_csd003_ac_5_` over IPC (`ipc_ac_tests_a/csd003.rs`). Manual checklist for the native parts: ⌘, and the app menu item |

Not covered by a named test yet (0 of 29 ACs; every AC carries a test name).

Done means fmt, clippy (`-D warnings`), `cargo test --all-features` and `npm test` pass.

## 8. Open questions
None.

## 9. Changelog
- 1.5 (23/12/2026): Wording (GitHub issue 132): the tabs, buttons and messages on screen say "Balances" for investments, bank accounts and debts, and "Entries" for income. Approved by the owner.
- 1.4 (22/11/2026): Budgets (CSD-037) also count as entries for the currency confirmation: REQ-5 and the `entry_count` wording (CSD-037 AC-13.1, GitHub issue 82). Back to `draft` until re-approved.
- 1.3 (12/11/2026): Transactions (CSD-032) also count as entries for the currency confirmation: REQ-5 and the `entry_count` wording (CSD-032 AC-18.1). Back to `draft` until re-approved.
- 1.2 (09/11/2026): REQ-1 and AC-1.1 no longer mention the project status indicator, which left the left pane (CSD-024 v0.5, GitHub issue 20). No behaviour change for Settings. Back to `draft` until re-approved.
- 1.1 (03/11/2026): Verification (section 7) lists the real test filters and the ACs that no named test covers yet; claims of tests that do not exist are removed.
- 1.0 (03/11/2026): First release, no legacy. NG-5 removed and AC-7.2 removed: a file without a `settings` section is rejected (new AC-7.4, CSD-002 REQ-17). Section 5 no longer says "next to income" and points to the sections list of CSD-002. The Settings page definition names both preferences, theme and language. CON-6 added (CSD-000 CON-8). Display ACs are covered by DOM tests. The save-overwrite and startup-restore behaviour of decision D14 lives in CSD-002 (REQ-12 to REQ-15). Back to `draft` until re-approved.
- 0.12 (30/10/2026): House valuations (formerly asset valuations) count for the currency confirmation: wording only. Back to `draft` until re-approved (GitHub issue 31).
- 0.11 (29/10/2026): The currency confirmation states no number of entries: it reads "Existing amounts keep their values and only the currency changes. Amounts are not converted." and is still shown only when the project has at least one entry (REQ-5, new AC-5.15, manual checklist). `entry_count` stays in IPC and is not displayed.
- 0.10 (29/10/2026): House valuations (CSD-015) also count as entries for the currency confirmation: REQ-5 reworded, AC-5.13 and AC-5.14 added, `entry_count` counts them. Back to `draft` until the owner approves.
- 0.9 (29/10/2026): Wording only: "major expenses" (CSD-013) is now "expenses" in REQ-5, AC-5.11, AC-5.12 and section 5. No behaviour change.
- 0.8 (29/10/2026): Major expenses (CSD-013) also count as entries for the currency confirmation: REQ-5 reworded, AC-5.11 and AC-5.12 added, `entry_count` counts them. Back to `draft` until the owner approves.
- 0.7 (28/10/2026): Debt statements (CSD-011) also count as entries for the currency confirmation: REQ-5 reworded, AC-5.9 and AC-5.10 added, `entry_count` counts them. Back to `draft` until the owner approves.
- 0.6 (28/10/2026): Bank entries (CSD-009) also count as entries for the currency confirmation: REQ-5 reworded, AC-5.7 and AC-5.8 added, `entry_count` counts them. Back to `draft` until the owner approves.
- 0.5 (28/10/2026): The page is called "Settings" instead of "Project settings" and its currency sits in a "General" panel (definition, REQ-1, AC-1.2), because CSD-008 adds an "Appearance" panel with an application preference. NG-3 points to CSD-008.
- 0.4 (26/10/2026): REQ-8 reversed: the currency is shown only on the Settings page, no longer in section titles (AC-8.1 rewritten).
- 0.3 (26/10/2026): Investment statements (CSD-005) also count as entries for the currency confirmation: REQ-5 reworded, AC-5.5 and AC-5.6 added, `entry_count` counts them. REQ-8 points to the currency in the Investments section titles (CSD-005 REQ-20).
- 0.2 (26/10/2026): The currency confirmation also applies to annual statements (CSD-001 0.9): REQ-5 says entries, AC-5.4 added, `paycheck_count` becomes `entry_count`.
- 0.1 (25/10/2026): initial draft.
