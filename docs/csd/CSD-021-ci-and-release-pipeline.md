---
id: CSD-021
title: CI and release pipeline
status: approved
owner: Thijs Bardoel
version: 0.22
last_updated: 31/12/2026
related: [CSD-000, CSD-023, CSD-038]
---

# CSD-021: CI and release pipeline

## 1. Intent
The repository has no automated checks and no way to produce an installable app. Format, lint and test failures (Rust and frontend) are only caught if the owner runs them by hand, and a release means building a `.dmg` on one Mac. This capability adds one GitHub Actions pipeline that runs only when a version tag is pushed: it runs the checks, builds the app and leaves a draft GitHub Release for the owner to publish. Nothing runs on pull requests or merges. It is for the owner, who is the only publisher. GitHub issue 29 asked for it.

The pipeline and the toolchain it uses also go out of date: the release run of 27/11/2026 warned that `actions/checkout` and `actions/setup-node` target Node.js 20, which GitHub is retiring. Since v0.10 a weekly dependency check keeps the pinned actions, the Rust and npm dependencies and the pinned toolchains current (GitHub issue 92).

## 2. Scope
### 2.1 In scope
- A release run triggered by a stable version tag, with guards on the tag. It starts with the checks: format, lint, the Rust tests, the frontend DOM tests and the `cargo deny` licence and advisory check.
- A universal macOS `.dmg` (Apple Silicon and Intel) attached to a draft GitHub Release.
- The update files that the in-app update (CSD-023) needs: a signed universal `.app.tar.gz` with its `.sig`, and a `latest.json`, attached to the same draft release.
- The bundle settings in `tauri.conf.json` that the `.dmg` and the update files need.
- A weekly dependency check that can also be started by hand: Dependabot pull requests for the actions, the Cargo dependencies and the npm dependencies, and a toolchain check that reports when the pinned Rust or Node version is behind (REQ-14 to REQ-23).

### 2.2 Non-goals
- NG-1: Publishing a release automatically. The owner publishes the draft.
- NG-2: Code signing and notarization. Builds are unsigned, so macOS blocks the first launch. The user allows it with Open Anyway in System Settings > Privacy & Security (macOS 15 and later) or right-click > Open (older versions), as the README explains.
- NG-3: Linux builds. (Changed in v0.9: Windows is now CSD-038, which extends this pipeline with a Windows check, build, smoke test and `latest.json` entry. Where CSD-038 and this CSD differ for Windows, CSD-038 governs.)
- NG-4: (removed in v0.7) Updating from inside the app is now CSD-023. Key rotation for the update signature, release channels and `tauri-action` stay out.
- NG-5: Releases from pre-release tags such as `v0.1.0-rc1`.
- NG-6: (removed in v0.5) The strict CSP is set in `src-tauri/tauri.conf.json` (OQ-1 resolved). It is not a requirement of this pipeline.
- NG-7: Checks on pull requests or on pushes to any branch. The owner runs them locally before tagging, and the release run repeats them. Dependabot pull requests get no check run either; the owner runs the checks locally before merging them. GitHub's CodeQL code scanning is not one of these checks: it is a repository setting (GitHub issue 122) and does run on pull requests and on `main`.
- NG-8: Merging anything into `main` automatically, and raising the pinned Rust or Node version automatically. The dependency check merges only into `maintenance` (REQ-21); the owner merges `maintenance` into `main`. The toolchain check only reports.

## 3. Definitions
| Term | Meaning |
|---|---|
| **Checks** | Five steps: `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, the frontend DOM tests (`npm test`, CSD-000 REQ-6) and `cargo deny check`. |
| **Release tag** | A tag of the form `vMAJOR.MINOR.PATCH`, for example `v0.1.0`. |
| **App version** | The `version` in `src-tauri/Cargo.toml` and in `src-tauri/tauri.conf.json`. |
| **Update files** | `Varde_<version>_universal.app.tar.gz`, its signature `Varde_<version>_universal.app.tar.gz.sig` and `latest.json`. |
| **Dependency check** | The weekly run of Dependabot (`.github/dependabot.yml`) over three ecosystems: `github-actions`, `cargo` and `npm`. |
| **Maintenance flow** | The workflow `.github/workflows/maintenance-flow.yml`: it merges Dependabot pull requests into `maintenance`, keeps one pull request from `maintenance` into `main` open, and merges `main` into `maintenance` whenever `main` moves. |
| **Toolchain check** | The workflow `.github/workflows/toolchain-check.yml`, which compares the pinned Rust version (`rust-toolchain.toml`) and the pinned Node version (`release.yml`) with the latest stable Rust release and the latest Node LTS release. |
| **Updater key** | The minisign key pair that signs the update archive. The public key is in `tauri.conf.json` (CSD-023 CON-3), the private key and its password are the secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` of the release environment (REQ-24). It is separate from Apple signing. |

