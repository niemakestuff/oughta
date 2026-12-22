use crate::common;
use common::{PASSING_RIG, lock, read, write};

#[test]
fn lock_holds_only_hashes() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: One.\n  checked: always\ntwo:\n  intent: Two.\n  checked: always\ngroup:\n  intent: Group.\n  three:\n    intent: Three.\n    checked: always\n",
    );
    for name in ["one", "two", "three"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let check = |expected: &[&str]| {
        let text = read(p, ".oughta/oughta.lock");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[..2], ["format_version: 2", "oughts:"], "{text}");
        assert_eq!(lines.len(), 2 + 4 * expected.len(), "{text}");
        for (n, name) in expected.iter().enumerate() {
            let entry = &lines[2 + 4 * n..6 + 4 * n];
            assert_eq!(entry[0], format!("  {name}:"), "{text}");
            for (line, field) in entry[1..]
                .iter()
                .zip(["intent_hash", "checked_hash", "rig_hash"])
            {
                let value = line
                    .strip_prefix(&format!("    {field}: \"sha256:"))
                    .and_then(|v| v.strip_suffix('"'))
                    .unwrap_or_else(|| panic!("not a {field}: {line}"));
                assert!(
                    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{line}"
                );
            }
        }
    };
    // Abstract oughts (top, group) have no entry; entries are sorted by name.
    check(&["one", "three", "two"]);
    // A WIP ought gets no entry; one left from before is removed by `oughta lock`.
    write(
        p,
        "oughts/top.yaml",
        &read(p, "oughts/top.yaml").replace("Two.\n", "Two.\n  wip: true\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    check(&["one", "three"]);
    // Nothing else changes the lock: no timestamps, so locking again rewrites nothing.
    let before = read(p, ".oughta/oughta.lock");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    lock(p, &[]);
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}
