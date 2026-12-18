//! Architecture and tech-stack decisions other changes must keep (sections 1, 9.1 and 9.3).

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use common::{PASSING_RIG, file, oughta, root, write};

/// Every package in Cargo.lock, by name, with the names of its dependencies.
fn locked_packages() -> BTreeMap<String, BTreeSet<String>> {
    let mut packages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut name = String::new();
    let mut in_dependencies = false;
    for line in file("Cargo.lock").lines() {
        let line = line.trim();
        if line == "[[package]]" {
            in_dependencies = false;
        } else if let Some(n) = line.strip_prefix("name = ") {
            name = n.trim_matches('"').to_string();
            packages.entry(name.clone()).or_default();
        } else if line == "dependencies = [" {
            in_dependencies = true;
        } else if in_dependencies && line == "]" {
            in_dependencies = false;
        } else if in_dependencies {
            let dependency = line.trim_matches([',', '"']);
            let dependency = dependency.split(' ').next().unwrap().to_string();
            packages.get_mut(&name).unwrap().insert(dependency);
        }
    }
    assert!(
        packages.contains_key("oughta"),
        "Cargo.lock lists no oughta"
    );
    packages
}

/// The keys of one `[section]` of Cargo.toml (dependency names).
fn toml_section_keys(text: &str, section: &str) -> BTreeMap<String, String> {
    let mut keys = BTreeMap::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == section;
            continue;
        }
        if inside
            && !line.is_empty()
            && !line.starts_with('#')
            && let Some((key, value)) = line.split_once(" = ")
        {
            keys.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    keys
}

/// Every Rust source file under `src/`, with its text.
fn sources() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    let mut stack = vec![root().join("src")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                files.push((path, text));
            }
        }
    }
    files
}

/// Source files that contain any of `needles`.
fn sources_containing(needles: &[&str]) -> Vec<String> {
    sources()
        .into_iter()
        .filter(|(_, text)| needles.iter().any(|n| text.contains(n)))
        .map(|(path, _)| path.display().to_string())
        .collect()
}

fn locked_among(names: &[&str]) -> Vec<String> {
    let packages = locked_packages();
    names
        .iter()
        .filter(|n| packages.contains_key(**n))
        .map(|n| n.to_string())
        .collect()
}

/// Every file and folder under `dir`, relative to it, with `/` separators; folders end in `/`.
fn all_files(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(d).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                files.push(format!("{rel}/"));
                stack.push(path);
            } else {
                files.push(rel);
            }
        }
    }
    files.sort();
    files
}

#[test]
fn everything_oughta_creates_stays_in_two_directories() {
    // The project sits in an otherwise empty folder, and the home, temporary and application
    // data folders point at another empty one.
    let parent = tempfile::tempdir().unwrap();
    let p = &parent.path().join("project");
    std::fs::create_dir(p).unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let oughta = |p: &Path| {
        let mut cmd = oughta(p);
        for var in [
            "HOME",
            "USERPROFILE",
            "TMPDIR",
            "TEMP",
            "TMP",
            "APPDATA",
            "LOCALAPPDATA",
            "XDG_CONFIG_HOME",
            "XDG_CACHE_HOME",
            "XDG_DATA_HOME",
            "XDG_STATE_HOME",
        ] {
            cmd.env(var, elsewhere.path());
        }
        cmd
    };
    oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "github"])
        .assert()
        .success();
    write(
        p,
        "oughts/area.yaml",
        "intent: Things hold.\n\nholds:\n  intent: It holds.\n  when: always\n",
    );
    write(p, ".oughta/rigs/holds/rig.star", PASSING_RIG);
    for args in [
        &["lock"][..],
        &["run"],
        &["run", "--skip-cue", "--format", "json"],
        &["drill"],
        &["status", "-v"],
        &["history", "--stats"],
        &["help", "agents"],
        &["init"],
    ] {
        oughta(p).args(args).assert().success();
    }
    let outside: Vec<String> = all_files(p)
        .into_iter()
        .filter(|f| !f.starts_with("oughts/") && !f.starts_with(".oughta/"))
        .collect();
    assert_eq!(
        outside,
        [
            ".github/",
            ".github/workflows/",
            ".github/workflows/oughta.yml",
            "AGENTS.md"
        ],
        "oughta wrote outside oughts/ and .oughta/"
    );
    assert!(p.join(".oughta/.gitignore").is_file());
    assert_eq!(
        all_files(parent.path()).len(),
        all_files(p).len() + 1,
        "oughta wrote next to the project"
    );
    assert_eq!(all_files(elsewhere.path()), Vec::<String>::new());
}

