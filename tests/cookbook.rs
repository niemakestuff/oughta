//! Cookbook recipes are fixture projects: each one in `examples/cookbook/` has a
//! page in `docs/cookbook/` and drills clean on a fresh copy, on any machine.

mod common;

use std::path::{Path, PathBuf};

fn recipes() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cookbook");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty());
    dirs
}

/// Copies `from` into `to`, leaving out build output (`target/`) from local runs.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if entry.file_name() != "target" {
                copy_dir(&path, &dest);
            }
        } else {
            std::fs::copy(&path, &dest).unwrap();
        }
    }
}

#[test]
fn every_recipe_drills_clean_on_a_fresh_copy() {
    for recipe in recipes() {
        let dir = tempfile::tempdir().unwrap();
        copy_dir(&recipe, dir.path());
        let out = common::oughta(dir.path()).arg("drill").output().unwrap();
        assert!(
            out.status.success(),
            "{}: {}{}",
            recipe.display(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn every_recipe_has_a_page_and_every_page_a_recipe() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/cookbook");
    let names: Vec<String> = recipes()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    for name in &names {
        assert!(
            docs.join(format!("{name}.md")).is_file(),
            "docs/cookbook/{name}.md is missing"
        );
    }
    for page in std::fs::read_dir(&docs).unwrap() {
        let page = page.unwrap().path();
        let stem = page.file_stem().unwrap().to_string_lossy().into_owned();
        assert!(
            names.contains(&stem),
            "{} has no example in examples/cookbook/",
            page.display()
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Real probes: each recipe's probe gives the verdicts its page promises against a real subject.

/// A fresh copy of the recipe `name`, in its own temporary directory.
fn fresh(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join(name);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/cookbook")
            .join(name),
        &to,
    );
    (dir, to)
}

/// `oughta run --format json ARGS` with `env` set: (exit code, name → (verdict, reason)).
fn read_rows(
    dir: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    remove: &[&str],
) -> (i32, std::collections::BTreeMap<String, (String, String)>) {
    let mut cmd = common::oughta(dir);
    cmd.args(["run", "--format", "json"]).args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    for k in remove {
        cmd.env_remove(k);
    }
    let out = cmd.output().unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut rows = std::collections::BTreeMap::new();
    for row in v["oughts"].as_array().unwrap() {
        let text = |key: &str| row[key].as_str().unwrap_or("").to_string();
        rows.insert(text("name"), (text("verdict"), text("reason")));
    }
    (out.status.code().unwrap(), rows)
}

/// The (verdict, reason) of `name` read by `oughta run NAME --skip-cue`, with `env` set.
fn verdict(dir: &Path, name: &str, env: &[(&str, &str)]) -> (String, String) {
    let (_, rows) = read_rows(dir, &[name, "--skip-cue"], env, &[]);
    rows[name].clone()
}

fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// An HTTP server on 127.0.0.1 answering every request for a path in `routes` with its
/// (status line, extra header lines, body), and 404 otherwise. Returns its base URL.
fn http_server(routes: Vec<(&'static str, &'static str, &'static str, &'static str)>) -> String {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            if reader.read_line(&mut first).is_err() {
                continue;
            }
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
            }
            let mut words = first.split_whitespace();
            let method = words.next().unwrap_or("");
            let path = words.next().unwrap_or("");
            let (status, headers, body) = routes
                .iter()
                .find(|r| r.0 == path)
                .map(|r| (r.1, r.2, r.3))
                .unwrap_or(("404 Not Found", "", "not found"));
            let mut answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n",
                body.len()
            );
            if method != "HEAD" {
                answer.push_str(body);
            }
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    base
}

/// A local URL nothing listens on.
fn closed_url() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}

#[test]
fn cookbook_real_probes_fail_on_a_broken_subject() {
    // invoking: an empty Usage section, then no README.md.
    let (_d, r) = fresh("invoking");
    std::fs::write(
        r.join("README.md"),
        "# Example project\n\n## Usage\n\n## License\n\nMIT\n",
    )
    .unwrap();
    let (v, reason) = verdict(&r, "readme_has_usage", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "the Usage section of README.md is empty")
    );
    std::fs::remove_file(r.join("README.md")).unwrap();
    let (v, reason) = verdict(&r, "readme_has_usage", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "README.md is missing")
    );
    // native_tests: a failing test, then no tests at all.
    let (_d, r) = fresh("native_tests");
    let lib = r.join("services/api/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(
        &lib,
        text.replace(
            "assert_eq!(total_in_cents(&[1000], 15), 850)",
            "assert_eq!(total_in_cents(&[1000], 15), 851)",
        ),
    )
    .unwrap();
    let (v, reason) = verdict(&r, "api_unit_tests", &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(reason.contains("applies_discount"), "{reason}");
    std::fs::write(&lib, &text[..text.find("#[cfg(test)]").unwrap()]).unwrap();
    let (v, reason) = verdict(&r, "api_unit_tests", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "services/api has no tests")
    );
    // rust_code: day 30 refused, then the function renamed.
    let (_d, r) = fresh("rust_code");
    let lib = r.join("src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, text.replace("<= 30", "< 30")).unwrap();
    let (v, reason) = verdict(&r, "refund_window", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "failing: day_30_can_be_refunded")
    );
    std::fs::write(
        &lib,
        text.replace("fn refund_allowed", "fn refund_permitted"),
    )
    .unwrap();
    let (v, reason) = verdict(&r, "refund_window", &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(
        reason.starts_with("the test doesn't compile against the crate: error"),
        "{reason}"
    );
}

#[test]
fn manual_check_signoff_cycle() {
    let (_d, r) = fresh("manual_check");
    git(&r, &["init", "-q"]);
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "-m", "recipe"]);
    // The cue runs git three times within its 1 second, which a loaded machine can miss.
    let run = |r: &Path| verdict(r, "onboarding_reviewed", &[]);
    let (v, reason) = run(&r);
    assert_eq!(v, "PASS", "{reason}");
    // An uncommitted change to the code hasn't been reviewed.
    let steps = r.join("src/onboarding/steps.txt");
    let text = std::fs::read_to_string(&steps).unwrap();
    std::fs::write(&steps, text.clone() + "a new step\n").unwrap();
    let (v, reason) = run(&r);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(
        reason.starts_with("src/onboarding has uncommitted changes since the sign-off: "),
        "{reason}"
    );
    // Committed, it needs a new sign-off; a later sign-off commit passes.
    git(&r, &["commit", "-q", "-a", "-m", "change the flow"]);
    assert_eq!(
        run(&r),
        (
            "FAIL".to_string(),
            "src/onboarding changed after Ana Silva signed off on 2026-12-01: a person needs to review it again".to_string()
        )
    );
    let signoff = r.join("reviews/onboarding.md");
    let review = std::fs::read_to_string(&signoff).unwrap();
    std::fs::write(&signoff, review.replace("2026-12-01", "2026-12-15")).unwrap();
    git(&r, &["commit", "-q", "-a", "-m", "review the flow"]);
    assert_eq!(run(&r).0, "PASS");
    // A sign-off committed together with the code change counts as after it.
    std::fs::write(&steps, text + "another step\n").unwrap();
    std::fs::write(&signoff, review.replace("2026-12-01", "2026-12-16")).unwrap();
    git(
        &r,
        &["commit", "-q", "-a", "-m", "change and review the flow"],
    );
    assert_eq!(run(&r).0, "PASS");
}