## 4. Requirements

### 4.0 Overview flow
```mermaid
flowchart TD
    A[Release tag pushed] --> B{Checks pass?}
    B -- No --> X[Stop: no build, no release]
    B -- Yes --> C{Tag equals app version<br/>in Cargo.toml and tauri.conf.json?}
    C -- No --> X
    C -- Yes --> D{Tagged commit in main?}
    D -- No --> X
    D -- Yes --> R{Release for tag exists?}
    R -- Yes --> X
    R -- No --> K{Updater key secrets set?}
    K -- No --> X
    K -- Yes --> E[Build universal macOS dmg<br/>and signed update archive]
    E --> J[Write latest.json]
    J --> G[Create draft GitHub Release with<br/>the dmg and the update files]
    G --> H[Owner reviews and publishes]
```

The dependency check runs apart from the release run:
```mermaid
flowchart TD
    W[Every Sunday, or started by hand] --> D[Dependabot: github-actions, cargo, npm]
    D --> P[One grouped pull request per ecosystem<br/>against maintenance]
    P --> M[Maintenance flow merges each pull request<br/>into maintenance]
    M --> Q[One pull request maintenance into main]
    R[Push to main] --> S[Maintenance flow merges main into maintenance]
    Q --> O[Owner runs the checks locally and merges]
    W --> T[Toolchain check: Rust and Node pins]
    T --> B{Pin behind the latest stable?}
    B -- Yes --> I[Open or update the one toolchain issue]
    B -- No --> Z[Close the issue if open]
```

**REQ-1: Checks only in the release run** *(event-driven)*
When a release tag is pushed, the pipeline shall run the checks as the first part of the release run. The pipeline shall not run on pull requests or on pushes to branches.

```gherkin
@AC-1.1
Scenario: A release tag runs the checks
  Given a release tag is pushed
  When the release run starts
  Then it runs fmt, clippy, the Rust tests, the DOM tests and cargo deny

@AC-1.2
Scenario: A push to main starts no run
  Given a pull request merged into "main"
  When the merge commit arrives on "main"
  Then the pipeline starts no run

@AC-1.3
Scenario: A pull request or a push to development starts no run
  Given a pull request, or a commit pushed to "development"
  When it is opened, updated or pushed
  Then the pipeline starts no run
```

**REQ-2: A failing check fails the run** *(unwanted behaviour)*
If any check fails, then the pipeline shall mark the run as failed.

```gherkin
@AC-2.1
Scenario: A clippy warning fails the run
  Given the tag "v0.1.0" on a commit with one clippy warning
  When the release run starts
  Then the clippy step fails
  And the run is marked as failed

@AC-2.2
Scenario: A disallowed licence fails the run
  Given the tag "v0.1.0" on a commit with a dependency licensed "GPL-3.0-only"
  When the release run starts
  Then the cargo deny step fails

@AC-2.3
Scenario: A failing DOM test fails the run
  Given the tag "v0.1.0" on a commit where one DOM test fails
  When the release run starts
  Then the DOM test step fails
  And the run is marked as failed
```

**REQ-3: Release tags start a release** *(event-driven)*
When a release tag is pushed, the pipeline shall start the release run.

```gherkin
@AC-3.1
Scenario: A stable tag starts a release run
  When the tag "v0.1.0" is pushed
  Then the release run starts

@AC-3.2
Scenario Outline: Other tags do not start a release run
  When the tag "<tag>" is pushed
  Then no release run starts

  Examples:
    | tag        |
    | v0.1.0-rc1 |
    | 0.1.0      |
    | release-1  |
```

**REQ-4: Checks gate the release** *(unwanted behaviour)*
If a check fails on the tagged commit, then the pipeline shall not build or publish anything.

```gherkin
@AC-4.1
Scenario: Failing tests block the release
  Given the tag "v0.1.0" on a commit where one test fails
  When the release run starts
  Then no dmg is built
  And no GitHub Release is created
```

**REQ-5: The tag must equal the app version** *(unwanted behaviour)*
If the release tag differs from the app version in `Cargo.toml` or in `tauri.conf.json`, then the pipeline shall fail without building.

```gherkin
@AC-5.1
Scenario: Tag and versions agree
  Given "Cargo.toml" and "tauri.conf.json" both say version "0.1.0"
  When the tag "v0.1.0" is pushed
  Then the version check passes

@AC-5.2
Scenario Outline: Tag and versions disagree
  Given "Cargo.toml" says "<cargo>" and "tauri.conf.json" says "<tauri>"
  When the tag "v0.1.0" is pushed
  Then the run fails with a message naming both versions
  And no dmg is built

  Examples:
    | cargo | tauri |
    | 0.1.1 | 0.1.0 |
    | 0.1.0 | 0.1.1 |
```

**REQ-6: Releases come from main** *(unwanted behaviour)*
If the tagged commit is not part of `main`, then the pipeline shall fail without building.

