---
id: CSD-006
title: Income insights
status: approved
owner: Thijs Bardoel
version: 1.7
last_updated: 23/12/2026
related: [CSD-000, CSD-001, CSD-002, CSD-003, CSD-004, CSD-007, CSD-025, CSD-035, CSD-040, CSD-041]
---

# CSD-006: Income insights

> Tabs: the tabs of this page are set by CSD-035 (Page tabs). Where this CSD says "Overview tab", lists the Overview sections, or selects the Overview tab in an AC, CSD-035 REQ-1 to REQ-3 govern instead.

## 1. Intent
The Income page lists jobs, paychecks and a table of yearly totals, but a table does not show whether income is growing. This capability adds an insights layer to the Income page: a chart of income per year, split into gross salary, holiday pay and bonus or, on a toggle, into the jobs it came from, with the year-over-year growth of total gross (GitHub issue 107). It is for the owner looking back over their own employment history. It supersedes CSD-001 NG-6 for this view only.

## 2. Scope
### 2.1 In scope
- An "Insights" tab on the Income page, next to the existing content ("Overview").
- A yearly stacked bar chart over all jobs, with growth per year and a tooltip.
- A toggle on that chart between the split by pay component and the split by job (REQ-19 to REQ-24).
- Its empty states.
- Gross after pension on the chart, in both views (REQ-25 to REQ-28, CSD-040).

### 2.2 Non-goals
- NG-1: A monthly view, or any granularity other than a calendar year.
- NG-2: A job filter, and growth per job. (The breakdown per job is in scope from v1.5, REQ-19 to REQ-24.)
- NG-8: A split of a job's segment into salary, holiday pay and bonus in the by-job view, and remembering the chosen view between visits.
- NG-3: Summary growth figures such as the compound annual growth rate, and forecasts (CSD-001 NG-4).
- NG-4: (withdrawn in v1.7, see REQ-29.)
- NG-5: Click-through, zooming, or exporting the chart.
- NG-6: Charts on the Dashboard (CSD-004 NG-2 stays) or on the Net worth page, which has its own chart (CSD-017).
- NG-7: A chart library or any other new dependency.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Year** | A calendar year. Entries are summed per year over all jobs, as in the yearly totals (CSD-001 REQ-11). |
| **Current year** | The calendar year of today, in local time. Its figures run up to and including the current month, and are therefore partial. |
| **Growth** | The change in total gross of a year against the year before, in percent, with two decimals (CSD-000 CON-8). |
| **Job series** | The pieces of one job in the by-job view: its total gross per year. Its name is the employer, or "Employer (Title)" when another job with an entry has the same employer, or "Employer (dd/mm/yyyy)" with the start date when the title is the same too (REQ-20). |
| **View** | What the stacked bars are split into: **By pay component** (gross salary, holiday pay, bonus; the default) or **By job**. |
| **Saved amount, gross after pension** | As in CSD-040 section 3, for the persons shown (CSD-041). |
| **Entry** | A paycheck of a monthly job or an annual statement of a yearly job (CSD-001). |

## 4. Requirements

### 4.0 Overview flow
```mermaid
sequenceDiagram
    actor U as User
    participant UI as Frontend (ui/)
    participant CMD as commands/
    participant DOM as domain/
    U->>UI: opens the Insights tab
    UI->>CMD: get_income_insights()
    CMD->>DOM: insights(today)
    DOM-->>CMD: one figure set per year, with growth
    CMD-->>UI: figures as decimal strings
    UI->>U: stacked bars, growth labels
```

**REQ-1: Tabs on the Income page** *(ubiquitous)*
The Income page shall offer the tabs "Overview" and "Insights", with Overview, which holds the existing content, shown first.

```gherkin
@AC-1.1
Scenario: Overview is shown first
  Given a project with one job
  When the user opens the Income page
  Then the Overview tab is selected
  And it shows the Jobs, Yearly totals and Paychecks and statements sections

@AC-1.2
Scenario: Switching to Insights
  Given the Income page shows the Overview tab
  When the user selects the Insights tab
  Then the Overview sections are hidden
  And the insights chart is shown

@AC-1.3
Scenario: No jobs yet
  Given a project without jobs
  When the user opens the Income page
  Then the prompt to add the first job is shown
  And there are no tabs
```

**REQ-2: Year series** *(ubiquitous)*
The app shall return one set of figures for every calendar year from the year of the earliest entry up to and including the later of the current year and the year of the latest entry, but for at most 50 years back from that last year, oldest year first, holding the sums over all jobs of gross salary, holiday pay, bonus and total gross, and the number of entries. The number of entries is part of the data only: the Insights tab does not display it. An entry older than the 50 years gets no slot, but still counts in every total of CSD-001 and CSD-004 that spans all years.