#[test]
fn sensor_recipe_reads_a_hub() {
    let base = http_server(vec![
        ("/ok/api/humidity", "200 OK", "", "{\"humidity\": 71.5}"),
        ("/wet/api/humidity", "200 OK", "", "{\"humidity\": 84.2}"),
        (
            "/offline/api/humidity",
            "200 OK",
            "",
            "{\"humidity\": null}",
        ),
        ("/busy/api/humidity", "503 Service Unavailable", "", "busy"),
    ]);
    let (_d, r) = fresh("sensor");
    let read = |hub: &str| verdict(&r, "greenhouse_humidity", &[("SENSOR_HUB", hub)]);
    assert_eq!(read(&format!("{base}/ok")).0, "PASS");
    assert_eq!(
        read(&format!("{base}/wet")),
        (
            "FAIL".to_string(),
            "humidity is 84.2%, allowed 60% to 80%".to_string()
        )
    );
    assert_eq!(
        read(&format!("{base}/offline")),
        (
            "UNKNOWN".to_string(),
            "the hub has no humidity reading: sensor offline".to_string()
        )
    );
    let (v, reason) = read(&format!("{base}/busy"));
    assert_eq!(v, "UNKNOWN", "{reason}");
    assert!(
        reason.starts_with("sensor hub unreachable (curl exit code 22)"),
        "{reason}"
    );
    let (v, reason) = read(&closed_url());
    assert_eq!(v, "UNKNOWN", "{reason}");
    assert!(reason.starts_with("sensor hub unreachable"), "{reason}");
    // SENSOR_HUB is required.
    let (_, rows) = read_rows(&r, &["--skip-cue"], &[], &["SENSOR_HUB"]);
    let (v, reason) = &rows["greenhouse_humidity"];
    assert_eq!(v, "ERROR", "{reason}");
    assert!(reason.contains("SENSOR_HUB"), "{reason}");
}