```gherkin
@AC-6.1
Scenario: Tag on a commit that is in main
  Given the tag "v0.1.0" points at a commit reachable from "main"
  When the release run starts
  Then the main check passes

@AC-6.2
Scenario: Tag on a development-only commit
  Given the tag "v0.1.0" points at a commit that exists only on "development"
  When the release run starts
  Then the run fails and no dmg is built
```

**REQ-7: Build a universal macOS dmg** *(event-driven)*
When the checks, the version check and the main check have passed, the pipeline shall build one `.dmg` that runs on Apple Silicon and Intel Macs.

```gherkin
@AC-7.1
Scenario: The dmg is universal
  Given a release run that passed all guards
  When the build finishes
  Then one file "Varde_0.1.0_universal.dmg" exists
  And its app binary contains both "arm64" and "x86_64"
```

**REQ-8: Draft release with the dmg and the update files** *(event-driven)*
When the dmg and the update files are built, the pipeline shall create a draft GitHub Release for the tag with the dmg and the update files attached.

```gherkin
@AC-8.1
Scenario: A draft release is created
  Given a built "Varde_0.1.0_universal.dmg" and the update files for the tag "v0.1.0"
  When the release step runs
  Then a draft GitHub Release "Varde v0.1.0" exists
  And it has the dmg, "Varde_0.1.0_universal.app.tar.gz", its ".sig" and "latest.json" attached
  And it is not published

@AC-8.2
Scenario: Publishing the draft is the rollout
  Given the draft release "Varde v0.1.0"
  When the owner publishes it
  Then the URL "https://github.com/BardoelT/varde/releases/latest/download/latest.json" serves its "latest.json"
  And while the release is a draft that URL does not serve it
```

**REQ-9: An existing release is left alone** *(unwanted behaviour)*
If a GitHub Release for the tag already exists, draft or published, then the pipeline shall fail before building and leave that release unchanged.

```gherkin
@AC-9.1
Scenario: The tag is pushed again after a release exists
  Given a GitHub Release for "v0.1.0" already exists
  When a release run for "v0.1.0" reaches the release check
  Then the run fails and no dmg is built
  And the existing release and its files are unchanged

@AC-9.2
Scenario: An old draft for the tag
  Given a draft GitHub Release "Varde v0.1.0" with an old dmg and no tag
  When the tag "v0.1.0" is pushed
  Then the run fails before the build and the draft is unchanged
```

**REQ-10: Secrets: the workflow token and the updater key only** *(ubiquitous)*
The pipeline shall use no secret other than the token GitHub provides to the workflow run and the two updater key secrets, and shall never print any of them.

```gherkin
@AC-10.1
Scenario: A run with the updater key secrets completes
  Given a repository whose only secrets are "TAURI_SIGNING_PRIVATE_KEY" and "TAURI_SIGNING_PRIVATE_KEY_PASSWORD" of the environment "release"
  When a release run starts
  Then it completes without a missing-secret error

@AC-10.2
Scenario: The logs hold no secret
  Given a finished release run
  When its log is read
  Then it contains neither the private key nor its password
```

**REQ-11: A signed update archive** *(event-driven)*
When the build runs, the pipeline shall produce one universal `Varde_<version>_universal.app.tar.gz` and its `.sig`, signed with the updater key.

```gherkin
@AC-11.1
Scenario: The archive and its signature exist
  Given a release run that passed all guards
  When the build finishes
  Then "Varde_0.1.0_universal.app.tar.gz" and "Varde_0.1.0_universal.app.tar.gz.sig" exist
  And the signature verifies with the public key in "tauri.conf.json"
```

**REQ-12: latest.json for both Macs** *(event-driven)*
When the update archive is built, the pipeline shall write a `latest.json` with the version, the publication date, and the same archive URL and signature under `darwin-aarch64` and under `darwin-x86_64`.

```gherkin
@AC-12.1
Scenario: Both platform keys point at the universal archive
  Given the archive "Varde_0.1.0_universal.app.tar.gz" for the tag "v0.1.0"
  When "latest.json" is written
  Then its "version" is "0.1.0"
  And "platforms.darwin-aarch64" and "platforms.darwin-x86_64" both have the url "https://github.com/BardoelT/varde/releases/download/v0.1.0/Varde_0.1.0_universal.app.tar.gz"
  And both have the signature held in the ".sig" file
```

**REQ-13: A missing updater key stops the run before the build** *(unwanted behaviour)*
If either updater key secret is missing or empty, then the pipeline shall fail without building and without creating a release.

```gherkin
@AC-13.1
Scenario Outline: A secret is missing
  Given the secret "<missing>" is not set
  When the release run reaches the build job
  Then the run fails with a message naming the secret
  And no dmg is built and no release is created

  Examples:
    | missing                              |
    | TAURI_SIGNING_PRIVATE_KEY            |
    | TAURI_SIGNING_PRIVATE_KEY_PASSWORD   |
```

