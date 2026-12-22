use super::naming::spelling_problem;
use super::unit_helpers::*;

/// What's wrong with a name of the rig API, if anything.
fn problem(n: &ApiName) -> Option<String> {
    spelling_problem(&n.name).map(|p| format!("{n}: {p}"))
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
    // The parameters oughta passes by name, besides UPPERCASE environment variables, are names of
    // the API too: `ctx` and `param` are the only exceptions, and any other is checked.
    const EXCEPTIONS: [&str; 2] = ["ctx", "param"];
    let passed_by_name = [super::CONTEXT_PARAMETER, super::DRILL_INPUT_PARAMETER];
    for name in EXCEPTIONS {
        assert!(
            passed_by_name.contains(&name),
            "{name} is no longer passed by name: drop it from the exceptions"
        );
    }
    for name in passed_by_name {
        if !EXCEPTIONS.contains(&name) {
            names.push(ApiName {
                kind: Kind::Parameter,
                owner: "Rig.probe".into(),
                name: name.into(),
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