#[test]
fn slow_ought_recipe_checks_links() {
    let (_d, r) = fresh("slow_ought");
    let ok = "200 OK";
    let base = http_server(vec![
        ("/ok", ok, "", ""),
        ("/old", "301 Moved Permanently", "Location: /ok\r\n", ""),
    ]);
    let links = |urls: &[String]| {
        std::fs::write(
            r.join("docs/links.txt"),
            format!("# One URL per line.\n{}\n", urls.join("\n")),
        )
        .unwrap();
        verdict(&r, "external_links_answer", &[])
    };
    let good = [format!("{base}/ok"), format!("{base}/old")];
    assert_eq!(links(&good).0, "PASS");
    let gone = format!("{base}/gone");
    let (v, reason) = links(&[good[0].clone(), gone.clone()]);
    assert_eq!(
        (v.as_str(), reason),
        ("FAIL", format!("broken: {gone} (404)"))
    );
    let down = [closed_url(), closed_url()];
    assert_eq!(
        links(&down),
        (
            "UNKNOWN".to_string(),
            "no URL answered: network down?".to_string()
        )
    );
    assert_eq!(
        links(&[]),
        (
            "FAIL".to_string(),
            "docs/links.txt lists no URL".to_string()
        )
    );
}

/// A stand-in for a model's command line, as a Rust program: it saves its arguments to
/// `arguments.txt` next to itself, one per block, prints `answer.txt` and `error.txt` and exits
/// with the code in `exit_code.txt`.
const FAKE_JUDGE: &str = r#"
fn main() {
    let dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    std::fs::write(dir.join("arguments.txt"), arguments.join("\n<end of argument>\n")).unwrap();
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    print!("{}", read("answer.txt"));
    eprint!("{}", read("error.txt"));
    std::process::exit(read("exit_code.txt").trim().parse().unwrap_or(0));
}
"#;

/// Builds `FAKE_JUDGE` in `dir` with rustc: a program, not a script, because Windows can't pass
/// line breaks in arguments to a `.cmd` file. Returns its path.
fn fake_judge(dir: &Path) -> PathBuf {
    let source = dir.join("judge.rs");
    std::fs::write(&source, FAKE_JUDGE).unwrap();
    let exe = dir.join(format!("judge{}", std::env::consts::EXE_SUFFIX));
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let out = std::process::Command::new(rustc)
        .args(["--edition", "2021", "-o"])
        .arg(&exe)
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    exe
}

