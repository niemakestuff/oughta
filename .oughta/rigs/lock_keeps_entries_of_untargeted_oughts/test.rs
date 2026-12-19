use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, drift_of, lock, read, write};

#[test]
fn lock_keeps_entries_of_untargeted_oughts() {
    let dir = locked_project();
    let p = dir.path();
    let entry = |name: &str| {
        let text = read(p, ".oughta/oughta.lock");
        let start = text.find(&format!("  {name}:\n")).unwrap();
        text[start..].lines().take(4).collect::<Vec<_>>().join("\n")
    };
    let two = entry("two");
    for n in ["one", "two"] {
        write(
            p,
            &format!(".oughta/rigs/{n}/rig.star"),
            &format!("{PASSING_RIG}# edited\n"),
        );
    }
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(entry("two"), two);
    assert_eq!(drift_of(p, "one"), "OK");
    assert_eq!(drift_of(p, "two"), "MODIFIED");
}
