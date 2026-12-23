---
id: CSD-039
title: Quick search and jump (⌘K)
status: approved
owner: Thijs Bardoel
version: 0.5
last_updated: 23/12/2026
related: [CSD-000, CSD-022, CSD-024, CSD-028, CSD-030, CSD-032, CSD-034, CSD-035, CSD-038, CSD-041]
---

# CSD-039: Quick search and jump (⌘K)

## 1. Intent
Varde holds many things on many pages and tabs: accounts, houses, debts, jobs, paychecks, statements, thousands of bank transactions, categories and rules. Finding one means knowing which page and which tab it lives on, and then scrolling or filtering to it. This capability adds a quick-search palette. The user opens it with ⌘K (Ctrl+K on Windows), types a few words, and chooses a result. The app then opens the right page and tab, brings the record into view and highlights it for a moment. Everything the app shows can be found, as well as the pages themselves. The palette only finds and jumps; it never changes data. It is for a single user, works on the data of the open project only and makes no network call. It is GitHub issue 67.

## 2. Scope
### 2.1 In scope
- Opening and closing the palette (menu item, ⌘K, Ctrl+K, Esc).
- What can be found, how a query matches, how results are ordered, grouped and capped.
- Choosing a result by keyboard or mouse, and the jump: page, tab, filters, paging, scroll and highlight.
- Discrete mode, language, project switches and failures.

### 2.2 Non-goals
- NG-1: Searching or matching amounts (REQ-13).
- NG-2: Fuzzy matching, typo tolerance, synonyms or ranking by use.
- NG-3: Actions in the palette (adding, editing or deleting a record, running an import, switching a setting). It only finds and jumps.
- NG-4: Recent searches, favourites or a remembered query.
- NG-5: Searching outside the open project (other files, the web, help text, Settings options). The page Settings is found, its individual options are not.
- NG-6: A search box on every page. The palette is the one search; the table filters of CSD-028 stay as they are.
- NG-7: Any other shortcut that opens a page (CSD-024 NG-4 stays for those).
- NG-8: Searching a record's notes or other fields not listed in REQ-4.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Palette** | The dialog with a search field and a list of results, opened with ⌘K. |
| **Kind** | The sort of thing a result is: a page, or one of the record kinds in REQ-4. |
| **Result** | One row in the palette: a kind, a name, a secondary text and, for a finished record, a status label. |
| **Group** | The results of one kind, under a heading with the kind's name. |
| **Reveal** | The jump to a result: open its page and tab, clear what hides it, scroll to it and highlight it. |
| **Highlight** | A short mark on the revealed row or panel that fades after 2 seconds (REQ-12). |
| **Finished record** | A record that is no longer active: a sold house, a settled debt, a closed account (REQ-8). |

## 4. Requirements

### 4.0 Overview flow
```mermaid
sequenceDiagram
    actor U as User
    participant UI as Frontend (ui/)
    participant CMD as commands/
    participant DOM as domain/
    U->>UI: ⌘K (menu item or Ctrl+K)
    UI->>U: palette opens, empty query lists the pages
    U->>UI: types "knab salary"
    UI->>CMD: search(query, limit) after a short pause
    CMD->>DOM: match, rank, cap
    DOM-->>CMD: results (kind, id, name, detail, status)
    CMD-->>UI: results
    UI->>U: grouped results, first one selected
    U->>UI: Enter on a result
    UI->>UI: reveal(kind, id): page, tab, filters, "Load more", scroll
    UI->>U: palette closes, the row is highlighted for 2 seconds
```

**REQ-1: Open the palette** *(event-driven)*
When the user chooses "Quick Search…" in the View menu or presses ⌘K (Ctrl+K on Windows), the app shall open the palette with an empty search field that has the focus, from whichever page is shown.

```gherkin
@AC-1.1
Scenario: Shortcut opens it
  Given the app is on the Debts page and no dialog is open
  When the user presses ⌘K
  Then the palette is open
  And the search field is empty and has the focus

@AC-1.2
Scenario: Menu item
  When the user chooses "Quick Search…" in the View menu
  Then the palette opens
  And the menu item shows the shortcut ⌘K

@AC-1.3
Scenario: Pressing the shortcut again closes it
  Given the palette is open
  When the user presses ⌘K
  Then the palette is closed

@AC-1.4
Scenario: Windows
  Given the app runs on Windows
  When the user presses Ctrl+K
  Then the palette opens once
```

