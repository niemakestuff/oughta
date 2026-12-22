use crate::common;
use common::{PASSING_RIG, oughta, output, read, setup, write};

#[test]
fn no_backwards_compatibility_before_1_0() {
    // Each case is something an older oughta wrote, which this one doesn't read.
    let dir = setup("always", PASSING_RIG);
    let p = dir.path();
    let spec = read(p, "oughts/t.yaml");
    let lock = read(p, ".oughta/oughta.lock");

    // The field's old name is a key like any typo, no alias: the error only says what it became.
    write(p, "oughts/t.yaml", &spec.replace("checked:", "when:"));
    let (code, _, err) = output(p, &["status"]);
    assert_eq!(code, 2);
    assert_eq!(
        err.lines().next().unwrap(),
        "E0303: oughts/t.yaml:4: `when` is not a field, and a child ought must be a map. The fields are intent, checked and wip. `when` was renamed `checked`: see `oughta help upgrade`"
    );
    write(p, "oughts/t.yaml", &spec);

    // A lock from an older version is refused until `oughta lock` locks every ought anew.
    let version: u32 = lock.lines().next().unwrap()["format_version: ".len()..]
        .parse()
        .unwrap();
    assert!(version > 1, "{lock}");
    // Version 1 named the field `version`, and the hash `when_hash`.
    let older = lock
        .replacen(
            &format!("format_version: {version}"),
            &format!("version: {}", version - 1),
            1,
        )
        .replace("checked_hash", "when_hash");
    write(p, ".oughta/oughta.lock", &older);
    let (code, _, err) = output(p, &["status"]);
    assert_eq!(code, 2);
    assert!(err.starts_with("E0504: "), "{err}");
    assert!(err.contains("Run `oughta lock`"), "{err}");
    let (code, out, _) = output(p, &["lock"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), lock);

    // A last.json without history_length is unreadable, like a damaged one: no verdict counts.
    assert_eq!(output(p, &["run"]).0, 0);
    let verdict = |p: &std::path::Path| common::status_json(p)["x"]["verdict"].clone();
    assert_eq!(verdict(p), "PASS");
    let path = ".oughta/rigs/x/state/last.json";
    let mut last: serde_json::Value = serde_json::from_str(&read(p, path)).unwrap();
    last.as_object_mut().unwrap().remove("history_length");
    write(p, path, &serde_json::to_string_pretty(&last).unwrap());
    assert_eq!(verdict(p), serde_json::Value::Null);
    write(p, path, "{ damaged");
    assert_eq!(verdict(p), serde_json::Value::Null);

    // A workflow without OUGHTA_VERSION, as an older oughta wrote it, pinned only in its
    // installer URL: no warning about the version CI runs.
    let old = "name: oughta\n\non:\n  push:\n\njobs:\n  drill:\n    runs-on: ubuntu-latest\n    steps:\n      - run: curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v0.0.2/oughta-installer.sh | sh\n      - run: oughta drill\n";
    write(p, ".github/workflows/oughta.yml", old);
    let (_, _, err) = output(p, &["status"]);
    assert!(!err.contains("warning"), "{err}");

    // What to do instead is in the upgrade guide, a section per breaking release.
    let out = oughta(p).args(["help", "upgrade"]).output().unwrap();
    assert!(out.status.success());
    let guide = String::from_utf8_lossy(&out.stdout);
    assert!(guide.starts_with("# Upgrading oughta\n"), "{guide}");
    assert!(guide.contains("\n## 0.3.0\n"), "{guide}");
    for page in ["E0303", "E0504"] {
        let out = oughta(p).args(["help", page]).output().unwrap();
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("`oughta help upgrade`"),
            "{page}"
        );
    }
}