```gherkin
@AC-2.1
Scenario: Series runs from the first entry to the current year
  Given today is 26/10/2026
  And the earliest entry is a paycheck for 2024-03
  And there are entries in 2025 and 2026
  When the insights are requested
  Then the series holds the years 2024, 2025 and 2026 in that order

@AC-2.2
Scenario: Two jobs are summed
  Given today is 26/10/2026
  And "Example Employer" has an annual statement for 2025 of salary 30000.00, holiday pay 2400.00 and bonus 0.00
  And "Example Agency" has an annual statement for 2025 of salary 5000.00, holiday pay 0.00 and bonus 1000.00
  When the insights are requested
  Then the year 2025 has gross salary 35000.00, holiday pay 2400.00, bonus 1000.00, total gross 38400.00 and 2 entries

@AC-2.3
Scenario: A single year
  Given today is 26/10/2026
  And the only entry is a paycheck for 2026-09
  When the insights are requested
  Then the series holds only the year 2026

@AC-2.4
Scenario: An entry after the current year extends the series
  Given today is 26/10/2026
  And the earliest entry is a paycheck for 2024-03
  And the latest entry is an annual statement for 2027
  When the insights are requested
  Then the series holds the years 2024, 2025, 2026 and 2027

@AC-2.5
Scenario: A very old entry gets no slot but still counts
  Given today is 26/10/2026
  And "Example Employer" has an annual statement for 1950 of salary 1000.00, holiday pay 0.00 and bonus 0.00
  And the only other entry is an annual statement for 2026
  When the insights are requested
  Then the series holds the years 1977 to 2026, which is 50 years
  And 1950 to 1976 have no slot
  And the 1950 statement still counts in the totals of CSD-001
```

**REQ-3: Years without entries** *(unwanted behaviour)*
If a year in the series has no entries, then the app shall return that year with all amounts 0.00 and 0 entries.

```gherkin
@AC-3.1
Scenario: Gap year
  Given today is 26/10/2026
  And there are entries in 2022 and 2024 but none in 2023
  When the insights are requested
  Then the year 2023 has total gross 0.00 and 0 entries
  And the series holds the years 2022, 2023, 2024, 2025 and 2026
```

**REQ-4: Current year is partial** *(state-driven)*
While a year is the current year, the app shall mark it as partial. A year after the current year is not marked partial and looks like any other year.

```gherkin
@AC-4.1
Scenario: Current year is marked
  Given today is 26/10/2026
  And there are entries in 2025 and 2026
  When the insights are requested
  Then the year 2026 is marked partial
  And the year 2025 is not

@AC-4.2
Scenario: A future year is not marked partial
  Given today is 26/10/2026
  And an annual statement for 2027
  When the insights are requested
  Then the year 2027 is not marked partial
```

**REQ-5: Growth** *(ubiquitous)*
The app shall calculate the growth of a year as (total gross − total gross of the year before) ÷ total gross of the year before × 100, rounded to two decimal places half-up (CSD-000 CON-8), where a decrease that rounds to 0.00 is given as 0.00 without a sign.

```gherkin
@AC-5.1
Scenario Outline: Growth per year
  Given today is 26/10/2026
  And the total gross of 2023 is <previous>
  And the total gross of 2024 is <current>
  When the insights are requested
  Then the growth of 2024 is "<growth>"

  Examples:
    | previous  | current   | growth |
    | 32400.00  | 34480.00  | 6.42   |
    | 40000.00  | 39000.00  | -2.50  |
    | 20000.00  | 20090.00  | 0.45   |
    | 20000.00  | 20000.00  | 0.00   |
    | 40000.00  | 40002.00  | 0.01   |
    | 100000.00 | 99999.00  | 0.00   |
```

**REQ-6: No growth available** *(unwanted behaviour)*
If a year is the first in the series, has no entries, or has nothing to compare with (a total gross of 0.00 in the year before, or for the current year in the months compared, REQ-29), then the app shall give it no growth.

```gherkin
@AC-6.1
Scenario: First year has no growth
  Given today is 26/10/2026
  And the earliest entry is in 2024
  When the insights are requested
  Then the year 2024 has no growth

@AC-6.2
Scenario: Current year without entries has no growth
  Given today is 26/10/2026
  And there are entries in 2025 and none in 2026
  When the insights are requested
  Then the year 2026 has no growth

@AC-6.3
Scenario: Year after a gap has no growth
  Given today is 26/10/2026
  And there are entries in 2022 and 2024 but none in 2023
  When the insights are requested
  Then the years 2023 and 2024 have no growth
```

**REQ-29: Growth of the current year** *(state-driven)*
While a year is the current year and has entries, the app shall calculate its growth as in REQ-5 over these amounts: if neither the current year nor the year before has an annual statement, the total gross of the current year against the total gross of the paychecks of the year before from January up to and including the latest month with a paycheck in the current year; otherwise the total gross of the current year against that of the whole year before. The entries are those of the persons shown (CSD-041), over all their jobs.