**REQ-2: Close the palette** *(event-driven)*
When the user presses Esc, clicks outside the palette or chooses a result, the app shall close the palette and give the focus back to where it was, unless the jump (REQ-11) moves it.

```gherkin
@AC-2.1
Scenario: Esc closes
  Given the palette is open with the query "knab"
  When the user presses Esc
  Then the palette is closed
  And the focus is back on the element that had it before

@AC-2.2
Scenario: Nothing is kept
  Given the user closed the palette with the query "knab"
  When the user opens it again
  Then the search field is empty
```

**REQ-3: Not over another dialog** *(unwanted behaviour)*
If a form or dialog is open when the user presses ⌘K, then the app shall not open the palette and shall leave that dialog and what was typed in it unchanged.

```gherkin
@AC-3.1
Scenario: A form is open
  Given the form "Add paycheck" is open with the gross salary "3,000.00" typed
  When the user presses ⌘K
  Then the palette does not open
  And the form is still open with "3,000.00"
```

**REQ-4: What can be found** *(ubiquitous)*
The palette shall find the pages and the records below, matching on the texts in the table and showing the secondary text beside the name.

| Kind | Found by | Secondary text | Opens |
|---|---|---|---|
| Page | the name in the left pane (Dashboard, Household, Income, Expenses, Transactions, Bank accounts, Investments, Houses, Debts, Net worth, Ratios, Settings) | its group, such as "Wealth" | that page |
| Person | name | role (Adult or Child) | Household, the person highlighted |
| Job | employer, title | title, if any | Income, tab "Jobs" |
| Paycheck, annual statement | employer, month (`YYYY-MM`) or year | employer | Income, tab "Entries" |
| Investment account | name | none | Investments, tab "Accounts" |
| Investment balance | account name, month | account | Investments, tab "Balances" |
| Bank account | name | none | Bank accounts, tab "Accounts" |
| Bank balance | account name, month | account | Bank accounts, tab "Balances" |
| House | name | none | Houses, tab "Houses" |
| House valuation | house name, month | house | Houses, tab "Valuations" |
| Debt | name, name of the linked house | linked house, if any | Debts, tab "Debts" |
| Debt balance | debt name, month | debt | Debts, tab "Balances" |
| Expense | name, category, date | category | Expenses, tab "Expenses" |
| Transaction account | name, bank (Knab, ABN AMRO) | none | Transactions, tab "Accounts" |
| Category | name | none | Transactions, tab "Categories" |
| Rule | the text it matches, its category | category | Transactions, tab "Rules" |
| Transaction | counterparty, description, category, date | account | Transactions, tab "Transactions" |
| Budget | category, the months it has a budget for | none | Transactions, tab "Budgets" |

The row of a budget is the category row of the month or year the Budgets tab shows; when the budget is not in it, the reveal marks the tab itself. A debt statement that is the opening row of a debt is not a result.

```gherkin
@AC-4.1
Scenario Outline: One of each kind is found
  Given a project with <record>
  When the user types "<query>"
  Then a result of the kind "<kind>" is shown
  And choosing it opens the page "<page>" on the tab "<tab>"

  Examples:
    | record                                               | query            | kind         | page          | tab                      |
    | the person "Sam"                                     | sam              | Person       | Household     | none                     |
    | the job "Example Employer"                           | example employer | Job          | Income        | Jobs                     |
    | a paycheck of "Example Employer" for 2026-10         | 2026-10          | Paycheck     | Income        | Paychecks and statements |
    | the bank account "Example Current" of "Example Bank" | example bank     | Bank account | Bank accounts | Accounts                 |
    | the category "Groceries"                             | groceries        | Category     | Transactions  | Categories               |
    | a transaction with the counterparty "Example Shop"   | example shop     | Transaction  | Transactions  | Transactions             |
    | none (the page)                                      | ratios           | Page         | Ratios        | none                     |

@AC-4.2
Scenario: Pages and records of every kind in the table are covered
  Given a project with at least one record of every kind in REQ-4
  Then a query that matches the record's "Found by" text finds it
```

**REQ-5: Empty query lists the pages** *(state-driven)*
While the search field is empty, the palette shall list the pages, in the order of the left pane (CSD-024 REQ-1) with Settings last, and no records.

