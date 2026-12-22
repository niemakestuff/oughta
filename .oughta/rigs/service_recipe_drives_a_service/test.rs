use crate::common;
use crate::helpers::cookbook::*;
use std::time::{Duration, Instant};

/// A Python 3.9 or newer on PATH, as the recipe's PYTHON: `python3`, else `python`.
fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|name| {
        std::process::Command::new(name)
            .args(["-c", "import sys; sys.exit(sys.version_info < (3, 9))"])
            .output()
            .is_ok_and(|o| o.status.success())
    })
}

#[test]
fn service_recipe_drives_a_service() {
    // The docs find the recipe by the words someone with a service would search for.
    let dir = tempfile::tempdir().unwrap();
    for term in ["server", "listening"] {
        let (code, out, err) = common::output(dir.path(), &["help", "search", term]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("\n## `cookbook/service`\n"), "{term}: {out}");
    }
    let Some(python) = python() else {
        println!("no Python 3.9 or newer on PATH; skipped");
        return;
    };
    let (_d, r) = fresh("service");
    let server = r.join("notes/server.py");
    let original = std::fs::read_to_string(&server).unwrap();
    let read = |env: &[(&str, &str)]| {
        let start = Instant::now();
        let got = verdict(&r, "keeps_notes", env);
        assert!(start.elapsed() < Duration::from_secs(30), "{got:?}");
        got
    };
    let with = |text: &str| {
        std::fs::write(&server, text).unwrap();
        read(&[("PYTHON", python)])
    };
    let (v, reason) = with(&original);
    assert_eq!(v, "PASS", "{reason}");
    // Answers another text.
    let cut = original.replace(
        "self.answer(200, f.read())",
        "self.answer(200, f.read()[:-1])",
    );
    assert_ne!(cut, original);
    assert_eq!(
        with(&cut),
        (
            "FAIL".to_string(),
            "GET /notes/1 answered 200 \"buy mil\", expected 200 \"buy milk\"".to_string()
        )
    );
    // Exits before listening.
    let (v, reason) = with(&format!("raise SystemExit(\"no config\")\n{original}"));
    assert_eq!(v, "UNKNOWN", "{reason}");
    assert!(
        reason.starts_with("the service didn't start: ") && reason.contains("no config"),
        "{reason}"
    );
    // Never listens: the driver gives up and stops it.
    let (v, reason) = with(&format!("import time\ntime.sleep(60)\n{original}"));
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "the service didn't start: it didn't listen within 10 seconds"
        )
    );
    // No interpreter.
    std::fs::write(&server, &original).unwrap();
    let (v, reason) = read(&[("PYTHON", "no-such-python")]);
    assert_eq!(v, "UNKNOWN", "{reason}");
    assert!(reason.contains("no-such-python"), "{reason}");
}