```gherkin
@AC-29.1
Scenario: Paychecks only compare the same months
  Given today is 26/10/2026
  And 2025 has a paycheck of 3000.00 in every month
  And 2026 has a paycheck of 3300.00 in January up to and including September
  When the insights are requested
  Then the growth of 2026 is 10.00

@AC-29.2
Scenario: An annual statement compares with the whole year before
  Given today is 26/10/2026
  And 2025 has an annual statement of 40000.00
  And 2026 has a paycheck of 3000.00 in January up to and including September
  When the insights are requested
  Then the growth of 2026 is -32.50

@AC-29.3
Scenario: A mix compares with the whole year before
  Given today is 26/10/2026
  And 2025 has a paycheck of 3000.00 in every month and an annual statement of 4000.00 from another job
  And 2026 has a paycheck of 3000.00 in January up to and including September
  When the insights are requested
  Then the growth of 2026 is -32.50

@AC-29.4
Scenario: No paycheck in the same months gives no growth
  Given today is 26/10/2026
  And 2025 has paychecks from October only
  And 2026 has paychecks in January up to and including September
  When the insights are requested
  Then the year 2026 has no growth
```

**REQ-7: Chart** *(ubiquitous)*
The Insights tab shall draw one stacked bar per year in the order received, built from gross salary, holiday pay and bonus, on a y-axis from 0 to a rounded-up value of at least the largest total gross, with gridlines, short axis labels whose text is provided by the backend (format in CSD-025), a legend naming the three amounts, and no currency. The chart has the size and the zero line of every yearly chart (REQ-17).

```gherkin
@AC-7.1
Scenario: Stacked bars per year
  Given the series holds the years 2024, 2025 and 2026
  When the user opens the Insights tab
  Then three bars are drawn, 2024 on the left and 2026 on the right
  And each bar is stacked from gross salary, holiday pay and bonus
  And the legend names Gross salary, Holiday pay and Bonus

@AC-7.2
Scenario: Axis covers the largest year
  Given the largest total gross is 38400.00
  When the user opens the Insights tab
  Then the top of the y-axis is at least 38400.00
  And the axis starts at 0

@AC-7.3
Scenario: Gap year is an empty slot
  Given the year 2023 has total gross 0.00
  When the user opens the Insights tab
  Then 2023 has a labelled slot without a bar

@AC-7.4
Scenario: Current year is marked
  Given the year 2026 is partial
  When the user opens the Insights tab
  Then the 2026 bar has a lighter fill
  And its label reads "2026 YTD"
```

**REQ-8: Growth labels** *(ubiquitous)*
The Insights tab shall show the growth of each year with a growth value as a second line under its year label, as "+x.xx%" or "-x.xx%", "0.00%" for no change (also for a decrease that rounds to 0.00, without a sign) and "–" for no growth, using the negative colour only for decreases.

```gherkin
@AC-8.1
Scenario Outline: Growth label
  Given the growth of a year is <growth>
  When the user opens the Insights tab
  Then the label of that year reads "<label>"

  Examples:
    | growth | label  |
    | 6.42   | +6.42% |
    | -2.50  | -2.50% |
    | 0.00   | 0.00%  |
    | none   | –      |

@AC-8.2
Scenario: Only decreases are red
  Given the growth of 2023 is -2.50 and of 2024 is 6.42
  When the user opens the Insights tab
  Then the label of 2023 uses the negative colour
  And the label of 2024 does not
```

**REQ-9: Details of a year** *(event-driven)*
When the user hovers over or moves keyboard focus to a year, the Insights tab shall show a tooltip with the year's gross salary, holiday pay, bonus, total gross and growth, in the order of REQ-18 and as REQ-12 lays out. The tooltip shows no count of entries, and for a year without entries it shows the note "No entries".

```gherkin
@AC-9.1
Scenario: Tooltip on hover
  Given the year 2025 has gross salary 31000.00, holiday pay 2480.00, bonus 1000.00 and total gross 34480.00
  When the user hovers over the 2025 bar
  Then a tooltip shows those four amounts and the growth of 2025
  And it shows no count of entries

@AC-9.4
Scenario: Tooltip of a year without entries
  Given the year 2023 has no entries
  When the user hovers over its slot
  Then the tooltip shows the note "No entries"
  And it shows no count of entries

@AC-9.2
Scenario: Tooltip on keyboard focus
  Given the Insights tab shows the chart
  When the user moves focus to the 2025 bar with the Tab key
  Then the same tooltip is shown
  And the tooltip disappears when focus leaves the bar

@AC-9.3
Scenario: Accessible label
  Given the year 2025 has total gross 34480.00 and growth 6.42
  When a screen reader reads the 2025 bar
  Then it announces the year, the four amounts and the growth
```

**REQ-10: No entries yet** *(state-driven)*
While the project has jobs but no entries, the Insights tab shall show a note instead of a chart.

```gherkin
@AC-10.1
Scenario: Jobs without entries
  Given a project with one job and no paychecks or statements
  When the user opens the Insights tab
  Then the note "No income yet. The chart appears once there is a paycheck or an annual statement." is shown
  And no chart is drawn
```

**REQ-11: Current figures** *(event-driven)*
When the user opens the Insights tab, the app shall show figures computed from the project at that moment.

