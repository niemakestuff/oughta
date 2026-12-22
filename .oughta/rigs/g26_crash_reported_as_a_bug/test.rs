use crate::common::oughta;

/// The shipped entry point sends a crash through the same report as `guarded`: in a debug build,
/// OUGHTA_CRASH_FOR_TESTS makes any command crash once it's parsed.
#[test]
fn g26_crash_in_the_binary() {
    if !cfg!(debug_assertions) {
        println!("a release build has no crash on purpose; skipped");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    for json in [false, true] {
        let mut args = vec!["status"];
        if json {
            args.extend(["--format", "json"]);
        }
        let out = oughta(dir.path())
            .args(&args)
            .env("OUGHTA_CRASH_FOR_TESTS", "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{args:?}: {stdout}{stderr}");
        let place = stderr
            .strip_prefix("E0704: oughta crashed, a bug in oughta: report it with this message (`oughta help feedback`). Panic at ")
            .and_then(|rest| rest.strip_suffix(": on purpose\n"))
            .unwrap_or_else(|| panic!("{args:?}: {stderr}"));
        assert!(place.contains("main.rs:"), "{args:?}: {stderr}");
        if json {
            let doc: serde_json::Value = serde_json::from_str(stdout.trim_end()).unwrap();
            assert_eq!(doc["error"]["code"], "E0704", "{doc}");
            assert_eq!(
                doc["error"]["message"].as_str(),
                stderr.strip_prefix("E0704: ").map(str::trim_end),
                "{doc}"
            );
        } else {
            assert_eq!(stdout, "", "{args:?}");
        }
    }
}
