---
id: CSD-023
title: In-app updates
status: approved
owner: Thijs Bardoel
version: 0.5
last_updated: 06/12/2026
related: [CSD-000, CSD-002, CSD-008, CSD-021, CSD-022, CSD-024, CSD-038]
---

# CSD-023: In-app updates

## 1. Intent
A new version of Varde reaches people only if they notice it and download the `.dmg` again by hand. This capability lets the user check for a newer version from the Settings page and install it from there: the app downloads the update, verifies it, replaces itself and restarts. It is for the owner and the few people who use the app. The check is manual only, because the app is local-first and makes no network call the user did not ask for. It is GitHub issue 39, refined in a grill-me interview of 18/11/2026.

## 2. Scope
### 2.1 In scope
- An Updates section on the Settings page: the current version, a "Check for updates" button, and the result of the check.
- Installing a newer version from that section: download, signature check, replace, restart, with progress.
- The confirmation before installing when the project has unsaved changes.
- On macOS, the restart after an install keeps the app's Dock item: no second Varde icon, and a pinned icon stays in use (REQ-15, GitHub issue 105).
- The Rust commands, the one endpoint and the update signature check.
- English and Dutch texts (CSD-022).
- The README sentence about network access, which says the one call this feature makes.

The release side (the signed update files and `latest.json`) is in CSD-021. The update works the same on Windows (CSD-038 REQ-5): `latest.json` also lists `windows-x86_64`, and every requirement here holds there.

### 2.2 Non-goals
- NG-1: Automatic checks: at startup, in the background or on a timer.
- NG-2: A menu item for updates. The native menu stays as it is (CSD-024 REQ-5).
- NG-3: Release notes in the app.
- NG-4: Cancelling a download in progress.
- NG-5: Rotating the update signing key.
- NG-6: Downgrades, release channels and pre-releases.
- NG-7: Apple code signing and notarization (CSD-021 NG-2).
- NG-8: Any other network call, and any data sent to the endpoint beyond the request itself.
- NG-9: Detecting, removing or warning about a second copy of `Varde.app` on disk (for example one left in Downloads). If a second copy is what causes a second Dock icon, the user removes it by hand.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Current version** | The version of the running app (CSD-031 REQ-2 gives the single source). |
| **Newer version** | A version in `latest.json` that is higher than the current version by semantic versioning order. |
| **Endpoint** | `https://github.com/BardoelT/varde/releases/latest/download/latest.json`. |
| **Update run** | One check, or one install, from its start until it ends in a result or an error. |
| **Update code** | One of the four safe error codes of REQ-8. |

## 4. Requirements

### 4.0 Overview flow
```mermaid
sequenceDiagram
    actor U as User
    participant UI as Settings page (ui/)
    participant CMD as commands/
    participant UPD as updater plugin
    participant GH as GitHub endpoint
    U->>UI: Check for updates
    UI->>CMD: check_for_update()
    CMD->>UPD: check
    UPD->>GH: GET latest.json
    GH-->>UPD: version, signature, url
    UPD-->>CMD: newer or not
    CMD-->>UI: up_to_date or available(version)
    U->>UI: Install
    UI->>CMD: install_update()
    CMD->>UPD: check again, then download
    UPD->>GH: GET app archive
    CMD-->>UI: event update-progress
    UPD->>UPD: verify signature
    UPD->>UPD: replace the app
    CMD->>CMD: restart
```

**REQ-1: Updates section** *(ubiquitous)*
The Settings page shall show an Updates section with the current version and a "Check for updates" button.

```gherkin
@AC-1.1
Scenario: The section shows the version and the button
  Given the app version is "0.1.0"
  When the user opens Settings
  Then the Updates section shows "0.1.0" and a "Check for updates" button
  And no result or message is shown yet

@AC-1.2
Scenario: Dutch
  Given the language setting is Dutch
  When the user opens Settings
  Then the Updates section shows its texts in Dutch
```

**REQ-2: Checks are manual only** *(ubiquitous)*
The app shall contact the endpoint only while a check or an install that the user started is running.