```gherkin
@AC-11.1
Scenario: Figures follow changes
  Given the Insights tab showed total gross 34480.00 for 2025
  And the user added a bonus of 500.00 to a paycheck of 2025 on the Overview tab
  When the user opens the Insights tab again
  Then the 2025 bar shows total gross 34980.00

@AC-11.2
Scenario: Last entry deleted
  Given the Insights tab showed a chart
  And the user deleted the only entry on the Overview tab
  When the user opens the Insights tab again
  Then the note of AC-10.1 is shown and no chart is drawn
```

**REQ-12: Legend with the selected year** *(event-driven)*
When the user hovers over or moves keyboard focus to a year, the Insights tab shall show in the tooltip of that year the colour swatch of the legend on the rows of gross salary, holiday pay and bonus, and shall place the tooltip beside the year's bar, to its right with its top aligned to the top of the bar, to its left when there is no room on the right, and inside the chart area, or centred over its slot when the year has no bar. The legend in the panel header stays.

```gherkin
@AC-12.1
Scenario: Swatches match the legend
  Given the year 2025 has gross salary 31000.00, holiday pay 2480.00 and bonus 1000.00
  When the user hovers over the 2025 bar
  Then the tooltip rows Gross salary, Holiday pay and Bonus each show the swatch of the same colour as in the legend
  And the rows Total gross and Growth show no swatch

@AC-12.2
Scenario: Tooltip beside the bar
  Given the chart shows the years 2024, 2025 and 2026
  When the user hovers over the 2024 bar
  Then the tooltip is shown to the right of that bar
  And its top is level with the top of that bar

@AC-12.3
Scenario: Tooltip flips near the right edge
  Given the chart shows the years 2024, 2025 and 2026
  When the user hovers over the 2026 bar and the tooltip does not fit to its right
  Then the tooltip is shown to the left of that bar
  And it stays inside the chart area

@AC-12.4
Scenario: Year without a bar
  Given the year 2023 has total gross 0.00
  When the user hovers over its slot
  Then the tooltip is centred over that slot

@AC-12.5
Scenario: Header legend stays
  Given the Insights tab shows the chart
  When the user hovers over a year
  Then the legend in the panel header is still shown

@AC-12.6
Scenario: Keyboard focus shows the same tooltip
  Given the Insights tab shows the chart
  When the user moves focus to the 2025 bar with the Tab key
  Then the tooltip is shown beside that bar with the same swatches
```

**REQ-13: Highlight while hovering** *(removed in v1.3)*
Moved to CSD-025 REQ-9, which holds the highlight of one series for every chart. AC-13.1 to AC-13.7 are replaced by CSD-025 AC-9.1 to AC-9.4.

**REQ-14: Motion** *(removed in v1.3)*
Moved to CSD-025 REQ-10. AC-14.1 to AC-14.3 are replaced by CSD-025 AC-10.1.

**REQ-15: Reduced motion** *(removed in v1.3)*
Moved to CSD-025 REQ-10. AC-15.1 is replaced by CSD-025 AC-10.2.

**REQ-16: Refined look** *(removed in v1.3)*
Moved to CSD-025 REQ-11 and REQ-12. AC-16.1 to AC-16.4 and AC-17.1, AC-17.2 are replaced by CSD-025 AC-11.x and AC-12.x.

**REQ-17: Size, look and legend of the chart** *(ubiquitous)*
The Insights tab shall draw the chart with the size and the look of CSD-025 REQ-11 and REQ-12 and list in its legend (CSD-025 REQ-13) the series Gross salary, Holiday pay and Bonus, each with its colour swatch.

```gherkin
@AC-17.3
Scenario: Legend lists the series
  Given the Insights tab shows the chart
  Then the legend lists Gross salary, Holiday pay and Bonus, each with its colour swatch
```

# @AC-17.1 (removed in v1.3): the size and the zero line are in CSD-025 REQ-11 and REQ-12 (AC-11.x, AC-12.x).
# @AC-17.2 (removed in v1.3): the size and the zero line are in CSD-025 REQ-11 and REQ-12 (AC-11.x, AC-12.x).

**REQ-18: Tooltip rows in the order of the bar** *(ubiquitous)*
The tooltip of a year shall list its rows in the order the bar shows them, top to bottom: Bonus, Holiday pay and Gross salary, followed by Total gross and Growth.

```gherkin
@AC-18.1
Scenario: Rows read like the bar
  Given the year 2025 has gross salary 31000.00, holiday pay 2480.00 and bonus 1000.00
  When the user hovers over the 2025 bar
  Then the tooltip rows are, from top to bottom, Bonus, Holiday pay, Gross salary, Total gross and Growth
```

**REQ-19: Toggle between the views** *(ubiquitous)*
The Insights tab shall show above the chart a segmented control (the shared `segmented` control, as on the Transactions insights) with the choices "By pay component" and "By job", the first selected each time the tab is opened, and shall draw the chart in the chosen view without asking Rust again. The choice is not stored. While the project has no entries (REQ-10) the control is not shown.