#[test]
fn no_daemon_scheduler_or_watcher() {
    let found = locked_among(&[
        "notify",
        "notify-debouncer-mini",
        "notify-debouncer-full",
        "hotwatch",
        "watchexec",
        "cron",
        "job_scheduler",
        "tokio-cron-scheduler",
        "clokwerk",
        "daemonize",
        "fork",
    ]);
    assert!(
        found.is_empty(),
        "watcher, scheduler or daemon crates: {found:?}"
    );
    let dir = common::project();
    oughta(dir.path())
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = common::read(dir.path(), ".github/workflows/oughta.yml");
    assert!(
        !workflow.contains("schedule"),
        "the generated CI workflow schedules runs"
    );
}

#[test]
fn no_llm_or_network_calls() {
    let found = locked_among(&[
        "reqwest",
        "ureq",
        "hyper",
        "curl",
        "isahc",
        "attohttpc",
        "surf",
        "minreq",
        "tungstenite",
        "h2",
        "rustls",
        "native-tls",
        "async-openai",
        "openai",
        "anthropic",
        "ollama-rs",
    ]);
    assert!(found.is_empty(), "network or LLM client crates: {found:?}");
    let files = sources_containing(&[
        "std::net",
        "TcpStream",
        "UdpSocket",
        "TcpListener",
        "unix::net",
        "UnixStream",
        "UnixListener",
        "UnixDatagram",
        "WinSock",
        "socket(",
    ]);
    assert!(files.is_empty(), "network code in {files:?}");
    // Nor do the system crates' features bring sockets in.
    let manifest = file("Cargo.toml");
    let nix = &toml_section_keys(&manifest, "[target.'cfg(unix)'.dependencies]")["nix"];
    assert!(
        !nix.contains("\"socket\"") && !nix.contains("\"net\""),
        "nix with sockets: {nix}"
    );
    for section in [
        "[target.'cfg(windows)'.dependencies]",
        "[target.'cfg(windows)'.dev-dependencies]",
    ] {
        let windows = &toml_section_keys(&manifest, section)["windows-sys"];
        assert!(
            !windows.contains("Networking"),
            "windows-sys with networking: {windows}"
        );
    }
}

#[test]
fn single_binary_crate_with_the_planned_modules() {
    let manifest = file("Cargo.toml");
    assert!(!manifest.contains("[lib]"), "Cargo.toml declares a library");
    assert!(
        !manifest.contains("[workspace]"),
        "Cargo.toml declares a workspace"
    );
    assert!(!root().join("src/lib.rs").exists(), "src/lib.rs exists");
    // One binary: no [[bin]] target and no src/bin/ beside the default src/main.rs.
    assert!(
        !manifest.contains("[[bin]]"),
        "Cargo.toml declares a binary"
    );
    assert!(!root().join("src/bin").exists(), "src/bin/ exists");
    for module in [
        "main.rs",
        "cli.rs",
        "project.rs",
        "spec.rs",
        "lock.rs",
        "hash.rs",
        "drift.rs",
        "rig/mod.rs",
        "command.rs",
        "audit.rs",
        "runner.rs",
        "state.rs",
        "report.rs",
        "help.rs",
        "init.rs",
    ] {
        assert!(
            root().join("src").join(module).is_file(),
            "src/{module} missing"
        );
    }
    assert!(root().join("docs").is_dir() && root().join("examples").is_dir());
    assert!(file("src/help.rs").contains("include_dir!(\"$CARGO_MANIFEST_DIR/docs\")"));
}

