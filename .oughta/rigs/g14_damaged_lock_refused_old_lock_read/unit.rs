use super::*;

#[test]
fn g14_older_lock_makes_every_ought_modified() {
    // No released lock is older than the current one yet, and version 0 is refused as
    // damaged; so the rule is shown on a lock read in and then marked as one version older.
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
    let rig = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    write(".oughta/rigs/a/rig.star", rig);
    write(".oughta/rigs/b/rig.star", rig);
    let project = Project {
        root: root.to_path_buf(),
    };
    let mut ws = Workspace::load(project).unwrap();
    let drifts = |ws: &Workspace| {
        let mut all: Vec<String> = ws
            .assess_some(&ws.spec.concrete())
            .values()
            .map(|a| a.drift.name().to_string())
            .collect();
        all.sort();
        all
    };
    assert_eq!(drifts(&ws), ["MISSING", "MISSING"]);
    for (i, a) in ws.assess_some(&ws.spec.concrete()) {
        let name = ws.spec.oughts[i].name.clone();
        ws.lock.oughts.insert(name, a.current.unwrap());
    }
    assert_eq!(ws.lock.version, crate::lock::VERSION);
    assert_eq!(drifts(&ws), ["OK", "OK"]);
    ws.lock.version = crate::lock::VERSION - 1;
    assert_eq!(drifts(&ws), ["MODIFIED", "MODIFIED"]);
}