```gherkin
@AC-5.1
Scenario: Pages first
  When the palette opens
  Then it lists Dashboard, Income, Expenses, Transactions, Bank accounts, Investments, Houses, Debts, Net worth, Ratios and Settings in that order
  And it lists no record
```

**REQ-6: Matching** *(ubiquitous)*
The palette shall match a query against the "Found by" texts of REQ-4 as follows: the query is split on spaces into words, a result matches only if every word is found in one of its texts (in any order), a word matches anywhere inside a text, and upper and lower case and accents make no difference.

```gherkin
@AC-6.1
Scenario: All words must match
  Given a transaction with counterparty "Example Employer" and description "Salary October"
  When the user types "salary example"
  Then the transaction is found
  When the user types "salary landlord"
  Then it is not found

@AC-6.2
Scenario: Case and accents
  Given a category named "Café"
  When the user types "CAFE"
  Then the category is found

@AC-6.3
Scenario: Inside a word
  Given a bank account named "Example Savings"
  When the user types "ings"
  Then it is found

@AC-6.4
Scenario Outline: Dates the way they are shown
  Given a transaction dated 25/10/2026
  When the user types "<query>"
  Then the transaction is found

  Examples:
    | query      |
    | 25/10/2026 |
    | 2026-10    |

@AC-6.5
Scenario: Only spaces
  When the user types "   "
  Then the palette behaves as with an empty query (REQ-5)
```

**REQ-7: Order and size of the results** *(ubiquitous)*
The palette shall order the results into groups by kind in the order of the table in REQ-4, and inside a group put the results whose name starts with the first word of the query first and the others after them, each part sorted by name and, for equal names, by detail; it shall show at most 5 results per group and at most 50 in total, and under a group with more matches it shall show "N more" with the number of matches that are not shown.

```gherkin
@AC-7.1
Scenario: Starts-with first
  Given the categories "Groceries" and "Online groceries"
  When the user types "gro"
  Then "Groceries" is listed before "Online groceries"

@AC-7.2
Scenario: Five per group
  Given 12 transactions that match "salary"
  When the user types "salary"
  Then the group "Transactions" shows 5 results and the line "7 more"

@AC-7.3
Scenario: Fifty in total
  Given a query that matches 10 records in each of 12 kinds
  Then the palette shows 50 results: the first 10 groups with 5 each
  And the groups 11 and 12 are not shown
  And the line "N more" of each shown group counts every match that is not shown

@AC-7.4
Scenario: The count is exact
  Given 1,200 transactions that match "salary"
  When the user types "salary"
  Then the group shows 5 results and the line "1,195 more"
```

**REQ-8: Finished records are found, with a label** *(ubiquitous)*
The palette shall also find finished records, and shall show a muted status label on them: "Sold" for a sold house and "Settled" for a settled debt. No other record can be finished today, so there is no other label.

```gherkin
@AC-8.1
Scenario: A sold house
  Given a house "Example House" that was sold on 15/03/2026
  When the user types "example house"
  Then it is found with the label "Sold"

@AC-8.2
Scenario: Active records have no label
  Given an active bank account "Example Savings"
  Then its result shows no status label
```

**REQ-9: A result shows what it is** *(ubiquitous)*
Each result shall show its kind (as the heading of its group and as a label on the row), its name and its secondary text from REQ-4, and shall show no amount.

```gherkin
@AC-9.1
Scenario: A transaction result
  Given a transaction of -12.50 with counterparty "Example Shop" in the account "Example Current"
  When the user types "example shop"
  Then the result shows "Example Shop", the account "Example Current" and the kind "Transaction"
  And the result shows no amount
```

**REQ-10: Keyboard and mouse** *(event-driven)*
When the user presses ↓, ↑, Home or End, the palette shall move the selection through the results, including the "N more" lines, without leaving the search field; when the user presses Enter on a result it shall reveal it, when the user presses Enter on an "N more" line it shall show up to 50 matches of that group, and when the user clicks a result it shall reveal it; the first result shall be selected whenever the results change.

