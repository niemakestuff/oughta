use super::*;
use std::collections::BTreeSet;

/// Every global a rig sees: standard Starlark, the listed extras and oughta's own names, nothing
/// more, so an added library extension (map, filter, debug, ...) fails here.
#[test]
fn rig_globals_are_only_these() {
    let names = |g: &Globals| {
        g.names()
            .map(|n| n.as_str().to_string())
            .collect::<BTreeSet<_>>()
    };
    let mut expected = names(&Globals::standard());
    for extra in [
        "record",
        "field",
        "typing",
        "isinstance",
        "eval_type",
        "json",
        "yaml",
        "csv",
        "print",
        "Verdict",
        "Rig",
        "SharedFixture",
    ] {
        expected.insert(extra.to_string());
    }
    for role in context::ContextRole::ALL {
        expected.insert(role.type_name().to_string());
    }
    for t in context::type_names() {
        expected.insert(t.name.to_string());
    }
    assert_eq!(names(&GLOBALS), expected);
}
