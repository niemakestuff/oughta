use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{status_json, write};

#[test]
fn wip_abstract_needs_no_children() {
    let dir = common::project();
    let p = dir.path();
    // Its own wip, and an ancestor's.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nwip: true\nplanned:\n  intent: Still being planned.\n",
    );
    write(p, "oughts/idea.yaml", "intent: An idea.\nwip: true\n");
    let s = status_json(p);
    for name in ["top", "planned", "idea"] {
        assert_eq!(s[name]["kind"], "abstract", "{name}");
        assert_eq!(s[name]["verdict"], "WIP", "{name}");
    }
    for name in ["planned", "idea"] {
        for args in [&[][..], &["--drift", "WIP"][..]] {
            let line = status_line(p, args, name);
            assert!(line.trim_start().starts_with("- WIP"), "{args:?}: {line}");
        }
    }
}