```gherkin
@AC-10.1
Scenario: Move and choose
  Given the palette shows 3 results for "example"
  Then the first result is selected
  When the user presses ↓ twice and then Enter
  Then the third result is revealed

@AC-10.2
Scenario: Expand a group
  Given the group "Transactions" shows 5 results and "7 more"
  When the user selects "7 more" and presses Enter
  Then the group shows all 12 results
  And the selection stays on the first of the new rows

@AC-10.5
Scenario: A group of more than 50
  Given the group "Transactions" has 1,200 matches
  When the user expands it
  Then it shows 50 results and the line "1,150 more"

@AC-10.3
Scenario: Mouse
  When the user clicks a result
  Then it is revealed

@AC-10.4
Scenario: No result selected when there is none
  Given the query "zzzz" matches nothing
  When the user presses Enter
  Then nothing happens and the palette stays open
```

**REQ-11: Reveal a result** *(event-driven)*
When the user chooses a result, the app shall close the palette and show the result's page, select its tab (CSD-035), clear the filter of the table that would hide it (CSD-028), raise the number of rows shown ("Load more" on Transactions, CSD-032 REQ-15) until the row is shown, scroll it into view and highlight it, and shall do this for every kind in REQ-4 through the same step.

```gherkin
@AC-11.1
Scenario: A transaction deep in the list
  Given 450 transactions and the transaction "Example Shop" is number 430, newest first
  When the user chooses it in the palette
  Then the Transactions page shows the tab "Transactions" with at least 430 rows
  And the row "Example Shop" is in view and highlighted

@AC-11.2
Scenario: A filter that hides the record
  Given the Transactions list is filtered on the category "Groceries"
  And the chosen transaction has the category "Rent"
  When the user chooses it in the palette
  Then the filter on the category is cleared
  And the row is shown and highlighted

@AC-11.3
Scenario: Another page and tab
  Given the app shows the Dashboard
  When the user chooses the house valuation of 01/10/2026 of "Example House"
  Then the Houses page shows the tab "Valuations"
  And that valuation is highlighted

@AC-11.4
Scenario: A page result
  When the user chooses the page "Ratios"
  Then the Ratios page is shown
  And nothing is highlighted

@AC-11.5
Scenario: The page header is expanded
  When the user chooses a result on another page
  Then the page header is expanded at the top as for any page change (CSD-024 REQ-12)
```

**REQ-12: The highlight is short** *(ubiquitous)*
The app shall highlight the revealed row or panel for 2 seconds and then remove the highlight, and while the system setting "reduce motion" is on it shall show a static outline for the same 2 seconds instead of an animation.

```gherkin
@AC-12.1
Scenario: Fades away
  When a result is revealed
  Then the row is highlighted
  And after 2 seconds the highlight is gone

@AC-12.2
Scenario: Reduce motion
  Given the system setting "reduce motion" is on
  When a result is revealed
  Then the row has a static outline and no animation for 2 seconds
```

**REQ-13: No amounts** *(ubiquitous)*
The palette shall not match a query against any amount and shall not show any amount, so that it reveals no amount while Discrete mode (CSD-030) is on and needs no separate rule for it.

```gherkin
@AC-13.1
Scenario: An amount does not match
  Given a transaction of -1,250.00 with the description "Rent October"
  When the user types "1250"
  Then the transaction is not found

@AC-13.2
Scenario: Discrete mode
  Given Discrete mode is on
  When the user types "rent"
  Then the results show their names and secondary texts
  And no result holds a digit of any amount
```

**REQ-14: Language** *(ubiquitous)*
The palette shall write its own texts, the kind names, the status labels, the page names and the "N more" line, in the language of the app (CSD-022), and shall match the names of pages in that language; names and descriptions the user typed or imported shall be matched and shown as they are stored.

```gherkin
@AC-14.1
Scenario: Dutch
  Given the language is Dutch
  When the user types "bankrek"
  Then the page "Bankrekeningen" is found

@AC-14.2
Scenario: User text is not translated
  Given the language is Dutch and a category named "Groceries"
  When the user types "groceries"
  Then the category is found and shown as "Groceries"
```

**REQ-15: A project change closes the palette** *(event-driven)*
When a project is opened, replaced or created while the palette is open, the app shall close the palette and keep no results.

```gherkin
@AC-15.1
Scenario: Project replaced
  Given the palette is open with results
  When another project is opened
  Then the palette is closed
  And opening it again shows an empty field
```

**REQ-16: Read only** *(ubiquitous)*
The palette and the reveal shall not change the project: they shall not set the unsaved indicator, create an undo step (CSD-027) or write the project file; and they shall not change a filter or a tab that is not needed to show the record.

