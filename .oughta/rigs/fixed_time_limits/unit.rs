use super::*;

#[test]
fn time_limits_match_the_contract() {
    assert_eq!(CUE_TIMEOUT, Duration::from_secs(1));
    assert_eq!(DRILL_TIMEOUT, Duration::from_secs(5));
    assert_eq!(builder::DEFAULT_PROBE_TIMEOUT_MS, 60_000);
}

#[test]
fn probe_without_timeout_gets_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "oughts/t.yaml",
        "intent: t\na:\n  intent: A.\n  when: always\nb:\n  intent: B.\n  when: always\n",
    );
    let rig = |probe: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().{probe}\n"
        )
    };
    write(".oughta/rigs/a/rig.star", &rig("set_probe(probe)"));
    write(
        ".oughta/rigs/b/rig.star",
        &rig("set_probe(probe, timeout_in_ms = 2000)"),
    );
    let ws = Workspace::load(crate::project::Project {
        root: root.to_path_buf(),
    })
    .unwrap();
    let timeout = |name: &str| {
        let i = ws.spec.oughts.iter().position(|o| o.name == name).unwrap();
        let (_, built) = load_and_build(&ws, i, Instant::now() + DRILL_TIMEOUT, |_, _, b, _| {
            b.probe_timeout
        });
        built.unwrap()
    };
    assert_eq!(timeout("a"), Duration::from_millis(60_000));
    assert_eq!(timeout("b"), Duration::from_millis(2000));
}