```gherkin
@AC-19.1
Scenario: Opens on pay components
  Given a project with entries
  When the user opens the Insights tab
  Then "By pay component" is pressed and "By job" is not
  And the legend names Gross salary, Holiday pay and Bonus

@AC-19.2
Scenario: Switching to jobs
  Given the Insights tab shows the view By pay component
  When the user selects "By job"
  Then "By job" is pressed and its state is announced to screen readers
  And each bar is stacked from the jobs that have an entry in that year
  And the legend names the jobs

@AC-19.3
Scenario: The view resets
  Given the user selected "By job"
  When the user opens another tab and then the Insights tab again
  Then "By pay component" is pressed

@AC-19.4
Scenario: No toggle without entries
  Given a project with one job and no entries
  When the user opens the Insights tab
  Then the note of AC-10.1 is shown and no toggle is shown
```

**REQ-20: Job series** *(ubiquitous)*
The app shall return, next to the year series, one series per job that has at least one entry in a year of the series (REQ-2), ordered by start date, oldest first, ties by employer name (case-insensitive) and then by job id, each with its name as the Definitions give it. A job with no entry in the series is not delivered. An ended job is delivered for the years in which it has entries. The sum of the job series in a year equals the total gross of that year.

```gherkin
@AC-20.1
Scenario: Series per job in start order
  Given "Example Agency" started on 01/01/2025 and "Example Employer" started on 01/03/2024
  And both have entries in 2025
  When the insights are requested
  Then the job series are "Example Employer" and then "Example Agency"

@AC-20.2
Scenario: Same employer, different titles
  Given two jobs at "Example Employer" with titles "Analyst" and "Senior Analyst", both with entries
  When the insights are requested
  Then the job series are named "Example Employer (Analyst)" and "Example Employer (Senior Analyst)"

@AC-20.3
Scenario: Same employer and same title
  Given two jobs at "Example Employer" both with title "Analyst" starting on 01/03/2024 and 01/06/2025, both with entries
  When the insights are requested
  Then the job series are named "Example Employer (01/03/2024)" and "Example Employer (01/06/2025)"

@AC-20.4
Scenario: Same employer, one without a title
  Given two jobs at "Example Employer", one without a title and one titled "Analyst", both with entries
  When the insights are requested
  Then the job without a title is named "Example Employer (dd/mm/yyyy)" with its start date
  And the other "Example Employer (Analyst)"

@AC-20.5
Scenario: A job without entries is left out
  Given "Example Employer" has entries and "Example Agency" has none
  When the insights are requested
  Then only "Example Employer" is a job series

@AC-20.6
Scenario: Series add up to the year
  Given the two jobs of AC-2.2
  When the insights are requested
  Then the job series of 2025 hold 32400.00 and 6000.00
  And together they equal the total gross 38400.00 of 2025

@AC-20.7
Scenario: A deleted job is gone
  Given two jobs with entries in 2025
  When the user deletes one of them and the insights are requested
  Then only the other job is a job series
  And the total gross of 2025 is its own

@AC-20.8
Scenario: A gap year has no job pieces
  Given there are entries in 2022 and 2024 but none in 2023
  When the insights are requested
  Then the year 2023 has no job pieces and no job totals
```

**REQ-21: By-job chart** *(ubiquitous)*
In the view By job the Insights tab shall draw one stacked bar per year, built from one piece per job with an entry in that year (its total gross), bottom to top in the order of REQ-20, with the axis, the zero line, the size, the partial year, the gap years, the motion and the look of the view By pay component, and a legend (CSD-025 REQ-13) naming the jobs with their colour swatches.

```gherkin
@AC-21.1
Scenario: Pieces per job
  Given 2025 has the job series "Example Employer" 32400.00 and "Example Agency" 6000.00
  When the user selects "By job"
  Then the 2025 bar has two pieces, "Example Employer" below "Example Agency"
  And the legend lists both jobs with their swatches

@AC-21.2
Scenario: A job without an entry in a year has no piece
  Given "Example Agency" has no entry in 2024
  When the user selects "By job"
  Then the 2024 bar has no piece of "Example Agency"

@AC-21.3
Scenario: The axis does not move
  Given the largest total gross is 38400.00
  When the user switches between the views
  Then the axis is the same in both

@AC-21.4
Scenario: The name is plain text
  Given a job with the employer "<b>Example</b>"
  When the user selects "By job"
  Then the legend and the tooltip show the characters "<b>Example</b>" and no formatting
```

**REQ-22: Growth in the by-job view** *(ubiquitous)*
In the view By job the Insights tab shall show the growth of each year under its year label exactly as REQ-5, REQ-6 and REQ-8 give it for the total gross. There is no growth per job.

```gherkin
@AC-22.1
Scenario: Same growth label in both views
  Given the growth of 2025 is 6.42
  When the user switches between the views
  Then the label of 2025 reads "+6.42%" in both
```

**REQ-23: Tooltip in the by-job view** *(event-driven)*
When the user hovers over or moves keyboard focus to a year in the view By job, the Insights tab shall show a tooltip with one row per job series that has a piece in that year (its swatch, its name and its total gross), in the order of the bar, top to bottom, followed by Total gross and Growth, with the "No entries" note for a year without entries, placed as REQ-12 places it. The rows show no split into salary, holiday pay and bonus. The accessible label of the year names the jobs and their amounts, the total gross and the growth.

