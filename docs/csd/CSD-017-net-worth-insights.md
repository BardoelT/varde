---
id: CSD-017
title: Net worth insights
status: approved
owner: Thijs Bardoel
version: 1.7
last_updated: 01/01/2027
related: [CSD-000, CSD-007, CSD-010, CSD-012, CSD-016, CSD-019, CSD-024, CSD-025, CSD-041]
---

# CSD-017: Net worth insights

## 1. Intent
Each area of the app (houses, investments, bank accounts, debts) has its own yearly chart, but none shows the owner's overall financial state. This capability adds one page, "Net worth", that only provides insights: a chart with one stacked bar per calendar year, with what the owner has (houses, investments and cash) rising above the zero line and what the owner owes (debts) hanging below it, and a marker at the net worth of the year. It is for the owner looking back over their own finances. It reuses the yearly figures of the four areas and adds no data of its own. It is GitHub issue 24.

## 2. Scope
### 2.1 In scope
- A page "Net worth" in the left pane that in the Insights group of the left pane (CSD-024).
- A yearly stacked bar chart with four segments (Houses, Investments, Cash, Debts), a net worth marker, a legend, a tooltip and the highlight of one series.
- Its empty state.

### 2.2 Non-goals
- NG-1: A monthly view, or any granularity other than a calendar year.
- NG-2: A breakdown per house, investment account, bank or debt. The segments are the four totals.
- NG-3: A percentage of growth, a forecast, and any figure other than the four totals and the net worth.
- NG-4: A filter, or hiding a series.
- NG-5: Click-through, zooming, or exporting the chart.
- NG-6: Income and expenses. They are not part of the net worth.
- NG-7: A chart library or any other new dependency.
- NG-8: Estimating a figure for a year in which an area has no record, and carrying a figure forward into such a year (the same non-goal as CSD-016 NG-8).
- NG-9: Tabs on the page, and letting the user choose the colours.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Year** | A calendar year. |
| **Current year** | The calendar year of today, in local time. Its figures run up to the latest record so far and are therefore partial. |
| **Houses** | The total value of a year of CSD-016 (the closing value of CSD-015 REQ-20, counting houses held at the end of the year, CSD-019 REQ-10). |
| **Investments** | The closing balance of a year of CSD-007 (CSD-005 REQ-26). |
| **Cash** | The closing balance of a year over all bank accounts of CSD-010 (CSD-009 REQ-19). It is the sum of the latest balances of the banks, so an overdrawn bank reduces it. |
| **Debts** | The total debt of a year of CSD-012 (the closing balance of CSD-011 REQ-19), never negative. |
| **Net worth (of a year)** | Houses plus Investments plus Cash minus Debts. It can be negative. |

## 4. Requirements

### 4.0 Overview flow
```mermaid
sequenceDiagram
    actor U as User
    participant UI as Frontend (ui/)
    participant CMD as commands/
    participant DOM as domain/
    U->>UI: opens Net worth
    UI->>CMD: get_net_worth_insights()
    CMD->>DOM: net_worth_insights(today)
    DOM-->>CMD: one figure set per year
    CMD-->>UI: figures as decimal strings
    UI->>U: stacked bars, net worth markers, legend
```

**REQ-1: The Net worth page** *(ubiquitous)*
The app shall offer a page "Net worth" with no tabs, holding one panel titled "Net worth per year" with the legend and the chart.

```gherkin
@AC-1.1
Scenario: One panel, no tabs
  Given a project with a bank account entry
  When the user opens "Net worth"
  Then the page shows one panel titled "Net worth per year"
  And there are no tabs
```

**REQ-2: Year series** *(ubiquitous)*
The app shall return, oldest first, one figure set for every calendar year from the earliest year in which any of houses, investments, bank accounts or debts has a record up to and including the later of the current year and the latest year in which any of them has a record (so a year after the current year gets a slot), but for at most 50 years back from that last year, each with Houses, Investments, Cash, Debts and Net worth, computed in Rust. A record older than the 50 years gets no slot, but still counts in the totals of its own area, which this page does not change (for example the yearly totals of CSD-009 REQ-19).

