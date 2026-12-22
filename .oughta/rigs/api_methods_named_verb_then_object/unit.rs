use super::unit_helpers::*;

/// The verbs a method's name may start with.
const VERBS: &[&str] = &[
    "add", "check", "create", "find", "get", "hash", "list", "load", "make", "read", "remove",
    "run", "set", "start", "stop", "use", "write",
];

/// What's wrong with how a name of the rig API is formed, if anything: a method is named verb
/// then object; a value is a noun, never starting with a verb but for a point in time
/// (`read_at`). A verdict kind (`Fail`) names a verdict, not an action, and a global is a type.
fn problem(n: &ApiName) -> Option<String> {
    let words = words(&n.name);
    let verb_first = VERBS.contains(&words[0].as_str());
    let capitalized = n.name.starts_with(|c: char| c.is_ascii_uppercase());
    match n.kind {
        // The Rig builder's methods are named after the function each one sets.
        Kind::Method
            if n.owner == "Rig" && ["cue", "probe", "drill_probe"].contains(&n.name.as_str()) =>
        {
            None
        }
        Kind::Method if !verb_first || words.len() < 2 => Some(format!(
            "{n} is a method, so it's named verb then object, as in read_file"
        )),
        Kind::Value if !capitalized && verb_first && !n.name.ends_with("_at") => Some(format!(
            "{n} is a value, so it's named as a noun, as in ought_name"
        )),
        _ => None,
    }
}

#[test]
fn api_methods_named_verb_then_object() {
    let api = rig_api();
    let methods: Vec<&ApiName> = api.iter().filter(|n| n.kind == Kind::Method).collect();
    let values = api.iter().filter(|n| n.kind == Kind::Value).count();
    // The list is the whole API, never an empty one that passes anything.
    for known in [
        "run_command",
        "read_file",
        "create_context_for_rig",
        "probe",
    ] {
        assert!(
            methods.iter().any(|n| n.name == known),
            "{known} is missing from {methods:?}"
        );
    }
    assert!(values >= 15, "only {values} values in {api:?}");
    let wrong: Vec<String> = api.iter().filter_map(problem).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The check refuses what the rule refuses.
    for (kind, name) in [
        (Kind::Method, "probe"),
        (Kind::Method, "command_run"),
        (Kind::Method, "file"),
        (Kind::Value, "run_count"),
        (Kind::Value, "read_time"),
    ] {
        let n = ApiName {
            kind,
            owner: "Context".into(),
            name: name.into(),
        };
        assert!(problem(&n).is_some(), "{n} passed");
    }
}