```gherkin
@AC-2.1
Scenario: Starting the app makes no call
  Given the app starts
  When the main window is shown
  Then the app has made no request to the endpoint

@AC-2.2
Scenario: Opening Settings makes no call
  When the user opens the Settings page
  Then the app has made no request to the endpoint

@AC-2.3
Scenario: The native menu has no update item
  When the user looks through the native menu bar
  Then no item checks for or installs updates
```

**REQ-3: Check result** *(event-driven)*
When the user chooses "Check for updates", the app shall fetch the endpoint and show exactly one of three results: up to date, a newer version available, or an error.

```gherkin
@AC-3.1
Scenario: Already the latest
  Given the app version is "0.1.0" and the endpoint says "0.1.0"
  When the user chooses "Check for updates"
  Then the section shows "Up to date (0.1.0)"
  And no Install button is shown

@AC-3.2
Scenario: A newer version exists
  Given the app version is "0.1.0" and the endpoint says "0.2.0"
  When the user chooses "Check for updates"
  Then the section shows "Version 0.2.0 is available" and an "Install" button

@AC-3.3
Scenario: The endpoint cannot be reached
  Given the Mac is offline
  When the user chooses "Check for updates"
  Then the section shows a generic message and the code "UPDATE_CHECK_FAILED"
  And the "Check for updates" button is enabled again

@AC-3.4
Scenario: The endpoint answers with something that is not a valid update file
  Given the endpoint answers with text that is not valid JSON
  When the user chooses "Check for updates"
  Then the section shows a generic message and the code "UPDATE_CHECK_FAILED"

@AC-3.5
Scenario: A rejection that carries no code
  Given the command fails with a plain text or with nothing
  When the user chooses "Check for updates"
  Then the section shows the generic message "Something went wrong. Please try again." without a code
  And the "Check for updates" button is enabled again
```

**REQ-4: Always fresh, only newer** *(ubiquitous)*
Every check shall fetch the endpoint again, and the app shall treat only a higher version than the current one as an update.

```gherkin
@AC-4.1
Scenario: A second check fetches again
  Given a check found "0.2.0"
  And the endpoint now says "0.3.0"
  When the user chooses "Check for updates" again
  Then the section shows "Version 0.3.0 is available"

@AC-4.2
Scenario Outline: A version that is not higher is not an update
  Given the app version is "0.2.0" and the endpoint says "<endpoint>"
  When the user chooses "Check for updates"
  Then the section shows "Up to date (0.2.0)"

  Examples:
    | endpoint |
    | 0.2.0    |
    | 0.1.9    |
```

**REQ-5: Install** *(event-driven)*
When the user chooses "Install" for an available version, the app shall check the endpoint again, download the update, verify its signature, replace the installed app and restart it.

```gherkin
@AC-5.1
Scenario: A successful install
  Given the app version is "0.1.0" and "0.2.0" is available
  When the user chooses "Install"
  Then the update is downloaded and its signature is verified
  And the app is replaced and restarts
  And the Updates section then shows "0.2.0"

@AC-5.2
Scenario: The version changed between check and install
  Given a check found "0.2.0"
  And the endpoint now says "0.3.0"
  When the user chooses "Install"
  Then "0.3.0" is installed, the version the endpoint says at that moment

@AC-5.3
Scenario: The newer version disappeared between check and install
  Given a check found "0.2.0"
  And the endpoint now says "0.1.0"
  When the user chooses "Install"
  Then nothing is downloaded
  And the section shows "Up to date (0.1.0)"
```

**REQ-6: Progress** *(state-driven)*
While an update is downloading, the Updates section shall show the progress as a percentage bar, or as a bar without a percentage when the download size is unknown.

```gherkin
@AC-6.1
Scenario: Known size
  Given an update of 40 MB is downloading
  When 20 MB has arrived
  Then the section shows a bar at 50%

@AC-6.2
Scenario: Unknown size
  Given the server sends no content length
  When the update is downloading
  Then the section shows a bar without a percentage
```