```gherkin
@AC-2.1
Scenario: Range over all four areas
  Given today is 29/10/2026
  And the first record is a bank account entry for 2024-12
  And the first house valuation is for 2025-03
  When the series is computed
  Then it holds the years 2024, 2025 and 2026

@AC-2.3
Scenario: Records after the current year extend the series
  Given today is 29/10/2026
  And the only records are a bank account entry for 2024-12 and one for 2027-02
  When the series is computed
  Then it holds the years 2024, 2025, 2026 and 2027
  And 2025 and 2026 count as 0.00 in the gap, as REQ-4 says

@AC-2.4
Scenario: A very old record gets no slot but still counts
  Given today is 29/10/2026
  And "Example Bank" has an entry for 1950-01 with balance 1000.00 and no other entry
  And "Other Bank" has an entry for 2026-03 with balance 500.00
  When the series is computed
  Then it holds the years 1977 to 2026, which is 50 years
  And 1950 to 1976 have no slot
  And Cash of 2026 is 500.00
  And the yearly totals of CSD-009 REQ-19 still hold a row for 1950 with closing balance 1000.00

@AC-2.2
Scenario: No records at all
  Given a project with no house valuations, investment statements, bank account entries or debt statements
  When the series is computed
  Then it holds no years
```

**REQ-3: Figures of a year** *(ubiquitous)*
For each year the app shall take Houses, Investments, Cash and Debts from the yearly figures of their own areas (section 3) and shall compute Net worth as Houses plus Investments plus Cash minus Debts, so that every figure of this page equals the one on the chart of its area.

```gherkin
@AC-3.1
Scenario: Net worth of a year
  Given 2025 has houses 300000.00, investments 20000.00, cash 5000.00 and debts 9000.00
  When the series is computed
  Then Net worth of 2025 is 316000.00

@AC-3.2
Scenario: Figures equal those of the area charts
  Given the Houses chart shows total value 300000.00 for 2025
  And the Debts chart shows total debt 9000.00 for 2025
  Then this page shows Houses 300000.00 and Debts 9000.00 for 2025

@AC-3.3
Scenario: Debts above everything
  Given 2025 has houses 0.00, investments 0.00, cash 1000.00 and debts 9000.00
  When the series is computed
  Then Net worth of 2025 is -8000.00
```

**REQ-4: Years without records** *(unwanted behaviour)*
If an area has no record in a year of the series, then the app shall give that area 0.00 for the year and shall not carry a figure forward from an earlier year, so that the area counts as 0.00 in the net worth of that year. This is intended, also when it makes the net worth drop.

```gherkin
@AC-4.1
Scenario: Gap year
  Given investments have statements in 2024 and 2026 and none in 2025
  When the series is computed
  Then Investments of 2025 is 0.00

@AC-4.2
Scenario: Before the first record of an area
  Given the first debt statement is for 2026 and the first bank account entry is for 2024
  When the series is computed
  Then Debts of 2024 and 2025 is 0.00

@AC-4.3
Scenario: A gap year counts as zero in the net worth
  Given investments have a statement for 2024 with balance 20000.00 and none for 2025
  And cash is 5000.00 in 2024 and in 2025
  When the series is computed
  Then Net worth of 2024 is 25000.00
  And Net worth of 2025 is 5000.00
```

**REQ-5: Current year is partial** *(state-driven)*
While a year is the current year, the app shall mark it as partial, label it with "YTD" under its bar (as "2026 YTD"), draw it at 55% opacity, and state in its tooltip "Partial year: figures so far".

```gherkin
@AC-5.1
Scenario: The running year
  Given today is 29/10/2026
  When the user opens "Net worth"
  Then the label under the last bar reads "2026 YTD"
  And that bar is drawn at 55% opacity

@AC-5.2
Scenario: A past year
  Given today is 29/10/2026
  Then the label under the 2025 bar reads "2025" and the bar is drawn at full opacity
```

**REQ-6: Chart** *(ubiquitous)*
The app shall draw a stacked bar per year in which Houses, Investments and Cash rise from the zero line in that order from the bottom up and Debts hangs down from it, with the look, the size and the motion of the other yearly charts as CSD-025 (Shared charts) specifies them. A series of 0.00 adds no height. The axis shall reach the highest bar, the deepest Debts and the net worth markers.

```gherkin
@AC-6.1
Scenario: Order of the segments
  Given 2025 has houses 300000.00, investments 20000.00, cash 5000.00 and debts 9000.00
  When the user opens "Net worth"
  Then the 2025 bar rises from Houses at the bottom to Investments and then Cash at the top
  And Debts hangs below the zero line

@AC-6.2
Scenario: Same look as the other charts
  Given this chart and the chart of Bank accounts
  Then both follow the same shared chart rules of CSD-025

@AC-6.3
Scenario: Nothing to draw for a series
  Given 2024 has only cash 5000.00
  Then the 2024 bar has one segment, Cash, and Houses, Investments and Debts add no height

@AC-6.4
Scenario: Negative net worth reaches the axis
  Given 2025 has net worth -8000.00 and debts 9000.00
  Then the axis reaches below -9000.00
```