```gherkin
@AC-16.1
Scenario: Nothing is unsaved
  Given a saved project
  When the user searches and reveals a record
  Then the unsaved indicator is not shown
  And Undo is still not available
```

**REQ-17: The record is gone** *(unwanted behaviour)*
If the chosen record no longer exists when the user chooses it, then the app shall keep the palette open, show a short message that the record no longer exists, and refresh the results.

```gherkin
@AC-17.1
Scenario: Deleted in between
  Given the palette shows the transaction "Example Shop"
  And that transaction is deleted before the user chooses it
  When the user chooses it
  Then the palette stays open
  And a message says the record no longer exists
  And the results are searched again
```

**REQ-18: No matches** *(state-driven)*
While a non-empty query matches nothing, the palette shall show the line "No results" with the query and no group.

```gherkin
@AC-18.1
Scenario: Nothing found
  When the user types "zzzz"
  Then the palette shows "No results for "zzzz""
  And no group is shown
```

**REQ-19: Input is bounded** *(unwanted behaviour)*
If the query is longer than 100 characters, or the limit is below 1 or above 50, then `search` shall use the first 100 characters of the query and bring the limit into the range 1 to 50 instead of failing.

```gherkin
@AC-19.1
Scenario Outline: Out-of-range input
  When search is called with a query of <length> characters and the limit <limit>
  Then it answers with at most <max> results

  Examples:
    | length | limit | max |
    | 150    | 20    | 20  |
    | 5      | 0     | 1   |
    | 5      | 500   | 50  |
    | 5      | 50    | 50  |
```

**REQ-20: Search fails** *(unwanted behaviour)*
If the search fails, then the palette shall stay open, show a safe message without a file path in place of the results, and search again at the next keystroke.

```gherkin
@AC-20.1
Scenario: The command fails
  Given the palette is open
  When search fails with a safe error
  Then the palette shows the message of the error and no results
  And the next keystroke searches again
```

**REQ-21: Usable with a keyboard and a screen reader** *(ubiquitous)*
The palette shall be a dialog with a search field that is a combobox with a results list, shall announce the selected result and the number of results, and shall be fully usable without the mouse.

```gherkin
@AC-21.1
Scenario: Roles
  When the palette is open
  Then the dialog has an accessible name "Quick search"
  And the search field has the role combobox and refers to the results list
  And the selected result is marked as selected

@AC-21.2
Scenario: Count announced
  When the user types "example"
  Then a polite live region says the number of results
```

**REQ-22: A search field in the corner** *(ubiquitous)*
The app shall show a search field at the top right of every page, in the page header, that opens the palette when it is clicked or reached with the keyboard, and shall name the shortcut in it, so that a person who does not know ⌘K (Ctrl+K on Windows) can find the search.

```gherkin
@AC-22.1
Scenario: The field opens the palette
  Given any page is shown
  Then a search field with the text "Search" and the shortcut "⌘K" is at the top right of the page header
  When the user clicks it
  Then the palette opens with an empty search field that has the focus

@AC-22.2
Scenario: The field stays in view and is reachable
  Given the page is scrolled and the header is compressed
  Then the search field is still shown, at the top right
  And it is a button that can be focused and pressed with Enter or Space

@AC-22.3
Scenario: The shortcut is the one of the platform
  Given the app runs on Windows
  Then the field names Ctrl+K and not ⌘K
```

## 5. Interfaces and contracts
Command: `search(query: String, limit: u32, kind: Option<Kind>)` returns a list of `{ kind, id, name, detail, status }`, in the order and the counts of REQ-7. It also returns, for each kind, the total number of matches (`more` is computed from it), so the frontend only draws. Without `kind` it answers for all kinds (REQ-7); with `kind` it answers for that kind alone, which is how a group is expanded (REQ-10). The matching, ordering and capping are in `domain/` and have no Tauri or IO code; the command only bounds the input (REQ-19) and maps errors. A result carries no amount.

Each page that holds records exposes `reveal(kind, id)` for the kinds it owns. It selects the tab, clears the filter that would hide the record, raises the paging, scrolls and highlights, and answers whether the record was found (REQ-17). The palette knows the pages' kinds and nothing of their tables.

Menu: a "Quick Search…" item in the View menu with ⌘K (macOS) and Ctrl+K (Windows), forwarded like the other items as the `menu-action` `open-quick-search`. On Windows the page also catches Ctrl+K (CSD-038 REQ-8).