```gherkin
@AC-23.1
Scenario: Tooltip rows per job
  Given 2025 has "Example Employer" 32400.00 and "Example Agency" 6000.00
  When the user selects "By job" and hovers over the 2025 bar
  Then the rows are, top to bottom, "Example Agency", "Example Employer", Total gross and Growth
  And the job rows show the swatch of their legend item

@AC-23.2
Scenario: Gap year
  Given 2023 has no entries
  When the user selects "By job" and hovers over its slot
  Then the tooltip shows the note "No entries"

@AC-23.3
Scenario: Accessible label
  Given 2025 has "Example Employer" 32400.00 and "Example Agency" 6000.00
  When a screen reader reads the 2025 bar in the view By job
  Then it announces the year, both jobs with their amounts, the total gross and the growth
```

**REQ-24: Colour of a job series** *(ubiquitous)*
A job series shall be drawn in the colour of the colour slot stored on the job (CSD-001 REQ-33, CSD-025 REQ-14), so that it is the same in every year, in the legend and in the tooltip, and does not change when other jobs are added or deleted, and a ninth job shares the colour of the first. The legend highlight of CSD-025 REQ-9 applies to job series.

```gherkin
@AC-24.1
Scenario: Colour is the same everywhere
  Given the job "Example Employer" has colour slot 0
  When the user selects "By job"
  Then its pieces in every year, its legend swatch and its tooltip swatch have the colour of slot 0

@AC-24.2
Scenario: Ninth job
  Given the ninth job has colour slot 0
  When the user selects "By job"
  Then it has the colour of slot 0

@AC-24.3
Scenario: Deleting a job does not recolour the others
  Given "Example Agency" has colour slot 1 and "Example Employer" has colour slot 0
  When the user deletes "Example Employer" and opens the Insights tab in the view By job
  Then "Example Agency" still has the colour of slot 1
```

**REQ-25: Marker at gross after pension** *(ubiquitous)*
In both views the Insights tab shall draw for every year with entries the marker of CSD-025 REQ-7 at the year's gross after pension, so at the total gross in a year without a pension saving. A year without entries has no marker, also when it has a pension saving. The growth percentage stays that of the total gross (REQ-5).

```gherkin
@AC-25.1
Scenario: A year with a saving
  Given 2025 has total gross 50000.00 and a saved amount of 5000.00
  When the user opens the Insights tab
  Then the 2025 bar has a marker at 45000.00 with the short label of 45000.00

@AC-25.2
Scenario: A year without a saving
  Given 2024 has total gross 40000.00 and no pension saving
  When the user opens the Insights tab
  Then the 2024 bar has a marker at 40000.00

@AC-25.3
Scenario: A year without entries
  Given 2023 has no entries and a pension saving of 1000.00
  Then 2023 has no marker

@AC-25.4
Scenario: Both views
  When the user switches to "By job"
  Then the markers stay where they are
```

**REQ-26: Pension saved hangs from the top** *(event-driven)*
When a year with entries has a gross after pension below its total gross, the Insights tab shall draw in both views one piece that hangs from the total gross down to the marker, in the negative colour, as a capital loss does on the Investments chart (CSD-007 REQ-7). It is not divided over the pay components or the jobs.

```gherkin
@AC-26.1
Scenario: Hanging piece
  Given 2025 has total gross 50000.00 and a saved amount of 5000.00
  When the user opens the Insights tab
  Then a piece hangs from 50000.00 down to 45000.00 in the negative colour

@AC-26.2
Scenario: No saving, no piece
  Given 2024 has no pension saving
  Then the 2024 bar has no hanging piece
```

**REQ-27: Legend and tooltip** *(ubiquitous)*
The legend shall have the item "Gross after pension" for the marker, and the item "Pension saved" only when a year of the series has a hanging piece. The tooltip of a year with entries shall show, after "Total gross", the row "Pension saved" (only in a year with a saved amount, with the whole saved amount) and the row "Gross after pension", and then "Growth". The accessible label of the year shall name the same figures.

```gherkin
@AC-27.1
Scenario: Tooltip rows
  Given 2025 has total gross 50000.00 and a saved amount of 5000.00
  When the user hovers over the 2025 bar
  Then after "Total gross" the rows are "Pension saved" 5000.00, "Gross after pension" 45000.00 and "Growth"

@AC-27.2
Scenario: A project without pension savings
  Given no pension saving
  Then the legend has "Gross after pension" and no "Pension saved"
```

**REQ-28: Whose figures** *(state-driven)*
While the person filter is "Household", the saved amounts and the gross after pension shall be summed as CSD-040 REQ-15 does, and while one person is selected they shall be that person's.

```gherkin
@AC-28.1
Scenario: One person selected
  Given "Alex" saved 2000.00 and "Sam" saved 5000.00 in 2026
  When the user selects "Sam"
  Then "Pension saved" of 2026 is 5000.00
```

