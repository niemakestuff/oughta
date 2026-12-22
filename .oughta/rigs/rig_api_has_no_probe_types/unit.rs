use super::*;

#[test]
fn rig_api_has_no_probe_types() {
    // The names oughta adds to Starlark and its extensions: no built-in checks.
    let starlark: BTreeSet<String> = GlobalsBuilder::extended_by(&[
        LibraryExtension::RecordType,
        LibraryExtension::Json,
        LibraryExtension::Typing,
        LibraryExtension::Print,
    ])
    .build()
    .names()
    .map(|n| n.as_str().to_string())
    .collect();
    let own: BTreeSet<String> = GLOBALS
        .names()
        .map(|n| n.as_str().to_string())
        .filter(|n| !starlark.contains(n))
        .collect();
    assert_eq!(
        own.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "CommandError",
            "CommandOutput",
            "Context",
            "CueContext",
            "PreviousReading",
            "ProbeContext",
            "Result",
            "Rig",
            "SharedFixture",
            "SharedFixtureContext",
            "SharedFixtureError",
            "Time",
            "Verdict",
            "VerdictKind",
            "csv",
            "yaml"
        ]
    );
    // A Rig is built from exactly a cue, a probe and a drill probe.
    let methods = Module::with_temp_heap(|module| {
        let ast = AstModule::parse("t.star", "dir(Rig())".into(), &DIALECT).unwrap();
        let mut eval = Evaluator::new(&module);
        eval.eval_module(ast, &GLOBALS).unwrap().to_string()
    });
    assert_eq!(methods, "[\"cue\", \"drill_probe\", \"probe\"]");
}