**REQ-7: Net worth marker** *(ubiquitous)*
For each year in the series the app shall draw a marker across the bar at the net worth of the year, wider than the bar, with its value above it, as the closing-balance marker of CSD-010 REQ-7, with the value label built by the backend in the short format of CSD-025 (Shared charts).

```gherkin
@AC-7.1
Scenario: Marker at the net worth
  Given 2025 has net worth 316000.00
  Then the 2025 marker stands at 316000.00 and shows 316.00k above it

@AC-7.2
Scenario: A negative marker
  Given 2025 has net worth -8000.00
  Then the 2025 marker stands below the zero line and shows -8.00k
```

**REQ-8: Colours and legend** *(ubiquitous)*
The app shall give Houses, Investments and Cash three distinct colours of the shared palette and Debts the loss colour of the Investments chart, defined once as colour tokens per mode, and shall show a legend with the items "Houses", "Investments", "Cash", "Debts" and the marker "Net worth".

```gherkin
@AC-8.1
Scenario: Legend
  When the user opens "Net worth"
  Then the legend shows "Houses", "Investments", "Cash", "Debts" and "Net worth" with their swatches

@AC-8.2
Scenario: Both modes
  Given the theme is Dark
  Then the four colours are the lighter variants and remain distinct from each other
```

**REQ-9: Highlight one series** *(event-driven)*
When the user hovers over or focuses a legend item, or hovers over a segment or the marker, the app shall highlight that series in every year, in the legend and in the open tooltip, and dim the others, and shall undo this when the pointer or the focus leaves.

```gherkin
@AC-9.1
Scenario: Hover a legend item
  Given the chart shows 2024, 2025 and 2026
  When the user hovers over "Cash" in the legend
  Then the Cash segment of every year is highlighted and the other segments are dimmed

@AC-9.2
Scenario: Leave
  Given "Cash" is highlighted
  When the pointer leaves the legend item
  Then all segments return to full opacity
```

**REQ-10: Details of a year** *(event-driven)*
When the user hovers over or focuses a year, the app shall show a tooltip with the year as its title and the rows in the order the bar shows them, from top to bottom: Cash, Investments, Houses, Debts (with a minus sign) and Net worth, with no count of records. A year in which no area has a record shows the note "No records".

```gherkin
@AC-10.1
Scenario: Rows read like the bar
  Given 2025 has houses 300000.00, investments 20000.00, cash 5000.00 and debts 9000.00
  When the user hovers over the 2025 bar
  Then the tooltip lists Cash 5000.00, Investments 20000.00, Houses 300000.00, Debts -9000.00 and Net worth 316000.00 in that order

@AC-10.2
Scenario: A year without records
  Given 2025 lies between years with records and has none itself
  When the user hovers over the 2025 slot
  Then the tooltip shows the title "2025" and the note "No records"

@AC-10.3
Scenario: Keyboard
  When the user focuses the 2025 bar with the keyboard
  Then the same tooltip is shown
```

**REQ-11: Accessible segments** *(ubiquitous)*
Every segment shall carry an accessible label with the series, the year and the value, and every year a description with all five figures.

```gherkin
@AC-11.1
Scenario: Screen reader
  Given 2025 has cash 5000.00
  When a screen reader reads the Cash segment of 2025
  Then it announces "Cash", 2025 and 5000.00
```

**REQ-12: No records yet** *(state-driven)*
While no area has a record, the app shall show the note "No data yet. The chart appears once there is a house, investment, bank balance or debt." and no chart. While only some areas have records, the others shall contribute 0.00 and stay in the legend.

```gherkin
@AC-12.1
Scenario: Empty project
  Given a new project
  When the user opens "Net worth"
  Then the note is shown and no chart is drawn

@AC-12.2
Scenario: Only one area has records
  Given only bank account entries exist
  When the user opens "Net worth"
  Then the chart shows Cash and the legend still lists Houses, Investments and Debts
```

**REQ-13: Current figures** *(event-driven)*
When the user opens "Net worth", the app shall show figures computed from the project at that moment, saved or not.

```gherkin
@AC-13.1
Scenario: Figures follow changes
  Given "Net worth" showed cash 5000.00 for 2026
  And the user added a bank account entry for 2026-10 with balance 6000.00
  When the user opens "Net worth" again
  Then the 2026 Cash segment shows 6000.00
```