**REQ-7: Confirm before installing with unsaved changes** *(event-driven)*
When the user chooses "Install" while the unsaved-changes indicator is shown, the app shall ask for confirmation before it downloads anything, and shall do nothing further if the user cancels.

```gherkin
@AC-7.1
Scenario: Unsaved changes ask first
  Given unsaved changes
  When the user chooses "Install"
  Then a confirmation is asked
  And choosing "cancel" downloads nothing and leaves the section as it was
  And the project and its unsaved changes are unchanged

@AC-7.2
Scenario: Confirming goes on
  Given unsaved changes
  When the user chooses "Install" and confirms
  Then the install runs as in REQ-5

@AC-7.3
Scenario: No unsaved changes, no question
  Given no unsaved changes
  When the user chooses "Install"
  Then no confirmation is asked

@AC-7.4
Scenario: Autosave on with a saved project
  Given autosave is on and the project file "example-a.varde" is open
  When the user adds a job and chooses "Install"
  Then no confirmation is asked
  And "example-a.varde" holds the job
```

**REQ-8: A failure changes nothing and can be retried** *(unwanted behaviour)*
If a check or an install fails, then the app shall leave the installed app and the project file as they were, show a generic message with one update code, and allow the user to try again.

The update codes are `UPDATE_CHECK_FAILED` (the endpoint cannot be reached or its answer is not valid), `UPDATE_DOWNLOAD_FAILED` (the download fails or stops), `UPDATE_SIGNATURE_INVALID` (the signature does not match) and `UPDATE_INSTALL_FAILED` (the replace or the restart fails). The message holds no URL, path or raw error text.

```gherkin
@AC-8.1
Scenario Outline: Each stage has its code
  Given a run that fails at the stage "<stage>"
  Then the section shows a generic message in the current language and the code "<code>"
  And the message contains no URL and no file path
  And the installed app and the project file are unchanged

  Examples:
    | stage     | code                     |
    | check     | UPDATE_CHECK_FAILED      |
    | download  | UPDATE_DOWNLOAD_FAILED   |
    | signature | UPDATE_SIGNATURE_INVALID |
    | install   | UPDATE_INSTALL_FAILED    |

@AC-8.2
Scenario: A bad signature installs nothing
  Given the downloaded archive has a signature that does not match the public key in the app
  When the user chooses "Install"
  Then nothing is replaced
  And the section shows the code "UPDATE_SIGNATURE_INVALID"

@AC-8.3
Scenario: Try again after a failure
  Given an install failed with "UPDATE_DOWNLOAD_FAILED"
  When the user chooses "Install" again
  Then a new install run starts

@AC-8.4
Scenario: The connection drops mid-download
  Given an update is downloading
  When the connection drops
  Then the section shows "UPDATE_DOWNLOAD_FAILED"
  And the installed app and the project file are unchanged
```

**REQ-9: One run at a time** *(state-driven)*
While an update run is active, the app shall disable the "Check for updates" and "Install" buttons and shall offer no way to cancel the run.

```gherkin
@AC-9.1
Scenario: Buttons are disabled during a check
  When a check is running
  Then "Check for updates" and "Install" are disabled

@AC-9.2
Scenario: Buttons are disabled during an install
  When an install is running
  Then "Check for updates" and "Install" are disabled
  And the section has no cancel button

@AC-9.3
Scenario: Buttons come back after the run
  Given a run ended with an error
  Then "Check for updates" is enabled again
```

**REQ-10: A result is not remembered** *(ubiquitous)*
The app shall keep the result of a check in memory only and show it no longer than until the user leaves the Settings page or the app quits.

```gherkin
@AC-10.1
Scenario: Leaving Settings clears the result
  Given a check found "0.2.0"
  When the user opens another page and returns to Settings
  Then the section shows no result and no Install button

@AC-10.2
Scenario: A restart forgets it
  Given a check found "0.2.0"
  When the app quits and starts again
  Then the section shows no result
  And no file or preference holds the result
```