**REQ-14: A weekly dependency check** *(event-driven)*
When a week has passed since the last check, the dependency check shall look for newer versions of the pinned GitHub Actions, the Cargo dependencies and the npm dependencies, and shall open one grouped pull request per ecosystem against `maintenance`.

```gherkin
@AC-14.1
Scenario: A newer version exists
  Given a newer version of a Cargo dependency exists
  When the Sunday check runs
  Then one pull request for the "cargo" ecosystem is open against "maintenance"
  And it groups all Cargo updates found

@AC-14.2
Scenario: Everything is current
  Given every watched dependency is at its latest version
  When the Sunday check runs
  Then no pull request is opened

@AC-14.3
Scenario: The three ecosystems are watched
  When the dependency check is configured
  Then it covers "github-actions", "cargo" and "npm"
```

**REQ-15: A manual dependency check** *(ubiquitous)*
The owner shall be able to start the dependency check by hand at any time.

```gherkin
@AC-15.1
Scenario: Starting the check by hand
  Given the owner opens Insights > Dependency graph > Dependabot on GitHub
  When the owner chooses "Check for updates" for an ecosystem
  Then the check runs at once and opens its pull requests
```

**REQ-16: Nothing reaches main without the owner** *(unwanted behaviour)*
If dependency updates are on `maintenance`, then the pipeline shall leave the pull request from `maintenance` into `main` open for the owner and shall not merge it.

```gherkin
@AC-16.1
Scenario: The pull request into main stays open
  Given the pull request from "maintenance" into "main" is open
  When no one acts on it
  Then it stays open and unmerged
```

**REQ-17: Action updates keep their pin** *(unwanted behaviour)*
If an update changes a third-party action, then the pull request shall pin it to a full 40-character commit SHA with the readable version as a trailing comment (CON-6).

```gherkin
@AC-17.1
Scenario: An action is bumped
  Given a pull request that updates "actions/checkout"
  When its diff is read
  Then the "uses:" line holds a full 40-character SHA
  And ends with a comment naming the new version
```

**REQ-18: Workflows run on a supported Node.js runtime** *(ubiquitous)*
The workflows shall use action versions that run on a Node.js runtime GitHub supports, so a run shows no Node.js deprecation warning for an action.

```gherkin
@AC-18.1
Scenario: No Node.js deprecation warning
  Given a finished release run
  When its log is read
  Then it contains no warning that an action targets "Node.js 20"
```

**REQ-19: A weekly toolchain check** *(event-driven)*
When a week has passed, or the owner starts it by hand, the toolchain check shall compare the Rust version in `rust-toolchain.toml` and the Node version in `release.yml` with the latest stable Rust release and the latest Node LTS release. If either is behind, then it shall open one issue naming the pinned and the latest version, or update that issue if it is already open. If both are current, then it shall close that issue.

```gherkin
@AC-19.1
Scenario: Rust is behind
  Given "rust-toolchain.toml" pins "1.99.1" and the latest stable Rust is "1.100.0"
  When the toolchain check runs
  Then one open issue names "1.99.1" and "1.100.0"

@AC-19.2
Scenario: The issue is already open
  Given the toolchain issue is open
  When the toolchain check runs again and finds a still newer version
  Then the same issue is updated and no second issue is opened

@AC-19.3
Scenario: Both pins are current
  Given both pinned versions equal the latest stable Rust and the latest Node LTS
  When the toolchain check runs
  Then no issue is open, and an open toolchain issue is closed

@AC-19.4
Scenario: Started by hand
  Given the owner starts "toolchain-check" from the Actions tab
  When the run finishes
  Then it has made the same comparison as the weekly run
```

**REQ-20: The toolchain check changes nothing but its issue** *(ubiquitous)*
The toolchain check shall change no file and no setting in the repository, and shall use no secret other than the token GitHub provides to the workflow run.

```gherkin
@AC-20.1
Scenario: Permissions and files
  When "toolchain-check.yml" is read
  Then it asks for "contents: read" and "issues: write" only
  And it creates no commit, branch or pull request
```

**REQ-21: Dependabot pull requests merge into maintenance** *(event-driven)*
When Dependabot opens or updates a pull request against `maintenance`, the maintenance flow shall merge it into `maintenance` and delete the pull request's Dependabot branch, unless the pull request changes a file under `.github/workflows/`, which the workflow token may not write. Such a pull request stays open for the owner. The flow shall never check out or run code from the pull request.

