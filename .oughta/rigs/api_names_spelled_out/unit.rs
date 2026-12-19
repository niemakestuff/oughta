use super::unit_helpers::*;

/// Abbreviations a name of the rig API never uses: the word spelled out instead. Units of measure
/// (`ms`) and the names of standards (`iso`) aren't abbreviations here.
const ABBREVIATIONS: &[&str] = &[
    "arg", "args", "attr", "cfg", "cmd", "conf", "ctx", "cur", "curr", "def", "desc", "dir", "dst",
    "env", "err", "exe", "fn", "func", "idx", "impl", "info", "len", "max", "min", "msg", "num",
    "obj", "opt", "param", "params", "pos", "prev", "proc", "res", "ret", "src", "str", "tmp",
    "val", "var",
];

/// Words naming an amount of time, which a name only uses with its unit (`timeout_in_ms`).
const TIME_AMOUNTS: &[&str] = &["timeout", "duration", "delay", "interval", "elapsed"];

/// What's wrong with a name of the rig API, if anything.
fn problem(n: &ApiName) -> Option<String> {
    let words = words(&n.name);
    if let Some(w) = words.iter().find(|w| ABBREVIATIONS.contains(&w.as_str())) {
        return Some(format!("{n} abbreviates: spell out `{w}`"));
    }
    let amount = words.iter().any(|w| TIME_AMOUNTS.contains(&w.as_str()));
    if amount && !words.windows(2).any(|p| p[0] == "in") {
        return Some(format!(
            "{n} is an amount of time: say its unit, as in timeout_in_ms"
        ));
    }
    None
}

#[test]
fn api_names_spelled_out() {
    let api = rig_api();
    let parameters = api.iter().filter(|n| n.kind == Kind::Parameter).count();
    for known in [
        "create_context_for_rig",
        "timeout_in_ms",
        "subject_root",
        "CommandOutput",
    ] {
        assert!(
            api.iter().any(|n| n.name == known),
            "{known} is missing from {api:?}"
        );
    }
    assert!(parameters >= 8, "only {parameters} parameters in {api:?}");
    // Types are checked as names too, not only their members.
    let mut names: Vec<ApiName> = api.clone();
    for n in &api {
        let owner = n.owner.split('.').next().unwrap_or("");
        if !owner.is_empty() {
            names.push(ApiName {
                kind: Kind::Global,
                owner: String::new(),
                name: owner.to_string(),
            });
        }
    }
    let mut wrong: Vec<String> = names.iter().filter_map(problem).collect();
    wrong.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for name in [
        "create_ctx_for_rig",
        "timeout",
        "run_cmd",
        "CmdError",
        "prev_reading",
    ] {
        let n = ApiName {
            kind: Kind::Method,
            owner: "Context".into(),
            name: name.into(),
        };
        assert!(problem(&n).is_some(), "{n} passed");
    }
}
