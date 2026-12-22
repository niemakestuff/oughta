use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, lock, read, status_json, write};

#[test]
fn wip_reaches_down() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/shop.yaml",
        "intent: Shop.\nbilling:\n  intent: Billing.\n  wip: true\n  refunds:\n    intent: Refunds.\n    deep:\n      intent: Deep.\n      checked: always\n  export:\n    intent: Export.\n    checked: always\nsearch:\n  intent: Search.\n  checked: always\n  wip: true\nlive:\n  intent: Live.\n  checked: always\n",
    );
    let s = status_json(p);
    for name in ["deep", "export", "search"] {
        assert_eq!(s[name]["drift"], "WIP", "{name}");
    }
    assert_eq!(s["live"]["drift"], "MISSING");
    assert_eq!(s["billing"]["verdict"], "WIP");
    let text = status_text(p);
    assert!(
        line_of(&text, "deep").contains("WIP") && line_of(&text, "deep").contains("(via billing)")
    );
    assert!(line_of(&text, "export").contains("(via billing)"));
    let search = line_of(&text, "search");
    assert!(
        search.contains("WIP") && !search.contains("via"),
        "{search}"
    );
    // Still locked: status says so.
    write(p, ".oughta/rigs/live/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/shop.yaml",
        &read(p, "oughts/shop.yaml").replace("Live.\n", "Live.\n  wip: true\n"),
    );
    let live = line_of(&status_text(p), "live");
    assert!(
        live.contains("WIP") && live.contains("(still locked: run oughta lock)"),
        "{live}"
    );
}