```gherkin
@AC-21.1
Scenario: A Cargo update pull request
  Given Dependabot opens a pull request for the "cargo" group against "maintenance"
  When the maintenance flow runs
  Then the pull request is merged into "maintenance"
  And its branch "dependabot/cargo/maintenance/..." is deleted
  And "maintenance" and "main" still exist

@AC-21.2
Scenario: An actions update pull request
  Given Dependabot opens a pull request that changes a file under ".github/workflows/"
  When the maintenance flow runs
  Then the flow leaves it open and logs a notice that the owner merges it

@AC-21.3
Scenario: Another author
  Given a pull request against "maintenance" from someone other than Dependabot
  When the maintenance flow is considered
  Then it does not merge it
```

**REQ-22: One pull request from maintenance into main** *(event-driven)*
When `maintenance` is ahead of `main` and no pull request from `maintenance` into `main` is open, the maintenance flow shall open one. If one is open, then the flow shall leave it, so later merges only add commits to it.

```gherkin
@AC-22.1
Scenario: The first update lands
  Given "maintenance" is level with "main"
  When Dependabot's first pull request is merged into "maintenance"
  Then one pull request from "maintenance" into "main" is open

@AC-22.2
Scenario: Further updates land
  Given the pull request from "maintenance" into "main" is open
  When the next Dependabot pull request is merged into "maintenance"
  Then no second pull request is opened
  And the open one shows the new commits

@AC-22.3
Scenario: Nothing to release
  Given "maintenance" is level with "main"
  When the maintenance flow runs
  Then no pull request is opened
```

**REQ-23: Maintenance follows main** *(event-driven)*
When a commit is pushed to `main`, and `main` holds commits that `maintenance` lacks, the maintenance flow shall merge `main` into `maintenance` with a plain merge (a fast-forward when `maintenance` holds nothing of its own), so every dependency update is built and tested on the latest release. The flow shall not force-push, rebase or write to `main`. If the merge cannot be made, for example because of a conflict or a change to a file under `.github/workflows/` that the workflow token may not write, then the run shall fail with a message, leave `maintenance` as it was, and the owner merges `main` into `maintenance` by hand.

```gherkin
@AC-23.1
Scenario: A release lands on main
  Given "main" holds commits that "maintenance" lacks
  When a commit is pushed to "main"
  Then "main" is merged into "maintenance"
  And "main" is unchanged

@AC-23.2
Scenario: Already level
  Given "maintenance" holds every commit of "main"
  When a commit is pushed to "main"
  Then "maintenance" is not changed

@AC-23.3
Scenario: The merge cannot be made
  Given "main" and "maintenance" conflict
  When a commit is pushed to "main"
  Then the run fails with a message that names the hand merge
  And "maintenance" is as it was
```

**REQ-24: The updater key is in the release environment** *(ubiquitous)*
The repository shall keep the two updater key secrets only in the environment `release`, which only tags matching `v*` can use and whose jobs wait until the owner approves them. Every job that reads the key shall run in that environment, and no other job shall, so that a release run asks for approval once; a re-run of a failed build asks again (GitHub issue 148; GitHub issue 122).

```gherkin
@AC-24.1
Scenario: Only a release tag reaches the key
  Given a workflow run for a branch with a job in the environment "release"
  When the run reaches that job
  Then the job is refused and reads no secret

@AC-24.2
Scenario: A release waits for the owner
  Given a release tag is pushed
  When the run reaches a job in the environment "release"
  Then the job does not start until the owner approves it

@AC-24.3
Scenario: One approval for a release
  Given a release tag is pushed and the guards pass
  When the run reaches the build jobs
  Then both wait for approval at the same moment and one approval starts both
  And the run asks for no other approval
```

**REQ-25: The example project is on the release** *(event-driven)*
When the pipeline creates the draft release, it shall attach `example.varde`, the file `examples/example.varde` of the tagged commit, so that each release offers an example that its own app opens (GitHub issue 141).

```gherkin
@AC-25.1
Scenario: The release carries the example of its tag
  Given the tag "v0.5.0"
  When the release step runs
  Then the draft release "Varde v0.5.0" has "example.varde" attached
  And it is the same as "examples/example.varde" of that tag
```