## 5. Interfaces and contracts

Command: `get_income_insights()` returns the series, oldest year first:

```json
{
  "years": [
    { "year": 2024, "gross_salary": "30000.00", "holiday_pay": "2400.00", "bonus": "0.00", "total_gross": "32400.00", "entry_count": 12, "is_partial": false, "growth_percent": null },
    { "year": 2025, "gross_salary": "31000.00", "holiday_pay": "2480.00", "bonus": "1000.00", "total_gross": "34480.00", "entry_count": 12, "is_partial": false, "growth_percent": "6.42" },
    { "year": 2026, "gross_salary": "26000.00", "holiday_pay": "0.00", "bonus": "0.00", "total_gross": "26000.00", "entry_count": 10, "is_partial": true, "growth_percent": "-24.59" }
  ]
}
```

The same command also returns `job_series` and, per year, the pieces and amounts per job (REQ-20 to REQ-23); the frontend switches between the views without a second call:

```json
{
  "job_series": [
    { "key": "job-…", "name": "Example Employer", "colour_slot": 0 },
    { "key": "job-…", "name": "Example Agency", "colour_slot": 1 }
  ],
  "years": [
    { "year": 2025, "job_pieces": [ { "series": "job-…", "low": "0.00", "high": "32400.00", "hangs": false, "rounding": "none" } ], "job_totals": [ { "series": "job-…", "total_gross": "32400.00" } ] }
  ]
}
```

The job series appear in the order of REQ-20, `job_pieces` use the piece format of CSD-025 section 5, and `job_totals` carry the amounts for the tooltip.

From v1.6 each year also carries `pension_saved`, `after_pension` and, in a year with entries, `marker` (`{ "value", "label" }`, CSD-025 section 5). The hanging piece is the last of `pieces` and of `job_pieces`, with the series `pension` and `hangs` true. The axis ticks include the markers (CSD-025 REQ-3).

`entry_count` stays in the payload (Rust-side use and tests) but the frontend does not display it, not in the tooltip and not elsewhere. `years` is empty when there are no entries. `growth_percent` is a decimal string with two decimals or `null`. Amounts are decimal strings. The text of the short axis labels is built by Rust and delivered with the series, and the frontend only displays it (format: CSD-025). Rust decides "today" (local time), the years, the partial flag and the growth, and the frontend only displays what it receives.

## 6. Constraints
- CON-1: Figures and growth are computed in Rust and displayed as received; the frontend only scales values to positions on the chart. Rationale: `CLAUDE.md` layout rule.
- CON-2: Amounts and growth use `rust_decimal::Decimal` and are rounded as CSD-000 CON-8 states (two decimals, half-up). Rationale: `CLAUDE.md` money rules and one rounding rule project-wide.
- CON-3: The chart is plain SVG drawn in `ui/`, with no chart library, no new crate and no network access. Rationale: `CLAUDE.md` dependency and Tauri security rules.
- CON-4: Chart colours come from CSS variables and are legible in light and dark mode. Rationale: the app already supports both.
- CON-5: The tabs of the Income page behave as before (CSD-001 is unchanged apart from NG-6). The view By pay component is unchanged by v1.5. Rationale: this capability adds a view and changes no income behaviour.
- CON-6: Tests and fixtures use synthetic data only. Rationale: the repo is public.
- CON-7: The highlight of CSD-025 REQ-9 is drawn with CSS classes and carries no meaning by colour alone. Rationale: readers who cannot tell the colours apart, and no new dependency.
- CON-8: Motion is drawn with CSS transitions only and respects the reduced-motion preference of CSD-025 REQ-10. Rationale: no new dependency, and users who ask for less motion.

## 7. Verification
The figures are proven by `cargo test`. Tests are named `test_csd006_ac_<n>_<m>_<description>` (CSD-000 REQ-6).

| What | How |
|---|---|
| Rust tests (data) | `cargo test test_csd006_` |
| Rust tests (REQ-20 data) | `cargo test test_csd006_ac_20_` and `test_csd006_ac_24_` |
| Display ACs (REQ-7 to REQ-18 and AC-1.1 to AC-1.3; for v1.5 also AC-19.x, AC-21.x to AC-23.x, AC-24.x in `ac-a-income-insights.test.js`) | `npm test`: `ac-a-income-insights.test.js` (AC-1.1 to AC-1.3, AC-7.1 to AC-7.4, AC-8.2, AC-9.1 to AC-9.3, AC-11.1, AC-11.2, AC-12.1, AC-12.5, AC-12.6, AC-17.3, AC-18.1). Manual checklist (jsdom has no layout: AC-12.2 to AC-12.4, the placement and centring of the tooltip; and the look and motion): motion of the tooltip and the dimming, reduced motion, bar shape, gridlines, labels, tooltip look and colours in both modes, tabs, bars and legend, axis, gap and YTD years, growth labels and colours, tooltip by mouse and keyboard, swatches and placement of the tooltip, chart size (plot height scaling with the window, 64 px slots) and legend, tooltip row order and "No entries" note without counts, legend and segment highlight on hover and legend-item focus across all years, no highlight on keyboard focus, empty note, refresh after a change, light and dark mode. The shared chart behaviour has DOM tests under CSD-025 |