**REQ-11: One endpoint, nothing sent** *(ubiquitous)*
The app shall make network requests only to the endpoint and to the download URL that the endpoint names, and shall send no data about the user, the project or the Mac beyond what the HTTP request itself carries.

```gherkin
@AC-11.1
Scenario: The endpoint is fixed
  Given the configured endpoint list
  Then it holds exactly "https://github.com/BardoelT/varde/releases/latest/download/latest.json"

@AC-11.2
Scenario: The request carries no project data
  When a check runs
  Then the request holds no project data, file name or identifier of the user
```

**REQ-12: Only signed updates install** *(unwanted behaviour)*
If an update is not signed with the key that belongs to the public key built into the app, then the app shall not install it.

```gherkin
@AC-12.1
Scenario: Signed with another key
  Given an archive signed with a key other than the app's
  When the user chooses "Install"
  Then nothing is replaced
  And the section shows "UPDATE_SIGNATURE_INVALID"

@AC-12.2
Scenario: No signature
  Given the endpoint names an archive without a signature
  When a check runs
  Then the section shows "UPDATE_CHECK_FAILED"
```

**REQ-13: Update texts in both languages** *(ubiquitous)*
The app shall show every text of the Updates section, including the four messages, the confirmation and the progress, in English and in Dutch (CSD-022).

```gherkin
@AC-13.1
Scenario: Every text has a Dutch translation
  Given the Dutch dictionary
  Then it holds a translation for every English text of the Updates section
```

**REQ-14: A restart never discards unasked changes** *(unwanted behaviour)*
If the project has unsaved changes when the update is installed and the user was not asked about them (REQ-7), then the app shall not restart. It shall keep running, leave the changes alone and show that the version is installed and that Varde must be restarted to use it.

```gherkin
@AC-14.1
Scenario: Changes made during the download stop the restart
  Given autosave is off and nothing is unsaved when the user chooses "Install"
  And the user adds a job while the update downloads
  When the update is installed
  Then the app does not restart and the job is still shown
  And the section shows "Version 0.2.0 is installed. Restart Varde to use it."

@AC-14.2
Scenario: Changes the user agreed to lose do not stop the restart
  Given unsaved changes and the user confirmed the question of REQ-7
  When the update is installed
  Then the app restarts

@AC-14.3
Scenario: Nothing unsaved at the end
  Given nothing is unsaved when the update is installed
  Then the app restarts
```

**REQ-15: The restart keeps the Dock item on macOS** *(event-driven)*
When the app restarts after an install on macOS, the restarted app shall be the same Dock item as the app that was running: no second Varde icon appears, a Varde icon pinned in the Dock stays in use, and clicking that pinned icon opens the installed app and no further icon. After the restart exactly one Varde process is running. Where the app does not run from an application bundle (`cargo tauri dev`, the test harness) and on Windows, the restart is as REQ-5 says.

```gherkin
@AC-15.1
Scenario: The pinned icon is reused
  Given Varde is installed in "/Applications" and pinned in the Dock
  And the app is updated from "0.1.1" to "0.1.2" with "Install"
  When the app has restarted
  Then the Dock shows one Varde icon, the pinned one, as running
  And no second, unpinned Varde icon appears

@AC-15.2
Scenario: Clicking the pinned icon opens no second icon
  Given the app has restarted after an update and the pinned icon shows it running
  When the user clicks the pinned Varde icon
  Then the running app comes to the front
  And no new Varde icon appears

@AC-15.3
Scenario: One process after the restart
  When the app has restarted after an install on macOS
  Then exactly one Varde process is running

@AC-15.4
Scenario: Outside a bundle the restart is as before
  Given the app does not run from an application bundle, or runs on Windows
  When the update is installed and the app restarts
  Then it restarts as REQ-5 says
```

## 5. Interfaces and contracts
Commands (Rust, `src-tauri/src/commands/updates.rs`):