## 5. Interfaces and contracts
- `.github/workflows/release.yml`: the release workflow. It runs on tags matching `v[0-9]+.[0-9]+.[0-9]+` and holds the check jobs and the release job. There is no workflow for pull requests or pushes.
- `.github/dependabot.yml`: one weekly entry (Sunday) each for `github-actions`, `cargo` (`/`, where `Cargo.lock` lives) and `npm` (`/`). Each entry has one group for all its updates and `target-branch: maintenance`. Dependabot is a GitHub service, not a workflow, so it is not run on a runner.
- `.github/workflows/maintenance-flow.yml`: runs on `pull_request_target` against `maintenance` (it only acts for the author `dependabot[bot]`) and on `push` to `maintenance` and to `main`. On a Dependabot pull request it merges it with `gh pr merge --merge --delete-branch`; on a push to `maintenance` it opens the one `maintenance` into `main` pull request if `maintenance` is ahead and none is open; on a push to `main` it brings `main` into `maintenance`: a fast-forward of the branch ref (`PATCH /repos/{owner}/{repo}/git/refs/heads/maintenance` without force) when `maintenance` holds no commit of its own, else a merge through the merges API (`POST /repos/{owner}/{repo}/merges`), because that API adds an empty merge commit even where a fast-forward is possible. Permissions: `contents: write` and `pull-requests: write`. Opening the pull request needs the repository setting Actions > General > "Allow GitHub Actions to create and approve pull requests" turned on.
- `.github/workflows/toolchain-check.yml`: runs on a weekly `schedule` and on `workflow_dispatch`. It reads the latest stable Rust and Node LTS versions from their public release feeds, with no secret, and opens, updates or closes one issue labelled `toolchain`.
- `package.json` and `package-lock.json` at the repository root: they hold the dev-only dependencies of the DOM tests and the `npm test` script. The workflow installs them from the lock file (`npm ci`) in the check job.
- `rust-toolchain.toml` at the repository root: the exact Rust version (with rustfmt, clippy and both macOS targets) used locally and in the release run. The workflow installs the same version explicitly, because the install action cannot read the file.
- `deny.toml`: the allowed licences for `cargo deny`, checked for the two macOS targets only.
- `src-tauri/tauri.conf.json`: `bundle.active` is `true`, the targets are `dmg` and `app`, `bundle.createUpdaterArtifacts` is `true`, and `plugins.updater` holds the public key and the endpoint (CSD-023 section 5).
- The build runs `cargo tauri build --target universal-apple-darwin --bundles dmg,app -- --locked` with the two updater key secrets in its environment. A `jq` step writes `latest.json`: `{ "version", "notes": "", "pub_date", "platforms": { "darwin-aarch64": { "signature", "url" }, "darwin-x86_64": { "signature", "url" } } }`. `tauri-action` is not used.
- The jobs `build-macos` and `build-windows` name `environment: release`, so the owner approves both at once, after the guards (REQ-24). The guard reads no secret and names no environment; each build job starts with the check that both secrets are set (REQ-13). The environment, its tag rule, its reviewer and its secrets are repository settings, not files.
- GitHub serves `releases/latest/download/` only for a published release, so a draft is invisible to installed apps until the owner publishes it.

## 6. Constraints
- CON-1: The macOS checks and the `.dmg` build use `macos-latest`; the Windows jobs of CSD-038 use `windows-latest`; the jobs `deny`, `guard` and `release`, which build nothing, use `ubuntu-latest`. Rationale: the `.dmg` can only be built on macOS and the Windows setup file on Windows, and a run should wait for a macOS runner as few times as it can, because one that is never acquired fails the release.
- CON-2: Workflows request read-only repository permission, and only the release job, the toolchain check (issues only) and the maintenance flow (pull requests and `maintenance` only) get write access. Rationale: least privilege; the repository is public.
- CON-3: Workflow files and bundle settings change only with the owner's approval. Rationale: `CLAUDE.md` asks first for `.github/workflows/` and `tauri.conf.json`.
- CON-4: Dependency licences stay MIT, Apache-2.0, BSD or compatible. Rationale: `CLAUDE.md` Dependencies rule.
- CON-5: JavaScript dependencies exist only for the frontend tests, are dev-only, are installed from the lock file and never enter the app bundle; the app itself needs no Node and no build step. Rationale: `CLAUDE.md` says no npm build step, and the owner approved this tests-only exception.
- CON-6: Every third-party action in a workflow, including the toolchain check and the maintenance flow, is pinned to a full 40-character commit SHA, with the readable version as a trailing comment. Rationale: a moved tag cannot change what a release run executes; the repository is public and builds the app people install.
- CON-7: Cargo commands that resolve dependencies in the release run (`clippy`, `test`, `tauri build`, `install`) use `--locked`, so the run builds what `Cargo.lock` says. Rationale: a release must not pick up newer dependencies than the ones that were tested.
- CON-8: The Rust version in `rust-toolchain.toml` and the `toolchain` of the install action in `release.yml` and `windows-test-build.yml` are the same, and change in one commit. Rationale: the checks and the release build use the compiler the owner tested with.

## 7. Verification
Workflow behaviour cannot be proven with `cargo test`, so ACs are checked in GitHub Actions. The Rust code is unchanged, so no `test_csd021_` tests exist.

