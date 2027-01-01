---
id: CSD-045
title: Notes on records
status: approved
owner: Thijs Bardoel
version: 0.1
last_updated: 01/01/2027
related: [CSD-000, CSD-001, CSD-002, CSD-005, CSD-009, CSD-011, CSD-015, CSD-030, CSD-039, CSD-042]
---

# CSD-045: Notes on records

## 1. Intent
Users want to keep something about a house, debt, account or job itself, such as its terms. Records per period already have a note; the things they belong to did not. It is GitHub issue 68.

## 2. Scope
### 2.1 In scope
- One optional note on a house, a debt, a bank account, an investment account and a job.

### 2.2 Non-goals
- NG-1: Notes on income entries (paychecks, holiday pay, bonuses, annual statements) and on transactions.
- NG-2: Rich text or attachments.
- NG-3: Searching notes (CSD-039 NG-8), or showing them in the lists of the landing pages.
- NG-4: Hiding notes in Discrete mode (CSD-030 hides amounts the app shows, not typed text).

## 3. Definitions
| Term | Meaning |
|---|---|
| **Item** | A house, debt, bank account, investment account or job. |
| **Note** | Plain text on an item, at most 2,000 characters, kept as typed. |

## 4. Requirements

**REQ-1: The note** *(ubiquitous)*
The app shall store one optional note per item in the project file (CSD-002 REQ-42). An edit that gives no note leaves it as it is; an empty note clears it.

```gherkin
@AC-1.1
Scenario: Saved and opened
  Given an item of each kind with a note
  When the project is saved and opened
  Then every note is the same, line breaks included

@AC-1.2
Scenario: Clearing a note
  Given an account with a note
  When the user empties the note and saves
  Then the account has no note
```

**REQ-2: Too long** *(unwanted behaviour)*
If a note is longer than 2,000 characters, then the app shall reject the item or edit with the error code `RECORD_NOTE_TOO_LONG` and keep what was stored.

```gherkin
@AC-2.1
Scenario: The limit counts characters
  Given a note of 2000 characters is accepted
  When the user saves a note of 2001 characters
  Then the error is "RECORD_NOTE_TOO_LONG"
```

**REQ-3: Reading** *(event-driven)*
When the user opens an item from its page, the app shall show the whole note with the item, as plain text. The lists of the landing pages do not show it.

```gherkin
@AC-3.1
Scenario: The note is part of the opened item
  Given a bank account with a note of two lines
  When the user opens the account
  Then both lines are shown as text

@AC-3.2
Scenario: No note
  Given an item without a note
  Then no note line is shown
```

**REQ-4: Typing** *(ubiquitous)*
The add and edit dialogs of the five items shall offer an optional multi-line field "Note", filled with the stored note on editing.

```gherkin
@AC-4.1
Scenario: Editing a note
  Given an account with a note
  When the user edits the account
  Then the field holds the note and the changed text is saved
```

## 5. Interfaces and contracts
The create and update commands of the five items take `input.note` (optional). The list commands return `note` on an item that has one.

## 6. Constraints
- CON-1: A note is displayed as plain text, never as HTML (CSD-009 CON-7).

## 7. Verification
`storage/project/notes_tests.rs` covers AC-1.1, AC-1.2 and AC-2.1; `ui/tests/notes.test.js` AC-3.1, AC-3.2 and AC-4.1. The style sheet rule that hides the note outside the item view is checked by eye.

## 8. Open questions
None.

## 9. Changelog
- 0.1 (01/01/2027): first version, from GitHub issue 68 and the grill-me interview; approved by the owner.
