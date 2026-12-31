//! The guards of CSD-043: they read the configuration and the source of the
//! app and fail when a change breaks the privacy promise. A change to a list
//! here comes with the reason for it in the same commit.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(manifest_dir().join(path)).unwrap()
}

fn config() -> Value {
    serde_json::from_str(&read("tauri.conf.json")).unwrap()
}

#[test]
fn test_csd043_ac_1_1_the_webview_cannot_reach_the_network() {
    assert_eq!(
        config()["app"]["security"],
        json!({ "csp": "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src ipc: http://ipc.localhost" })
    );
    let files: Vec<_> = fs::read_dir(manifest_dir().join("capabilities"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(files, ["default.json"]);
    let capability: Value = serde_json::from_str(&read("capabilities/default.json")).unwrap();
    assert_eq!(capability["windows"], json!(["main"]));
    assert_eq!(
        capability["permissions"],
        json!(["core:event:allow-listen", "core:event:allow-unlisten"])
    );
    assert_eq!(capability.get("remote"), None);
}

#[test]
fn test_csd043_ac_1_3_the_updater_has_one_address() {
    assert_eq!(
        config()["plugins"]["updater"]["endpoints"],
        json!(["https://github.com/BardoelT/varde/releases/latest/download/latest.json"])
    );
}

#[test]
fn test_csd043_ac_2_2_the_bans_stay() {
    let deny = read("../deny.toml");
    for name in [
        "attohttpc",
        "awc",
        "bugsnag",
        "curl",
        "isahc",
        "minreq",
        "opentelemetry",
        "posthog-rs",
        "rollbar",
        "sentry",
        "sentry-core",
        "surf",
        "tauri-plugin-aptabase",
        "tauri-plugin-http",
        "tauri-plugin-sentry",
        "tauri-plugin-upload",
        "tauri-plugin-websocket",
        "tokio-tungstenite",
        "tungstenite",
        "ureq",
    ] {
        assert!(
            deny.contains(&format!("{{ crate = \"{name}\" }}")),
            "{name}"
        );
    }
    assert!(deny.contains(r#"{ crate = "reqwest", wrappers = ["tauri-plugin-updater"] }"#));
}

/// The names of the dependencies in every dependency section of `Cargo.toml`.
fn cargo_dependencies() -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    for line in read("Cargo.toml").lines() {
        if let Some(section) = line.strip_prefix('[') {
            let section = section.trim_end_matches(']');
            // `[dependencies.name]` would name one in its header.
            assert!(!section.contains("dependencies."), "{section}");
            inside = section.ends_with("dependencies");
        } else if inside && !line.starts_with('#') {
            if let Some((name, _)) = line.split_once('=') {
                names.push(name.trim().to_owned());
            }
        }
    }
    names.sort();
    names
}

#[test]
fn test_csd043_ac_3_1_every_dependency_is_listed() {
    assert_eq!(
        cargo_dependencies(),
        [
            "proptest",
            "rust_decimal",
            "serde",
            "serde_json",
            "tauri",
            "tauri",
            "tauri-build",
            "tauri-plugin-dialog",
            "tauri-plugin-single-instance",
            "tauri-plugin-updater",
            "tempfile",
            "thiserror",
            "time",
            "uuid",
        ]
    );
    let package: Value = serde_json::from_str(&read("../package.json")).unwrap();
    assert_eq!(package.get("dependencies"), None);
    assert_eq!(package["devDependencies"], json!({ "jsdom": "31.3.0" }));
}

/// The source files of the app, without its test files.
fn sources(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.contains("tests") {
            continue;
        }
        if path.is_dir() {
            sources(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// Whether `line` holds `call` as a name of its own: `log::` and not
/// `dialog::`. `eprintln!` counts as `println!`.
fn calls(line: &str, call: &str) -> bool {
    line.match_indices(call).any(|(at, _)| {
        line.get(..at)
            .and_then(|before| before.chars().next_back())
            .is_none_or(|before| before == 'e' || !(before.is_alphanumeric() || before == '_'))
    })
}

#[test]
fn test_csd043_ac_5_1_every_logging_line_is_listed() {
    let mut files = Vec::new();
    sources(&manifest_dir().join("src"), &mut files);
    let mut lines = Vec::new();
    for file in files {
        for line in fs::read_to_string(&file).unwrap().lines() {
            let logs = [
                "print!(",
                "println!(",
                "dbg!(",
                "log::",
                "tracing::",
                "stderr()",
                "stdout()",
            ]
            .iter()
            .any(|call| calls(line, call));
            if logs {
                let name = file.strip_prefix(manifest_dir()).unwrap();
                lines.push(format!("{}: {}", name.display(), line.trim()).replace('\\', "/"));
            }
        }
    }
    assert_eq!(
        lines,
        [r#"src/lib.rs: eprintln!("error while building the application");"#]
    );
}
