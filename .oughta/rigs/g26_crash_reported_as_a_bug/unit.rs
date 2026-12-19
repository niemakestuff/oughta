/// Nothing in oughta panics on purpose, so the test binary crashes in a process of its own,
/// through the same `guarded` as `main`.
fn crash(json: bool) {
    let code = super::guarded(json, || panic!("on purpose"));
    std::process::exit(i32::from(code));
}

#[test]
#[ignore = "crashes its process; run by g26_crash_reported_as_a_bug"]
fn crash_human() {
    crash(false);
}

#[test]
#[ignore = "crashes its process; run by g26_crash_reported_as_a_bug"]
fn crash_json() {
    crash(true);
}

#[test]
fn g26_crash_reported_as_a_bug() {
    for (child, json) in [
        ("g26_crash_reported_as_a_bug::crash_human", false),
        ("g26_crash_reported_as_a_bug::crash_json", true),
    ] {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([child, "--exact", "--ignored", "--quiet", "--test-threads=1"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{child}: {stdout}{stderr}");
        // Rust's own report ("thread ... panicked at") is replaced by this one line.
        let place = stderr
            .strip_prefix("E0704: oughta crashed, a bug in oughta: report it with this message (`oughta help feedback`). Panic at ")
            .and_then(|rest| rest.strip_suffix(": on purpose
"))
            .unwrap_or_else(|| panic!("{child}: {stderr}"));
        assert!(place.contains("unit.rs:"), "{child}: {stderr}");
        // Standard output holds only the test harness's lines, and the error as JSON.
        let errors: Vec<&str> = stdout.lines().filter(|l| l.contains("E0704")).collect();
        if json {
            let doc: serde_json::Value = serde_json::from_str(errors[0]).unwrap();
            assert_eq!(doc["error"]["code"], "E0704", "{doc}");
            assert_eq!(
                doc["error"]["message"].as_str(),
                stderr.strip_prefix("E0704: ").map(str::trim_end),
                "{doc}"
            );
            assert_eq!(errors.len(), 1, "{stdout}");
        } else {
            assert!(errors.is_empty(), "{stdout}");
        }
    }
}
