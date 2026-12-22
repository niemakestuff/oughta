//! Tests a probe runs from outside its rig's hashing boundary. Weakening one isn't drift, so a
//! rig that checks a behavior by running one stays green on a broken subject; `oughta run` and
//! `oughta lock` point them out. Advisory only: they never change a verdict or an exit code.

use std::path::{Component, Path, PathBuf};

/// The line `oughta run` and `oughta lock` show under an ought whose probe ran `tests`.
pub fn advice(tests: &[String]) -> String {
    let shown: Vec<String> = tests.iter().map(|t| format!("`{t}`")).collect();
    format!(
        "note: the probe ran tests outside the rig folder ({}), which can be weakened without drift: check the behavior in the rig, or move the tests into the rig folder (`oughta help rig`); an ought about the test suite itself can ignore this",
        shown.join(", ")
    )
}

/// The tests outside the boundary that the command `arguments`, run in `cwd`, runs, each once,
/// in the order named. In each command (the command itself and, for a shell, each command of its
/// script): the project files it runs whose path has `test` or `spec` as a word part, or else the
/// test runner it invokes, unless that runner's tests are seen to be inside the boundary. A
/// command runs its program, the first file after an interpreter or launcher (`bash`, `python`,
/// `timeout`), and, when it invokes a test runner, every file it names. Without `with_runners`,
/// as for a shared fixture's commands, only files count. The boundary is `.oughta/shared/` and
/// the folders of `rigs`: the rig and the rigs it loads.
pub fn found(
    arguments: &[String],
    root: &Path,
    cwd: &Path,
    rigs: &[&str],
    with_runners: bool,
) -> Vec<String> {
    let in_project = |word: &str| {
        let full = normalize(&cwd.join(word));
        let relative = full.strip_prefix(root).ok()?.to_path_buf();
        Some((full, relative))
    };
    let is_file = |word: &str| normalize(&cwd.join(word)).is_file();
    let cwd_inside = cwd
        .strip_prefix(root)
        .is_ok_and(|relative| inside(&normalize(relative), rigs));
    let mut tests: Vec<String> = Vec::new();
    for command in commands(arguments) {
        let runner = runner(&command);
        // What the command runs: its program, after any VARIABLE=value, the first file after an
        // interpreter or launcher, and with a test runner, every word.
        let mut runs: Vec<&str> = Vec::new();
        runs.extend(command.iter().find(|w| !w.contains('=')));
        for (k, word) in command.iter().enumerate() {
            if program(word).is_some_and(|p| launches_a_file(&p)) {
                runs.extend(command[k + 1..].iter().find(|w| is_file(w)));
            }
        }
        if runner.is_some() {
            runs.extend(command.iter().flat_map(|w| w.split('=')));
        }
        let mut files = Vec::new();
        for word in runs {
            if let Some((full, relative)) = in_project(word)
                && full.is_file()
                && !inside(&relative, rigs)
                && relative
                    .components()
                    .any(|c| names_a_test(&c.as_os_str().to_string_lossy()))
            {
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
        let seen_inside = |word: &str| {
            in_project(word)
                .is_some_and(|(full, relative)| full.exists() && inside(&relative, rigs))
                || (word.contains("::") && word.split("::").any(|part| rigs.contains(&part)))
        };
        if files.is_empty()
            && with_runners
            && let Some(runner) = runner
            && !cwd_inside
            && !command.iter().flat_map(|w| w.split('=')).any(seen_inside)
        {
            files.push(runner);
        }
        for test in files {
            if !tests.contains(&test) {
                tests.push(test);
            }
        }
    }
    tests
}

/// The command `arguments` as words, and for a shell, each command of its script.
fn commands(arguments: &[String]) -> Vec<Vec<&str>> {
    let mut commands = vec![arguments.iter().map(String::as_str).collect::<Vec<_>>()];
    let Some(shell) = arguments.first().and_then(|a| program(a)) else {
        return commands;
    };
    if matches!(
        shell.as_str(),
        "sh" | "bash" | "zsh" | "dash" | "ksh" | "fish" | "cmd" | "powershell" | "pwsh"
    ) {
        for script in &arguments[1..] {
            for part in script.split(|c: char| ";&|()\n".contains(c)) {
                let words: Vec<&str> = part
                    .split(|c: char| c.is_whitespace() || "'\"`".contains(c))
                    .filter(|w| !w.is_empty())
                    .collect();
                if !words.is_empty() {
                    commands.push(words);
                }
            }
        }
    }
    commands
}

/// The program a word names: its file name, lowercase, without `.exe`, `.cmd` or `.bat`.
fn program(word: &str) -> Option<String> {
    let name = Path::new(word)
        .file_name()?
        .to_string_lossy()
        .to_lowercase();
    Some(
        [".exe", ".cmd", ".bat"]
            .iter()
            .find_map(|end| name.strip_suffix(end))
            .unwrap_or(&name)
            .to_string(),
    )
}

/// Whether the program runs the first file it's given: a shell, an interpreter or a launcher.
fn launches_a_file(program: &str) -> bool {
    program.starts_with("python")
        || matches!(
            program,
            "sh" | "bash"
                | "zsh"
                | "dash"
                | "ksh"
                | "fish"
                | "cmd"
                | "powershell"
                | "pwsh"
                | "py"
                | "node"
                | "deno"
                | "bun"
                | "tsx"
                | "ts-node"
                | "ruby"
                | "perl"
                | "php"
                | "env"
                | "exec"
                | "timeout"
                | "nice"
                | "nohup"
                | "time"
                | "xargs"
        )
}

/// Whether `test`, as [`found`] shows a file, is inside the folders of `rigs`.
pub fn in_rig_folders(test: &str, rigs: &[&str]) -> bool {
    inside(Path::new(test), rigs)
}

/// `path` with `.` and `..` worked out, without touching the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether `relative`, a path from the project root, is inside the boundary.
fn inside(relative: &Path, rigs: &[&str]) -> bool {
    let parts: Vec<String> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    match parts.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [".oughta", "shared", ..] => true,
        [".oughta", "rigs", name, ..] => rigs.contains(&name),
        _ => false,
    }
}

/// Whether a file or folder name has `test` or `spec` as a word part: words are split at
/// anything but letters and digits, and where a lowercase letter meets an uppercase one.
fn names_a_test(name: &str) -> bool {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut last_lower = false;
    for c in name.chars() {
        if !c.is_alphanumeric() || (last_lower && c.is_uppercase()) {
            words.push(std::mem::take(&mut word));
        }
        if c.is_alphanumeric() {
            word.push(c.to_ascii_lowercase());
        }
        last_lower = c.is_lowercase();
    }
    words.push(word);
    words
        .iter()
        .any(|w| matches!(w.as_str(), "test" | "tests" | "spec" | "specs"))
}

/// The test runner the command invokes, as its words (`cargo test`, `python -m pytest`), if any.
fn runner(words: &[&str]) -> Option<String> {
    words.iter().enumerate().find_map(|(k, word)| {
        let program = program(word)?;
        let rest = &words[k + 1..];
        let mut plain = rest
            .iter()
            .filter(|w| !w.starts_with('-') && !w.starts_with('+'));
        let first = plain.next().copied();
        match program.as_str() {
            "pytest" | "py.test" | "jest" | "vitest" | "bats" => Some(program),
            "npx" => first
                .filter(|w| matches!(*w, "jest" | "vitest"))
                .map(|w| format!("npx {w}")),
            "npm" | "pnpm" | "yarn" => match first? {
                "test" | "t" => Some(format!("{program} test")),
                run @ ("run" | "run-script") => {
                    (plain.next() == Some(&"test")).then(|| format!("{program} {run} test"))
                }
                _ => None,
            },
            "cargo" => first
                .filter(|w| matches!(*w, "test" | "nextest"))
                .map(|w| format!("cargo {w}")),
            "go" | "dotnet" | "mvn" | "mvnw" | "gradle" | "gradlew" => {
                (first == Some("test")).then(|| format!("{program} test"))
            }
            "node" => rest
                .iter()
                .take_while(|w| w.starts_with('-'))
                .any(|w| *w == "--test")
                .then(|| "node --test".to_string()),
            p if p == "py" || p.starts_with("python") => {
                let mut after = rest.iter();
                while let Some(w) = after.next() {
                    if *w == "-m" {
                        return after
                            .next()
                            .filter(|m| matches!(**m, "pytest" | "unittest"))
                            .map(|m| format!("{program} -m {m}"));
                    }
                    if !w.starts_with('-') {
                        break;
                    }
                }
                None
            }
            _ => None,
        }
    })
}

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/outside_tests_what_counts/unit.rs"]
mod outside_tests_what_counts;
