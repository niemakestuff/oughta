use super::unit_helpers::*;
use starlark::typing::Ty;

/// The verbs a method's name may start with.
const VERBS: &[&str] = &[
    "add", "check", "create", "decode", "find", "get", "hash", "list", "load", "make", "read",
    "remove", "run", "set", "start", "stop", "use", "write",
];

/// The words a yes or no starts with: it's named as a question.
const QUESTIONS: &[&str] = &["is", "has", "can"];

/// What's wrong with how a name of the rig API is formed, if anything: a method is named verb
/// then object, and a namespace's function (`yaml.decode`) by a verb alone, its namespace being
/// the object, as in Starlark's `json.decode`; a value is a noun, never starting with a verb but
/// for a point in time (`read_at`), and a yes or no (`is_bool`) is a question. A verdict kind
/// (`Fail`) names a verdict, not an action, and a global is a type.
fn problem(n: &ApiName, is_bool: bool) -> Option<String> {
    let words = words(&n.name);
    let verb_first = VERBS.contains(&words[0].as_str());
    let capitalized = n.name.starts_with(|c: char| c.is_ascii_uppercase());
    let namespace = n.owner.starts_with(|c: char| c.is_ascii_lowercase());
    match n.kind {
        // The Rig builder's methods are named after the function each one sets.
        Kind::Method
            if n.owner == "Rig" && ["cue", "probe", "drill_probe"].contains(&n.name.as_str()) =>
        {
            None
        }
        Kind::Method if namespace && !(verb_first && words.len() == 1) => Some(format!(
            "{n} is a function of a namespace, so it's named by a verb, as in yaml.decode"
        )),
        Kind::Method if !namespace && (!verb_first || words.len() < 2) => Some(format!(
            "{n} is a method, so it's named verb then object, as in read_file"
        )),
        Kind::Value if is_bool && !QUESTIONS.contains(&words[0].as_str()) => Some(format!(
            "{n} is a yes or no, so it's named as a question, as in is_ok"
        )),
        Kind::Value if !capitalized && verb_first && !n.name.ends_with("_at") => Some(format!(
            "{n} is a value, so it's named as a noun, as in ought_name"
        )),
        _ => None,
    }
}

/// The functions of the namespaces oughta adds, such as `yaml.decode`.
fn namespace_functions() -> Vec<ApiName> {
    let own = own_globals();
    let mut out = Vec::new();
    for (g, v) in super::GLOBALS.iter() {
        if !own.iter().any(|o| o == g) {
            continue;
        }
        let v = v.to_value();
        if v.get_type() != "namespace" {
            continue;
        }
        for name in v.dir_attr() {
            out.push(ApiName {
                kind: Kind::Method,
                owner: g.to_string(),
                name,
            });
        }
    }
    out
}

/// The members that are a bool, as `Owner.name`.
fn bool_members() -> Vec<String> {
    let mut out = Vec::new();
    for (owner, fields) in super::types::made_types() {
        let owner = owner.split('[').next().unwrap().to_string();
        for (field, ty) in &fields {
            if *ty == Ty::bool() {
                out.push(format!("{owner}.{field}"));
            }
        }
    }
    out
}

#[test]
fn api_methods_named_verb_then_object() {
    let mut api = rig_api();
    let namespaced = namespace_functions();
    for known in ["yaml.decode", "csv.decode"] {
        assert!(
            namespaced.iter().any(|n| n.to_string() == known),
            "{known} is missing from {namespaced:?}"
        );
    }
    api.extend(namespaced);
    let bools = bool_members();
    assert!(
        bools.iter().any(|n| n.ends_with(".is_ok")),
        "is_ok is missing from {bools:?}"
    );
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
    let wrong: Vec<String> = api
        .iter()
        .filter_map(|n| problem(n, bools.contains(&n.to_string())))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The check refuses what the rule refuses, and allows what it allows.
    for (kind, owner, name, is_bool, refused) in [
        (Kind::Method, "Context", "probe", false, true),
        (Kind::Method, "Context", "command_run", false, true),
        (Kind::Method, "Context", "file", false, true),
        (Kind::Method, "yaml", "decode_text", false, true),
        (Kind::Method, "yaml", "text", false, true),
        (Kind::Method, "yaml", "decode", false, false),
        (Kind::Value, "Context", "run_count", false, true),
        (Kind::Value, "Context", "read_time", false, true),
        (Kind::Value, "Result", "ok", true, true),
        (Kind::Value, "Result", "succeeded", true, true),
        (Kind::Value, "Result", "is_ok", true, false),
    ] {
        let n = ApiName {
            kind,
            owner: owner.into(),
            name: name.into(),
        };
        assert_eq!(problem(&n, is_bool).is_some(), refused, "{n}");
    }
}
