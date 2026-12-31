---
id: CSD-043
title: Privacy
status: approved
owner: Thijs Bardoel
version: 0.1
last_updated: 31/12/2026
related: [CSD-000, CSD-002, CSD-008, CSD-021, CSD-023, CSD-038]
---

# CSD-043: Privacy

## 1. Intent
Varde holds a person's wealth. This capability states what the app promises about that data and guards the promise with automated checks, so that a change that breaks it fails instead of going unnoticed. It changes nothing about how the app behaves. It is GitHub issue 47.

## 2. Scope
### 2.1 In scope
- Network calls, telemetry, analytics and crash reporting.
- The files the app writes.
- What the app writes to logs.

### 2.2 Non-goals
- NG-1: A manual check, such as watching the network connections of the running app.
- NG-2: Encryption of the project file, code signing and notarization, and backups beyond the one of CSD-002 (GitHub issues 46, 48 and 45).
- NG-3: A privacy text inside the app. The README holds it.

### 2.3 Limits
These are outside the app's control; the app does nothing to change them.
- The web component of Windows (WebView2) and the diagnostics Windows lets it send.
- The Windows setup file fetching that component from Microsoft when the PC lacks it (CSD-038 CON-8).
- The download checks of the operating system.
- A project file the user keeps in a folder that a cloud service synchronises.
- The website link of the About window, which opens in the browser when the user chooses it (CSD-031).

## 3. Definitions
| Term | Meaning |
|---|---|
| **Update check** | The check for a newer version that the user starts, and the download and install that follow it (CSD-023). |
| **Guard** | An automated test or `cargo deny` rule that fails when a change breaks a requirement. |

## 4. Requirements

**REQ-1: One network call** *(ubiquitous)*
The app shall make no network call except the update check.

```gherkin
@AC-1.1
Scenario: The webview cannot reach the network
  When the guards run
  Then the security policy is "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src ipc: http://ipc.localhost"
  And the only permissions are "core:event:allow-listen" and "core:event:allow-unlisten" of the main window

@AC-1.2
Scenario: The interface code asks for nothing
  When the guards run
  Then no file of "ui/" outside its tests calls fetch, XMLHttpRequest, WebSocket, EventSource, sendBeacon, WebTransport or RTCPeerConnection
  And none holds a web address other than an XML namespace

@AC-1.3
Scenario: One update address
  When the guards run
  Then the updater has exactly one address, "https://github.com/BardoelT/varde/releases/latest/download/latest.json"
```

**REQ-2: No telemetry** *(ubiquitous)*
The app shall hold no telemetry, analytics or crash reporting that sends data off the machine.

```gherkin
@AC-2.1
Scenario: Packages that send data are banned
  Given a dependency update that brings in a package for web requests or crash reporting
  When "cargo deny check" runs
  Then it fails, except for the web request package "reqwest" used by the updater

@AC-2.2
Scenario: The bans stay
  When the guards run
  Then "deny.toml" still bans those packages
```

**REQ-3: Dependencies are added on purpose** *(ubiquitous)*
The direct dependencies of the app and its tests shall be the ones on the list the guard holds.

```gherkin
@AC-3.1
Scenario: A new dependency
  Given a dependency is added to "Cargo.toml" or "package.json" and not to the list
  When the guards run
  Then they fail and name it
```

**REQ-4: The files the app writes** *(ubiquitous)*
The app shall write only these files: the project file the user chose and its backup `<name>.bak` (CSD-002 REQ-28), a temporary file next to either while it is being saved, and `preferences.json` and `recent-projects.json` in the app's configuration folder. The interface shall keep nothing in the storage of the web component.

```gherkin
@AC-4.1
Scenario: No web storage
  When the guards run
  Then no file of "ui/" outside its tests uses localStorage, sessionStorage, indexedDB or cookies
```

**REQ-5: Nothing financial in logs** *(ubiquitous)*
The app shall write no amount and no account name to a log.

```gherkin
@AC-5.1
Scenario: A new logging line
  Given a logging line is added to the app and not to the list the guard holds
  When the guards run
  Then they fail and name the file
```

## 5. Interfaces and contracts
No command, field or file changes. The guards are `src-tauri/src/privacy_tests.rs` (AC-1.1, AC-1.3, AC-2.2, AC-3.1, AC-5.1), `ui/tests/privacy.test.js` (AC-1.2, AC-4.1, AC-5.1) and the `[bans]` list of `deny.toml` (AC-2.1). The one logging line today is the message of `lib.rs` when the application cannot be built.

## 6. Constraints
- CON-1: A guard's list changes only together with the reason for it in the same commit. Rationale: the list is the record of what was allowed on purpose.
- CON-2: No new dependency and no change to what the app does. Rationale: issue 47 asks for the promise to be specified and tested.

## 7. Verification
Tests are named `test_csd043_ac_<n>_<m>_<description>` (CSD-000 REQ-6) and run with `cargo test` and `npm test`; `cargo deny check` covers AC-2.1. All three run before a release (CSD-021). A guard reads the source: it cannot prove what the running app does, nor judge what a message holds. The storage tests of CSD-002 and CSD-008 cover the files of REQ-4; no guard can prove that nothing else is written.

## 8. Open questions
None.

## 9. Changelog
- 0.1 (31/12/2026): first version, from GitHub issue 47 and the grill-me interview of 31/12/2026; approved by the owner.