**REQ-14: Net worth in the sale year of a house** *(ubiquitous)*
The app shall let the net worth of the year in which a house is sold drop by the value the house had, because the house is no longer held at the end of that year and leaves the yearly values (CSD-019 REQ-10), and the sale proceeds touch no cash (CSD-019 REQ-11). This dip is intended.

```gherkin
@AC-14.1
Scenario: The dip in the sale year
  Given a house sold on 10/06/2026 whose latest valuation is 2025-12 with value 210000.00
  And cash is 20000.00 in 2025 and in 2026
  When the series is computed
  Then Houses and Net worth of 2025 are 210000.00 and 230000.00
  And Houses and Net worth of 2026 are 0.00 and 20000.00
```

**REQ-15: Future-dated records** *(ubiquitous)*
The app shall count a record dated later than today in the year of its date, like any other record of that year, and shall not mark a year after the current year as partial.

```gherkin
@AC-15.1
Scenario: A later month of the current year
  Given today is 29/10/2026
  And "Example Bank" has an entry for 2026-12 with balance 6000.00 and no other entry in 2026
  When the series is computed
  Then Cash of 2026 is 6000.00

@AC-15.2
Scenario: A year after the current year
  Given today is 29/10/2026
  And "Example Bank" has an entry for 2027-02 with balance 7000.00
  When the series is computed
  Then the series ends with 2027
  And Cash of 2027 is 7000.00

@AC-15.3
Scenario: A year after the current year is not partial
  Given today is 29/10/2026
  And "Example Bank" has an entry for 2027-02 with balance 7000.00
  When the series is computed
  Then 2026 is marked partial
  And 2027 is not marked partial
```

**REQ-16: The page follows the person filter** *(state-driven)*
While a person is selected in the person filter (CSD-041 REQ-10), the page Net worth shall draw the series and figures of that person's shares, and the household figures otherwise.

```gherkin
@AC-16.1
Scenario: Net worth of one person
  Given "Me" and "Sam" each own 50.00% of a bank account with a balance of 10000.00 at the end of 2026 and nothing else
  When "Sam" is selected
  Then the net worth of 2026 is 5000.00

@AC-16.2
Scenario: The household is the sum of the full amounts
  Given the account of AC-16.1
  When "Household" is selected
  Then the net worth of 2026 is 10000.00
```

## 5. Interfaces and contracts

Command: `get_net_worth_insights()` returns the series, oldest year first, and an empty list when no area has a record:

```json
{
  "years": [
    { "year": 2025, "houses": "300000.00", "investments": "20000.00", "cash": "5000.00",
      "debts": "9000.00", "net_worth": "316000.00", "has_records": true, "is_partial": false },
    { "year": 2026, "houses": "0.00", "investments": "0.00", "cash": "0.00",
      "debts": "0.00", "net_worth": "0.00", "has_records": false, "is_partial": true }
  ]
}
```

`debts` is never negative: the chart draws it below the zero line and the tooltip shows it with a minus sign. `has_records` is used to detect a year in which no area has a record and is not displayed. Amounts are decimal strings in the project currency (CSD-003), rounded as CSD-000 CON-8 says. The label above each net worth marker and the short axis labels are text built in Rust (format: CSD-025), and the frontend only displays them. The command only reads the project; it changes nothing and the project file is unchanged.

## 6. Constraints
- CON-1: The chart reuses the shared chart code of the frontend (`ui/shared/yearly-chart.js`) and adds no chart library or other dependency, and the other yearly charts keep working unchanged. Rationale: NG-7, and `CLAUDE.md` asks before adding dependencies.
- CON-2: The frontend displays figures computed in Rust and computes no amounts, not even the net worth or a sum of the segments. The only arithmetic is turning values into positions. Rationale: `CLAUDE.md` layout rule.
- CON-3: No network access. Rationale: `CLAUDE.md` Tauri security rules.
- CON-4: The four yearly figures come from the same code that draws the chart of their own area, not from a second calculation. Rationale: REQ-3, so the figures can never differ between pages.
- CON-5: Tests and fixtures use synthetic data only. Rationale: the repo is public.
- CON-6: Colours are defined once as tokens per mode and none is written inline in the page code. Rationale: one place to adjust, and both modes stay in step.
- CON-7: Every money amount of this page follows CSD-000 CON-8 (2 decimals, half-up). Rationale: one rounding rule for the whole application.

## 7. Verification
Tests are named `test_csd017_ac_<n>_<m>_<description>` (CSD-000 REQ-6) and run with `cargo test test_csd017_`; display ACs are checked by DOM tests (`npm test`, dev-only test harness in `ui/tests/`, a tests-only exception to the no-npm rule) whose titles carry the AC id. The shared chart behaviour (look, size, motion, label format) is verified in CSD-025.