| ACs | How |
|---|---|
| AC-1.1, AC-2.1, AC-2.2, AC-2.3 | Push a throwaway tag on a scratch branch or fork, then one on a commit with a deliberate clippy warning and one with a deliberately failing DOM test, and read the run. |
| AC-1.2, AC-1.3 | Merge a pull request, open one, and push to `development`. Confirm in the Actions tab that no run starts. |
| AC-3.1, AC-3.2, AC-5.1, AC-5.2, AC-6.1, AC-6.2 | Push throwaway tags on a scratch branch or fork and read the run. |
| AC-9.2 | Leave a draft release for the tag, push the tag and read the run: it stops before the build. |
| AC-4.1, AC-7.1, AC-8.1, AC-9.1 | Push the first real tag. Open the draft release, check the file names (dmg, archive, `.sig`, `latest.json`), run `lipo -archs` on the app binary, push the tag again. |
| AC-8.2, AC-11.1, AC-12.1 | On the first real tag: read `latest.json` in the draft, verify the `.sig` with the public key (`minisign -V`), and after publishing fetch the endpoint URL. The CSD-023 checklist covers the install itself. |
| AC-10.1, AC-10.2 | Confirm the repository has only the two updater key secrets, the run completes, and read the log for the key and the password. |
| AC-24.1, AC-24.2 | Read the environment's settings. On the first tag: check that the run waits for approval. |
| AC-24.3 | On the next release run: one approval starts both builds and nothing else asks. |
| AC-25.1 | On the next tag: download `example.varde` from the draft release, compare it with `git show <tag>:examples/example.varde` and open it in the app of that release. |
| AC-13.1 | Push a throwaway tag on a scratch fork without one of the secrets and read the run. |

| AC-14.1, AC-14.2, AC-14.3, AC-15.1, AC-17.1 | Merge the config, start "Check for updates" for each ecosystem on GitHub and read the pull requests, their target branch and the `uses:` lines. Wait one Sunday for the scheduled run. |
| AC-16.1, AC-21.1, AC-21.2, AC-21.3, AC-22.1, AC-22.2, AC-22.3 | After the first Dependabot run: read the maintenance flow runs, the merged pull requests on `maintenance` and the one pull request into `main`; merge a second update and check no second pull request opens; leave a workflow-file update open and check the notice. |
| AC-23.1, AC-23.2, AC-23.3 | After the next push to `main`: read the maintenance flow run and check that `maintenance` holds every commit of `main`; push again with nothing new and check no change; the conflict case is read from the workflow file, not run. |
| AC-18.1 | Run the release workflow after the action bumps and search its log for "Node.js 20". |
| AC-19.1, AC-19.2, AC-19.3, AC-19.4 | Start the toolchain check by hand with a deliberately old pin on a scratch branch, with the issue open, and with current pins. Read the issue each time. |
| AC-20.1 | Read the workflow file. |

## 8. Open questions
- OQ-1: (resolved 03/11/2026) A strict CSP is set in `src-tauri/tauri.conf.json` (default-src 'self', no remote scripts, no `unsafe-eval`).
- OQ-2: Which follow-up CSD covers signing and notarization (NG-2)? Owner: Thijs.
- OQ-3: Who bumps the app version, and in which commit, so the tag matches (REQ-5)? Owner: Thijs.
- OQ-4: (resolved 02/12/2026) The toolchain check compares the Node pin with the latest LTS release, not the latest Current, so an odd-numbered release never triggers an issue.