- `app_version()` returns the current version as text, so the section can show it before any check (REQ-1). It makes no network call.
- `check_for_update()` returns `{ status: "up_to_date", current }` or `{ status: "available", current, version }`. An error returns `{ code }` with one update code.
- `install_update(unsaved_confirmed)` checks again, downloads, verifies, installs and restarts. `unsaved_confirmed` is true when the frontend asked the question of REQ-7 and the user agreed. It returns only on an error (`{ code }`), when the endpoint says there is nothing newer (`{ status: "up_to_date", current }`), or when the update is installed but REQ-14 holds the restart back (`{ status: "installed", version }`).

Restart on macOS (REQ-15, indicative): when the running binary lies inside an `.app` bundle, `install_update` does not call `app.restart()`. It starts a small detached helper that waits until the running process has exited and then runs `open` on that bundle, which goes through macOS (LaunchServices), and the app exits. Which path to open is a pure function of the path of the running binary (the `.app` folder that contains it), so it is unit-tested; everywhere else the restart stays `app.restart()`. The helper uses `std::process` only: no new crate, plugin or permission.

Event `update-progress` with `{ downloaded, total }` (bytes; `total` is `null` when unknown), sent by Rust while downloading. The frontend only listens (`core:event:allow-listen` is already granted) and computes no figures except the display percentage of a number it was given.

The frontend asks Rust whether the project has unsaved changes with `project_status()` (CSD-002 section 5) and asks the confirmation itself, as it does for close (CSD-002 REQ-4); `install_update()` does not ask.

Dependency: the `tauri-plugin-updater` crate, used from Rust only. No updater permission is added to `src-tauri/capabilities/`, so the webview cannot call the plugin. `tauri.conf.json` holds the plugin's `pubkey` and the endpoint under `plugins.updater`. The files at the endpoint are described in CSD-021 section 5.

Rust requests are not subject to the webview CSP, so the CSP stays as it is.

## 6. Constraints
- CON-1: Rust drives the update; the webview gets no updater permission. Rationale: least privilege per `CLAUDE.md`, and the page cannot start a download by itself.
- CON-2: The only endpoint is the one in section 3, over HTTPS. Rationale: `CLAUDE.md` allows no network calls beyond what is documented; the endpoint is a static URL, so nothing about the user is sent.
- CON-3: The update signing key is separate from any Apple signing. The public key lives in `tauri.conf.json`; the private key and its password only in GitHub Actions secrets (CSD-021). Rationale: builds stay unsigned for Apple (CSD-021 NG-2), while the app still refuses an update that this repository did not produce.
- CON-4: The one new crate (`tauri-plugin-updater`) and the changes to `tauri.conf.json` and `release.yml` are approved by the owner for this issue. Anything beyond them needs a new approval. Rationale: `CLAUDE.md` Ask first.
- CON-6: The macOS restart of REQ-15 adds no crate, no Tauri plugin and no capability permission, starts nothing but the system `open` on the bundle of the running app, and makes no network call. Rationale: `CLAUDE.md` Ask first and least privilege.
- CON-5: No amount, file name or project data appears in a message, a log line or an update code. Rationale: `CLAUDE.md` Privacy.

## 7. Verification
Tests are named `test_csd023_ac_<n>_<m>_<description>` (CSD-000 REQ-6).

| ACs | How |
|---|---|
| AC-14.1 to AC-14.3 | `cargo test test_csd023_ac_14_` (the restart rule is a pure function), and the DOM tests for the answer. The restart itself is on the manual checklist. |
| AC-3.1 to AC-3.5, AC-4.1, AC-4.2, AC-5.2, AC-5.3, AC-8.1, AC-8.2, AC-12.2 | `cargo test test_csd023_`: the decision (newer or not, error to code) is a pure function; the plugin is behind a small trait so tests feed canned answers. No test calls the network. |
| AC-1.1, AC-1.2, AC-3.x display, AC-6.1, AC-6.2, AC-7.1 to AC-7.4, AC-9.1 to AC-9.3, AC-10.1, AC-13.1 | `npm test`, DOM tests in `ui/tests/` with a fake Tauri bridge. |
| AC-2.1 to AC-2.3, AC-10.2, AC-11.1 | `cargo test test_csd023_` on the configuration and on the startup path (no call without a command), plus a read of `tauri.conf.json` and the capabilities. |
| AC-15.4, and the choice of the path to open in AC-15.1 | `cargo test test_csd023_ac_15_`: the path of the bundle from the path of the running binary is a pure function (a binary inside an `.app` gives the bundle, a binary outside gives none). |
| AC-5.1, AC-8.3, AC-8.4, AC-11.2, AC-12.1, AC-15.1 to AC-15.3 | The manual end-to-end checklist below. |

