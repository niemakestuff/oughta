use crate::common;
use common::{PASSING_RIG, lock, read, status_json, write};

/// Names YAML reads as the same number 1.
const NAMES: [&str; 4] = ["1", "01", "0o1", "0x1"];

/// A locked project with one ought per name, each in its own spec file.
fn locked_numbers() -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    for (i, name) in NAMES.iter().enumerate() {
        write(
            p,
            &format!("oughts/f{i}.yaml"),
            &format!("intent: x\n{name}:\n  intent: The {name} thing.\n  checked: always\n"),
        );
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

#[test]
fn lock_keys_never_collide() {
    let dir = locked_numbers();
    let p = dir.path();
    let s = status_json(p);
    for name in NAMES {
        assert_eq!(s[name]["drift"], "OK", "{name}: {s:?}");
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("Nothing to lock"), "{out}");
}

#[test]
fn unquoted_number_names_read_as_before() {
    let dir = locked_numbers();
    let p = dir.path();
    // A lock from before names were quoted: each name alone unquoted still reads as that name.
    let text = read(p, ".oughta/oughta.lock");
    for name in NAMES {
        let quoted = format!("  \"{name}\":\n");
        assert!(text.contains(&quoted), "{text}");
        write(
            p,
            ".oughta/oughta.lock",
            &text.replace(&quoted, &format!("  {name}:\n")),
        );
        assert_eq!(status_json(p)[name]["drift"], "OK", "{name}");
    }
}