#[test]
fn model_judge_recipe_reads_the_answer() {
    let (d, r) = fresh("model_judge");
    let bin = d.path().join("judge");
    std::fs::create_dir(&bin).unwrap();
    let judge = fake_judge(&bin);
    let judge = judge.to_str().unwrap();
    let answer = |stdout: &str, stderr: &str, code: i32| {
        std::fs::write(bin.join("answer.txt"), stdout).unwrap();
        std::fs::write(bin.join("error.txt"), stderr).unwrap();
        std::fs::write(bin.join("exit_code.txt"), code.to_string()).unwrap();
        verdict(&r, "error_messages_help", &[("JUDGE", judge)])
    };
    assert_eq!(answer("PASS\n", "", 0).0, "PASS");
    // The judge gets the exact model, and a prompt holding the rubric and the messages.
    let arguments = std::fs::read_to_string(bin.join("arguments.txt")).unwrap();
    let arguments: Vec<&str> = arguments.split("\n<end of argument>\n").collect();
    assert_eq!(
        arguments[..3],
        ["--print", "--model", "claude-opus-5-5"],
        "{arguments:?}"
    );
    assert_eq!(arguments.len(), 4, "{arguments:?}");
    let rubric = std::fs::read_to_string(r.join(".oughta/rigs/error_messages_help/rubric.md"));
    let messages = std::fs::read_to_string(r.join("messages/errors.txt"));
    for part in [rubric.unwrap(), messages.unwrap()] {
        assert!(arguments[3].contains(part.trim()), "{}", arguments[3]);
    }
    // Only the last line is the answer.
    assert_eq!(
        answer("Each message is calm and says what to do.\nPASS\n", "", 0).0,
        "PASS"
    );
    assert_eq!(
        answer(
            "FAIL: \"Invalid date\" doesn't say what to do next\n",
            "",
            0
        ),
        (
            "FAIL".to_string(),
            "\"Invalid date\" doesn't say what to do next".to_string()
        )
    );
    let (v, reason) = answer("Mostly fine, I think.\n", "", 0);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "the judge's answer isn't PASS or FAIL: Mostly fine, I think."
        )
    );
    let (v, reason) = answer("FAIL:\n", "", 0);
    assert_eq!(v, "UNKNOWN", "{reason}");
    let (v, reason) = answer("", "API Error: 529 overloaded\n", 1);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "the judge failed (exit code 1): API Error: 529 overloaded"
        )
    );
    // JUDGE names no command.
    let (v, reason) = verdict(
        &r,
        "error_messages_help",
        &[("JUDGE", "oughta-test-no-such-judge")],
    );
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "command `oughta-test-no-such-judge` not found on PATH"
        )
    );
}

#[test]
fn machine_recipe_unreachable_host_is_unknown() {
    let (_d, r) = fresh("machine");
    let (code, rows) = read_rows(
        &r,
        &["--skip-cue"],
        &[("WEB_HOST", "nobody@oughta-test.invalid")],
        &[],
    );
    assert_eq!(code, 1);
    for name in ["backups_fresh", "disk_has_room"] {
        let (v, reason) = &rows[name];
        assert_eq!(v, "UNKNOWN", "{name}: {reason}");
    }
    let (_, rows) = read_rows(&r, &["--skip-cue"], &[], &["WEB_HOST"]);
    for name in ["backups_fresh", "disk_has_room"] {
        let (v, reason) = &rows[name];
        assert_eq!(v, "ERROR", "{name}: {reason}");
        assert!(reason.contains("WEB_HOST"), "{name}: {reason}");
    }
}

#[test]
fn pinning_recipe_without_docker_is_unknown() {
    let (d, r) = fresh("pinning");
    let empty = d.path().join("empty-path");
    std::fs::create_dir(&empty).unwrap();
    let (v, reason) = verdict(
        &r,
        "scripts_pass_shellcheck",
        &[("PATH", empty.to_str().unwrap())],
    );
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("UNKNOWN", "command `docker` not found on PATH")
    );
}

#[test]
fn meta_ought_recipe_works_in_a_subfolder() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let project = repo.join("apps/meta_ought");
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cookbook/meta_ought"),
        &project,
    );
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "recipe"]);
    // A temporary directory of its own, so no other reading shares its copy's path.
    let tmp = dir.path().join("tmp");
    std::fs::create_dir(&tmp).unwrap();
    let tmp = tmp.to_str().unwrap();
    let (code, rows) = read_rows(
        &project,
        &["--skip-cue"],
        &[("TMPDIR", tmp), ("TEMP", tmp)],
        &[],
    );
    assert_eq!(code, 0, "{rows:?}");
    assert_eq!(rows["debug_check_can_fail"].0, "PASS", "{rows:?}");
    // The working tree is never touched, and the copy is gone.
    let status = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&repo)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&status.stdout), "");
    let worktrees = std::process::Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(&repo)
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&worktrees.stdout).into_owned();
    assert_eq!(listed.matches("worktree ").count(), 1, "{listed}");
}
