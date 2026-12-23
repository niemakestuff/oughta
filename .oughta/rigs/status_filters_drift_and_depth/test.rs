use crate::common;
use crate::helpers::drift::*;
use common::{oughta, write};

#[test]
fn status_filters_by_drift_and_depth() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/more/deep.yaml",
        "intent: d\nthree:\n  intent: Third.\n  checked: always\n",
    );
    let out = oughta(p)
        .args(["status", "--drift", "missing"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("three")
            && text.contains("more")
            && !text.contains("top")
            && !text.contains("one")
            && !text.contains("two"),
        "{text}"
    );
    let out = oughta(p).args(["status", "--depth", "2"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("top")
            && text.contains("two")
            && text.contains("deep")
            && !text.contains("three"),
        "{text}"
    );
    let out = oughta(p).args(["status", "--depth", "1"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("top") && text.contains("more") && !text.contains("deep"),
        "{text}"
    );
    let out = oughta(p)
        .args(["status", "more", "--depth", "1", "-v"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("deep") && !text.contains("three") && text.contains("intent: d"),
        "{text}"
    );
    // -v adds a concrete ought's intent and checked; without it, neither shows.
    let shows = |args: &[&str]| {
        let out = oughta(p).args(args).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        (
            lines.contains(&"intent: Third.") && lines.contains(&"checked: always"),
            text.contains("intent:") || text.contains("checked:"),
        )
    };
    assert_eq!(shows(&["status", "three", "-v"]), (true, true));
    assert_eq!(shows(&["status", "three"]), (false, false));
    assert_eq!(shows(&["status", "more"]), (false, false));
}