/// Crates that would build C or assembly by default, and the Cargo.toml line that stops it.
const MADE_PURE: &[(&str, &str)] = &[(
    "blake3",
    "blake3 = { version = \"1\", features = [\"pure\"] }",
)];

/// `*-sys` crates that are pure-Rust bindings, not wrappers of a C library.
const PURE_SYS: &[&str] = &["windows-sys", "linux-raw-sys"];

#[test]
fn pure_rust_no_c_dependencies() {
    let packages = locked_packages();
    let manifest = file("Cargo.toml");
    let mut problems = Vec::new();
    for (name, dependencies) in &packages {
        if name.ends_with("-sys") && !PURE_SYS.contains(&name.as_str()) {
            problems.push(format!("{name} wraps a C library"));
        }
        let builds_c = ["cc", "cmake", "pkg-config", "bindgen", "vcpkg", "nasm-rs"]
            .iter()
            .any(|helper| dependencies.contains(*helper));
        if builds_c {
            match MADE_PURE.iter().find(|(crate_name, _)| crate_name == name) {
                Some((_, line)) if manifest.contains(line) => {}
                _ => problems.push(format!("{name} builds C or assembly")),
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn no_async_runtime() {
    let found = locked_among(&[
        "tokio",
        "async-std",
        "smol",
        "async-executor",
        "futures-executor",
        "async-global-executor",
    ]);
    assert!(found.is_empty(), "async runtimes: {found:?}");
    let files = sources_containing(&["async fn", ".await"]);
    assert!(files.is_empty(), "async code in {files:?}");
}

#[test]
fn dependencies_are_the_chosen_crates() {
    let manifest = file("Cargo.toml");
    let names = |section: &str| -> BTreeSet<String> {
        toml_section_keys(&manifest, section).into_keys().collect()
    };
    let set = |list: &[&str]| -> BTreeSet<String> { list.iter().map(|s| s.to_string()).collect() };
    assert_eq!(
        names("[dependencies]"),
        set(&[
            "clap",
            "serde-saphyr",
            "serde_json",
            "indexmap",
            "sha2",
            "ignore",
            "jiff",
            "wait-timeout",
            "ctrlc",
            "starlark",
            "thiserror",
            "anstream",
            "anstyle",
            "include_dir",
            // What the chosen crates need alongside them.
            "serde",
            "allocative",
            "starlark_map",
            "blake3",
        ])
    );
    assert_eq!(names("[target.'cfg(unix)'.dependencies]"), set(&["nix"]));
    assert_eq!(
        names("[target.'cfg(windows)'.dependencies]"),
        set(&["windows-sys"])
    );
    assert_eq!(
        names("[dev-dependencies]"),
        set(&[
            "assert_cmd",
            "predicates",
            "tempfile",
            "insta",
            "trycmd",
            "serde_json"
        ])
    );
    assert_eq!(
        names("[target.'cfg(unix)'.dev-dependencies]"),
        set(&["nix"])
    );
    assert_eq!(
        names("[target.'cfg(windows)'.dev-dependencies]"),
        set(&["windows-sys"])
    );
    // No other dependency section, for any target.
    let sections: BTreeSet<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('[') && l.contains("dependencies"))
        .collect();
    assert_eq!(
        sections,
        BTreeSet::from([
            "[dependencies]",
            "[dev-dependencies]",
            "[target.'cfg(unix)'.dependencies]",
            "[target.'cfg(unix)'.dev-dependencies]",
            "[target.'cfg(windows)'.dependencies]",
            "[target.'cfg(windows)'.dev-dependencies]",
        ])
    );
    let dependencies = toml_section_keys(&manifest, "[dependencies]");
    assert!(
        dependencies["clap"].contains("\"derive\""),
        "clap without derive"
    );
    assert!(
        dependencies["ctrlc"].contains("\"termination\""),
        "ctrlc without termination"
    );
    assert!(
        dependencies["indexmap"].contains("\"serde\""),
        "indexmap without serde"
    );
}

#[test]
fn deliberately_unused_crates_stay_out() {
    let manifest = file("Cargo.toml");
    let mut direct: BTreeSet<String> = BTreeSet::new();
    for section in [
        "[dependencies]",
        "[dev-dependencies]",
        "[build-dependencies]",
        "[target.'cfg(unix)'.dependencies]",
        "[target.'cfg(windows)'.dependencies]",
    ] {
        direct.extend(toml_section_keys(&manifest, section).into_keys());
    }
    assert!(!direct.contains("anyhow"), "anyhow is a direct dependency");
    let files = sources_containing(&["anyhow"]);
    assert!(files.is_empty(), "anyhow used in {files:?}");
    // anyhow only comes in through starlark.
    let packages = locked_packages();
    let through: Vec<&String> = packages
        .iter()
        .filter(|(_, deps)| deps.contains("anyhow"))
        .map(|(name, _)| name)
        .filter(|name| !["starlark", "starlark_syntax", "pagable"].contains(&name.as_str()))
        .collect();
    assert!(through.is_empty(), "anyhow comes in through {through:?}");
    let found = locked_among(&[
        "git2",
        "gix",
        "libgit2-sys",
        "config",
        "figment",
        "confy",
        "handlebars",
        "tera",
        "askama",
        "minijinja",
        "tinytemplate",
        "liquid",
    ]);
    assert!(
        found.is_empty(),
        "git, config or templating crates: {found:?}"
    );
}

#[test]
fn cargo_lock_is_committed() {
    assert!(root().join("Cargo.lock").is_file());
    let out = std::process::Command::new("git")
        .args(["ls-files", "--error-unmatch", "Cargo.lock"])
        .current_dir(root())
        .output()
        .expect("git runs");
    assert!(out.status.success(), "Cargo.lock isn't tracked by git");
    let ignored = std::process::Command::new("git")
        .args(["check-ignore", "-q", "--no-index", "Cargo.lock"])
        .current_dir(root())
        .status()
        .expect("git runs");
    assert!(!ignored.success(), "Cargo.lock is git-ignored");
    let include = file("Cargo.toml")
        .lines()
        .find(|l| l.starts_with("include"))
        .unwrap_or("")
        .to_string();
    assert!(
        include.contains("\"/Cargo.lock\""),
        "the package doesn't include Cargo.lock"
    );
}

fn version_parts(version: &str) -> Vec<u32> {
    version.split('.').map(|p| p.parse().unwrap()).collect()
}

#[test]
fn toolchain_is_pinned() {
    let toolchain = file("rust-toolchain.toml");
    let channel = toml_section_keys(&toolchain, "[toolchain]")["channel"]
        .trim_matches('"')
        .to_string();
    let pinned = version_parts(&channel);
    assert_eq!(
        pinned.len(),
        3,
        "the channel `{channel}` isn't an exact version"
    );
    let components = &toml_section_keys(&toolchain, "[toolchain]")["components"];
    assert!(components.contains("\"rustfmt\"") && components.contains("\"clippy\""));
    let package = toml_section_keys(&file("Cargo.toml"), "[package]");
    assert_eq!(package["edition"], "\"2024\"");
    let msrv = version_parts(package["rust-version"].trim_matches('"'));
    assert!(
        msrv[..] <= pinned[..msrv.len()],
        "rust-version {msrv:?} is newer than the pinned {channel}"
    );
}