## 9. Changelog
- 0.22 (31/12/2026): A release run asks for approval once: the guard leaves the `release` environment and each build job checks the updater key secrets itself (REQ-24, new AC-24.3, sections 5 and 7). GitHub issue 148 and the grill-me interview of 31/12/2026; approved by the owner.
- 0.21 (30/12/2026): CON-8 also covers the Rust version of `windows-test-build.yml`, so that it cannot fall behind. GitHub issue 146. Requested and approved by the owner.
- 0.20 (30/12/2026): The draft release also carries the example project of the tagged commit (new REQ-25, AC-25.1), because an older app cannot open the newer example on `main`. GitHub issue 141. Requested and approved by the owner.
- 0.19 (24/12/2026): The jobs `deny`, `guard` and `release` move from `macos-latest` to `ubuntu-latest` (CON-1), after release runs failed because no macOS runner was acquired. Requested by the owner.
- 0.18 (23/12/2026): The updater key moves from the repository's secrets to the `release` environment, limited to `v*` tags and approved by the owner (new REQ-24, AC-24.1, AC-24.2; definition, AC-10.1, sections 5 and 7). GitHub issue 122. Requested by the owner.
- 0.17 (23/12/2026): NG-7 says that CodeQL code scanning, turned on as a repository setting (GitHub issue 122), is not one of the checks it excludes. Approved by the owner.
- 0.16 (15/12/2026): The weekly dependency check runs on Sunday instead of Monday (dependabot.yml, flow, AC-14.1 to AC-14.3 wording, section 5, section 7). The toolchain check keeps its Monday 06:00 UTC schedule. Requested by the owner, who approved the change.
- 0.15 (15/12/2026): REQ-23 and section 5 now say how `maintenance` follows `main`: a fast-forward when it holds nothing of its own, because the merges API made an empty merge commit in the first run, which left `maintenance` one commit ahead of `main` with the same content. Requested by the owner, who approved the change.
- 0.14 (15/12/2026): `maintenance` follows `main`: the maintenance flow merges `main` into `maintenance` on every push to `main` (new REQ-23, AC-23.1 to AC-23.3, definition, flow, section 5, section 7). A `maintenance` branch that lagged behind a release built dependency updates, and a project file saved by the newer release could not be opened with it. The flow runs with the token it already has, so a merge that conflicts or changes a workflow file fails visibly and stays for the owner. Requested by the owner, who approved the change.
- 0.13 (02/12/2026): The maintenance flow deletes a Dependabot pull request's branch when it merges it (REQ-21, AC-21.1, section 5). The repository setting "Automatically delete head branches" stays off, because it would also delete `development` and `maintenance`. Pull requests the owner merges by hand are not cleaned up. Requested by the owner, who approved the change.
- 0.12 (02/12/2026): Dependabot pull requests are merged into `maintenance` by a workflow, and one pull request from `maintenance` into `main` is kept open for the owner (new REQ-21, REQ-22; REQ-16 narrowed to `main`; NG-8 narrowed; definition, flow, section 5, CON-2, CON-6, section 7). Dependabot itself can only open pull requests, so the merge step is a workflow. Pull requests that change workflow files stay for the owner, because the workflow token may not write them. Requested by the owner, who approved the change.
- 0.11 (02/12/2026): The dependency pull requests target a `maintenance` branch instead of `development` (REQ-14, AC-14.1, flow, section 5), so update batches stay apart from feature work. The owner merges them into `maintenance` and `maintenance` reaches `main` through a pull request, like `development`. Requested by the owner, who approved the change.
- 0.10 (02/12/2026): Dependencies and toolchains are kept current (GitHub issue 92): a weekly Dependabot check for the actions, Cargo and npm with grouped pull requests against `development` (new REQ-14 to REQ-17, REQ-18 for the Node.js 20 warning), a manual start (REQ-15) and a toolchain check for the Rust and Node pins that keeps one issue (REQ-19, REQ-20). New NG-8, definitions, flow, section 5, CON-2 and CON-6 widened, section 7, OQ-4. Back to `draft` until re-approved.
- 0.9 (26/11/2026): Windows joins the pipeline (CSD-038, GitHub issue 86): NG-3 now excludes only Linux, CON-1 allows `windows-latest`, `related` adds CSD-038. The Windows checks, build, smoke test and `latest.json` entry are specified in CSD-038 and extend REQ-1, REQ-4, REQ-7 to REQ-9 and REQ-12. Back to `draft` until re-approved.
- 0.8 (18/11/2026): REQ-9 now stops the run before the build when a release for the tag exists, draft or published (new AC-9.2), because an old draft would otherwise sit next to the new one. Flow diagram follows. Back to `draft` until re-approved.
- 0.7 (18/11/2026): The release also produces the update files for the in-app update (CSD-023, GitHub issue 39): a signed universal `.app.tar.gz` with its `.sig`, and a `latest.json` listing it under both `darwin-aarch64` and `darwin-x86_64`, all on the draft release (REQ-8 widened, new AC-8.2, new REQ-11 to REQ-13, definitions, flow, sections 2.1 and 5). REQ-10 now allows the two updater key secrets and no others (AC-10.1 reworded, new AC-10.2); the release is no longer free of secrets. NG-4 removed. Apple signing stays out (NG-2). Back to `draft` until re-approved.
- 0.6 (04/11/2026): Release hardening, approved by the owner: actions pinned to commit SHAs (CON-6), `--locked` on the cargo commands (CON-7), a pinned toolchain in `rust-toolchain.toml` that the workflow matches (CON-8, section 5). Requirements and ACs are unchanged. Stays `draft` until re-approved.
- 0.5 (03/11/2026): NG-6 removed and OQ-1 resolved: `tauri.conf.json` now holds a strict CSP. The verification table is unchanged: the ACs are checked in GitHub Actions and no `test_csd021_` tests exist by design. Back to `draft` until re-approved.
- 0.4 (03/11/2026): The frontend DOM tests are a fifth check (definition Checks, section 1, section 2.1, AC-1.1, new AC-2.3, section 5 with `package.json` and the lock file, new CON-5 for the tests-only JavaScript dependencies, section 7). Back to `draft` until re-approved.
- 0.3 (02/11/2026): The pipeline runs only on a release tag, nothing on pull requests or merges: REQ-1 and its ACs rewritten, new NG-7, ACs 2.1, 2.2 reworded, no separate `ci.yml`, sections 1, 2.1, 5 and 7, OQ-4 removed. NG-2 now names the current macOS way to open an unsigned app.
- 0.2 (02/11/2026): Checks no longer run on pushes to `development`, only on pull requests and pushes to `main` (REQ-1, AC-1.2, new AC-1.3, sections 2.1, 5, 7).
- 0.1 (02/11/2026): initial draft.