**Manual end-to-end checklist (a hard gate).** It must pass once on Apple Silicon before the first release tag is pushed. It uses a scratch GitHub repository and a throwaway key pair; the `tauri.conf.json` pubkey and endpoint are changed locally for the test builds and never committed.

1. Build version 0.1.0 and install it from its `.dmg` into `/Applications`.
2. Publish a release 0.1.1 in the scratch repository with the files CSD-021 describes.
3. Open the app, then Settings, and check: the section shows "Version 0.1.1 is available".
4. Open a project, make an unsaved change, choose Install: the confirmation appears. Cancel: nothing changes.
5. Choose Install and confirm: the progress shows, the app restarts and the section shows "0.1.1".
6. Check that macOS shows no Gatekeeper prompt for the replaced app (OQ-1).
7. Repeat once with a wrong signature (AC-12.1) and once with the Mac offline (AC-8.4).

8. (REQ-15) Before step 5, pin the installed app in the Dock (right-click, Options, Keep in Dock). After the restart of step 5, check that the Dock shows one Varde icon, the pinned one, as running; that no second icon appeared; that clicking the pinned icon opens no new icon; and in Activity Monitor that one Varde process is running.

After the first real update (from the first release to the second), repeat steps 3 to 6 and 8 once with the real key and endpoint.

Done means fmt, clippy (`-D warnings`), `cargo test --all-features` and `npm test` pass, and the checklist has passed.

## 8. Open questions
- OQ-1: Does the updater replace an unsigned `.app` without a Gatekeeper prompt? Only checklist step 6 can show it. Owner: Thijs. Blocks: the first release tag.
- OQ-2: The checklist runs on Apple Silicon. The Intel Mac gap stays an accepted risk, since one universal build serves both. Is an Intel Mac available for one run? Owner: Thijs. Blocks: nothing.

## 9. Changelog
- 0.5 (06/12/2026): On macOS the restart after an install keeps the Dock item: new REQ-15 (AC-15.1 to AC-15.4), NG-9 (second copies are not handled), CON-6, the restart note in section 5 and checklist step 8 (GitHub issue 105: a new, unpinned Varde icon appeared after an update and clicking the pinned icon made another). Owner decisions from the grill-me interview of 06/12/2026: the requirement states the outcome, the mechanism is a relaunch through `open` after the old process has exited, outside a bundle and on Windows `app.restart()` stays, and the Dock behaviour is proven by the manual checklist. The cause is not yet confirmed on the owner's Mac. Back to `draft` until re-approved.
- 0.4 (26/11/2026): the update also works on Windows (CSD-038, GitHub issue 86): section 2.1 says so, `related` adds CSD-038. No change to the requirements. Back to `draft` until re-approved.
- 0.3 (18/11/2026): new REQ-14 (a restart never discards changes the user was not asked about) after the pre-release audit: `install_update` takes `unsaved_confirmed` and may answer `installed`; new AC-3.5 (a rejection without a code). Back to `draft` until re-approved.
- 0.2 (18/11/2026): section 5 lists the third command `app_version()` that the implementation needs for REQ-1. Interface clarification only, no behaviour change.
- 0.1 (18/11/2026): initial draft from the grill-me interview of 18/11/2026 on GitHub issue 39. Owner decisions: manual check only, Rust-driven with no webview permission, one universal artifact, the unsaved-changes confirmation follows the close rule (autosave aware), four safe codes, a percentage progress bar, results kept in memory only, and the end-to-end checklist is a hard gate before the first release.