## 6. Constraints
- CON-1: The palette is a native `<dialog>`; vanilla HTML, CSS and JS, no new dependency, plugin, permission or network call. Rationale: `CLAUDE.md` (dependencies, network, Tauri security).
- CON-2: Its styles and the highlight are in `ui/styles/`, with no `style=` attribute (CSP). Rationale: `CLAUDE.md`.
- CON-3: Rust matches, ranks and counts the records; the frontend only draws what it gets (`CLAUDE.md` layout rule). The pages are not project data and their names are in the language of the app, which only the frontend knows, so the frontend matches the page names itself (the same words, case and accents rules). `search` reads one state of the project, so a result list never mixes two states.
- CON-4: The query is untrusted input and is bounded (REQ-19); it is never logged, as it can hold names and descriptions (`CLAUDE.md`, privacy).
- CON-5: Matching is done on the stored texts, case and accents folded with Unicode normalisation, with no new crate unless one is approved first. Rationale: ask before adding a crate (`CLAUDE.md`).
- CON-6: Fixtures are synthetic ("Example Bank", "Example Employer", round amounts). The example project (CSD-002 REQ-21) needs no change, because it already holds a record of each kind. Rationale: `CLAUDE.md`, privacy.
- CON-7: No search state is stored, neither in the project file nor in the preferences. Rationale: NG-4, nothing to migrate.

## 7. Verification
Tests are named `test_csd039_ac_<n>_<m>_<description>` (CSD-000 REQ-6).

| What | How |
|---|---|
| Matching, ordering, caps, counts, finished records, input bounds, no amounts (AC-4.2, AC-5.1, AC-6.1 to AC-6.5, AC-7.1 to AC-7.4, AC-8.1, AC-8.2, AC-9.1, AC-13.1, AC-19.1) | `cargo test test_csd039_`; unit tests in `domain/`, with `proptest` for "every result matches every word" |
| The results as a whole | `cargo test golden`: a new golden file for `search` over the example project |
| Display and keyboard (AC-22.1 to AC-22.3, AC-1.1, AC-1.3, AC-2.1, AC-2.2, AC-3.1, AC-10.1 to AC-10.4, AC-12.1, AC-12.2, AC-13.2, AC-14.1, AC-14.2, AC-15.1, AC-17.1, AC-18.1, AC-20.1, AC-21.1, AC-21.2) | `npm test`: `quick-search.test.js` with a fake Tauri bridge fed with the golden file |
| Reveal (AC-4.1, AC-11.1 to AC-11.5, AC-16.1) | `npm test`: `quick-search-reveal.test.js`, one test per kind in REQ-4, each checking that the target row is in the page, visible and highlighted |
| Needs the real menu and keys | Manual checklist: AC-1.2 (menu item and ⌘K), AC-1.4 (Ctrl+K on a Windows PC) |

Done means fmt, clippy (`-D warnings`), `cargo test --all-features` and `npm test` pass.

## 8. Open questions
- OQ-1: (resolved 20/12/2026) A rule is found by the text it matches on and the name of its category (REQ-4).
- OQ-2: (resolved 20/12/2026) No account can be closed today, so only "Sold" and "Settled" exist (REQ-8).

## 9. Changelog
- 0.5 (23/12/2026): Wording (GitHub issue 132): the tabs, buttons and messages on screen say "Balances" for investments, bank accounts and debts, and "Entries" for income. Approved by the owner.
- 0.4 (20/12/2026): People are found by name and open the page Household (REQ-4, CSD-041 REQ-16, GitHub issue 18).
- 0.3 (20/12/2026): REQ-22, a search field at the top right of the page header that opens the palette, so the search can be found without knowing ⌘K.
- 0.2 (20/12/2026): built. REQ-4 follows the fields the app really has (an account has only a name, a job has an employer and a title, a transaction account has a bank; no provider, address or lender), REQ-8 has no "Closed" label, CON-3 says the frontend matches the page names, OQ-1 and OQ-2 resolved, and the Budgets row is explained under REQ-4. `search` takes an optional `kind` (section 5).
- 0.1 (20/12/2026): initial draft, from GitHub issue 67 and the interview. Extends CSD-024 (View menu item, NG-4) and CSD-038 (Windows shortcut), which are amended to refer to it.