| What | How |
|---|---|
| Rust tests (the data) | `cargo test test_csd017_` |
| Display ACs with a DOM test | `npm test`: `empty-states.test.js` (AC-12.1, empty project) and `ac-c2-net-worth.test.js` (the page without tabs, the order of the segments, the axis, the legend, highlight, tooltip, accessible labels, fresh figures, the colour tokens of both modes) |
| Display ACs without a DOM test (jsdom has no layout or rendering: how the 55% opacity and the colours look on screen) | Checked by hand |

Not covered by a named test yet (0 of 34 ACs; no test carries the AC id): none.

Done means fmt, clippy (`-D warnings`), `cargo test --all-features` and `npm test` pass.

## 8. Open questions
- OQ-1: (resolved 03/11/2026) A record dated in a year after the current year is accepted and the series extends to the latest year with a record, at most 50 years back from that year (REQ-2, REQ-15). A year after the current year is not marked partial.

## 9. Changelog
- 1.7 (01/01/2027): the box 3 panel moved to the Ratios page (CSD-018, CSD-044), so the page holds one panel again; approved by the owner.
- 1.6 (31/12/2026): the page also holds the box 3 panel while box 3 is on (CSD-044, GitHub issue 145); approved by the owner.
- 1.5 (23/12/2026): Wording (GitHub issue 132): the tabs, buttons and messages on screen say "Balances" for investments, bank accounts and debts, and "Entries" for income. Approved by the owner.
- 1.4 (20/12/2026): The page follows the person filter (new REQ-16, CSD-041, GitHub issue 18). Back to `draft` until re-approved.
- 1.3 (04/11/2026): Live references follow the split of the former CSD-020: the held-at-year-end rule and the sale proceeds are CSD-019 REQ-10 and REQ-11 (definition of Houses, the net-worth dip requirement); no behaviour change. Back to `draft` until re-approved.
- 1.2 (03/11/2026): Verification (section 7) lists the real test filters and the ACs that no named test covers yet; claims of tests that do not exist are removed.
- 1.1 (03/11/2026): Resolved OQ-1: the series runs from the earliest year with a record to the later of the current year and the latest year with a record, so future years get a slot (REQ-2, AC-2.3, REQ-15, AC-15.2 changed, AC-15.3 new), and spans at most 50 years back from its last year, older records still count (AC-2.4). Back to `draft` until re-approved.
- 1.0 (03/11/2026): Money follows CSD-000 CON-8 (CON-7). The net worth of a sale year drops by the sold house, and a year without a record counts as 0.00, both stated as intended (REQ-14 with CSD-020 REQ-10 and REQ-11; REQ-4, AC-4.3). Future-dated records: the current year counts them, a later year is not shown (REQ-15, OQ-1). The look, size, motion and short labels of the chart now refer to CSD-025 instead of repeating them (REQ-6, REQ-7: marker labels read "316.00k" and "-8.00k"). Navigation moved to CSD-024; references to house purchase and sale point to CSD-020. The display ACs are covered by DOM tests. Back to `draft` until re-approved.
- 0.5 (30/10/2026): The segment Assets is renamed Houses (legend, tooltip, note and the `houses` field of the figures). A settled debt (CSD-020) counts like any debt: its 0.00 statement takes it out of Debts. No other requirement changes. Back to `draft` until re-approved (GitHub issue 31).
- 0.4 (29/10/2026): The Houses figure counts houses held at the end of the year, so a sold house drops out from its sale year (definition of Houses, CSD-020 REQ-10; GitHub issue 27). No other change.
- 0.3 (29/10/2026): The plot height scales with the height of the window instead of being a fixed 390 px: with the page scrolled to the top the chart ends at the bottom of the window, and the plot is never lower than 260 px. It is recomputed when the window is resized.
- 0.2 (29/10/2026): The tooltip rows (REQ-10, AC-10.1) read Cash, Investments, Houses, Debts, Net worth, so they follow the bar from top to bottom as AC-6.1 stacks it; 0.1 listed them in the opposite order, which contradicted AC-6.1.
- 0.1 (29/10/2026): initial draft, from GitHub issue 24 and the grill-me interview. It follows CSD-010 and CSD-016 (yearly series, partial year, marker, tooltip, highlight, look and size), with four fixed series, Debts below the zero line and a net worth marker. Approving it also changes CSD-004 REQ-1 (the "Reports" placeholder becomes "Net worth") and the combined-chart non-goals of CSD-012 NG-5 and CSD-016 NG-5.