Not covered by a named test yet (3 of 59 ACs; no test carries the AC id): AC-12.2 to AC-12.4 (placement of the tooltip, needs layout: checked by hand).

Done means fmt, clippy (`-D warnings`), `cargo test --all-features` and `npm test` pass.

## 8. Open questions
None. (The colour slot of a job is stored in the project file, owner decision of 11/12/2026: CSD-001 REQ-33, CSD-002 REQ-38.)

## 9. Changelog
- 1.7 (23/12/2026): The current year gets a growth (GitHub issue 131): against the same months of last year when both years hold paychecks only, else against the whole of last year (new REQ-29, REQ-6 and AC-6.2 changed, NG-4 withdrawn). Approved by the owner.
- 1.6 (23/12/2026): Gross after pension on the chart: a marker on every year with entries, a hanging "Pension saved" piece, legend and tooltip rows (new REQ-25 to REQ-28). The growth percentage moves under the year label, so it does not collide with the marker label (REQ-8, REQ-22; GitHub issue 133). Approved by the owner.
- 1.5 (11/12/2026): The chart gets a toggle between the split by pay component and the split by job (GitHub issue 107): NG-2 narrowed, NG-8, REQ-19 to REQ-24, the job series in the command payload. A job's colour is a slot stored on the job (CSD-001 v2.3 REQ-33, CSD-002 v3.7 REQ-38, owner decision). Back to `draft` until re-approved.
- 1.4 (18/11/2026): The Overview tab is split into one tab per panel and removed; CSD-035 (Page tabs) governs the tabs of this page (GitHub issue 73). No other change. Back to `draft` until re-approved.
- 1.3 (03/11/2026): The copies of the look, size and motion text are gone; this CSD points to CSD-025 (REQ-13 to REQ-15 removed in favour of CSD-025 REQ-9 and REQ-10, REQ-16 and REQ-17 reduced to the pointer and the legend items, AC-16.x and AC-17.1, 17.2 removed). Back to `draft` until re-approved.
- 1.2 (03/11/2026): Verification (section 7) lists the real test filters and the ACs that no named test covers yet; claims of tests that do not exist are removed. NG-6 names the Net worth page (CSD-017) instead of the Reports page, which no longer exists. Back to `draft` until re-approved.
- 1.1 (03/11/2026): The series runs to the later of the current year and the latest year with an entry, so future years get a slot, and spans at most 50 years back from its last year, older entries still count in the totals (REQ-2, new AC-2.4, AC-2.5; owner decision). A future year is not partial (REQ-4, new AC-4.2). Back to `draft` until re-approved.
- 1.0 (03/11/2026): Growth is rounded to two decimals half-up instead of one decimal with banker's rounding (CSD-000 CON-8): REQ-5 (AC-5.1 values and two new rows), REQ-8 (label "+x.xx%", AC-8.1, AC-8.2), AC-9.3, the JSON example and CON-2; a decrease that rounds to 0.00 shows no sign. The text of the short axis labels is provided by the backend, the format is in CSD-025 (REQ-7, section 5). Back to draft for re-approval.
- 0.6 (29/10/2026): The plot height scales with the height of the window instead of being a fixed 390 px: with the page scrolled to the top the chart ends at the bottom of the window, and the plot is never lower than 260 px. It is recomputed when the window is resized.
- 0.5 (29/10/2026): The plot of every yearly chart is 390 px high (was 260 px), 50% taller. No other behaviour change.
- 0.4 (29/10/2026): The yearly charts share one size and behaviour with the bank accounts chart (CSD-010). New REQ-17 (plot height 260 px, minimum slot width 64 px, zero line, generated legend) and REQ-18 (tooltip rows in the order of the bar). REQ-13 now highlights a series in every year and also on hovering or focusing a legend item (AC-13.1 amended, AC-13.6 and AC-13.7 added). The tooltip shows no entry count and the note "No entries" for an empty year (REQ-9, AC-9.1, AC-9.4). `entry_count` stays in the payload but is not displayed. All new ACs are on the manual checklist.
- 0.3 (27/10/2026): Quieter and more refined charts. REQ-13 (AC-13.1, AC-13.4) replaces the chip and outline by a full-colour segment, eased dimming of the rest and a heavier legend label. New REQ-14 motion, REQ-15 reduced motion, REQ-16 refined look (AC-14.1 to AC-16.4), CON-8. The tooltip placement of REQ-12 is unchanged. Approved by the owner. Same change for the investment chart in CSD-007 0.4.
- 0.2 (27/10/2026): Legend with the selected year and highlight on hover. New REQ-12 (swatches in the tooltip, tooltip beside the bar, AC-12.1 to AC-12.6) and REQ-13 (AC-13.1 to AC-13.5), CON-7. REQ-9 points to REQ-12. Approved by the owner. Same change for the investment chart in CSD-007 0.2.
- 0.1 (26/10/2026): initial draft.
